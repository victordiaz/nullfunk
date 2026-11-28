//! Instant offline genre-based live session & on-the-fly single-track generator.
//! Supports 14 distinct genres (electronic, hip-hop, rock, jazz, classical, ambient)
//! producing musically coherent, scale-locked multi-track jams or individual tracks
//! ready to launch quantized on the next bar.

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
    House,
    LofiHiphop,
    Dubstep,
    Trap,
    DrumAndBass,
    Synthwave,
    Rock,
    Jazz,
    Classical,
    Ambient,
}

impl LiveGenre {
    #[allow(dead_code)]
    pub const ALL: &'static [LiveGenre] = &[
        LiveGenre::BerlinTechno,
        LiveGenre::AcidHouse,
        LiveGenre::MelodicTechno,
        LiveGenre::DubTechno,
        LiveGenre::House,
        LiveGenre::LofiHiphop,
        LiveGenre::Dubstep,
        LiveGenre::Trap,
        LiveGenre::DrumAndBass,
        LiveGenre::Synthwave,
        LiveGenre::Rock,
        LiveGenre::Jazz,
        LiveGenre::Classical,
        LiveGenre::Ambient,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::BerlinTechno => "berlin-techno",
            Self::AcidHouse => "acid-house",
            Self::MelodicTechno => "melodic-techno",
            Self::DubTechno => "dub-techno",
            Self::House => "house",
            Self::LofiHiphop => "lofi-hiphop",
            Self::Dubstep => "dubstep",
            Self::Trap => "trap",
            Self::DrumAndBass => "drum-and-bass",
            Self::Synthwave => "synthwave",
            Self::Rock => "rock",
            Self::Jazz => "jazz",
            Self::Classical => "classical",
            Self::Ambient => "ambient",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::BerlinTechno => "Berlin Techno",
            Self::AcidHouse => "Acid House",
            Self::MelodicTechno => "Melodic Techno",
            Self::DubTechno => "Dub Techno",
            Self::House => "Deep House",
            Self::LofiHiphop => "Lo-Fi Hip-Hop",
            Self::Dubstep => "Dubstep",
            Self::Trap => "Trap",
            Self::DrumAndBass => "Drum & Bass",
            Self::Synthwave => "Synthwave",
            Self::Rock => "Rock",
            Self::Jazz => "Jazz",
            Self::Classical => "Classical",
            Self::Ambient => "Ambient",
        }
    }

    pub fn parse(s: &str) -> Self {
        let lower = s.trim().to_lowercase();
        if lower.contains("dubstep") {
            Self::Dubstep
        } else if lower.contains("acid") {
            Self::AcidHouse
        } else if lower.contains("melodic") {
            Self::MelodicTechno
        } else if lower.contains("dub") {
            Self::DubTechno
        } else if lower.contains("lofi") || lower.contains("lo-fi") || lower.contains("hip") {
            Self::LofiHiphop
        } else if lower.contains("trap") {
            Self::Trap
        } else if lower.contains("synth") || lower.contains("wave") {
            Self::Synthwave
        } else if lower.contains("dnb") || lower.contains("drum") || lower.contains("jungle") {
            Self::DrumAndBass
        } else if lower.contains("rock") || lower.contains("metal") || lower.contains("indie") {
            Self::Rock
        } else if lower.contains("jazz") || lower.contains("bossa") {
            Self::Jazz
        } else if lower.contains("classic")
            || lower.contains("orchestr")
            || lower.contains("baroque")
        {
            Self::Classical
        } else if lower.contains("ambient") || lower.contains("chill") || lower.contains("drone") {
            Self::Ambient
        } else if lower.contains("house") {
            Self::House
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
            Self::House => 124,
            Self::LofiHiphop => 82,
            Self::Dubstep => 140,
            Self::Trap => 142,
            Self::DrumAndBass => 172,
            Self::Synthwave => 110,
            Self::Rock => 124,
            Self::Jazz => 116,
            Self::Classical => 96,
            Self::Ambient => 76,
        }
    }

    pub fn default_swing(self) -> f32 {
        match self {
            Self::Jazz => 0.34,
            Self::LofiHiphop => 0.24,
            Self::House | Self::AcidHouse | Self::DubTechno => 0.14,
            Self::BerlinTechno | Self::MelodicTechno => 0.04,
            Self::Dubstep
            | Self::Trap
            | Self::DrumAndBass
            | Self::Synthwave
            | Self::Rock
            | Self::Classical
            | Self::Ambient => 0.0,
        }
    }

    /// Whether kick-triggered club sidechain ducking suits this genre.
    pub fn uses_club_sidechain(self) -> bool {
        matches!(
            self,
            Self::BerlinTechno
                | Self::AcidHouse
                | Self::MelodicTechno
                | Self::DubTechno
                | Self::House
                | Self::Dubstep
                | Self::Synthwave
                | Self::DrumAndBass
        )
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
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Drums => "drums",
            Self::Bass => "bass",
            Self::Chords => "chords",
            Self::Pad => "pad",
            Self::Arp => "arp",
            Self::Lead => "lead",
            Self::DubStab => "dub-stab",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "drums" | "drum" => Self::Drums,
            "bass" | "acid" | "sub" => Self::Bass,
            "chords" | "chord" | "keys" | "piano" => Self::Chords,
            "pad" | "atmosphere" | "strings" => Self::Pad,
            "arp" | "arpeggio" => Self::Arp,
            "dub-stab" | "stab" | "sampler" => Self::DubStab,
            _ => Self::Lead,
        }
    }

    pub fn default_patch(self, genre: LiveGenre) -> SynthPatch {
        match self {
            Self::Drums => SynthPatch::Drums,
            Self::Bass => match genre {
                LiveGenre::Jazz | LiveGenre::Classical => SynthPatch::ElectricPiano,
                LiveGenre::Ambient | LiveGenre::LofiHiphop | LiveGenre::DubTechno => {
                    SynthPatch::SubDrone
                }
                _ => SynthPatch::AcidBass,
            },
            Self::Chords => match genre {
                LiveGenre::LofiHiphop | LiveGenre::Jazz => SynthPatch::LoFiKeys,
                LiveGenre::House | LiveGenre::Classical => SynthPatch::ElectricPiano,
                LiveGenre::Ambient | LiveGenre::DubTechno => SynthPatch::TapePad,
                LiveGenre::Rock => SynthPatch::SuperSaw,
                _ => SynthPatch::WarmPad,
            },
            Self::Pad => match genre {
                LiveGenre::Ambient
                | LiveGenre::LofiHiphop
                | LiveGenre::DubTechno
                | LiveGenre::MelodicTechno => SynthPatch::TapePad,
                _ => SynthPatch::WarmPad,
            },
            Self::Arp => match genre {
                LiveGenre::Classical => SynthPatch::AcousticPluck,
                LiveGenre::Ambient | LiveGenre::LofiHiphop => SynthPatch::AcousticPluck,
                LiveGenre::Trap => SynthPatch::FmBell,
                _ => SynthPatch::SuperSaw,
            },
            Self::Lead => match genre {
                LiveGenre::Ambient | LiveGenre::LofiHiphop => SynthPatch::AcousticPluck,
                LiveGenre::DubTechno => SynthPatch::GlassPluck,
                LiveGenre::Trap => SynthPatch::FmBell,
                LiveGenre::Jazz | LiveGenre::Classical => SynthPatch::LoFiKeys,
                _ => SynthPatch::SuperSaw,
            },
            Self::DubStab => SynthPatch::Sampler {
                sample_name: match genre {
                    LiveGenre::AcidHouse | LiveGenre::Dubstep => "acid-stab".to_string(),
                    LiveGenre::Ambient => "bunker-chord-wash".to_string(),
                    LiveGenre::LofiHiphop => "kalimba-pluck".to_string(),
                    _ => "dub-chord-stab".to_string(),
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

/// Parse a root note name + mode (`minor`, `major`, `dorian`, `phrygian`, `lydian`,
/// `mixolydian`, `pentatonic`) into `(midi_root_in_octave_2, scale_intervals)`.
pub fn parse_key(key: &str) -> (u8, &'static [u8]) {
    let lower = key.trim().to_lowercase();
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
        5
    };
    const MINOR: &[u8] = &[0, 2, 3, 5, 7, 8, 10];
    const MAJOR: &[u8] = &[0, 2, 4, 5, 7, 9, 11];
    const DORIAN: &[u8] = &[0, 2, 3, 5, 7, 9, 10];
    const PHRYGIAN: &[u8] = &[0, 1, 3, 5, 7, 8, 10];
    const LYDIAN: &[u8] = &[0, 2, 4, 6, 7, 9, 11];
    const MIXOLYDIAN: &[u8] = &[0, 2, 4, 5, 7, 9, 10];
    const MINOR_PENTA: &[u8] = &[0, 3, 5, 7, 10];
    const MAJOR_PENTA: &[u8] = &[0, 2, 4, 7, 9];

    let scale = if lower.contains("dorian") {
        DORIAN
    } else if lower.contains("phrygian") {
        PHRYGIAN
    } else if lower.contains("lydian") {
        LYDIAN
    } else if lower.contains("mixolydian") {
        MIXOLYDIAN
    } else if lower.contains("penta") {
        if lower.contains("maj") {
            MAJOR_PENTA
        } else {
            MINOR_PENTA
        }
    } else if lower.contains("maj") {
        MAJOR
    } else {
        MINOR
    };
    (36 + root_offset, scale)
}

/// Distribute `pulses` evenly across `steps` using Euclidean rhythm geometry (Toussaint/Bjorklund),
/// rotated right by `rotation` steps. Produces organic, non-mechanical polyrhythms like
/// E(5,16) (bossa/micro-IDM), E(3,8) (tresillo), and E(7,16) (West African bell).
pub fn euclidean_steps(pulses: usize, steps: usize, rotation: usize) -> Vec<bool> {
    if steps == 0 {
        return Vec::new();
    }
    let k = pulses.min(steps);
    let mut pattern = vec![false; steps];
    if k == 0 {
        return pattern;
    }
    let rot = rotation % steps;
    for i in 0..steps {
        let prev = (i * k) / steps;
        let next = ((i + 1) * k) / steps;
        if next > prev {
            pattern[(i + rot) % steps] = true;
        }
    }
    pattern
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

/// Musical song-structure section for endless non-repeating radio arcs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionPhase {
    Drift,
    Groove,
    Bloom,
    Peak,
    Breakdown,
}

impl SectionPhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Drift => "DRIFT",
            Self::Groove => "GROOVE",
            Self::Bloom => "BLOOM",
            Self::Peak => "PEAK",
            Self::Breakdown => "BREAKDOWN",
        }
    }
}

