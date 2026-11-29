//! Canonical 16-field v2 `DjDirective` JSON contract shared between the Distil Labs SLM
//! (`distil/job_description.json`, `distil/dj_train.jsonl`), `labs/audio-engine`, and `labs/radio-director`.
//!
//! `frequency_mhz` is optional (`Option<f32>`) for backward compatibility with legacy 17-field directives,
//! and omitted from serialized JSON when `None`.

use serde::{Deserialize, Serialize};
use std::fmt;

/// All 28 canonical mood/atmosphere genre slugs for NULLFUNK NF-01 v2.
pub const VALID_GENRES: &[&str] = &[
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
            Self::InvalidDjGenre(g) => write!(f, "genre '{g}' is not one of the 28 valid slugs"),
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

/// Canonical Autonomous Radio DJ directive contract (16 v2 fields + compact v3 aliases + optional legacy `frequency_mhz`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DjDirective {
    #[serde(alias = "s")]
    pub station_name: String, // non-empty, <= 64 chars
    #[serde(alias = "l")]
    pub dj_log: String, // non-empty, <= 200 chars
    #[serde(alias = "g")]
    pub genre: String, // one of the 28 canonical kebab-case slugs
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frequency_mhz: Option<f32>, // optional legacy FM field (87.5..=108.0 when present)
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
        if !VALID_GENRES.contains(&self.genre.as_str()) {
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
        if !VALID_GENRES.contains(&self.genre.as_str()) {
            self.genre = "lofi-hiphop".to_string();
        }
        self.frequency_mhz = self
            .frequency_mhz
            .map(|f| clamp_finite(f, 87.5, 108.0, 94.2));
        self.bpm = self.bpm.clamp(55, 180);
        if self.key.trim().is_empty() {
            self.key = "C major".to_string();
        }
        self.energy = clamp_finite(self.energy, 0.0, 1.0, 0.55);
        self.mutation_rate = clamp_finite(self.mutation_rate, 0.0, 1.0, 0.45);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_28_canonical_genres() {
        assert_eq!(VALID_GENRES.len(), 28);
    }

    #[test]
    fn parses_compact_v3_aliases_and_normalizes_short_filter_modes() {
        let raw = r#"{"s":"SPREE 09","l":"Ash rain on the tin. Keeping the pulse warm.","g":"dub-techno","b":118,"k":"E phrygian","e":0.55,"m":0.4,"fm":"lp","fc":1800,"fr":0.35,"rs":0.2,"tw":0.45,"dm":0.5,"rm":0.6,"tb":4}"#;
        let d = DjDirective::parse_and_validate(raw).expect("compact v3 should parse");
        assert_eq!(d.station_name, "SPREE 09");
        assert_eq!(d.genre, "dub-techno");
        assert_eq!(d.bpm, 118);
        assert_eq!(d.key, "E phrygian");
        assert_eq!(d.filter_mode, "low_pass");
        assert!(d.muted_roles.is_empty());

        let with_mr = r#"{"s":"BUNKER 04","l":"Stripping the floor back.","g":"berlin-techno","b":134,"k":"F minor","e":0.45,"m":0.3,"fm":"hp","fc":620,"fr":0.25,"rs":0.18,"tw":0.22,"dm":0.4,"rm":0.6,"tb":2,"mr":["drums","bass"]}"#;
        let d2 = DjDirective::parse_and_validate(with_mr).expect("compact v3 with mr should parse");
        assert_eq!(d2.filter_mode, "high_pass");
        assert_eq!(d2.muted_roles, vec!["drums", "bass"]);
    }

    #[test]
    fn parses_v2_16_field_directive_without_frequency_and_omits_on_serialize() {
        let raw = r#"{
            "station_name": "FOGGY PINE // HAZE GAZE",
            "dj_log": "Pine mist hanging low over the north ridge. Letting washed guitars drift across the valley.",
            "genre": "shoegaze",
            "bpm": 106,
            "key": "E major",
            "energy": 0.56,
            "mutation_rate": 0.40,
            "filter_mode": "low_pass",
            "filter_cutoff": 3800.0,
            "filter_resonance": 0.22,
            "radio_static": 0.14,
            "tape_wear": 0.32,
            "delay_mix": 0.52,
            "reverb_mix": 0.78,
            "transition_bars": 4,
            "muted_roles": []
        }"#;
        let parsed = DjDirective::parse_and_validate(raw).expect("valid v2 directive");
        assert_eq!(parsed.genre, "shoegaze");
        assert_eq!(parsed.frequency_mhz, None);

        let serialized = serde_json::to_string(&parsed).expect("serialize");
        assert!(
            !serialized.contains("frequency_mhz"),
            "v2 JSON should omit None frequency_mhz: {serialized}"
        );
    }

    #[test]
    fn accepts_legacy_frequency_and_rejects_out_of_bounds() {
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
        let parsed = DjDirective::parse_and_validate(raw).expect("valid legacy directive");
        assert_eq!(parsed.frequency_mhz, Some(94.2));

        let mut bad = parsed.clone();
        bad.filter_resonance = 0.99;
        assert!(bad.validate().is_err());

        bad.frequency_mhz = Some(250.0);
        assert!(bad.validate().is_err());

        let sanitized = bad.clamped();
        assert!(sanitized.validate().is_ok());
        assert!((sanitized.filter_resonance - 0.85).abs() < 1e-6);
        assert_eq!(sanitized.frequency_mhz, Some(108.0));
    }
}
