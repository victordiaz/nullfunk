import initWasm, { NullfunkWasm } from '@nullfunk/wasm';
import {
  BrowserGgufProvider,
  BrowserOnnxProvider,
  InferenceOrchestrator,
  type InferenceBackendId,
  type PreferredBackend,
} from '@nullfunk/inference';
import {
  radio,
  type RadioCommand,
  type RadioSnapshot,
  type WorldState,
} from '@nullfunk/screen';

export type EnginePhase = 'idle' | 'loading' | 'ready' | 'running' | 'paused' | 'error';
export type Sf2Status = 'idle' | 'loading' | 'ready' | 'error';
export type BrowserModelStatus = 'idle' | 'loading' | 'ready' | 'error';
export type AudioMode = 'worklet' | 'script-processor' | 'none';

export const DEFAULT_BROWSER_MODEL_URL = 'models/nullfunk-dj-v3-qwen3-0.6b-q4.gguf';
export const DEFAULT_BROWSER_MODEL_NAME = 'Qwen3-0.6B v3 Q4 (WASM)';
export const DEFAULT_WEBGPU_MODEL_ID = 'onnx-qwen3-0.6b-v3';
export const DEFAULT_WEBGPU_MODEL_NAME = 'Qwen3-0.6B v3 Q4F16 (WebGPU)';

const DJ_SYSTEM_PROMPT_V3_COMPACT = `You are NULLFUNK NF-01, an offline post-apocalyptic radio-synth DJ. Given State and Request, output ONLY a single minified JSON object (no markdown, no prose):
{"s":str<=36 callsign,"l":str<=95 evocative in-world radio line (NO DSP/BPM/Hz/filter jargon),"g":genre,"b":int 55-180,"k":key/mode,"e":0-1,"m":0-1,"fm":"lp"|"hp"|"bp"|"nt","fc":80-18000,"fr":0-0.85,"rs":0-1,"tw":0-1,"dm":0-1,"rm":0-1,"tb":1-8,"mr":[optional muted roles]}
Genres: ambient,dark-ambient,drone,classical,neo-classical,lofi-hiphop,jazz,bossa-nova,soul-funk,reggae-dub,downtempo,afrobeat,berlin-techno,minimal-techno,dub-techno,acid-house,house,deep-house,melodic-techno,synthwave,vaporwave,shoegaze,post-rock,rock,trap,dubstep,drum-and-bass,liquid-dnb.
Roles: drums,bass,chords,pad,arp,lead,dub-stab (omit "mr" if none).
Honor exact requested genre, modal key (e.g. D dorian, E phrygian, F lydian), BPM range, and tactical stem mutes (preserve genre on stay/keep edits).`;

export interface WasmAudioState {
  phase: EnginePhase;
  sf2Status: Sf2Status;
  audioMode: AudioMode;
  backendId: InferenceBackendId;
  backendLabel: string;
  preferredBackend: PreferredBackend;
  llamaReady: boolean;
  browserModelStatus: BrowserModelStatus;
  browserModelProgress: number;
  browserModelName: string | null;
  directing: boolean;
  lastLatencyMs: number | null;
  lastPrompt: string;
  error: string | null;
}

const WORKLET_BLOCK_FRAMES = 1024;
const SNAPSHOT_INTERVAL_MS = 33; // ~30 FPS screen sync

type Listener = (state: WasmAudioState) => void;

interface WasmWorldEnvelope {
  world?: Partial<WorldState> & { day_count?: number };
}

interface WasmPromptPair {
  system?: string;
  user?: string;
}

class WasmAudioEngine {
  private wasm: NullfunkWasm | null = null;
  private initPromise: Promise<void> | null = null;
  private audioCtx: AudioContext | null = null;
  private workletNode: AudioWorkletNode | null = null;
  private scriptNode: ScriptProcessorNode | null = null;
  private gainNode: GainNode | null = null;
  private pannerNode: StereoPannerNode | null = null;
  private renderBuf = new Float32Array(WORKLET_BLOCK_FRAMES * 2);
  private snapshotTimer: number | null = null;
  private unsubscribeCommands: (() => void) | null = null;
  private orchestrator: InferenceOrchestrator | null = null;
  private listeners = new Set<Listener>();
  private sf2Started = false;
  /** Muted keeps the engine rendering (live screen) with the output silenced, e.g. during the film. */
  private muted = false;

