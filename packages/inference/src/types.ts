export type InferenceBackendId =
  | 'android-native'
  | 'local-llama'
  | 'browser-gguf'
  | 'browser-onnx'
  | 'wasm-fallback';

export interface InferenceRequest {
  prompt: string;
  systemPrompt: string;
  userPrompt: string;
}

export interface InferenceResult {
  rawJson: string;
  backend: InferenceBackendId;
  latencyMs: number;
  modelName: string;
}

export interface BackendStatus {
  id: InferenceBackendId;
  label: string;
  available: boolean;
  ready: boolean;
  detail: string;
}

export interface InferenceProvider {
  readonly id: InferenceBackendId;
  readonly label: string;
  checkStatus(): Promise<BackendStatus>;
  generate(req: InferenceRequest): Promise<InferenceResult>;
}

export interface NullfunkAndroidBridge {
  generateDirective: (req: InferenceRequest) => string | Promise<string>;
  isReady?: () => boolean | Promise<boolean>;
  getModelName?: () => string;
  modelName?: string;
}
