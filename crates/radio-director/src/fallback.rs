//! Deterministic Offline Heuristic Director (`fallback.rs`).
//!
//! When `llama-server` is offline or `--offline-only` is set, maps emotional, synesthetic
//! ("salty green", "spicy berlin", "fresh and nice", "velvet rust", "foggy pine",
//! "sweet rainwater", "cold copper"), tactical ("drop drums", "acid"), and `AUTO-DJ SHIFT`
//! prompts across all 28 mood/atmosphere broadcast channels with in-world `dj_log`s (zero DSP jargon).

use crate::memory::DialMemory;
use crate::schedule::{BROADCAST_CHANNELS, BroadcastChannel, find_channel_by_genre};
use crate::schema::DjDirective;
use crate::world::{TimeOfDay, Weather, WorldState};

#[derive(Debug, Clone)]
pub struct CurrentStationState {
    pub genre: String,
    pub bpm: u16,
    pub key: String,
    pub energy: f32,
}

impl Default for CurrentStationState {
    fn default() -> Self {
        Self {
            genre: "lofi-hiphop".to_string(),
            bpm: 82,
            key: "C major".to_string(),
            energy: 0.40,
        }
    }
}

impl CurrentStationState {
    pub fn from_directive(d: &DjDirective) -> Self {
        Self {
            genre: d.genre.clone(),
            bpm: d.bpm,
            key: d.key.clone(),
            energy: d.energy,
        }
    }

    pub fn from_channel(ch: &BroadcastChannel) -> Self {
        Self {
            genre: ch.genre.to_string(),
            bpm: ch.default_bpm,
            key: ch.default_key.to_string(),
            energy: ch.base_energy,
        }
    }
}

