//! Unified Relic Station Band Map (14 stations + 2 secret ghost frequencies)
//! and Broadcast Show Arc Scheduler (`ShowScheduler`) for NULLFUNK NF-01.

use crate::memory::DialMemory;
use crate::world::WorldState;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RelicStation {
    pub frequency_mhz: f32,
    pub callsign: &'static str,
    pub genre: &'static str,
    pub default_bpm: u16,
    pub default_key: &'static str,
    pub base_energy: f32,
    pub persona: &'static str,
    /// Optional signature acoustic instrument `(role, instrument_name)` for relic authenticity.
    pub signature_instrument: Option<(&'static str, &'static str)>,
    pub is_ghost: bool,
}

/// 14 Unified Relic Stations spanning 88.1–107.7 MHz.
pub const RELIC_STATIONS: &[RelicStation] = &[
    RelicStation {
        frequency_mhz: 88.1,
        callsign: "DRIFTWOOD 88 // ASH AMBIENT",
        genre: "ambient",
        default_bpm: 66,
        default_key: "Eb major",
        base_energy: 0.22,
        persona: "Coastal harbor crane repeater drifting slow harmonic beacons over fog.",
        signature_instrument: Some(("pad", "pipe-organ-pad")),
        is_ghost: false,
    },
    RelicStation {
        frequency_mhz: 89.7,
        callsign: "CONSERVATORY RUIN // CHAMBER FM",
        genre: "classical",
        default_bpm: 78,
        default_key: "D minor",
        base_energy: 0.34,
        persona: "Fractured opera hall archive looping fragile strings and grand piano.",
        signature_instrument: Some(("chords", "upright-piano")),
        is_ghost: false,
    },
    RelicStation {
        frequency_mhz: 91.3,
        callsign: "RUSTY TAPE // LO-FI SHELTER",
        genre: "lofi-hiphop",
        default_bpm: 82,
        default_key: "C major",
        base_energy: 0.40,
        persona: "Subterranean cassette deck warming shelter roofs under steady ashfall.",
        signature_instrument: Some(("chords", "fm-rhodes")),
        is_ghost: false,
    },
    RelicStation {
        frequency_mhz: 92.8,
        callsign: "VELVET BUNKER // SMOKE JAZZ",
        genre: "jazz",
        default_bpm: 104,
        default_key: "G minor",
        base_energy: 0.48,
        persona: "Tube-preamp lounge transmitter holding midnight watch in the old vault.",
        signature_instrument: Some(("lead", "tenor-sax")),
        is_ghost: false,
    },
    RelicStation {
        frequency_mhz: 94.2,
        callsign: "BUNKER 04 // BERLIN DUST",
        genre: "berlin-techno",
        default_bpm: 132,
        default_key: "F minor",
        base_energy: 0.80,
        persona: "Deep subterranean concrete turbine driving relentless four-on-the-floor pulses.",
        signature_instrument: None,
        is_ghost: false,
    },
    RelicStation {
        frequency_mhz: 95.6,
        callsign: "SUBWAY ECHO // DUB RELAY",
        genre: "dub-techno",
        default_bpm: 120,
        default_key: "C minor",
        base_energy: 0.58,
        persona: "Flooded U-Bahn tunnel bouncing drenched tape echoes through iron pillars.",
        signature_instrument: None,
        is_ghost: false,
    },
    RelicStation {
        frequency_mhz: 97.1,
        callsign: "ACID REACTOR // 303 SECTOR",
        genre: "acid-house",
        default_bpm: 128,
        default_key: "A minor",
        base_energy: 0.84,
        persona: "Overclocked cooling-tower sequencer chewing silver basslines through rusted horns.",
        signature_instrument: None,
        is_ghost: false,
    },
    RelicStation {
        frequency_mhz: 98.5,
        callsign: "SOLAR ROOFTOP // DEEP HOUSE",
        genre: "house",
        default_bpm: 124,
        default_key: "Bb minor",
        base_energy: 0.68,
        persona: "Photovoltaic dish array catching stray daylight over cracked glass towers.",
        signature_instrument: Some(("chords", "fm-rhodes")),
        is_ghost: false,
    },
    RelicStation {
        frequency_mhz: 100.1,
        callsign: "SKYLINE TOWER // MELODIC TX",
        genre: "melodic-techno",
        default_bpm: 125,
        default_key: "D minor",
        base_energy: 0.72,
        persona: "High-altitude spire broadcasting luminous arpeggios above the dust cloud.",
        signature_instrument: Some(("arp", "concert-harp")),
        is_ghost: false,
    },
    RelicStation {
        frequency_mhz: 101.7,
        callsign: "NEON WASTELAND // OUTRUN 84",
        genre: "synthwave",
        default_bpm: 112,
        default_key: "A minor",
        base_energy: 0.74,
        persona: "Abandoned autobahn toll relay replaying midnight chrome memories.",
        signature_instrument: None,
        is_ghost: false,
    },
    RelicStation {
        frequency_mhz: 103.2,
        callsign: "SCRAPYARD AMP // OVERDRIVE FM",
        genre: "rock",
        default_bpm: 124,
        default_key: "E minor",
        base_energy: 0.82,
        persona: "Salvaged valve stack humming loud across the rusted salvage yards.",
        signature_instrument: None,
        is_ghost: false,
    },
    RelicStation {
        frequency_mhz: 104.8,
        callsign: "CONCRETE BLOCK // 808 REPEATER",
        genre: "trap",
        default_bpm: 140,
        default_key: "C# minor",
        base_energy: 0.78,
        persona: "Brutalist housing relay rattling window frames with low sub-pressure.",
        signature_instrument: None,
        is_ghost: false,
    },
    RelicStation {
        frequency_mhz: 106.3,
        callsign: "FAULTLINE // WOBBLE DUB",
        genre: "dubstep",
        default_bpm: 140,
        default_key: "E minor",
        base_energy: 0.86,
        persona: "Seismic monitoring station repurposed into a half-time subterranean rumble.",
        signature_instrument: None,
        is_ghost: false,
    },
    RelicStation {
        frequency_mhz: 107.7,
        callsign: "SOLAR FLARE // BREAKCORE DNB",
        genre: "drum-and-bass",
        default_bpm: 172,
        default_key: "D minor",
        base_energy: 0.94,
        persona: "Upper-band emergency storm beacon riding frantic breakbeats through static.",
        signature_instrument: None,
        is_ghost: false,
    },
];

