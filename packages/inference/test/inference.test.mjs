import test from 'node:test';
import assert from 'node:assert/strict';

import {
  AndroidNativeProvider,
  BrowserGgufProvider,
  BrowserOnnxProvider,
  InferenceOrchestrator,
  LocalLlamaProvider,
  WasmFallbackProvider,
  extractDirectiveJson,
} from '../src/index.ts';

const SAMPLE_DIRECTIVE = {
  station_name: 'BUNKER 04 // BERLIN DUST',
  dj_log: 'Dust storm clearing over Sector 4. Locking 132 BPM hypnotic techno.',
  genre: 'berlin-techno',
  frequency_mhz: 94.2,
  bpm: 132,
  key: 'F minor',
  energy: 0.78,
  mutation_rate: 0.45,
  filter_mode: 'low_pass',
  filter_cutoff: 4200.0,
  filter_resonance: 0.35,
  radio_static: 0.12,
  tape_wear: 0.25,
  delay_mix: 0.38,
  reverb_mix: 0.3,
  transition_bars: 4,
  muted_roles: [],
};

const SAMPLE_DIRECTIVE_JSON = JSON.stringify(SAMPLE_DIRECTIVE);

const SAMPLE_REQUEST = {
  prompt: 'dark berlin techno in a dust storm',
  systemPrompt: 'Output only valid DjDirective JSON.',
  userPrompt: 'dark berlin techno in a dust storm',
};

test('extractDirectiveJson handles raw JSON, <think> blocks, markdown fences, and trailing text', () => {
  // 1. Raw JSON
  assert.deepEqual(JSON.parse(extractDirectiveJson(SAMPLE_DIRECTIVE_JSON)), SAMPLE_DIRECTIVE);

  // 2. Qwen3 / Qwen3.5 <think>...</think> prefix (including braces inside think)
  const withThink = `<think>
Let's pick {berlin-techno} at 132 BPM and low_pass filter.
</think>
${SAMPLE_DIRECTIVE_JSON}`;
  assert.deepEqual(JSON.parse(extractDirectiveJson(withThink)), SAMPLE_DIRECTIVE);

  // 3. Markdown fenced JSON
  const withFence = `Here is the next transmission:
\`\`\`json
${SAMPLE_DIRECTIVE_JSON}
\`\`\`
End of transmission.`;
  assert.deepEqual(JSON.parse(extractDirectiveJson(withFence)), SAMPLE_DIRECTIVE);

  // 4. Trailing text & braces inside JSON string values
  const withBracesInString = JSON.stringify({
    ...SAMPLE_DIRECTIVE,
    dj_log: 'Signal {sector-4} stabilized -> locking groove.',
  });
  const noisy = `Transmission: ${withBracesInString} -- tuned cleanly!`;
  assert.equal(
    JSON.parse(extractDirectiveJson(noisy)).dj_log,
    'Signal {sector-4} stabilized -> locking groove.'
  );

  // 5. Invalid inputs throw
  assert.throws(() => extractDirectiveJson('no json here'), /No JSON object found/);
  assert.throws(() => extractDirectiveJson('{ "bpm": 132'), /Unbalanced JSON braces/);
  assert.throws(() => extractDirectiveJson('{ bpm: 132 }'), /Invalid JSON/);
  assert.throws(() => extractDirectiveJson('<think>never finished'), /No JSON object found/);
});

test('LocalLlamaProvider queries /health and /v1/chat/completions with Qwen3.5 parameters', async () => {
  const seenRequests = [];

  const mockFetch = async (url, init = {}) => {
    seenRequests.push({ url: String(url), init });

    if (String(url).endsWith('/health')) {
      return new Response(JSON.stringify({ status: 'ok' }), {
        status: 200,
        headers: { 'Content-Type': 'application/json' },
      });
    }

    if (String(url).endsWith('/v1/chat/completions')) {
      const body = JSON.parse(String(init.body));
      assert.equal(body.temperature, 0.35);
      assert.equal(body.max_tokens, 320);
      assert.deepEqual(body.chat_template_kwargs, { enable_thinking: false });
      assert.equal(body.messages.length, 2);
      assert.equal(body.messages[0].role, 'system');
      assert.equal(body.messages[1].role, 'user');

      return new Response(
        JSON.stringify({
          model: 'qwen3.5-0.8b-nullfunk',
          choices: [
            {
              message: {
                content: `<think>thinking...</think>\n\`\`\`json\n${SAMPLE_DIRECTIVE_JSON}\n\`\`\``,
              },
            },
          ],
        }),
        {
          status: 200,
          headers: { 'Content-Type': 'application/json' },
        }
      );
    }

    return new Response('Not Found', { status: 404 });
  };

  const provider = new LocalLlamaProvider({
    baseUrl: '/api/llm',
    fetchFn: mockFetch,
  });

  const status = await provider.checkStatus();
  assert.equal(status.id, 'local-llama');
  assert.equal(status.available, true);
  assert.equal(status.ready, true);

  const result = await provider.generate(SAMPLE_REQUEST);
  assert.equal(result.backend, 'local-llama');
  assert.equal(result.modelName, 'qwen3.5-0.8b-nullfunk');
  assert.equal(typeof result.latencyMs, 'number');
  assert.deepEqual(JSON.parse(result.rawJson), SAMPLE_DIRECTIVE);
  assert.equal(seenRequests.length, 2);
  assert.equal(seenRequests[0].url, '/api/llm/health');
  assert.equal(seenRequests[1].url, '/api/llm/v1/chat/completions');
});

