//! Android JNI bridge for the NULLFUNK NF-01 Rust audio engine (`labs/audio-engine`).

use jni::JNIEnv;
use jni::objects::{JClass, JFloatArray, JString};
use jni::sys::{jboolean, jfloat, jint, jstring};
use std::sync::OnceLock;
use techno_oligarchs::engine::live::LiveEngine;
use techno_oligarchs::schema::DjDirective;

static ENGINE: OnceLock<LiveEngine> = OnceLock::new();

fn engine(sample_rate: u32) -> &'static LiveEngine {
    ENGINE.get_or_init(|| {
        let eng = LiveEngine::start_with_sample_rate(sample_rate.clamp(22_050, 96_000));
        let _ = eng.set_playing(false);
        eng
    })
}

fn ok_json<T: serde::Serialize>(val: &T) -> String {
    serde_json::to_string(val).unwrap_or_else(|e| format!(r#"{{"error":"{e}"}}"#))
}

fn err_json(msg: &str) -> String {
    serde_json::json!({ "error": msg }).to_string()
}

pub fn apply_directive_str(raw: &str) -> String {
    let eng = engine(44_100);
    let parsed = match DjDirective::parse_and_validate(raw) {
        Ok(d) => d,
        Err(e) => return err_json(&format!("invalid DjDirective: {e}")),
    };
    match eng.apply_dj_directive(&parsed) {
        Ok(snap) => ok_json(&snap),
        Err(e) => err_json(&format!("apply failed: {e}")),
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_technooligarchs_nullfunk_AudioBridge_nativeInit(
    _env: JNIEnv,
    _class: JClass,
    sample_rate: jint,
) {
    let sr = if sample_rate > 0 { sample_rate as u32 } else { 44_100 };
    let _ = engine(sr);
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
        Err(e) => return env.new_string(err_json(&e.to_string())).unwrap().into_raw(),
    };
    let res = apply_directive_str(&input);
    env.new_string(res).unwrap().into_raw()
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
    env.new_string(res).unwrap().into_raw()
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
    let v = value.clamp(0.0, 1.0);
    let eng = engine(44_100);
    if let Ok(mut guard) = eng.state.lock() {
        match key.as_str() {
            "energy" => guard.energy = v,
            "radio_static" => guard.radio_static = v,
            "tape_wear" => guard.tape_wear = v,
            "rain" => guard.ambience = v,
            "reverb" => guard.master_fx.reverb_mix = v,
            "delay" => guard.master_fx.delay_mix = v,
            "cutoff" => guard.master_fx.filter_cutoff = 120.0 * (150.0_f32).powf(v),
            _ => {}
        }
    }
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
        assert!(pcm.iter().any(|s| s.abs() > 1e-5), "audio buffer was silent");
    }
}