  private state: WasmAudioState = {
    phase: 'idle',
    sf2Status: 'idle',
    audioMode: 'none',
    backendId: 'wasm-fallback',
    backendLabel: 'WASM OFFLINE DJ',
    preferredBackend: 'auto',
    llamaReady: false,
    browserModelStatus: 'idle',
    browserModelProgress: 0,
    browserModelName: null,
    directing: false,
    lastLatencyMs: null,
    lastPrompt: '',
    error: null,
  };

  getState = (): WasmAudioState => this.state;

  subscribe = (listener: Listener): (() => void) => {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  };

  private setState(patch: Partial<WasmAudioState>): void {
    this.state = { ...this.state, ...patch };
    this.listeners.forEach((l) => l(this.state));
  }

  /**
   * Initialize the Rust WASM core, subscribe to `radio` store commands,
   * start background SoundFont2 loading, and probe local inference backends.
   * Safe to call multiple times (idempotent).
   */
  async init(): Promise<void> {
    if (this.initPromise) return this.initPromise;
    this.initPromise = this.doInit();
    return this.initPromise;
  }

  private async doInit(): Promise<void> {
    this.setState({ phase: 'loading', error: null });
    radio.setModelActivity({
      phase: 'loading',
      backend: 'WASM ENGINE',
      modelName: 'nullfunk-wasm',
      detail: 'Booting Rust audio engine...',
      startedAtMs: Date.now(),
    });
    try {
      const wasmResp = await fetch(`${import.meta.env.BASE_URL}wasm/nullfunk_wasm_bg.wasm`);
      await initWasm({ module_or_path: wasmResp });

      const sampleRate = this.audioCtx?.sampleRate ?? 44_100;
      const seed = (Date.now() % 100_000) + 1337;
      this.wasm = new NullfunkWasm(sampleRate, seed);

      // Keep audio paused until user gesture unlocks Web Audio,
      // while still pushing live initial snapshot/world state into the OLED screen.
      this.wasm.set_playing(false);
      this.syncFromWasm();

      // Wire two-way command bridge from 3D knobs / buttons / screen store -> WASM engine.
      if (!this.unsubscribeCommands) {
        this.unsubscribeCommands = radio.addCommandListener((cmd) => {
          this.handleRadioCommand(cmd);
        });
      }

      // Wire 4-tier offline AI DJ orchestrator (`local-llama` -> WebGPU ONNX / WASM GGUF -> `wasm-fallback`).
      const originBase =
        typeof window !== 'undefined'
          ? `${window.location.origin}${import.meta.env.BASE_URL}`
          : `${import.meta.env.BASE_URL}`;
      const modelsBaseUrl = `${originBase}models/`;
      const ortWasmBaseUrl = `${originBase}ort/`;
      this.orchestrator = new InferenceOrchestrator({
        localLlama: { baseUrl: '/api/llm' },
        browserOnnx: {
          modelId: DEFAULT_WEBGPU_MODEL_ID,
          localModelPath: modelsBaseUrl,
          wasmPaths: ortWasmBaseUrl,
          dtype: 'q4f16',
          device: 'webgpu',
          maxTokens: 180,
          temperature: 0.35,
          systemPromptOverride: DJ_SYSTEM_PROMPT_V3_COMPACT,
          loadTransformersModule: () =>
            import('@huggingface/transformers') as Promise<Record<string, unknown>>,
        },
        browserGguf: {
          wasmPaths: { default: `${import.meta.env.BASE_URL}wllama/wllama.wasm` },
          loadWllamaModule: () =>
            import('@wllama/wllama') as Promise<Record<string, unknown>>,
          contextSize: 2048,
          maxTokens: 180,
          temperature: 0.35,
          systemPromptOverride: DJ_SYSTEM_PROMPT_V3_COMPACT,
        },
        directOffline: (prompt) => {
          if (!this.wasm) {
            throw new Error('WASM engine not initialized');
          }
          const raw = this.wasm.direct_offline(prompt);
          try {
            const parsed = JSON.parse(raw) as { directive?: unknown };
            if (parsed.directive) {
              return JSON.stringify(parsed.directive);
            }
          } catch {
            // Fall through to raw string
          }
          return raw;
        },
      });

      this.setState({ phase: 'ready' });
      this.startSnapshotSync();

      // Auto-load fastest in-browser model (WebGPU ONNX first, WASM GGUF fallback) + SoundFont2.
      void this.loadSoundFontInBackground();
      void this.autoLoadBestBrowserModel();
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      this.setState({ phase: 'error', error: msg });
      radio.setModelActivity({
        phase: 'error',
        backend: 'WASM ENGINE',
        modelName: 'nullfunk-wasm',
        detail: msg,
        startedAtMs: undefined,
      });
      this.initPromise = null;
    }
  }

