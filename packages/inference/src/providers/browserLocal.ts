import { extractDirectiveJson } from '../jsonExtract.ts';
import type {
  BackendStatus,
  InferenceProvider,
  InferenceRequest,
  InferenceResult,
} from '../types.ts';

export interface BrowserCapabilities {
  webAssembly: boolean;
  sharedArrayBuffer: boolean;
  crossOriginIsolated: boolean;
  wasmThreads: boolean;
  webGpu: boolean;
}

export function detectBrowserCapabilities(): BrowserCapabilities {
  const g = globalThis as typeof globalThis & {
    crossOriginIsolated?: boolean;
    navigator?: { gpu?: unknown };
  };

  const webAssembly = typeof WebAssembly === 'object' && typeof WebAssembly.instantiate === 'function';
  const sharedArrayBuffer = typeof SharedArrayBuffer === 'function';
  const crossOriginIsolated = Boolean(g.crossOriginIsolated);
  const wasmThreads = webAssembly && sharedArrayBuffer && crossOriginIsolated;
  const webGpu = Boolean(g.navigator && 'gpu' in g.navigator && g.navigator.gpu);

  return {
    webAssembly,
    sharedArrayBuffer,
    crossOriginIsolated,
    wasmThreads,
    webGpu,
  };
}

interface WllamaV4ChatResponse {
  choices?: Array<{
    message?: {
      content?: string | null;
    };
  }>;
}

interface WllamaInstanceLike {
  loadModel(files: Blob[], config?: Record<string, unknown>): Promise<void>;
  loadModelFromUrl?(url: string, config?: Record<string, unknown>): Promise<void>;
  getLoadedContextInfo?(): unknown;
  isMultithread?(): boolean;
  createChatCompletion?(
    messagesOrOptions:
      | Array<{ role: string; content: string }>
      | Record<string, unknown>,
    options?: Record<string, unknown>
  ): Promise<string | WllamaV4ChatResponse>;
  createCompletion?(
    promptOrOptions: string | Record<string, unknown>,
    options?: Record<string, unknown>
  ): Promise<string | { choices?: Array<{ text?: string }> }>;
  exit?(): Promise<void>;
}

export interface BrowserGgufOptions {
  /** Optional asset URL map for @wllama/wllama WASM binaries. */
  wasmPaths?: Record<string, string>;
  /** Optional module loader (e.g. `() => import('@wllama/wllama')`) so bundlers like Vite resolve it statically. */
  loadWllamaModule?: () => Promise<Record<string, unknown>>;
  /** Sampling temperature (default 0.35). */
  temperature?: number;
  /** Maximum tokens to predict (default 320). */
  maxTokens?: number;
  /** Context window size in tokens (default 2048). */
  contextSize?: number;
  /** Optional override for the system prompt (e.g. compact v3 prompt for v3 GGUF models). */
  systemPromptOverride?: string;
}

export interface BrowserGgufUrlLoadOptions {
  modelName?: string;
  useCache?: boolean;
  onProgress?: (loaded: number, total: number) => void;
}

/**
 * Browser-local GGUF inference via optional `@wllama/wllama` dynamic loader.
 *
 * Qwen3.5 hybrid SSM GGUF models run best via native `local-llama` (`llama-server`)
 * or `wllama` (WASM llama.cpp), whereas WebGPU ONNX targets standard transformer
 * models such as Qwen3-0.6B.
 */
export class BrowserGgufProvider implements InferenceProvider {
  readonly id = 'browser-gguf' as const;
  readonly label = 'Browser GGUF (wllama)';

  private readonly options: BrowserGgufOptions;
  private engine: WllamaInstanceLike | null = null;
  private loadedModelName: string | null = null;

  constructor(options: BrowserGgufOptions = {}) {
    this.options = options;
  }

  isLoaded(): boolean {
    return this.engine !== null && this.loadedModelName !== null;
  }

  getLoadedModelName(): string | null {
    return this.loadedModelName;
  }

