//! Canonical `MusicPattern` MIDI JSON contract shared between the Distil Labs SLM
//! (`distil/job_description.json`, `distil/train.jsonl`) and the Rust music engine.

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const MAX_TOTAL_NOTES: usize = 4096;
pub const MAX_TRACKS: usize = 16;

#[derive(Debug, Error)]
pub enum SchemaError {
    #[error("title must not be empty")]
    EmptyTitle,
    #[error("style must not be empty")]
    EmptyStyle,
    #[error("bpm {0} out of valid range 40..=240")]
    InvalidBpm(u16),
    #[error("bars {0} out of valid range 1..=16")]
    InvalidBars(u8),
    #[error("steps_per_bar {0} out of valid range 4..=32")]
    InvalidStepsPerBar(u8),
    #[error("pattern must contain between 1 and {MAX_TRACKS} tracks (got {0})")]
    InvalidTrackCount(usize),
    #[error("track '{track}' has invalid MIDI channel {channel} (expected 0..=15)")]
    InvalidChannel { track: String, channel: u8 },
    #[error("drums track '{0}' must use MIDI channel 9")]
    InvalidDrumsChannel(String),
    #[error("track '{track}' note step {step} out of range 0..{max_steps}")]
    StepOutOfRange {
        track: String,
        step: u16,
        max_steps: u16,
    },
    #[error("track '{track}' note pitch {pitch} out of MIDI range 0..=127")]
    PitchOutOfRange { track: String, pitch: u8 },
    #[error("track '{track}' note velocity {velocity} out of MIDI range 1..=127")]
    VelocityOutOfRange { track: String, velocity: u8 },
    #[error("track '{track}' note duration_steps {duration} out of range 1..=32")]
    DurationOutOfRange { track: String, duration: u16 },
    #[error("pattern exceeds maximum note limit ({MAX_TOTAL_NOTES})")]
    TooManyNotes,
    #[error("pattern contains no notes")]
    EmptyNotes,
    #[error("station_name must be non-empty and <= 64 chars")]
    InvalidStationName,
    #[error("dj_log must be non-empty and <= 200 chars")]
    InvalidDjLog,
    #[error("genre '{0}' is not a valid LiveGenre slug")]
    InvalidDjGenre(String),
    #[error("frequency_mhz {0} out of valid FM range 87.5..=108.0")]
    InvalidFrequency(f32),
    #[error("dj bpm {0} out of valid range 55..=180")]
    InvalidDjBpm(u16),
    #[error("key must not be empty")]
    EmptyKey,
    #[error("normalized parameter '{name}' value {value} out of range {min}..={max}")]
    FloatOutOfRange {
        name: &'static str,
        value: f32,
        min: f32,
        max: f32,
    },
    #[error("filter_mode '{0}' must be one of low_pass, high_pass, band_pass, notch")]
    InvalidFilterMode(String),
    #[error("transition_bars {0} out of valid range 1..=8")]
    InvalidTransitionBars(u8),
    #[error("muted_role '{0}' is not a valid track role")]
    InvalidMutedRole(String),
    #[error("failed to parse JSON: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Instrument {
    Drums,
    Bass,
    Chords,
    Lead,
    Pad,
    Arp,
}