  private async probeInferenceBackends(): Promise<void> {
    if (!this.orchestrator) return;
    radio.setModelActivity({
      phase: 'loading',
      backend: 'PROBE',
      modelName: 'Qwen3.5-0.8B',
      detail: 'Checking local llama-server (127.0.0.1:8080)...',
      startedAtMs: Date.now(),
    });
    try {
      const statuses = await this.orchestrator.refreshStatuses();
      const llama = statuses.find((s) => s.id === 'local-llama');
      if (llama?.available && llama.ready) {
        this.setState({
          llamaReady: true,
          backendId: 'local-llama',
          backendLabel: 'LOCAL 0.8B',
        });
        radio.setModelActivity({
          phase: 'ready',
          backend: 'LOCAL 0.8B',
          modelName: 'Qwen3.5-0.8B',
          detail: 'Local 0.8B ready — type any mood or scene',
          startedAtMs: undefined,
        });
      } else {
        this.setState({
          llamaReady: false,
          backendId: 'wasm-fallback',
          backendLabel: 'WASM OFFLINE',
        });
        radio.setModelActivity({
          phase: 'fallback',
          backend: 'WASM OFFLINE',
          modelName: 'radio-director',
          detail: 'Offline radio-director active (0ms)',
          startedAtMs: undefined,
        });
      }
    } catch {
      this.setState({
        llamaReady: false,
        backendId: 'wasm-fallback',
        backendLabel: 'WASM OFFLINE',
      });
      radio.setModelActivity({
        phase: 'fallback',
        backend: 'WASM OFFLINE',
        modelName: 'radio-director',
        detail: 'Offline radio-director active (0ms)',
        startedAtMs: undefined,
      });
    }
  }

  private async loadSoundFontInBackground(): Promise<void> {
    if (this.sf2Started || !this.wasm) return;
    this.sf2Started = true;
    this.setState({ sf2Status: 'loading' });
    try {
      const res = await fetch(`${import.meta.env.BASE_URL}samples/TimGM6mb.sf2`);
      if (!res.ok) throw new Error(`HTTP ${res.status} fetching TimGM6mb.sf2`);
      const buf = await res.arrayBuffer();
      if (this.wasm) {
        this.wasm.load_sf2(new Uint8Array(buf));
        this.setState({ sf2Status: 'ready' });
      }
    } catch (err) {
      console.warn('[NULLFUNK] SoundFont2 load skipped:', err);
      this.setState({ sf2Status: 'error' });
    }
  }