/// Deterministically generate a validated, world-aware 16-field `DjDirective` offline.
pub fn generate_directive(
    prompt: &str,
    current: &CurrentStationState,
    world: &WorldState,
    memory: &DialMemory,
) -> DjDirective {
    let lower = prompt.trim().to_lowercase();
    let (_, _, static_floor, tape_creep) = world.dsp_modulation();

    let mut channel = select_channel(&lower, current, world, memory);
    let mut bpm = extract_bpm(&lower).unwrap_or(channel.default_bpm);
    let mut key = channel.default_key.to_string();
    let mut energy = channel.base_energy;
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

    // 1. Synesthetic mood prompts (checked before broad emotional words).
    if lower.contains("salty green") {
        channel =
            if lower.contains("techno") || lower.contains("tunnel") || lower.contains("subway") {
                find_channel_by_genre("dub-techno")
            } else {
                find_channel_by_genre("reggae-dub")
            };
        bpm = extract_bpm(&lower).unwrap_or(channel.default_bpm);
        key = channel.default_key.to_string();
        energy = channel.base_energy;
        mutation_rate = 0.44;
        filter_cutoff = 3100.0;
        filter_resonance = 0.36;
        tape_wear = (0.38 + tape_creep * 0.5).clamp(0.0, 0.92);
        delay_mix = 0.68;
        reverb_mix = 0.56;
        transition_bars = 4;
        dj_log = Some(
            "Sea spray and moss on the breakwater relay. Letting deep dub echoes roll through the green mist."
                .to_string(),
        );
    } else if lower.contains("spicy berlin") {
        channel = find_channel_by_genre("berlin-techno");
        bpm = extract_bpm(&lower).unwrap_or(134);
        key = "F minor".to_string();
        energy = 0.86;
        mutation_rate = 0.56;
        filter_cutoff = 5400.0;
        filter_resonance = 0.42;
        delay_mix = 0.36;
        reverb_mix = 0.30;
        transition_bars = 2;
        dj_log = Some(
            "Concrete turbines running hot under Sector 4. Driving sharp Berlin warehouse heat through the bunker."
                .to_string(),
        );
    } else if lower.contains("fresh and nice") {
        channel = if lower.contains("dance") || lower.contains("club") || lower.contains("upbeat") {
            find_channel_by_genre("house")
        } else {
            find_channel_by_genre("bossa-nova")
        };
        bpm = extract_bpm(&lower).unwrap_or(channel.default_bpm);
        key = channel.default_key.to_string();
        energy = channel.base_energy;
        mutation_rate = 0.32;
        filter_cutoff = 8200.0;
        filter_resonance = 0.16;
        radio_static = (static_floor * 0.7).clamp(0.04, 0.45);
        tape_wear = (0.18 + tape_creep * 0.4).clamp(0.0, 0.75);
        delay_mix = 0.24;
        reverb_mix = 0.42;
        transition_bars = 4;
        dj_log = Some(
            "Cool morning breeze off the sunlit veranda. Keeping the signal crisp, bright, and easy on the ears."
                .to_string(),
        );
    } else if lower.contains("velvet rust") {
        channel = find_channel_by_genre("jazz");
        bpm = extract_bpm(&lower).unwrap_or(102);
        key = "G minor".to_string();
        energy = 0.46;
        mutation_rate = 0.38;
        filter_cutoff = 3600.0;
        filter_resonance = 0.20;
        tape_wear = (0.46 + tape_creep * 0.5).clamp(0.0, 0.90);
        delay_mix = 0.28;
        reverb_mix = 0.54;
        transition_bars = 6;
        dj_log = Some(
            "Warm tube glow over rusted iron rafters. Pouring smoky midnight brass into the quiet vault."
                .to_string(),
        );
    } else if lower.contains("foggy pine") {
        channel = find_channel_by_genre("shoegaze");
        bpm = extract_bpm(&lower).unwrap_or(106);
        key = "E major".to_string();
        energy = 0.54;
        mutation_rate = 0.36;
        filter_cutoff = 3400.0;
        filter_resonance = 0.24;
        tape_wear = (0.42 + tape_creep * 0.4).clamp(0.0, 0.88);
        delay_mix = 0.58;
        reverb_mix = 0.80;
        transition_bars = 6;
        dj_log = Some(
            "Wet pine mist wrapping the mountain lookout tower. Washing hazy chords across the treeline."
                .to_string(),
        );
    } else if lower.contains("sweet rainwater") {
        channel = find_channel_by_genre("liquid-dnb");
        bpm = extract_bpm(&lower).unwrap_or(170);
        key = "F major".to_string();
        energy = 0.72;
        mutation_rate = 0.48;
        filter_cutoff = 7200.0;
        filter_resonance = 0.20;
        delay_mix = 0.40;
        reverb_mix = 0.58;
        transition_bars = 4;
        dj_log = Some(
            "Clean rainwater spilling down the roof gutters. Riding smooth, flowing breakbeats above the puddles."
                .to_string(),
        );
    } else if lower.contains("cold copper") {
        channel = find_channel_by_genre("dark-ambient");
        bpm = extract_bpm(&lower).unwrap_or(64);
        key = "C minor".to_string();
        energy = 0.20;
        mutation_rate = 0.28;
        filter_cutoff = 1850.0;
        filter_resonance = 0.22;
        radio_static = (static_floor + 0.22).clamp(0.24, 0.82);
        tape_wear = (0.54 + tape_creep * 0.4).clamp(0.0, 0.92);
        delay_mix = 0.60;
        reverb_mix = 0.84;
        transition_bars = 8;
        muted_roles = vec!["drums".to_string(), "arp".to_string()];
        dj_log = Some(
            "Frost settling on bare copper coils down in the relay shaft. Drifting hollow tones through the dark."
                .to_string(),
        );
    }
    // 2. Emotional survivor prompts.
    else if lower.contains("can't sleep")
        || lower.contains("cant sleep")
        || lower.contains("insomnia")
        || lower.contains("sleep")
        || lower.contains("lonely")
    {
        channel = if lower.contains("rain") || world.weather == Weather::AshRain {
            find_channel_by_genre("lofi-hiphop")
        } else {
            find_channel_by_genre("ambient")
        };
        bpm = channel.default_bpm;
        key = channel.default_key.to_string();
        energy = 0.24;
        mutation_rate = 0.22;
        filter_cutoff = 2100.0;
        filter_resonance = 0.14;
        tape_wear = (0.58 + tape_creep * 0.5).clamp(0.0, 0.92);
        delay_mix = 0.44;
        reverb_mix = 0.74;
        transition_bars = 8;
        if channel.genre == "ambient" {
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
        channel = find_channel_by_genre("drum-and-bass");
        bpm = extract_bpm(&lower).unwrap_or(172);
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
            "Static howling off the roof mast as the squall rolls in. Holding the storm channel through Kp={}.",
            world.solar_kp
        ));
    } else if lower.contains("scaveng")
        || lower.contains("patrol")
        || lower.contains("ruins")
        || lower.contains("bunker")
    {
        channel = find_channel_by_genre("berlin-techno");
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
        channel = if lower.contains("piano") {
            find_channel_by_genre("neo-classical")
        } else if lower.contains("strings") {
            find_channel_by_genre("classical")
        } else {
            find_channel_by_genre("melodic-techno")
        };
        bpm = extract_bpm(&lower).unwrap_or(channel.default_bpm);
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
        channel = find_channel_by_genre("dark-ambient");
        bpm = channel.default_bpm;
        key = channel.default_key.to_string();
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
            "Caught an unregistered beacon drifting off the old piers. Nobody has manned that lighthouse in years."
                .to_string(),
        );
    } else if lower.contains("numbers") || lower.contains("cipher") || lower.contains("void") {
        channel = find_channel_by_genre("drone");
        bpm = channel.default_bpm;
        key = channel.default_key.to_string();
        energy = 0.18;
        mutation_rate = 0.32;
        filter_mode = "band_pass".to_string();
        filter_cutoff = 1400.0;
        filter_resonance = 0.36;
        radio_static = (static_floor + 0.22).clamp(0.28, 0.78);
        tape_wear = 0.52;
        delay_mix = 0.64;
        reverb_mix = 0.72;
        transition_bars = 6;
        muted_roles = vec!["drums".to_string()];
        dj_log = Some(
            "Phantom cipher repeater woke up beneath the floor hum. Counting slow tones through the shortwave hiss."
                .to_string(),
        );
    }

    // 3. Tactical DJ modifiers (composable with emotional, synesthetic, or current channel).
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

    // 4. Apply time-of-day atmospheric coloring.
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

    let final_log = dj_log.unwrap_or_else(|| build_in_world_log(channel, world, &lower));

    DjDirective {
        station_name: channel.callsign.to_string(),
        dj_log: final_log,
        genre: channel.genre.to_string(),
        frequency_mhz: None,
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

fn select_channel(
    lower: &str,
    current: &CurrentStationState,
    world: &WorldState,
    memory: &DialMemory,
) -> &'static BroadcastChannel {
    // 1. AUTO-DJ SHIFT: handle first so we don't accidentally match the source genre string.
    if lower.contains("auto-dj shift") {
        if lower.contains("stay on") || lower.contains("stay locked") {
            return find_channel_by_genre(&current.genre);
        }
        if let Some(after_toward) = lower.split("toward ").nth(1)
            && let Some(target) = match_explicit_genre(after_toward)
        {
            return target;
        }
        let target_energy = match world.time_of_day {
            TimeOfDay::Midnight => 0.42,
            TimeOfDay::Dawn => 0.48,
            TimeOfDay::Dusk => 0.65,
            TimeOfDay::AshDay => 0.74,
        };
        return memory.suggest_next_channel(&current.genre, current.bpm, target_energy);
    }

    // 2. Explicit genre slug or natural alias mentioned in prompt.
    if let Some(ch) = match_explicit_genre(lower) {
        return ch;
    }

    // 3. Mood-tag match across all 28 channels.
    if let Some(ch) = match_by_mood_tags(lower) {
        return ch;
    }

    // 4. Default: stay on current channel.
    find_channel_by_genre(&current.genre)
}

