//! 28 Mood/Atmosphere Broadcast Channels organized by energy & mood neighborhood,
//! plus the Broadcast Show Arc Scheduler (`ShowScheduler`) for NULLFUNK NF-01 v2.

use crate::memory::DialMemory;
use crate::world::WorldState;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BroadcastChannel {
    pub genre: &'static str,
    pub callsign: &'static str,
    pub default_bpm: u16,
    pub default_key: &'static str,
    pub base_energy: f32,
    pub mood_tags: &'static [&'static str],
    pub persona: &'static str,
    /// Optional signature acoustic instrument `(role, instrument_name)` for relic authenticity.
    pub signature_instrument: Option<(&'static str, &'static str)>,
}

/// All 28 Mood/Atmosphere Broadcast Channels ordered in a continuous energy & mood ring
/// so `AUTO-DJ SHIFT` glides smoothly between neighboring genres (e.g.
/// `jazz` -> `bossa-nova` -> `lofi-hiphop` -> `downtempo`, or
/// `berlin-techno` -> `minimal-techno` -> `dub-techno` -> `deep-house`).
pub const BROADCAST_CHANNELS: &[BroadcastChannel] = &[
    // --- Subterranean & Stillness Neighborhood ---
    BroadcastChannel {
        genre: "drone",
        callsign: "SUB-BASEMENT // IRON DRONE",
        default_bpm: 60,
        default_key: "C minor",
        base_energy: 0.14,
        mood_tags: &["still", "hypnotic", "iron", "subterranean", "void"],
        persona: "Deep subterranean transformer humming unbroken harmonic bedrock through the dark.",
        signature_instrument: Some(("pad", "pipe-organ-pad")),
    },
    BroadcastChannel {
        genre: "dark-ambient",
        callsign: "COLD COPPER // ABYSS RELAY",
        default_bpm: 64,
        default_key: "C minor",
        base_energy: 0.20,
        mood_tags: &["cold", "copper", "eerie", "ghost", "hollow", "midnight"],
        persona: "Unmanned coastal beacon drifting cold copper resonances across empty piers.",
        signature_instrument: Some(("pad", "wine-glasses")),
    },
    BroadcastChannel {
        genre: "ambient",
        callsign: "DRIFTWOOD // ASH AMBIENT",
        default_bpm: 68,
        default_key: "Eb major",
        base_energy: 0.24,
        mood_tags: &["calm", "sleep", "drift", "mist", "serene", "fog"],
        persona: "Harbor crane repeater floating slow harmonic lanterns over quiet ashfall.",
        signature_instrument: Some(("pad", "pipe-organ-pad")),
    },
    BroadcastChannel {
        genre: "neo-classical",
        callsign: "GLASS ATRIUM // NEO-CHAMBER",
        default_bpm: 74,
        default_key: "A minor",
        base_energy: 0.30,
        mood_tags: &["fragile", "intimate", "piano", "reflective", "melancholic"],
        persona: "Shattered botanical dome echoing felt-hammer piano motifs into still air.",
        signature_instrument: Some(("chords", "upright-piano")),
    },
    BroadcastChannel {
        genre: "classical",
        callsign: "CONSERVATORY RUIN // CHAMBER",
        default_bpm: 78,
        default_key: "D minor",
        base_energy: 0.36,
        mood_tags: &["strings", "noble", "nostalgic", "grand", "acoustic"],
        persona: "Fractured opera hall archive looping fragile strings and upright piano.",
        signature_instrument: Some(("chords", "upright-piano")),
    },
    // --- Warm Nostalgia & Shelter Lounge Neighborhood ---
    BroadcastChannel {
        genre: "vaporwave",
        callsign: "MALL RUINS // CHROME VAPOR",
        default_bpm: 84,
        default_key: "F major",
        base_energy: 0.38,
        mood_tags: &["dreamy", "hazy", "retro", "pastel", "nostalgic"],
        persona: "Sun-bleached arcade deck slowing old twilight jingles through warm tape drift.",
        signature_instrument: Some(("chords", "fm-rhodes")),
    },
    BroadcastChannel {
        genre: "downtempo",
        callsign: "DUSK TERRACE // SLOW PULSE",
        default_bpm: 88,
        default_key: "G minor",
        base_energy: 0.42,
        mood_tags: &["chill", "dusty", "cinematic", "twilight", "warm"],
        persona: "Rooftop watchtower swaying to dusty breakbeats and dusk-lit chords.",
        signature_instrument: Some(("chords", "fm-rhodes")),
    },
    BroadcastChannel {
        genre: "lofi-hiphop",
        callsign: "RUSTY TAPE // LO-FI SHELTER",
        default_bpm: 82,
        default_key: "C major",
        base_energy: 0.40,
        mood_tags: &["cozy", "rain", "warm", "cassette", "sleep", "shelter"],
        persona: "Subterranean cassette deck warming shelter roofs under steady ashfall.",
        signature_instrument: Some(("chords", "fm-rhodes")),
    },
    BroadcastChannel {
        genre: "bossa-nova",
        callsign: "COASTAL VERANDA // SUN BOSSA",
        default_bpm: 96,
        default_key: "F major",
        base_energy: 0.48,
        mood_tags: &["fresh", "nice", "breezy", "sunlit", "warm", "gentle"],
        persona: "Salt-washed balcony transmitter swaying with sunlit nylon chords and sea breeze.",
        signature_instrument: Some(("chords", "fm-rhodes")),
    },
    BroadcastChannel {
        genre: "jazz",
        callsign: "VELVET RUST // SMOKE JAZZ",
        default_bpm: 104,
        default_key: "G minor",
        base_energy: 0.50,
        mood_tags: &["velvet", "rust", "smoky", "midnight", "lounge", "warm"],
        persona: "Tube-preamp lounge transmitter holding velvet midnight watch in the old vault.",
        signature_instrument: Some(("lead", "tenor-sax")),
    },
    BroadcastChannel {
        genre: "reggae-dub",
        callsign: "SALT HARBOR // KING DUB",
        default_bpm: 92,
        default_key: "D minor",
        base_energy: 0.52,
        mood_tags: &["salty", "green", "echo", "coastal", "heavy-bass", "irie"],
        persona: "Sea-salt dockside sound system bouncing green tape echoes across the breakwater.",
        signature_instrument: Some(("arp", "marimba")),
    },
    // --- Organic Groove & Daylight Dance Neighborhood ---
    BroadcastChannel {
        genre: "soul-funk",
        callsign: "COPPER GROOVE // SOUL VAULT",
        default_bpm: 108,
        default_key: "E minor",
        base_energy: 0.62,
        mood_tags: &["groovy", "funky", "warm", "golden", "uplifting", "brass"],
        persona: "Salvaged broadcast booth spinning warm copper-era soul grooves on solar power.",
        signature_instrument: Some(("chords", "fm-rhodes")),
    },
    BroadcastChannel {
        genre: "afrobeat",
        callsign: "SOLAR MARKET // AFRO PULSE",
        default_bpm: 114,
        default_key: "A minor",
        base_energy: 0.70,
        mood_tags: &["rhythmic", "polyrhythm", "earthy", "vibrant", "sunlit"],
        persona: "Courtyard repeater locking interlocking hand-drums and brassy daylight pulse.",
        signature_instrument: Some(("arp", "kenya-kalimba")),
    },
    BroadcastChannel {
        genre: "house",
        callsign: "SOLAR ROOFTOP // DAYLIGHT HOUSE",
        default_bpm: 124,
        default_key: "C major",
        base_energy: 0.70,
        mood_tags: &["fresh", "nice", "uplifting", "bright", "dance", "hopeful"],
        persona: "Photovoltaic dish array catching stray daylight over cracked glass towers.",
        signature_instrument: Some(("chords", "fm-rhodes")),
    },
    BroadcastChannel {
        genre: "deep-house",
        callsign: "AMBER LOUNGE // DEEP HOUSE",
        default_bpm: 120,
        default_key: "Bb minor",
        base_energy: 0.64,
        mood_tags: &["warm", "deep", "hypnotic", "velvet", "afterhours"],
        persona: "Amber-lit basement club relay pulsing warm subterranean chords into the night.",
        signature_instrument: Some(("chords", "fm-rhodes")),
    },
    // --- Berlin Bunker & Underground Techno Neighborhood ---
    BroadcastChannel {
        genre: "dub-techno",
        callsign: "SUBWAY ECHO // DUB RELAY",
        default_bpm: 120,
        default_key: "C minor",
        base_energy: 0.58,
        mood_tags: &["salty", "green", "echo", "tunnel", "hypnotic", "mist"],
        persona: "Flooded U-Bahn tunnel bouncing drenched tape echoes through iron pillars.",
        signature_instrument: None,
    },
    BroadcastChannel {
        genre: "minimal-techno",
        callsign: "GRID SECTOR 07 // MINIMAL",
        default_bpm: 126,
        default_key: "A minor",
        base_energy: 0.68,
        mood_tags: &["crisp", "stripped", "precise", "mechanical", "hypnotic"],
        persona: "Automated relay grid ticking lean, surgical pulses down silent service corridors.",
        signature_instrument: None,
    },
    BroadcastChannel {
        genre: "berlin-techno",
        callsign: "BUNKER 04 // BERLIN DUST",
        default_bpm: 132,
        default_key: "F minor",
        base_energy: 0.82,
        mood_tags: &[
            "spicy",
            "berlin",
            "industrial",
            "driving",
            "bunker",
            "relentless",
        ],
        persona: "Deep subterranean concrete turbine driving relentless four-on-the-floor pulses.",
        signature_instrument: None,
    },
    BroadcastChannel {
        genre: "acid-house",
        callsign: "ACID REACTOR // 303 SECTOR",
        default_bpm: 128,
        default_key: "A minor",
        base_energy: 0.84,
        mood_tags: &["acid", "303", "squelch", "raw", "electric", "intense"],
        persona: "Overclocked cooling-tower sequencer chewing silver basslines through rusted horns.",
        signature_instrument: None,
    },
    BroadcastChannel {
        genre: "melodic-techno",
        callsign: "SKYLINE TOWER // MELODIC TX",
        default_bpm: 125,
        default_key: "D minor",
        base_energy: 0.74,
        mood_tags: &["hopeful", "luminous", "soaring", "dawn", "emotional"],
        persona: "High-altitude spire broadcasting luminous arpeggios above the dust cloud.",
        signature_instrument: Some(("arp", "concert-harp")),
    },
    // --- Horizon Chrome, Haze & Guitars Neighborhood ---
    BroadcastChannel {
        genre: "synthwave",
        callsign: "NEON WASTELAND // OUTRUN 84",
        default_bpm: 112,
        default_key: "A minor",
        base_energy: 0.72,
        mood_tags: &[
            "chrome",
            "retro",
            "highway",
            "neon",
            "midnight",
            "nostalgic",
        ],
        persona: "Abandoned autobahn toll relay replaying midnight chrome memories.",
        signature_instrument: None,
    },
    BroadcastChannel {
        genre: "shoegaze",
        callsign: "FOGGY PINE // HAZE GAZE",
        default_bpm: 106,
        default_key: "E major",
        base_energy: 0.56,
        mood_tags: &["foggy", "pine", "dreamy", "washed", "hazy", "mist"],
        persona: "Mountain forestry tower dissolving shoegaze chords into wet pine mist.",
        signature_instrument: None,
    },
    BroadcastChannel {
        genre: "post-rock",
        callsign: "CRATER RIDGE // POST-ROCK",
        default_bpm: 102,
        default_key: "D major",
        base_energy: 0.60,
        mood_tags: &["cinematic", "expansive", "crescendo", "vast", "hopeful"],
        persona: "High-ridge lookout swelling tremolo horizons across the empty crater.",
        signature_instrument: None,
    },
    BroadcastChannel {
        genre: "rock",
        callsign: "SCRAPYARD AMP // OVERDRIVE",
        default_bpm: 124,
        default_key: "E minor",
        base_energy: 0.82,
        mood_tags: &["gritty", "raw", "electric", "rebellious", "loud"],
        persona: "Salvaged valve stack humming loud across the rusted salvage yards.",
        signature_instrument: None,
    },
    // --- High-Voltage Bass & Breakbeat Neighborhood ---
    BroadcastChannel {
        genre: "trap",
        callsign: "CONCRETE BLOCK // 808 RELAY",
        default_bpm: 140,
        default_key: "C# minor",
        base_energy: 0.78,
        mood_tags: &["heavy", "sub", "concrete", "gritty", "late-night"],
        persona: "Brutalist housing relay rattling window frames with low sub-pressure.",
        signature_instrument: None,
    },
    BroadcastChannel {
        genre: "dubstep",
        callsign: "FAULTLINE // WOBBLE DUB",
        default_bpm: 140,
        default_key: "E minor",
        base_energy: 0.86,
        mood_tags: &["seismic", "wobble", "heavy", "dark", "storm"],
        persona: "Seismic monitoring station repurposed into a half-time subterranean rumble.",
        signature_instrument: None,
    },
    BroadcastChannel {
        genre: "drum-and-bass",
        callsign: "SOLAR FLARE // BREAKCORE DNB",
        default_bpm: 172,
        default_key: "D minor",
        base_energy: 0.94,
        mood_tags: &["storm", "frantic", "high-speed", "electric", "intense"],
        persona: "Upper-band emergency storm beacon riding frantic breakbeats through static.",
        signature_instrument: None,
    },
    BroadcastChannel {
        genre: "liquid-dnb",
        callsign: "RAINWATER SPIRE // LIQUID DNB",
        default_bpm: 170,
        default_key: "F major",
        base_energy: 0.72,
        mood_tags: &[
            "sweet",
            "rainwater",
            "flowing",
            "luminous",
            "rain",
            "smooth",
        ],
        persona: "Cistern rooftop relay gliding rolling breakbeats through sweet rainwater.",
        signature_instrument: Some(("chords", "fm-rhodes")),
    },
];

