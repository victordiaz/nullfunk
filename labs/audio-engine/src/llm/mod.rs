//! LLM backends for composing `MusicPattern` JSON and autonomous `DjDirective` JSON:
//! - `Offline`: Local Distil Labs fine-tuned SLM served via `llama-server` (loopback only, zero internet).
//! - `Gemini`: Google DeepMind Gemini API (online teacher / live hybrid comparison mode).

use crate::engine::generator::{LiveGenre, RADIO_STATIONS};
use crate::schema::{DjDirective, MusicPattern};
use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Canonical 14-station NULLFUNK NF-01 FM band map shared across Distil Labs training data,
/// system prompt, and live radio steering.
pub fn canonical_frequency_for_genre(genre: LiveGenre) -> f32 {
    match genre {
        LiveGenre::Ambient => 88.1,
        LiveGenre::Classical => 89.7,
        LiveGenre::LofiHiphop => 91.3,
        LiveGenre::Jazz => 92.8,
        LiveGenre::BerlinTechno => 94.2,
        LiveGenre::DubTechno => 95.6,
        LiveGenre::AcidHouse => 97.1,
        LiveGenre::House => 98.5,
        LiveGenre::MelodicTechno => 100.1,
        LiveGenre::Synthwave => 101.7,
        LiveGenre::Rock => 103.2,
        LiveGenre::Trap => 104.8,
        LiveGenre::Dubstep => 106.3,
        LiveGenre::DrumAndBass => 107.7,
    }
}

/// Format the unified two-line user prompt shared between `distil/dj_train.jsonl` and live serving.
pub fn format_dj_user_prompt(current_state_summary: &str, prompt: &str) -> String {
    let state = current_state_summary.trim();
    let state_line = if state.starts_with("State:") {
        state.to_string()
    } else {
        format!("State: {state}")
    };
    let req = prompt.trim();
    if req.starts_with("Request:") {
        format!("{state_line}\n{req}")
    } else {
        format!("{state_line}\nRequest: {req}")
    }
}

/// Exact system prompt matching `distil/job_description.json::task_description` verbatim for NULLFUNK NF-01 Autonomous Radio DJ.
pub const DJ_SYSTEM_PROMPT: &str = r#"You are NULLFUNK NF-01, an autonomous post-apocalyptic FM radio DJ running 100% offline inside a weathered hardware radio-synth. Given the current radio state and a listener request (or AUTO-DJ SHIFT cue) formatted as:
State: <freq> MHz | <genre> | <bpm> BPM | <key> | energy=<e> | weather=<w>
Request: <survivor prompt or AUTO-DJ SHIFT cue>
output a single raw JSON DjDirective object that steers the endless procedural Rust audio engine.

Strict schema (ALL 17 fields required):
{
  "station_name": string (non-empty, <= 64 chars, evocative wasteland FM callsign),
  "dj_log": string (non-empty, <= 200 chars, short human, haunting, understated in-world shortwave transmission; NEVER mention BPM, filter cutoff, resonance, Hz, or synth/DSP terms),
  "genre": one of "berlin-techno" | "acid-house" | "melodic-techno" | "dub-techno" | "house" | "lofi-hiphop" | "dubstep" | "trap" | "drum-and-bass" | "synthwave" | "rock" | "jazz" | "classical" | "ambient",
  "frequency_mhz": float (87.5..=108.0),
  "bpm": integer (55..=180, authentic for the chosen genre),
  "key": string (e.g. "F minor", "C major", "D dorian", "E phrygian", "F lydian", "C mixolydian", "A minor pentatonic", "Eb major"),
  "energy": float (0.0..=1.0),
  "mutation_rate": float (0.0..=1.0, how aggressively the procedural engine evolves patterns),
  "filter_mode": "low_pass" | "high_pass" | "band_pass" | "notch",
  "filter_cutoff": float (80.0..=18000.0, Hz),
  "filter_resonance": float (0.0..=0.85),
  "radio_static": float (0.0..=1.0, FM white-noise & crackle level),
  "tape_wear": float (0.0..=1.0, wow/flutter and analog saturation),
  "delay_mix": float (0.0..=1.0),
  "reverb_mix": float (0.0..=1.0),
  "transition_bars": integer (1..=8, smooth crossfade duration in bars),
  "muted_roles": array of zero or more of "drums" | "bass" | "chords" | "pad" | "arp" | "lead" | "dub-stab"
}