impl Instrument {
    /// Default General MIDI program number (0..=127) for non-drum instruments.
    pub fn default_gm_program(self) -> u8 {
        match self {
            Instrument::Drums => 0,
            Instrument::Bass => 38,  // Synth Bass 1
            Instrument::Chords => 4, // Electric Piano 1
            Instrument::Lead => 81,  // Lead 2 (sawtooth)
            Instrument::Pad => 89,   // Pad 2 (warm)
            Instrument::Arp => 80,   // Lead 1 (square)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoteEvent {
    pub step: u16,
    pub pitch: u8,
    pub velocity: u8,
    pub duration_steps: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    pub name: String,
    pub instrument: Instrument,
    pub channel: u8,
    pub notes: Vec<NoteEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MusicPattern {
    pub title: String,
    pub style: String,
    pub bpm: u16,
    pub key: String,
    pub bars: u8,
    pub steps_per_bar: u8,
    pub tracks: Vec<Track>,
}

impl MusicPattern {
    /// Total discrete steps in the loop.
    pub fn total_steps(&self) -> u16 {
        u16::from(self.bars) * u16::from(self.steps_per_bar)
    }

    /// Strict validation against all musical and security bounds (no panic / DoS on untrusted LLM output).
    pub fn validate(&self) -> Result<(), SchemaError> {
        if self.title.trim().is_empty() {
            return Err(SchemaError::EmptyTitle);
        }
        if self.style.trim().is_empty() {
            return Err(SchemaError::EmptyStyle);
        }
        if !(40..=240).contains(&self.bpm) {
            return Err(SchemaError::InvalidBpm(self.bpm));
        }
        if !(1..=16).contains(&self.bars) {
            return Err(SchemaError::InvalidBars(self.bars));
        }
        if !(4..=32).contains(&self.steps_per_bar) {
            return Err(SchemaError::InvalidStepsPerBar(self.steps_per_bar));
        }
        if self.tracks.is_empty() || self.tracks.len() > MAX_TRACKS {
            return Err(SchemaError::InvalidTrackCount(self.tracks.len()));
        }

        let max_steps = self.total_steps();
        let mut total_notes = 0usize;

        for track in &self.tracks {
            if track.channel > 15 {
                return Err(SchemaError::InvalidChannel {
                    track: track.name.clone(),
                    channel: track.channel,
                });
            }
            if track.instrument == Instrument::Drums && track.channel != 9 {
                return Err(SchemaError::InvalidDrumsChannel(track.name.clone()));
            }
            total_notes = total_notes.saturating_add(track.notes.len());
            if total_notes > MAX_TOTAL_NOTES {
                return Err(SchemaError::TooManyNotes);
            }
            for note in &track.notes {
                if note.step >= max_steps {
                    return Err(SchemaError::StepOutOfRange {
                        track: track.name.clone(),
                        step: note.step,
                        max_steps,
                    });
                }
                if note.pitch > 127 {
                    return Err(SchemaError::PitchOutOfRange {
                        track: track.name.clone(),
                        pitch: note.pitch,
                    });
                }
                if !(1..=127).contains(&note.velocity) {
                    return Err(SchemaError::VelocityOutOfRange {
                        track: track.name.clone(),
                        velocity: note.velocity,
                    });
                }
                if !(1..=32).contains(&note.duration_steps) {
                    return Err(SchemaError::DurationOutOfRange {
                        track: track.name.clone(),
                        duration: note.duration_steps,
                    });
                }
            }
        }

        if total_notes == 0 {
            return Err(SchemaError::EmptyNotes);
        }

        Ok(())
    }

    /// Parse raw JSON from an LLM response (stripping accidental markdown fences if present)
    /// and validate strictly before returning.
    pub fn parse_and_validate(raw: &str) -> Result<Self, SchemaError> {
        let trimmed = strip_code_fences(raw);
        let pattern: Self = serde_json::from_str(trimmed)?;
        pattern.validate()?;
        Ok(pattern)
    }

    /// Built-in deterministic offline presets for smoke tests, demos, and seed references.
    pub fn demo_preset(style: &str) -> Self {
        let normalized = style.trim().to_lowercase();
        if normalized.contains("lofi") || normalized.contains("lo-fi") {
            preset_lofi_hiphop()
        } else if normalized.contains("synth") || normalized.contains("wave") {
            preset_synthwave()
        } else {
            preset_berlin_techno()
        }
    }
}

fn strip_code_fences(raw: &str) -> &str {
    let s = raw.trim();
    let s = s
        .strip_prefix("```json")
        .or_else(|| s.strip_prefix("```"))
        .unwrap_or(s);
    let s = s.strip_suffix("```").unwrap_or(s);
    s.trim()
}

pub const VALID_DJ_GENRES: &[&str] = &[
    "ambient",
    "dark-ambient",
    "drone",
    "classical",
    "neo-classical",
    "lofi-hiphop",
    "jazz",
    "bossa-nova",
    "soul-funk",
    "reggae-dub",
    "downtempo",
    "afrobeat",
    "berlin-techno",
    "minimal-techno",
    "dub-techno",
    "acid-house",
    "house",
    "deep-house",
    "melodic-techno",
    "synthwave",
    "vaporwave",
    "shoegaze",
    "post-rock",
    "rock",
    "trap",
    "dubstep",
    "drum-and-bass",
    "liquid-dnb",
];

pub const VALID_FILTER_MODES: &[&str] = &["low_pass", "high_pass", "band_pass", "notch"];

pub const VALID_TRACK_ROLES: &[&str] =
    &["drums", "bass", "chords", "pad", "arp", "lead", "dub-stab"];

/// Normalize compact v3 filter mode abbreviations (`lp`, `hp`, `bp`, `nt`) into canonical slugs.
pub fn normalize_filter_mode(mode: &str) -> &str {
    match mode {
        "lp" => "low_pass",
        "hp" => "high_pass",
        "bp" => "band_pass",
        "nt" => "notch",
        other => other,
    }
}

/// Canonical Autonomous Radio DJ directive contract shared between the Distil Labs SLM
/// (`distil/job_description.json`, `distil/dj_train.jsonl`, `distil/dataset_v3/`) and the
/// NULLFUNK NF-01 Rust audio engine. Accepts both verbose v2 keys and compact v3 aliases.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DjDirective {
    #[serde(alias = "s")]
    pub station_name: String, // non-empty, <= 64 chars
    #[serde(alias = "l")]
    pub dj_log: String, // non-empty, <= 200 chars (short post-apocalyptic DJ broadcast line)
    #[serde(alias = "g")]
    pub genre: String, // one of the 28 LiveGenre kebab-case slugs
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frequency_mhz: Option<f32>, // optional legacy FM field (87.5..=108.0); omitted in v2/v3
    #[serde(alias = "b")]
    pub bpm: u16, // 55..=180
    #[serde(alias = "k")]
    pub key: String, // non-empty musical key e.g. "F minor"
    #[serde(alias = "e")]
    pub energy: f32, // 0.0..=1.0
    #[serde(alias = "m")]
    pub mutation_rate: f32, // 0.0..=1.0
    #[serde(alias = "fm")]
    pub filter_mode: String, // "low_pass"|"high_pass"|"band_pass"|"notch" (or v3 "lp"|"hp"|"bp"|"nt")
    #[serde(alias = "fc")]
    pub filter_cutoff: f32, // 80.0..=18000.0
    #[serde(alias = "fr")]
    pub filter_resonance: f32, // 0.0..=0.85
    #[serde(alias = "rs")]
    pub radio_static: f32, // 0.0..=1.0
    #[serde(alias = "tw")]
    pub tape_wear: f32, // 0.0..=1.0
    #[serde(alias = "dm")]
    pub delay_mix: f32, // 0.0..=1.0
    #[serde(alias = "rm")]
    pub reverb_mix: f32, // 0.0..=1.0
    #[serde(alias = "tb")]
    pub transition_bars: u8, // 1..=8
    #[serde(default, alias = "mr")]
    pub muted_roles: Vec<String>, // subset of "drums","bass","chords","pad","arp","lead","dub-stab"
}

fn check_f32_range(name: &'static str, value: f32, min: f32, max: f32) -> Result<(), SchemaError> {
    if !value.is_finite() || value < min || value > max {
        return Err(SchemaError::FloatOutOfRange {
            name,
            value,
            min,
            max,
        });
    }
    Ok(())
}

fn clamp_finite(value: f32, min: f32, max: f32, default: f32) -> f32 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        default.clamp(min, max)
    }
}