/// Find the canonical broadcast channel for a given genre slug (defaults to `lofi-hiphop`).
pub fn find_channel_by_genre(genre: &str) -> &'static BroadcastChannel {
    let lower = genre.trim().to_lowercase();
    BROADCAST_CHANNELS
        .iter()
        .find(|c| c.genre == lower)
        .unwrap_or_else(|| {
            BROADCAST_CHANNELS
                .iter()
                .find(|c| c.genre == "lofi-hiphop")
                .unwrap_or(&BROADCAST_CHANNELS[0])
        })
}

/// Return the ring index of a genre in `BROADCAST_CHANNELS`.
pub fn channel_index(genre: &str) -> Option<usize> {
    let lower = genre.trim().to_lowercase();
    BROADCAST_CHANNELS.iter().position(|c| c.genre == lower)
}

/// Shortest mood-neighborhood distance between two genres on the 28-channel ring.
pub fn neighborhood_distance(genre_a: &str, genre_b: &str) -> usize {
    let len = BROADCAST_CHANNELS.len();
    match (channel_index(genre_a), channel_index(genre_b)) {
        (Some(a), Some(b)) => {
            let direct = a.abs_diff(b);
            direct.min(len - direct)
        }
        _ => len / 2,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShowPhase {
    SignalLock,
    Drift,
    Groove,
    Peak,
    LateTransmission,
}

impl ShowPhase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SignalLock => "SignalLock",
            Self::Drift => "Drift",
            Self::Groove => "Groove",
            Self::Peak => "Peak",
            Self::LateTransmission => "LateTransmission",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::SignalLock => Self::Drift,
            Self::Drift => Self::Groove,
            Self::Groove => Self::Peak,
            Self::Peak => Self::LateTransmission,
            Self::LateTransmission => Self::SignalLock,
        }
    }

    /// Target energy bias for this broadcast show phase.
    pub fn target_energy(self) -> f32 {
        match self {
            Self::SignalLock => 0.38,
            Self::Drift => 0.50,
            Self::Groove => 0.72,
            Self::Peak => 0.88,
            Self::LateTransmission => 0.30,
        }
    }

    /// Narrative cue describing the musical intent of this phase.
    pub fn arc_description(self) -> &'static str {
        match self {
            Self::SignalLock => "locking fresh carrier signal with warm atmospheric introduction",
            Self::Drift => {
                "letting the signal drift deeper with evolving textures and subtle pulse"
            }
            Self::Groove => "settling into a steady hypnotic groove with balanced energy",
            Self::Peak => "pushing the transmitter to peak momentum and luminous drive",
            Self::LateTransmission => {
                "winding down into a sparse late-night transmission with reflective space"
            }
        }
    }
}

