//! JSON-to-MCP Translator (`translator.rs`).
//!
//! Converts a validated `(DjDirective, WorldState)` pair into a deterministic sequence
//! of MCP tool calls (`apply_dj_directive`, `set_radio_macros`, and optional `swap_instrument`)
//! to steer `labs/audio-engine` cleanly over stdio JSON-RPC 2.0.

use crate::schedule::find_channel_by_genre;
use crate::schema::DjDirective;
use crate::world::WorldState;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct McpToolCall {
    pub tool: String,
    pub arguments: Value,
}

/// Known acoustic relic instruments supported by `labs/audio-engine`'s `swap_instrument` tool.
const ACOUSTIC_INSTRUMENT_KEYWORDS: &[(&str, &str, &str)] = &[
    ("upright-piano", "chords", "upright-piano"),
    ("piano", "chords", "upright-piano"),
    ("fm-rhodes", "chords", "fm-rhodes"),
    ("rhodes", "chords", "fm-rhodes"),
    ("concert-harp", "arp", "concert-harp"),
    ("harp", "arp", "concert-harp"),
    ("kenya-kalimba", "arp", "kenya-kalimba"),
    ("kalimba", "arp", "kenya-kalimba"),
    ("tenor-sax", "lead", "tenor-sax"),
    ("sax", "lead", "tenor-sax"),
    ("pipe-organ", "pad", "pipe-organ-pad"),
    ("organ", "pad", "pipe-organ-pad"),
    ("wine-glasses", "pad", "wine-glasses"),
    ("baroque-flute", "lead", "baroque-flute"),
    ("flute", "lead", "baroque-flute"),
    ("marimba", "arp", "marimba"),
    ("hand-chimes", "arp", "hand-chimes"),
    ("chimes", "arp", "hand-chimes"),
    ("glockenspiel", "arp", "glockenspiel"),
];

/// Detect if the survivor prompt or the active broadcast channel requests an acoustic instrument.
pub fn detect_acoustic_instrument_swap(
    directive: &DjDirective,
    user_prompt: Option<&str>,
) -> Option<(&'static str, &'static str)> {
    if let Some(prompt) = user_prompt {
        let lower = prompt.to_lowercase();
        for &(keyword, role, instrument) in ACOUSTIC_INSTRUMENT_KEYWORDS {
            if lower.contains(keyword) {
                return Some((role, instrument));
            }
        }
    }
    let channel = find_channel_by_genre(&directive.genre);
    channel.signature_instrument
}

/// Translate `(DjDirective, WorldState)` into an ordered, deterministic list of MCP tool calls:
/// 1. `apply_dj_directive` — full validated & clamped 16-field v2 `DjDirective` payload.
/// 2. `set_radio_macros` — blends wasteland `WorldState` (`rain`, `night`, ionosphere `radio_static`,
///    battery-sag `tape_wear`, `energy`, `mutation_rate`, `endless_mode: true`).
/// 3. Optional `swap_instrument` — when the prompt or broadcast channel requests an acoustic instrument.
pub fn translate_directive(
    directive: &DjDirective,
    world: &WorldState,
    user_prompt: Option<&str>,
) -> Vec<McpToolCall> {
    let safe_directive = directive.clone().clamped();
    let (rain_level, night_level, static_floor, tape_creep) = world.dsp_modulation();

    let effective_static = safe_directive
        .radio_static
        .max(static_floor)
        .clamp(0.0, 1.0);
    let effective_tape_wear = (safe_directive.tape_wear + tape_creep * 0.35).clamp(0.0, 1.0);

    let mut calls = Vec::with_capacity(3);

    calls.push(McpToolCall {
        tool: "apply_dj_directive".to_string(),
        arguments: json!({
            "directive": safe_directive
        }),
    });

    calls.push(McpToolCall {
        tool: "set_radio_macros".to_string(),
        arguments: json!({
            "rain": round3(rain_level),
            "night": round3(night_level),
            "radio_static": round3(effective_static),
            "tape_wear": round3(effective_tape_wear),
            "energy": round3(safe_directive.energy),
            "mutation_rate": round3(safe_directive.mutation_rate),
            "endless_mode": true
        }),
    });

    if let Some((role, instrument)) = detect_acoustic_instrument_swap(&safe_directive, user_prompt)
    {
        calls.push(McpToolCall {
            tool: "swap_instrument".to_string(),
            arguments: json!({
                "role": role,
                "instrument": instrument
            }),
        });
    }

    calls
}

fn round3(v: f32) -> f32 {
    (v * 1000.0).round() / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fallback::{CurrentStationState, generate_directive};
    use crate::memory::DialMemory;
    use crate::world::Weather;

    #[test]
    fn translates_directive_into_apply_and_macros_payloads() {
        let world = WorldState::new(1482, 2, 40, Weather::IonosphereStorm, 8, 40);
        let current = CurrentStationState::default();
        let mem = DialMemory::default();
        let directive = generate_directive("scavenging in the ruins", &current, &world, &mem);

        let calls = translate_directive(&directive, &world, Some("scavenging in the ruins"));
        assert!(calls.len() >= 2);
        assert_eq!(calls[0].tool, "apply_dj_directive");
        assert_eq!(calls[1].tool, "set_radio_macros");

        // Verify apply_dj_directive payload deserializes back into a valid v2 DjDirective.
        let roundtrip: DjDirective = serde_json::from_value(
            calls[0]
                .arguments
                .get("directive")
                .cloned()
                .expect("directive field"),
        )
        .expect("valid DjDirective JSON");
        assert!(roundtrip.validate().is_ok());
        assert_eq!(roundtrip.frequency_mhz, None);

        // Verify set_radio_macros syncs rain, night, and elevated ionosphere radio_static.
        let macros = &calls[1].arguments;
        assert!(macros["rain"].as_f64().unwrap() > 0.0);
        assert!(macros["night"].as_f64().unwrap() > 0.5);
        assert!(macros["radio_static"].as_f64().unwrap() >= 0.5);
        assert_eq!(macros["endless_mode"].as_bool(), Some(true));
    }

    #[test]
    fn emits_swap_instrument_when_acoustic_instrument_requested() {
        let world = WorldState::default();
        let current = CurrentStationState::default();
        let mem = DialMemory::default();
        let directive = generate_directive(
            "warm baroque flute over bunker techno",
            &current,
            &world,
            &mem,
        );

        let calls = translate_directive(
            &directive,
            &world,
            Some("warm baroque flute over bunker techno"),
        );
        assert_eq!(calls.len(), 3);
        assert_eq!(calls[2].tool, "swap_instrument");
        assert_eq!(calls[2].arguments["role"].as_str(), Some("lead"));
        assert_eq!(
            calls[2].arguments["instrument"].as_str(),
            Some("baroque-flute")
        );
    }
}
