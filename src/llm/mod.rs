//! LLM backends for composing `MusicPattern` JSON:
//! - `Offline`: Local Distil Labs fine-tuned SLM served via `llama-server` (loopback only, zero internet).
//! - `Gemini`: Google DeepMind Gemini API (online teacher / live hybrid comparison mode).

use crate::schema::MusicPattern;
use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Exact system prompt matching `distil/job_description.json`.
pub const COMPOSER_SYSTEM_PROMPT: &str = r#"You are an offline real-time MIDI music composer engine. Given a musical prompt (genre, mood, optional BPM, key, or instrumentation), compose a complete, musically coherent multi-track MIDI loop as a single raw JSON object.

Strict schema:
{
  "title": string,
  "style": lowercase-kebab-case string,
  "bpm": integer (60..180 matching the genre; honor user BPM if specified),
  "key": string (e.g. "F minor", "C major"; honor user key if specified),
  "bars": integer (2 or 4),
  "steps_per_bar": 16,
  "tracks": [
    {
      "name": string,
      "instrument": "drums" | "bass" | "chords" | "lead" | "pad" | "arp",
      "channel": integer (0..15; MUST be 9 for drums),
      "notes": [
        { "step": integer (0..bars*16-1), "pitch": integer (0..127), "velocity": integer (1..127), "duration_steps": integer (1..32) }
      ]
    }
  ]
}

Musical rules:
- Include 3 to 4 tracks (typically drums, bass, chords/pad, and optional lead/arp).
- Drums track MUST have instrument "drums", channel 9, and use General MIDI drum pitches: 36 (kick), 38 (snare), 39 (clap), 42 (closed hi-hat), 46 (open hi-hat), 51 (ride).
- Bass notes should be in MIDI range 28..55; chords/pad in 48..76; lead/arp in 60..88.
- All pitched notes must stay strictly in the chosen musical key/scale and form a realistic chord progression and groove for the requested style.
- Output ONLY the raw JSON object. No markdown fences, no commentary."#;

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Backend {
    Offline,
    Gemini,
}

#[derive(Serialize)]
struct OpenAiChatRequest<'a> {
    model: &'a str,
    temperature: f32,
    messages: Vec<OpenAiMessage<'a>>,
}

#[derive(Serialize)]
struct OpenAiMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Deserialize)]
struct OpenAiChatResponse {
    choices: Vec<OpenAiChoice>,
}

#[derive(Deserialize)]
struct OpenAiChoice {
    message: OpenAiMessageContent,
}

#[derive(Deserialize)]
struct OpenAiMessageContent {
    content: String,
}

/// Generate a validated `MusicPattern` from the local offline Distil Labs SLM (`llama-server`).
pub async fn generate_offline(prompt: &str) -> Result<MusicPattern> {
    let url = std::env::var("LLAMA_SERVER_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8080/v1/chat/completions".to_string());
    let model = std::env::var("LLAMA_MODEL").unwrap_or_else(|_| "distil-midi-slm".to_string());

    // Security control: offline mode only permits loopback endpoints.
    if !is_loopback_url(&url) {
        bail!(
            "Refusing non-loopback LLAMA_SERVER_URL '{url}' in offline mode (expected http://127.0.0.1 or http://localhost)"
        );
    }

    let client = Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .context("failed to build HTTP client")?;

    let payload = OpenAiChatRequest {
        model: &model,
        temperature: 0.7,
        messages: vec![
            OpenAiMessage {
                role: "system",
                content: COMPOSER_SYSTEM_PROMPT,
            },
            OpenAiMessage {
                role: "user",
                content: prompt,
            },
        ],
    };

    let resp = client
        .post(&url)
        .json(&payload)
        .send()
        .await
        .with_context(|| format!("failed to reach local llama-server at {url} — is it running?"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        bail!("llama-server returned HTTP {status}: {body}");
    }

    let parsed: OpenAiChatResponse = resp
        .json()
        .await
        .context("failed to decode llama-server response JSON")?;
    let content = parsed
        .choices
        .first()
        .map(|c| c.message.content.as_str())
        .context("llama-server returned no choices")?;

    MusicPattern::parse_and_validate(content)
        .context("offline SLM output failed MusicPattern validation")
}

#[derive(Serialize)]
struct GeminiRequest<'a> {
    #[serde(rename = "systemInstruction")]
    system_instruction: GeminiContent<'a>,
    contents: Vec<GeminiContent<'a>>,
    #[serde(rename = "generationConfig")]
    generation_config: GeminiGenerationConfig<'a>,
}