/// 2 Secret Ghost Frequencies tucked between the main stations.
pub const GHOST_STATIONS: &[RelicStation] = &[
    RelicStation {
        frequency_mhz: 96.4,
        callsign: "HARBOR RELAY // UNIDENTIFIED",
        genre: "ambient",
        default_bpm: 64,
        default_key: "C minor",
        base_energy: 0.20,
        persona: "Unidentified Harbor Relay drifting foghorn echoes and maritime distress tones.",
        signature_instrument: Some(("pad", "wine-glasses")),
        is_ghost: true,
    },
    RelicStation {
        frequency_mhz: 102.0,
        callsign: "NUMBERS 09 // PHANTOM TX",
        genre: "dub-techno",
        default_bpm: 118,
        default_key: "G minor",
        base_energy: 0.44,
        persona: "Numbers Station 09 repeating coded five-group tones beneath shortwave hiss.",
        signature_instrument: Some(("arp", "glockenspiel")),
        is_ghost: true,
    },
];

/// Return all 16 stations (14 relic + 2 ghost) sorted by frequency.
#[allow(dead_code)]
pub fn all_stations() -> Vec<&'static RelicStation> {
    let mut stations: Vec<&'static RelicStation> =
        RELIC_STATIONS.iter().chain(GHOST_STATIONS.iter()).collect();
    stations.sort_by(|a, b| a.frequency_mhz.total_cmp(&b.frequency_mhz));
    stations
}

