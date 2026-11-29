//! Instant offline genre-based live session & on-the-fly single-track generator.
//! Supports 28 distinct genres (electronic, hip-hop, jazz, bossa, funk, dub, afrobeat,
//! shoegaze, post-rock, rock, classical, neo-classical, ambient, dark-ambient, drone)
//! producing musically coherent, scale-locked multi-track jams or individual tracks
//! ready to launch quantized on the next bar.

use crate::engine::live::{Clip, SynthPatch};
use crate::schema::{Instrument, MusicPattern, NoteEvent, Track};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LiveGenre {
    Ambient,
    DarkAmbient,
    Drone,
    Classical,
    NeoClassical,
    LofiHiphop,
    Jazz,
    BossaNova,
    SoulFunk,
    ReggaeDub,
    Downtempo,
    Afrobeat,
    BerlinTechno,
    MinimalTechno,
    DubTechno,
    AcidHouse,
    House,
    DeepHouse,
    MelodicTechno,
    Synthwave,
    Vaporwave,
    Shoegaze,
    PostRock,
    Rock,
    Trap,
    Dubstep,
    DrumAndBass,
    LiquidDnb,
}

impl LiveGenre {
    #[allow(dead_code)]
    pub const ALL: &'static [LiveGenre] = &[
        LiveGenre::Ambient,
        LiveGenre::DarkAmbient,
        LiveGenre::Drone,
        LiveGenre::Classical,
        LiveGenre::NeoClassical,
        LiveGenre::LofiHiphop,
        LiveGenre::Jazz,
        LiveGenre::BossaNova,
        LiveGenre::SoulFunk,
        LiveGenre::ReggaeDub,
        LiveGenre::Downtempo,
        LiveGenre::Afrobeat,
        LiveGenre::BerlinTechno,
        LiveGenre::MinimalTechno,
        LiveGenre::DubTechno,
        LiveGenre::AcidHouse,
        LiveGenre::House,
        LiveGenre::DeepHouse,
        LiveGenre::MelodicTechno,
        LiveGenre::Synthwave,
        LiveGenre::Vaporwave,
        LiveGenre::Shoegaze,
        LiveGenre::PostRock,
        LiveGenre::Rock,
        LiveGenre::Trap,
        LiveGenre::Dubstep,
        LiveGenre::DrumAndBass,
        LiveGenre::LiquidDnb,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ambient => "ambient",
            Self::DarkAmbient => "dark-ambient",
            Self::Drone => "drone",
            Self::Classical => "classical",
            Self::NeoClassical => "neo-classical",
            Self::LofiHiphop => "lofi-hiphop",
            Self::Jazz => "jazz",
            Self::BossaNova => "bossa-nova",
            Self::SoulFunk => "soul-funk",
            Self::ReggaeDub => "reggae-dub",
            Self::Downtempo => "downtempo",
            Self::Afrobeat => "afrobeat",
            Self::BerlinTechno => "berlin-techno",
            Self::MinimalTechno => "minimal-techno",
            Self::DubTechno => "dub-techno",
            Self::AcidHouse => "acid-house",
            Self::House => "house",
            Self::DeepHouse => "deep-house",
            Self::MelodicTechno => "melodic-techno",
            Self::Synthwave => "synthwave",
            Self::Vaporwave => "vaporwave",
            Self::Shoegaze => "shoegaze",
            Self::PostRock => "post-rock",
            Self::Rock => "rock",
            Self::Trap => "trap",
            Self::Dubstep => "dubstep",
            Self::DrumAndBass => "drum-and-bass",
            Self::LiquidDnb => "liquid-dnb",
        }
    }

    #[allow(dead_code)]
    pub fn as_slug(self) -> &'static str {
        self.as_str()
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Ambient => "Ambient",
            Self::DarkAmbient => "Dark Ambient",
            Self::Drone => "Drone",
            Self::Classical => "Classical",
            Self::NeoClassical => "Neo-Classical",
            Self::LofiHiphop => "Lo-Fi Hip-Hop",
            Self::Jazz => "Jazz",
            Self::BossaNova => "Bossa Nova",
            Self::SoulFunk => "Soul Funk",
            Self::ReggaeDub => "Reggae Dub",
            Self::Downtempo => "Downtempo",
            Self::Afrobeat => "Afrobeat",
            Self::BerlinTechno => "Berlin Techno",
            Self::MinimalTechno => "Minimal Techno",
            Self::DubTechno => "Dub Techno",
            Self::AcidHouse => "Acid House",
            Self::House => "House",
            Self::DeepHouse => "Deep House",
            Self::MelodicTechno => "Melodic Techno",
            Self::Synthwave => "Synthwave",
            Self::Vaporwave => "Vaporwave",
            Self::Shoegaze => "Shoegaze",
            Self::PostRock => "Post-Rock",
            Self::Rock => "Rock",
            Self::Trap => "Trap",
            Self::Dubstep => "Dubstep",
            Self::DrumAndBass => "Drum & Bass",
            Self::LiquidDnb => "Liquid DnB",
        }
    }

    pub fn parse(s: &str) -> Self {
        let lower = s.trim().to_lowercase();
        if lower.contains("dark-ambient") || (lower.contains("dark") && lower.contains("ambient")) {
            Self::DarkAmbient
        } else if lower.contains("drone") {
            Self::Drone
        } else if lower.contains("neo-classic")
            || lower.contains("neoclassic")
            || (lower.contains("neo") && lower.contains("classic"))
        {
            Self::NeoClassical
        } else if lower.contains("bossa") || lower.contains("samba") {
            Self::BossaNova
        } else if lower.contains("soul") || lower.contains("funk") {
            Self::SoulFunk
        } else if lower.contains("reggae") || lower.contains("roots-dub") {
            Self::ReggaeDub
        } else if lower.contains("downtempo")
            || lower.contains("trip-hop")
            || lower.contains("triphop")
        {
            Self::Downtempo
        } else if lower.contains("afro") {
            Self::Afrobeat
        } else if lower.contains("minimal") {
            Self::MinimalTechno
        } else if lower.contains("deep-house")
            || (lower.contains("deep") && lower.contains("house"))
        {
            Self::DeepHouse
        } else if lower.contains("vapor") {
            Self::Vaporwave
        } else if lower.contains("shoegaze")
            || lower.contains("gaze")
            || lower.contains("dream-pop")
        {
            Self::Shoegaze
        } else if lower.contains("post-rock")
            || lower.contains("postrock")
            || (lower.contains("post") && lower.contains("rock"))
        {
            Self::PostRock
        } else if lower.contains("liquid") {
            Self::LiquidDnb
        } else if lower.contains("dubstep") {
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
        } else if lower.contains("jazz") {
            Self::Jazz
        } else if lower.contains("classic")
            || lower.contains("orchestr")
            || lower.contains("baroque")
        {
            Self::Classical
        } else if lower.contains("ambient") || lower.contains("chill") {
            Self::Ambient
        } else if lower.contains("house") {
            Self::House
        } else {
            Self::BerlinTechno
        }
    }

    pub fn default_bpm(self) -> u16 {
        match self {
            Self::Ambient => 76,
            Self::DarkAmbient => 64,
            Self::Drone => 60,
            Self::Classical => 96,
            Self::NeoClassical => 76,
            Self::LofiHiphop => 82,
            Self::Jazz => 116,
            Self::BossaNova => 122,
            Self::SoulFunk => 108,
            Self::ReggaeDub => 76,
            Self::Downtempo => 90,
            Self::Afrobeat => 116,
            Self::BerlinTechno => 134,
            Self::MinimalTechno => 128,
            Self::DubTechno => 122,
            Self::AcidHouse => 126,
            Self::House => 124,
            Self::DeepHouse => 121,
            Self::MelodicTechno => 125,
            Self::Synthwave => 110,
            Self::Vaporwave => 80,
            Self::Shoegaze => 122,
            Self::PostRock => 108,
            Self::Rock => 124,
            Self::Trap => 142,
            Self::Dubstep => 140,
            Self::DrumAndBass => 172,
            Self::LiquidDnb => 174,
        }
    }

    pub fn default_swing(self) -> f32 {
        match self {
            Self::Jazz => 0.34,
            Self::LofiHiphop => 0.24,
            Self::ReggaeDub => 0.18,
            Self::SoulFunk | Self::Downtempo | Self::DeepHouse => 0.16,
            Self::House | Self::AcidHouse | Self::DubTechno => 0.14,
            Self::Afrobeat => 0.12,
            Self::BossaNova | Self::MinimalTechno => 0.08,
            Self::Vaporwave => 0.06,
            Self::BerlinTechno | Self::MelodicTechno => 0.04,
            Self::Dubstep
            | Self::Trap
            | Self::DrumAndBass
            | Self::LiquidDnb
            | Self::Synthwave
            | Self::Shoegaze
            | Self::PostRock
            | Self::Rock
            | Self::Classical
            | Self::NeoClassical
            | Self::Ambient
            | Self::DarkAmbient
            | Self::Drone => 0.0,
        }
    }

    #[allow(dead_code)]
    pub fn default_key(self) -> &'static str {
        station_info_for_genre(self).default_key
    }

    /// Whether kick-triggered club sidechain ducking suits this genre.
    pub fn uses_club_sidechain(self) -> bool {
        matches!(
            self,
            Self::BerlinTechno
                | Self::MinimalTechno
                | Self::AcidHouse
                | Self::MelodicTechno
                | Self::DubTechno
                | Self::House
                | Self::DeepHouse
                | Self::Dubstep
                | Self::Synthwave
                | Self::DrumAndBass
                | Self::LiquidDnb
        )
    }

    /// Choose a musically authentic time signature (in 16th-note steps per bar) for this genre.
    /// Club/dance genres stay anchored in 4/4 (16 steps), while jazz, post-rock, prog rock,
    /// classical, afrobeat, downtempo, and ambient can organically land in odd or compound meters
    /// (3/4 = 12, 7/8 = 14, 9/8 = 18, 5/4 = 20).
    pub fn time_signature_steps(self, seed: u64) -> u8 {
        let pick = (mix_u64(seed ^ 0x71A3_5501) % 100) as u8;
        match self {
            Self::Jazz => match pick {
                0..=59 => 16,  // 4/4 swing
                60..=82 => 20, // 5/4 (Take Five feel)
                _ => 12,       // 3/4 jazz waltz
            },
            Self::PostRock => match pick {
                0..=54 => 16,  // 4/4
                55..=79 => 14, // 7/8 math/post-rock
                _ => 20,       // 5/4 cinematic
            },
            Self::Rock => match pick {
                0..=69 => 16,  // 4/4
                70..=86 => 14, // 7/8 prog rock
                _ => 20,       // 5/4
            },
            Self::Classical | Self::NeoClassical => match pick {
                0..=54 => 16, // 4/4
                _ => 12,      // 3/4 waltz / 6/8 compound
            },
            Self::Afrobeat => match pick {
                0..=64 => 16, // 4/4
                _ => 12,      // 12/8 West African bell
            },
            Self::Ambient | Self::DarkAmbient | Self::Drone | Self::Downtempo => match pick {
                0..=54 => 16,  // 4/4
                55..=72 => 14, // 7/8
                73..=87 => 18, // 9/8 (Eastern/Balkan/floating)
                _ => 20,       // 5/4
            },
            _ => 16,
        }
    }

    /// Human-readable time signature label for a given `steps_per_bar`.
    pub fn time_signature_label(steps_per_bar: u8) -> &'static str {
        match steps_per_bar {
            12 => "3/4",
            14 => "7/8",
            18 => "9/8",
            20 => "5/4",
            _ => "4/4",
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
                LiveGenre::Jazz | LiveGenre::Classical | LiveGenre::NeoClassical => {
                    SynthPatch::ElectricPiano
                }
                LiveGenre::Ambient
                | LiveGenre::DarkAmbient
                | LiveGenre::Drone
                | LiveGenre::LofiHiphop
                | LiveGenre::DubTechno
                | LiveGenre::ReggaeDub
                | LiveGenre::Downtempo
                | LiveGenre::DeepHouse
                | LiveGenre::MinimalTechno
                | LiveGenre::LiquidDnb => SynthPatch::SubDrone,
                _ => SynthPatch::AcidBass,
            },
            Self::Chords => match genre {
                LiveGenre::LofiHiphop
                | LiveGenre::Jazz
                | LiveGenre::BossaNova
                | LiveGenre::Downtempo
                | LiveGenre::Vaporwave => SynthPatch::LoFiKeys,
                LiveGenre::House
                | LiveGenre::DeepHouse
                | LiveGenre::SoulFunk
                | LiveGenre::ReggaeDub
                | LiveGenre::Afrobeat
                | LiveGenre::Classical
                | LiveGenre::NeoClassical
                | LiveGenre::LiquidDnb => SynthPatch::ElectricPiano,
                LiveGenre::Ambient
                | LiveGenre::DarkAmbient
                | LiveGenre::Drone
                | LiveGenre::DubTechno => SynthPatch::TapePad,
                LiveGenre::Rock | LiveGenre::Shoegaze => SynthPatch::SuperSaw,
                _ => SynthPatch::WarmPad,
            },
            Self::Pad => match genre {
                LiveGenre::Ambient
                | LiveGenre::DarkAmbient
                | LiveGenre::Drone
                | LiveGenre::LofiHiphop
                | LiveGenre::DubTechno
                | LiveGenre::MelodicTechno
                | LiveGenre::Shoegaze
                | LiveGenre::PostRock
                | LiveGenre::Downtempo => SynthPatch::TapePad,
                _ => SynthPatch::WarmPad,
            },
            Self::Arp => match genre {
                LiveGenre::Classical
                | LiveGenre::NeoClassical
                | LiveGenre::Ambient
                | LiveGenre::LofiHiphop
                | LiveGenre::PostRock
                | LiveGenre::BossaNova => SynthPatch::AcousticPluck,
                LiveGenre::Trap | LiveGenre::Vaporwave | LiveGenre::DarkAmbient => {
                    SynthPatch::FmBell
                }
                LiveGenre::MinimalTechno => SynthPatch::GlassPluck,
                _ => SynthPatch::SuperSaw,
            },
            Self::Lead => match genre {
                LiveGenre::Ambient
                | LiveGenre::LofiHiphop
                | LiveGenre::BossaNova
                | LiveGenre::PostRock => SynthPatch::AcousticPluck,
                LiveGenre::DubTechno | LiveGenre::MinimalTechno | LiveGenre::Drone => {
                    SynthPatch::GlassPluck
                }
                LiveGenre::Trap | LiveGenre::Vaporwave | LiveGenre::DarkAmbient => {
                    SynthPatch::FmBell
                }
                LiveGenre::Jazz
                | LiveGenre::Classical
                | LiveGenre::NeoClassical
                | LiveGenre::Downtempo => SynthPatch::LoFiKeys,
                _ => SynthPatch::SuperSaw,
            },
            Self::DubStab => SynthPatch::Sampler {
                sample_name: match genre {
                    LiveGenre::AcidHouse | LiveGenre::Dubstep => "acid-stab".to_string(),
                    LiveGenre::Ambient | LiveGenre::DarkAmbient | LiveGenre::Drone => {
                        "bunker-chord-wash".to_string()
                    }
                    LiveGenre::LofiHiphop | LiveGenre::Afrobeat => "kalimba-pluck".to_string(),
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
/// `mixolydian`, `pentatonic`, `harmonic minor`, `hijaz` / `phrygian dominant`,
/// `double harmonic` / `byzantine` / `bhairav`, `hirajoshi`, `in-sen`, `maqam bayati`,
/// `maqam rast`, `maqam saba`) into `(midi_root_in_octave_2, scale_intervals)`.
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
    // Eastern / World / Exotic modes
    const HARMONIC_MINOR: &[u8] = &[0, 2, 3, 5, 7, 8, 11];
    const HIJAZ: &[u8] = &[0, 1, 4, 5, 7, 8, 10]; // Phrygian Dominant (Middle Eastern / Flamenco / Balkan)
    const DOUBLE_HARMONIC: &[u8] = &[0, 1, 4, 5, 7, 8, 11]; // Byzantine / Arabic Hijaz Kar / Raga Bhairav
    const HIRAJOSHI: &[u8] = &[0, 2, 3, 7, 8]; // Japanese koto pentatonic
    const IN_SEN: &[u8] = &[0, 1, 5, 7, 10]; // Japanese shakuhachi mode
    const MAQAM_SABA: &[u8] = &[0, 2, 3, 4, 7, 8, 10]; // Microtonal Saba (degree 1 bent -50c)

    let scale = if lower.contains("hijaz") || lower.contains("phrygian dominant") {
        HIJAZ
    } else if lower.contains("double harmonic")
        || lower.contains("byzantine")
        || lower.contains("bhairav")
        || lower.contains("arabic")
    {
        DOUBLE_HARMONIC
    } else if lower.contains("saba") {
        MAQAM_SABA
    } else if lower.contains("bayati") {
        MINOR // Degree 1 (2 semitones) receives -50c quarter-tone flat via microtonal_cents_for_pitch
    } else if lower.contains("rast") {
        MAJOR // Degrees 2 (+4) and 6 (+11) receive -50c neutral 3rd/7th via microtonal_cents_for_pitch
    } else if lower.contains("hirajoshi") {
        HIRAJOSHI
    } else if lower.contains("in-sen") || lower.contains("insen") {
        IN_SEN
    } else if lower.contains("harmonic") {
        HARMONIC_MINOR
    } else if lower.contains("dorian") {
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

/// Returns `true` when the key string names an Eastern / Maqam / Japanese / Exotic mode
/// that benefits from characteristic micro-ornament pitch slides & vibrato.
pub fn is_eastern_mode(key: &str) -> bool {
    let lower = key.to_lowercase();
    lower.contains("hijaz")
        || lower.contains("phrygian dominant")
        || lower.contains("double harmonic")
        || lower.contains("byzantine")
        || lower.contains("bhairav")
        || lower.contains("arabic")
        || lower.contains("bayati")
        || lower.contains("rast")
        || lower.contains("saba")
        || lower.contains("hirajoshi")
        || lower.contains("in-sen")
        || lower.contains("insen")
}

/// Microtonal pitch offset (in cents, where 100 cents = 1 semitone) for a MIDI `pitch` in `key`.
/// - **Maqam Bayati / Saba**: lowers the 2nd degree (+2 semitones) by **-50 cents** (quarter-tone half-flat).
/// - **Maqam Rast**: lowers the 3rd (+4 semitones) and 7th (+11 semitones) by **-50 cents** (neutral 3rd & 7th).
/// - **Ambient / Drone** in standard modes: applies gentle Just Intonation sweetening (-13.7c on M3, +15.6c on m3, +2c on P5)
///   so sustained harmonies shimmer with pure beatless overtones.
pub fn microtonal_cents_for_pitch(key: &str, pitch: u8, genre: LiveGenre) -> f32 {
    let lower = key.trim().to_lowercase();
    let (root_midi, _) = parse_key(key);
    let interval = (pitch + 12 - (root_midi % 12)) % 12;

    if lower.contains("bayati") || lower.contains("saba") {
        match interval {
            2 => -50.0, // Quarter-tone half-flat 2nd (sikah / bayati signature)
            9 => -25.0, // Subtle neutral 6th inflection
            _ => 0.0,
        }
    } else if lower.contains("rast") {
        match interval {
            4 => -50.0,  // Neutral 3rd (half-flat E in C Rast)
            11 => -50.0, // Neutral 7th (half-flat B in C Rast)
            _ => 0.0,
        }
    } else if lower.contains("hijaz")
        || lower.contains("bhairav")
        || lower.contains("double harmonic")
    {
        // Authentic subtle expressive intonation on augmented 2nd (b2 slightly lower, M3 slightly higher)
        match interval {
            1 => -14.0,
            4 => 8.0,
            _ => 0.0,
        }
    } else if matches!(
        genre,
        LiveGenre::Drone | LiveGenre::Ambient | LiveGenre::DarkAmbient
    ) {
        // Gentle Just Intonation harmonic sweetening on sustained ambient/drone intervals
        let ji: f32 = match interval {
            3 => 15.6,   // Pure 6:5 minor third
            4 => -13.7,  // Pure 5:4 major third
            7 => 2.0,    // Pure 3:2 perfect fifth
            10 => -31.2, // Pure 7:4 harmonic seventh
            _ => 0.0,
        };
        ji * 0.65
    } else {
        0.0
    }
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
        LiveGenre::LofiHiphop
        | LiveGenre::Jazz
        | LiveGenre::BossaNova
        | LiveGenre::Vaporwave
        | LiveGenre::LiquidDnb => [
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
        LiveGenre::DarkAmbient => [
            [0, 1, 0, 5], // i - bII - i - VI
            [0, 6, 1, 0], // i - VII - bII - i
            [0, 0, 1, 4], // i - i - bII - v
            [0, 5, 1, 6], // i - VI - bII - VII
            [1, 0, 6, 0], // bII - i - VII - i
            [0, 3, 1, 0], // i - iv - bII - i
        ][idx],
        LiveGenre::Drone => [
            [0, 0, 0, 5],
            [0, 0, 3, 0],
            [0, 0, 0, 6],
            [0, 5, 0, 0],
            [0, 0, 4, 0],
            [0, 0, 0, 2],
        ][idx],
        LiveGenre::MelodicTechno | LiveGenre::Synthwave | LiveGenre::Downtempo => [
            [0, 5, 2, 6], // i - VI - III - VII
            [0, 3, 5, 4], // i - iv - VI - v
            [5, 6, 0, 0], // VI - VII - i - i
            [0, 6, 5, 3], // i - VII - VI - iv
            [3, 0, 5, 6], // iv - i - VI - VII
            [0, 2, 5, 6], // i - III - VI - VII
        ][idx],
        LiveGenre::BerlinTechno | LiveGenre::DubTechno | LiveGenre::MinimalTechno => [
            [0, 0, 5, 6],
            [0, 0, 3, 0],
            [0, 5, 0, 6],
            [0, 0, 6, 5],
            [0, 3, 0, 5],
            [0, 0, 2, 6],
        ][idx],
        LiveGenre::SoulFunk | LiveGenre::ReggaeDub | LiveGenre::Afrobeat => [
            [0, 3, 0, 4], // i/I - iv/IV - i/I - v/V
            [0, 6, 0, 6], // hypnotic Mixolydian/Dorian vamp
            [0, 0, 3, 4],
            [0, 5, 3, 4],
            [0, 3, 6, 4],
            [0, 6, 3, 0],
        ][idx],
        LiveGenre::AcidHouse | LiveGenre::Dubstep | LiveGenre::Trap => [
            [0, 0, 3, 5],
            [0, 5, 3, 6],
            [0, 0, 5, 4],
            [0, 3, 6, 5],
            [0, 6, 5, 3],
            [0, 0, 6, 4],
        ][idx],
        LiveGenre::Classical | LiveGenre::NeoClassical => [
            [0, 3, 4, 0],
            [0, 5, 3, 4],
            [0, 2, 5, 4],
            [3, 4, 0, 5],
            [0, 1, 4, 0],
            [5, 3, 4, 0],
        ][idx],
        LiveGenre::House
        | LiveGenre::DeepHouse
        | LiveGenre::DrumAndBass
        | LiveGenre::Rock
        | LiveGenre::Shoegaze
        | LiveGenre::PostRock => [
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

/// Public Markov-chain harmonic progression generator so all tracks in a session
/// or live bar-block share the exact same bar-by-bar chord degrees.
pub fn generate_chord_progression(genre: LiveGenre, bars: u8, seed: u64) -> Vec<usize> {
    let mut rng = Rng::new(seed);
    markov_progression(genre, bars.clamp(1, 8), &mut rng, seed)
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
    let prog = generate_chord_progression(genre, bars, seed);
    generate_role_clip_with_progression(genre, role, key, bars, seed, &prog)
}

/// Generate a fresh, musically coherent single clip for `role` using a shared chord `progression`
/// so Bass, Chords, Pad, Arp, Lead, and DubStab stay harmonically locked on every bar.
pub fn generate_role_clip_with_progression(
    genre: LiveGenre,
    role: TrackRole,
    key: &str,
    bars: u8,
    seed: u64,
    progression: &[usize],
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

    let fallback_prog;
    let prog: &[usize] = if progression.is_empty() {
        fallback_prog = generate_chord_progression(genre, bars, seed);
        &fallback_prog
    } else {
        progression
    };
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
                            let accent = if s == 0 {
                                88
                            } else if s % 4 == 0 {
                                78
                            } else if s % 2 == 0 {
                                60
                            } else {
                                44
                            };
                            notes.push(NoteEvent {
                                step: b + s,
                                pitch: if s == 14 && rng.chance(40) { 44 } else { 42 },
                                velocity: accent,
                                duration_steps: 1,
                            });
                        }
                    }
                    // Subtle ghost snare before beat 3
                    if rng.chance(45) {
                        notes.push(NoteEvent {
                            step: b + 7,
                            pitch: 38,
                            velocity: 38,
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::DrumAndBass | LiveGenre::LiquidDnb => {
                    let is_liquid = genre == LiveGenre::LiquidDnb;
                    for &k in &[0u16, 10] {
                        notes.push(NoteEvent {
                            step: b + k,
                            pitch: 36,
                            velocity: if is_liquid {
                                if k == 0 { 112 } else { 100 }
                            } else if k == 0 {
                                124
                            } else {
                                114
                            },
                            duration_steps: 1,
                        });
                    }
                    if !is_liquid && rng.chance(45) {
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
                            velocity: if is_liquid {
                                if s == 4 { 108 } else { 102 }
                            } else if s == 4 {
                                120
                            } else {
                                114
                            },
                            duration_steps: 1,
                        });
                    }
                    // Classic DnB ghost snare shuffle
                    notes.push(NoteEvent {
                        step: b + 7,
                        pitch: 38,
                        velocity: if is_liquid { 48 } else { 52 },
                        duration_steps: 1,
                    });
                    if rng.chance(if is_liquid { 75 } else { 60 }) {
                        notes.push(NoteEvent {
                            step: b + 9,
                            pitch: 38,
                            velocity: 42,
                            duration_steps: 1,
                        });
                    }
                    if is_liquid {
                        // Smooth rolling 16th liquid shaker/hats
                        for h in 0..16u16 {
                            notes.push(NoteEvent {
                                step: b + h,
                                pitch: if h % 4 == 2 { 44 } else { 42 },
                                velocity: if h % 4 == 0 {
                                    78
                                } else if h % 2 == 0 {
                                    60
                                } else {
                                    40
                                },
                                duration_steps: 1,
                            });
                        }
                    } else {
                        for h in (0..16u16).step_by(2) {
                            notes.push(NoteEvent {
                                step: b + h,
                                pitch: if h == 14 {
                                    46
                                } else if h == 6 && rng.chance(40) {
                                    44
                                } else {
                                    42
                                },
                                velocity: if h % 4 == 0 { 86 } else { 58 },
                                duration_steps: 1,
                            });
                        }
                    }
                }
                LiveGenre::BossaNova => {
                    // Authentic 2-bar Brazilian Bossa Nova clave on rimshot (37) + surdo/kick + continuous 16th shaker
                    let clave: &[u16] = if bar % 2 == 0 {
                        &[0, 3, 6, 10, 12]
                    } else {
                        &[2, 6, 10, 12]
                    };
                    for &c in clave {
                        notes.push(NoteEvent {
                            step: b + c,
                            pitch: 37, // woody rimshot / cross-stick
                            velocity: if c == 0 || c == 6 { 84 } else { 72 },
                            duration_steps: 1,
                        });
                    }
                    // Classic surdo/kick pulse (soft downbeat + anticipated pickup before beats 2, 3, 4)
                    for &(k, vel) in &[
                        (0u16, 86u8),
                        (3, 62),
                        (4, 78),
                        (7, 60),
                        (8, 86),
                        (11, 62),
                        (12, 78),
                        (15, 58),
                    ] {
                        notes.push(NoteEvent {
                            step: b + k,
                            pitch: if k % 4 == 0 { 36 } else { 35 },
                            velocity: vel,
                            duration_steps: 1,
                        });
                    }
                    // Sunlit 16th cabasa/shaker groove
                    for s in 0..16u16 {
                        notes.push(NoteEvent {
                            step: b + s,
                            pitch: 44, // real-shaker
                            velocity: if s % 4 == 2 {
                                70
                            } else if s % 4 == 0 {
                                56
                            } else {
                                40
                            },
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::SoulFunk => {
                    // Tight syncopated 16th funk pocket ("on the one" + ghost snares + crisp 16th hats)
                    let kicks: &[u16] = if bar % 2 == 0 {
                        &[0, 6, 10]
                    } else {
                        &[0, 3, 10, 14]
                    };
                    for &k in kicks {
                        notes.push(NoteEvent {
                            step: b + k,
                            pitch: 36,
                            velocity: if k == 0 { 122 } else { 102 },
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
                    // Funky ghost snares
                    for &g in &[7u16, 9, 15] {
                        if rng.chance(68) {
                            notes.push(NoteEvent {
                                step: b + g,
                                pitch: 38,
                                velocity: 44,
                                duration_steps: 1,
                            });
                        }
                    }
                    // Driving 16th hats with open hat bark on 14
                    for h in 0..16u16 {
                        notes.push(NoteEvent {
                            step: b + h,
                            pitch: if h == 14 { 46 } else { 42 },
                            velocity: if h == 14 {
                                88
                            } else if h % 4 == 0 {
                                82
                            } else if h % 2 == 0 {
                                64
                            } else {
                                44
                            },
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::ReggaeDub => {
                    // Classic Kingston One-Drop: heavy kick + rimshot/snare locked together on beat 3 (step 8)
                    notes.push(NoteEvent {
                        step: b + 8,
                        pitch: 36,
                        velocity: 122,
                        duration_steps: 2,
                    });
                    notes.push(NoteEvent {
                        step: b + 8,
                        pitch: 37, // rimshot
                        velocity: 112,
                        duration_steps: 1,
                    });
                    if bar % 2 == 1 {
                        notes.push(NoteEvent {
                            step: b + 8,
                            pitch: 38,
                            velocity: 88,
                            duration_steps: 1,
                        });
                    }
                    // Occasional pickup kick on step 6 or 14
                    if rng.chance(45) {
                        notes.push(NoteEvent {
                            step: b + 6,
                            pitch: 36,
                            velocity: 78,
                            duration_steps: 1,
                        });
                    }
                    // Bubbling roots hi-hats & offbeat shaker accents
                    for h in (0..16u16).step_by(2) {
                        notes.push(NoteEvent {
                            step: b + h,
                            pitch: if h % 4 == 2 { 44 } else { 42 },
                            velocity: if h % 4 == 2 { 76 } else { 52 },
                            duration_steps: 1,
                        });
                    }
                    if rng.chance(55) {
                        notes.push(NoteEvent {
                            step: b + 14,
                            pitch: 46, // open hat tail
                            velocity: 68,
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::Downtempo => {
                    // Moody Bristol trip-hop broken beat
                    for &k in &[0u16, 7, 10] {
                        if k != 7 || rng.chance(70) {
                            notes.push(NoteEvent {
                                step: b + k,
                                pitch: 36,
                                velocity: if k == 0 { 114 } else { 94 },
                                duration_steps: 1,
                            });
                        }
                    }
                    for &s in &[4u16, 12] {
                        notes.push(NoteEvent {
                            step: b + s,
                            pitch: 38,
                            velocity: if s == 4 { 104 } else { 96 },
                            duration_steps: 1,
                        });
                    }
                    if rng.chance(55) {
                        notes.push(NoteEvent {
                            step: b + 15,
                            pitch: 38,
                            velocity: 42,
                            duration_steps: 1,
                        });
                    }
                    for h in (0..16u16).step_by(2) {
                        notes.push(NoteEvent {
                            step: b + h,
                            pitch: if h % 4 == 2 { 44 } else { 42 },
                            velocity: if h % 4 == 0 { 68 } else { 52 },
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::Afrobeat => {
                    // Polyrhythmic Tony Allen Afrobeat groove: syncopated kick + clave + congas + 16th shaker
                    for &k in &[0u16, 6, 8, 14] {
                        notes.push(NoteEvent {
                            step: b + k,
                            pitch: 36,
                            velocity: if k == 0 || k == 8 { 116 } else { 96 },
                            duration_steps: 1,
                        });
                    }
                    for &s in &[4u16, 12] {
                        notes.push(NoteEvent {
                            step: b + s,
                            pitch: 38,
                            velocity: 108,
                            duration_steps: 1,
                        });
                    }
                    // West African bell / clave timeline E(5,16)
                    for &cl in &[0u16, 3, 6, 10, 12] {
                        notes.push(NoteEvent {
                            step: b + cl,
                            pitch: 50, // clave-808
                            velocity: 84,
                            duration_steps: 1,
                        });
                    }
                    // Talking conga conversation
                    for &(st, p, vel) in &[
                        (2u16, 43u8, 76u8),
                        (5, 45, 72),
                        (7, 43, 68),
                        (11, 45, 80),
                        (14, 43, 74),
                    ] {
                        notes.push(NoteEvent {
                            step: b + st,
                            pitch: p,
                            velocity: vel,
                            duration_steps: 1,
                        });
                    }
                    // Driving 16th shaker
                    for s in (0..16u16).step_by(2) {
                        notes.push(NoteEvent {
                            step: b + s,
                            pitch: 44,
                            velocity: if s % 4 == 2 { 74 } else { 54 },
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::MinimalTechno => {
                    // Surgical stripped minimal techno: dry 4x4 kick, crisp micro-clicks, subtle offbeat hat
                    for &k in &[0u16, 4, 8, 12] {
                        notes.push(NoteEvent {
                            step: b + k,
                            pitch: 36,
                            velocity: if k == 0 || k == 8 { 118 } else { 108 },
                            duration_steps: 1,
                        });
                    }
                    // Sparse surgical clap on beat 4 only (or subtle 2 & 4)
                    notes.push(NoteEvent {
                        step: b + 12,
                        pitch: 39,
                        velocity: 84,
                        duration_steps: 1,
                    });
                    // Crisp offbeat closed hats
                    for &h in &[2u16, 6, 10, 14] {
                        notes.push(NoteEvent {
                            step: b + h,
                            pitch: 42,
                            velocity: if h == 14 { 82 } else { 68 },
                            duration_steps: 1,
                        });
                    }
                    // Surgical rim/clave micro-percussion clicks
                    let micro: &[u16] = if bar % 2 == 0 {
                        &[3, 7, 11, 15]
                    } else {
                        &[1, 5, 11, 13]
                    };
                    for &m in micro {
                        if rng.chance(72) {
                            notes.push(NoteEvent {
                                step: b + m,
                                pitch: if m % 3 == 0 { 50 } else { 37 },
                                velocity: 60,
                                duration_steps: 1,
                            });
                        }
                    }
                }
                LiveGenre::DeepHouse => {
                    // Warm shuffling deep house: 4x4 kick, crisp clap, shuffling 16th hats + open hat
                    for &k in &[0u16, 4, 8, 12] {
                        notes.push(NoteEvent {
                            step: b + k,
                            pitch: 36,
                            velocity: 118,
                            duration_steps: 1,
                        });
                    }
                    for &c in &[4u16, 12] {
                        notes.push(NoteEvent {
                            step: b + c,
                            pitch: 39,
                            velocity: 96,
                            duration_steps: 1,
                        });
                    }
                    for h in 0..16u16 {
                        if h % 4 == 2 {
                            notes.push(NoteEvent {
                                step: b + h,
                                pitch: 46,
                                velocity: 82,
                                duration_steps: 1,
                            });
                        } else if h % 2 == 1 {
                            notes.push(NoteEvent {
                                step: b + h,
                                pitch: if h % 4 == 3 { 44 } else { 42 },
                                velocity: 54,
                                duration_steps: 1,
                            });
                        }
                    }
                }
                LiveGenre::Vaporwave => {
                    // Slowed 80s LinnDrum gated beat
                    for &k in &[0u16, 10] {
                        notes.push(NoteEvent {
                            step: b + k,
                            pitch: 36,
                            velocity: if k == 0 { 108 } else { 90 },
                            duration_steps: 1,
                        });
                    }
                    for &s in &[4u16, 12] {
                        notes.push(NoteEvent {
                            step: b + s,
                            pitch: 38,
                            velocity: 102,
                            duration_steps: 2,
                        });
                    }
                    for h in (0..16u16).step_by(2) {
                        notes.push(NoteEvent {
                            step: b + h,
                            pitch: if h == 14 { 46 } else { 42 },
                            velocity: if h % 4 == 0 { 68 } else { 48 },
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::Shoegaze | LiveGenre::PostRock => {
                    // Driving dreamy shoegaze / building cinematic post-rock live kit
                    let kicks: &[u16] = if genre == LiveGenre::Shoegaze {
                        &[0, 6, 8, 10]
                    } else {
                        &[0, 6, 8, 14]
                    };
                    for &k in kicks {
                        notes.push(NoteEvent {
                            step: b + k,
                            pitch: 36,
                            velocity: if k == 0 || k == 8 { 116 } else { 96 },
                            duration_steps: 1,
                        });
                    }
                    for &s in &[4u16, 12] {
                        notes.push(NoteEvent {
                            step: b + s,
                            pitch: 38,
                            velocity: 114,
                            duration_steps: 1,
                        });
                    }
                    for h in (0..16u16).step_by(2) {
                        notes.push(NoteEvent {
                            step: b + h,
                            pitch: 51, // shimmering wash of 8th ride cymbal
                            velocity: if h % 4 == 0 { 88 } else { 66 },
                            duration_steps: 2,
                        });
                    }
                }
                LiveGenre::Drone => {
                    // Pure meditative drone: zero drums
                }
                LiveGenre::DarkAmbient => {
                    // Ultra-sparse subterranean pulse (deep thud on bar 0 only + rare distant metallic/rim echo)
                    if bar == 0 {
                        notes.push(NoteEvent {
                            step: b,
                            pitch: 35,
                            velocity: 54,
                            duration_steps: 2,
                        });
                    }
                    if bar % 2 == 1 && rng.chance(50) {
                        notes.push(NoteEvent {
                            step: b + 12,
                            pitch: 37,
                            velocity: 38,
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::NeoClassical => {
                    // Intimate felt pulse (very soft cajon downbeat on even bars if Drums role explicitly added)
                    if bar % 2 == 0 {
                        notes.push(NoteEvent {
                            step: b,
                            pitch: 35,
                            velocity: 42,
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
                            velocity: if k == 0 || k == 8 { 122 } else { 108 },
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
                    // Ghost snare on step 15 for live-drummer push
                    if bar != 3 && rng.chance(40) {
                        notes.push(NoteEvent {
                            step: b + 15,
                            pitch: 38,
                            velocity: 44,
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
                            velocity: if h == 0 {
                                96
                            } else if h % 4 == 0 {
                                88
                            } else {
                                66
                            },
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::Jazz => {
                    // Swung jazz ride pattern (ding-ding-a-ding) + feather kick + cajon/conga/shaker comping
                    for &r in &[0u16, 4, 6, 8, 12, 14] {
                        notes.push(NoteEvent {
                            step: b + r,
                            pitch: 51,
                            velocity: if r == 0 || r == 8 {
                                84
                            } else if r % 4 == 0 {
                                76
                            } else {
                                56
                            },
                            duration_steps: 2,
                        });
                    }
                    notes.push(NoteEvent {
                        step: b,
                        pitch: if bar % 2 == 1 { 35 } else { 36 }, // cajon-bass / feather kick
                        velocity: 66,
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
                            pitch: 37, // cajon-tap
                            velocity: 68,
                            duration_steps: 1,
                        });
                    }
                    // Organic shaker & conga brushwork accents
                    if rng.chance(55) {
                        notes.push(NoteEvent {
                            step: b + 2,
                            pitch: 44, // real-shaker
                            velocity: 44,
                            duration_steps: 1,
                        });
                    }
                    if rng.chance(45) {
                        notes.push(NoteEvent {
                            step: b + 14,
                            pitch: if bar % 2 == 0 { 43 } else { 45 }, // conga-low / conga-high
                            velocity: 50,
                            duration_steps: 1,
                        });
                    }
                    if rng.chance(38) {
                        notes.push(NoteEvent {
                            step: b + 7,
                            pitch: 38, // ghost snare
                            velocity: 36,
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
                            pitch: if k == 7 || k == 3 { 35 } else { 36 }, // cajon-bass ghost kick
                            velocity: if k == 0 { 98 } else { 78 },
                            duration_steps: 1,
                        });
                    }
                    // Dusty snare / snap backbeat on 4 & 12
                    for &s in &[4u16, 12] {
                        notes.push(NoteEvent {
                            step: b + s,
                            pitch: if groove == 2 && s == 4 { 39 } else { 38 },
                            velocity: if s == 4 { 90 } else { 84 },
                            duration_steps: 1,
                        });
                    }
                    // Soft ghost snare on 15 or 9 for J Dilla pocket feel
                    if rng.chance(50) {
                        notes.push(NoteEvent {
                            step: b + if bar % 2 == 0 { 15 } else { 9 },
                            pitch: 38,
                            velocity: 36,
                            duration_steps: 1,
                        });
                    }
                    // Organic dusty real-shaker + metric-accented hats
                    for h in (0..16u16).step_by(2) {
                        if rng.chance(85) {
                            notes.push(NoteEvent {
                                step: b + h,
                                pitch: if h % 4 == 2 { 44 } else { 42 },
                                velocity: if h == 0 || h == 8 {
                                    68
                                } else if h % 4 == 0 {
                                    58
                                } else {
                                    40
                                },
                                duration_steps: 1,
                            });
                        }
                    }
                    // Occasional warm cajon-tap / conga / clave percussion color
                    if rng.chance(60) {
                        let perc_pitch = match (bar + seed as u16) % 4 {
                            0 => 37, // cajon-tap
                            1 => 43, // conga-low
                            2 => 45, // conga-high
                            _ => 50, // clave-808
                        };
                        notes.push(NoteEvent {
                            step: b + if bar % 2 == 0 { 14 } else { 6 },
                            pitch: perc_pitch,
                            velocity: 52,
                            duration_steps: 1,
                        });
                    }
                }
                LiveGenre::Ambient | LiveGenre::Classical => {
                    // Subtle organic minimal pulse (cajon-bass + cajon-tap + real-shaker + distant conga/clave)
                    if bar % 2 == 0 {
                        notes.push(NoteEvent {
                            step: b,
                            pitch: 35, // cajon-bass
                            velocity: 48,
                            duration_steps: 1,
                        });
                    }
                    if rng.chance(65) {
                        notes.push(NoteEvent {
                            step: b + 10,
                            pitch: 37, // cajon-tap
                            velocity: 40,
                            duration_steps: 1,
                        });
                    }
                    if rng.chance(55) {
                        notes.push(NoteEvent {
                            step: b + 6,
                            pitch: 44, // real-shaker
                            velocity: 36,
                            duration_steps: 1,
                        });
                    }
                    if rng.chance(40) {
                        notes.push(NoteEvent {
                            step: b + 14,
                            pitch: if bar % 2 == 0 { 43 } else { 45 }, // conga-low / conga-high
                            velocity: 38,
                            duration_steps: 1,
                        });
                    }
                    if rng.chance(28) {
                        notes.push(NoteEvent {
                            step: b + 3,
                            pitch: 50, // clave-808
                            velocity: 34,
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
                    // Authentic walking upright jazz bass: targets root on beat 1, walks chord/scale
                    // tones on beats 2-3, and lands on a chromatic half-step approach into next bar's root!
                    let next_deg = prog[((bar as usize) + 1) % prog.len()];
                    let root_p = scale_note(0, deg);
                    let next_root_p = scale_note(0, next_deg);
                    let third_p = scale_note(0, deg + 2);
                    let fifth_p = scale_note(0, deg + 4);
                    let seventh_p = scale_note(0, deg + 6);

                    // Chromatic approach note (1 semitone below or above next bar's root)
                    let approach_p = if next_root_p > root_p {
                        next_root_p.saturating_sub(1)
                    } else if next_root_p < root_p {
                        next_root_p.saturating_add(1).min(55)
                    } else if rng.chance(50) {
                        next_root_p.saturating_sub(1)
                    } else {
                        next_root_p.saturating_add(1).min(55)
                    };

                    let contour = (bar as usize + (seed as usize)) % 4;
                    let walk_pitches = match contour {
                        0 => [root_p, third_p, fifth_p, approach_p],
                        1 => [root_p, fifth_p, third_p, approach_p],
                        2 => [
                            root_p,
                            third_p,
                            seventh_p.saturating_sub(12).max(34),
                            approach_p,
                        ],
                        _ => [root_p, scale_note(0, deg + 1), third_p, approach_p],
                    };
                    let walk_vels = [96u8, 80, 88, 84];
                    for beat in 0..4usize {
                        notes.push(NoteEvent {
                            step: b + (beat as u16) * 4,
                            pitch: walk_pitches[beat],
                            velocity: walk_vels[beat],
                            duration_steps: 3,
                        });
                    }
                    // Occasional swung ghost skip-note on the "and" of beat 4
                    if rng.chance(38) {
                        notes.push(NoteEvent {
                            step: b + 14,
                            pitch: approach_p,
                            velocity: 62,
                            duration_steps: 2,
                        });
                    }
                }
                LiveGenre::Classical | LiveGenre::NeoClassical => {
                    // Expressive cello / basso continuo half notes
                    notes.push(NoteEvent {
                        step: b,
                        pitch: scale_note(0, deg),
                        velocity: if genre == LiveGenre::NeoClassical {
                            82
                        } else {
                            86
                        },
                        duration_steps: 8,
                    });
                    notes.push(NoteEvent {
                        step: b + 8,
                        pitch: scale_note(
                            0,
                            if genre == LiveGenre::NeoClassical && bar % 2 == 1 {
                                deg + 2
                            } else {
                                deg + 4
                            },
                        ),
                        velocity: 78,
                        duration_steps: 8,
                    });
                }
                LiveGenre::BossaNova => {
                    // Classic Brazilian bossa nova root-fifth bass pocket
                    notes.push(NoteEvent {
                        step: b,
                        pitch: scale_note(0, deg),
                        velocity: 98,
                        duration_steps: 6,
                    });
                    notes.push(NoteEvent {
                        step: b + 6,
                        pitch: scale_note(0, deg + 4),
                        velocity: 76,
                        duration_steps: 2,
                    });
                    notes.push(NoteEvent {
                        step: b + 8,
                        pitch: scale_note(0, deg + 4),
                        velocity: 92,
                        duration_steps: 6,
                    });
                    notes.push(NoteEvent {
                        step: b + 14,
                        pitch: scale_note(0, deg),
                        velocity: 74,
                        duration_steps: 2,
                    });
                }
                LiveGenre::SoulFunk => {
                    // Syncopated 16th slap/finger funk bassline ("on the one" + octave pops)
                    let hits: &[(u16, i16, usize, u16, u8)] = if bar % 2 == 0 {
                        &[
                            (0, 0, deg, 2, 118),
                            (3, 0, deg, 1, 92),
                            (6, 1, deg, 2, 108),
                            (10, 0, deg + 4, 2, 104),
                            (12, 0, deg + 6, 1, 94),
                            (14, 1, deg, 2, 106),
                        ]
                    } else {
                        &[
                            (0, 0, deg, 2, 118),
                            (2, 1, deg, 1, 96),
                            (6, 0, deg + 2, 2, 102),
                            (9, 0, deg + 4, 1, 90),
                            (10, 0, deg + 4, 2, 106),
                            (14, 0, deg + 6, 2, 98),
                        ]
                    };
                    for &(st, oct, d, dur, vel) in hits {
                        notes.push(NoteEvent {
                            step: b + st,
                            pitch: scale_note(oct, d),
                            velocity: vel,
                            duration_steps: dur,
                        });
                    }
                }
                LiveGenre::ReggaeDub => {
                    // Heavy spacious Kingston dub sub bass (deep root + 5th drops)
                    let hits: &[(u16, usize, u16, u8)] = if bar % 2 == 0 {
                        &[(0, deg, 4, 114), (6, deg + 4, 2, 96), (10, deg, 4, 108)]
                    } else {
                        &[
                            (0, deg, 3, 112),
                            (4, deg + 2, 2, 92),
                            (8, deg + 4, 4, 106),
                            (14, deg, 2, 94),
                        ]
                    };
                    for &(st, d, dur, vel) in hits {
                        notes.push(NoteEvent {
                            step: b + st,
                            pitch: scale_note(0, d),
                            velocity: vel,
                            duration_steps: dur,
                        });
                    }
                }
                LiveGenre::Downtempo => {
                    // Deep brooding trip-hop sub bass
                    notes.push(NoteEvent {
                        step: b,
                        pitch: scale_note(0, deg),
                        velocity: 110,
                        duration_steps: 6,
                    });
                    notes.push(NoteEvent {
                        step: b + 7,
                        pitch: scale_note(0, deg + 4),
                        velocity: 92,
                        duration_steps: 3,
                    });
                    notes.push(NoteEvent {
                        step: b + 10,
                        pitch: scale_note(0, deg),
                        velocity: 102,
                        duration_steps: 6,
                    });
                }
                LiveGenre::Afrobeat => {
                    // Infectious syncopated Afrobeat bassline
                    for &(st, d, dur, vel) in &[
                        (0u16, deg, 2u16, 112u8),
                        (3, deg + 4, 2, 96),
                        (6, deg + 6, 2, 102),
                        (8, deg, 2, 108),
                        (10, deg + 4, 2, 98),
                        (14, deg + 2, 2, 92),
                    ] {
                        notes.push(NoteEvent {
                            step: b + st,
                            pitch: scale_note(0, d),
                            velocity: vel,
                            duration_steps: dur,
                        });
                    }
                }
                LiveGenre::MinimalTechno => {
                    // Stripped hypnotic minimal sub-pulse
                    for &(st, dur, vel) in &[
                        (0u16, 2u16, 112u8),
                        (3, 1, 88),
                        (6, 2, 100),
                        (10, 2, 104),
                        (14, 1, 86),
                    ] {
                        notes.push(NoteEvent {
                            step: b + st,
                            pitch: scale_note(0, deg),
                            velocity: vel,
                            duration_steps: dur,
                        });
                    }
                }
                LiveGenre::House | LiveGenre::DeepHouse => {
                    // Bouncy syncopated house / deep rolling sub house bassline
                    let hits: &[(u16, i16, u16)] = if genre == LiveGenre::DeepHouse {
                        &[(0, 0, 3), (3, 0, 2), (6, 0, 2), (10, 0, 3), (14, 1, 2)]
                    } else {
                        &[(0, 0, 2), (3, 0, 2), (6, 1, 2), (10, 0, 2), (14, 1, 2)]
                    };
                    for &(st, oct, dur) in hits {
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
                LiveGenre::Vaporwave => {
                    // Slowed 80s synth bass
                    notes.push(NoteEvent {
                        step: b,
                        pitch: scale_note(0, deg),
                        velocity: 100,
                        duration_steps: 6,
                    });
                    notes.push(NoteEvent {
                        step: b + 8,
                        pitch: scale_note(0, deg + 4),
                        velocity: 92,
                        duration_steps: 4,
                    });
                    notes.push(NoteEvent {
                        step: b + 12,
                        pitch: scale_note(0, deg),
                        velocity: 96,
                        duration_steps: 4,
                    });
                }
                LiveGenre::Shoegaze | LiveGenre::PostRock => {
                    // Driving 8th shoegaze bass / sustained resonant post-rock bass
                    if genre == LiveGenre::Shoegaze {
                        for s in (0..16u16).step_by(2) {
                            notes.push(NoteEvent {
                                step: b + s,
                                pitch: scale_note(0, deg),
                                velocity: if s % 4 == 0 { 104 } else { 88 },
                                duration_steps: 2,
                            });
                        }
                    } else {
                        notes.push(NoteEvent {
                            step: b,
                            pitch: scale_note(0, deg),
                            velocity: 98,
                            duration_steps: 8,
                        });
                        notes.push(NoteEvent {
                            step: b + 8,
                            pitch: scale_note(0, deg),
                            velocity: 90,
                            duration_steps: 8,
                        });
                    }
                }
                LiveGenre::LiquidDnb => {
                    // Warm rolling liquid DnB sub bass
                    notes.push(NoteEvent {
                        step: b,
                        pitch: scale_note(0, deg),
                        velocity: 112,
                        duration_steps: 8,
                    });
                    notes.push(NoteEvent {
                        step: b + 8,
                        pitch: scale_note(0, deg + 2),
                        velocity: 100,
                        duration_steps: 6,
                    });
                    notes.push(NoteEvent {
                        step: b + 14,
                        pitch: scale_note(0, deg + 4),
                        velocity: 92,
                        duration_steps: 2,
                    });
                }
                LiveGenre::Ambient | LiveGenre::DarkAmbient | LiveGenre::Drone => {
                    notes.push(NoteEvent {
                        step: b,
                        pitch: scale_note(0, deg),
                        velocity: if genre == LiveGenre::Drone { 92 } else { 80 },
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
                    LiveGenre::LofiHiphop
                    | LiveGenre::Jazz
                    | LiveGenre::BossaNova
                    | LiveGenre::DeepHouse
                    | LiveGenre::Vaporwave
                    | LiveGenre::LiquidDnb
                    | LiveGenre::Downtempo => {
                        if bar % 2 == 1 {
                            &[deg, deg + 2, deg + 4, deg + 6, deg + 8] // Lush 9th voicing
                        } else {
                            &[deg, deg + 2, deg + 4, deg + 6] // Warm 7th voicing
                        }
                    }
                    LiveGenre::Ambient
                    | LiveGenre::DubTechno
                    | LiveGenre::MelodicTechno
                    | LiveGenre::NeoClassical
                    | LiveGenre::PostRock => {
                        if bar % 2 == 0 {
                            &[deg, deg + 4, deg + 6, deg + 8] // Open dreamy add9 / 7th
                        } else {
                            &[deg, deg + 2, deg + 4, deg + 6]
                        }
                    }
                    LiveGenre::DarkAmbient => &[deg, deg + 1, deg + 4, deg + 6], // Eerie Phrygian cluster
                    LiveGenre::Drone => &[deg, deg + 4, deg + 7, deg + 8], // Open beating 5th + 9th
                    LiveGenre::Shoegaze => &[deg, deg + 2, deg + 4, deg + 7, deg + 8], // Wall-of-sound add9
                    LiveGenre::House | LiveGenre::SoulFunk | LiveGenre::Afrobeat => {
                        &[deg, deg + 2, deg + 4, deg + 6]
                    }
                    LiveGenre::Rock => &[deg, deg + 4, deg + 7], // Power chord (root, 5th, octave)
                    _ => &[deg, deg + 2, deg + 4],
                };
                if genre == LiveGenre::Jazz && role == TrackRole::Chords {
                    // Bill Evans rootless Type A (3-5-7-9) / Type B (7-9-3-5) voicings + varied Charleston comping
                    let rootless: [usize; 4] = if bar % 2 == 0 {
                        [deg + 2, deg + 4, deg + 6, deg + 8] // Type A: 3-5-7-9
                    } else {
                        [deg + 6, deg + 8, deg + 9, deg + 11] // Type B: 7-9-3-5
                    };
                    let comp_patterns: &[&[(u16, u16, u8)]] = &[
                        &[(0, 4, 76), (6, 3, 64)],               // Classic Charleston
                        &[(0, 3, 72), (6, 2, 62), (12, 3, 68)],  // Syncopated 3-hit
                        &[(2, 4, 68), (10, 4, 64)],              // Anticipated off-beat
                        &[(0, 6, 74), (10, 2, 58), (14, 2, 62)], // Sparse late-night push
                    ];
                    let pat = comp_patterns[(bar as usize + (seed as usize)) % comp_patterns.len()];
                    let voiced = voice_lead_chord(&prev_chord_pitches, &rootless, &scale_note);
                    prev_chord_pitches = voiced.clone();
                    for &(hit, dur, vel) in pat {
                        for &p in &voiced {
                            notes.push(NoteEvent {
                                step: b + hit,
                                pitch: p,
                                velocity: vel,
                                duration_steps: dur,
                            });
                        }
                    }
                } else if genre == LiveGenre::BossaNova && role == TrackRole::Chords {
                    // Sunlit bossa nova nylon guitar syncopated comping
                    let voiced = voice_lead_chord(&prev_chord_pitches, chord_degs, &scale_note);
                    prev_chord_pitches = voiced.clone();
                    let hits: &[(u16, u16, u8)] = if bar % 2 == 0 {
                        &[(0, 3, 82), (3, 2, 68), (6, 3, 76), (10, 2, 70), (14, 2, 72)]
                    } else {
                        &[(0, 3, 80), (4, 2, 68), (6, 3, 76), (12, 3, 74)]
                    };
                    for &(hit, dur, vel) in hits {
                        for &p in &voiced {
                            notes.push(NoteEvent {
                                step: b + hit,
                                pitch: p,
                                velocity: vel,
                                duration_steps: dur,
                            });
                        }
                    }
                } else if genre == LiveGenre::ReggaeDub && role == TrackRole::Chords {
                    // Authentic Reggae/Dub offbeat skank strictly on steps 2, 6, 10, 14
                    let voiced = voice_lead_chord(&prev_chord_pitches, chord_degs, &scale_note);
                    prev_chord_pitches = voiced.clone();
                    for &hit in &[2u16, 6, 10, 14] {
                        for &p in &voiced {
                            notes.push(NoteEvent {
                                step: b + hit,
                                pitch: p,
                                velocity: if hit == 6 || hit == 14 { 88 } else { 78 },
                                duration_steps: 2,
                            });
                        }
                    }
                } else if matches!(genre, LiveGenre::SoulFunk | LiveGenre::Afrobeat)
                    && role == TrackRole::Chords
                {
                    // Tight rhythmic funk/afrobeat clavinet/organ/marimba stabs
                    let voiced = voice_lead_chord(&prev_chord_pitches, chord_degs, &scale_note);
                    prev_chord_pitches = voiced.clone();
                    let hits: &[(u16, u16, u8)] = if bar % 2 == 0 {
                        &[(0, 2, 86), (3, 1, 72), (6, 2, 82), (10, 2, 76), (13, 1, 70)]
                    } else {
                        &[(0, 2, 84), (4, 1, 70), (7, 2, 78), (11, 2, 82), (14, 1, 74)]
                    };
                    for &(hit, dur, vel) in hits {
                        for &p in &voiced {
                            notes.push(NoteEvent {
                                step: b + hit,
                                pitch: p,
                                velocity: vel,
                                duration_steps: dur,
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
                    LiveGenre::DubTechno
                        | LiveGenre::MelodicTechno
                        | LiveGenre::LofiHiphop
                        | LiveGenre::DeepHouse
                        | LiveGenre::Downtempo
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
                } else if matches!(genre, LiveGenre::NeoClassical | LiveGenre::Vaporwave)
                    && role == TrackRole::Chords
                {
                    // Lush half-bar voice-led felt piano / slowed Rhodes chords
                    let voiced = voice_lead_chord(&prev_chord_pitches, chord_degs, &scale_note);
                    prev_chord_pitches = voiced.clone();
                    for &hit in &[0u16, 8] {
                        for &p in &voiced {
                            notes.push(NoteEvent {
                                step: b + hit,
                                pitch: p,
                                velocity: if hit == 0 { 78 } else { 68 },
                                duration_steps: 8,
                            });
                        }
                    }
                } else if genre == LiveGenre::LiquidDnb && role == TrackRole::Chords {
                    // Soulful liquid Rhodes 9th swells
                    let voiced = voice_lead_chord(&prev_chord_pitches, chord_degs, &scale_note);
                    prev_chord_pitches = voiced.clone();
                    for &(hit, dur, vel) in &[(0u16, 10u16, 80u8), (10, 6, 68)] {
                        for &p in &voiced {
                            notes.push(NoteEvent {
                                step: b + hit,
                                pitch: p,
                                velocity: vel,
                                duration_steps: dur,
                            });
                        }
                    }
                } else {
                    // Smooth voice-led chord voicings (preserves common tones & avoids robotic block jumps)
                    let voiced = voice_lead_chord(&prev_chord_pitches, chord_degs, &scale_note);
                    for &p in &voiced {
                        notes.push(NoteEvent {
                            step: b,
                            pitch: p,
                            velocity: if role == TrackRole::Pad { 68 } else { 78 },
                            duration_steps: if role == TrackRole::Pad
                                || matches!(
                                    genre,
                                    LiveGenre::Shoegaze | LiveGenre::Drone | LiveGenre::DarkAmbient
                                ) {
                                16
                            } else {
                                14
                            },
                        });
                    }
                    prev_chord_pitches = voiced;
                }
            }
            TrackRole::Arp => {
                if matches!(
                    genre,
                    LiveGenre::Classical | LiveGenre::NeoClassical | LiveGenre::PostRock
                ) {
                    // 4 distinct classical / neo-classical / post-rock arpeggio contours
                    let patterns: [[usize; 8]; 4] = [
                        [0, 4, 2, 4, 0, 4, 2, 7], // Classic Alberti
                        [0, 2, 4, 7, 4, 2, 4, 6], // Rising & cascading harp
                        [0, 4, 7, 4, 2, 4, 7, 9], // Wide Einaudi felt-piano roll
                        [4, 2, 0, 2, 4, 6, 4, 2], // Reflective descending wave
                    ];
                    let pat = patterns[(seed as usize + bar as usize / 2) % patterns.len()];
                    for (idx, &off) in pat.iter().enumerate() {
                        notes.push(NoteEvent {
                            step: b + (idx as u16) * 2,
                            pitch: scale_note(
                                if genre == LiveGenre::PostRock { 2 } else { 1 },
                                deg + off,
                            ),
                            velocity: if idx % 4 == 0 {
                                86
                            } else if idx % 2 == 0 {
                                74
                            } else {
                                66
                            },
                            duration_steps: 2,
                        });
                    }
                } else if genre == LiveGenre::MinimalTechno {
                    // 4 hypnotic minimal polyrhythmic bleep patterns
                    let step_sets: [&[u16]; 4] = [
                        &[2, 5, 10, 14],
                        &[3, 6, 11, 15],
                        &[0, 3, 9, 12, 14],
                        &[2, 7, 10, 13],
                    ];
                    let steps = step_sets[(seed as usize + bar as usize) % step_sets.len()];
                    let arp_degs = [deg, deg + 4, deg + 6, deg + 7, deg + 2];
                    for (i, &s) in steps.iter().enumerate() {
                        notes.push(NoteEvent {
                            step: b + s,
                            pitch: scale_note(2, arp_degs[(i + bar as usize) % arp_degs.len()]),
                            velocity: if i % 2 == 0 { 84 } else { 64 },
                            duration_steps: 1,
                        });
                    }
                } else {
                    // 4 electronic/melodic arp contours (pendulum, rising, octave jump, syncopated)
                    let contours: [[usize; 6]; 4] = [
                        [0, 2, 4, 7, 4, 2],
                        [0, 4, 7, 9, 7, 4],
                        [0, 2, 5, 4, 7, 5],
                        [7, 4, 2, 0, 4, 6],
                    ];
                    let arp_degs = contours[(seed as usize + bar as usize / 2) % contours.len()];
                    let dense_mode = (seed.wrapping_shr(3) % 3) as u16;
                    for s in 0..16u16 {
                        let hit = match dense_mode {
                            0 => s % 2 == 1 || (genre == LiveGenre::MelodicTechno && s % 4 == 0),
                            1 => s % 3 == 0 || s % 4 == 2,
                            _ => matches!(s, 0 | 2 | 3 | 6 | 8 | 10 | 11 | 14),
                        };
                        if hit {
                            let d = deg + arp_degs[((s as usize) + rng.pick(2)) % arp_degs.len()];
                            notes.push(NoteEvent {
                                step: b + s,
                                pitch: scale_note(2, d),
                                velocity: if s % 4 == 2 { 94 } else { 72 },
                                duration_steps: 1,
                            });
                        }
                    }
                }
            }
            TrackRole::Lead => {
                if matches!(genre, LiveGenre::Classical | LiveGenre::NeoClassical) {
                    // 4 lyrical classical / neo-classical melodic contours
                    let motifs: [[usize; 8]; 4] = [
                        [0, 2, 4, 3, 2, 1, 2, 0],
                        [4, 5, 4, 2, 3, 2, 0, 2],
                        [0, 4, 6, 5, 4, 2, 1, 0],
                        [2, 3, 4, 7, 6, 4, 2, 0],
                    ];
                    let motif = motifs[(seed as usize + bar as usize / 4) % motifs.len()];
                    for slot in 0..4u16 {
                        if genre == LiveGenre::NeoClassical && slot == 3 && bar % 2 == 0 {
                            continue;
                        }
                        let d = deg + motif[(bar as usize * 2 + slot as usize) % motif.len()];
                        notes.push(NoteEvent {
                            step: b + slot * 4,
                            pitch: scale_note(2, d),
                            velocity: if genre == LiveGenre::NeoClassical {
                                80
                            } else {
                                88
                            },
                            duration_steps: 4,
                        });
                    }
                } else if matches!(
                    genre,
                    LiveGenre::Ambient | LiveGenre::DarkAmbient | LiveGenre::Drone
                ) {
                    // Sparse echoing glass/kalimba/chime phrases with wide breathing space
                    let motifs: [[usize; 4]; 4] = if genre == LiveGenre::DarkAmbient {
                        [[0, 1, 4, 6], [1, 0, 6, 4], [0, 4, 1, 0], [6, 4, 1, 0]]
                    } else {
                        [[0, 2, 4, 7], [4, 2, 0, 5], [0, 4, 6, 4], [2, 5, 4, 0]]
                    };
                    let motif = motifs[(seed as usize + bar as usize / 2) % motifs.len()];
                    let step_a = if bar % 2 == 0 { 0 } else { 4 };
                    notes.push(NoteEvent {
                        step: b + step_a,
                        pitch: scale_note(2, deg + motif[(bar as usize) % 4]),
                        velocity: if genre == LiveGenre::Drone { 64 } else { 72 },
                        duration_steps: if genre == LiveGenre::Drone { 12 } else { 8 },
                    });
                    if genre != LiveGenre::Drone && rng.chance(60) {
                        notes.push(NoteEvent {
                            step: b + 10,
                            pitch: scale_note(2, deg + motif[(bar as usize + 2) % 4]),
                            velocity: 58,
                            duration_steps: 6,
                        });
                    }
                } else if genre == LiveGenre::Afrobeat {
                    // 4 punchy syncopated Afrobeat horn call-and-response riffs
                    let horn_riffs: [&[(u16, usize, u16)]; 4] = [
                        &[(0, 0, 2), (3, 2, 1), (6, 4, 2), (10, 2, 2), (14, 0, 2)],
                        &[(2, 4, 2), (6, 6, 2), (10, 4, 2), (12, 2, 2)],
                        &[(0, 4, 1), (2, 2, 2), (5, 0, 2), (8, 4, 2), (13, 6, 2)],
                        &[(0, 0, 2), (4, 4, 1), (7, 5, 2), (11, 4, 2), (14, 2, 1)],
                    ];
                    let horn_hits = horn_riffs[(seed as usize + bar as usize) % horn_riffs.len()];
                    for &(st, off, dur) in horn_hits {
                        notes.push(NoteEvent {
                            step: b + st,
                            pitch: scale_note(2, deg + off),
                            velocity: 92,
                            duration_steps: dur,
                        });
                    }
                } else if genre == LiveGenre::Vaporwave {
                    // 4 nostalgic shimmering DX7 bell melodies
                    let motifs: [[usize; 8]; 4] = [
                        [4, 2, 0, 2, 6, 4, 2, 0],
                        [6, 4, 2, 4, 7, 6, 4, 2],
                        [2, 4, 6, 4, 2, 0, 4, 2],
                        [0, 4, 2, 6, 4, 2, 0, 2],
                    ];
                    let motif = motifs[(seed as usize + bar as usize / 2) % motifs.len()];
                    for slot in 0..4u16 {
                        let d = deg + motif[(bar as usize * 2 + slot as usize) % motif.len()];
                        notes.push(NoteEvent {
                            step: b + slot * 4 + if slot % 2 == 1 { 2 } else { 0 },
                            pitch: scale_note(2, d),
                            velocity: 78,
                            duration_steps: 4,
                        });
                    }
                } else {
                    // Expressive multi-contour call-and-response melody with intentional rests
                    let motifs: [[usize; 8]; 6] = [
                        [0, 2, 4, 2, 5, 4, 2, 0],
                        [4, 2, 0, 2, 4, 6, 4, 2],
                        [0, 4, 2, 5, 4, 2, 1, 0],
                        [2, 4, 6, 4, 2, 0, 2, 4],
                        [0, 2, 5, 4, 2, 4, 6, 4],
                        [0, 1, 4, 5, 4, 1, 2, 0], // Eastern / Phrygian-flavored contour
                    ];
                    let motif_idx = if is_eastern_mode(key) && rng.chance(55) {
                        5
                    } else {
                        (seed as usize + bar as usize / 4) % motifs.len()
                    };
                    let motif = motifs[motif_idx];
                    let density = match genre {
                        LiveGenre::LofiHiphop | LiveGenre::DubTechno | LiveGenre::Downtempo => 58,
                        LiveGenre::Jazz | LiveGenre::BossaNova => 68,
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
                                duration_steps: if matches!(
                                    genre,
                                    LiveGenre::LofiHiphop | LiveGenre::BossaNova
                                ) {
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
                let hit_sets: [&[u16]; 4] = match genre {
                    LiveGenre::SoulFunk => {
                        [&[0, 6, 14], &[0, 10, 14], &[2, 6, 12], &[0, 4, 10, 14]]
                    }
                    LiveGenre::ReggaeDub => [&[2, 10], &[6, 14], &[2, 6, 14], &[4, 10]],
                    LiveGenre::MinimalTechno => [&[3, 11], &[7, 15], &[2, 9, 14], &[5, 11]],
                    _ => [&[2, 11], &[6, 14], &[3, 10], &[2, 7, 14]],
                };
                let hits = hit_sets[(seed as usize + bar as usize) % hit_sets.len()];
                let tone_offs = [0usize, 2, 4, 6];
                for (i, &h) in hits.iter().enumerate() {
                    let tone = deg + tone_offs[(bar as usize + i) % tone_offs.len()];
                    notes.push(NoteEvent {
                        step: b + h,
                        pitch: scale_note(2, tone),
                        velocity: if i == 0 { 104 } else { 88 },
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

/// Remap a 16-step-per-bar clip into an odd or compound meter (`12` = 3/4 or 6/8,
/// `14` = 7/8, `18` = 9/8, `20` = 5/4) while preserving musical phrasing, turnaround
/// pickups, and characteristic odd-meter groove accents.
pub fn adapt_clip_to_meter(
    mut clip: Clip,
    genre: LiveGenre,
    role: TrackRole,
    key: &str,
    progression: &[usize],
    steps_per_bar: u8,
) -> Clip {
    let spb = steps_per_bar.clamp(8, 24);
    if spb == 16 {
        return clip;
    }
    let spb_u16 = u16::from(spb);
    let bars = clip.bars.clamp(1, 8);
    let (bass_root, scale) = parse_key(key);
    let scale_note = |octave_shift: i16, degree: usize| -> u8 {
        let oct = (degree / scale.len()) as i16 + octave_shift;
        let deg = degree % scale.len();
        (i16::from(bass_root) + oct * 12 + i16::from(scale[deg])).clamp(24, 96) as u8
    };

    let mut remapped = Vec::with_capacity(clip.notes.len() + usize::from(bars) * 6);
    for n in &clip.notes {
        let bar = n.step / 16;
        let local = n.step % 16;
        if bar >= u16::from(bars) {
            continue;
        }
        if local < spb_u16 {
            let mut dur = n.duration_steps;
            // Extend sustained downbeat pads/chords to fill longer odd bars (5/4, 9/8)
            if spb_u16 > 16
                && local == 0
                && matches!(role, TrackRole::Pad | TrackRole::Chords)
                && dur >= 12
            {
                dur = spb_u16;
            }
            dur = dur.min(spb_u16.saturating_sub(local).max(1));
            remapped.push(NoteEvent {
                step: bar * spb_u16 + local,
                pitch: n.pitch,
                velocity: n.velocity,
                duration_steps: dur,
            });
        }
    }

    // Add authentic odd-meter accents & extensions
    for bar in 0..u16::from(bars) {
        let b = bar * spb_u16;
        let deg = progression
            .get((bar as usize) % progression.len().max(1))
            .copied()
            .unwrap_or(0);
        match role {
            TrackRole::Drums => {
                if spb == 20 {
                    // 5/4 (Take Five 3+2 feel): beat 5 pulse on steps 16..20
                    remapped.push(NoteEvent {
                        step: b + 16,
                        pitch: if genre == LiveGenre::Jazz { 51 } else { 42 },
                        velocity: 84,
                        duration_steps: 1,
                    });
                    remapped.push(NoteEvent {
                        step: b + 18,
                        pitch: if genre == LiveGenre::Jazz { 38 } else { 36 },
                        velocity: if genre == LiveGenre::Jazz { 76 } else { 96 },
                        duration_steps: 1,
                    });
                } else if spb == 18 {
                    // 9/8 (2+2+2+3 Balkan / Eastern / floating): accent on step 16
                    remapped.push(NoteEvent {
                        step: b + 16,
                        pitch: 42,
                        velocity: 78,
                        duration_steps: 1,
                    });
                } else if spb == 14 {
                    // 7/8 (2+2+3): crisp 3-unit tail accent on step 10/12
                    remapped.push(NoteEvent {
                        step: b + 12,
                        pitch: if genre == LiveGenre::Jazz { 51 } else { 42 },
                        velocity: 82,
                        duration_steps: 1,
                    });
                }
            }
            TrackRole::Bass if spb >= 18 => {
                // Beat-5 / turnaround pickup note leading smoothly into next bar
                let pickup_step = spb_u16 - 4;
                remapped.push(NoteEvent {
                    step: b + pickup_step,
                    pitch: scale_note(0, deg + 4), // Dominant 5th pickup
                    velocity: 88,
                    duration_steps: 2,
                });
                if spb == 20 {
                    remapped.push(NoteEvent {
                        step: b + 18,
                        pitch: scale_note(0, deg + 6), // Leading tone into next bar
                        velocity: 78,
                        duration_steps: 2,
                    });
                }
            }
            TrackRole::Chords
                if spb == 20
                    && matches!(
                        genre,
                        LiveGenre::Jazz | LiveGenre::PostRock | LiveGenre::Rock
                    ) =>
            {
                // Characteristic beat-5 comp hit (Take Five / 5/4 groove)
                remapped.push(NoteEvent {
                    step: b + 16,
                    pitch: scale_note(1, deg + 2),
                    velocity: 74,
                    duration_steps: 3,
                });
                remapped.push(NoteEvent {
                    step: b + 16,
                    pitch: scale_note(1, deg + 4),
                    velocity: 70,
                    duration_steps: 3,
                });
            }
            TrackRole::Arp | TrackRole::Lead if spb >= 18 => {
                remapped.push(NoteEvent {
                    step: b + 16,
                    pitch: scale_note(2, deg + 4),
                    velocity: 78,
                    duration_steps: 2,
                });
            }
            _ => {}
        }
    }

    remapped.sort_by_key(|n| (n.step, n.pitch));
    remapped.dedup_by(|a, b| a.step == b.step && a.pitch == b.pitch);
    clip.steps_per_bar = spb;
    clip.notes = remapped;
    clip
}

/// Generate a fresh, musically coherent single clip for `role` with a shared chord `progression`
/// and explicit `steps_per_bar` (supporting 4/4, 3/4, 7/8, 9/8, 5/4).
pub fn generate_role_clip_with_meter(
    genre: LiveGenre,
    role: TrackRole,
    key: &str,
    bars: u8,
    seed: u64,
    progression: &[usize],
    steps_per_bar: u8,
) -> Clip {
    let base = generate_role_clip_with_progression(genre, role, key, bars, seed, progression);
    adapt_clip_to_meter(base, genre, role, key, progression, steps_per_bar)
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
        LiveGenre::NeoClassical => &[
            ("solo-cello", TrackRole::Bass, 0),
            ("felt-piano", TrackRole::Chords, 1),
            ("piano-arp", TrackRole::Arp, 2),
            ("chamber-lead", TrackRole::Lead, 3),
        ],
        LiveGenre::Ambient => &[
            ("deep-drone", TrackRole::Bass, 0),
            ("tape-pad", TrackRole::Pad, 1),
            ("glass-pluck", TrackRole::Lead, 2),
            ("dub-echo", TrackRole::DubStab, 3),
        ],
        LiveGenre::DarkAmbient => &[
            ("dark-drone", TrackRole::Bass, 0),
            ("organ-pad", TrackRole::Pad, 1),
            ("abyss-chimes", TrackRole::Lead, 2),
            ("sub-echo", TrackRole::DubStab, 3),
        ],
        LiveGenre::Drone => &[
            ("reese-drone", TrackRole::Bass, 0),
            ("tape-bed", TrackRole::Pad, 1),
            ("glass-harmonics", TrackRole::Chords, 2),
            ("overtone-wash", TrackRole::Lead, 3),
        ],
        LiveGenre::Rock => &[
            ("rock-drums", TrackRole::Drums, 9),
            ("rock-bass", TrackRole::Bass, 0),
            ("power-chords", TrackRole::Chords, 1),
            ("guitar-lead", TrackRole::Lead, 2),
        ],
        LiveGenre::Shoegaze => &[
            ("gaze-drums", TrackRole::Drums, 9),
            ("gaze-bass", TrackRole::Bass, 0),
            ("wall-guitar", TrackRole::Chords, 1),
            ("shimmer-pad", TrackRole::Pad, 2),
        ],
        LiveGenre::PostRock => &[
            ("post-drums", TrackRole::Drums, 9),
            ("post-bass", TrackRole::Bass, 0),
            ("clean-arp", TrackRole::Arp, 1),
            ("soaring-strings", TrackRole::Pad, 2),
        ],
        LiveGenre::Jazz => &[
            ("jazz-drums", TrackRole::Drums, 9),
            ("walking-bass", TrackRole::Bass, 0),
            ("rhodes-comp", TrackRole::Chords, 1),
            ("jazz-lead", TrackRole::Lead, 2),
        ],
        LiveGenre::BossaNova => &[
            ("bossa-perc", TrackRole::Drums, 9),
            ("bossa-bass", TrackRole::Bass, 0),
            ("nylon-guitar", TrackRole::Chords, 1),
            ("rhodes-lead", TrackRole::Lead, 2),
        ],
        LiveGenre::SoulFunk => &[
            ("funk-drums", TrackRole::Drums, 9),
            ("slap-bass", TrackRole::Bass, 0),
            ("clav-chords", TrackRole::Chords, 1),
            ("brass-stabs", TrackRole::DubStab, 2),
        ],
        LiveGenre::ReggaeDub => &[
            ("onedrop-drums", TrackRole::Drums, 9),
            ("dub-sub", TrackRole::Bass, 0),
            ("organ-skank", TrackRole::Chords, 1),
            ("dub-horns", TrackRole::DubStab, 2),
        ],
        LiveGenre::Downtempo => &[
            ("triphop-drums", TrackRole::Drums, 9),
            ("deep-sub", TrackRole::Bass, 0),
            ("rhodes-chords", TrackRole::Chords, 1),
            ("strings-pad", TrackRole::Pad, 2),
        ],
        LiveGenre::Afrobeat => &[
            ("afro-drums", TrackRole::Drums, 9),
            ("afro-bass", TrackRole::Bass, 0),
            ("marimba-chords", TrackRole::Chords, 1),
            ("afro-horns", TrackRole::Lead, 2),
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
        LiveGenre::DeepHouse => &[
            ("deep-drums", TrackRole::Drums, 9),
            ("deep-sub", TrackRole::Bass, 0),
            ("rhodes-9ths", TrackRole::Chords, 1),
            ("juno-pad", TrackRole::Pad, 2),
        ],
        LiveGenre::MinimalTechno => &[
            ("minimal-drums", TrackRole::Drums, 9),
            ("sub-pulse", TrackRole::Bass, 0),
            ("micro-arp", TrackRole::Arp, 1),
            ("dub-clicks", TrackRole::DubStab, 2),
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
        LiveGenre::Vaporwave => &[
            ("vapor-drums", TrackRole::Drums, 9),
            ("vapor-bass", TrackRole::Bass, 0),
            ("vapor-rhodes", TrackRole::Chords, 1),
            ("dx7-bells", TrackRole::Lead, 2),
        ],
        LiveGenre::LiquidDnb => &[
            ("liquid-drums", TrackRole::Drums, 9),
            ("rolling-sub", TrackRole::Bass, 0),
            ("liquid-rhodes", TrackRole::Chords, 1),
            ("liquid-pad", TrackRole::Pad, 2),
        ],
        _ => &[
            ("drums", TrackRole::Drums, 9),
            ("acid-bass", TrackRole::Bass, 0),
            ("hypnotic-arp", TrackRole::Arp, 1),
            ("dark-pad", TrackRole::Pad, 2),
        ],
    };

    // Shared harmonic progression & time signature across ALL tracks so Bass, Chords, Pad, Arp, and Lead never clash!
    let shared_prog = generate_chord_progression(genre, 4, seed);
    let spb = genre.time_signature_steps(seed);

    let tracks = roles
        .iter()
        .enumerate()
        .map(|(i, &(name, role, ch))| {
            let clip = generate_role_clip_with_meter(
                genre,
                role,
                key,
                4,
                seed.wrapping_add(i as u64 * 97),
                &shared_prog,
                spb,
            );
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
        steps_per_bar: spb,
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

/// All 28 `LiveGenre`s mapped monotonically across the analog FM dial (87.5..=108.0 MHz).
pub const RADIO_STATIONS: &[RadioStation] = &[
    RadioStation {
        frequency_mhz: 87.7,
        genre: LiveGenre::Ambient,
        name: "DRIFTWOOD 88 // ASH AMBIENT",
        default_key: "D minor",
    },
    RadioStation {
        frequency_mhz: 88.4,
        genre: LiveGenre::DarkAmbient,
        name: "ABYSSAL 88 // SUBTERRANEAN",
        default_key: "C phrygian",
    },
    RadioStation {
        frequency_mhz: 89.1,
        genre: LiveGenre::Drone,
        name: "MONOLITH 89 // DEEP DRONE",
        default_key: "D minor",
    },
    RadioStation {
        frequency_mhz: 89.8,
        genre: LiveGenre::Classical,
        name: "CONSERVATORY RUIN // CHAMBER FM",
        default_key: "C minor",
    },
    RadioStation {
        frequency_mhz: 90.5,
        genre: LiveGenre::NeoClassical,
        name: "FELT ROOM // NEO-CLASSICAL",
        default_key: "A minor",
    },
    RadioStation {
        frequency_mhz: 91.3,
        genre: LiveGenre::LofiHiphop,
        name: "RUSTY TAPE // LO-FI SHELTER",
        default_key: "C major",
    },
    RadioStation {
        frequency_mhz: 92.0,
        genre: LiveGenre::Jazz,
        name: "VELVET BUNKER // SMOKE JAZZ",
        default_key: "G minor",
    },
    RadioStation {
        frequency_mhz: 92.7,
        genre: LiveGenre::BossaNova,
        name: "SOLAR VERANDA // BOSSA FM",
        default_key: "F major",
    },
    RadioStation {
        frequency_mhz: 93.5,
        genre: LiveGenre::SoulFunk,
        name: "CHROME GROOVE // SOUL FUNK",
        default_key: "E dorian",
    },
    RadioStation {
        frequency_mhz: 94.2,
        genre: LiveGenre::BerlinTechno,
        name: "BUNKER 04 // BERLIN DUST",
        default_key: "F minor",
    },
    RadioStation {
        frequency_mhz: 95.0,
        genre: LiveGenre::MinimalTechno,
        name: "GRID 09 // MINIMAL PULSE",
        default_key: "F minor",
    },
    RadioStation {
        frequency_mhz: 95.7,
        genre: LiveGenre::DubTechno,
        name: "SUB-BASEMENT // DUB ECHO",
        default_key: "F minor",
    },
    RadioStation {
        frequency_mhz: 96.4,
        genre: LiveGenre::ReggaeDub,
        name: "KINGSTON RELAY // ROOTS DUB",
        default_key: "G minor",
    },
    RadioStation {
        frequency_mhz: 97.1,
        genre: LiveGenre::AcidHouse,
        name: "ACID REACTOR // 303 SECTOR",
        default_key: "A minor",
    },
    RadioStation {
        frequency_mhz: 97.8,
        genre: LiveGenre::House,
        name: "SOLAR ROOFTOP // WAREHOUSE FM",
        default_key: "D minor",
    },
    RadioStation {
        frequency_mhz: 98.5,
        genre: LiveGenre::DeepHouse,
        name: "VELVET SUB // DEEP HOUSE",
        default_key: "D dorian",
    },
    RadioStation {
        frequency_mhz: 99.3,
        genre: LiveGenre::Downtempo,
        name: "ASHFALL 99 // DOWNTEMPO",
        default_key: "A minor",
    },
    RadioStation {
        frequency_mhz: 100.1,
        genre: LiveGenre::MelodicTechno,
        name: "HORIZON RELAY // MELODIC PULSE",
        default_key: "E minor",
    },
    RadioStation {
        frequency_mhz: 100.9,
        genre: LiveGenre::Afrobeat,
        name: "LAGOS SIGNAL // AFROBEAT FM",
        default_key: "G mixolydian",
    },
    RadioStation {
        frequency_mhz: 101.7,
        genre: LiveGenre::Synthwave,
        name: "NEON WASTELAND // OUTRUN 84",
        default_key: "A minor",
    },
    RadioStation {
        frequency_mhz: 102.4,
        genre: LiveGenre::Vaporwave,
        name: "MALL GHOST // VAPORWAVE 95",
        default_key: "Eb major",
    },
    RadioStation {
        frequency_mhz: 103.2,
        genre: LiveGenre::Rock,
        name: "IRON BRIDGE // GRIT ROCK",
        default_key: "E minor",
    },
    RadioStation {
        frequency_mhz: 103.9,
        genre: LiveGenre::Shoegaze,
        name: "STATIC BLOOM // SHOEGAZE",
        default_key: "D major",
    },
    RadioStation {
        frequency_mhz: 104.6,
        genre: LiveGenre::PostRock,
        name: "SKYLINE RUIN // POST-ROCK",
        default_key: "G major",
    },
    RadioStation {
        frequency_mhz: 105.4,
        genre: LiveGenre::Trap,
        name: "CONCRETE SUB // 808 TRAP",
        default_key: "C minor",
    },
    RadioStation {
        frequency_mhz: 106.2,
        genre: LiveGenre::Dubstep,
        name: "FAULTLINE // WOBBLE DUB",
        default_key: "F minor",
    },
    RadioStation {
        frequency_mhz: 107.0,
        genre: LiveGenre::DrumAndBass,
        name: "SOLAR FLARE // BREAKCORE DNB",
        default_key: "G minor",
    },
    RadioStation {
        frequency_mhz: 107.8,
        genre: LiveGenre::LiquidDnb,
        name: "RIVERLINE 107 // LIQUID DNB",
        default_key: "F minor",
    },
];

/// Map any FM frequency (`87.5..=108.0 MHz`) to the nearest `(LiveGenre, station_name, signal_strength 0.0..=1.0)`.
/// Tuning between stations naturally drops signal strength so radio static swells realistically.
pub fn station_for_frequency(mhz: f32) -> (LiveGenre, &'static str, f32) {
    let clamped = if mhz.is_finite() {
        mhz.clamp(87.5, 108.0)
    } else {
        94.2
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
    // Full lock within 0.06 MHz; drops linearly to 0.08 between stations (~0.36 MHz away)
    let strength = (1.0 - (best_dist - 0.06).max(0.0) / 0.30).clamp(0.08, 1.0);
    (best.genre, best.name, strength)
}

/// Look up the canonical `RadioStation` entry for a given `LiveGenre`.
pub fn station_info_for_genre(genre: LiveGenre) -> &'static RadioStation {
    RADIO_STATIONS
        .iter()
        .find(|s| s.genre == genre)
        .unwrap_or(&RADIO_STATIONS[9])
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
#[allow(dead_code, clippy::too_many_arguments)]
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
    let bar_seed = mix_u64(seed ^ bar_index.wrapping_mul(0x517C_C1B7_2722_0A95));
    let prog = generate_chord_progression(genre, bars.clamp(1, 8), bar_seed);
    evolve_track_clip_with_progression(
        genre,
        role,
        key,
        bar_index,
        bars,
        energy,
        mutation_rate,
        seed,
        &prog,
    )
}

/// Procedurally evolve a clip using a shared harmonic `progression` so all tracks stay
/// harmonically synchronized across bar boundaries.
#[allow(clippy::too_many_arguments)]
pub fn evolve_track_clip_with_progression(
    genre: LiveGenre,
    role: TrackRole,
    key: &str,
    bar_index: u64,
    bars: u8,
    energy: f32,
    mutation_rate: f32,
    seed: u64,
    progression: &[usize],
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
    let mut clip =
        generate_role_clip_with_progression(genre, role, key, bars, bar_seed, progression);
    mutate_clip_for_bar(
        &mut clip, genre, role, key, bar_index, energy, mutation, bar_seed,
    );
    clip
}

/// Procedurally evolve a clip using a shared harmonic `progression` and explicit `steps_per_bar`
/// (supporting 4/4, 3/4, 7/8, 9/8, 5/4) so all tracks stay meter- and harmony-locked across bars.
#[allow(clippy::too_many_arguments)]
pub fn evolve_track_clip_with_meter(
    genre: LiveGenre,
    role: TrackRole,
    key: &str,
    bar_index: u64,
    bars: u8,
    energy: f32,
    mutation_rate: f32,
    seed: u64,
    progression: &[usize],
    steps_per_bar: u8,
) -> Clip {
    let clip = evolve_track_clip_with_progression(
        genre,
        role,
        key,
        bar_index,
        bars,
        energy,
        mutation_rate,
        seed,
        progression,
    );
    adapt_clip_to_meter(clip, genre, role, key, progression, steps_per_bar)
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
            if genre == LiveGenre::Drone {
                clip.notes.clear();
            } else {
                // Euclidean / syncopated drum fills on every 4th & 8th bar
                if is_fill_bar
                    && energy > 0.25
                    && !matches!(genre, LiveGenre::DarkAmbient | LiveGenre::NeoClassical)
                {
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
                        | LiveGenre::MinimalTechno
                        | LiveGenre::MelodicTechno
                        | LiveGenre::Jazz
                        | LiveGenre::BossaNova
                        | LiveGenre::Afrobeat
                        | LiveGenre::ReggaeDub
                        | LiveGenre::Downtempo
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
                if energy > 0.68
                    && !matches!(
                        genre,
                        LiveGenre::DarkAmbient | LiveGenre::NeoClassical | LiveGenre::Ambient
                    )
                    && rng.chance(mut_pct.max(30))
                {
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
            // Structured melodic motif operations instead of random chromatic ±2 jumps:
            // 0 = diatonic step-sequence, 1 = rhythmic shift, 2 = octave echo,
            // 3 = call-and-response rests, 4 = passing-tone ornament
            let shift_diatonic = |pitch: u8, deg_delta: i32, min_p: u8, max_p: u8| -> u8 {
                let root_pc = i32::from(bass_root % 12);
                let rel = i32::from(pitch) - root_pc;
                let oct = rel.div_euclid(12);
                let pc = rel.rem_euclid(12) as u8;
                let mut cur_idx = 0usize;
                let mut best_d = 12u8;
                for (i, &iv) in scale.iter().enumerate() {
                    let d = pc.abs_diff(iv).min(12 - pc.abs_diff(iv));
                    if d < best_d {
                        best_d = d;
                        cur_idx = i;
                    }
                }
                let slen = scale.len() as i32;
                let total_deg = oct * slen + cur_idx as i32 + deg_delta;
                let new_oct = total_deg.div_euclid(slen);
                let new_deg = total_deg.rem_euclid(slen) as usize;
                let p = new_oct * 12 + root_pc + i32::from(scale[new_deg]);
                p.clamp(i32::from(min_p), i32::from(max_p)) as u8
            };

            let motif_op = ((bar_index as usize) + (rng.next_u32() as usize % 2)) % 5;
            if rng.chance(mut_pct.max(30)) {
                match motif_op {
                    0 => {
                        // Diatonic step-sequence: lift or drop odd bars by ±1 scale step
                        let step_dir = if rng.chance(55) { 1 } else { -1 };
                        for note in &mut clip.notes {
                            if (note.step / 16) % 2 == 1 {
                                note.pitch = shift_diatonic(note.pitch, step_dir, 52, 92);
                            }
                        }
                    }
                    1 => {
                        // Rhythmic shift: syncopate non-downbeat notes by ±2 steps within their bar
                        let shift: i32 = if rng.chance(50) { 2 } else { -2 };
                        for note in &mut clip.notes {
                            let step_in_bar = note.step % 16;
                            if step_in_bar != 0 {
                                let bar_base = note.step - step_in_bar;
                                let new_in_bar =
                                    (i32::from(step_in_bar) + shift).rem_euclid(16) as u16;
                                note.step = (bar_base + new_in_bar) % max_steps;
                            }
                        }
                    }
                    2 => {
                        // Octave echo: append a softer octave-up/down echo 2 steps after selected anchor notes
                        let mut echoes = Vec::new();
                        for note in &clip.notes {
                            if note.step % 8 == 0 && rng.chance(60) {
                                let echo_pitch = if note.pitch <= 76 {
                                    note.pitch + 12
                                } else {
                                    note.pitch.saturating_sub(12)
                                };
                                echoes.push(NoteEvent {
                                    step: (note.step + 2) % max_steps,
                                    pitch: echo_pitch.clamp(52, 92),
                                    velocity: ((u16::from(note.velocity) * 3) / 5).clamp(32, 96)
                                        as u8,
                                    duration_steps: 1,
                                });
                            }
                        }
                        clip.notes.extend(echoes);
                    }
                    3 => {
                        // Call-and-response rests: leave breathing space in the second half of odd bars
                        clip.notes.retain(|n| {
                            let bar_num = n.step / 16;
                            let step_in_bar = n.step % 16;
                            !(bar_num % 2 == 1 && step_in_bar >= 8 && rng.chance(65))
                        });
                    }
                    _ => {
                        // Passing-tone ornament: insert a soft diatonic approach note 1 step before strong hits
                        let mut ornaments = Vec::new();
                        for note in &clip.notes {
                            let step_in_bar = note.step % 16;
                            if (step_in_bar == 4 || step_in_bar == 12) && rng.chance(55) {
                                let dir = if rng.chance(50) { -1 } else { 1 };
                                ornaments.push(NoteEvent {
                                    step: note.step.saturating_sub(1),
                                    pitch: shift_diatonic(note.pitch, dir, 52, 92),
                                    velocity: ((u16::from(note.velocity) * 2) / 3).clamp(30, 88)
                                        as u8,
                                    duration_steps: 1,
                                });
                            }
                        }
                        clip.notes.extend(ornaments);
                    }
                }
            }
            // Euclidean polyrhythmic pluck accents (E(5,16) or E(3,16)) for organic variation
            let drift_deg = (bar_index as usize) % scale.len();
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
    fn all_28_live_genres_generate_valid_music_patterns() {
        assert_eq!(LiveGenre::ALL.len(), 28);
        for (i, &genre) in LiveGenre::ALL.iter().enumerate() {
            assert_eq!(LiveGenre::parse(genre.as_slug()), genre);
            let pattern = generate_genre_session(genre, genre.default_key(), i as u64 + 1);
            assert!(
                pattern.validate().is_ok(),
                "genre {:?} failed validation: {:?}",
                genre,
                pattern.validate()
            );
        }
    }

    #[test]
    fn frequency_dial_covers_all_28_genres_and_drops_signal_between_stations() {
        assert_eq!(RADIO_STATIONS.len(), 28);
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
        // Halfway between 94.2 (BUNKER 04 // BERLIN DUST) and 95.0 (GRID 09 // MINIMAL PULSE) is 94.6 MHz
        let (_, _, mid_strength) = station_for_frequency(94.6);
        assert!(
            mid_strength < 0.35,
            "expected weak signal between stations, got {mid_strength}"
        );
    }

    #[test]
    fn shared_chord_progression_locks_all_tracks_in_session() {
        let seed = 1337u64;
        let genre = LiveGenre::House;
        let key = "D minor";
        let expected_prog = generate_chord_progression(genre, 4, seed);
        let (bass_root, scale) = parse_key(key);

        let pattern = generate_genre_session(genre, key, seed);
        let bass = pattern
            .tracks
            .iter()
            .find(|t| t.instrument == Instrument::Bass)
            .expect("bass track");
        let chords = pattern
            .tracks
            .iter()
            .find(|t| t.instrument == Instrument::Chords)
            .expect("chords track");

        for bar in 0..4u16 {
            let deg = expected_prog[bar as usize];
            let expected_pc = (bass_root + scale[deg % scale.len()]) % 12;
            let bar_step = bar * 16;

            let bass_note = bass
                .notes
                .iter()
                .find(|n| n.step == bar_step)
                .expect("bass downbeat");
            assert_eq!(
                bass_note.pitch % 12,
                expected_pc,
                "bar {bar}: bass pitch class did not match shared chord progression"
            );

            let chord_has_root = chords
                .notes
                .iter()
                .any(|n| n.step == bar_step && (n.pitch % 12) == expected_pc);
            assert!(
                chord_has_root,
                "bar {bar}: chord track missing shared chord root pitch class {expected_pc}"
            );
        }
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

    #[test]
    fn long_horizon_bar_evolution_never_overflows_across_all_genres_and_roles() {
        let roles = [
            TrackRole::Drums,
            TrackRole::Bass,
            TrackRole::Chords,
            TrackRole::Pad,
            TrackRole::Arp,
            TrackRole::Lead,
            TrackRole::DubStab,
        ];
        for &genre in LiveGenre::ALL {
            let prog = generate_chord_progression(genre, 8, 42);
            for &role in &roles {
                for bar in 0..48u64 {
                    let clip = evolve_track_clip_with_progression(
                        genre,
                        role,
                        "F minor",
                        bar,
                        4,
                        0.95,
                        0.95,
                        bar.wrapping_mul(131),
                        &prog,
                    );
                    assert!(clip.notes.iter().all(|n| n.pitch <= 127 && n.velocity >= 1));
                }
            }
        }
    }

    #[test]
    fn eastern_modes_and_microtonal_cents_work_accurately() {
        let (_, hijaz) = parse_key("D hijaz");
        assert_eq!(hijaz, &[0, 1, 4, 5, 7, 8, 10]);
        assert!(is_eastern_mode("D hijaz"));

        let (_, bhairav) = parse_key("C double harmonic");
        assert_eq!(bhairav, &[0, 1, 4, 5, 7, 8, 11]);

        let (_, hirajoshi) = parse_key("D hirajoshi");
        assert_eq!(hirajoshi, &[0, 2, 3, 7, 8]);

        let (_, insen) = parse_key("C in-sen");
        assert_eq!(insen, &[0, 1, 5, 7, 10]);

        // D Maqam Bayati: E (+2 semitones above D=62 -> 64) should be -50 cents quarter-tone flat
        let bayati_e = microtonal_cents_for_pitch("D maqam bayati", 64, LiveGenre::Downtempo);
        assert!((bayati_e - (-50.0)).abs() < 1e-3, "got {bayati_e}");

        // C Maqam Rast: E (+4 -> 64) and B (+11 -> 71) should be -50 cents neutral 3rd & 7th
        let rast_e = microtonal_cents_for_pitch("C maqam rast", 64, LiveGenre::Ambient);
        let rast_b = microtonal_cents_for_pitch("C maqam rast", 71, LiveGenre::Ambient);
        assert!((rast_e - (-50.0)).abs() < 1e-3);
        assert!((rast_b - (-50.0)).abs() < 1e-3);
    }

    #[test]
    fn odd_time_signatures_produce_in_bounds_clips() {
        let prog = generate_chord_progression(LiveGenre::Jazz, 4, 77);
        for spb in [12u8, 14, 16, 18, 20] {
            for role in [
                TrackRole::Drums,
                TrackRole::Bass,
                TrackRole::Chords,
                TrackRole::Arp,
                TrackRole::Lead,
            ] {
                let clip = evolve_track_clip_with_meter(
                    LiveGenre::Jazz,
                    role,
                    "D dorian",
                    1,
                    4,
                    0.75,
                    0.5,
                    99,
                    &prog,
                    spb,
                );
                assert_eq!(clip.steps_per_bar, spb);
                let total = u16::from(clip.bars) * u16::from(spb);
                assert!(
                    clip.notes.iter().all(|n| n.step < total),
                    "out-of-bounds step for spb={spb} role={role:?}"
                );
            }
        }
    }
}
