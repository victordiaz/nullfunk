//! Deterministic Offline Heuristic Director (`fallback.rs`).
//!
//! When `llama-server` is offline or `--offline-only` is set, maps emotional survivor prompts
//! ("can't sleep", "storm", "scavenging", "hopeful", "drop drums") and `AUTO-DJ SHIFT` cues
//! into coherent, world-aware `DjDirective`s with in-world wasteland `dj_log`s (zero DSP jargon).

use crate::memory::DialMemory;
use crate::schedule::{
    GHOST_STATIONS, RELIC_STATIONS, RelicStation, find_station_by_freq, find_station_by_genre,
};
use crate::schema::DjDirective;
use crate::world::{TimeOfDay, Weather, WorldState};

#[derive(Debug, Clone)]
pub struct CurrentStationState {
    pub frequency_mhz: f32,
    pub genre: String,
    pub bpm: u16,
    pub key: String,
    pub energy: f32,
}

impl Default for CurrentStationState {
    fn default() -> Self {
        Self {
            frequency_mhz: 94.2,
            genre: "berlin-techno".to_string(),
            bpm: 132,
            key: "F minor".to_string(),
            energy: 0.72,
        }
    }
}

impl CurrentStationState {
    pub fn from_directive(d: &DjDirective) -> Self {
        Self {
            frequency_mhz: d.frequency_mhz,
            genre: d.genre.clone(),
            bpm: d.bpm,
            key: d.key.clone(),
            energy: d.energy,
        }
    }
}

