import { AndroidNativeProvider } from './providers/androidNative.ts';
import {
  BrowserGgufProvider,
  BrowserOnnxProvider,
  type BrowserGgufOptions,
  type BrowserOnnxOptions,
} from './providers/browserLocal.ts';
import { LocalLlamaProvider, type LocalLlamaOptions } from './providers/localLlama.ts';
import { WasmFallbackProvider, type DirectOfflineFn } from './providers/wasmFallback.ts';
import type {
  BackendStatus,
  InferenceBackendId,
  InferenceProvider,
  InferenceRequest,
  InferenceResult,
} from './types.ts';

export type PreferredBackend = InferenceBackendId | 'auto';

export interface FallbackEvent {
  failedBackend: InferenceBackendId;
  error: unknown;
  nextBackend?: InferenceBackendId;
}

export interface InferenceOrchestratorOptions {
  /** Custom ordered provider list. If omitted, default NULLFUNK priority order is created. */
  providers?: InferenceProvider[];
  /** Callback wrapping `nullfunk-wasm`'s `direct_offline(prompt)` for the guaranteed fallback tier. */
  directOffline?: DirectOfflineFn;
  /** Options for the default `LocalLlamaProvider`. */
  localLlama?: LocalLlamaOptions;
  /** Options for the default `BrowserGgufProvider`. */
  browserGguf?: BrowserGgufOptions;
  /** Options for the default `BrowserOnnxProvider`. */
  browserOnnx?: BrowserOnnxOptions;
  /** Pin a specific backend or use `'auto'` priority order (default `'auto'`). */
  preferredBackend?: PreferredBackend;
  /** Optional observer invoked when a higher-tier backend fails and falls back. */
  onFallback?: (event: FallbackEvent) => void;
}

export class InferenceOrchestrator {
  private readonly providers: InferenceProvider[];
  private preferredBackend: PreferredBackend;
  private readonly onFallback?: (event: FallbackEvent) => void;
  private cachedStatuses: BackendStatus[] = [];

  constructor(options: InferenceOrchestratorOptions = {}) {
    if (options.providers && options.providers.length > 0) {
      this.providers = [...options.providers];
    } else {
      const defaults: InferenceProvider[] = [
        new AndroidNativeProvider(),
        new LocalLlamaProvider(options.localLlama),
        new BrowserGgufProvider(options.browserGguf),
        new BrowserOnnxProvider(options.browserOnnx),
      ];
      if (options.directOffline) {
        defaults.push(new WasmFallbackProvider(options.directOffline));
      }
      this.providers = defaults;
    }

    this.preferredBackend = options.preferredBackend ?? 'auto';
    this.onFallback = options.onFallback;
  }

  getPreferredBackend(): PreferredBackend {
    return this.preferredBackend;
  }

  setPreferredBackend(backend: PreferredBackend): void {
    this.preferredBackend = backend;
  }

  getProviders(): readonly InferenceProvider[] {
    return this.providers;
  }

  getProvider(id: InferenceBackendId): InferenceProvider | undefined {
    return this.providers.find((p) => p.id === id);
  }

  getCachedStatuses(): readonly BackendStatus[] {
    return this.cachedStatuses;
  }

  async refreshStatuses(): Promise<BackendStatus[]> {
    const statuses = await Promise.all(
      this.providers.map(async (provider): Promise<BackendStatus> => {
        try {
          return await provider.checkStatus();
        } catch (err) {
          const message = err instanceof Error ? err.message : String(err);
          return {
            id: provider.id,
            label: provider.label,
            available: false,
            ready: false,
            detail: `Status probe failed: ${message}`,
          };
        }
      })
    );
    this.cachedStatuses = statuses;
    return statuses;
  }

  async generate(req: InferenceRequest): Promise<InferenceResult> {
    const orderedCandidates = this.buildCandidateOrder();
    const errors: Array<{ backend: InferenceBackendId; error: unknown }> = [];

    for (let i = 0; i < orderedCandidates.length; i++) {
      const provider = orderedCandidates[i];
      const isFallback = provider.id === 'wasm-fallback';
      const isPinnedTarget = this.preferredBackend !== 'auto' && provider.id === this.preferredBackend;

      // For non-fallback, non-pinned providers in auto mode, check availability first
      if (!isFallback && !isPinnedTarget) {
        let status: BackendStatus;
        try {
          status = await provider.checkStatus();
          this.updateCachedStatus(status);
        } catch {
          continue;
        }
        if (!status.available || !status.ready) {
          continue;
        }
      }

      try {
        return await provider.generate(req);
      } catch (err) {
        errors.push({ backend: provider.id, error: err });
        const nextProvider = orderedCandidates[i + 1];
        this.onFallback?.({
          failedBackend: provider.id,
          error: err,
          nextBackend: nextProvider?.id,
        });
      }
    }

    const summary = errors
      .map(({ backend, error }) => `${backend}: ${error instanceof Error ? error.message : String(error)}`)
      .join('; ');
    throw new Error(`All inference backends failed (${summary || 'no providers configured'}).`);
  }

  private buildCandidateOrder(): InferenceProvider[] {
    if (this.preferredBackend === 'auto') {
      return [...this.providers];
    }

    const pinned = this.providers.find((p) => p.id === this.preferredBackend);
    const rest = this.providers.filter((p) => p.id !== this.preferredBackend);
    return pinned ? [pinned, ...rest] : [...this.providers];
  }

  private updateCachedStatus(status: BackendStatus): void {
    const idx = this.cachedStatuses.findIndex((s) => s.id === status.id);
    if (idx >= 0) {
      this.cachedStatuses[idx] = status;
    } else {
      this.cachedStatuses.push(status);
    }
  }
}
