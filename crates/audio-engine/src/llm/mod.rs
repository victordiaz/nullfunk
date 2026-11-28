//! LLM backends for composing `MusicPattern` JSON and autonomous `DjDirective` JSON:
//! - `Offline`: Local Distil Labs fine-tuned SLM served via `llama-server` (loopback only, zero internet).
//! - `Gemini`: Google DeepMind Gemini API (online teacher / live hybrid comparison mode).

use crate::engine::generator::LiveGenre;
use crate::schema::{DjDirective, MusicPattern};
use anyhow::{Context, Result, bail};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Legacy FM frequency helper retained for optional backward compatibility with FM dial callers.
#[allow(dead_code)]
pub fn canonical_frequency_for_genre(genre: LiveGenre) -> f32 {
    match genre.as_str() {
        "ambient" => 88.1,
        "dark-ambient" => 88.6,
        "drone" => 89.1,
        "classical" => 89.7,
        "neo-classical" => 90.4,
        "lofi-hiphop" => 91.3,
        "jazz" => 92.8,
        "bossa-nova" => 93.3,
        "soul-funk" => 93.7,
        "berlin-techno" => 94.2,
        "minimal-techno" => 94.9,
        "dub-techno" => 95.6,
        "reggae-dub" => 96.3,
        "acid-house" => 97.1,
        "downtempo" => 97.8,
        "house" => 98.5,
        "deep-house" => 99.1,
        "afrobeat" => 99.6,
        "melodic-techno" => 100.1,
        "synthwave" => 101.7,
        "vaporwave" => 102.2,
        "shoegaze" => 102.7,
        "rock" => 103.2,
        "post-rock" => 103.9,
        "trap" => 104.8,
        "dubstep" => 106.3,
        "liquid-dnb" => 107.1,
        "drum-and-bass" => 107.7,
        _ => 95.1,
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
pub const DJ_SYSTEM_PROMPT: &str = r#"You are NULLFUNK NF-01, an autonomous post-apocalyptic radio-synth DJ running 100% offline inside a weathered hardware receiver. Given the current radio state and a listener request (or AUTO-DJ SHIFT cue) formatted as:
State: <genre> | <bpm> BPM | <key> | energy=<e> | weather=<w>
Request: <synesthetic vibe, emotional scene, tactical edit, or AUTO-DJ SHIFT cue>
output a single raw JSON DjDirective object that steers the endless procedural Rust audio engine.

Strict schema (ALL 16 fields required, no frequency_mhz):
{
  "station_name": string (non-empty, <= 64 chars, evocative wasteland callsign),
  "dj_log": string (non-empty, <= 200 chars, short human, haunting, understated in-world shortwave transmission; NEVER mention BPM, filter cutoff, resonance, Hz, or synth/DSP terms),
  "genre": one of "ambient" | "dark-ambient" | "drone" | "classical" | "neo-classical" | "lofi-hiphop" | "jazz" | "bossa-nova" | "soul-funk" | "reggae-dub" | "downtempo" | "afrobeat" | "berlin-techno" | "minimal-techno" | "dub-techno" | "acid-house" | "house" | "deep-house" | "melodic-techno" | "synthwave" | "vaporwave" | "shoegaze" | "post-rock" | "rock" | "trap" | "dubstep" | "drum-and-bass" | "liquid-dnb",
  "bpm": integer (55..=180, authentic for the chosen genre),
  "key": string (e.g. "F minor", "C major", "D dorian", "E phrygian", "F lydian", "C mixolydian", "A minor pentatonic", "Eb major"),
  "energy": float (0.0..=1.0),
  "mutation_rate": float (0.0..=1.0, how aggressively the procedural engine evolves patterns),
  "filter_mode": "low_pass" | "high_pass" | "band_pass" | "notch",
  "filter_cutoff": float (80.0..=18000.0, Hz),
  "filter_resonance": float (0.0..=0.85),
  "radio_static": float (0.0..=1.0, signal noise & crackle level),
  "tape_wear": float (0.0..=1.0, wow/flutter and analog saturation),
  "delay_mix": float (0.0..=1.0),
  "reverb_mix": float (0.0..=1.0),
  "transition_bars": integer (1..=8, smooth crossfade duration in bars),
  "muted_roles": array of zero or more of "drums" | "bass" | "chords" | "pad" | "arp" | "lead" | "dub-stab"
}

DJ rules:
- Translate abstract synesthetic prompts (e.g. "salty green", "velvet rust", "burnt honey", "spicy berlin", "fresh and nice"), emotional survivor scenes, and weather cues into the best-fitting genre, modal key, tempo, filter shape, space, and tape wear.
- Honor explicit listener requests for genre, mood, modal color, breakdowns, static/tape wear, or muted roles; for tactical edits on the current channel, preserve genre.
- For AUTO-DJ SHIFT prompts, make smooth, musically coherent transitions in genre, BPM, key, and energy rather than jarring random jumps.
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

struct GenreMeta {
    slug: &'static str,
    station_name: &'static str,
    default_bpm: u16,
    default_key: &'static str,
}

const GENRE_CATALOG: &[GenreMeta] = &[
    GenreMeta {
        slug: "ambient",
        station_name: "DRIFTWOOD // ASH AMBIENT",
        default_bpm: 68,
        default_key: "F lydian",
    },
    GenreMeta {
        slug: "dark-ambient",
        station_name: "SUB-LEVEL 09 // BLACK VAULT",
        default_bpm: 62,
        default_key: "E phrygian",
    },
    GenreMeta {
        slug: "drone",
        station_name: "TURBINE HALL // STEADY COIL",
        default_bpm: 58,
        default_key: "D minor",
    },
    GenreMeta {
        slug: "classical",
        station_name: "CONSERVATORY RUIN // CHAMBER",
        default_bpm: 84,
        default_key: "D minor",
    },
    GenreMeta {
        slug: "neo-classical",
        station_name: "WINTER ARCHIVE // FELT KEYS",
        default_bpm: 78,
        default_key: "F lydian",
    },
    GenreMeta {
        slug: "lofi-hiphop",
        station_name: "RUSTY TAPE // LO-FI SHELTER",
        default_bpm: 82,
        default_key: "D dorian",
    },
    GenreMeta {
        slug: "jazz",
        station_name: "VELVET BUNKER // SMOKE JAZZ",
        default_bpm: 108,
        default_key: "D dorian",
    },
    GenreMeta {
        slug: "bossa-nova",
        station_name: "VERANDA RELAY // SOUTH COAST",
        default_bpm: 116,
        default_key: "C major",
    },
    GenreMeta {
        slug: "soul-funk",
        station_name: "COPPER GROOVE // ROOFTOP DECK",
        default_bpm: 106,
        default_key: "C mixolydian",
    },
    GenreMeta {
        slug: "reggae-dub",
        station_name: "HARBOR KING // SPRING ECHO",
        default_bpm: 76,
        default_key: "A minor",
    },
    GenreMeta {
        slug: "downtempo",
        station_name: "TIMBERLINE // MIST RELAY",
        default_bpm: 92,
        default_key: "D dorian",
    },
    GenreMeta {
        slug: "afrobeat",
        station_name: "RED DUST // COURTYARD PULSE",
        default_bpm: 114,
        default_key: "C mixolydian",
    },
    GenreMeta {
        slug: "berlin-techno",
        station_name: "BUNKER 04 // BERLIN DUST",
        default_bpm: 134,
        default_key: "F minor",
    },
    GenreMeta {
        slug: "minimal-techno",
        station_name: "CLEAN ROOM // SECTOR 07",
        default_bpm: 126,
        default_key: "A minor",
    },
    GenreMeta {
        slug: "dub-techno",
        station_name: "SUB-BASEMENT // DUB ECHO",
        default_bpm: 118,
        default_key: "F minor",
    },
    GenreMeta {
        slug: "acid-house",
        station_name: "ACID REACTOR // 303 SECTOR",
        default_bpm: 128,
        default_key: "E phrygian",
    },
    GenreMeta {
        slug: "house",
        station_name: "SOLAR ROOFTOP // WAREHOUSE",
        default_bpm: 122,
        default_key: "C major",
    },
    GenreMeta {
        slug: "deep-house",
        station_name: "VELVET CELLAR // DEEP RELAY",
        default_bpm: 120,
        default_key: "D dorian",
    },
    GenreMeta {
        slug: "melodic-techno",
        station_name: "HORIZON RELAY // VIOLET BAND",
        default_bpm: 126,
        default_key: "A minor",
    },
    GenreMeta {
        slug: "synthwave",
        station_name: "NEON WASTELAND // OUTRUN 84",
        default_bpm: 112,
        default_key: "A minor",
    },
    GenreMeta {
        slug: "vaporwave",
        station_name: "PLAZA ATRIUM // VHS DREAM",
        default_bpm: 84,
        default_key: "Eb major",
    },
    GenreMeta {
        slug: "shoegaze",
        station_name: "CLOUD DECK // HAZE WALL",
        default_bpm: 110,
        default_key: "F lydian",
    },
    GenreMeta {
        slug: "post-rock",
        station_name: "WATCHTOWER // WIDE HORIZON",
        default_bpm: 98,
        default_key: "D minor",
    },
    GenreMeta {
        slug: "rock",
        station_name: "IRON BRIDGE // GRIT ROCK",
        default_bpm: 124,
        default_key: "E minor",
    },
    GenreMeta {
        slug: "trap",
        station_name: "CONCRETE SUB // 808 TRAP",
        default_bpm: 140,
        default_key: "G minor",
    },
    GenreMeta {
        slug: "dubstep",
        station_name: "FAULTLINE // WOBBLE DUB",
        default_bpm: 140,
        default_key: "A minor pentatonic",
    },
    GenreMeta {
        slug: "drum-and-bass",
        station_name: "SOLAR FLARE // BREAKCORE DNB",
        default_bpm: 172,
        default_key: "D minor",
    },
    GenreMeta {
        slug: "liquid-dnb",
        station_name: "OVERPASS // LIQUID RELAY",
        default_bpm: 170,
        default_key: "F lydian",
    },
];

fn genre_meta_by_slug(slug: &str) -> &'static GenreMeta {
    GENRE_CATALOG
        .iter()
        .find(|g| g.slug == slug)
        .unwrap_or(&GENRE_CATALOG[12])
}

/// Deterministic zero-LLM fallback Auto-DJ directive so autonomous radio shifting works
/// seamlessly even before `llama-server` is started. Clearly labeled `[LOCAL HEURISTIC]`.
pub fn autonomous_fallback_directive(seed: u64, current_mhz: f32) -> DjDirective {
    let mut h = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;

    let (current_genre, _, _) = crate::engine::generator::station_for_frequency(current_mhz);
    let len = GENRE_CATALOG.len();
    let mut idx = (h as usize) % len;
    if GENRE_CATALOG[idx].slug == current_genre.as_str() {
        idx = (idx + 3) % len;
    }
    let st = &GENRE_CATALOG[idx];

    let transmissions = [
        "Solar capacitor charged. Drifting into a fresh salvage transmission.",
        "Ionosphere clearing over Sector 04. Locking new carrier.",
        "Dust storm interference detected — shifting mood across the relay.",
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
    let bpm = (st.default_bpm as i16 + bpm_offset).clamp(55, 180) as u16;

    DjDirective {
        station_name: st.station_name.to_string(),
        dj_log: format!("[LOCAL HEURISTIC] {} — {msg}", st.station_name),
        genre: st.slug.to_string(),
        frequency_mhz: None,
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
/// genre (all 28 canonical slugs), modal scale (`dorian`, `lydian`, `phrygian`, `pentatonic`),
/// mood/filter, space/reverb, tape warmth, tempo, and muted stems even when `llama-server` is not running.
pub fn directive_from_prompt(prompt: &str, seed: u64, current_mhz: f32) -> DjDirective {
    let lower = prompt.trim().to_lowercase();
    if lower.is_empty() || lower.starts_with("autonomous 8-bar") {
        return autonomous_fallback_directive(seed, current_mhz);
    }

    // 1. Choose genre from prompt (specific slugs checked before broader families), or keep current
    let explicit_slug: Option<&'static str> = if lower.contains("dark-ambient")
        || lower.contains("dark ambient")
    {
        Some("dark-ambient")
    } else if lower.contains("drone") {
        Some("drone")
    } else if lower.contains("ambient") || lower.contains("sleep") {
        Some("ambient")
    } else if lower.contains("neo-classical")
        || lower.contains("neoclassical")
        || lower.contains("neo classical")
    {
        Some("neo-classical")
    } else if lower.contains("lofi") || lower.contains("lo-fi") || lower.contains("hip") {
        Some("lofi-hiphop")
    } else if lower.contains("classic")
        || (lower.contains("baroque") && !lower.contains("flute"))
        || lower.contains("chamber")
        || lower.contains("harp")
    {
        Some("classical")
    } else if lower.contains("bossa") {
        Some("bossa-nova")
    } else if lower.contains("soul") || lower.contains("funk") {
        Some("soul-funk")
    } else if lower.contains("reggae") {
        Some("reggae-dub")
    } else if lower.contains("downtempo")
        || lower.contains("trip-hop")
        || lower.contains("triphop")
        || lower.contains("chill")
    {
        Some("downtempo")
    } else if lower.contains("afrobeat") || lower.contains("afro") {
        Some("afrobeat")
    } else if lower.contains("jazz") || lower.contains("sax") {
        Some("jazz")
    } else if lower.contains("minimal-techno") || lower.contains("minimal techno") {
        Some("minimal-techno")
    } else if lower.contains("dubstep") {
        Some("dubstep")
    } else if lower.contains("dub-techno") || lower.contains("dub techno") || lower.contains("dub")
    {
        Some("dub-techno")
    } else if lower.contains("melodic") {
        Some("melodic-techno")
    } else if lower.contains("acid") {
        Some("acid-house")
    } else if lower.contains("deep-house") || lower.contains("deep house") {
        Some("deep-house")
    } else if lower.contains("house") {
        Some("house")
    } else if lower.contains("vaporwave") || lower.contains("vapor") || lower.contains("vhs") {
        Some("vaporwave")
    } else if lower.contains("synthwave") || lower.contains("retro") || lower.contains("80s") {
        Some("synthwave")
    } else if lower.contains("shoegaze") || lower.contains("gaze") {
        Some("shoegaze")
    } else if lower.contains("post-rock") || lower.contains("post rock") {
        Some("post-rock")
    } else if lower.contains("rock") || lower.contains("indie") {
        Some("rock")
    } else if lower.contains("liquid-dnb")
        || lower.contains("liquid dnb")
        || lower.contains("liquid")
    {
        Some("liquid-dnb")
    } else if lower.contains("dnb") || lower.contains("drum and bass") || lower.contains("jungle") {
        Some("drum-and-bass")
    } else if lower.contains("trap") {
        Some("trap")
    } else if lower.contains("techno") || lower.contains("berlin") {
        Some("berlin-techno")
    } else {
        None
    };

    let (current_genre, _, _) = crate::engine::generator::station_for_frequency(current_mhz);
    let slug = explicit_slug.unwrap_or_else(|| current_genre.as_str());
    let st = genre_meta_by_slug(slug);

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
    let mut bpm = i32::from(st.default_bpm);
    if lower.contains("slow") || lower.contains("sleep") || lower.contains("meditat") {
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

    let summary_prompt: String = prompt.trim().chars().take(80).collect();
    DjDirective {
        station_name: st.station_name.to_string(),
        dj_log: format!(
            "[LOCAL DJ] {} · {} · \"{summary_prompt}\"",
            st.station_name, key
        ),
        genre: st.slug.to_string(),
        frequency_mhz: None,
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
    fn directive_from_prompt_supports_v2_genres_without_frequency() {
        for (prompt, expected_genre) in [
            ("warm bossa nova afternoon", "bossa-nova"),
            ("salty reggae dub echo", "reggae-dub"),
            ("funky soul groove", "soul-funk"),
            ("afrobeat percussion jam", "afrobeat"),
            ("dreamy shoegaze wall of sound", "shoegaze"),
            ("faded vaporwave mall cassette", "vaporwave"),
            ("dark ambient bunker vault", "dark-ambient"),
            ("liquid dnb rain", "liquid-dnb"),
            ("deep house midnight", "deep-house"),
            ("downtempo misty ridge", "downtempo"),
            ("post-rock horizon swell", "post-rock"),
            ("neo-classical upright piano", "neo-classical"),
            ("minimal techno focus", "minimal-techno"),
            ("steady generator drone", "drone"),
        ] {
            let d = directive_from_prompt(prompt, 42, 94.2);
            assert!(d.validate().is_ok(), "prompt '{prompt}' failed validation");
            assert_eq!(d.genre, expected_genre, "prompt '{prompt}' genre mismatch");
            assert!(
                d.frequency_mhz.is_none(),
                "v2 directive should omit frequency_mhz"
            );
        }
    }

    #[test]
    fn format_dj_user_prompt_matches_train_format() {
        let formatted = format_dj_user_prompt(
            "berlin-techno | 132 BPM | F minor | energy=0.78 | weather=cold-fog",
            "It's 3 AM and I can't sleep",
        );
        assert_eq!(
            formatted,
            "State: berlin-techno | 132 BPM | F minor | energy=0.78 | weather=cold-fog\nRequest: It's 3 AM and I can't sleep"
        );
    }
}