fn match_explicit_genre(text: &str) -> Option<&'static BroadcastChannel> {
    // Check longest slugs first so compound slugs match before shorter substrings.
    let mut ordered: Vec<&'static BroadcastChannel> = BROADCAST_CHANNELS.iter().collect();
    ordered.sort_by_key(|a| std::cmp::Reverse(a.genre.len()));
    for ch in ordered {
        if text.contains(ch.genre) {
            return Some(ch);
        }
    }

    // Natural space-separated & shorthand aliases across the 28 genres.
    let aliases: &[(&str, &str)] = &[
        ("dark ambient", "dark-ambient"),
        ("neo classical", "neo-classical"),
        ("neoclassical", "neo-classical"),
        ("lo-fi", "lofi-hiphop"),
        ("lofi", "lofi-hiphop"),
        ("bossa nova", "bossa-nova"),
        ("bossa", "bossa-nova"),
        ("soul funk", "soul-funk"),
        ("funk", "soul-funk"),
        ("soul", "soul-funk"),
        ("reggae dub", "reggae-dub"),
        ("reggae", "reggae-dub"),
        ("downtempo", "downtempo"),
        ("trip hop", "downtempo"),
        ("afrobeat", "afrobeat"),
        ("afro", "afrobeat"),
        ("berlin techno", "berlin-techno"),
        ("minimal techno", "minimal-techno"),
        ("minimal", "minimal-techno"),
        ("dub techno", "dub-techno"),
        ("melodic techno", "melodic-techno"),
        ("acid house", "acid-house"),
        ("acid", "acid-house"),
        ("deep house", "deep-house"),
        ("house", "house"),
        ("techno", "berlin-techno"),
        ("liquid dnb", "liquid-dnb"),
        ("liquid drum", "liquid-dnb"),
        ("liquid", "liquid-dnb"),
        ("drum and bass", "drum-and-bass"),
        ("drum & bass", "drum-and-bass"),
        ("dnb", "drum-and-bass"),
        ("dubstep", "dubstep"),
        ("trap", "trap"),
        ("vaporwave", "vaporwave"),
        ("vapor", "vaporwave"),
        ("synthwave", "synthwave"),
        ("outrun", "synthwave"),
        ("shoegaze", "shoegaze"),
        ("dream pop", "shoegaze"),
        ("post rock", "post-rock"),
        ("rock", "rock"),
        ("jazz", "jazz"),
        ("classical", "classical"),
        ("chamber", "classical"),
        ("drone", "drone"),
        ("ambient", "ambient"),
    ];
    for &(alias, slug) in aliases {
        if text.contains(alias) {
            return Some(find_channel_by_genre(slug));
        }
    }
    None
}