  private async createWllamaInstance(): Promise<{
    instance: WllamaInstanceLike;
    caps: BrowserCapabilities;
  }> {
    const caps = detectBrowserCapabilities();
    if (!caps.webAssembly) {
      throw new Error('WebAssembly is not supported in this environment.');
    }

    const pkgName = '@wllama/wllama';
    let mod: Record<string, unknown>;
    try {
      mod = this.options.loadWllamaModule
        ? await this.options.loadWllamaModule()
        : ((await import(pkgName)) as Record<string, unknown>);
    } catch {
      throw new Error(
        'Optional package "@wllama/wllama" is not installed. Install it in your web app to run local GGUF files in the browser, or use local llama-server.'
      );
    }

    const WllamaCtor = mod.Wllama as
      | (new (
          paths?: Record<string, string>,
          config?: Record<string, unknown>
        ) => WllamaInstanceLike)
      | undefined;

    if (typeof WllamaCtor !== 'function') {
      throw new Error('Loaded "@wllama/wllama" module does not export a Wllama constructor.');
    }

    if (this.engine?.exit) {
      await this.engine.exit().catch(() => undefined);
    }

    const instance = new WllamaCtor(this.options.wasmPaths, { allowOffline: true });
    // Disable wllama's default jsDelivr CDN compat fallback so offline mode never requires internet access.
    (instance as { setCompat?: (compat: unknown) => void }).setCompat?.(null);
    return { instance, caps };
  }

  private buildLoadParams(caps: BrowserCapabilities): Record<string, unknown> {
    const hwThreads =
      typeof navigator !== 'undefined' && typeof navigator.hardwareConcurrency === 'number'
        ? Math.max(1, Math.min(4, navigator.hardwareConcurrency))
        : 2;
    return {
      n_ctx: this.options.contextSize ?? 2048,
      n_threads: caps.wasmThreads ? hwThreads : 1,
      jinja: true,
      reasoning: false,
      default_template_kwargs: { enable_thinking: false },
    };
  }

  /**
   * Dynamically loads `@wllama/wllama` (if installed) and mounts a user-selected `.gguf` File/Blob.
   */
  async loadModelFile(file: Blob & { name?: string }): Promise<void> {
    const { instance, caps } = await this.createWllamaInstance();
    await instance.loadModel([file], this.buildLoadParams(caps));

    this.engine = instance;
    this.loadedModelName = file.name || 'local-user-model.gguf';
  }

  /**
   * Dynamically loads `@wllama/wllama` and streams/caches a `.gguf` model from a URL.
   */
  async loadModelFromUrl(url: string, options: BrowserGgufUrlLoadOptions = {}): Promise<void> {
    const { instance, caps } = await this.createWllamaInstance();
    if (typeof instance.loadModelFromUrl !== 'function') {
      throw new Error('Loaded "@wllama/wllama" instance does not support loadModelFromUrl.');
    }

    const resolvedUrl =
      typeof window !== 'undefined' ? new URL(url, window.location.href).href : url;

    await instance.loadModelFromUrl(resolvedUrl, {
      ...this.buildLoadParams(caps),
      useCache: options.useCache ?? true,
      progressCallback: options.onProgress
        ? ({ loaded, total }: { loaded: number; total: number }) => {
            options.onProgress?.(loaded, total);
          }
        : undefined,
    });

    this.engine = instance;
    this.loadedModelName =
      options.modelName || resolvedUrl.split('/').pop() || 'browser-model.gguf';
  }

  async unload(): Promise<void> {
    if (this.engine?.exit) {
      await this.engine.exit().catch(() => undefined);
    }
    this.engine = null;
    this.loadedModelName = null;
  }

