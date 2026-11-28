#![forbid(unsafe_code)]

//! WASM bindings (`wasm-bindgen`) for NULLFUNK NF-01:
//! combines the pure-safe-Rust `nullfunk-audio-engine` DSP/synth core with the
//! `nullfunk-radio-director` v2 28-genre wasteland station-brain.

use nullfunk_audio_engine::engine::generator::{LiveGenre, station_info_for_genre};
use nullfunk_audio_engine::engine::live::{LiveEngine, set_entropy_seed};
use nullfunk_audio_engine::schema::DjDirective as AudioDjDirective;
use nullfunk_radio_director::build_dj_prompt;
use nullfunk_radio_director::fallback::{CurrentStationState, generate_directive};
use nullfunk_radio_director::memory::DialMemory;
use nullfunk_radio_director::schedule::ShowScheduler;
use nullfunk_radio_director::schema::DjDirective as DirectorDjDirective;
use nullfunk_radio_director::world::WorldState;
use serde::Serialize;
use serde_json::json;
use wasm_bindgen::prelude::*;

#[derive(Debug, Clone, Serialize)]
struct GenreMetadata {
    slug: &'static str,
    name: &'static str,
    frequency_mhz: f32,
    default_key: &'static str,
    default_bpm: u16,
}

fn director_to_audio_directive(d: &DirectorDjDirective) -> AudioDjDirective {
    AudioDjDirective {
        station_name: d.station_name.clone(),
        dj_log: d.dj_log.clone(),
        genre: d.genre.clone(),
        frequency_mhz: d.frequency_mhz,
        bpm: d.bpm,
        key: d.key.clone(),
        energy: d.energy,
        mutation_rate: d.mutation_rate,
        filter_mode: d.filter_mode.clone(),
        filter_cutoff: d.filter_cutoff,
        filter_resonance: d.filter_resonance,
        radio_static: d.radio_static,
        tape_wear: d.tape_wear,
        delay_mix: d.delay_mix,
        reverb_mix: d.reverb_mix,
        transition_bars: d.transition_bars,
        muted_roles: d.muted_roles.clone(),
    }
}

fn audio_to_director_directive(d: &AudioDjDirective) -> DirectorDjDirective {
    DirectorDjDirective {
        station_name: d.station_name.clone(),
        dj_log: d.dj_log.clone(),
        genre: d.genre.clone(),
        frequency_mhz: d.frequency_mhz,
        bpm: d.bpm,
        key: d.key.clone(),
        energy: d.energy,
        mutation_rate: d.mutation_rate,
        filter_mode: d.filter_mode.clone(),
        filter_cutoff: d.filter_cutoff,
        filter_resonance: d.filter_resonance,
        radio_static: d.radio_static,
        tape_wear: d.tape_wear,
        delay_mix: d.delay_mix,
        reverb_mix: d.reverb_mix,
        transition_bars: d.transition_bars,
        muted_roles: d.muted_roles.clone(),
    }
}

fn to_json_string<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|e| json!({ "error": e.to_string() }).to_string())
}

#[wasm_bindgen]
pub struct NullfunkWasm {
    engine: LiveEngine,
    world: WorldState,
    scheduler: ShowScheduler,
    memory: DialMemory,
}

impl NullfunkWasm {
    fn current_station_state(&self) -> CurrentStationState {
        if let Ok(snap) = self.engine.snapshot() {
            CurrentStationState {
                genre: snap.radio.current_genre.as_str().to_string(),
                bpm: snap.transport.bpm.round().clamp(55.0, 180.0) as u16,
                key: snap.radio.current_key,
                energy: snap.radio.energy,
            }
        } else {
            CurrentStationState::default()
        }
    }

    fn snapshot_summary(&self) -> String {
        let current = self.current_station_state();
        format!(
            "{} | {} BPM | {} | energy={:.2}",
            current.genre, current.bpm, current.key, current.energy
        )
    }

    pub fn load_sf2_inner(&self, bytes: &[u8]) -> Result<(), String> {
        self.engine
            .load_sf2_bytes(bytes)
            .map_err(|e| e.to_string())
    }

    pub fn load_wav_inner(&self, name: &str, bytes: &[u8]) -> Result<String, String> {
        let info = self
            .engine
            .load_wav_bytes(name, bytes)
            .map_err(|e| e.to_string())?;
        Ok(to_json_string(&info))
    }

    pub fn apply_directive_inner(&mut self, json: &str) -> Result<String, String> {
        let parsed = AudioDjDirective::parse_and_validate(json)
            .map_err(|e| format!("invalid DjDirective: {e}"))?
            .clamped();
        let snap = self
            .engine
            .apply_dj_directive(&parsed)
            .map_err(|e| format!("apply failed: {e}"))?;
        let dir_copy = audio_to_director_directive(&parsed);
        self.memory.record(&dir_copy, &self.world.summary_tag());
        Ok(to_json_string(&snap))
    }

