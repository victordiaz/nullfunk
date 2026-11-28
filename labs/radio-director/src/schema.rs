//! Canonical 17-field `DjDirective` JSON contract shared between the Distil Labs SLM
//! (`distil/job_description.json`, `distil/dj_train.jsonl`), `labs/audio-engine`, and `labs/radio-director`.

use serde::{Deserialize, Serialize};
use std::fmt;

pub const VALID_DJ_GENRES: &[&str] = &[
    "berlin-techno",
    "acid-house",
    "melodic-techno",
    "dub-techno",
    "house",
    "lofi-hiphop",
    "dubstep",
    "trap",
    "drum-and-bass",
    "synthwave",
    "rock",
    "jazz",
    "classical",
    "ambient",
];

pub const VALID_FILTER_MODES: &[&str] = &["low_pass", "high_pass", "band_pass", "notch"];

pub const VALID_TRACK_ROLES: &[&str] =
    &["drums", "bass", "chords", "pad", "arp", "lead", "dub-stab"];

#[derive(Debug)]
pub enum SchemaError {
    InvalidStationName,
    InvalidDjLog,
    InvalidDjGenre(String),
    InvalidFrequency(f32),
    InvalidDjBpm(u16),
    EmptyKey,
    FloatOutOfRange {
        name: &'static str,
        value: f32,
        min: f32,
        max: f32,
    },
    InvalidFilterMode(String),
    InvalidTransitionBars(u8),
    InvalidMutedRole(String),
    Json(serde_json::Error),
}

impl fmt::Display for SchemaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStationName => {
                write!(f, "station_name must be non-empty and <= 64 chars")
            }
            Self::InvalidDjLog => write!(f, "dj_log must be non-empty and <= 200 chars"),
            Self::InvalidDjGenre(g) => write!(f, "genre '{g}' is not a valid LiveGenre slug"),
            Self::InvalidFrequency(v) => {
                write!(f, "frequency_mhz {v} out of valid FM range 87.5..=108.0")
            }
            Self::InvalidDjBpm(b) => write!(f, "dj bpm {b} out of valid range 55..=180"),
            Self::EmptyKey => write!(f, "key must not be empty"),
            Self::FloatOutOfRange {
                name,
                value,
                min,
                max,
            } => write!(
                f,
                "parameter '{name}' value {value} out of range {min}..={max}"
            ),
            Self::InvalidFilterMode(m) => {
                write!(
                    f,
                    "filter_mode '{m}' must be one of low_pass, high_pass, band_pass, notch"
                )
            }
            Self::InvalidTransitionBars(b) => {
                write!(f, "transition_bars {b} out of valid range 1..=8")
            }
            Self::InvalidMutedRole(r) => write!(f, "muted_role '{r}' is not a valid track role"),
            Self::Json(err) => write!(f, "failed to parse JSON: {err}"),
        }
    }
}

impl std::error::Error for SchemaError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(err) => Some(err),
            _ => None,
        }
    }
}

impl From<serde_json::Error> for SchemaError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

/// Canonical Autonomous Radio DJ directive contract (17 required fields).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DjDirective {
    pub station_name: String,  // non-empty, <= 64 chars
    pub dj_log: String,        // non-empty, <= 200 chars
    pub genre: String,         // one of the 14 LiveGenre kebab-case slugs
    pub frequency_mhz: f32,    // 87.5..=108.0
    pub bpm: u16,              // 55..=180
    pub key: String,           // non-empty musical key e.g. "F minor"
    pub energy: f32,           // 0.0..=1.0
    pub mutation_rate: f32,    // 0.0..=1.0
    pub filter_mode: String,   // "low_pass" | "high_pass" | "band_pass" | "notch"
    pub filter_cutoff: f32,    // 80.0..=18000.0
    pub filter_resonance: f32, // 0.0..=0.85
    pub radio_static: f32,     // 0.0..=1.0
    pub tape_wear: f32,        // 0.0..=1.0
    pub delay_mix: f32,        // 0.0..=1.0
    pub reverb_mix: f32,       // 0.0..=1.0
    pub transition_bars: u8,   // 1..=8
    #[serde(default)]
    pub muted_roles: Vec<String>,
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
        if !self.frequency_mhz.is_finite() || !(87.5..=108.0).contains(&self.frequency_mhz) {
            return Err(SchemaError::InvalidFrequency(self.frequency_mhz));
        }
        if !(55..=180).contains(&self.bpm) {
            return Err(SchemaError::InvalidDjBpm(self.bpm));
        }
        if self.key.trim().is_empty() {
            return Err(SchemaError::EmptyKey);
        }
        check_f32_range("energy", self.energy, 0.0, 1.0)?;
        check_f32_range("mutation_rate", self.mutation_rate, 0.0, 1.0)?;
        if !VALID_FILTER_MODES.contains(&self.filter_mode.as_str()) {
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
        let directive: Self = serde_json::from_str(trimmed)?;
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
        self.frequency_mhz = clamp_finite(self.frequency_mhz, 87.5, 108.0, 94.2);
        self.bpm = self.bpm.clamp(55, 180);
        if self.key.trim().is_empty() {
            self.key = "F minor".to_string();
        }
        self.energy = clamp_finite(self.energy, 0.0, 1.0, 0.65);
        self.mutation_rate = clamp_finite(self.mutation_rate, 0.0, 1.0, 0.45);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_directive_and_rejects_out_of_bounds() {
        let raw = r#"{
            "station_name": "BUNKER 04 // BERLIN DUST",
            "dj_log": "Dust storm clearing over Sector 4. Locking steady pulse across the ruins.",
            "genre": "berlin-techno",
            "frequency_mhz": 94.2,
            "bpm": 132,
            "key": "F minor",
            "energy": 0.78,
            "mutation_rate": 0.45,
            "filter_mode": "low_pass",
            "filter_cutoff": 4200.0,
            "filter_resonance": 0.35,
            "radio_static": 0.12,
            "tape_wear": 0.25,
            "delay_mix": 0.38,
            "reverb_mix": 0.30,
            "transition_bars": 4,
            "muted_roles": []
        }"#;
        let parsed = DjDirective::parse_and_validate(raw).expect("valid directive");
        assert_eq!(parsed.bpm, 132);

        let mut bad = parsed.clone();
        bad.filter_resonance = 0.99;
        assert!(bad.validate().is_err());

        let sanitized = bad.clamped();
        assert!(sanitized.validate().is_ok());
        assert!((sanitized.filter_resonance - 0.85).abs() < 1e-6);
    }
}