test('InferenceOrchestrator seamlessly falls back to wasm-fallback when local-llama is unreachable', async () => {
  const unreachableFetch = async () => {
    throw new Error('connect ECONNREFUSED 127.0.0.1:8080');
  };

  const orchestrator = new InferenceOrchestrator({
    localLlama: {
      baseUrl: 'http://127.0.0.1:8080',
      healthTimeoutMs: 500,
      fetchFn: unreachableFetch,
    },
    directOffline: (prompt) =>
      JSON.stringify({
        ...SAMPLE_DIRECTIVE,
        dj_log: `Offline fallback for: ${prompt}`,
      }),
  });

  const statuses = await orchestrator.refreshStatuses();
  const llamaStatus = statuses.find((s) => s.id === 'local-llama');
  const wasmStatus = statuses.find((s) => s.id === 'wasm-fallback');
  assert.equal(llamaStatus?.available, false);
  assert.equal(llamaStatus?.ready, false);
  assert.equal(wasmStatus?.available, true);
  assert.equal(wasmStatus?.ready, true);

  const result = await orchestrator.generate(SAMPLE_REQUEST);
  assert.equal(result.backend, 'wasm-fallback');
  assert.equal(result.modelName, 'nullfunk-wasm-deterministic');
  assert.match(JSON.parse(result.rawJson).dj_log, /Offline fallback for: dark berlin techno/);
});

test('InferenceOrchestrator falls back to wasm-fallback when a ready higher-tier backend errors during generate', async () => {
  const fallbackEvents = [];

  const flakyLlama = new LocalLlamaProvider({
    baseUrl: 'http://127.0.0.1:8080',
    fetchFn: async (url) => {
      if (String(url).endsWith('/health')) {
        return new Response(JSON.stringify({ status: 'ok' }), { status: 200 });
      }
      return new Response('Internal Server Error', { status: 500 });
    },
  });

  const orchestrator = new InferenceOrchestrator({
    providers: [
      flakyLlama,
      new WasmFallbackProvider(() => SAMPLE_DIRECTIVE_JSON),
    ],
    onFallback: (ev) => fallbackEvents.push(ev),
  });

  const result = await orchestrator.generate(SAMPLE_REQUEST);
  assert.equal(result.backend, 'wasm-fallback');
  assert.deepEqual(JSON.parse(result.rawJson), SAMPLE_DIRECTIVE);
  assert.equal(fallbackEvents.length, 1);
  assert.equal(fallbackEvents[0].failedBackend, 'local-llama');
  assert.equal(fallbackEvents[0].nextBackend, 'wasm-fallback');
});

test('AndroidNativeProvider and BrowserLocal providers report honest statuses', async () => {
  const android = new AndroidNativeProvider();
  const androidStatus = await android.checkStatus();
  assert.equal(androidStatus.available, false);
  assert.equal(androidStatus.ready, false);

  const gguf = new BrowserGgufProvider();
  const ggufStatus = await gguf.checkStatus();
  assert.equal(ggufStatus.id, 'browser-gguf');
  assert.equal(ggufStatus.ready, false);
  assert.match(ggufStatus.detail, /Qwen3\.5 hybrid SSM GGUF/);

  const onnx = new BrowserOnnxProvider();
  const onnxStatus = await onnx.checkStatus();
  assert.equal(onnxStatus.id, 'browser-onnx');
  assert.equal(onnxStatus.ready, false);
  assert.match(onnxStatus.detail, /Qwen3-0\.6B/);
});
