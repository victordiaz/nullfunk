//! Station Dial Memory (`DialMemory`) for NULLFUNK NF-01.
//!
//! Tracks visited frequencies, recent genres/keys/BPMs, and a rolling archive of
//! `DjLogEntry` transmissions so the director avoids repeating stations back-to-back
//! and favors smooth harmonic and tempo continuity.

use crate::schedule::{RELIC_STATIONS, RelicStation};
use crate::schema::DjDirective;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DjLogEntry {
    pub timestamp_tag: String,
    pub station_name: String,
    pub frequency_mhz: f32,
    pub genre: String,
    pub bpm: u16,
    pub key: String,
    pub dj_log: String,
}

#[derive(Debug, Clone)]
pub struct DialMemory {
    max_history: usize,
    entries: VecDeque<DjLogEntry>,
    visited_frequencies: Vec<f32>,
}

impl Default for DialMemory {
    fn default() -> Self {
        Self::new(24)
    }
}

impl DialMemory {
    pub fn new(max_history: usize) -> Self {
        Self {
            max_history: max_history.max(1),
            entries: VecDeque::new(),
            visited_frequencies: Vec::new(),
        }
    }

    /// Record a broadcast directive into the rolling archive and deduplicated frequency list.
    pub fn record(&mut self, directive: &DjDirective, timestamp_tag: &str) {
        let entry = DjLogEntry {
            timestamp_tag: timestamp_tag.to_string(),
            station_name: directive.station_name.clone(),
            frequency_mhz: directive.frequency_mhz,
            genre: directive.genre.clone(),
            bpm: directive.bpm,
            key: directive.key.clone(),
            dj_log: directive.dj_log.clone(),
        };
        self.entries.push_back(entry);
        while self.entries.len() > self.max_history {
            self.entries.pop_front();
        }

        if !self
            .visited_frequencies
            .iter()
            .any(|f| (f - directive.frequency_mhz).abs() < 0.05)
        {
            self.visited_frequencies.push(directive.frequency_mhz);
        }
    }

    pub fn last_entry(&self) -> Option<&DjLogEntry> {
        self.entries.back()
    }

    #[allow(dead_code)]
    pub fn entries(&self) -> &VecDeque<DjLogEntry> {
        &self.entries
    }

    #[allow(dead_code)]
    pub fn visited_frequencies(&self) -> &[f32] {
        &self.visited_frequencies
    }

    /// Returns true if `genre` appeared within the last `window` transmissions.
    pub fn was_recently_played(&self, genre: &str, window: usize) -> bool {
        self.entries
            .iter()
            .rev()
            .take(window)
            .any(|e| e.genre == genre)
    }

    /// Returns true if `freq_mhz` was the immediately preceding station.
    pub fn is_same_as_last_freq(&self, freq_mhz: f32) -> bool {
        self.last_entry()
            .is_some_and(|e| (e.frequency_mhz - freq_mhz).abs() < 0.05)
    }

    /// Choose a next relic station that avoids back-to-back repeats and favors smooth
    /// BPM, dial-proximity, and energy continuity.
    pub fn suggest_next_station(
        &self,
        current_freq: f32,
        current_bpm: u16,
        target_energy: f32,
    ) -> &'static RelicStation {
        let mut best: Option<(&'static RelicStation, f32)> = None;
        let last_genre = self.last_entry().map(|e| e.genre.as_str());

        for station in RELIC_STATIONS {
            // Avoid repeating the exact same frequency or genre back-to-back.
            if (station.frequency_mhz - current_freq).abs() < 0.05
                || self.is_same_as_last_freq(station.frequency_mhz)
            {
                continue;
            }
            if last_genre == Some(station.genre) {
                continue;
            }

            let bpm_diff = (f32::from(station.default_bpm) - f32::from(current_bpm)).abs();
            let energy_diff = (station.base_energy - target_energy).abs();
            let dial_diff = (station.frequency_mhz - current_freq).abs();
            let recent_penalty = if self.was_recently_played(station.genre, 3) {
                25.0
            } else {
                0.0
            };

            // Lower score is smoother & fresher.
            let score = bpm_diff * 0.45 + energy_diff * 45.0 + dial_diff * 1.2 + recent_penalty;
            match best {
                Some((_, best_score)) if score >= best_score => {}
                _ => best = Some((station, score)),
            }
        }

        best.map(|(s, _)| s).unwrap_or(&RELIC_STATIONS[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_directive(freq: f32, genre: &str, bpm: u16) -> DjDirective {
        DjDirective {
            station_name: format!("RELAY {freq:.1}"),
            dj_log: "Signal holding steady across the northern sector.".to_string(),
            genre: genre.to_string(),
            frequency_mhz: freq,
            bpm,
            key: "F minor".to_string(),
            energy: 0.72,
            mutation_rate: 0.45,
            filter_mode: "low_pass".to_string(),
            filter_cutoff: 4200.0,
            filter_resonance: 0.30,
            radio_static: 0.14,
            tape_wear: 0.25,
            delay_mix: 0.35,
            reverb_mix: 0.30,
            transition_bars: 4,
            muted_roles: vec![],
        }
    }

    #[test]
    fn deduplicates_visited_frequencies_and_caps_history() {
        let mut mem = DialMemory::new(3);
        mem.record(&sample_directive(94.2, "berlin-techno", 132), "01:00");
        mem.record(&sample_directive(94.21, "berlin-techno", 134), "01:40");
        mem.record(&sample_directive(95.6, "dub-techno", 122), "02:20");
        mem.record(&sample_directive(97.1, "acid-house", 128), "03:00");

        assert_eq!(mem.entries().len(), 3);
        assert_eq!(mem.visited_frequencies().len(), 3);
        assert!(mem.was_recently_played("acid-house", 1));
        assert!(!mem.was_recently_played("ambient", 3));
    }

    #[test]
    fn suggest_next_station_avoids_repeat_and_prefers_smooth_tempo() {
        let mut mem = DialMemory::default();
        mem.record(&sample_directive(94.2, "berlin-techno", 132), "02:00");

        let next = mem.suggest_next_station(94.2, 132, 0.72);
        assert_ne!(next.genre, "berlin-techno");
        assert!((next.frequency_mhz - 94.2).abs() > 0.05);
        // Should pick a nearby tempo/energy electronic station, not 66 BPM ambient.
        assert!(
            (i32::from(next.default_bpm) - 132).abs() <= 20,
            "unexpected jump to {} BPM ({})",
            next.default_bpm,
            next.genre
        );
    }
}