  /**
   * Unlock Web Audio on first user interaction and start real-time stereo PCM streaming.
   */
  async unlockAndPlay(): Promise<void> {
    if (!this.wasm) {
      await this.init();
    }
    if (!this.wasm) return;

    if (!this.audioCtx) {
      const AudioCtx = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
      this.audioCtx = new AudioCtx({ sampleRate: 44_100 });

      this.gainNode = this.audioCtx.createGain();
      this.gainNode.gain.value = this.muted ? 0 : radio.controls.volume;

      if (typeof this.audioCtx.createStereoPanner === 'function') {
        this.pannerNode = this.audioCtx.createStereoPanner();
        this.pannerNode.pan.value = (radio.controls.balance - 0.5) * 2;
        this.pannerNode.connect(this.gainNode);
      }
      this.gainNode.connect(this.audioCtx.destination);
      const sinkNode: AudioNode = this.pannerNode ?? this.gainNode;

      // Prefer AudioWorkletNode with MessagePort PCM ring buffer (no COOP/COEP required).
      if (this.audioCtx.audioWorklet) {
        try {
          const workletUrl = `${import.meta.env.BASE_URL}worklet/nullfunk-processor.js`;
          await this.audioCtx.audioWorklet.addModule(workletUrl);
          const node = new AudioWorkletNode(this.audioCtx, 'nullfunk-processor', {
            numberOfInputs: 0,
            numberOfOutputs: 1,
            outputChannelCount: [2],
          });
          node.port.onmessage = (event) => {
            if (event.data?.type === 'need') {
              this.pumpWorkletBlocks(2);
            }
          };
          node.connect(sinkNode);
          this.workletNode = node;
          this.setState({ audioMode: 'worklet' });
        } catch (err) {
          console.warn('[NULLFUNK] AudioWorklet unavailable, falling back to ScriptProcessorNode:', err);
          this.setupScriptProcessor(sinkNode);
        }
      } else {
        this.setupScriptProcessor(sinkNode);
      }
    }

    if (this.audioCtx.state === 'suspended') {
      await this.audioCtx.resume();
    }

    this.wasm.set_playing(true);
    radio.transport.playing = true;
    radio.mock = false;

    // Pre-fill worklet ring buffer so playback begins cleanly without initial underrun.
    if (this.workletNode) {
      this.pumpWorkletBlocks(4);
    }

    this.setState({ phase: 'running', error: null });
    this.syncFromWasm();
  }

  private setupScriptProcessor(sinkNode: AudioNode): void {
    if (!this.audioCtx) return;
    const bufferSize = 4096;
    const node = this.audioCtx.createScriptProcessor(bufferSize, 0, 2);
    const interleaved = new Float32Array(bufferSize * 2);
    node.onaudioprocess = (ev) => {
      const outL = ev.outputBuffer.getChannelData(0);
      const outR = ev.outputBuffer.getChannelData(1);
      if (!this.wasm || this.state.phase !== 'running') {
        outL.fill(0);
        outR.fill(0);
        return;
      }
      this.wasm.render_stereo(interleaved);
      for (let i = 0; i < bufferSize; i++) {
        outL[i] = interleaved[i * 2];
        outR[i] = interleaved[i * 2 + 1];
      }
    };
    node.connect(sinkNode);
    this.scriptNode = node;
    this.setState({ audioMode: 'script-processor' });
  }

  private pumpWorkletBlocks(blocks: number): void {
    if (!this.wasm || !this.workletNode || this.state.phase !== 'running') return;
    for (let b = 0; b < blocks; b++) {
      this.wasm.render_stereo(this.renderBuf);
      // Copy slice for transfer so renderBuf stays reusable with minimal GC overhead.
      const copy = new Float32Array(this.renderBuf);
      this.workletNode.port.postMessage({ type: 'pcm', buffer: copy }, [copy.buffer]);
    }
  }

  pause(): void {
    if (this.wasm) {
      this.wasm.set_playing(false);
    }
    if (this.workletNode) {
      this.workletNode.port.postMessage({ type: 'clear' });
    }
    radio.transport.playing = false;
    if (this.state.phase === 'running') {
      this.setState({ phase: 'paused' });
    }
  }

  /** Silence (or restore) the output without stopping the engine. */
  /** Mute / unmute the synth; `fade` is the ramp time constant in seconds (≈ fade / 3 to settle). */
  setMuted(muted: boolean, fade = 0.08): void {
    if (this.muted === muted && fade !== 0.08) return; // film calls this every frame: only ramp on change
    this.muted = muted;
    if (this.gainNode && this.audioCtx) {
      this.gainNode.gain.setTargetAtTime(muted ? 0 : radio.controls.volume, this.audioCtx.currentTime, fade);
    }
  }

  /** Apply a pre-validated DjDirective JSON payload directly to the live Rust engine. */
  applyDirectiveJson(rawJson: string): void {
    if (!this.wasm) return;
    try {
      this.wasm.apply_directive(rawJson);
      this.syncFromWasm();
    } catch (err) {
      console.warn('[NULLFUNK] applyDirectiveJson failed:', err);
    }
  }