/// Deterministic, non-repeating 4-bar song-structure arc for any monotonic `bar_index`.
pub fn section_for_bar(bar_index: u64, seed: u64) -> SectionPhase {
    let block = bar_index / 4;
    let h = mix_u64(seed ^ block.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    match block % 6 {
        0 => SectionPhase::Drift,
        1 => SectionPhase::Groove,
        2 => SectionPhase::Bloom,
        3 => {
            if h & 1 == 0 {
                SectionPhase::Peak
            } else {
                SectionPhase::Bloom
            }
        }
        4 => SectionPhase::Breakdown,
        _ => {
            if h.is_multiple_of(3) {
                SectionPhase::Drift
            } else {
                SectionPhase::Groove
            }
        }
    }
}

/// Rich 6-progression library per genre family so harmony continuously evolves across 8-bar phrases.
fn chord_progression_for(genre: LiveGenre, phrase_idx: u64) -> [usize; 4] {
    let idx = (phrase_idx % 6) as usize;
    match genre {
        LiveGenre::LofiHiphop | LiveGenre::Jazz => [
            [1, 4, 0, 5], // ii7 - V9 - Imaj7 - vi7
            [3, 4, 2, 5], // IVmaj7 - V - iii7 - vi7
            [5, 3, 0, 4], // vi7 - IVmaj7 - Imaj7 - V
            [0, 5, 1, 4], // Imaj7 - vi7 - ii7 - V
            [1, 2, 3, 4], // ii7 - iii7 - IVmaj7 - V
            [3, 1, 4, 0], // IVmaj7 - ii7 - V - Imaj7
        ][idx],
        LiveGenre::Ambient => [
            [0, 5, 2, 4], // i - VI - III - v
            [0, 3, 5, 6], // i - iv - VI - VII
            [5, 2, 6, 0], // VI - III - VII - i
            [0, 6, 3, 5], // i - VII - iv - VI
            [3, 5, 0, 2], // iv - VI - i - III
            [0, 2, 3, 6], // i - III - iv - VII
        ][idx],
        LiveGenre::MelodicTechno | LiveGenre::Synthwave => [
            [0, 5, 2, 6], // i - VI - III - VII
            [0, 3, 5, 4], // i - iv - VI - v
            [5, 6, 0, 0], // VI - VII - i - i
            [0, 6, 5, 3], // i - VII - VI - iv
            [3, 0, 5, 6], // iv - i - VI - VII
            [0, 2, 5, 6], // i - III - VI - VII
        ][idx],
        LiveGenre::BerlinTechno | LiveGenre::DubTechno => [
            [0, 0, 5, 6],
            [0, 0, 3, 0],
            [0, 5, 0, 6],
            [0, 0, 6, 5],
            [0, 3, 0, 5],
            [0, 0, 2, 6],
        ][idx],
        LiveGenre::AcidHouse | LiveGenre::Dubstep | LiveGenre::Trap => [
            [0, 0, 3, 5],
            [0, 5, 3, 6],
            [0, 0, 5, 4],
            [0, 3, 6, 5],
            [0, 6, 5, 3],
            [0, 0, 6, 4],
        ][idx],
        LiveGenre::Classical => [
            [0, 3, 4, 0],
            [0, 5, 3, 4],
            [0, 2, 5, 4],
            [3, 4, 0, 5],
            [0, 1, 4, 0],
            [5, 3, 4, 0],
        ][idx],
        LiveGenre::House | LiveGenre::DrumAndBass | LiveGenre::Rock => [
            [0, 5, 3, 4],
            [0, 3, 5, 4],
            [5, 3, 0, 4],
            [0, 6, 3, 4],
            [3, 4, 5, 0],
            [0, 2, 3, 4],
        ][idx],
    }
}

/// Markov-chain harmonic progression generator: transitions between functional scale degrees
/// using musical probabilities so harmony wanders organically without sounding chaotic or looped.
fn markov_progression(genre: LiveGenre, bars: u8, rng: &mut Rng, seed: u64) -> Vec<usize> {
    let base = chord_progression_for(genre, seed.wrapping_shr(3));
    let mut out = Vec::with_capacity(bars as usize);
    let mut cur = base[0];
    for i in 0..usize::from(bars) {
        out.push(cur);
        // Blend canonical progression anchor with Markov functional transitions
        if i % 4 == 0 && rng.chance(45) {
            cur = base[(i + 1) % base.len()];
        } else {
            let next_choices: &[usize] = match cur % 7 {
                0 => &[5, 3, 2, 6, 1], // Tonic -> vi/VI, iv/IV, iii/III, VII, ii
                1 => &[4, 3, 5, 0],    // ii -> V, IV, vi, I
                2 => &[5, 3, 6, 0],    // III -> VI, IV, VII, I
                3 => &[4, 0, 1, 5, 6], // iv/IV -> V, I, ii, VI, VII
                4 => &[0, 5, 3, 6],    // V -> I, vi (deceptive), IV, VII
                5 => &[3, 1, 2, 4, 0], // vi/VI -> iv/IV, ii, iii, V, I
                _ => &[0, 5, 2, 3],    // VII -> I, VI, III, iv
            };
            cur = next_choices[rng.pick(next_choices.len())];
        }
    }
    out
}

/// Classical/jazz smooth voice leading: maps chord degrees to pitches (`48..=79`) that minimize
/// total pitch motion from `prev_chord` (preserving common tones and avoiding jarring jumps).
fn voice_lead_chord<F>(prev_chord: &[u8], target_degs: &[usize], scale_note: &F) -> Vec<u8>
where
    F: Fn(i16, usize) -> u8,
{
    if prev_chord.is_empty() {
        return target_degs.iter().map(|&d| scale_note(1, d)).collect();
    }
    let avg_prev: i16 =
        prev_chord.iter().map(|&p| i16::from(p)).sum::<i16>() / (prev_chord.len() as i16);
    let mut voiced = Vec::with_capacity(target_degs.len());
    for (i, &d) in target_degs.iter().enumerate() {
        let base_p = scale_note(1, d);
        let anchor = prev_chord
            .get(i)
            .copied()
            .map(i16::from)
            .unwrap_or(avg_prev);
        let mut best_p = base_p;
        let mut best_dist = (i16::from(base_p) - anchor).abs();
        for oct_shift in [-12i16, 12i16] {
            let cand = i16::from(base_p) + oct_shift;
            if (48..=79).contains(&cand) {
                let dist = (cand - anchor).abs();
                if dist < best_dist {
                    best_dist = dist;
                    best_p = cand as u8;
                }
            }
        }
        voiced.push(best_p);
    }
    voiced.sort_unstable();
    voiced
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

    // Markov-chain functional progression so harmony breathes and evolves continuously
    let prog = markov_progression(genre, bars, &mut rng, seed);
    let mut prev_chord_pitches: Vec<u8> = Vec::new();

    for bar in 0..u16::from(bars) {
        let b = bar * 16;
        let deg = prog[(bar as usize) % prog.len()];

        match role {
            TrackRole::Drums => match genre {
                LiveGenre::Dubstep => {
                    // Half-time dubstep: heavy kick on 0 (and syncopated 10/14), massive snare on beat 3 (step 8)
                    notes.push(NoteEvent {
                        step: b,
                        pitch: 36,
                        velocity: 126,
                        duration_steps: 1,
                    });
                    if rng.chance(60) {
                        notes.push(NoteEvent {
                            step: b + 10,
                            pitch: 36,
                            velocity: 112,
                            duration_steps: 1,
                        });
                    }
                    notes.push(NoteEvent {
                        step: b + 8,
                        pitch: 38,
                        velocity: 126,
                        duration_steps: 2,
                    });
                    notes.push(NoteEvent {
                        step: b + 8,
                        pitch: 39,
                        velocity: 108,
                        duration_steps: 1,
                    });
                    for h in (0..16u16).step_by(2) {
                        notes.push(NoteEvent {
                            step: b + h,
                            pitch: if h == 14 { 46 } else { 42 },
                            velocity: if h % 4 == 0 { 78 } else { 52 },
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::Trap => {
                    // Half-time 808 trap with rapid hi-hat rolls
                    for &k in &[0u16, 6, 10] {
                        if k == 0 || rng.chance(70) {
                            notes.push(NoteEvent {
                                step: b + k,
                                pitch: 36,
                                velocity: 124,
                                duration_steps: 2,
                            });
                        }
                    }
                    notes.push(NoteEvent {
                        step: b + 8,
                        pitch: 39,
                        velocity: 122,
                        duration_steps: 1,
                    });
                    notes.push(NoteEvent {
                        step: b + 8,
                        pitch: 38,
                        velocity: 105,
                        duration_steps: 1,
                    });
                    for s in 0..16u16 {
                        if s % 2 == 0 || (bar % 2 == 1 && s >= 11) {
                            notes.push(NoteEvent {
                                step: b + s,
                                pitch: 42,
                                velocity: if s % 4 == 0 { 84 } else { 58 },
                                duration_steps: 1,
                            });
                        }
                    }
                }
                LiveGenre::DrumAndBass => {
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
                LiveGenre::Rock => {
                    // Classic driving rock backbeat: kick on 0, 6, 8, 10; punchy snare on 4 & 12; 8th ride/hats
                    for &k in &[0u16, 6, 8, 10] {
                        notes.push(NoteEvent {
                            step: b + k,
                            pitch: 36,
                            velocity: 120,
                            duration_steps: 1,
                        });
                    }
                    for &s in &[4u16, 12] {
                        notes.push(NoteEvent {
                            step: b + s,
                            pitch: 38,
                            velocity: 124,
                            duration_steps: 1,
                        });
                    }
                    if bar == 3 {
                        // Bar 4 snare fill
                        for &f in &[13u16, 14, 15] {
                            notes.push(NoteEvent {
                                step: b + f,
                                pitch: 38,
                                velocity: 95 + (f as u8 - 12) * 8,
                                duration_steps: 1,
                            });
                        }
                    }
                    for h in (0..16u16).step_by(2) {
                        notes.push(NoteEvent {
                            step: b + h,
                            pitch: if bar >= 2 { 51 } else { 42 },
                            velocity: if h % 4 == 0 { 92 } else { 70 },
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::Jazz => {
                    // Swung jazz ride pattern (ding-ding-a-ding) + feather kick + rimshot comping
                    for &r in &[0u16, 4, 6, 8, 12, 14] {
                        notes.push(NoteEvent {
                            step: b + r,
                            pitch: 51,
                            velocity: if r % 4 == 0 { 84 } else { 62 },
                            duration_steps: 2,
                        });
                    }
                    notes.push(NoteEvent {
                        step: b,
                        pitch: 36,
                        velocity: 68,
                        duration_steps: 1,
                    });
                    notes.push(NoteEvent {
                        step: b + 4,
                        pitch: 42,
                        velocity: 64,
                        duration_steps: 1,
                    });
                    notes.push(NoteEvent {
                        step: b + 12,
                        pitch: 42,
                        velocity: 64,
                        duration_steps: 1,
                    });
                    if rng.chance(65) {
                        notes.push(NoteEvent {
                            step: b + 10,
                            pitch: 37,
                            velocity: 72,
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::LofiHiphop => {
                    let groove = (seed as usize + bar as usize) % 4;
                    let kicks: &[u16] = match groove {
                        0 => &[0, 7, 10],
                        1 => &[0, 6, 10],
                        2 => &[0, 9, 10],
                        _ => &[0, 3, 10],
                    };
                    for &k in kicks {
                        notes.push(NoteEvent {
                            step: b + k,
                            pitch: 36,
                            velocity: if k == 0 { 98 } else { 82 },
                            duration_steps: 1,
                        });
                    }
                    // Dusty snare / snap backbeat on 4 & 12
                    for &s in &[4u16, 12] {
                        notes.push(NoteEvent {
                            step: b + s,
                            pitch: if groove == 2 && s == 4 { 39 } else { 38 },
                            velocity: 88,
                            duration_steps: 1,
                        });
                    }
                    // Organic dusty shaker + ghost hats + occasional soft conga/rim
                    for h in (0..16u16).step_by(2) {
                        if rng.chance(85) {
                            notes.push(NoteEvent {
                                step: b + h,
                                pitch: if h % 4 == 2 { 44 } else { 42 },
                                velocity: if h % 4 == 0 { 66 } else { 44 },
                                duration_steps: 1,
                            });
                        }
                    }
                    if rng.chance(55) {
                        notes.push(NoteEvent {
                            step: b + if bar % 2 == 0 { 14 } else { 6 },
                            pitch: if rng.chance(50) { 37 } else { 43 },
                            velocity: 54,
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::Ambient | LiveGenre::Classical => {
                    // Subtle organic minimal pulse (soft rim + dusty shaker + distant conga)
                    if bar % 2 == 0 {
                        notes.push(NoteEvent {
                            step: b,
                            pitch: 36,
                            velocity: 48,
                            duration_steps: 1,
                        });
                    }
                    if rng.chance(65) {
                        notes.push(NoteEvent {
                            step: b + 10,
                            pitch: 37,
                            velocity: 40,
                            duration_steps: 1,
                        });
                    }
                    if rng.chance(55) {
                        notes.push(NoteEvent {
                            step: b + 6,
                            pitch: 44,
                            velocity: 36,
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::DubTechno | LiveGenre::MelodicTechno => {
                    // Crisp, punchy, syncopated micro-house / IDM groove (inspired by @nubivore):
                    // tight dry kick + delicate rim/clave/shaker micro-percussion with clean space
                    for &k in &[0u16, 4, 8, 12] {
                        notes.push(NoteEvent {
                            step: b + k,
                            pitch: 36,
                            velocity: if k == 0 || k == 8 { 116 } else { 104 },
                            duration_steps: 1,
                        });
                    }
                    // Crisp offbeat rim/snap pocket
                    for &r in &[4u16, 12] {
                        notes.push(NoteEvent {
                            step: b + r,
                            pitch: 39,
                            velocity: 92,
                            duration_steps: 1,
                        });
                    }
                    // Syncopated woody clave / rim micro-clicks
                    let clicks: &[u16] = if bar % 2 == 0 {
                        &[3, 7, 10, 14]
                    } else {
                        &[2, 6, 11, 15]
                    };
                    for &c in clicks {
                        if rng.chance(75) {
                            notes.push(NoteEvent {
                                step: b + c,
                                pitch: if c % 2 == 0 { 50 } else { 37 },
                                velocity: 64,
                                duration_steps: 1,
                            });
                        }
                    }
                    // Tight delicate shaker & offbeat hat
                    for h in (0..16u16).step_by(2) {
                        notes.push(NoteEvent {
                            step: b + h,
                            pitch: if h % 4 == 2 { 44 } else { 42 },
                            velocity: if h % 4 == 2 { 74 } else { 46 },
                            duration_steps: 1,
                        });
                    }
                }
                _ => {
                    // Four-on-the-floor club foundation (Techno / Acid / House / Synthwave)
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
                    }
                }
            },
            TrackRole::Bass => match genre {
                LiveGenre::Dubstep => {
                    // Heavy syncopated dubstep wobble/growl bass phrases
                    let hits: &[(u16, u16, i16)] = if bar % 2 == 0 {
                        &[(0, 4, 0), (6, 2, 0), (10, 2, 1), (12, 2, 0), (14, 2, 0)]
                    } else {
                        &[(0, 3, 0), (4, 2, 0), (6, 2, 1), (10, 3, 0), (14, 2, 0)]
                    };
                    for &(st, dur, oct) in hits {
                        notes.push(NoteEvent {
                            step: b + st,
                            pitch: scale_note(oct, deg),
                            velocity: 122,
                            duration_steps: dur,
                        });
                    }
                }
                LiveGenre::Rock => {
                    // Driving 8th-note rock bassline (root + 5th)
                    for s in (0..16u16).step_by(2) {
                        let d = if s == 14 { deg + 4 } else { deg };
                        notes.push(NoteEvent {
                            step: b + s,
                            pitch: scale_note(0, d),
                            velocity: if s % 4 == 0 { 112 } else { 94 },
                            duration_steps: 2,
                        });
                    }
                }
                LiveGenre::Jazz => {
                    // Walking quarter-note jazz bassline
                    let walk = [deg, deg + 2, deg + 4, deg + 5];
                    for (beat, &d) in walk.iter().enumerate() {
                        notes.push(NoteEvent {
                            step: b + (beat as u16) * 4,
                            pitch: scale_note(0, d),
                            velocity: 92,
                            duration_steps: 3,
                        });
                    }
                }
                LiveGenre::Classical => {
                    // Classical cello/basso continuo half notes
                    notes.push(NoteEvent {
                        step: b,
                        pitch: scale_note(0, deg),
                        velocity: 86,
                        duration_steps: 8,
                    });
                    notes.push(NoteEvent {
                        step: b + 8,
                        pitch: scale_note(0, deg + 4),
                        velocity: 80,
                        duration_steps: 8,
                    });
                }
                LiveGenre::House => {
                    // Bouncy syncopated deep house bassline
                    for &(st, oct, dur) in &[
                        (0u16, 0i16, 2u16),
                        (3, 0, 2),
                        (6, 1, 2),
                        (10, 0, 2),
                        (14, 1, 2),
                    ] {
                        notes.push(NoteEvent {
                            step: b + st,
                            pitch: scale_note(oct, deg),
                            velocity: 108,
                            duration_steps: dur,
                        });
                    }
                }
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
                        notes.push(NoteEvent {
                            step: b + idx as u16,
                            pitch: scale_note(octave, note_deg),
                            velocity: if idx % 4 == 2 { 116 } else { 90 },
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
                LiveGenre::Ambient => {
                    notes.push(NoteEvent {
                        step: b,
                        pitch: scale_note(0, deg),
                        velocity: 74,
                        duration_steps: 16,
                    });
                }
                _ => {
                    // Deep sub bass for Dub Techno / Lo-Fi / DnB / Trap
                    notes.push(NoteEvent {
                        step: b,
                        pitch: scale_note(0, deg),
                        velocity: 112,
                        duration_steps: 6,
                    });
                    notes.push(NoteEvent {
                        step: b + 10,
                        pitch: scale_note(0, deg + if rng.chance(40) { 2 } else { 0 }),
                        velocity: 96,
                        duration_steps: 4,
                    });
                }
            },
            TrackRole::Chords | TrackRole::Pad => {
                let chord_degs: &[usize] = match genre {
                    LiveGenre::LofiHiphop | LiveGenre::Jazz => {
                        if bar % 2 == 1 {
                            &[deg, deg + 2, deg + 4, deg + 6, deg + 8] // Lush 9th voicing
                        } else {
                            &[deg, deg + 2, deg + 4, deg + 6] // Warm 7th voicing
                        }
                    }
                    LiveGenre::Ambient | LiveGenre::DubTechno | LiveGenre::MelodicTechno => {
                        if bar % 2 == 0 {
                            &[deg, deg + 4, deg + 6, deg + 8] // Open dreamy add9 / 7th
                        } else {
                            &[deg, deg + 2, deg + 4, deg + 6]
                        }
                    }
                    LiveGenre::House => &[deg, deg + 2, deg + 4, deg + 6],
                    LiveGenre::Rock => &[deg, deg + 4, deg + 7], // Power chord (root, 5th, octave)
                    _ => &[deg, deg + 2, deg + 4],
                };
                if genre == LiveGenre::Jazz && role == TrackRole::Chords {
                    // Syncopated jazz piano comping
                    for &hit in &[0u16, 6, 12] {
                        for &d in chord_degs {
                            notes.push(NoteEvent {
                                step: b + hit,
                                pitch: scale_note(1, d),
                                velocity: 74,
                                duration_steps: 3,
                            });
                        }
                    }
                } else if genre == LiveGenre::House && role == TrackRole::Chords {
                    // Classic syncopated house chord stabs
                    for &hit in &[0u16, 3, 6, 10, 14] {
                        for &d in chord_degs {
                            notes.push(NoteEvent {
                                step: b + hit,
                                pitch: scale_note(1, d),
                                velocity: 78,
                                duration_steps: 2,
                            });
                        }
                    }
                } else if genre == LiveGenre::Rock && role == TrackRole::Chords {
                    for &hit in &[0u16, 4, 8, 12] {
                        for &d in chord_degs {
                            notes.push(NoteEvent {
                                step: b + hit,
                                pitch: scale_note(1, d),
                                velocity: 88,
                                duration_steps: 3,
                            });
                        }
                    }
                } else if matches!(
                    genre,
                    LiveGenre::DubTechno | LiveGenre::MelodicTechno | LiveGenre::LofiHiphop
                ) && role == TrackRole::Chords
                {
                    // Crisp, syncopated plucked chords with breathing space (no muddy 16-step smear!)
                    let voiced = voice_lead_chord(&prev_chord_pitches, chord_degs, &scale_note);
                    let stabs: &[u16] = if bar % 2 == 0 {
                        &[0, 6, 11]
                    } else {
                        &[0, 7, 14]
                    };
                    for (si, &hit) in stabs.iter().enumerate() {
                        for &p in &voiced {
                            notes.push(NoteEvent {
                                step: b + hit,
                                pitch: p,
                                velocity: if si == 0 { 82 } else { 66 },
                                duration_steps: if si == 0 { 4 } else { 2 },
                            });
                        }
                    }
                    prev_chord_pitches = voiced;
                } else {
                    // Smooth voice-led chord voicings (preserves common tones & avoids robotic block jumps)
                    let voiced = voice_lead_chord(&prev_chord_pitches, chord_degs, &scale_note);
                    for &p in &voiced {
                        notes.push(NoteEvent {
                            step: b,
                            pitch: p,
                            velocity: if role == TrackRole::Pad { 62 } else { 76 },
                            duration_steps: if role == TrackRole::Pad { 16 } else { 14 },
                        });
                    }
                    prev_chord_pitches = voiced;
                }
            }
            TrackRole::Arp => {
                if genre == LiveGenre::Classical {
                    // Classic Mozart/Baroque Alberti bass / flowing 8th arpeggio
                    let alberti = [
                        deg,
                        deg + 4,
                        deg + 2,
                        deg + 4,
                        deg,
                        deg + 4,
                        deg + 2,
                        deg + 7,
                    ];
                    for (idx, &d) in alberti.iter().enumerate() {
                        notes.push(NoteEvent {
                            step: b + (idx as u16) * 2,
                            pitch: scale_note(1, d),
                            velocity: if idx % 4 == 0 { 86 } else { 70 },
                            duration_steps: 2,
                        });
                    }
                } else {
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
            }
            TrackRole::Lead => {
                if genre == LiveGenre::Classical {
                    // Lyrical expressive classical melody
                    let motif = [0usize, 2, 4, 3, 2, 1, 2, 0];
                    for slot in 0..4u16 {
                        let d = deg + motif[(bar as usize * 2 + slot as usize) % motif.len()];
                        notes.push(NoteEvent {
                            step: b + slot * 4,
                            pitch: scale_note(2, d),
                            velocity: 88,
                            duration_steps: 4,
                        });
                    }
                } else if genre == LiveGenre::Ambient {
                    // Sparse echoing glass/kalimba phrases with breathing space
                    let motifs: [[usize; 4]; 4] =
                        [[0, 2, 4, 7], [4, 2, 0, 5], [0, 4, 6, 4], [2, 5, 4, 0]];
                    let motif = motifs[(seed as usize + bar as usize / 2) % motifs.len()];
                    let step_a = if bar % 2 == 0 { 0 } else { 4 };
                    notes.push(NoteEvent {
                        step: b + step_a,
                        pitch: scale_note(2, deg + motif[(bar as usize) % 4]),
                        velocity: 68,
                        duration_steps: 8,
                    });
                    if rng.chance(60) {
                        notes.push(NoteEvent {
                            step: b + 10,
                            pitch: scale_note(2, deg + motif[(bar as usize + 2) % 4]),
                            velocity: 56,
                            duration_steps: 6,
                        });
                    }
                } else {
                    // Expressive multi-contour call-and-response melody with intentional rests
                    let motifs: [[usize; 8]; 5] = [
                        [0, 2, 4, 2, 5, 4, 2, 0],
                        [4, 2, 0, 2, 4, 6, 4, 2],
                        [0, 4, 2, 5, 4, 2, 1, 0],
                        [2, 4, 6, 4, 2, 0, 2, 4],
                        [0, 2, 5, 4, 2, 4, 6, 4],
                    ];
                    let motif = motifs[(seed as usize) % motifs.len()];
                    let density = match genre {
                        LiveGenre::LofiHiphop | LiveGenre::DubTechno => 58,
                        LiveGenre::Jazz => 68,
                        _ => 72,
                    };
                    for slot in 0..4u16 {
                        if rng.chance(density) {
                            let d = deg + motif[(bar as usize * 2 + slot as usize) % motif.len()];
                            let sync = if slot % 2 == 1 && rng.chance(65) {
                                2
                            } else {
                                0
                            };
                            notes.push(NoteEvent {
                                step: b + slot * 4 + sync,
                                pitch: scale_note(2, d),
                                velocity: if slot == 0 { 88 } else { 76 },
                                duration_steps: if matches!(genre, LiveGenre::LofiHiphop) {
                                    4
                                } else {
                                    3
                                },
                            });
                        }
                    }
                }
            }
            TrackRole::DubStab => {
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
        LiveGenre::Classical => &[
            ("cello-bass", TrackRole::Bass, 0),
            ("piano-alberti", TrackRole::Arp, 1),
            ("strings-pad", TrackRole::Pad, 2),
            ("violin-lead", TrackRole::Lead, 3),
        ],
        LiveGenre::Ambient => &[
            ("deep-drone", TrackRole::Bass, 0),
            ("tape-pad", TrackRole::Pad, 1),
            ("glass-pluck", TrackRole::Lead, 2),
            ("dub-echo", TrackRole::DubStab, 3),
        ],
        LiveGenre::Rock => &[
            ("rock-drums", TrackRole::Drums, 9),
            ("rock-bass", TrackRole::Bass, 0),
            ("power-chords", TrackRole::Chords, 1),
            ("guitar-lead", TrackRole::Lead, 2),
        ],
        LiveGenre::Jazz => &[
            ("jazz-drums", TrackRole::Drums, 9),
            ("walking-bass", TrackRole::Bass, 0),
            ("rhodes-comp", TrackRole::Chords, 1),
            ("jazz-lead", TrackRole::Lead, 2),
        ],
        LiveGenre::Dubstep => &[
            ("halftime-drums", TrackRole::Drums, 9),
            ("wobble-bass", TrackRole::Bass, 0),
            ("acid-stab", TrackRole::DubStab, 1),
            ("dark-pad", TrackRole::Pad, 2),
        ],
        LiveGenre::Trap => &[
            ("trap-drums", TrackRole::Drums, 9),
            ("808-sub", TrackRole::Bass, 0),
            ("bell-arp", TrackRole::Arp, 1),
            ("dark-pad", TrackRole::Pad, 2),
        ],
        LiveGenre::House => &[
            ("house-drums", TrackRole::Drums, 9),
            ("house-bass", TrackRole::Bass, 0),
            ("house-chords", TrackRole::Chords, 1),
            ("vocal-stab", TrackRole::DubStab, 2),
        ],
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
            ("kalimba-lead", TrackRole::Lead, 2),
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

/// Post-apocalyptic FM radio station entry mapped across 87.5..=108.0 MHz.
#[derive(Debug, Clone, Copy)]
pub struct RadioStation {
    pub frequency_mhz: f32,
    pub genre: LiveGenre,
    pub name: &'static str,
    pub default_key: &'static str,
}

/// All 14 `LiveGenre`s mapped across the analog FM dial (87.5..=108.0 MHz).
pub const RADIO_STATIONS: &[RadioStation] = &[
    RadioStation {
        frequency_mhz: 88.1,
        genre: LiveGenre::Ambient,
        name: "ASHES AMBIENT",
        default_key: "D minor",
    },
    RadioStation {
        frequency_mhz: 89.5,
        genre: LiveGenre::Classical,
        name: "VAULT CHAMBER CLASSICAL",
        default_key: "C minor",
    },
    RadioStation {
        frequency_mhz: 90.9,
        genre: LiveGenre::LofiHiphop,
        name: "SPREE RAIN LO-FI",
        default_key: "C major",
    },
    RadioStation {
        frequency_mhz: 92.3,
        genre: LiveGenre::Jazz,
        name: "RUINS JAZZ",
        default_key: "G minor",
    },
    RadioStation {
        frequency_mhz: 93.7,
        genre: LiveGenre::DubTechno,
        name: "SUBWAY DUB",
        default_key: "F minor",
    },
    RadioStation {
        frequency_mhz: 95.1,
        genre: LiveGenre::BerlinTechno,
        name: "BUNKER 04 TECHNO",
        default_key: "F minor",
    },
    RadioStation {
        frequency_mhz: 96.5,
        genre: LiveGenre::AcidHouse,
        name: "ACID FALLOUT",
        default_key: "A minor",
    },
    RadioStation {
        frequency_mhz: 97.9,
        genre: LiveGenre::House,
        name: "RUST BELT HOUSE",
        default_key: "D minor",
    },
    RadioStation {
        frequency_mhz: 99.3,
        genre: LiveGenre::MelodicTechno,
        name: "IRON HORIZON MELODIC",
        default_key: "E minor",
    },
    RadioStation {
        frequency_mhz: 100.7,
        genre: LiveGenre::Synthwave,
        name: "NEON WASTELAND",
        default_key: "A minor",
    },
    RadioStation {
        frequency_mhz: 102.1,
        genre: LiveGenre::Rock,
        name: "OUTPOST ROCK",
        default_key: "E minor",
    },
    RadioStation {
        frequency_mhz: 103.5,
        genre: LiveGenre::Trap,
        name: "FALLOUT 808 TRAP",
        default_key: "C minor",
    },
    RadioStation {
        frequency_mhz: 104.9,
        genre: LiveGenre::Dubstep,
        name: "REACTOR DUBSTEP",
        default_key: "F minor",
    },
    RadioStation {
        frequency_mhz: 106.7,
        genre: LiveGenre::DrumAndBass,
        name: "SOLAR DNB",
        default_key: "G minor",
    },
];

/// Map any FM frequency (`87.5..=108.0 MHz`) to the nearest `(LiveGenre, station_name, signal_strength 0.0..=1.0)`.
/// Tuning between stations naturally drops signal strength so radio static swells realistically.
pub fn station_for_frequency(mhz: f32) -> (LiveGenre, &'static str, f32) {
    let clamped = if mhz.is_finite() {
        mhz.clamp(87.5, 108.0)
    } else {
        95.1
    };
    let mut best = &RADIO_STATIONS[0];
    let mut best_dist = (clamped - best.frequency_mhz).abs();
    for st in RADIO_STATIONS.iter().skip(1) {
        let d = (clamped - st.frequency_mhz).abs();
        if d < best_dist {
            best = st;
            best_dist = d;
        }
    }
    // Full lock within 0.1 MHz; drops linearly to 0.08 between stations (~0.7 MHz away)
    let strength = (1.0 - (best_dist - 0.08).max(0.0) / 0.72).clamp(0.08, 1.0);
    (best.genre, best.name, strength)
}

/// Look up the canonical `RadioStation` entry for a given `LiveGenre`.
pub fn station_info_for_genre(genre: LiveGenre) -> &'static RadioStation {
    RADIO_STATIONS
        .iter()
        .find(|s| s.genre == genre)
        .unwrap_or(&RADIO_STATIONS[5])
}

/// Canonical FM frequency for a given `LiveGenre`.
pub fn frequency_for_genre(genre: LiveGenre) -> f32 {
    station_info_for_genre(genre).frequency_mhz
}

fn mix_u64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// Procedurally evolve a clip for a monotonic `bar_index: u64` so the endless audio engine
/// continuously drifts (fills, velocity humanization, scale-locked melodic drift, octave jumps,
/// harmonic inversions, and energy-scaled density) and never repeats identically.
#[allow(clippy::too_many_arguments)]
pub fn evolve_track_clip(
    genre: LiveGenre,
    role: TrackRole,
    key: &str,
    bar_index: u64,
    bars: u8,
    energy: f32,
    mutation_rate: f32,
    seed: u64,
) -> Clip {
    let bars = bars.clamp(1, 8);
    let energy = if energy.is_finite() {
        energy.clamp(0.0, 1.0)
    } else {
        0.65
    };
    let mutation = if mutation_rate.is_finite() {
        mutation_rate.clamp(0.0, 1.0)
    } else {
        0.45
    };

    let bar_seed = mix_u64(seed ^ bar_index.wrapping_mul(0x517C_C1B7_2722_0A95));
    let mut clip = generate_role_clip(genre, role, key, bars, bar_seed);
    mutate_clip_for_bar(
        &mut clip, genre, role, key, bar_index, energy, mutation, bar_seed,
    );
    clip
}

/// Mutate an existing clip in place for `bar_index` with scale-locked drift, fills, and energy scaling.
#[allow(clippy::too_many_arguments)]
pub fn mutate_clip_for_bar(
    clip: &mut Clip,
    genre: LiveGenre,
    role: TrackRole,
    key: &str,
    bar_index: u64,
    energy: f32,
    mutation_rate: f32,
    seed: u64,
) {
    let (bass_root, scale) = parse_key(key);
    let max_steps = clip.total_steps().max(16);
    let mut rng = Rng::new(mix_u64(seed ^ bar_index.wrapping_mul(0x9E37_79B9)));

    let snap_to_scale = |pitch: u8, min_p: u8, max_p: u8| -> u8 {
        let clamped = pitch.clamp(min_p, max_p);
        let root_pc = bass_root % 12;
        let pc = (clamped + 12 - root_pc) % 12;
        if scale.contains(&pc) {
            return clamped;
        }
        // Snap to nearest interval in scale
        let mut best_iv = scale[0];
        let mut best_diff = 12u8;
        for &iv in scale {
            let diff = pc.abs_diff(iv).min(12 - pc.abs_diff(iv));
            if diff < best_diff {
                best_diff = diff;
                best_iv = iv;
            }
        }
        let oct = clamped / 12;
        let candidate = (oct * 12 + ((root_pc + best_iv) % 12)).clamp(min_p, max_p);
        candidate.min(127)
    };

    let scale_note = |octave_shift: i16, degree: usize| -> u8 {
        let oct = (degree / scale.len()) as i16 + octave_shift;
        let deg = degree % scale.len();
        (i16::from(bass_root) + oct * 12 + i16::from(scale[deg])).clamp(24, 96) as u8
    };

    // 1. Section-aware arrangement arc & energy-scaled density thinning
    let section = section_for_bar(bar_index, seed);
    let effective_energy = match section {
        SectionPhase::Drift => (energy * 0.65).clamp(0.15, 0.70),
        SectionPhase::Breakdown => (energy * 0.40).clamp(0.10, 0.45),
        SectionPhase::Groove => energy,
        SectionPhase::Bloom => (energy + 0.08).clamp(0.0, 1.0),
        SectionPhase::Peak => (energy + 0.18).clamp(0.0, 1.0),
    };

    if effective_energy < 0.48 || matches!(section, SectionPhase::Breakdown) {
        let drop_pct = if matches!(section, SectionPhase::Breakdown) && role == TrackRole::Drums {
            72
        } else {
            ((0.50 - effective_energy).max(0.0) * 95.0) as u32
        };
        clip.notes.retain(|n| {
            let step_in_bar = n.step % 16;
            let anchor = (role == TrackRole::Pad)
                || (role == TrackRole::Chords && step_in_bar == 0)
                || (role == TrackRole::Bass
                    && step_in_bar == 0
                    && section != SectionPhase::Breakdown)
                || (role == TrackRole::Drums
                    && section != SectionPhase::Breakdown
                    && (n.pitch == 36 || n.pitch == 38 || n.pitch == 39));
            anchor || !rng.chance(drop_pct)
        });
    }

    // 2. Velocity humanization & energy scaling across all notes
    let vel_scale = 0.70 + effective_energy * 0.36;
    let humanize_span = (4.0 + mutation_rate * 14.0) as i32;
    for note in &mut clip.notes {
        let jitter = (rng.next_u32() as i32).rem_euclid(humanize_span * 2 + 1) - humanize_span;
        let scaled = (f32::from(note.velocity) * vel_scale) as i32 + jitter;
        note.velocity = scaled.clamp(24, 127) as u8;
    }

    let mut_pct = (mutation_rate * 100.0) as u32;
    let is_fill_bar = (bar_index % 4 == 3) || (bar_index % 8 == 7);

    // 3. Role-specific procedural mutations
    match role {
        TrackRole::Drums => {
            // Euclidean / syncopated drum fills on every 4th & 8th bar
            if is_fill_bar && energy > 0.25 {
                let target_bar = (bar_index % u64::from(clip.bars.max(1))) as u16;
                let base = target_bar * 16;
                let fill_steps: &[u16] = if bar_index % 8 == 7 {
                    &[10, 11, 12, 13, 14, 15]
                } else {
                    &[12, 13, 14, 15]
                };
                for (i, &fs) in fill_steps.iter().enumerate() {
                    let step = base + fs;
                    if step < max_steps && rng.chance((55 + (energy * 40.0) as u32).min(95)) {
                        let pitch = match (i + (bar_index as usize)) % 3 {
                            0 => 38, // snare
                            1 => 37, // rimshot
                            _ => 39, // clap
                        };
                        clip.notes.push(NoteEvent {
                            step,
                            pitch,
                            velocity: (72 + (i as u8) * 9).min(125),
                            duration_steps: 1,
                        });
                    }
                }
            }
            // Euclidean organic micro-percussion layer (polyrhythmic shaker / rim / wood)
            if matches!(
                genre,
                LiveGenre::LofiHiphop
                    | LiveGenre::DubTechno
                    | LiveGenre::MelodicTechno
                    | LiveGenre::Jazz
                    | LiveGenre::Ambient
            ) && effective_energy > 0.28
                && rng.chance(mut_pct.max(40))
            {
                let pulses = match bar_index % 4 {
                    0 => 3,
                    1 => 5,
                    2 => 7,
                    _ => 5,
                };
                let euclid = euclidean_steps(pulses, 16, (bar_index as usize * 3) % 16);
                let target_bar = (bar_index % u64::from(clip.bars.max(1))) as u16;
                let base = target_bar * 16;
                for (step_idx, &hit) in euclid.iter().enumerate() {
                    if hit && rng.chance(55) {
                        let step = base + step_idx as u16;
                        if step < max_steps {
                            let pitch = if step_idx % 3 == 0 { 37 } else { 42 };
                            clip.notes.push(NoteEvent {
                                step,
                                pitch,
                                velocity: (34 + (effective_energy * 28.0) as u8).clamp(26, 74),
                                duration_steps: 1,
                            });
                        }
                    }
                }
            }
            // High energy adds driving 16th ghost hats
            if energy > 0.68 && rng.chance(mut_pct.max(30)) {
                let step = ((bar_index * 3) as u16 % max_steps) | 1;
                if step < max_steps {
                    clip.notes.push(NoteEvent {
                        step,
                        pitch: if rng.chance(25) { 46 } else { 42 },
                        velocity: (52 + (energy * 35.0) as u8).min(110),
                        duration_steps: 1,
                    });
                }
            }
        }
        TrackRole::Bass => {
            // Octave jumps & scale-locked passing tones
            for note in &mut clip.notes {
                if rng.chance(mut_pct / 3) && note.step % 4 != 0 {
                    if rng.chance(50) && note.pitch <= 48 {
                        note.pitch = (note.pitch + 12).min(64);
                    } else {
                        let shift: i8 = if rng.chance(50) { 2 } else { -2 };
                        let candidate =
                            (i16::from(note.pitch) + i16::from(shift)).clamp(28, 60) as u8;
                        note.pitch = snap_to_scale(candidate, 28, 60);
                    }
                }
            }
            // Syncopated ghost bass note on higher energy
            if energy > 0.50 && rng.chance(mut_pct.max(25)) {
                let ghost_step = ((bar_index * 5 + 15) as u16) % max_steps;
                let deg = ((bar_index as usize) * 2) % scale.len();
                clip.notes.push(NoteEvent {
                    step: ghost_step,
                    pitch: scale_note(0, deg),
                    velocity: (66 + (energy * 30.0) as u8).clamp(40, 112),
                    duration_steps: 1,
                });
            }
        }
        TrackRole::Chords | TrackRole::Pad => {
            // Harmonic inversion shifts + occasional modal interchange color tone (Dorian #6 / Lydian #4)
            let inv_mode = (bar_index / 2) % 3;
            let modal_color = bar_index.is_multiple_of(6) && rng.chance(mut_pct.max(30));
            if inv_mode > 0 && rng.chance(mut_pct.max(35)) {
                for (i, note) in clip.notes.iter_mut().enumerate() {
                    if inv_mode == 1 && i % 3 == 0 && note.pitch <= 64 {
                        note.pitch = (note.pitch + 12).min(79);
                    } else if inv_mode == 2 && i % 3 == 2 && note.pitch >= 56 {
                        note.pitch = (note.pitch - 12).max(44);
                    }
                }
            }
            if modal_color && !clip.notes.is_empty() {
                // Borrow a warm modal upper extension (9th or 11th) on one chord voice
                let target_idx = (bar_index as usize) % clip.notes.len();
                if let Some(note) = clip.notes.get_mut(target_idx) {
                    let ext_deg = if bar_index.is_multiple_of(12) { 1 } else { 3 };
                    note.pitch = scale_note(2, ext_deg).clamp(55, 84);
                }
            }
        }
        TrackRole::Arp | TrackRole::Lead | TrackRole::DubStab => {
            // Scale-locked melodic motif drift
            let drift_deg = (bar_index as usize) % scale.len();
            for note in &mut clip.notes {
                if rng.chance(mut_pct / 2) {
                    let delta: i16 = if rng.chance(55) { 2 } else { -2 };
                    let shifted = (i16::from(note.pitch) + delta).clamp(52, 92) as u8;
                    note.pitch = snap_to_scale(shifted, 52, 92);
                }
            }
            // Euclidean polyrhythmic pluck accents (E(5,16) or E(3,16)) for organic variation
            if effective_energy > 0.35 && rng.chance(mut_pct.max(35)) {
                let pulses = if matches!(genre, LiveGenre::Ambient) {
                    3
                } else {
                    5
                };
                let euclid = euclidean_steps(pulses, 16, (bar_index as usize * 5 + 2) % 16);
                let target_bar = (bar_index % u64::from(clip.bars.max(1))) as u16;
                let base = target_bar * 16;
                for (idx, &hit) in euclid.iter().enumerate() {
                    if hit && rng.chance(45) {
                        let step = base + idx as u16;
                        if step < max_steps {
                            clip.notes.push(NoteEvent {
                                step,
                                pitch: scale_note(2, (drift_deg + idx) % scale.len()),
                                velocity: (58 + (effective_energy * 32.0) as u8).clamp(40, 108),
                                duration_steps: if role == TrackRole::DubStab { 2 } else { 1 },
                            });
                        }
                    }
                }
            }
        }
    }

    // Guarantee safety bounds on all mutated notes
    for note in &mut clip.notes {
        note.step %= max_steps;
        note.pitch = note.pitch.min(127);
        note.velocity = note.velocity.clamp(1, 127);
        note.duration_steps = note.duration_steps.clamp(1, 32);
    }
    clip.name = format!(
        "{} {} · bar {}",
        genre.display_name(),
        role.as_str(),
        bar_index
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_14_live_genres_generate_valid_music_patterns() {
        assert_eq!(LiveGenre::ALL.len(), 14);
        for (i, &genre) in LiveGenre::ALL.iter().enumerate() {
            let pattern = generate_genre_session(genre, "F minor", i as u64 + 1);
            assert!(
                pattern.validate().is_ok(),
                "genre {:?} failed validation: {:?}",
                genre,
                pattern.validate()
            );
        }
    }

    #[test]
    fn frequency_dial_covers_all_14_genres_and_drops_signal_between_stations() {
        assert_eq!(RADIO_STATIONS.len(), 14);
        for st in RADIO_STATIONS {
            let (genre, name, strength) = station_for_frequency(st.frequency_mhz);
            assert_eq!(genre, st.genre);
            assert_eq!(name, st.name);
            assert!(
                strength > 0.95,
                "expected strong lock on {}, got {strength}",
                st.name
            );
        }
        // Halfway between 95.1 (BUNKER 04 TECHNO) and 96.5 (ACID FALLOUT) is 95.8 MHz
        let (_, _, mid_strength) = station_for_frequency(95.8);
        assert!(
            mid_strength < 0.35,
            "expected weak signal between stations, got {mid_strength}"
        );
    }

    #[test]
    fn endless_evolution_never_repeats_identically_across_bars() {
        let clip_bar_1 = evolve_track_clip(
            LiveGenre::BerlinTechno,
            TrackRole::Drums,
            "F minor",
            1,
            4,
            0.80,
            0.65,
            42,
        );
        let clip_bar_2 = evolve_track_clip(
            LiveGenre::BerlinTechno,
            TrackRole::Drums,
            "F minor",
            2,
            4,
            0.80,
            0.65,
            42,
        );
        let clip_bar_4 = evolve_track_clip(
            LiveGenre::BerlinTechno,
            TrackRole::Drums,
            "F minor",
            3,
            4,
            0.80,
            0.65,
            42,
        );
        assert_ne!(clip_bar_1.notes, clip_bar_2.notes);
        assert_ne!(clip_bar_2.notes, clip_bar_4.notes);
    }

    #[test]
    fn euclidean_steps_and_modal_scales_behave_accurately() {
        let e5_16 = euclidean_steps(5, 16, 0);
        assert_eq!(e5_16.len(), 16);
        assert_eq!(e5_16.iter().filter(|&&x| x).count(), 5);

        let e3_8 = euclidean_steps(3, 8, 1);
        assert_eq!(e3_8.len(), 8);
        assert_eq!(e3_8.iter().filter(|&&x| x).count(), 3);

        let (root_d, dorian) = parse_key("D dorian");
        assert_eq!(root_d, 38);
        assert_eq!(dorian, &[0, 2, 3, 5, 7, 9, 10]);

        let (root_f, lydian) = parse_key("F lydian");
        assert_eq!(root_f, 41);
        assert_eq!(lydian, &[0, 2, 4, 6, 7, 9, 11]);

        let (_, phrygian) = parse_key("E phrygian");
        assert_eq!(phrygian, &[0, 1, 3, 5, 7, 8, 10]);

        let (_, penta) = parse_key("A minor pentatonic");
        assert_eq!(penta, &[0, 3, 5, 7, 10]);
    }
}