/// Deterministically generate a validated, world-aware `DjDirective` offline.
pub fn generate_directive(
    prompt: &str,
    current: &CurrentStationState,
    world: &WorldState,
    memory: &DialMemory,
) -> DjDirective {
    let lower = prompt.trim().to_lowercase();
    let (_, _, static_floor, tape_creep) = world.dsp_modulation();

    let mut station = select_station(&lower, current, world, memory);
    let mut bpm = extract_bpm(&lower).unwrap_or(station.default_bpm);
    let mut key = station.default_key.to_string();
    let mut energy = station.base_energy;
    let mut mutation_rate = 0.42_f32;
    let mut filter_mode = "low_pass".to_string();
    let mut filter_cutoff = 5200.0_f32;
    let mut filter_resonance = 0.24_f32;
    let mut radio_static = (static_floor + 0.04).clamp(0.06, 0.90);
    let mut tape_wear = (0.24 + tape_creep).clamp(0.10, 0.92);
    let mut delay_mix = 0.34_f32;
    let mut reverb_mix = 0.38_f32;
    let mut transition_bars: u8 = 4;
    let mut muted_roles: Vec<String> = Vec::new();
    let mut dj_log: Option<String> = None;

    // Emotional survivor prompts & tactical commands.
    if lower.contains("can't sleep")
        || lower.contains("cant sleep")
        || lower.contains("insomnia")
        || lower.contains("sleep")
        || lower.contains("lonely")
    {
        station = if lower.contains("rain") || world.weather == Weather::AshRain {
            find_station_by_genre("lofi-hiphop")
        } else {
            find_station_by_genre("ambient")
        };
        bpm = station.default_bpm;
        key = station.default_key.to_string();
        energy = 0.24;
        mutation_rate = 0.22;
        filter_cutoff = 2100.0;
        filter_resonance = 0.14;
        tape_wear = (0.58 + tape_creep * 0.5).clamp(0.0, 0.92);
        delay_mix = 0.44;
        reverb_mix = 0.74;
        transition_bars = 8;
        if station.genre == "ambient" {
            muted_roles = vec!["drums".to_string(), "arp".to_string()];
        } else {
            muted_roles = vec!["lead".to_string()];
        }
        dj_log = Some(format!(
            "Night watch is still on air, day {}. Keeping the shelter lamp warm till morning breaks.",
            world.day_count
        ));
    } else if lower.contains("storm")
        || lower.contains("flare")
        || lower.contains("lightning")
        || lower.contains("danger")
    {
        station = find_station_by_genre("drum-and-bass");
        bpm = extract_bpm(&lower).unwrap_or(170);
        key = "D minor".to_string();
        energy = 0.92;
        mutation_rate = 0.72;
        filter_mode = "high_pass".to_string();
        filter_cutoff = 360.0;
        filter_resonance = 0.38;
        radio_static = (static_floor + 0.34).clamp(0.45, 0.90);
        delay_mix = 0.30;
        reverb_mix = 0.28;
        transition_bars = 2;
        dj_log = Some(format!(
            "Static howling off the roof mast as the squall rolls in. Holding the upper band through Kp={}.",
            world.solar_kp
        ));
    } else if lower.contains("scaveng")
        || lower.contains("patrol")
        || lower.contains("ruins")
        || lower.contains("bunker")
    {
        station = find_station_by_genre("berlin-techno");
        bpm = extract_bpm(&lower).unwrap_or(132);
        key = "F minor".to_string();
        energy = 0.78;
        mutation_rate = 0.48;
        filter_cutoff = 4600.0;
        filter_resonance = 0.34;
        delay_mix = 0.38;
        reverb_mix = 0.34;
        transition_bars = 4;
        dj_log = Some(
            "Keep your boots moving through the concrete corridors. Steady pulse on the bunker relay."
                .to_string(),
        );
    } else if lower.contains("hopeful")
        || lower.contains("sunrise")
        || lower.contains("dawn")
        || lower.contains("clear sky")
        || lower.contains("warm")
    {
        station = if lower.contains("piano") || lower.contains("strings") {
            find_station_by_genre("classical")
        } else {
            find_station_by_genre("melodic-techno")
        };
        bpm = extract_bpm(&lower).unwrap_or(station.default_bpm);
        key = "C major".to_string();
        energy = 0.62;
        mutation_rate = 0.38;
        filter_cutoff = 7800.0;
        filter_resonance = 0.18;
        radio_static = (static_floor * 0.8).clamp(0.05, 0.55);
        reverb_mix = 0.56;
        transition_bars = 6;
        dj_log = Some(
            "Amber light breaking through the ash cloud. Solar cells drinking it in on the high tower."
                .to_string(),
        );
    } else if lower.contains("ghost") || lower.contains("harbor") || lower.contains("foghorn") {
        station = &GHOST_STATIONS[0];
        bpm = station.default_bpm;
        key = station.default_key.to_string();
        energy = 0.20;
        mutation_rate = 0.30;
        filter_cutoff = 1900.0;
        radio_static = (static_floor + 0.25).clamp(0.30, 0.80);
        tape_wear = 0.64;
        delay_mix = 0.58;
        reverb_mix = 0.84;
        transition_bars = 8;
        muted_roles = vec!["drums".to_string(), "bass".to_string()];
        dj_log = Some(
            "Caught an unregistered carrier drifting off the old piers. Nobody has manned that beacon in years."
                .to_string(),
        );
    } else if lower.contains("numbers") || lower.contains("cipher") || lower.contains("102.0") {
        station = &GHOST_STATIONS[1];
        bpm = station.default_bpm;
        key = station.default_key.to_string();
        energy = 0.44;
        mutation_rate = 0.50;
        filter_mode = "band_pass".to_string();
        filter_cutoff = 1800.0;
        filter_resonance = 0.42;
        radio_static = (static_floor + 0.22).clamp(0.28, 0.78);
        tape_wear = 0.52;
        delay_mix = 0.64;
        reverb_mix = 0.56;
        transition_bars = 4;
        dj_log = Some(
            "Phantom cipher repeater woke up on 102.0. Counting five-tone groups through the shortwave hiss."
                .to_string(),
        );
    }

    // Tactical DJ modifiers (composable with emotional or current station).
    if lower.contains("drop drums")
        || lower.contains("drop the drums")
        || lower.contains("no drums")
        || lower.contains("breakdown")
    {
        if !muted_roles.iter().any(|r| r == "drums") {
            muted_roles.push("drums".to_string());
        }
        energy = (energy * 0.55).clamp(0.15, 0.50);
        filter_cutoff = 1200.0;
        filter_resonance = 0.52;
        delay_mix = 0.58;
        reverb_mix = 0.66;
        transition_bars = 2;
        dj_log = Some(
            "Pulling the percussion off the line for a quiet breath. Letting the room echo carry the weight."
                .to_string(),
        );
    }

    if lower.contains("acid") || lower.contains("303") {
        filter_mode = "band_pass".to_string();
        filter_cutoff = 1500.0;
        filter_resonance = 0.74;
    }

    // Apply time-of-day atmospheric coloring if not overridden.
    match world.time_of_day {
        TimeOfDay::Midnight => {
            reverb_mix = (reverb_mix + 0.08).clamp(0.0, 0.92);
            filter_cutoff = (filter_cutoff * 0.88).clamp(400.0, 14_000.0);
        }
        TimeOfDay::AshDay => {
            filter_cutoff = (filter_cutoff * 1.08).clamp(400.0, 15_000.0);
        }
        TimeOfDay::Dawn | TimeOfDay::Dusk => {}
    }

    let final_log = dj_log.unwrap_or_else(|| build_in_world_log(station, world, &lower));

    DjDirective {
        station_name: station.callsign.to_string(),
        dj_log: final_log,
        genre: station.genre.to_string(),
        frequency_mhz: station.frequency_mhz,
        bpm,
        key,
        energy,
        mutation_rate,
        filter_mode,
        filter_cutoff,
        filter_resonance,
        radio_static,
        tape_wear,
        delay_mix,
        reverb_mix,
        transition_bars,
        muted_roles,
    }
    .clamped()
}