impl DjDirective {
    /// Strict validation against all musical, radio, and security bounds.
    pub fn validate(&self) -> Result<(), SchemaError> {
        let station = self.station_name.trim();
        if station.is_empty() || station.chars().count() > 64 {
            return Err(SchemaError::InvalidStationName);
        }
        let log = self.dj_log.trim();
        if log.is_empty() || log.chars().count() > 200 {
            return Err(SchemaError::InvalidDjLog);
        }
        if !VALID_DJ_GENRES.contains(&self.genre.as_str()) {
            return Err(SchemaError::InvalidDjGenre(self.genre.clone()));
        }
        if let Some(freq) = self.frequency_mhz
            && (!freq.is_finite() || !(87.5..=108.0).contains(&freq))
        {
            return Err(SchemaError::InvalidFrequency(freq));
        }
        if !(55..=180).contains(&self.bpm) {
            return Err(SchemaError::InvalidDjBpm(self.bpm));
        }
        if self.key.trim().is_empty() {
            return Err(SchemaError::EmptyKey);
        }
        check_f32_range("energy", self.energy, 0.0, 1.0)?;
        check_f32_range("mutation_rate", self.mutation_rate, 0.0, 1.0)?;
        if !VALID_FILTER_MODES.contains(&normalize_filter_mode(&self.filter_mode)) {
            return Err(SchemaError::InvalidFilterMode(self.filter_mode.clone()));
        }
        check_f32_range("filter_cutoff", self.filter_cutoff, 80.0, 18_000.0)?;
        check_f32_range("filter_resonance", self.filter_resonance, 0.0, 0.85)?;
        check_f32_range("radio_static", self.radio_static, 0.0, 1.0)?;
        check_f32_range("tape_wear", self.tape_wear, 0.0, 1.0)?;
        check_f32_range("delay_mix", self.delay_mix, 0.0, 1.0)?;
        check_f32_range("reverb_mix", self.reverb_mix, 0.0, 1.0)?;
        if !(1..=8).contains(&self.transition_bars) {
            return Err(SchemaError::InvalidTransitionBars(self.transition_bars));
        }
        for role in &self.muted_roles {
            if !VALID_TRACK_ROLES.contains(&role.as_str()) {
                return Err(SchemaError::InvalidMutedRole(role.clone()));
            }
        }
        Ok(())
    }

