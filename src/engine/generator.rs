//! Instant offline genre-based live session & on-the-fly single-track generator.
//! Produces musically coherent, scale-locked multi-track jams or individual tracks
//! (drums, bass, chords, pad, arp, lead, dub-stab) ready to launch quantized on the next bar.

use crate::engine::live::{Clip, SynthPatch};
use crate::schema::{Instrument, MusicPattern, NoteEvent, Track};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LiveGenre {
    BerlinTechno,
    AcidHouse,
    MelodicTechno,
    DubTechno,
    LofiHiphop,
    Synthwave,
    DrumAndBass,
}

impl LiveGenre {
    pub const ALL: &'static [LiveGenre] = &[
        LiveGenre::BerlinTechno,
        LiveGenre::AcidHouse,
        LiveGenre::MelodicTechno,
        LiveGenre::DubTechno,
        LiveGenre::LofiHiphop,
        LiveGenre::Synthwave,
        LiveGenre::DrumAndBass,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::BerlinTechno => "berlin-techno",
            Self::AcidHouse => "acid-house",
            Self::MelodicTechno => "melodic-techno",
            Self::DubTechno => "dub-techno",
            Self::LofiHiphop => "lofi-hiphop",
            Self::Synthwave => "synthwave",
            Self::DrumAndBass => "drum-and-bass",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::BerlinTechno => "Berlin Techno",
            Self::AcidHouse => "Acid House",
            Self::MelodicTechno => "Melodic Techno",
            Self::DubTechno => "Dub Techno",
            Self::LofiHiphop => "Lo-Fi Hip-Hop",
            Self::Synthwave => "Synthwave",
            Self::DrumAndBass => "Drum & Bass",
        }
    }

    pub fn parse(s: &str) -> Self {
        let lower = s.trim().to_lowercase();
        if lower.contains("acid") {
            Self::AcidHouse
        } else if lower.contains("melodic") {
            Self::MelodicTechno
        } else if lower.contains("dub") {
            Self::DubTechno
        } else if lower.contains("lofi") || lower.contains("lo-fi") || lower.contains("hip") {
            Self::LofiHiphop
        } else if lower.contains("synth") || lower.contains("wave") {
            Self::Synthwave
        } else if lower.contains("dnb") || lower.contains("drum") || lower.contains("jungle") {
            Self::DrumAndBass
        } else {
            Self::BerlinTechno
        }
    }

    pub fn default_bpm(self) -> u16 {
        match self {
            Self::BerlinTechno => 134,
            Self::AcidHouse => 126,
            Self::MelodicTechno => 125,
            Self::DubTechno => 122,
            Self::LofiHiphop => 84,
            Self::Synthwave => 110,
            Self::DrumAndBass => 172,
        }
    }

    pub fn default_swing(self) -> f32 {
        match self {
            Self::LofiHiphop => 0.24,
            Self::AcidHouse | Self::DubTechno => 0.12,
            Self::BerlinTechno | Self::MelodicTechno => 0.04,
            Self::Synthwave | Self::DrumAndBass => 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TrackRole {
    Drums,
    Bass,
    Chords,
    Pad,
    Arp,
    Lead,
    DubStab,
}

impl TrackRole {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "drums" | "drum" => Self::Drums,
            "bass" | "acid" | "sub" => Self::Bass,
            "chords" | "chord" | "keys" | "piano" => Self::Chords,
            "pad" | "atmosphere" => Self::Pad,
            "arp" | "arpeggio" => Self::Arp,
            "dub-stab" | "stab" | "sampler" => Self::DubStab,
            _ => Self::Lead,
        }
    }

    pub fn default_patch(self, genre: LiveGenre) -> SynthPatch {
        match self {
            Self::Drums => SynthPatch::Drums,
            Self::Bass => SynthPatch::AcidBass,
            Self::Chords => match genre {
                LiveGenre::LofiHiphop => SynthPatch::ElectricPiano,
                _ => SynthPatch::WarmPad,
            },
            Self::Pad => SynthPatch::WarmPad,
            Self::Arp => SynthPatch::SuperSaw,
            Self::Lead => match genre {
                LiveGenre::DubTechno | LiveGenre::LofiHiphop => SynthPatch::FmBell,
                _ => SynthPatch::SuperSaw,
            },
            Self::DubStab => SynthPatch::Sampler {
                sample_name: if genre == LiveGenre::AcidHouse {
                    "acid-stab".to_string()
                } else {
                    "dub-chord-stab".to_string()
                },
                pitched: true,
                root_pitch: 60,
            },
        }
    }

    pub fn to_instrument(self) -> Instrument {
        match self {
            Self::Drums => Instrument::Drums,
            Self::Bass => Instrument::Bass,
            Self::Chords => Instrument::Chords,
            Self::Pad => Instrument::Pad,
            Self::Arp => Instrument::Arp,
            Self::Lead | Self::DubStab => Instrument::Lead,
        }
    }
}