fn select_station(
    lower: &str,
    current: &CurrentStationState,
    world: &WorldState,
    memory: &DialMemory,
) -> &'static RelicStation {
    // 1. Explicit frequency mentioned in prompt (e.g. "96.4", "102.0", "91.3").
    if let Some(freq) = extract_frequency(lower) {
        return find_station_by_freq(freq);
    }

    // 2. Explicit genre keyword mentioned in prompt.
    for station in RELIC_STATIONS {
        if lower.contains(station.genre) {
            return station;
        }
    }
    if lower.contains("lo-fi") || lower.contains("lofi") {
        return find_station_by_genre("lofi-hiphop");
    }
    if lower.contains("dnb") || lower.contains("drum & bass") || lower.contains("drum and bass") {
        return find_station_by_genre("drum-and-bass");
    }
    if lower.contains("dub techno") {
        return find_station_by_genre("dub-techno");
    }
    if lower.contains("melodic techno") {
        return find_station_by_genre("melodic-techno");
    }
    if lower.contains("techno") {
        return find_station_by_genre("berlin-techno");
    }
    if lower.contains("acid") {
        return find_station_by_genre("acid-house");
    }
    if lower.contains("house") {
        return find_station_by_genre("house");
    }
    if lower.contains("jazz") {
        return find_station_by_genre("jazz");
    }
    if lower.contains("classical") || lower.contains("chamber") {
        return find_station_by_genre("classical");
    }
    if lower.contains("synthwave") || lower.contains("outrun") {
        return find_station_by_genre("synthwave");
    }
    if lower.contains("rock") {
        return find_station_by_genre("rock");
    }
    if lower.contains("trap") {
        return find_station_by_genre("trap");
    }
    if lower.contains("dubstep") {
        return find_station_by_genre("dubstep");
    }
    if lower.contains("ambient") || lower.contains("drone") {
        return find_station_by_genre("ambient");
    }

    // 3. AUTO-DJ SHIFT: smoothly rotate via DialMemory if crossfading, else stay locked.
    if lower.contains("auto-dj shift") {
        if lower.contains("stay locked") {
            return find_station_by_freq(current.frequency_mhz);
        }
        let target_energy = match world.time_of_day {
            TimeOfDay::Midnight => 0.42,
            TimeOfDay::Dawn => 0.48,
            TimeOfDay::Dusk => 0.65,
            TimeOfDay::AshDay => 0.74,
        };
        return memory.suggest_next_station(current.frequency_mhz, current.bpm, target_energy);
    }

    // 4. Default: keep current station locked.
    find_station_by_freq(current.frequency_mhz)
}

