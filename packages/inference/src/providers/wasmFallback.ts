import { extractDirectiveJson } from '../jsonExtract.ts';
import type {
  BackendStatus,
  InferenceProvider,
  InferenceRequest,
  InferenceResult,
} from '../types.ts';

export type DirectOfflineFn = (prompt: string) => string;

export class WasmFallbackProvider implements InferenceProvider {
  readonly id = 'wasm-fallback' as const;
  readonly label = 'Offline WASM DJ Engine';

  private readonly directOffline: DirectOfflineFn;
  private readonly modelName: string;

  constructor(directOffline: DirectOfflineFn, modelName = 'nullfunk-wasm-deterministic') {
    this.directOffline = directOffline;
    this.modelName = modelName;
  }

  async checkStatus(): Promise<BackendStatus> {
    return {
      id: this.id,
      label: this.label,
      available: true,
      ready: true,
      detail: 'Always-ready deterministic offline DJ engine (0ms, zero network).',
    };
  }

  async generate(req: InferenceRequest): Promise<InferenceResult> {
    const start = performance.now();
    const rawOutput = this.directOffline(req.prompt);
    const rawJson = extractDirectiveJson(rawOutput);
    const latencyMs = Math.max(0, Math.round(performance.now() - start));

    return {
      rawJson,
      backend: this.id,
      latencyMs,
      modelName: this.modelName,
    };
  }
}