  async togglePlay(): Promise<void> {
    if (this.state.phase === 'running') {
      this.pause();
    } else {
      await this.unlockAndPlay();
    }
  }

  async loadBrowserModel(source?: string | File): Promise<void> {
    if (!this.wasm) {
      await this.init();
    }
    if (!this.orchestrator) return;
    const provider = this.orchestrator.getProvider('browser-gguf');
    if (!(provider instanceof BrowserGgufProvider)) {
      throw new Error('BrowserGgufProvider is not registered in InferenceOrchestrator.');
    }

    const isFile = typeof File !== 'undefined' && source instanceof File;
    const modelName = isFile
      ? source.name
      : typeof source === 'string'
        ? source.split('/').pop() || DEFAULT_BROWSER_MODEL_NAME
        : DEFAULT_BROWSER_MODEL_NAME;
    const startedAt = Date.now();

    this.setState({
      browserModelStatus: 'loading',
      browserModelProgress: 0,
      browserModelName: modelName,
      error: null,
    });
    radio.setModelActivity({
      phase: 'loading',
      backend: 'BROWSER WASM',
      modelName,
      detail: isFile
        ? `Loading ${modelName} into WebAssembly...`
        : `Streaming ${modelName} into WebAssembly (0%)...`,
      startedAtMs: startedAt,
    });

    try {
      if (isFile) {
        await provider.loadModelFile(source);
      } else {
        const url =
          typeof source === 'string'
            ? source
            : `${import.meta.env.BASE_URL}${DEFAULT_BROWSER_MODEL_URL}`;
        await provider.loadModelFromUrl(url, {
          modelName,
          useCache: true,
          onProgress: (loaded, total) => {
            const pct = total > 0 ? Math.min(100, Math.round((loaded / total) * 100)) : 0;
            this.setState({ browserModelProgress: pct });
            radio.setModelActivity({
              phase: 'loading',
              backend: 'BROWSER WASM',
              modelName,
              detail:
                pct < 100
                  ? `Loading ${modelName} in browser WASM (${pct}%)...`
                  : `Initializing ${modelName} WASM context...`,
              startedAtMs: startedAt,
            });
          },
        });
      }

      this.orchestrator.setPreferredBackend('browser-gguf');
      const loadMs = Math.max(0, Date.now() - startedAt);
      this.setState({
        browserModelStatus: 'ready',
        browserModelProgress: 100,
        browserModelName: modelName,
        preferredBackend: 'browser-gguf',
        backendId: 'browser-gguf',
        backendLabel: 'BROWSER WASM',
      });
      radio.setModelActivity({
        phase: 'ready',
        backend: 'BROWSER WASM',
        modelName,
        detail: `${modelName} loaded in browser (${(loadMs / 1000).toFixed(1)}s) — ready`,
        lastLatencyMs: loadMs,
        startedAtMs: undefined,
      });
    } catch (err) {
      const msg = err instanceof Error ? err.message : String(err);
      this.setState({
        browserModelStatus: 'error',
        error: msg,
      });
      radio.setModelActivity({
        phase: 'error',
        backend: 'BROWSER WASM',
        modelName,
        detail: msg,
        startedAtMs: undefined,
      });
      throw err;
    }
  }

  /**
   * Automatically pick the fastest 100% in-browser runtime:
   * 1. WebGPU ONNX (`@huggingface/transformers`, Qwen3-0.6B q4f16 — 10-30x faster on GPU)
   * 2. WASM GGUF (`@wllama/wllama`, Qwen3-0.6B Q4 — CPU fallback when WebGPU is absent)
   * 3. Local llama-server / deterministic Rust WASM fallback if both fail.
   */
  private async autoLoadBestBrowserModel(): Promise<void> {
    const gpu =
      typeof navigator !== 'undefined'
        ? (navigator as unknown as { gpu?: { requestAdapter?: () => Promise<unknown> } }).gpu
        : undefined;
    let hasWebGpu = false;
    if (gpu?.requestAdapter) {
      try {
        hasWebGpu = (await gpu.requestAdapter()) !== null;
      } catch {
        hasWebGpu = false;
      }
    }

    if (hasWebGpu) {
      try {
        await this.loadBrowserWebGpuModel();
        return;
      } catch (err) {
        console.warn('[NULLFUNK] WebGPU ONNX load failed, falling back to browser WASM GGUF:', err);
      }
    }

    try {
      await this.loadBrowserModel();
    } catch (err) {
      console.warn('[NULLFUNK] Browser WASM auto-load failed, probing local fallback:', err);
      void this.probeInferenceBackends();
    }
  }

