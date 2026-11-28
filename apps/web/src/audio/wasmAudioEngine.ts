import initWasm, { NullfunkWasm } from '@nullfunk/wasm';
import {
  InferenceOrchestrator,
  type InferenceBackendId,
} from '@nullfunk/inference';
import {
  radio,
  type RadioCommand,
  type RadioSnapshot,
  type WorldState,
} from '@nullfunk/screen';

export type EnginePhase = 'idle' | 'loading' | 'ready' | 'running' | 'paused' | 'error';
export type Sf2Status = 'idle' | 'loading' | 'ready' | 'error';
export type AudioMode = 'worklet' | 'script-processor' | 'none';

export interface WasmAudioState {
  phase: EnginePhase;
  sf2Status: Sf2Status;
  audioMode: AudioMode;
  backendId: InferenceBackendId;
  backendLabel: string;
  llamaReady: boolean;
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

  private state: WasmAudioState = {
    phase: 'idle',
    sf2Status: 'idle',
    audioMode: 'none',
    backendId: 'wasm-fallback',
    backendLabel: 'WASM OFFLINE DJ',
    llamaReady: false,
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
      const wasmUrl = `${import.meta.env.BASE_URL}wasm/nullfunk_wasm_bg.wasm`;
      await initWasm({ module_or_path: wasmUrl });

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

      // Wire 4-tier offline AI DJ orchestrator (`local-llama` -> browser local -> `wasm-fallback`).
      this.orchestrator = new InferenceOrchestrator({
        localLlama: { baseUrl: '/api/llm' },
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

      // Probe local llama-server + load SoundFont2 asynchronously in background.
      void this.probeInferenceBackends();
      void this.loadSoundFontInBackground();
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
      const sf2Url = `${import.meta.env.BASE_URL}samples/TimGM6mb.sf2`;
      const res = await fetch(sf2Url);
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
      this.gainNode.gain.value = radio.controls.volume;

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

  async togglePlay(): Promise<void> {
    if (this.state.phase === 'running') {
      this.pause();
    } else {
      await this.unlockAndPlay();
    }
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

    const activeBackendLabel = this.state.llamaReady ? 'LOCAL 0.8B' : 'WASM OFFLINE';
    const activeModelName = this.state.llamaReady ? 'Qwen3.5-0.8B' : 'radio-director';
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
      const finalBackend = usedFallback ? 'WASM OFFLINE' : 'LOCAL 0.8B';
      const finalModel = usedFallback ? 'radio-director' : 'Qwen3.5-0.8B';

      this.syncFromWasm();
      this.setState({
        directing: false,
        backendId: usedFallback ? 'wasm-fallback' : result.backend,
        backendLabel: finalBackend,
        llamaReady: !usedFallback ? true : this.state.llamaReady,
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
        } else if (cmd.key === 'volume' && this.gainNode && this.audioCtx) {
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