    /// Parse raw JSON from an LLM response (stripping accidental markdown fences if present)
    /// and validate strictly before returning.
    pub fn parse_and_validate(raw: &str) -> Result<Self, SchemaError> {
        let trimmed = strip_code_fences(raw);
        let mut directive: Self = serde_json::from_str(trimmed)?;
        directive.filter_mode = normalize_filter_mode(&directive.filter_mode).to_string();
        directive.validate()?;
        Ok(directive)
    }

    /// Clamp and sanitize all fields into safe engine bounds so untrusted values can never panic.
    pub fn clamped(mut self) -> Self {
        let trimmed_station = self.station_name.trim();
        self.station_name = if trimmed_station.is_empty() {
            "NULLFUNK RELAY".to_string()
        } else {
            trimmed_station.chars().take(64).collect()
        };
        let trimmed_log = self.dj_log.trim();
        self.dj_log = if trimmed_log.is_empty() {
            "Signal locked on emergency repeater.".to_string()
        } else {
            trimmed_log.chars().take(200).collect()
        };
        if !VALID_DJ_GENRES.contains(&self.genre.as_str()) {
            self.genre = "berlin-techno".to_string();
        }
        self.frequency_mhz = self
            .frequency_mhz
            .map(|f| clamp_finite(f, 87.5, 108.0, 95.1));
        self.bpm = self.bpm.clamp(55, 180);
        if self.key.trim().is_empty() {
            self.key = "F minor".to_string();
        }
        self.energy = clamp_finite(self.energy, 0.0, 1.0, 0.65);
        self.mutation_rate = clamp_finite(self.mutation_rate, 0.0, 1.0, 0.45);
        self.filter_mode = normalize_filter_mode(&self.filter_mode).to_string();
        self.filter_mode = normalize_filter_mode(&self.filter_mode).to_string();
        if !VALID_FILTER_MODES.contains(&self.filter_mode.as_str()) {
            self.filter_mode = "low_pass".to_string();
        }
        self.filter_cutoff = clamp_finite(self.filter_cutoff, 80.0, 18_000.0, 6_500.0);
        self.filter_resonance = clamp_finite(self.filter_resonance, 0.0, 0.85, 0.20);
        self.radio_static = clamp_finite(self.radio_static, 0.0, 1.0, 0.14);
        self.tape_wear = clamp_finite(self.tape_wear, 0.0, 1.0, 0.22);
        self.delay_mix = clamp_finite(self.delay_mix, 0.0, 1.0, 0.35);
        self.reverb_mix = clamp_finite(self.reverb_mix, 0.0, 1.0, 0.30);
        self.transition_bars = self.transition_bars.clamp(1, 8);
        self.muted_roles
            .retain(|r| VALID_TRACK_ROLES.contains(&r.as_str()));
        self
    }
}