  async checkStatus(): Promise<BackendStatus> {
    const caps = detectBrowserCapabilities();

    if (!caps.webAssembly) {
      return {
        id: this.id,
        label: this.label,
        available: false,
        ready: false,
        detail: 'WebAssembly unavailable; browser GGUF inference cannot run here.',
      };
    }

    const threadNote = caps.wasmThreads
      ? 'SharedArrayBuffer + crossOriginIsolated active (multi-threaded WASM).'
      : 'Single-threaded WASM only (enable COOP/COEP headers for SharedArrayBuffer threads).';

    if (this.isLoaded()) {
      return {
        id: this.id,
        label: this.label,
        available: true,
        ready: true,
        detail: `Loaded ${this.loadedModelName} via wllama. ${threadNote}`,
      };
    }

    return {
      id: this.id,
      label: this.label,
      available: true,
      ready: false,
      detail: `No .gguf file loaded yet. Qwen3.5 hybrid SSM GGUF runs best via local-llama or wllama (load a .gguf file). ${threadNote}`,
    };
  }

  async generate(req: InferenceRequest): Promise<InferenceResult> {
    if (!this.engine || !this.loadedModelName) {
      throw new Error('No GGUF model is loaded in BrowserGgufProvider.');
    }

    const start = performance.now();
    const maxTokens = this.options.maxTokens ?? 320;
    const temperature = this.options.temperature ?? 0.35;

    const effectiveSystem = this.options.systemPromptOverride ?? req.systemPrompt;
    let rawOutput: string;
    const isWllamaV4 = typeof this.engine.getLoadedContextInfo === 'function';
    if (typeof this.engine.createChatCompletion === 'function') {
      const messages = [
        { role: 'system', content: effectiveSystem },
        { role: 'user', content: req.userPrompt },
      ];
      if (isWllamaV4) {
        const resp = (await this.engine.createChatCompletion({
          messages,
          max_tokens: maxTokens,
          temperature,
          stream: false,
        })) as WllamaV4ChatResponse;
        rawOutput = resp?.choices?.[0]?.message?.content ?? '';
      } else {
        const resp = await this.engine.createChatCompletion(messages, {
          nPredict: maxTokens,
          sampling: { temp: temperature },
        });
        rawOutput =
          typeof resp === 'string' ? resp : (resp?.choices?.[0]?.message?.content ?? '');
      }
    } else if (typeof this.engine.createCompletion === 'function') {
      const combined = `${req.systemPrompt}\n\n${req.userPrompt}\n`;
      const resp = isWllamaV4
        ? await this.engine.createCompletion({
            prompt: combined,
            max_tokens: maxTokens,
            temperature,
            stream: false,
          })
        : await this.engine.createCompletion(combined, {
            nPredict: maxTokens,
            sampling: { temp: temperature },
          });
      rawOutput = typeof resp === 'string' ? resp : (resp?.choices?.[0]?.text ?? '');
    } else {
      throw new Error('wllama engine does not expose createChatCompletion or createCompletion.');
    }

    const rawJson = extractDirectiveJson(rawOutput);
    const latencyMs = Math.max(0, Math.round(performance.now() - start));

    return {
      rawJson,
      backend: this.id,
      latencyMs,
      modelName: this.loadedModelName,
    };
  }
}

type TextGenerationPipelineLike = ((
  input: string | Array<{ role: string; content: string }>,
  options?: Record<string, unknown>
) => Promise<Array<{ generated_text?: string | Array<{ role: string; content: string }> }>>) & {
  tokenizer?: {
    apply_chat_template?: (
      messages: Array<{ role: string; content: string }>,
      options?: Record<string, unknown>
    ) => string;
  };
};