#[derive(Serialize)]
struct GeminiContent<'a> {
    parts: Vec<GeminiPart<'a>>,
}

#[derive(Serialize)]
struct GeminiPart<'a> {
    text: &'a str,
}

#[derive(Serialize)]
struct GeminiGenerationConfig<'a> {
    temperature: f32,
    #[serde(rename = "responseMimeType")]
    response_mime_type: &'a str,
    #[serde(rename = "thinkingConfig")]
    thinking_config: GeminiThinkingConfig,
}

#[derive(Serialize)]
struct GeminiThinkingConfig {
    #[serde(rename = "thinkingBudget")]
    thinking_budget: u32,
}

#[derive(Deserialize)]
struct GeminiResponse {
    candidates: Option<Vec<GeminiCandidate>>,
}

#[derive(Deserialize)]
struct GeminiCandidate {
    content: GeminiResponseContent,
}

#[derive(Deserialize)]
struct GeminiResponseContent {
    parts: Vec<GeminiResponsePart>,
}

#[derive(Deserialize)]
struct GeminiResponsePart {
    text: Option<String>,
}

/// Generate a validated `MusicPattern` using Google Gemini (online live core path / teacher baseline).
pub async fn generate_gemini(prompt: &str) -> Result<MusicPattern> {
    let api_key = std::env::var("GEMINI_API_KEY")
        .context("GEMINI_API_KEY is not set (add it to .env for --backend gemini)")?;
    if api_key.trim().is_empty() {
        bail!("GEMINI_API_KEY is empty");
    }
    let model = std::env::var("GEMINI_MODEL").unwrap_or_else(|_| "gemini-3.8-flash".to_string());
    let url =
        format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent");

    let client = Client::builder()
        .timeout(Duration::from_secs(120))
        .build()
        .context("failed to build HTTP client")?;

    let payload = GeminiRequest {
        system_instruction: GeminiContent {
            parts: vec![GeminiPart {
                text: COMPOSER_SYSTEM_PROMPT,
            }],
        },
        contents: vec![GeminiContent {
            parts: vec![GeminiPart { text: prompt }],
        }],
        generation_config: GeminiGenerationConfig {
            temperature: 0.7,
            response_mime_type: "application/json",
            thinking_config: GeminiThinkingConfig { thinking_budget: 0 },
        },
    };

    let resp = client
        .post(&url)
        .header("x-goog-api-key", api_key)
        .json(&payload)
        .send()
        .await
        .context("failed to call Google Gemini API")?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        bail!("Gemini API returned HTTP {status}: {body}");
    }

    let parsed: GeminiResponse = resp
        .json()
        .await
        .context("failed to decode Gemini API response")?;
    let content = parsed
        .candidates
        .as_deref()
        .and_then(|c| c.first())
        .and_then(|c| c.content.parts.first())
        .and_then(|p| p.text.as_deref())
        .context("Gemini API returned no text content")?;

    MusicPattern::parse_and_validate(content)
        .context("Gemini output failed MusicPattern validation")
}

fn is_loopback_url(url: &str) -> bool {
    url.starts_with("http://127.0.0.1")
        || url.starts_with("http://localhost")
        || url.starts_with("http://[::1]")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_loopback_urls() {
        assert!(is_loopback_url("http://127.0.0.1:8080/v1/chat/completions"));
        assert!(is_loopback_url("http://localhost:8080/v1/chat/completions"));
        assert!(!is_loopback_url(
            "https://api.openai.com/v1/chat/completions"
        ));
    }
}