fn preset_berlin_techno() -> MusicPattern {
    let mut drums = Vec::new();
    let mut bass = Vec::new();
    let mut arp = Vec::new();
    let mut pad = Vec::new();

    // F minor: F(41), G(43), Ab(44), Bb(46), C(48), Db(49), Eb(51)
    let bass_notes = [41u8, 41, 44, 41, 46, 41, 48, 44];
    let arp_notes = [65u8, 68, 72, 75, 72, 68, 70, 68];

    for bar in 0..4u16 {
        let b = bar * 16;
        // 4-on-the-floor kick, offbeat open hat, claps on 2 & 4, 16th closed hats
        for step_in_bar in 0..16u16 {
            let step = b + step_in_bar;
            if step_in_bar % 4 == 0 {
                drums.push(NoteEvent {
                    step,
                    pitch: 36,
                    velocity: 122,
                    duration_steps: 1,
                });
            }
            if step_in_bar % 4 == 2 {
                drums.push(NoteEvent {
                    step,
                    pitch: 46,
                    velocity: 92,
                    duration_steps: 1,
                });
            } else if step_in_bar % 2 == 1 {
                drums.push(NoteEvent {
                    step,
                    pitch: 42,
                    velocity: 64,
                    duration_steps: 1,
                });
            }
            if step_in_bar == 4 || step_in_bar == 12 {
                drums.push(NoteEvent {
                    step,
                    pitch: 39,
                    velocity: 102,
                    duration_steps: 1,
                });
            }

            // Rolling 16th acid bassline
            if step_in_bar % 2 == 0 || step_in_bar == 15 {
                let p = bass_notes[(step_in_bar as usize) % bass_notes.len()];
                let accent = if step_in_bar % 4 == 0 { 114 } else { 88 };
                bass.push(NoteEvent {
                    step,
                    pitch: p,
                    velocity: accent,
                    duration_steps: 1,
                });
            }

            // Hypnotic off-beat synth arp
            if step_in_bar % 2 == 1 {
                let p = arp_notes[(step_in_bar as usize / 2) % arp_notes.len()];
                arp.push(NoteEvent {
                    step,
                    pitch: p,
                    velocity: if bar == 3 && step_in_bar >= 12 {
                        96
                    } else {
                        72
                    },
                    duration_steps: 1,
                });
            }
        }

        // Dark sustained minor pad (Fm -> Db -> Eb -> Cm)
        let chord: &[u8] = match bar {
            0 => &[53, 56, 60],
            1 => &[49, 53, 56],
            2 => &[51, 55, 58],
            _ => &[48, 51, 55],
        };
        for &pitch in chord {
            pad.push(NoteEvent {
                step: b,
                pitch,
                velocity: 58,
                duration_steps: 16,
            });
        }
    }

    MusicPattern {
        title: "Tresor Basement 3AM".to_string(),
        style: "berlin-techno".to_string(),
        bpm: 134,
        key: "F minor".to_string(),
        bars: 4,
        steps_per_bar: 16,
        tracks: vec![
            Track {
                name: "drums".to_string(),
                instrument: Instrument::Drums,
                channel: 9,
                notes: drums,
            },
            Track {
                name: "acid-bass".to_string(),
                instrument: Instrument::Bass,
                channel: 0,
                notes: bass,
            },
            Track {
                name: "hypnotic-arp".to_string(),
                instrument: Instrument::Arp,
                channel: 1,
                notes: arp,
            },
            Track {
                name: "warehouse-pad".to_string(),
                instrument: Instrument::Pad,
                channel: 2,
                notes: pad,
            },
        ],
    }
}