impl fmt::Display for ShowPhase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShiftCue {
    pub previous_phase: ShowPhase,
    pub next_phase: ShowPhase,
    pub should_change_channel: bool,
    pub total_bars: u64,
}

#[derive(Debug, Clone)]
pub struct ShowScheduler {
    pub current_phase: ShowPhase,
    pub bars_in_phase: u32,
    pub total_bars: u64,
    pub bars_per_phase: u32,
}

impl Default for ShowScheduler {
    fn default() -> Self {
        Self::new(16)
    }
}

impl ShowScheduler {
    pub fn new(bars_per_phase: u32) -> Self {
        Self {
            current_phase: ShowPhase::SignalLock,
            bars_in_phase: 0,
            total_bars: 0,
            bars_per_phase: bars_per_phase.max(4),
        }
    }

    /// Advance bar counter. When a phase completes, transitions to the next `ShowPhase`
    /// and returns a `ShiftCue` telling the director to emit an `AUTO-DJ SHIFT`.
    pub fn advance_bars(&mut self, bars: u32) -> Option<ShiftCue> {
        self.total_bars = self.total_bars.saturating_add(u64::from(bars));
        self.bars_in_phase = self.bars_in_phase.saturating_add(bars);

        if self.bars_in_phase >= self.bars_per_phase {
            self.bars_in_phase %= self.bars_per_phase;
            let previous_phase = self.current_phase;
            let next_phase = previous_phase.next();
            self.current_phase = next_phase;
            // Glide to a neighboring channel on SignalLock (new show cycle) or Drift -> Groove handover.
            let should_change_channel =
                matches!(next_phase, ShowPhase::SignalLock | ShowPhase::Groove);
            return Some(ShiftCue {
                previous_phase,
                next_phase,
                should_change_channel,
                total_bars: self.total_bars,
            });
        }
        None
    }