export interface BrowserOnnxOptions {
  /** Model ID or folder name under localModelPath (default 'onnx-community/Qwen3-0.6B-ONNX'). */
  modelId?: string;
  /** Optional base URL for self-hosted ONNX models (sets env.localModelPath & disables remote). */
  localModelPath?: string;
  /** Quantization dtype for Transformers.js (default 'q4f16'). */
  dtype?: string;
  /** Execution device ('webgpu' | 'wasm', default 'webgpu'). */
  device?: 'webgpu' | 'wasm';
  /** Maximum new tokens (default 320). */
  maxTokens?: number;
  /** Sampling temperature (default 0.35). */
  temperature?: number;
  /** Optional override for the system prompt (e.g. compact v3 prompt for v3 ONNX models). */
  systemPromptOverride?: string;
  /** Optional local URL prefix or file map for ONNX Runtime Web WASM/MJS binaries (avoids jsDelivr CDN). */
  wasmPaths?: string | Record<string, string>;
  /** Optional custom loader for `@huggingface/transformers` (helps bundlers like Vite). */
  loadTransformersModule?: () => Promise<Record<string, unknown>>;
}

export interface BrowserOnnxLoadOptions {
  onProgress?: (loaded: number, total: number, file?: string) => void;
}

/**
 * Browser-local WebGPU ONNX provider via optional `@huggingface/transformers` dynamic loader.
 *
 * Targets standard transformer ONNX models like Qwen3-0.6B on WebGPU.
 * (Qwen3.5 hybrid SSM GGUF models are better served by `local-llama` or `wllama`.)
 */
export class BrowserOnnxProvider implements InferenceProvider {
  readonly id = 'browser-onnx' as const;
  readonly label = 'Browser ONNX (WebGPU)';

  private readonly modelId: string;
  private readonly localModelPath?: string;
  private readonly dtype: string;
  private readonly device: 'webgpu' | 'wasm';
  private readonly maxTokens: number;
  private readonly temperature: number;
  private readonly systemPromptOverride?: string;
  private readonly wasmPaths?: string | Record<string, string>;
  private readonly loadTransformersModule?: () => Promise<Record<string, unknown>>;
  private generator: TextGenerationPipelineLike | null = null;

  constructor(options: BrowserOnnxOptions = {}) {
    this.modelId = options.modelId ?? 'onnx-community/Qwen3-0.6B-ONNX';
    this.localModelPath = options.localModelPath;
    this.dtype = options.dtype ?? 'q4f16';
    this.device = options.device ?? 'webgpu';
    this.maxTokens = options.maxTokens ?? 320;
    this.temperature = options.temperature ?? 0.35;
    this.systemPromptOverride = options.systemPromptOverride;
    this.wasmPaths = options.wasmPaths;
    this.loadTransformersModule = options.loadTransformersModule;
  }

  isLoaded(): boolean {
    return this.generator !== null;
  }

  /**
   * Dynamically loads `@huggingface/transformers` and initializes the WebGPU ONNX pipeline.
   */
  async loadModel(options: BrowserOnnxLoadOptions = {}): Promise<void> {
    const caps = detectBrowserCapabilities();
    if (this.device === 'webgpu') {
      if (!caps.webGpu) {
        throw new Error('WebGPU (navigator.gpu) is not available in this browser.');
      }
      const gpu = (navigator as unknown as { gpu?: { requestAdapter?: () => Promise<unknown> } }).gpu;
      const adapter = gpu?.requestAdapter ? await gpu.requestAdapter() : null;
      if (!adapter) {
        throw new Error('No WebGPU adapter available on this device.');
      }
    }

    const pkgName = '@huggingface/transformers';
    let mod: Record<string, unknown>;
    try {
      mod = this.loadTransformersModule
        ? await this.loadTransformersModule()
        : ((await import(pkgName)) as Record<string, unknown>);
    } catch {
      throw new Error(
        'Optional package "@huggingface/transformers" is not installed. Install it to enable WebGPU ONNX inference (Qwen3-0.6B).'
      );
    }

    const envObj = mod.env as Record<string, unknown> | undefined;
    if (envObj && this.localModelPath) {
      envObj.allowRemoteModels = false;
      envObj.allowLocalModels = true;
      envObj.localModelPath = this.localModelPath;
    }
    if (envObj && this.wasmPaths) {
      const backends = envObj.backends as Record<string, unknown> | undefined;
      const onnx = backends?.onnx as Record<string, unknown> | undefined;
      const wasm = onnx?.wasm as Record<string, unknown> | undefined;
      if (wasm) {
        wasm.wasmPaths = this.wasmPaths;
      }
    }

    const pipelineFn = mod.pipeline as
      | ((
          task: string,
          model: string,
          opts?: Record<string, unknown>
        ) => Promise<TextGenerationPipelineLike>)
      | undefined;

    if (typeof pipelineFn !== 'function') {
      throw new Error('Loaded "@huggingface/transformers" module does not export pipeline().');
    }

    this.generator = await pipelineFn('text-generation', this.modelId, {
      device: this.device,
      dtype: this.dtype,
      progress_callback: options.onProgress
        ? (ev: { loaded?: number; total?: number; file?: string; progress?: number }) => {
            if (typeof ev?.loaded === 'number' && typeof ev?.total === 'number' && ev.total > 0) {
              options.onProgress?.(ev.loaded, ev.total, ev.file);
            } else if (typeof ev?.progress === 'number') {
              options.onProgress?.(Math.round(ev.progress), 100, ev.file);
            }
          }
        : undefined,
    });
  }