fn preset_lofi_hiphop() -> MusicPattern {
    let mut drums = Vec::new();
    let mut bass = Vec::new();
    let mut chords = Vec::new();

    // C major jazzy ii-V-I-vi (Dm7 -> G7 -> Cmaj7 -> Am7)
    let chord_voicings: [&[u8]; 4] = [
        &[50, 53, 57, 60], // Dm7
        &[43, 47, 50, 53], // G7
        &[48, 52, 55, 59], // Cmaj7
        &[45, 48, 52, 55], // Am7
    ];
    let bass_roots = [38u8, 43, 36, 45];

    for bar in 0..4u16 {
        let b = bar * 16;
        for &k in &[0u16, 6, 10] {
            drums.push(NoteEvent {
                step: b + k,
                pitch: 36,
                velocity: 96,
                duration_steps: 1,
            });
        }
        for &s in &[4u16, 12] {
            drums.push(NoteEvent {
                step: b + s,
                pitch: 38,
                velocity: 88,
                duration_steps: 1,
            });
        }
        for h in (0..16u16).step_by(2) {
            drums.push(NoteEvent {
                step: b + h,
                pitch: 42,
                velocity: if h % 4 == 0 { 66 } else { 46 },
                duration_steps: 1,
            });
        }

        for &pitch in chord_voicings[bar as usize] {
            chords.push(NoteEvent {
                step: b,
                pitch,
                velocity: 68,
                duration_steps: 14,
            });
        }

        let r = bass_roots[bar as usize];
        bass.push(NoteEvent {
            step: b,
            pitch: r,
            velocity: 90,
            duration_steps: 8,
        });
        bass.push(NoteEvent {
            step: b + 10,
            pitch: r,
            velocity: 78,
            duration_steps: 4,
        });
    }

    MusicPattern {
        title: "Spree Rain Tape".to_string(),
        style: "lofi-hiphop".to_string(),
        bpm: 82,
        key: "C major".to_string(),
        bars: 4,
        steps_per_bar: 16,
        tracks: vec![
            Track {
                name: "drums".to_string(),
                instrument: Instrument::Drums,
                channel: 9,
                notes: drums,
            },
            Track {
                name: "sub-bass".to_string(),
                instrument: Instrument::Bass,
                channel: 0,
                notes: bass,
            },
            Track {
                name: "rhodes-chords".to_string(),
                instrument: Instrument::Chords,
                channel: 1,
                notes: chords,
            },
        ],
    }
}