DJ rules:
- Honor explicit listener requests for genre, mood, modal color, breakdowns, static/tape wear, or muted roles; for tactical edits on the current station, preserve frequency_mhz and genre.
- For AUTO-DJ SHIFT prompts, make smooth, musically coherent transitions in BPM, key, energy, and frequency_mhz rather than jarring random jumps.
- Keep frequency_mhz aligned with the canonical 14-station NULLFUNK band map (88.1 ambient, 89.7 classical, 91.3 lofi-hiphop, 92.8 jazz, 94.2 berlin-techno, 95.6 dub-techno, 97.1 acid-house, 98.5 house, 100.1 melodic-techno, 101.7 synthwave, 103.2 rock, 104.8 trap, 106.3 dubstep, 107.7 drum-and-bass) unless a specific frequency is requested.
- Write dj_log like a lonely, gentle shortwave operator keeping watch (WALL-E meets late-night pirate radio): grounded in weather, batteries, rooftops, and quiet companionship, never narrating technical parameters.
- Output ONLY the raw JSON object. No markdown code fences, no commentary, no extra keys."#;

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

    let user_content = format_dj_user_prompt(current_state_summary, prompt);
    let payload = OpenAiChatRequest {
        model: &model,
        temperature: 0.35,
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

    let user_content = format_dj_user_prompt(current_state_summary, prompt);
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

    let freq = canonical_frequency_for_genre(st.genre);
    DjDirective {
        station_name: st.name.to_string(),
        dj_log: format!("[LOCAL HEURISTIC] {:.1} MHz {} — {msg}", freq, st.name),
        genre: st.genre.as_str().to_string(),
        frequency_mhz: freq,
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

/// Prompt-aware offline DJ directive builder so natural-language requests immediately steer
/// genre, modal scale (`dorian`, `lydian`, `phrygian`, `pentatonic`), mood/filter, space/reverb,
/// tape warmth, tempo, and muted stems even when `llama-server` is not running.
pub fn directive_from_prompt(prompt: &str, seed: u64, current_mhz: f32) -> DjDirective {
    let lower = prompt.trim().to_lowercase();
    if lower.is_empty() || lower.starts_with("autonomous 8-bar") {
        return autonomous_fallback_directive(seed, current_mhz);
    }

    // 1. Choose genre/station from prompt, or keep the currently tuned station
    let explicit_genre = if lower.contains("ambient")
        || lower.contains("drone")
        || lower.contains("sleep")
    {
        Some(crate::engine::generator::LiveGenre::Ambient)
    } else if lower.contains("lofi")
        || lower.contains("lo-fi")
        || lower.contains("hip")
        || lower.contains("chill")
    {
        Some(crate::engine::generator::LiveGenre::LofiHiphop)
    } else if lower.contains("jazz") || lower.contains("bossa") || lower.contains("sax") {
        Some(crate::engine::generator::LiveGenre::Jazz)
    } else if lower.contains("dubstep") {
        Some(crate::engine::generator::LiveGenre::Dubstep)
    } else if lower.contains("dub") {
        Some(crate::engine::generator::LiveGenre::DubTechno)
    } else if lower.contains("classic")
        || lower.contains("baroque")
        || lower.contains("chamber")
        || lower.contains("harp")
    {
        Some(crate::engine::generator::LiveGenre::Classical)
    } else if lower.contains("melodic") {
        Some(crate::engine::generator::LiveGenre::MelodicTechno)
    } else if lower.contains("synthwave") || lower.contains("retro") || lower.contains("80s") {
        Some(crate::engine::generator::LiveGenre::Synthwave)
    } else if lower.contains("acid") {
        Some(crate::engine::generator::LiveGenre::AcidHouse)
    } else if lower.contains("house") {
        Some(crate::engine::generator::LiveGenre::House)
    } else if lower.contains("dnb") || lower.contains("drum and bass") || lower.contains("jungle") {
        Some(crate::engine::generator::LiveGenre::DrumAndBass)
    } else if lower.contains("trap") {
        Some(crate::engine::generator::LiveGenre::Trap)
    } else if lower.contains("rock") || lower.contains("indie") {
        Some(crate::engine::generator::LiveGenre::Rock)
    } else if lower.contains("techno") {
        Some(crate::engine::generator::LiveGenre::BerlinTechno)
    } else {
        None
    };

    let (current_genre, _, _) = crate::engine::generator::station_for_frequency(current_mhz);
    let genre = explicit_genre.unwrap_or(current_genre);
    let st = crate::engine::generator::station_info_for_genre(genre);

    // 2. Mood / brightness
    let dark = lower.contains("dark")
        || lower.contains("deep")
        || lower.contains("muffled")
        || lower.contains("underwater")
        || lower.contains("bunker")
        || lower.contains("noir")
        || lower.contains("melanchol");
    let bright = lower.contains("bright")
        || lower.contains("sunny")
        || lower.contains("shimmer")
        || lower.contains("crystal")
        || lower.contains("open")
        || lower.contains("uplift")
        || lower.contains("sparkl");

    let mut energy: f32 = if dark {
        0.38
    } else if bright {
        0.74
    } else {
        0.54
    };
    let filter_cutoff = if dark {
        1_150.0
    } else if bright {
        12_500.0
    } else {
        4_800.0
    };
    let filter_resonance = if dark { 0.24 } else { 0.14 };

    // 3. Space / reverb / delay / rain
    let vast = lower.contains("vast")
        || lower.contains("cathedral")
        || lower.contains("space")
        || lower.contains("reverb")
        || lower.contains("dreamy")
        || lower.contains("ethereal")
        || lower.contains("rain")
        || lower.contains("storm")
        || lower.contains("fog");
    let dry = lower.contains("dry")
        || lower.contains("tight")
        || lower.contains("punchy")
        || lower.contains("close")
        || lower.contains("minimal");

    let reverb_mix = if vast {
        0.68
    } else if dry {
        0.12
    } else {
        0.38
    };
    let delay_mix = if vast {
        0.44
    } else if dry {
        0.10
    } else {
        0.26
    };

    // 4. Tape wear & static
    let dusty = lower.contains("tape")
        || lower.contains("vinyl")
        || lower.contains("dust")
        || lower.contains("cassette")
        || lower.contains("warm")
        || lower.contains("nostalg");
    let clean = lower.contains("clean") || lower.contains("crisp") || lower.contains("hifi");
    let tape_wear = if dusty {
        0.38
    } else if clean {
        0.04
    } else {
        0.16
    };
    let radio_static = if lower.contains("static") || lower.contains("interference") {
        0.18
    } else {
        0.0
    };

    // 5. Tempo feel
    let mut bpm = i32::from(genre.default_bpm());
    if lower.contains("slow")
        || lower.contains("downtempo")
        || lower.contains("sleep")
        || lower.contains("meditat")
    {
        bpm -= 14;
        energy = (energy - 0.14).max(0.20);
    } else if lower.contains("fast")
        || lower.contains("driving")
        || lower.contains("energetic")
        || lower.contains("intense")
    {
        bpm += 12;
        energy = (energy + 0.18).min(0.95);
    }
    let bpm = bpm.clamp(55, 180) as u16;

    // 6. Modal scale override if requested in prompt
    let root = st.default_key.split_whitespace().next().unwrap_or("F");
    let key = if lower.contains("dorian") {
        format!("{root} dorian")
    } else if lower.contains("phrygian") {
        format!("{root} phrygian")
    } else if lower.contains("lydian") {
        format!("{root} lydian")
    } else if lower.contains("mixolydian") {
        format!("{root} mixolydian")
    } else if lower.contains("pentatonic") {
        format!("{root} minor pentatonic")
    } else if lower.contains("major") {
        format!("{root} major")
    } else {
        st.default_key.to_string()
    };

    // 7. Stem muting requests
    let mut muted_roles = Vec::new();
    if lower.contains("no drums")
        || lower.contains("drop drums")
        || lower.contains("without drums")
        || lower.contains("beatless")
    {
        muted_roles.push("drums".to_string());
    }
    if lower.contains("no bass") || lower.contains("drop bass") {
        muted_roles.push("bass".to_string());
    }

    let freq = canonical_frequency_for_genre(genre);
    let summary_prompt: String = prompt.trim().chars().take(80).collect();
    DjDirective {
        station_name: st.name.to_string(),
        dj_log: format!(
            "[LOCAL DJ] {:.1} MHz {} · {} · \"{summary_prompt}\"",
            freq, st.name, key
        ),
        genre: genre.as_str().to_string(),
        frequency_mhz: freq,
        bpm,
        key,
        energy,
        mutation_rate: if lower.contains("evolving")
            || lower.contains("chaos")
            || lower.contains("varied")
        {
            0.78
        } else {
            0.52
        },
        filter_mode: "low_pass".to_string(),
        filter_cutoff,
        filter_resonance,
        radio_static,
        tape_wear,
        delay_mix,
        reverb_mix,
        transition_bars: 2,
        muted_roles,
    }
    .clamped()
}

/// Extract an explicit instrument/sample swap hint from a natural-language prompt,
/// returning `(target_role, instrument_or_sample_name)`.
pub fn extract_instrument_hint(prompt: &str) -> Option<(&'static str, &'static str)> {
    let lower = prompt.to_lowercase();
    if lower.contains("flute") || lower.contains("recorder") {
        Some(("lead", "baroque-flute"))
    } else if lower.contains("marimba") {
        Some(("arp", "marimba"))
    } else if lower.contains("chime") {
        Some(("arp", "hand-chimes"))
    } else if lower.contains("glockenspiel") || lower.contains("music box") {
        Some(("arp", "glockenspiel"))
    } else if lower.contains("sax") {
        Some(("lead", "tenor-sax"))
    } else if lower.contains("harp") {
        Some(("chords", "concert-harp"))
    } else if lower.contains("kalimba") {
        Some(("arp", "kenya-kalimba"))
    } else if lower.contains("piano") {
        Some(("chords", "upright-piano"))
    } else if lower.contains("rhodes") || lower.contains("epiano") {
        Some(("chords", "fm-rhodes"))
    } else if lower.contains("organ") {
        Some(("pad", "pipe-organ-pad"))
    } else if lower.contains("wine glass") || lower.contains("glass") {
        Some(("pad", "wine-glasses"))
    } else if lower.contains("karplus") || lower.contains("guitar") || lower.contains("pluck") {
        Some(("arp", "acoustic_pluck"))
    } else {
        None
    }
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

    #[test]
    fn directive_from_prompt_steers_mood_mode_and_instruments() {
        let d = directive_from_prompt(
            "dark rainy D dorian lo-fi with baroque flute and no drums",
            7,
            95.1,
        );
        assert!(d.validate().is_ok());
        assert_eq!(d.genre, "lofi-hiphop");
        assert!(d.key.contains("dorian"));
        assert!(d.filter_cutoff < 2_000.0);
        assert!(d.reverb_mix >= 0.60);
        assert!(d.muted_roles.iter().any(|r| r == "drums"));
        assert_eq!(
            extract_instrument_hint("add baroque flute melody"),
            Some(("lead", "baroque-flute"))
        );
        assert_eq!(
            extract_instrument_hint("warm marimba plucks"),
            Some(("arp", "marimba"))
        );
    }

    #[test]
    fn dj_system_prompt_matches_distil_job_description_verbatim() {
        let path = if std::path::Path::new("distil/job_description.json").exists() {
            std::path::PathBuf::from("distil/job_description.json")
        } else {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../distil/job_description.json")
        };
        let raw = std::fs::read_to_string(&path).expect("distil/job_description.json must exist");
        let parsed: serde_json::Value = serde_json::from_str(&raw).expect("valid JSON");
        let task_desc = parsed
            .get("task_description")
            .and_then(|v| v.as_str())
            .expect("task_description string");
        assert_eq!(
            DJ_SYSTEM_PROMPT, task_desc,
            "DJ_SYSTEM_PROMPT must match distil/job_description.json::task_description verbatim"
        );
    }

    #[test]
    fn format_dj_user_prompt_matches_train_format() {
        let formatted = format_dj_user_prompt(
            "94.2 MHz | berlin-techno | 132 BPM | F minor | energy=0.78 | weather=cold-fog",
            "It's 3 AM and I can't sleep",
        );
        assert_eq!(
            formatted,
            "State: 94.2 MHz | berlin-techno | 132 BPM | F minor | energy=0.78 | weather=cold-fog\nRequest: It's 3 AM and I can't sleep"
        );
    }
}