    pub fn set_genre_inner(&self, genre: &str) -> Result<String, String> {
        let snap = self.engine.set_genre(genre).map_err(|e| e.to_string())?;
        Ok(to_json_string(&snap))
    }
}

#[wasm_bindgen]
impl NullfunkWasm {
    #[wasm_bindgen(constructor)]
    pub fn new(sample_rate: u32, seed: f64) -> Self {
        let seed_u64 = if seed.is_finite() {
            seed.to_bits()
        } else {
            0x4E46_3031_5741_534D
        };
        set_entropy_seed(seed_u64);
        let sr = sample_rate.clamp(22_050, 96_000);
        let engine = LiveEngine::start_with_sample_rate(sr);
        let _ = engine.set_playing(false);
        Self {
            engine,
            world: WorldState::default(),
            scheduler: ShowScheduler::default(),
            memory: DialMemory::default(),
        }
    }

    pub fn set_playing(&self, playing: bool) {
        let _ = self.engine.set_playing(playing);
    }

    /// Zero-allocation hot path: fills interleaved stereo PCM (`[L0, R0, L1, R1, ...]`).
    pub fn render_stereo(&self, out: &mut [f32]) {
        self.engine.render_stereo_buffer(out);
    }

    pub fn load_sf2(&self, bytes: &[u8]) -> Result<(), JsValue> {
        self.load_sf2_inner(bytes)
            .map_err(|e| JsValue::from_str(&e))
    }

    pub fn load_wav(&self, name: &str, bytes: &[u8]) -> Result<String, JsValue> {
        self.load_wav_inner(name, bytes)
            .map_err(|e| JsValue::from_str(&e))
    }

    pub fn apply_directive(&mut self, json: &str) -> Result<String, JsValue> {
        self.apply_directive_inner(json)
            .map_err(|e| JsValue::from_str(&e))
    }

    /// Generate a deterministic offline directive via `nullfunk-radio-director`, apply it to the
    /// live audio engine, sync wasteland atmospheric macros, and return JSON `{ directive, snapshot, world }`.
    pub fn direct_offline(&mut self, prompt: &str) -> String {
        let current = self.current_station_state();
        let directive = generate_directive(prompt, &current, &self.world, &self.memory);
        let audio_dir = director_to_audio_directive(&directive);
        let snapshot = self.engine.apply_dj_directive(&audio_dir).ok();

        let (rain, night, static_floor, tape_creep) = self.world.dsp_modulation();
        let _ = self.engine.set_overlays(Some(rain), None, Some(night));
        let eff_static = directive.radio_static.max(static_floor).clamp(0.0, 1.0);
        let eff_tape = (directive.tape_wear + tape_creep * 0.35).clamp(0.0, 1.0);
        let _ = self.engine.set_endless_params(
            Some(true),
            Some(directive.energy),
            Some(directive.mutation_rate),
            Some(eff_static),
            Some(eff_tape),
        );

        self.memory.record(&directive, &self.world.summary_tag());
        let final_snapshot = self.engine.radio_snapshot().ok().or(snapshot);
        json!({
            "directive": directive,
            "snapshot": final_snapshot,
            "world": self.world,
        })
        .to_string()
    }

    /// Build the canonical v2 `(system, user)` prompt pair for WebLLM / local SLM inference.
    pub fn build_llm_prompt(&self, prompt: &str) -> String {
        let summary = self.snapshot_summary();
        let (system, user) = build_dj_prompt(&self.world, &summary, prompt);
        json!({
            "system": system,
            "user": user,
        })
        .to_string()
    }

    pub fn tune(&self, freq_mhz: f32) -> String {
        match self.engine.tune_frequency(freq_mhz) {
            Ok(snap) => to_json_string(&snap),
            Err(e) => json!({ "error": e.to_string() }).to_string(),
        }
    }

    pub fn set_genre(&self, genre: &str) -> Result<String, JsValue> {
        self.set_genre_inner(genre)
            .map_err(|e| JsValue::from_str(&e))
    }

    pub fn set_macro(&self, name: &str, value: f32) {
        let _ = self.engine.set_macro(name, value);
    }

    pub fn get_snapshot(&self) -> String {
        match self.engine.radio_snapshot() {
            Ok(snap) => to_json_string(&snap),
            Err(e) => json!({ "error": e.to_string() }).to_string(),
        }
    }

    pub fn get_world_state(&self) -> String {
        json!({
            "world": self.world,
            "show_phase": self.scheduler.current_phase,
            "bars_in_phase": self.scheduler.bars_in_phase,
            "total_bars": self.scheduler.total_bars,
            "summary_tag": self.world.summary_tag(),
        })
        .to_string()
    }

