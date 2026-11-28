//! LLM backends for composing `MusicPattern` JSON and autonomous `DjDirective` JSON:
//! - `Offline`: Local Distil Labs fine-tuned SLM served via `llama-server` (loopback only, zero internet).
//! - `Gemini`: Google DeepMind Gemini API (online teacher / live hybrid comparison mode).

use crate::engine::generator::RADIO_STATIONS;
use crate::schema::{DjDirective, MusicPattern};
use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Exact system prompt matching `distil/job_description.json` for NULLFUNK NF-01 Autonomous Radio DJ.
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

/// Request a validated `DjDirective` from the local offline Distil Labs SLM (`llama-server`).
pub async fn dj_direct_offline(prompt: &str, current_state_summary: &str) -> Result<DjDirective> {
    let url = std::env::var("LLAMA_SERVER_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8080/v1/chat/completions".to_string());
    let model = std::env::var("LLAMA_MODEL").unwrap_or_else(|_| "distil-dj-slm".to_string());

    if !is_loopback_url(&url) {
        bail!(
            "Refusing non-loopback LLAMA_SERVER_URL '{url}' in offline mode (expected http://127.0.0.1 or http://localhost)"
        );
    }

    let client = Client::builder()
        .timeout(Duration::from_secs(45))
        .build()
        .context("failed to build HTTP client")?;

    let user_content = format!(
        "Current radio state: {current_state_summary}\nListener / Auto-DJ request: {prompt}"
    );
    let payload = OpenAiChatRequest {
        model: &model,
        temperature: 0.75,
        messages: vec![
            OpenAiMessage {
                role: "system",
                content: DJ_SYSTEM_PROMPT,
            },
            OpenAiMessage {
                role: "user",
                content: &user_content,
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

    DjDirective::parse_and_validate(content)
        .context("offline SLM output failed DjDirective validation")
}

/// Request a validated `DjDirective` from Google Gemini (online hybrid DJ mode).
pub async fn dj_direct_gemini(prompt: &str, current_state_summary: &str) -> Result<DjDirective> {
    let api_key = std::env::var("GEMINI_API_KEY")
        .context("GEMINI_API_KEY is not set (add it to .env for --backend gemini)")?;
    if api_key.trim().is_empty() {
        bail!("GEMINI_API_KEY is empty");
    }
    let model = std::env::var("GEMINI_MODEL").unwrap_or_else(|_| "gemini-3.8-flash".to_string());
    let url =
        format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent");

    let client = Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .context("failed to build HTTP client")?;

    let user_content = format!(
        "Current radio state: {current_state_summary}\nListener / Auto-DJ request: {prompt}"
    );
    let payload = GeminiRequest {
        system_instruction: GeminiContent {
            parts: vec![GeminiPart {
                text: DJ_SYSTEM_PROMPT,
            }],
        },
        contents: vec![GeminiContent {
            parts: vec![GeminiPart {
                text: &user_content,
            }],
        }],
        generation_config: GeminiGenerationConfig {
            temperature: 0.75,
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

    DjDirective::parse_and_validate(content).context("Gemini output failed DjDirective validation")
}

/// Deterministic zero-LLM fallback Auto-DJ directive so autonomous radio shifting works
/// seamlessly even before `llama-server` is started. Clearly labeled `[LOCAL HEURISTIC]`.
pub fn autonomous_fallback_directive(seed: u64, current_mhz: f32) -> DjDirective {
    let mut h = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;

    // Pick a station distinct from the current frequency
    let len = RADIO_STATIONS.len();
    let mut idx = (h as usize) % len;
    if (RADIO_STATIONS[idx].frequency_mhz - current_mhz).abs() < 0.5 {
        idx = (idx + 3) % len;
    }
    let st = &RADIO_STATIONS[idx];

    let transmissions = [
        "Solar capacitor charged. Sweeping dial to salvage repeater.",
        "Ionosphere clearing over Sector 04. Locking new carrier.",
        "Dust storm interference detected — shifting frequency band.",
        "Emergency tape deck engaged. Signal stabilized on backup relay.",
        "Bunker telemetry nominal. Drifting into midnight broadcast.",
    ];
    let msg = transmissions[((h >> 8) as usize) % transmissions.len()];
    let energy = (0.38 + ((h >> 16) % 58) as f32 / 100.0).clamp(0.25, 0.95);
    let mutation_rate = (0.35 + ((h >> 24) % 50) as f32 / 100.0).clamp(0.20, 0.85);
    let cutoff = (1_800.0 + ((h >> 32) % 100) as f32 * 130.0).clamp(800.0, 16_000.0);
    let resonance = (0.12 + ((h >> 40) % 38) as f32 / 100.0).clamp(0.05, 0.55);
    let radio_static = (0.08 + ((h >> 44) % 24) as f32 / 100.0).clamp(0.05, 0.35);
    let tape_wear = (0.12 + ((h >> 48) % 35) as f32 / 100.0).clamp(0.08, 0.50);
    let delay_mix = (0.22 + ((h >> 52) % 36) as f32 / 100.0).clamp(0.15, 0.65);
    let reverb_mix = (0.20 + ((h >> 56) % 38) as f32 / 100.0).clamp(0.15, 0.65);
    let bpm_offset = ((h % 7) as i16) - 3;
    let bpm = (st.genre.default_bpm() as i16 + bpm_offset).clamp(55, 180) as u16;

    DjDirective {
        station_name: st.name.to_string(),
        dj_log: format!(
            "[LOCAL HEURISTIC] {:.1} MHz {} — {msg}",
            st.frequency_mhz, st.name
        ),
        genre: st.genre.as_str().to_string(),
        frequency_mhz: st.frequency_mhz,
        bpm,
        key: st.default_key.to_string(),
        energy,
        mutation_rate,
        filter_mode: "low_pass".to_string(),
        filter_cutoff: cutoff,
        filter_resonance: resonance,
        radio_static,
        tape_wear,
        delay_mix,
        reverb_mix,
        transition_bars: 4,
        muted_roles: Vec::new(),
    }
    .clamped()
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

    #[test]
    fn autonomous_fallback_directives_always_validate() {
        for seed in 0..20u64 {
            let d = autonomous_fallback_directive(seed, 95.1);
            assert!(
                d.validate().is_ok(),
                "seed {seed} failed: {:?}",
                d.validate()
            );
            assert!(d.dj_log.contains("[LOCAL HEURISTIC]"));
        }
    }
}