fn match_by_mood_tags(text: &str) -> Option<&'static BroadcastChannel> {
    let mut best: Option<(&'static BroadcastChannel, usize)> = None;
    for ch in BROADCAST_CHANNELS {
        let hits = ch
            .mood_tags
            .iter()
            .filter(|&&tag| text.contains(tag))
            .count();
        if hits > 0 {
            match best {
                Some((_, best_hits)) if hits <= best_hits => {}
                _ => best = Some((ch, hits)),
            }
        }
    }
    best.map(|(ch, _)| ch)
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

fn build_in_world_log(channel: &BroadcastChannel, world: &WorldState, lower: &str) -> String {
    let weather_line = match world.weather {
        Weather::AshRain => "Ashfall tapping on the shelter tin.",
        Weather::DustWind => "Dry dust rattling the rooftop aerial.",
        Weather::IonosphereStorm => "Upper sky crackling with solar static.",
        Weather::Clear => "Clear cold air over the silent towers.",
    };
    if lower.contains("auto-dj shift") {
        format!(
            "Day {} ({}) — {} Gliding into {}. {}",
            world.day_count, world.time_of_day, weather_line, channel.callsign, channel.persona
        )
        .chars()
        .take(200)
        .collect()
    } else {
        format!(
            "{} Channel locked on {} — {}",
            weather_line, channel.callsign, channel.persona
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
    fn synesthetic_prompts_map_to_expected_genres_cleanly() {
        let world = WorldState::new(1482, 2, 40, Weather::AshRain, 4, 74);
        let current = CurrentStationState::default();
        let mem = DialMemory::default();

        let cases = [
            ("something salty green for the coast", "reggae-dub"),
            ("salty green subway techno", "dub-techno"),
            ("give me spicy berlin energy", "berlin-techno"),
            ("keep it fresh and nice this morning", "bossa-nova"),
            ("fresh and nice upbeat dance", "house"),
            ("velvet rust late night mood", "jazz"),
            ("foggy pine in the hills", "shoegaze"),
            ("sweet rainwater running fast", "liquid-dnb"),
            ("cold copper under the bunker", "dark-ambient"),
        ];

        for (prompt, expected_genre) in cases {
            let dir = generate_directive(prompt, &current, &world, &mem);
            assert_eq!(
                dir.genre, expected_genre,
                "prompt '{prompt}' mapped to '{}' instead of '{expected_genre}'",
                dir.genre
            );
            assert_eq!(dir.frequency_mhz, None);
            assert!(dir.validate().is_ok());
        }
    }

    #[test]
    fn emotional_and_shift_prompts_produce_valid_in_world_directives() {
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
            "ghost foghorn from the harbor",
            "phantom cipher in the void",
        ];

        for prompt in prompts {
            let dir = generate_directive(prompt, &current, &world, &mem);
            let json = serde_json::to_string(&dir).expect("serialize");
            assert!(!json.contains("frequency_mhz"));
            let parsed = DjDirective::parse_and_validate(&json)
                .unwrap_or_else(|e| panic!("prompt '{prompt}' produced invalid directive: {e}"));

            // Ensure in-world dj_log contains no raw DSP jargon or MHz dial references.
            let log_lower = parsed.dj_log.to_lowercase();
            for jargon in [
                "biquad",
                "cutoff",
                "resonance",
                "lfo",
                "oscillator",
                "khz",
                "mhz",
            ] {
                assert!(
                    !log_lower.contains(jargon),
                    "dj_log leaked forbidden jargon '{jargon}': {}",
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
