/**
 * Extracts and validates the first balanced JSON object from raw LLM output.
 *
 * Handles:
 * - Qwen3 / Qwen3.5 `<think>...</think>` reasoning blocks
 * - Markdown fenced blocks (```json ... ``` or ``` ... ```)
 * - Leading/trailing commentary text
 * - Braces appearing inside JSON string literals
 */
export function extractDirectiveJson(raw: string): string {
  if (typeof raw !== 'string') {
    throw new Error('Directive output must be a string.');
  }

  // 1. Strip complete <think>...</think> blocks (case-insensitive, multiline)
  let cleaned = raw.replace(/<think>[\s\S]*?<\/think>/gi, '');

  // If an unclosed <think> tag remains before JSON or at the start, strip up to any
  // closing fence or leave only text after the unclosed tag if no JSON precedes it.
  if (/<think>/i.test(cleaned)) {
    cleaned = cleaned.replace(/<think>[\s\S]*$/i, '');
  }

  cleaned = cleaned.trim();

  // 2. If a markdown code fence is present, prefer the fenced content first
  const fenceMatch = cleaned.match(/```(?:json)?\s*([\s\S]*?)```/i);
  if (fenceMatch && fenceMatch[1]) {
    cleaned = fenceMatch[1].trim();
  } else {
    // Strip stray leading/trailing code fences if unmatched
    cleaned = cleaned
      .replace(/^```(?:json)?\s*/i, '')
      .replace(/\s*```$/i, '')
      .trim();
  }

  // 3. Extract the first balanced `{ ... }` object, respecting JSON strings and escapes
  const startIdx = cleaned.indexOf('{');
  if (startIdx === -1) {
    throw new Error('No JSON object found in directive output.');
  }

  let depth = 0;
  let inString = false;
  let escaped = false;
  let endIdx = -1;

  for (let i = startIdx; i < cleaned.length; i++) {
    const ch = cleaned[i];

    if (inString) {
      if (escaped) {
        escaped = false;
      } else if (ch === '\\') {
        escaped = true;
      } else if (ch === '"') {
        inString = false;
      }
      continue;
    }

    if (ch === '"') {
      inString = true;
    } else if (ch === '{') {
      depth++;
    } else if (ch === '}') {
      depth--;
      if (depth === 0) {
        endIdx = i;
        break;
      }
    }
  }

  if (endIdx === -1) {
    throw new Error('Unbalanced JSON braces in directive output.');
  }

  const candidate = cleaned.slice(startIdx, endIdx + 1).trim();

  // 4. Validate JSON syntax and ensure it parses to a plain object
  let parsed: unknown;
  try {
    parsed = JSON.parse(candidate);
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err);
    throw new Error(`Invalid JSON in directive output: ${message}`);
  }

  if (parsed === null || typeof parsed !== 'object' || Array.isArray(parsed)) {
    throw new Error('Directive JSON must be a JSON object.');
  }

  return candidate;
}