/// Parse a root note name + minor/major mode into `(midi_root_in_octave_2, scale_intervals)`.
pub fn parse_key(key: &str) -> (u8, &'static [u8]) {
    let lower = key.trim().to_lowercase();
    let is_major = lower.contains("maj");
    let root_offset: u8 = if lower.starts_with("c#") || lower.starts_with("db") {
        1
    } else if lower.starts_with("d#") || lower.starts_with("eb") {
        3
    } else if lower.starts_with("f#") || lower.starts_with("gb") {
        6
    } else if lower.starts_with("g#") || lower.starts_with("ab") {
        8
    } else if lower.starts_with("a#") || lower.starts_with("bb") {
        10
    } else if lower.starts_with('c') {
        0
    } else if lower.starts_with('d') {
        2
    } else if lower.starts_with('e') {
        4
    } else if lower.starts_with('f') {
        5
    } else if lower.starts_with('g') {
        7
    } else if lower.starts_with('a') {
        9
    } else if lower.starts_with('b') {
        11
    } else {
        5 // Default F
    };
    const MINOR: &[u8] = &[0, 2, 3, 5, 7, 8, 10];
    const MAJOR: &[u8] = &[0, 2, 4, 5, 7, 9, 11];
    (36 + root_offset, if is_major { MAJOR } else { MINOR })
}

struct Rng(u64);
impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.wrapping_add(0x9E37_79B9_7F4A_7C15))
    }
    fn next_u32(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 32) as u32
    }
    fn pick(&mut self, len: usize) -> usize {
        if len == 0 {
            0
        } else {
            (self.next_u32() as usize) % len
        }
    }
    fn chance(&mut self, pct: u32) -> bool {
        (self.next_u32() % 100) < pct
    }
}

