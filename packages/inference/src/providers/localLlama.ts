import { extractDirectiveJson } from '../jsonExtract.ts';
import type {
  BackendStatus,
  InferenceProvider,
  InferenceRequest,
  InferenceResult,
} from '../types.ts';

export interface LocalLlamaOptions {
  /** Base URL of llama-server (default '/api/llm' for Vite proxy, or e.g. 'http://127.0.0.1:8080'). */
  baseUrl?: string;
  /** Model identifier sent in chat/completions requests. */
  modelName?: string;
  /** Timeout in ms for GET /health checks (default 1500ms). */
  healthTimeoutMs?: number;
  /** Timeout in ms for POST /v1/chat/completions (default 20000ms). */
  requestTimeoutMs?: number;
  /** Sampling temperature (default 0.35). */
  temperature?: number;
  /** Maximum tokens to generate (default 320). */
  maxTokens?: number;
  /** Optional custom fetch implementation (useful for testing). */
  fetchFn?: typeof fetch;
}

interface ChatCompletionResponse {
  model?: string;
  choices?: Array<{
    message?: {
      content?: string | null;
      reasoning_content?: string | null;
    };
  }>;
}

interface HealthResponse {
  status?: string;
}

export class LocalLlamaProvider implements InferenceProvider {
  readonly id = 'local-llama' as const;
  readonly label = 'Local llama-server';

  private readonly baseUrl: string;
  private readonly modelName: string;
  private readonly healthTimeoutMs: number;
  private readonly requestTimeoutMs: number;
  private readonly temperature: number;
  private readonly maxTokens: number;
  private readonly fetchFn?: typeof fetch;

  constructor(options: LocalLlamaOptions = {}) {
    const rawBase = options.baseUrl ?? '/api/llm';
    this.baseUrl = rawBase.replace(/\/+$/, '');
    this.modelName = options.modelName ?? 'nullfunk-dj-local';
    this.healthTimeoutMs = options.healthTimeoutMs ?? 1500;
    this.requestTimeoutMs = options.requestTimeoutMs ?? 20000;
    this.temperature = options.temperature ?? 0.35;
    this.maxTokens = options.maxTokens ?? 320;
    this.fetchFn = options.fetchFn;
  }

  private resolveFetch(): typeof fetch {
    const fn = this.fetchFn ?? globalThis.fetch;
    if (typeof fn !== 'function') {
      throw new Error('fetch is not available in this environment.');
    }
    return fn;
  }

  private async fetchWithTimeout(
    url: string,
    init: RequestInit,
    timeoutMs: number
  ): Promise<Response> {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), timeoutMs);
    try {
      return await this.resolveFetch()(url, {
        ...init,
        signal: controller.signal,
      });
    } finally {
      clearTimeout(timer);
    }
  }

  async checkStatus(): Promise<BackendStatus> {
    const healthUrl = `${this.baseUrl}/health`;
    try {
      const res = await this.fetchWithTimeout(
        healthUrl,
        { method: 'GET', headers: { Accept: 'application/json' } },
        this.healthTimeoutMs
      );

      if (res.ok) {
        let data: HealthResponse | null = null;
        try {
          data = (await res.json()) as HealthResponse;
        } catch {
          data = null;
        }
        if (!data || typeof data.status !== 'string') {
          return {
            id: this.id,
            label: this.label,
            available: false,
            ready: false,
            detail: `Endpoint ${healthUrl} did not return llama-server JSON health status.`,
          };
        }
        return {
          id: this.id,
          label: this.label,
          available: true,
          ready: true,
          detail: `llama-server ${data.status} (${this.baseUrl}).`,
        };
      }

      if (res.status === 503) {
        return {
          id: this.id,
          label: this.label,
          available: true,
          ready: false,
          detail: `llama-server at ${this.baseUrl} is loading model (HTTP 503).`,
        };
      }

      return {
        id: this.id,
        label: this.label,
        available: false,
        ready: false,
        detail: `llama-server health check failed (HTTP ${res.status}).`,
      };
    } catch (err) {
      const message =
        err instanceof Error && err.name === 'AbortError'
          ? `Health check timed out after ${this.healthTimeoutMs}ms.`
          : err instanceof Error
            ? err.message
            : String(err);

      return {
        id: this.id,
        label: this.label,
        available: false,
        ready: false,
        detail: `llama-server unreachable at ${this.baseUrl}: ${message}`,
      };
    }
  }

  async generate(req: InferenceRequest): Promise<InferenceResult> {
    const url = `${this.baseUrl}/v1/chat/completions`;
    const start = performance.now();

    const payload = {
      model: this.modelName,
      messages: [
        { role: 'system', content: req.systemPrompt },
        { role: 'user', content: req.userPrompt },
      ],
      temperature: this.temperature,
      max_tokens: this.maxTokens,
      chat_template_kwargs: {
        enable_thinking: false,
      },
    };

    const res = await this.fetchWithTimeout(
      url,
      {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          Accept: 'application/json',
        },
        body: JSON.stringify(payload),
      },
      this.requestTimeoutMs
    );

    if (!res.ok) {
      const errorText = await res.text().catch(() => '');
      throw new Error(
        `llama-server returned HTTP ${res.status}${errorText ? `: ${errorText.slice(0, 200)}` : ''}`
      );
    }

    const data = (await res.json()) as ChatCompletionResponse;
    const message = data.choices?.[0]?.message;
    const content =
      (typeof message?.content === 'string' && message.content.trim().length > 0
        ? message.content
        : message?.reasoning_content) ?? '';

    if (!content) {
      throw new Error('llama-server returned an empty completion.');
    }

    const rawJson = extractDirectiveJson(content);
    const latencyMs = Math.max(0, Math.round(performance.now() - start));

    return {
      rawJson,
      backend: this.id,
      latencyMs,
      modelName: data.model || this.modelName,
    };
  }
}
