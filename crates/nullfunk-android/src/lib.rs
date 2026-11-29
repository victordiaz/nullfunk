//! Android JNI bridge for NULLFUNK NF-01 (`nullfunk-audio-engine` + `nullfunk-radio-director`).

use jni::JNIEnv;
use jni::objects::{JByteArray, JClass, JFloatArray, JString};
use jni::sys::{jboolean, jfloat, jint, jstring};
use nullfunk_audio_engine::engine::live::LiveEngine;
use nullfunk_audio_engine::schema::DjDirective as AudioDjDirective;
use nullfunk_radio_director::build_dj_prompt;
use nullfunk_radio_director::fallback::{CurrentStationState, generate_directive};
use nullfunk_radio_director::memory::DialMemory;
use nullfunk_radio_director::schedule::ShowScheduler;
use nullfunk_radio_director::schema::DjDirective as DirectorDjDirective;
use nullfunk_radio_director::world::WorldState;
use serde_json::json;
use std::sync::{Mutex, OnceLock};

#[derive(Default)]
struct DirectorBrain {
    world: WorldState,
    _scheduler: ShowScheduler,
    memory: DialMemory,
}

/// Wrapper around a headless `LiveEngine` (created via `start_with_sample_rate`, so any
/// desktop `cpal::Stream` field enabled by Cargo workspace feature unification is always `None`).
struct HeadlessEngine(LiveEngine);

// SAFETY: `LiveEngine::start_with_sample_rate` never initializes a `cpal::Stream` (`_stream` is
// always `None`), and all remaining fields (`Arc<Mutex<SessionState>>` and `bool`) are `Send + Sync`.
unsafe impl Send for HeadlessEngine {}
unsafe impl Sync for HeadlessEngine {}

static ENGINE: OnceLock<HeadlessEngine> = OnceLock::new();
static DIRECTOR: OnceLock<Mutex<DirectorBrain>> = OnceLock::new();

fn engine(sample_rate: u32) -> &'static LiveEngine {
    &ENGINE
        .get_or_init(|| {
            let eng = LiveEngine::start_with_sample_rate(sample_rate.clamp(22_050, 96_000));
            let _ = eng.set_playing(false);
            HeadlessEngine(eng)
        })
        .0
}

fn director() -> &'static Mutex<DirectorBrain> {
    DIRECTOR.get_or_init(|| Mutex::new(DirectorBrain::default()))
}

