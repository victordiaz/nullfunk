//! Broadcast Channel Memory (`DialMemory`) for NULLFUNK NF-01 v2.
//!
//! Tracks visited genres (deduplicated by `genre`), recent keys/BPMs, and a rolling archive of
//! `DjLogEntry` transmissions so the director avoids repeating channels back-to-back
//! and favors smooth mood-neighborhood, harmonic, and tempo continuity.

use crate::schedule::{BROADCAST_CHANNELS, BroadcastChannel, neighborhood_distance};
use crate::schema::DjDirective;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DjLogEntry {
    pub timestamp_tag: String,
    pub station_name: String,
    pub genre: String,
    pub bpm: u16,
    pub key: String,
    pub dj_log: String,
}

#[derive(Debug, Clone)]
pub struct DialMemory {
    max_history: usize,
    entries: VecDeque<DjLogEntry>,
    visited_genres: Vec<String>,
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
            visited_genres: Vec::new(),
        }
    }

    /// Record a broadcast directive into the rolling archive and deduplicated genre list.
    pub fn record(&mut self, directive: &DjDirective, timestamp_tag: &str) {
        let entry = DjLogEntry {
            timestamp_tag: timestamp_tag.to_string(),
            station_name: directive.station_name.clone(),
            genre: directive.genre.clone(),
            bpm: directive.bpm,
            key: directive.key.clone(),
            dj_log: directive.dj_log.clone(),
        };
        self.entries.push_back(entry);
        while self.entries.len() > self.max_history {
            self.entries.pop_front();
        }

        if !self.visited_genres.iter().any(|g| g == &directive.genre) {
            self.visited_genres.push(directive.genre.clone());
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
    pub fn visited_genres(&self) -> &[String] {
        &self.visited_genres
    }

    /// Returns true if `genre` appeared within the last `window` transmissions.
    pub fn was_recently_played(&self, genre: &str, window: usize) -> bool {
        self.entries
            .iter()
            .rev()
            .take(window)
            .any(|e| e.genre == genre)
    }

    /// Returns true if `genre` was the immediately preceding broadcast channel.
    pub fn is_same_as_last_genre(&self, genre: &str) -> bool {
        self.last_entry().is_some_and(|e| e.genre == genre)
    }

    /// Choose a next broadcast channel that avoids back-to-back repeats and glides smoothly
    /// across mood neighborhoods, tempo, and target energy.
    pub fn suggest_next_channel(
        &self,
        current_genre: &str,
        current_bpm: u16,
        target_energy: f32,
    ) -> &'static BroadcastChannel {
        let mut best: Option<(&'static BroadcastChannel, f32)> = None;

        for channel in BROADCAST_CHANNELS {
            // Avoid repeating the exact same genre back-to-back.
            if channel.genre == current_genre || self.is_same_as_last_genre(channel.genre) {
                continue;
            }

            let neighbor_dist = neighborhood_distance(current_genre, channel.genre) as f32;
            let bpm_diff = (f32::from(channel.default_bpm) - f32::from(current_bpm)).abs();
            let energy_diff = (channel.base_energy - target_energy).abs();
            let recent_penalty = if self.was_recently_played(channel.genre, 4) {
                30.0
            } else {
                0.0
            };

            // Lower score is smoother, closer in mood neighborhood, and fresher.
            let score = neighbor_dist * 4.5 + bpm_diff * 0.45 + energy_diff * 40.0 + recent_penalty;
            match best {
                Some((_, best_score)) if score >= best_score => {}
                _ => best = Some((channel, score)),
            }
        }

        best.map(|(c, _)| c).unwrap_or(&BROADCAST_CHANNELS[0])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_directive(genre: &str, bpm: u16) -> DjDirective {
        DjDirective {
            station_name: format!("RELAY // {}", genre.to_uppercase()),
            dj_log: "Signal holding steady across the northern sector.".to_string(),
            genre: genre.to_string(),
            frequency_mhz: None,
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
    fn deduplicates_visited_genres_and_caps_history() {
        let mut mem = DialMemory::new(3);
        mem.record(&sample_directive("berlin-techno", 132), "01:00");
        mem.record(&sample_directive("berlin-techno", 134), "01:40");
        mem.record(&sample_directive("dub-techno", 122), "02:20");
        mem.record(&sample_directive("minimal-techno", 126), "03:00");

        assert_eq!(mem.entries().len(), 3);
        assert_eq!(mem.visited_genres().len(), 3);
        assert!(mem.was_recently_played("minimal-techno", 1));
        assert!(!mem.was_recently_played("ambient", 3));
    }

    #[test]
    fn suggest_next_channel_glides_to_smooth_neighbor() {
        let mut mem = DialMemory::default();
        mem.record(&sample_directive("berlin-techno", 132), "02:00");

        let next = mem.suggest_next_channel("berlin-techno", 132, 0.72);
        assert_ne!(next.genre, "berlin-techno");
        assert!(
            neighborhood_distance("berlin-techno", next.genre) <= 3,
            "expected close neighbor of berlin-techno, got {}",
            next.genre
        );
        assert!(
            (i32::from(next.default_bpm) - 132).abs() <= 15,
            "unexpected jump to {} BPM ({})",
            next.default_bpm,
            next.genre
        );

        let mut jazz_mem = DialMemory::default();
        jazz_mem.record(&sample_directive("jazz", 104), "03:00");
        let next_chill = jazz_mem.suggest_next_channel("jazz", 104, 0.46);
        assert!(
            matches!(
                next_chill.genre,
                "bossa-nova" | "lofi-hiphop" | "downtempo" | "reggae-dub"
            ),
            "expected smooth lounge neighbor from jazz, got {}",
            next_chill.genre
        );
    }
}