  async checkStatus(): Promise<BackendStatus> {
    const caps = detectBrowserCapabilities();
    if (!caps.webGpu) {
      return {
        id: this.id,
        label: this.label,
        available: false,
        ready: false,
        detail:
          'WebGPU (navigator.gpu) unavailable. Qwen3-0.6B ONNX requires WebGPU; Qwen3.5 hybrid SSM GGUF runs best via local-llama or wllama.',
      };
    }

    if (this.generator) {
      return {
        id: this.id,
        label: this.label,
        available: true,
        ready: true,
        detail: `WebGPU ONNX ready (${this.modelId}).`,
      };
    }

    return {
      id: this.id,
      label: this.label,
      available: true,
      ready: false,
      detail: `WebGPU detected; ${this.modelId} not loaded yet. Note: Qwen3-0.6B targets WebGPU ONNX, while Qwen3.5 hybrid SSM GGUF runs best via local-llama or wllama.`,
    };
  }

  async generate(req: InferenceRequest): Promise<InferenceResult> {
    if (!this.generator) {
      throw new Error('WebGPU ONNX model is not loaded yet.');
    }

    const start = performance.now();
    const messages = [
      { role: 'system', content: this.systemPromptOverride ?? req.systemPrompt },
      { role: 'user', content: req.userPrompt },
    ];
    let outputs: Array<{ generated_text?: string | Array<{ role: string; content: string }> }>;
    if (typeof this.generator.tokenizer?.apply_chat_template === 'function') {
      // Disable Qwen3 `<think>` reasoning block to cut latency 2-3x
      const formatted = this.generator.tokenizer.apply_chat_template(messages, {
        tokenize: false,
        add_generation_prompt: true,
        enable_thinking: false,
      });
      outputs = await this.generator(formatted, {
        max_new_tokens: this.maxTokens,
        temperature: this.temperature,
        do_sample: this.temperature > 0,
        return_full_text: false,
      });
    } else {
      outputs = await this.generator(messages, {
        max_new_tokens: this.maxTokens,
        temperature: this.temperature,
        do_sample: this.temperature > 0,
      });
    }

    const first = outputs?.[0]?.generated_text;
    let rawOutput = '';
    if (typeof first === 'string') {
      rawOutput = first;
    } else if (Array.isArray(first)) {
      const lastMsg = first[first.length - 1];
      rawOutput = typeof lastMsg?.content === 'string' ? lastMsg.content : '';
    }

    if (!rawOutput) {
      throw new Error('WebGPU ONNX pipeline returned empty output.');
    }

    const rawJson = extractDirectiveJson(rawOutput);
    const latencyMs = Math.max(0, Math.round(performance.now() - start));

    return {
      rawJson,
      backend: this.id,
      latencyMs,
      modelName: this.modelId,
    };
  }
}