fn extract_frequency(lower: &str) -> Option<f32> {
    for token in lower.split(|c: char| !c.is_ascii_digit() && c != '.') {
        if token.contains('.')
            && let Ok(val) = token.parse::<f32>()
            && (87.5..=108.0).contains(&val)
        {
            return Some(val);
        }
    }
    None
}

fn extract_bpm(lower: &str) -> Option<u16> {
    let tokens: Vec<&str> = lower.split_whitespace().collect();
    for (idx, tok) in tokens.iter().enumerate() {
        if tok.contains("bpm") {
            let digits: String = tok.chars().filter(|c| c.is_ascii_digit()).collect();
            if let Ok(v) = digits.parse::<u16>()
                && (55..=180).contains(&v)
            {
                return Some(v);
            }
            if idx > 0
                && let Ok(v) = tokens[idx - 1].parse::<u16>()
                && (55..=180).contains(&v)
            {
                return Some(v);
            }
        }
    }
    None
}

fn build_in_world_log(station: &RelicStation, world: &WorldState, lower: &str) -> String {
    let weather_line = match world.weather {
        Weather::AshRain => "Ashfall tapping on the shelter tin.",
        Weather::DustWind => "Dry dust rattling the rooftop aerial.",
        Weather::IonosphereStorm => "Upper sky crackling with solar static.",
        Weather::Clear => "Clear cold air over the silent towers.",
    };
    if lower.contains("auto-dj shift") {
        format!(
            "Day {} ({}) — {} Turning the dial to {:.1} MHz. {}",
            world.day_count,
            world.time_of_day,
            weather_line,
            station.frequency_mhz,
            station.persona
        )
        .chars()
        .take(200)
        .collect()
    } else {
        format!(
            "{} Signal locked on {:.1} MHz — {}",
            weather_line, station.frequency_mhz, station.persona
        )
        .chars()
        .take(200)
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emotional_prompts_produce_valid_in_world_directives() {
        let world = WorldState::new(1482, 2, 40, Weather::AshRain, 6, 68);
        let current = CurrentStationState::default();
        let mem = DialMemory::default();

        let prompts = [
            "can't sleep, it's cold in the shelter",
            "ionosphere storm hitting the ridge!",
            "out scavenging in the north ruins",
            "feeling hopeful as the sunrise clears",
            "drop the drums for a quiet moment",
            "AUTO-DJ SHIFT: Show arc entering Groove during 02:40 Midnight",
            "tune to 96.4 harbor ghost signal",
            "tune to 102.0 numbers station",
        ];

        for prompt in prompts {
            let dir = generate_directive(prompt, &current, &world, &mem);
            let json = serde_json::to_string(&dir).expect("serialize");
            let parsed = DjDirective::parse_and_validate(&json)
                .unwrap_or_else(|e| panic!("prompt '{prompt}' produced invalid directive: {e}"));

            // Ensure in-world dj_log contains no raw DSP jargon.
            let log_lower = parsed.dj_log.to_lowercase();
            for jargon in ["biquad", "cutoff", "resonance", "lfo", "oscillator", "khz"] {
                assert!(
                    !log_lower.contains(jargon),
                    "dj_log leaked DSP jargon '{jargon}': {}",
                    parsed.dj_log
                );
            }
        }
    }

    #[test]
    fn drop_drums_mutes_drums_role() {
        let world = WorldState::default();
        let current = CurrentStationState::default();
        let mem = DialMemory::default();

        let dir = generate_directive("drop drums now", &current, &world, &mem);
        assert!(dir.muted_roles.iter().any(|r| r == "drums"));
    }
}