/// Find the closest station to `frequency_mhz` (checks ghost frequencies tightly within 0.15 MHz first).
pub fn find_station_by_freq(frequency_mhz: f32) -> &'static RelicStation {
    for ghost in GHOST_STATIONS {
        if (ghost.frequency_mhz - frequency_mhz).abs() <= 0.15 {
            return ghost;
        }
    }
    RELIC_STATIONS
        .iter()
        .min_by(|a, b| {
            (a.frequency_mhz - frequency_mhz)
                .abs()
                .total_cmp(&(b.frequency_mhz - frequency_mhz).abs())
        })
        .unwrap_or(&RELIC_STATIONS[0])
}

/// Find the canonical relic station for a given genre slug.
pub fn find_station_by_genre(genre: &str) -> &'static RelicStation {
    let lower = genre.trim().to_lowercase();
    RELIC_STATIONS
        .iter()
        .find(|s| s.genre == lower)
        .unwrap_or(&RELIC_STATIONS[4]) // default to 94.2 Berlin Techno
}

/// Returns true if the frequency locks onto one of the 2 secret ghost frequencies (`96.4` or `102.0`).
#[allow(dead_code)]
pub fn is_ghost_frequency(frequency_mhz: f32) -> bool {
    GHOST_STATIONS
        .iter()
        .any(|g| (g.frequency_mhz - frequency_mhz).abs() <= 0.15)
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
    pub should_change_station: bool,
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
            // Change station cleanly on SignalLock (new show cycle) or Drift -> Groove handover.
            let should_change_station =
                matches!(next_phase, ShowPhase::SignalLock | ShowPhase::Groove);
            return Some(ShiftCue {
                previous_phase,
                next_phase,
                should_change_station,
                total_bars: self.total_bars,
            });
        }
        None
    }

    /// Build a rich, state-aware `AUTO-DJ SHIFT` prompt for the SLM or offline fallback.
    #[allow(clippy::too_many_arguments)]
    pub fn build_shift_prompt(
        &self,
        cue: &ShiftCue,
        world: &WorldState,
        current_freq: f32,
        current_genre: &str,
        current_bpm: u16,
        current_key: &str,
        memory: &DialMemory,
    ) -> String {
        let target_energy = cue.next_phase.target_energy();
        if cue.should_change_station {
            let next_station =
                memory.suggest_next_station(current_freq, current_bpm, target_energy);
            format!(
                "AUTO-DJ SHIFT: Show arc entering {} ({}) during {}. Smoothly crossfade from {} ({:.1} MHz, {} BPM, {}) toward {} ({:.1} MHz, {}, ~{} BPM, {}) keeping harmonic continuity.",
                cue.next_phase,
                cue.next_phase.arc_description(),
                world.summary_tag(),
                current_genre,
                current_freq,
                current_bpm,
                current_key,
                next_station.callsign,
                next_station.frequency_mhz,
                next_station.genre,
                next_station.default_bpm,
                next_station.default_key
            )
        } else {
            format!(
                "AUTO-DJ SHIFT: Show arc evolving {} -> {} ({}) during {}. Stay locked on {:.1} MHz ({}, {} BPM, {}) and gently steer energy toward {:.2}.",
                cue.previous_phase,
                cue.next_phase,
                cue.next_phase.arc_description(),
                world.summary_tag(),
                current_freq,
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

    #[test]
    fn band_map_has_14_relic_and_2_ghost_stations() {
        assert_eq!(RELIC_STATIONS.len(), 14);
        assert_eq!(GHOST_STATIONS.len(), 2);
        assert_eq!(all_stations().len(), 16);

        assert!(is_ghost_frequency(96.4));
        assert!(is_ghost_frequency(102.0));
        assert!(!is_ghost_frequency(94.2));

        let harbor = find_station_by_freq(96.4);
        assert!(harbor.is_ghost);
        assert!(harbor.callsign.contains("HARBOR"));

        let numbers = find_station_by_freq(102.0);
        assert!(numbers.is_ghost);
        assert!(numbers.callsign.contains("NUMBERS"));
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
