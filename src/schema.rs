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
    #[error("failed to parse MusicPattern JSON: {0}")]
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
        let content =
            std::fs::read_to_string("distil/train.jsonl").expect("distil/train.jsonl must exist");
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
}