fn preset_synthwave() -> MusicPattern {
    let mut drums = Vec::new();
    let mut bass = Vec::new();
    let mut chords = Vec::new();
    let mut lead = Vec::new();

    // A minor: Am -> F -> C -> G
    let roots = [45u8, 41, 48, 43];
    let chord_voicings: [&[u8]; 4] = [&[57, 60, 64], &[53, 57, 60], &[60, 64, 67], &[55, 59, 62]];
    let melody = [72u8, 76, 79, 76, 74, 72, 71, 69];

    for bar in 0..4u16 {
        let b = bar * 16;
        for step_in_bar in 0..16u16 {
            let step = b + step_in_bar;
            if step_in_bar % 4 == 0 {
                drums.push(NoteEvent {
                    step,
                    pitch: 36,
                    velocity: 112,
                    duration_steps: 1,
                });
            }
            if step_in_bar == 4 || step_in_bar == 12 {
                drums.push(NoteEvent {
                    step,
                    pitch: 38,
                    velocity: 108,
                    duration_steps: 2,
                });
            }
            if step_in_bar % 2 == 0 {
                drums.push(NoteEvent {
                    step,
                    pitch: 42,
                    velocity: 68,
                    duration_steps: 1,
                });
                // Classic 8th-note pulsing octave synthwave bass
                let oct = if step_in_bar % 4 == 2 { 12 } else { 0 };
                bass.push(NoteEvent {
                    step,
                    pitch: roots[bar as usize] + oct,
                    velocity: 100,
                    duration_steps: 2,
                });
            }
        }

        for &pitch in chord_voicings[bar as usize] {
            chords.push(NoteEvent {
                step: b,
                pitch,
                velocity: 74,
                duration_steps: 16,
            });
        }

        let m1 = melody[(bar as usize * 2) % melody.len()];
        let m2 = melody[(bar as usize * 2 + 1) % melody.len()];
        lead.push(NoteEvent {
            step: b,
            pitch: m1,
            velocity: 92,
            duration_steps: 6,
        });
        lead.push(NoteEvent {
            step: b + 8,
            pitch: m2,
            velocity: 88,
            duration_steps: 6,
        });
    }

    MusicPattern {
        title: "Neon Autobahn 1986".to_string(),
        style: "synthwave".to_string(),
        bpm: 110,
        key: "A minor".to_string(),
        bars: 4,
        steps_per_bar: 16,
        tracks: vec![
            Track {
                name: "drums".to_string(),
                instrument: Instrument::Drums,
                channel: 9,
                notes: drums,
            },
            Track {
                name: "octave-bass".to_string(),
                instrument: Instrument::Bass,
                channel: 0,
                notes: bass,
            },
            Track {
                name: "analog-chords".to_string(),
                instrument: Instrument::Chords,
                channel: 1,
                notes: chords,
            },
            Track {
                name: "neon-lead".to_string(),
                instrument: Instrument::Lead,
                channel: 2,
                notes: lead,
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_presets_are_all_valid() {
        for style in ["berlin-techno", "lofi-hiphop", "synthwave"] {
            let p = MusicPattern::demo_preset(style);
            assert!(p.validate().is_ok(), "preset {style} should validate");
        }
    }

    #[test]
    fn rejects_invalid_drum_channel() {
        let mut p = MusicPattern::demo_preset("berlin-techno");
        p.tracks[0].channel = 0;
        assert!(matches!(
            p.validate(),
            Err(SchemaError::InvalidDrumsChannel(_))
        ));
    }

    #[test]
    fn strips_markdown_code_fences_if_model_adds_them() {
        let p = MusicPattern::demo_preset("lofi-hiphop");
        let raw = format!("```json\n{}\n```", serde_json::to_string(&p).expect("json"));
        let parsed = MusicPattern::parse_and_validate(&raw).expect("valid");
        assert_eq!(parsed.title, p.title);
    }

    #[test]
    fn distil_seed_train_jsonl_matches_rust_schema() {
        let train_path = if std::path::Path::new("distil/train.jsonl").exists() {
            std::path::PathBuf::from("distil/train.jsonl")
        } else {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../distil/train.jsonl")
        };
        let content = std::fs::read_to_string(&train_path).expect("distil/train.jsonl must exist");
        let mut count = 0usize;
        for (idx, line) in content.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let row: serde_json::Value = serde_json::from_str(line)
                .unwrap_or_else(|e| panic!("line {} invalid JSON: {e}", idx + 1));
            let answer = row
                .get("answer")
                .and_then(|v| v.as_str())
                .unwrap_or_else(|| panic!("line {} missing string 'answer'", idx + 1));
            MusicPattern::parse_and_validate(answer).unwrap_or_else(|e| {
                panic!(
                    "line {} answer failed MusicPattern validation: {e}",
                    idx + 1
                )
            });
            count += 1;
        }
        assert!(
            count >= 3,
            "expected at least 3 seed examples in distil/train.jsonl"
        );
    }

    fn sample_dj_directive() -> DjDirective {
        DjDirective {
            station_name: "BUNKER 04 TECHNO".to_string(),
            dj_log: "Sub-level repeater locked. Dust storm rising over Alexanderplatz.".to_string(),
            genre: "berlin-techno".to_string(),
            frequency_mhz: None,
            bpm: 134,
            key: "F minor".to_string(),
            energy: 0.78,
            mutation_rate: 0.55,
            filter_mode: "low_pass".to_string(),
            filter_cutoff: 6400.0,
            filter_resonance: 0.32,
            radio_static: 0.16,
            tape_wear: 0.24,
            delay_mix: 0.42,
            reverb_mix: 0.35,
            transition_bars: 4,
            muted_roles: vec!["pad".to_string()],
        }
    }

    #[test]
    fn dj_directive_parses_and_validates_with_fences() {
        let d = sample_dj_directive();
        let serialized = serde_json::to_string(&d).expect("json");
        assert!(
            !serialized.contains("frequency_mhz"),
            "v2 directive with frequency_mhz=None should omit frequency_mhz when serialized"
        );
        let raw = format!("```json\n{serialized}\n```");
        let parsed = DjDirective::parse_and_validate(&raw).expect("valid directive");
        assert_eq!(parsed, d);
    }

    #[test]
    fn dj_directive_accepts_optional_legacy_frequency() {
        let mut d = sample_dj_directive();
        d.frequency_mhz = Some(94.2);
        let raw = serde_json::to_string(&d).expect("json");
        assert!(raw.contains("frequency_mhz"));
        let parsed = DjDirective::parse_and_validate(&raw).expect("legacy frequency parses");
        assert_eq!(parsed.frequency_mhz, Some(94.2));
    }

    #[test]
    fn dj_directive_rejects_invalid_fields() {
        let mut d = sample_dj_directive();
        d.genre = "polka-metal".to_string();
        assert!(matches!(d.validate(), Err(SchemaError::InvalidDjGenre(_))));

        let mut d = sample_dj_directive();
        d.frequency_mhz = Some(112.0);
        assert!(matches!(
            d.validate(),
            Err(SchemaError::InvalidFrequency(_))
        ));

        let mut d = sample_dj_directive();
        d.filter_mode = "comb".to_string();
        assert!(matches!(
            d.validate(),
            Err(SchemaError::InvalidFilterMode(_))
        ));

        let mut d = sample_dj_directive();
        d.muted_roles = vec!["kazoo".to_string()];
        assert!(matches!(
            d.validate(),
            Err(SchemaError::InvalidMutedRole(_))
        ));
    }

    #[test]
    fn dj_directive_clamped_sanitizes_untrusted_values() {
        let wild = DjDirective {
            station_name: "".to_string(),
            dj_log: "a".repeat(250),
            genre: "unknown".to_string(),
            frequency_mhz: Some(f32::NAN),
            bpm: 999,
            key: "   ".to_string(),
            energy: 2.5,
            mutation_rate: -1.0,
            filter_mode: "invalid".to_string(),
            filter_cutoff: 99_999.0,
            filter_resonance: 5.0,
            radio_static: f32::INFINITY,
            tape_wear: -0.4,
            delay_mix: 1.5,
            reverb_mix: -0.2,
            transition_bars: 0,
            muted_roles: vec!["drums".to_string(), "invalid_role".to_string()],
        };
        let safe = wild.clamped();
        assert!(safe.validate().is_ok(), "clamped directive must validate");
        assert_eq!(safe.bpm, 180);
        assert_eq!(safe.transition_bars, 1);
        assert_eq!(safe.muted_roles, vec!["drums".to_string()]);
        assert!(safe.frequency_mhz.is_some());
    }

    #[test]
    fn distil_dj_train_jsonl_matches_rust_schema() {
        let train_path = if std::path::Path::new("distil/dj_train.jsonl").exists() {
            std::path::PathBuf::from("distil/dj_train.jsonl")
        } else {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../distil/dj_train.jsonl")
        };
        let content =
            std::fs::read_to_string(&train_path).expect("distil/dj_train.jsonl must exist");
        let mut count = 0usize;
        let mut covered_genres = std::collections::HashSet::new();
        for (idx, line) in content.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let row: serde_json::Value = serde_json::from_str(line)
                .unwrap_or_else(|e| panic!("line {} invalid JSON: {e}", idx + 1));
            let input = row
                .get("input")
                .and_then(|v| v.as_str())
                .unwrap_or_else(|| panic!("line {} missing string 'input'", idx + 1));
            assert!(
                input.starts_with("State: ") && input.contains("\nRequest: "),
                "line {} input must follow 'State: ...\\nRequest: ...' format, got: {input}",
                idx + 1
            );
            let state_line = input.lines().next().unwrap_or("");
            assert!(
                !state_line.contains("MHz"),
                "line {} State line must be frequency-free in v2, got: {state_line}",
                idx + 1
            );
            let output = row
                .get("output")
                .and_then(|v| v.as_str())
                .unwrap_or_else(|| panic!("line {} missing string 'output'", idx + 1));
            let parsed = DjDirective::parse_and_validate(output).unwrap_or_else(|e| {
                panic!("line {} output failed DjDirective validation: {e}", idx + 1)
            });
            assert!(
                parsed.frequency_mhz.is_none(),
                "line {} v2 seed output must omit frequency_mhz",
                idx + 1
            );
            covered_genres.insert(parsed.genre);
            count += 1;
        }
        assert!(
            count >= 30,
            "expected at least 30 seed examples in distil/dj_train.jsonl, found {count}"
        );
        for &genre in VALID_DJ_GENRES {
            assert!(
                covered_genres.contains(genre),
                "distil/dj_train.jsonl missing required v2 genre '{genre}'"
            );
        }
    }

    #[test]
    fn demo_preset_json_files_match_qwen_dj_directive_schema() {
        let dir =
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/demo-presets");
        let mut count = 0usize;
        for entry in std::fs::read_dir(&dir).expect("read assets/demo-presets") {
            let path = entry.expect("dir entry").path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let raw = std::fs::read_to_string(&path).expect("read preset json");
            let parsed = DjDirective::parse_and_validate(&raw).unwrap_or_else(|e| {
                panic!("{} failed DjDirective validation: {e}", path.display())
            });
            assert!(
                parsed.frequency_mhz.is_none(),
                "{} must omit frequency_mhz to match v2/v3 Qwen SLM format",
                path.display()
            );
            count += 1;
        }
        assert!(
            count >= 8,
            "expected at least 8 curated demo preset JSON files, found {count}"
        );
    }
}