    /// Advance the wasteland simulation clock by `minutes` (in 40-minute world ticks, minimum 1 tick
    /// when `minutes > 0`) and apply subtle atmospheric modulation to the live engine.
    pub fn tick_world(&mut self, minutes: u32) -> String {
        if minutes > 0 {
            let ticks = minutes.div_ceil(40).max(1);
            for _ in 0..ticks {
                self.world.advance_tick();
            }
            let _ = self.scheduler.advance_bars(ticks.saturating_mul(4));
            let (rain, night, static_floor, tape_creep) = self.world.dsp_modulation();
            let _ = self.engine.set_overlays(Some(rain), None, Some(night));
            let _ = self.engine.set_endless_params(
                None,
                None,
                None,
                Some(static_floor),
                Some(tape_creep),
            );
        }
        self.get_world_state()
    }

    /// Return JSON array of all 28 canonical genre metadata objects:
    /// `{ slug, name, frequency_mhz, default_key, default_bpm }`.
    pub fn list_genres(&self) -> String {
        let genres: Vec<GenreMetadata> = LiveGenre::ALL
            .iter()
            .map(|&g| {
                let info = station_info_for_genre(g);
                GenreMetadata {
                    slug: g.as_str(),
                    name: g.display_name(),
                    frequency_mhz: info.frequency_mhz,
                    default_key: info.default_key,
                    default_bpm: g.default_bpm(),
                }
            })
            .collect();
        to_json_string(&genres)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_offline_applies_and_returns_directive_snapshot_world() {
        let mut wasm = NullfunkWasm::new(44_100, 12345.0);
        let out = wasm.direct_offline("give me spicy berlin energy");
        let parsed: serde_json::Value = serde_json::from_str(&out).expect("valid JSON");
        assert_eq!(parsed["directive"]["genre"], "berlin-techno");
        assert!(parsed["snapshot"]["station_name"].is_string());
        assert!(parsed["world"]["day_count"].as_u64().unwrap() >= 1482);
    }

    #[test]
    fn render_stereo_produces_non_silent_finite_pcm() {
        let mut wasm = NullfunkWasm::new(44_100, 99.0);
        wasm.direct_offline("spicy berlin");
        wasm.set_playing(true);
        let mut buf = vec![0.0_f32; 4096];
        wasm.render_stereo(&mut buf);
        assert!(buf.iter().all(|s| s.is_finite()));
        assert!(
            buf.iter().any(|s| s.abs() > 1e-5),
            "expected non-silent PCM buffer"
        );
    }

    #[test]
    fn apply_directive_validates_and_updates_engine() {
        let mut wasm = NullfunkWasm::new(44_100, 42.0);
        let raw = r#"{
            "station_name": "NF-01 // VERDIGRIS RELAY",
            "dj_log": "Ash rain tapping on the relay roof tonight.",
            "genre": "dub-techno",
            "bpm": 122,
            "key": "C minor",
            "energy": 0.65,
            "mutation_rate": 0.40,
            "filter_mode": "low_pass",
            "filter_cutoff": 2600.0,
            "filter_resonance": 0.35,
            "radio_static": 0.16,
            "tape_wear": 0.28,
            "delay_mix": 0.55,
            "reverb_mix": 0.50,
            "transition_bars": 2,
            "muted_roles": []
        }"#;
        let snap_json = wasm.apply_directive_inner(raw).expect("valid directive");
        assert!(snap_json.contains("VERDIGRIS RELAY"));
        assert!(wasm.apply_directive_inner("not json").is_err());
    }

    #[test]
    fn set_genre_and_list_genres_cover_all_28_genres() {
        let wasm = NullfunkWasm::new(44_100, 7.0);
        let list_json = wasm.list_genres();
        let list: Vec<serde_json::Value> = serde_json::from_str(&list_json).expect("valid array");
        assert_eq!(list.len(), 28);
        assert!(list[0]["slug"].is_string());
        assert!(list[0]["frequency_mhz"].is_number());
        assert!(list[0]["default_bpm"].is_number());

        let snap = wasm.set_genre_inner("shoegaze").expect("valid genre");
        assert!(snap.contains("shoegaze"));
        assert!(wasm.set_genre_inner("not-a-genre").is_err());
    }

    #[test]
    fn build_llm_prompt_returns_system_and_user_prompts() {
        let wasm = NullfunkWasm::new(44_100, 11.0);
        let json_str = wasm.build_llm_prompt("foggy pine in the hills");
        let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("valid JSON");
        let sys = parsed["system"].as_str().expect("system string");
        let usr = parsed["user"].as_str().expect("user string");
        assert!(sys.contains("NULLFUNK NF-01"));
        assert!(usr.contains("foggy pine in the hills"));
        assert!(usr.contains("weather="));
    }
}