  /**
   * Load the self-hosted Qwen3-0.6B Q4F16 ONNX model onto WebGPU via `@huggingface/transformers`.
   */
  async loadBrowserWebGpuModel(): Promise<void> {
    if (!this.wasm || !this.orchestrator) {
      await this.init();
    }
    if (!this.orchestrator) {
      throw new Error('Inference orchestrator not initialized.');
    }
    const provider = this.orchestrator.getProvider('browser-onnx');
    if (!(provider instanceof BrowserOnnxProvider)) {
      throw new Error('BrowserOnnxProvider is not registered.');
    }

    const modelName = DEFAULT_WEBGPU_MODEL_NAME;
    const startedAt = Date.now();
    this.setState({
      browserModelStatus: 'loading',
      browserModelProgress: 0,
      browserModelName: modelName,
      error: null,
    });
    radio.setModelActivity({
      phase: 'loading',
      backend: 'BROWSER WEBGPU',
      modelName,
      detail: `Loading ${modelName} onto WebGPU (0%)...`,
      startedAtMs: startedAt,
    });

    let lastPct = -1;
    await provider.loadModel({
      onProgress: (loaded, total) => {
        if (total <= 0) return;
        const pct = Math.max(0, Math.min(100, Math.round((loaded / total) * 100)));
        if (pct !== lastPct) {
          lastPct = pct;
          this.setState({ browserModelProgress: pct });
          radio.setModelActivity({
            phase: 'loading',
            backend: 'BROWSER WEBGPU',
            modelName,
            detail:
              pct < 100
                ? `Loading ${modelName} onto WebGPU (${pct}%)...`
                : `Compiling ${modelName} WebGPU shaders...`,
            startedAtMs: startedAt,
          });
        }
      },
    });

    this.orchestrator.setPreferredBackend('browser-onnx');
    const loadMs = Math.max(0, Date.now() - startedAt);
    this.setState({
      browserModelStatus: 'ready',
      browserModelProgress: 100,
      browserModelName: modelName,
      preferredBackend: 'browser-onnx',
      backendId: 'browser-onnx',
      backendLabel: 'BROWSER WEBGPU',
    });
    radio.setModelActivity({
      phase: 'ready',
      backend: 'BROWSER WEBGPU',
      modelName,
      detail: `${modelName} ready on WebGPU (${(loadMs / 1000).toFixed(1)}s)`,
      lastLatencyMs: loadMs,
      startedAtMs: undefined,
    });
  }

  setPreferredBackend(backend: PreferredBackend): void {
    if (!this.orchestrator) return;
    this.orchestrator.setPreferredBackend(backend);
    const isWebGpu = backend === 'browser-onnx' && this.state.browserModelStatus === 'ready';
    const isBrowser = backend === 'browser-gguf' && this.state.browserModelStatus === 'ready';
    const nextBackendId: InferenceBackendId = isWebGpu
      ? 'browser-onnx'
      : isBrowser
        ? 'browser-gguf'
        : this.state.llamaReady
          ? 'local-llama'
          : 'wasm-fallback';
    const nextLabel = isWebGpu
      ? 'BROWSER WEBGPU'
      : isBrowser
        ? 'BROWSER WASM'
        : this.state.llamaReady
          ? 'LOCAL SERVER'
          : 'WASM OFFLINE';
    const nextModel = isWebGpu
      ? DEFAULT_WEBGPU_MODEL_NAME
      : isBrowser
        ? this.state.browserModelName ?? DEFAULT_BROWSER_MODEL_NAME
        : this.state.llamaReady
          ? 'LFM2.5-1.2B'
          : 'radio-director';
    this.setState({
      preferredBackend: backend,
      backendId: nextBackendId,
      backendLabel: nextLabel,
    });
    radio.setModelActivity({
      phase: nextBackendId === 'wasm-fallback' ? 'fallback' : 'ready',
      backend: nextLabel,
      modelName: nextModel,
      detail: `${nextModel} selected — type any mood or scene`,
      startedAtMs: undefined,
    });
  }