    /// Build a rich, state-aware frequency-free `AUTO-DJ SHIFT` prompt for the SLM or offline fallback.
    pub fn build_shift_prompt(
        &self,
        cue: &ShiftCue,
        world: &WorldState,
        current_genre: &str,
        current_bpm: u16,
        current_key: &str,
        memory: &DialMemory,
    ) -> String {
        let target_energy = cue.next_phase.target_energy();
        if cue.should_change_channel {
            let next_channel =
                memory.suggest_next_channel(current_genre, current_bpm, target_energy);
            format!(
                "AUTO-DJ SHIFT: Show arc entering {} ({}) during {}. Smoothly glide from {} ({} BPM, {}) toward {} ({}, ~{} BPM, {}) keeping harmonic continuity.",
                cue.next_phase,
                cue.next_phase.arc_description(),
                world.summary_tag(),
                current_genre,
                current_bpm,
                current_key,
                next_channel.callsign,
                next_channel.genre,
                next_channel.default_bpm,
                next_channel.default_key
            )
        } else {
            format!(
                "AUTO-DJ SHIFT: Show arc evolving {} -> {} ({}) during {}. Stay on {} ({} BPM, {}) and gently steer energy toward {:.2}.",
                cue.previous_phase,
                cue.next_phase,
                cue.next_phase.arc_description(),
                world.summary_tag(),
                current_genre,
                current_bpm,
                current_key,
                target_energy
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::VALID_GENRES;

    #[test]
    fn broadcast_channels_cover_all_28_canonical_genres_uniquely() {
        assert_eq!(BROADCAST_CHANNELS.len(), 28);
        for &slug in VALID_GENRES {
            let ch = find_channel_by_genre(slug);
            assert_eq!(ch.genre, slug, "missing broadcast channel for '{slug}'");
            assert!(!ch.mood_tags.is_empty());
        }
    }

    #[test]
    fn mood_neighborhoods_place_related_genres_adjacent() {
        assert_eq!(neighborhood_distance("jazz", "bossa-nova"), 1);
        assert_eq!(neighborhood_distance("bossa-nova", "lofi-hiphop"), 1);
        assert_eq!(neighborhood_distance("lofi-hiphop", "downtempo"), 1);
        assert_eq!(neighborhood_distance("berlin-techno", "minimal-techno"), 1);
        assert_eq!(neighborhood_distance("minimal-techno", "dub-techno"), 1);
        assert_eq!(neighborhood_distance("dub-techno", "deep-house"), 1);
    }

    #[test]
    fn scheduler_transitions_through_full_show_arc() {
        let mut sched = ShowScheduler::new(8);
        assert_eq!(sched.current_phase, ShowPhase::SignalLock);

        let expected = [
            ShowPhase::Drift,
            ShowPhase::Groove,
            ShowPhase::Peak,
            ShowPhase::LateTransmission,
            ShowPhase::SignalLock,
        ];

        for next in expected {
            assert!(sched.advance_bars(4).is_none());
            let cue = sched.advance_bars(4).expect("phase shift should fire");
            assert_eq!(cue.next_phase, next);
            assert_eq!(sched.current_phase, next);
        }
    }
}
