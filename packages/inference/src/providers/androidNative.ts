import { extractDirectiveJson } from '../jsonExtract.ts';
import type {
  BackendStatus,
  InferenceProvider,
  InferenceRequest,
  InferenceResult,
  NullfunkAndroidBridge,
} from '../types.ts';

function getAndroidBridge(): NullfunkAndroidBridge | undefined {
  const g = globalThis as typeof globalThis & {
    NullfunkAndroid?: NullfunkAndroidBridge;
  };
  const bridge = g.NullfunkAndroid;
  if (bridge && typeof bridge.generateDirective === 'function') {
    return bridge;
  }
  return undefined;
}

export class AndroidNativeProvider implements InferenceProvider {
  readonly id = 'android-native' as const;
  readonly label = 'Android Native SLM';

  async checkStatus(): Promise<BackendStatus> {
    const bridge = getAndroidBridge();
    if (!bridge) {
      return {
        id: this.id,
        label: this.label,
        available: false,
        ready: false,
        detail: 'Android WebView bridge (NullfunkAndroid) not detected.',
      };
    }

    let ready = true;
    if (typeof bridge.isReady === 'function') {
      try {
        ready = Boolean(await bridge.isReady());
      } catch {
        ready = false;
      }
    }

    return {
      id: this.id,
      label: this.label,
      available: true,
      ready,
      detail: ready
        ? 'Android native on-device SLM bridge is ready.'
        : 'Android native bridge detected, but model is not loaded yet.',
    };
  }

  async generate(req: InferenceRequest): Promise<InferenceResult> {
    const bridge = getAndroidBridge();
    if (!bridge) {
      throw new Error('Android native bridge (NullfunkAndroid) is not available.');
    }

    const start = performance.now();
    const rawOutput = await bridge.generateDirective(req);
    const rawJson = extractDirectiveJson(rawOutput);
    const latencyMs = Math.max(0, Math.round(performance.now() - start));

    const modelName =
      (typeof bridge.getModelName === 'function' ? bridge.getModelName() : bridge.modelName) ||
      'android-native-slm';

    return {
      rawJson,
      backend: this.id,
      latencyMs,
      modelName,
    };
  }
}