  /**
   * Run a Survivor Field Log / DJ prompt through `@nullfunk/inference` (`InferenceOrchestrator`)
   * and apply the resulting `DjDirective` to `NullfunkWasm`.
   */
  async directPrompt(prompt: string): Promise<void> {
    const clean = prompt.trim();
    if (!clean) return;
    if (!this.wasm) {
      await this.init();
    }
    if (!this.wasm || !this.orchestrator) return;

    // Unlock audio on user submit so they hear the station shift immediately.
    if (this.state.phase !== 'running') {
      void this.unlockAndPlay();
    }

    const usingWebGpu =
      this.state.preferredBackend === 'browser-onnx' &&
      this.state.browserModelStatus === 'ready';
    const usingBrowserWasm =
      this.state.preferredBackend === 'browser-gguf' &&
      this.state.browserModelStatus === 'ready';
    const activeBackendLabel = usingWebGpu
      ? 'BROWSER WEBGPU'
      : usingBrowserWasm
        ? 'BROWSER WASM'
        : this.state.llamaReady
          ? 'LOCAL SERVER'
          : 'WASM OFFLINE';
    const activeModelName = usingWebGpu
      ? DEFAULT_WEBGPU_MODEL_NAME
      : usingBrowserWasm
        ? this.state.browserModelName ?? DEFAULT_BROWSER_MODEL_NAME
        : this.state.llamaReady
          ? 'LFM2.5-1.2B'
          : 'radio-director';
    const startedAt = Date.now();

    this.setState({ directing: true, lastPrompt: clean, error: null });
    radio.snapshot.dj_log = `RX LOG: "${clean}" — steering broadcast…`;
    radio.setModelActivity({
      phase: 'thinking',
      backend: activeBackendLabel,
      modelName: activeModelName,
      detail: `Thinking: "${clean.slice(0, 48)}"...`,
      startedAtMs: startedAt,
    });

    try {
      let systemPrompt = '';
      let userPrompt = clean;
      try {
        const pair = JSON.parse(this.wasm.build_llm_prompt(clean)) as WasmPromptPair;
        systemPrompt = pair.system ?? '';
        userPrompt = pair.user ?? clean;
      } catch {
        // Fallback to raw prompt
      }

      const result = await this.orchestrator.generate({
        prompt: clean,
        systemPrompt,
        userPrompt,
      });

      radio.setModelActivity({
        phase: 'applying',
        detail: 'Applying directive to audio engine...',
      });

      let usedFallback = result.backend === 'wasm-fallback';
      if (!usedFallback) {
        try {
          this.wasm.apply_directive(result.rawJson);
        } catch (applyErr) {
          console.warn('[NULLFUNK] LLM directive rejected, falling back to WASM offline director:', applyErr);
          this.wasm.direct_offline(clean);
          usedFallback = true;
        }
      }

      const elapsed =
        typeof result.latencyMs === 'number'
          ? Math.round(result.latencyMs)
          : Math.max(0, Date.now() - startedAt);
      const finalBackend = usedFallback
        ? 'WASM OFFLINE'
        : result.backend === 'browser-onnx'
          ? 'BROWSER WEBGPU'
          : result.backend === 'browser-gguf'
            ? 'BROWSER WASM'
            : 'LOCAL SERVER';
      const finalModel = usedFallback
        ? 'radio-director'
        : result.backend === 'browser-onnx'
          ? DEFAULT_WEBGPU_MODEL_NAME
          : result.modelName || activeModelName;

      this.syncFromWasm();
      this.setState({
        directing: false,
        backendId: usedFallback ? 'wasm-fallback' : result.backend,
        backendLabel: finalBackend,
        llamaReady: result.backend === 'local-llama' && !usedFallback ? true : this.state.llamaReady,
        lastLatencyMs: elapsed,
      });
      radio.setModelActivity({
        phase: usedFallback ? 'fallback' : 'ready',
        backend: finalBackend,
        modelName: finalModel,
        detail: `Active: ${radio.snapshot.station_name}`,
        lastLatencyMs: elapsed,
        startedAtMs: undefined,
      });
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : String(err);
      // Guaranteed deterministic fallback even if orchestrator throws
      try {
        this.wasm.direct_offline(clean);
      } catch {
        // ignore
      }
      this.syncFromWasm();
      this.setState({
        directing: false,
        backendId: 'wasm-fallback',
        backendLabel: 'WASM OFFLINE',
        error: errorMessage,
      });
      radio.setModelActivity({
        phase: 'error',
        backend: 'WASM OFFLINE',
        modelName: 'radio-director',
        detail: errorMessage,
        startedAtMs: undefined,
      });
    }
  }