fn ok_json<T: serde::Serialize>(val: &T) -> String {
    serde_json::to_string(val).unwrap_or_else(|e| format!(r#"{{"error":"{e}"}}"#))
}

fn err_json(msg: &str) -> String {
    json!({ "error": msg }).to_string()
}

fn to_jstring(env: &JNIEnv, s: &str) -> jstring {
    env.new_string(s)
        .map(|js| js.into_raw())
        .unwrap_or(std::ptr::null_mut())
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

fn current_station_state(eng: &LiveEngine) -> CurrentStationState {
    if let Ok(snap) = eng.snapshot() {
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

pub fn apply_directive_str(raw: &str) -> String {
    let eng = engine(44_100);
    let parsed = match AudioDjDirective::parse_and_validate(raw) {
        Ok(d) => d.clamped(),
        Err(e) => return err_json(&format!("invalid DjDirective: {e}")),
    };
    match eng.apply_dj_directive(&parsed) {
        Ok(snap) => {
            if let Ok(mut brain) = director().lock() {
                let tag = brain.world.summary_tag();
                brain
                    .memory
                    .record(&audio_to_director_directive(&parsed), &tag);
            }
            ok_json(&snap)
        }
        Err(e) => err_json(&format!("apply failed: {e}")),
    }
}

pub fn direct_offline_str(prompt: &str) -> String {
    let eng = engine(44_100);
    let current = current_station_state(eng);
    let Ok(mut brain) = director().lock() else {
        return err_json("director state mutex poisoned");
    };
    let directive = generate_directive(prompt, &current, &brain.world, &brain.memory);
    let audio_dir = director_to_audio_directive(&directive);
    let snapshot = eng.apply_dj_directive(&audio_dir).ok();

    let (rain, night, static_floor, tape_creep) = brain.world.dsp_modulation();
    let _ = eng.set_overlays(Some(rain), None, Some(night));
    let eff_static = directive.radio_static.max(static_floor).clamp(0.0, 1.0);
    let eff_tape = (directive.tape_wear + tape_creep * 0.35).clamp(0.0, 1.0);
    let _ = eng.set_endless_params(
        Some(true),
        Some(directive.energy),
        Some(directive.mutation_rate),
        Some(eff_static),
        Some(eff_tape),
    );

    let tag = brain.world.summary_tag();
    brain.memory.record(&directive, &tag);
    let final_snapshot = eng.radio_snapshot().ok().or(snapshot);
    json!({
        "directive": directive,
        "snapshot": final_snapshot,
        "world": brain.world,
    })
    .to_string()
}

pub fn build_prompt_str(prompt: &str) -> String {
    let eng = engine(44_100);
    let current = current_station_state(eng);
    let summary = format!(
        "{} | {} BPM | {} | energy={:.2}",
        current.genre, current.bpm, current.key, current.energy
    );
    let Ok(brain) = director().lock() else {
        return err_json("director state mutex poisoned");
    };
    let (system, user) = build_dj_prompt(&brain.world, &summary, prompt);
    json!({
        "system": system,
        "user": user,
    })
    .to_string()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_technooligarchs_nullfunk_AudioBridge_nativeInit(
    _env: JNIEnv,
    _class: JClass,
    sample_rate: jint,
) {
    let sr = if sample_rate > 0 {
        sample_rate as u32
    } else {
        44_100
    };
    let _ = engine(sr);
    let _ = director();
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_technooligarchs_nullfunk_AudioBridge_nativeSetPlaying(
    _env: JNIEnv,
    _class: JClass,
    playing: jboolean,
) {
    let _ = engine(44_100).set_playing(playing != 0);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_technooligarchs_nullfunk_AudioBridge_nativeRenderPcm(
    env: JNIEnv,
    _class: JClass,
    out: JFloatArray,
) {
    let len = match env.get_array_length(&out) {
        Ok(n) if n > 0 => n as usize,
        _ => return,
    };
    let mut buf = vec![0.0_f32; len];
    engine(44_100).render_stereo_buffer(&mut buf);
    let _ = env.set_float_array_region(&out, 0, &buf);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_technooligarchs_nullfunk_AudioBridge_nativeApplyDirective(
    mut env: JNIEnv,
    _class: JClass,
    json_str: JString,
) -> jstring {
    let input: String = match env.get_string(&json_str) {
        Ok(s) => s.into(),
        Err(e) => return to_jstring(&env, &err_json(&e.to_string())),
    };
    let res = apply_directive_str(&input);
    to_jstring(&env, &res)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_technooligarchs_nullfunk_AudioBridge_nativeGetSnapshot(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    let res = match engine(44_100).radio_snapshot() {
        Ok(snap) => ok_json(&snap),
        Err(e) => err_json(&e.to_string()),
    };
    to_jstring(&env, &res)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_technooligarchs_nullfunk_AudioBridge_nativeSetMacro(
    mut env: JNIEnv,
    _class: JClass,
    name: JString,
    value: jfloat,
) {
    let key: String = match env.get_string(&name) {
        Ok(s) => s.into(),
        Err(_) => return,
    };
    let _ = engine(44_100).set_macro(&key, value);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_technooligarchs_nullfunk_AudioBridge_nativeDirectOffline(
    mut env: JNIEnv,
    _class: JClass,
    prompt: JString,
) -> jstring {
    let input: String = match env.get_string(&prompt) {
        Ok(s) => s.into(),
        Err(e) => return to_jstring(&env, &err_json(&e.to_string())),
    };
    let res = direct_offline_str(&input);
    to_jstring(&env, &res)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_technooligarchs_nullfunk_AudioBridge_nativeBuildPrompt(
    mut env: JNIEnv,
    _class: JClass,
    prompt: JString,
) -> jstring {
    let input: String = match env.get_string(&prompt) {
        Ok(s) => s.into(),
        Err(e) => return to_jstring(&env, &err_json(&e.to_string())),
    };
    let res = build_prompt_str(&input);
    to_jstring(&env, &res)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_technooligarchs_nullfunk_AudioBridge_nativeSetGenre(
    mut env: JNIEnv,
    _class: JClass,
    genre: JString,
) -> jstring {
    let input: String = match env.get_string(&genre) {
        Ok(s) => s.into(),
        Err(e) => return to_jstring(&env, &err_json(&e.to_string())),
    };
    let res = match engine(44_100).set_genre(&input) {
        Ok(snap) => ok_json(&snap),
        Err(e) => err_json(&e.to_string()),
    };
    to_jstring(&env, &res)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_technooligarchs_nullfunk_AudioBridge_nativeTune(
    env: JNIEnv,
    _class: JClass,
    freq_mhz: jfloat,
) -> jstring {
    let res = match engine(44_100).tune_frequency(freq_mhz) {
        Ok(snap) => ok_json(&snap),
        Err(e) => err_json(&e.to_string()),
    };
    to_jstring(&env, &res)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_technooligarchs_nullfunk_AudioBridge_nativeLoadSf2(
    env: JNIEnv,
    _class: JClass,
    bytes: JByteArray,
) -> jstring {
    let data = match env.convert_byte_array(&bytes) {
        Ok(b) => b,
        Err(e) => return to_jstring(&env, &err_json(&e.to_string())),
    };
    let res = match engine(44_100).load_sf2_bytes(&data) {
        Ok(()) => json!({ "ok": true }).to_string(),
        Err(e) => err_json(&e.to_string()),
    };
    to_jstring(&env, &res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_directive_and_renders_audio() {
        let json = r#"{
            "station_name":"NF-01 // VERDIGRIS RELAY",
            "dj_log":"Ash rain tastes like sea salt tonight.",
            "genre":"berlin-techno",
            "frequency_mhz":94.2,
            "bpm":128,
            "key":"F# minor",
            "energy":0.75,
            "mutation_rate":0.42,
            "filter_mode":"low_pass",
            "filter_cutoff":2800.0,
            "filter_resonance":0.38,
            "radio_static":0.2,
            "tape_wear":0.3,
            "delay_mix":0.4,
            "reverb_mix":0.4,
            "transition_bars":2,
            "muted_roles":[]
        }"#;
        let out = apply_directive_str(json);
        assert!(out.contains("VERDIGRIS RELAY"), "got: {out}");
        let eng = engine(44_100);
        eng.set_playing(true).unwrap();
        let mut pcm = vec![0.0_f32; 2048];
        eng.render_stereo_buffer(&mut pcm);
        assert!(pcm.iter().all(|s| s.is_finite()));
        assert!(
            pcm.iter().any(|s| s.abs() > 1e-5),
            "audio buffer was silent"
        );
    }

    #[test]
    fn direct_offline_and_build_prompt_work() {
        let out = direct_offline_str("velvet rust late night mood");
        let parsed: serde_json::Value = serde_json::from_str(&out).expect("valid JSON");
        assert_eq!(parsed["directive"]["genre"], "jazz");

        let prompt_out = build_prompt_str("foggy pine");
        let prompt_val: serde_json::Value = serde_json::from_str(&prompt_out).expect("valid JSON");
        assert!(
            prompt_val["system"]
                .as_str()
                .unwrap()
                .contains("NULLFUNK NF-01")
        );
        assert!(prompt_val["user"].as_str().unwrap().contains("foggy pine"));
    }

    #[test]
    fn applies_compact_v3_directive() {
        let compact = r#"{"s":"NF-01 // ASH-RAIN","l":"Ash falls on the roof.","g":"ambient","b":64,"k":"D dorian","e":0.24,"m":0.32,"fm":"lp","fc":1400,"fr":0.18,"rs":0.35,"tw":0.48,"dm":0.45,"rm":0.76,"tb":6,"mr":["drums"]}"#;
        let out = apply_directive_str(compact);
        assert!(out.contains("ASH-RAIN"), "got: {out}");
        assert!(!out.contains("\"error\""), "got error: {out}");
    }
}