/// Generate a fresh, musically coherent single clip for `role` in `genre` & `key`.
pub fn generate_role_clip(
    genre: LiveGenre,
    role: TrackRole,
    key: &str,
    bars: u8,
    seed: u64,
) -> Clip {
    let bars = bars.clamp(1, 8);
    let (bass_root, scale) = parse_key(key);
    let mut rng = Rng::new(seed);
    let mut notes = Vec::new();

    let scale_note = |octave_shift: i16, degree: usize| -> u8 {
        let oct = (degree / scale.len()) as i16 + octave_shift;
        let deg = degree % scale.len();
        (i16::from(bass_root) + oct * 12 + i16::from(scale[deg])).clamp(24, 96) as u8
    };

    // Genre-authentic 4-bar chord degree progression
    let prog: [usize; 4] = match genre {
        LiveGenre::BerlinTechno | LiveGenre::DubTechno => [0, 0, 5, 6],
        LiveGenre::AcidHouse => [0, 3, 5, 4],
        LiveGenre::MelodicTechno => [0, 5, 2, 6],
        LiveGenre::LofiHiphop => [1, 4, 0, 5],
        LiveGenre::Synthwave => [0, 5, 2, 6],
        LiveGenre::DrumAndBass => [0, 5, 3, 4],
    };

    for bar in 0..u16::from(bars) {
        let b = bar * 16;
        let deg = prog[(bar as usize) % prog.len()];

        match role {
            TrackRole::Drums => match genre {
                LiveGenre::DrumAndBass => {
                    // Classic 2-step DnB breakbeat
                    for &k in &[0u16, 10] {
                        notes.push(NoteEvent {
                            step: b + k,
                            pitch: 36,
                            velocity: 122,
                            duration_steps: 1,
                        });
                    }
                    if rng.chance(45) {
                        notes.push(NoteEvent {
                            step: b + 14,
                            pitch: 36,
                            velocity: 92,
                            duration_steps: 1,
                        });
                    }
                    for &s in &[4u16, 12] {
                        notes.push(NoteEvent {
                            step: b + s,
                            pitch: 38,
                            velocity: 118,
                            duration_steps: 1,
                        });
                    }
                    // Ghost snare
                    notes.push(NoteEvent {
                        step: b + 7,
                        pitch: 38,
                        velocity: 62,
                        duration_steps: 1,
                    });
                    for h in (0..16u16).step_by(2) {
                        notes.push(NoteEvent {
                            step: b + h,
                            pitch: if h == 14 { 46 } else { 42 },
                            velocity: if h % 4 == 0 { 86 } else { 62 },
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::LofiHiphop => {
                    let kicks: &[u16] = if rng.chance(50) {
                        &[0, 7, 10]
                    } else {
                        &[0, 6, 10]
                    };
                    for &k in kicks {
                        notes.push(NoteEvent {
                            step: b + k,
                            pitch: 36,
                            velocity: 102,
                            duration_steps: 1,
                        });
                    }
                    for &s in &[4u16, 12] {
                        notes.push(NoteEvent {
                            step: b + s,
                            pitch: 38,
                            velocity: 92,
                            duration_steps: 1,
                        });
                    }
                    for h in (0..16u16).step_by(2) {
                        notes.push(NoteEvent {
                            step: b + h,
                            pitch: 42,
                            velocity: if h % 4 == 0 { 72 } else { 48 },
                            duration_steps: 1,
                        });
                    }
                }
                _ => {
                    // Four-on-the-floor club foundation (Techno / Acid / Melodic / Dub / Synthwave)
                    for step_in_bar in 0..16u16 {
                        let s = b + step_in_bar;
                        if step_in_bar.is_multiple_of(4) {
                            notes.push(NoteEvent {
                                step: s,
                                pitch: 36,
                                velocity: 122,
                                duration_steps: 1,
                            });
                        }
                        if step_in_bar == 4 || step_in_bar == 12 {
                            let hit = if genre == LiveGenre::Synthwave {
                                38
                            } else {
                                39
                            };
                            notes.push(NoteEvent {
                                step: s,
                                pitch: hit,
                                velocity: 102,
                                duration_steps: 1,
                            });
                        }
                        if step_in_bar % 4 == 2 {
                            notes.push(NoteEvent {
                                step: s,
                                pitch: 46,
                                velocity: 88,
                                duration_steps: 1,
                            });
                        } else if step_in_bar % 2 == 1 {
                            notes.push(NoteEvent {
                                step: s,
                                pitch: 42,
                                velocity: if rng.chance(30) { 74 } else { 54 },
                                duration_steps: 1,
                            });
                        }
                        if genre == LiveGenre::BerlinTechno && step_in_bar == 15 && rng.chance(55) {
                            notes.push(NoteEvent {
                                step: s,
                                pitch: 37,
                                velocity: 78,
                                duration_steps: 1,
                            });
                        }
                    }
                }
            },
            TrackRole::Bass => match genre {
                LiveGenre::AcidHouse | LiveGenre::BerlinTechno | LiveGenre::MelodicTechno => {
                    let pattern_mask: [bool; 16] = if genre == LiveGenre::AcidHouse {
                        [
                            true, false, true, true, false, true, true, false, true, false, true,
                            true, false, true, false, true,
                        ]
                    } else {
                        [
                            false, true, true, true, false, true, true, true, false, true, true,
                            true, false, true, true, true,
                        ]
                    };
                    for (idx, &active) in pattern_mask.iter().enumerate() {
                        if !active {
                            continue;
                        }
                        let octave = if genre == LiveGenre::AcidHouse && rng.chance(28) {
                            1
                        } else {
                            0
                        };
                        let note_deg = if idx == 0 || idx % 4 == 0 {
                            deg
                        } else if rng.chance(35) {
                            deg + [0, 2, 4][rng.pick(3)]
                        } else {
                            deg
                        };
                        let accent = if idx % 4 == 2 { 116 } else { 90 };
                        notes.push(NoteEvent {
                            step: b + idx as u16,
                            pitch: scale_note(octave, note_deg),
                            velocity: accent,
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::Synthwave => {
                    for idx in (0..16u16).step_by(2) {
                        let oct = if idx % 4 == 2 { 1 } else { 0 };
                        notes.push(NoteEvent {
                            step: b + idx,
                            pitch: scale_note(oct, deg),
                            velocity: 102,
                            duration_steps: 2,
                        });
                    }
                }
                _ => {
                    // Deep sub bass for Dub Techno / Lo-Fi / DnB
                    notes.push(NoteEvent {
                        step: b,
                        pitch: scale_note(0, deg),
                        velocity: 106,
                        duration_steps: 6,
                    });
                    notes.push(NoteEvent {
                        step: b + 10,
                        pitch: scale_note(0, deg + if rng.chance(40) { 2 } else { 0 }),
                        velocity: 92,
                        duration_steps: 4,
                    });
                }
            },
            TrackRole::Chords | TrackRole::Pad => {
                let chord_degs: &[usize] = if genre == LiveGenre::LofiHiphop {
                    &[deg, deg + 2, deg + 4, deg + 6]
                } else {
                    &[deg, deg + 2, deg + 4]
                };
                for &d in chord_degs {
                    notes.push(NoteEvent {
                        step: b,
                        pitch: scale_note(1, d),
                        velocity: if role == TrackRole::Pad { 62 } else { 74 },
                        duration_steps: if role == TrackRole::Pad { 16 } else { 14 },
                    });
                }
            }
            TrackRole::Arp => {
                let arp_degs = [deg, deg + 2, deg + 4, deg + 7, deg + 4, deg + 2];
                for s in 0..16u16 {
                    if s % 2 == 1 || (genre == LiveGenre::MelodicTechno && s % 4 == 0) {
                        let d = arp_degs[((s as usize) + rng.pick(2)) % arp_degs.len()];
                        notes.push(NoteEvent {
                            step: b + s,
                            pitch: scale_note(2, d),
                            velocity: if s % 4 == 2 { 96 } else { 72 },
                            duration_steps: 1,
                        });
                    }
                }
            }
            TrackRole::Lead => {
                let motif = [0usize, 2, 4, 2, 5, 4, 2, 0];
                for slot in 0..4u16 {
                    if rng.chance(75) {
                        let d = deg + motif[(bar as usize * 2 + slot as usize) % motif.len()];
                        notes.push(NoteEvent {
                            step: b + slot * 4 + if slot % 2 == 1 { 2 } else { 0 },
                            pitch: scale_note(2, d),
                            velocity: 92,
                            duration_steps: 3,
                        });
                    }
                }
            }
            TrackRole::DubStab => {
                // Classic Berlin dub-techno syncopated chord stab hits (heavy delay!)
                let hits: &[u16] = if bar % 2 == 0 { &[2, 11] } else { &[6, 14] };
                for &h in hits {
                    notes.push(NoteEvent {
                        step: b + h,
                        pitch: scale_note(2, deg),
                        velocity: 108,
                        duration_steps: 2,
                    });
                }
            }
        }
    }

    Clip {
        id: "main".to_string(),
        name: format!(
            "{} {}",
            genre.display_name(),
            format!("{role:?}").to_lowercase()
        ),
        bars,
        steps_per_bar: 16,
        notes,
    }
}

/// Generate a complete 4-track `MusicPattern` for any genre & key instantly (zero latency, offline).
pub fn generate_genre_session(genre: LiveGenre, key: &str, seed: u64) -> MusicPattern {
    let roles: &[(&str, TrackRole, u8)] = match genre {
        LiveGenre::DubTechno => &[
            ("drums", TrackRole::Drums, 9),
            ("sub-bass", TrackRole::Bass, 0),
            ("dub-stab", TrackRole::DubStab, 1),
            ("warehouse-pad", TrackRole::Pad, 2),
        ],
        LiveGenre::LofiHiphop => &[
            ("drums", TrackRole::Drums, 9),
            ("sub-bass", TrackRole::Bass, 0),
            ("rhodes-chords", TrackRole::Chords, 1),
            ("bell-lead", TrackRole::Lead, 2),
        ],
        LiveGenre::Synthwave => &[
            ("drums", TrackRole::Drums, 9),
            ("octave-bass", TrackRole::Bass, 0),
            ("analog-chords", TrackRole::Chords, 1),
            ("neon-lead", TrackRole::Lead, 2),
        ],
        _ => &[
            ("drums", TrackRole::Drums, 9),
            ("acid-bass", TrackRole::Bass, 0),
            ("hypnotic-arp", TrackRole::Arp, 1),
            ("dark-pad", TrackRole::Pad, 2),
        ],
    };

    let tracks = roles
        .iter()
        .enumerate()
        .map(|(i, &(name, role, ch))| {
            let clip = generate_role_clip(genre, role, key, 4, seed.wrapping_add(i as u64 * 97));
            Track {
                name: name.to_string(),
                instrument: role.to_instrument(),
                channel: ch,
                notes: clip.notes,
            }
        })
        .collect();

    MusicPattern {
        title: format!("{} Live Jam", genre.display_name()),
        style: genre.as_str().to_string(),
        bpm: genre.default_bpm(),
        key: key.to_string(),
        bars: 4,
        steps_per_bar: 16,
        tracks,
    }
}