  private handleRadioCommand(cmd: RadioCommand): void {
    if (!this.wasm) return;
    switch (cmd.type) {
      case 'tune':
        this.wasm.tune(cmd.frequency_mhz);
        this.syncFromWasm();
        break;
      case 'select_genre':
        try {
          this.wasm.set_genre(cmd.genre);
          this.syncFromWasm();
        } catch (err) {
          console.warn('[NULLFUNK] set_genre failed:', err);
        }
        break;
      case 'macro': {
        const canonicalName =
          cmd.name === 'static'
            ? 'radio_static'
            : cmd.name === 'tape'
              ? 'tape_wear'
              : cmd.name;
        this.wasm.set_macro(canonicalName, cmd.value);
        this.syncFromWasm();
        break;
      }
      case 'control':
        if (cmd.key === 'sweep') {
          this.wasm.set_macro('energy', cmd.value);
        } else if (cmd.key === 'volume' && this.gainNode && this.audioCtx && !this.muted) {
          this.gainNode.gain.setTargetAtTime(cmd.value, this.audioCtx.currentTime, 0.02);
        } else if (cmd.key === 'balance' && this.pannerNode && this.audioCtx) {
          this.pannerNode.pan.setTargetAtTime((cmd.value - 0.5) * 2, this.audioCtx.currentTime, 0.02);
        }
        break;
      case 'transport':
        if (cmd.action === 'play') {
          void this.unlockAndPlay();
        } else if (cmd.action === 'stop') {
          this.pause();
        }
        break;
      case 'direct_prompt':
        void this.directPrompt(cmd.prompt);
        break;
      case 'seek':
        // `radio.seek()` already calls `radio.tune()`, so no duplicate call needed.
        break;
    }
  }

  private startSnapshotSync(): void {
    if (this.snapshotTimer !== null) return;
    this.snapshotTimer = window.setInterval(() => {
      this.syncFromWasm();
    }, SNAPSHOT_INTERVAL_MS);
  }

  private syncFromWasm(): void {
    if (!this.wasm) return;
    try {
      const snapRaw = this.wasm.get_snapshot();
      const snap = JSON.parse(snapRaw) as RadioSnapshot & { error?: string };
      if (!snap.error && typeof snap.frequency_mhz === 'number') {
        radio.setSnapshot(snap);
      }
    } catch {
      // Ignore transient parse failures
    }

    try {
      const worldRaw = this.wasm.get_world_state();
      const env = JSON.parse(worldRaw) as WasmWorldEnvelope;
      if (env.world) {
        radio.setWorldState(env.world);
      }
    } catch {
      // Ignore transient parse failures
    }
  }

  dispose(): void {
    if (this.snapshotTimer !== null) {
      window.clearInterval(this.snapshotTimer);
      this.snapshotTimer = null;
    }
    this.unsubscribeCommands?.();
    this.unsubscribeCommands = null;
    this.workletNode?.disconnect();
    this.scriptNode?.disconnect();
    void this.audioCtx?.close();
    this.wasm?.free();
    this.wasm = null;
  }
}

export const wasmAudio = new WasmAudioEngine();
