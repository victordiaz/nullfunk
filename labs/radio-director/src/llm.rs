//! Distil Labs Autonomous DJ SLM client (`127.0.0.1:8080/v1/chat/completions`, loopback-only).
//!
//! Uses the exact train-aligned `DJ_SYSTEM_PROMPT` and structured `State: ...\nRequest: ...`
//! format with low temperature (`0.35`) and strict `5s` timeout.

use crate::schema::DjDirective;
use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Exact train-aligned system prompt matching `distil/job_description.json` and `labs/audio-engine`.
pub const DJ_SYSTEM_PROMPT: &str = r#"You are NULLFUNK NF-01, an autonomous post-apocalyptic underground FM radio DJ and live synthesizer director. Given a listener request (or autonomous shift trigger) and the current radio station state, output a single raw JSON DjDirective object that steers the endless generative audio engine.

Strict schema:
{
  "station_name": string (non-empty, <= 64 chars, evocative salvage/post-apocalyptic station name),
  "dj_log": string (non-empty, <= 200 chars, short atmospheric post-apocalyptic DJ broadcast transmission),
  "genre": "berlin-techno" | "acid-house" | "melodic-techno" | "dub-techno" | "house" | "lofi-hiphop" | "dubstep" | "trap" | "drum-and-bass" | "synthwave" | "rock" | "jazz" | "classical" | "ambient",
  "frequency_mhz": number (87.5..=108.0),
  "bpm": integer (55..=180 matching the chosen genre),
  "key": string (non-empty musical key e.g. "F minor", "C major"),
  "energy": number (0.0..=1.0),
  "mutation_rate": number (0.0..=1.0),
  "filter_mode": "low_pass" | "high_pass" | "band_pass" | "notch",
  "filter_cutoff": number (80.0..=18000.0),
  "filter_resonance": number (0.0..=0.85),
  "radio_static": number (0.0..=1.0),
  "tape_wear": number (0.0..=1.0),
  "delay_mix": number (0.0..=1.0),
  "reverb_mix": number (0.0..=1.0),
  "transition_bars": integer (1..=8),
  "muted_roles": array of subset of ["drums","bass","chords","pad","arp","lead","dub-stab"]
}

Rules:
- Match frequency_mhz, bpm, key, filter, and texture to the requested mood and genre.
- Keep dj_log evocative, concise, and in-character as a solar-powered bunker pirate radio AI.
- Output ONLY the raw JSON object. No markdown fences, no commentary."#;

pub const DEFAULT_SLM_ENDPOINT: &str = "http://127.0.0.1:8080/v1/chat/completions";
pub const DEFAULT_SLM_MODEL: &str = "nullfunk-dj-0.8b";
pub const SLM_TEMPERATURE: f32 = 0.35;
pub const SLM_TIMEOUT_SECS: u64 = 20;

/// Format the exact train-aligned user message for the 0.8B SLM:
/// `State: <freq> MHz | <genre> | <bpm> BPM | <key> | energy=<e> | weather=<w>\nRequest: <prompt>`
pub fn format_slm_user_prompt(
    freq_mhz: f32,
    genre: &str,
    bpm: u16,
    key: &str,
    energy: f32,
    weather: &str,
    request: &str,
) -> String {
    format!(
        "State: {freq_mhz:.1} MHz | {genre} | {bpm} BPM | {key} | energy={energy:.2} | weather={weather}\nRequest: {}",
        request.trim()
    )
}

/// Security control: offline SLM inference strictly permits loopback endpoints only.
pub fn is_loopback_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("http://") else {
        return false;
    };
    let host_port = rest.split('/').next().unwrap_or("");
    if let Some(after) = host_port.strip_prefix("[::1]") {
        return after.is_empty() || after.starts_with(':');
    }
    let host = host_port.split(':').next().unwrap_or("");
    matches!(host, "127.0.0.1" | "localhost")
}

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    temperature: f32,
    messages: Vec<ChatMessage<'a>>,
}

#[derive(Serialize)]
struct ChatMessage<'a> {
    role: &'a str,
    content: &'a str,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ChatMessageContent,
}

#[derive(Deserialize)]
struct ChatMessageContent {
    content: String,
}

#[derive(Debug, Clone)]
pub struct SlmClient {
    endpoint: String,
    model: String,
    client: Client,
}

impl SlmClient {
    pub fn from_env() -> Result<Self> {
        let endpoint =
            std::env::var("LLAMA_SERVER_URL").unwrap_or_else(|_| DEFAULT_SLM_ENDPOINT.to_string());
        let model = std::env::var("LLAMA_MODEL").unwrap_or_else(|_| DEFAULT_SLM_MODEL.to_string());
        Self::new(endpoint, model)
    }

    pub fn new(endpoint: String, model: String) -> Result<Self> {
        if !is_loopback_url(&endpoint) {
            bail!(
                "Refusing non-loopback SLM endpoint '{endpoint}' (expected http://127.0.0.1 or http://localhost)"
            );
        }
        let client = Client::builder()
            .timeout(Duration::from_secs(SLM_TIMEOUT_SECS))
            .build()
            .context("failed to build loopback HTTP client")?;
        Ok(Self {
            endpoint,
            model,
            client,
        })
    }

    #[allow(dead_code)]
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    /// Query the local `llama-server` and return a strictly validated & clamped `DjDirective`.
    pub async fn request_directive(&self, user_prompt: &str) -> Result<DjDirective> {
        let payload = ChatRequest {
            model: &self.model,
            temperature: SLM_TEMPERATURE,
            messages: vec![
                ChatMessage {
                    role: "system",
                    content: DJ_SYSTEM_PROMPT,
                },
                ChatMessage {
                    role: "user",
                    content: user_prompt,
                },
            ],
        };

        let resp = self
            .client
            .post(&self.endpoint)
            .json(&payload)
            .send()
            .await
            .with_context(|| {
                format!(
                    "failed to reach local llama-server at {} (timeout {}s)",
                    self.endpoint, SLM_TIMEOUT_SECS
                )
            })?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            bail!("llama-server returned HTTP {status}: {body}");
        }

        let parsed: ChatResponse = resp
            .json()
            .await
            .context("failed to decode llama-server response JSON")?;
        let content = parsed
            .choices
            .first()
            .map(|c| c.message.content.as_str())
            .context("llama-server returned no choices")?;

        let directive = DjDirective::parse_and_validate(content)
            .context("SLM output failed DjDirective validation")?;
        Ok(directive.clamped())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_guard_allows_local_and_blocks_remote() {
        assert!(is_loopback_url("http://127.0.0.1:8080/v1/chat/completions"));
        assert!(is_loopback_url("http://localhost:8080/v1/chat/completions"));
        assert!(is_loopback_url("http://[::1]:8080/v1/chat/completions"));
        assert!(!is_loopback_url(
            "https://api.openai.com/v1/chat/completions"
        ));
        assert!(!is_loopback_url(
            "http://192.168.1.10:8080/v1/chat/completions"
        ));
        assert!(!is_loopback_url("http://127.0.0.1.evil.com/v1/chat"));
    }

    #[test]
    fn formats_exact_train_aligned_user_prompt() {
        let prompt = format_slm_user_prompt(
            94.2,
            "berlin-techno",
            132,
            "F minor",
            0.78,
            "AshRain",
            "can't sleep, keep it warm",
        );
        assert_eq!(
            prompt,
            "State: 94.2 MHz | berlin-techno | 132 BPM | F minor | energy=0.78 | weather=AshRain\nRequest: can't sleep, keep it warm"
        );
    }
}
