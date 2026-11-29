//! Real-time Ableton Live-inspired audio engine:
//! - Low-latency zero-allocation stereo audio callback via `cpal`
//! - PolyBLEP anti-aliased oscillators + per-voice resonant 2-pole filter envelopes
//! - Real studio CC0 WAV drum kits (TR-909, TR-808, LinnDrum, Cassette Lo-Fi) + pitched sampler
//! - Automatic kick-triggered sidechain ducking for club glue
//! - Per-track resonant SVF filter + tempo-synced ping-pong dub delay + stereo Schroeder reverb
//! - Bar-quantized or immediate Ableton-style clip launcher

#[cfg(feature = "desktop")]
use anyhow::{Context, Result, anyhow, bail};
#[cfg(not(feature = "desktop"))]
use anyhow::{Result, anyhow, bail};
#[cfg(feature = "desktop")]
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
#[cfg(not(target_arch = "wasm32"))]
use std::time::{SystemTime, UNIX_EPOCH};

static ENTROPY_COUNTER: AtomicU64 = AtomicU64::new(1);
#[allow(dead_code)]
static WASM_SEED: AtomicU64 = AtomicU64::new(0x4E46_3031_5741_534D);

/// Seed the runtime entropy mixer (essential on `wasm32` where `SystemTime::now()` and
/// `std::process::id()` are unavailable).
#[allow(dead_code)]
pub fn set_entropy_seed(seed: u64) {
    WASM_SEED.store(seed ^ 0x9E37_79B9_7F4A_7C15, Ordering::Relaxed);
}

/// Mix wall-clock nanoseconds + process id + monotonic counter (or `WASM_SEED` on `wasm32`)
/// so every launch starts with fresh musical entropy (chords, motifs, groove).
fn runtime_entropy_seed() -> u64 {
    let seq = ENTROPY_COUNTER.fetch_add(1, Ordering::Relaxed);
    #[cfg(target_arch = "wasm32")]
    let mut z = WASM_SEED.load(Ordering::Relaxed) ^ seq.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    #[cfg(not(target_arch = "wasm32"))]
    let mut z = {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x4E46_3031);
        let pid = u64::from(std::process::id());
        nanos ^ pid.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ seq.wrapping_mul(0xBF58_476D_1CE4_E5B9)
    };
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

use super::generator::{
    LiveGenre, TrackRole, evolve_track_clip_with_meter, frequency_for_genre,
    generate_chord_progression, generate_genre_session, generate_role_clip, is_eastern_mode,
    microtonal_cents_for_pitch, station_for_frequency, station_info_for_genre,
};
use super::sampler::{SampleBank, SampleData, SampleInfo};
use super::sf2::Sf2Engine;
use super::synth::{SAMPLE_RATE, midi_to_hz};
use super::va_dsp::{
    HarmonicExciter, JP8000_DETUNE_OFFSETS, JP8000_PAN_L, MasterStereoImager, StereoAcousticStage,
    StereoBiquad, StereoLadderFilter, StereoOnePoleHp, analog_tri, blep_pulse, blep_saw, fast_tanh,
    hermite4, tr808_metallic,
};
use crate::schema::{DjDirective, Instrument, MusicPattern, NoteEvent, Track};

const MAX_VOICES: usize = 64;
const MAX_TRACKS_LIVE: usize = 16;
const MAX_DELAY_SAMPLES: usize = 48_000 * 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SynthPatch {
    Drums,
    AcidBass,
    SuperSaw,
    WarmPad,
    TapePad,
    ElectricPiano,
    LoFiKeys,
    FmBell,
    GlassPluck,
    AcousticPluck,
    SubDrone,
    Sampler {
        sample_name: String,
        #[serde(default = "default_true")]
        pitched: bool,
        #[serde(default = "default_root_pitch")]
        root_pitch: u8,
    },
    /// Pure-safe-Rust multi-sampled General MIDI SoundFont2 instrument (`rustysynth`).
    SoundFont {
        program: u8,
        #[serde(default)]
        bank: u8,
    },
}

fn default_true() -> bool {
    true
}

fn default_root_pitch() -> u8 {
    60
}

impl SynthPatch {
    pub fn from_instrument(inst: Instrument) -> Self {
        match inst {
            Instrument::Drums => SynthPatch::Drums,
            Instrument::Bass => SynthPatch::AcidBass,
            Instrument::Chords => SynthPatch::ElectricPiano,
            Instrument::Lead | Instrument::Arp => SynthPatch::SuperSaw,
            Instrument::Pad => SynthPatch::WarmPad,
        }
    }

    pub fn to_instrument(&self) -> Instrument {
        match self {
            SynthPatch::Drums => Instrument::Drums,
            SynthPatch::AcidBass | SynthPatch::SubDrone => Instrument::Bass,
            SynthPatch::ElectricPiano | SynthPatch::LoFiKeys => Instrument::Chords,
            SynthPatch::WarmPad | SynthPatch::TapePad => Instrument::Pad,
            SynthPatch::SuperSaw
            | SynthPatch::FmBell
            | SynthPatch::GlassPluck
            | SynthPatch::AcousticPluck => Instrument::Lead,
            SynthPatch::Sampler { pitched, .. } => {
                if *pitched {
                    Instrument::Lead
                } else {
                    Instrument::Drums
                }
            }
            SynthPatch::SoundFont { program, .. } => match program {
                32..=39 => Instrument::Bass,
                0..=7 => Instrument::Chords,
                48..=51 | 88..=95 => Instrument::Pad,
                _ => Instrument::Lead,
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Clip {
    pub id: String,
    pub name: String,
    pub bars: u8,
    pub steps_per_bar: u8,
    pub notes: Vec<NoteEvent>,
}

impl Clip {
    pub fn total_steps(&self) -> u16 {
        u16::from(self.bars.max(1)) * u16::from(self.steps_per_bar.max(4))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LaunchQuantize {
    Bar,
    Immediate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterMode {
    #[default]
    LowPass,
    HighPass,
    BandPass,
    Notch,
}

impl FilterMode {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "highpass" | "hp" | "hpf" => Self::HighPass,
            "bandpass" | "bp" | "bpf" => Self::BandPass,
            "notch" | "br" => Self::Notch,
            _ => Self::LowPass,
        }
    }

    #[cfg_attr(not(feature = "gui"), allow(dead_code))]
    pub fn label(self) -> &'static str {
        match self {
            Self::LowPass => "LP",
            Self::HighPass => "HP",
            Self::BandPass => "BP",
            Self::Notch => "Notch",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DelayDivision {
    Quarter,
    #[default]
    DottedEighth,
    Eighth,
    Sixteenth,
}

impl DelayDivision {
    pub fn parse(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "1/4" | "quarter" => Self::Quarter,
            "1/8" | "eighth" => Self::Eighth,
            "1/16" | "sixteenth" => Self::Sixteenth,
            _ => Self::DottedEighth,
        }
    }

    pub fn beat_multiplier(self) -> f32 {
        match self {
            Self::Quarter => 1.0,
            Self::DottedEighth => 0.75,
            Self::Eighth => 0.5,
            Self::Sixteenth => 0.25,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterFx {
    pub volume: f32,
    pub drive: f32,
    pub filter_mode: FilterMode,
    pub filter_cutoff: f32,
    pub filter_resonance: f32,
    pub delay_mix: f32,
    pub delay_feedback: f32,
    pub delay_division: DelayDivision,
    pub reverb_mix: f32,
    pub reverb_decay: f32,
}

impl Default for MasterFx {
    fn default() -> Self {
        Self {
            volume: 0.95,
            drive: 0.02,
            filter_mode: FilterMode::LowPass,
            filter_cutoff: 18_000.0,
            filter_resonance: 0.08,
            delay_mix: 0.26,
            delay_feedback: 0.30,
            delay_division: DelayDivision::DottedEighth,
            reverb_mix: 0.22,
            reverb_decay: 0.72,
        }
    }
}

/// Unconditionally stable stereo Zero-Delay Feedback (TPT / Cytomic) State Variable Filter.
/// Eliminates the high-cutoff instability and harsh clipping artifacts of naive Chamberlin SVFs.
#[derive(Debug, Clone, Default)]
struct StereoSvf {
    ic1_l: f32,
    ic2_l: f32,
    ic1_r: f32,
    ic2_r: f32,
}

#[inline]
fn flush_denormal(x: f32) -> f32 {
    if x.abs() < 1e-18 { 0.0 } else { x }
}

impl StereoSvf {
    #[inline]
    fn process_mode(
        &mut self,
        in_l: f32,
        in_r: f32,
        mode: FilterMode,
        cutoff_hz: f32,
        resonance: f32,
        sr: f32,
    ) -> (f32, f32) {
        let clamped_hz = cutoff_hz.clamp(30.0, (sr * 0.45).min(18_500.0));
        let g = (PI * clamped_hz / sr).tan();
        let k = (2.0 - 1.90 * resonance.clamp(0.0, 0.92)).max(0.10);
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;

        // Left channel (nonlinear analog SVF: soft-saturated bandpass feedback gives warm Oberheim/Juno resonance)
        let v3_l = in_l - self.ic2_l;
        let v1_l = a1 * self.ic1_l + a2 * v3_l;
        let v1_sat_l = fast_tanh(v1_l * 0.85) * 1.176;
        let v2_l = self.ic2_l + a2 * self.ic1_l + a3 * v3_l;
        self.ic1_l = flush_denormal((2.0 * v1_sat_l - self.ic1_l).clamp(-4.0, 4.0));
        self.ic2_l = flush_denormal((2.0 * v2_l - self.ic2_l).clamp(-4.0, 4.0));

        // Right channel
        let v3_r = in_r - self.ic2_r;
        let v1_r = a1 * self.ic1_r + a2 * v3_r;
        let v1_sat_r = fast_tanh(v1_r * 0.85) * 1.176;
        let v2_r = self.ic2_r + a2 * self.ic1_r + a3 * v3_r;
        self.ic1_r = flush_denormal((2.0 * v1_sat_r - self.ic1_r).clamp(-4.0, 4.0));
        self.ic2_r = flush_denormal((2.0 * v2_r - self.ic2_r).clamp(-4.0, 4.0));

        match mode {
            FilterMode::LowPass => (v2_l, v2_r),
            FilterMode::HighPass => (in_l - k * v1_l - v2_l, in_r - k * v1_r - v2_r),
            FilterMode::BandPass => (v1_l, v1_r),
            FilterMode::Notch => (in_l - k * v1_l, in_r - k * v1_r),
        }
    }

    #[inline]
    fn process(
        &mut self,
        in_l: f32,
        in_r: f32,
        cutoff_hz: f32,
        resonance: f32,
        sr: f32,
    ) -> (f32, f32) {
        self.process_mode(in_l, in_r, FilterMode::LowPass, cutoff_hz, resonance, sr)
    }
}

/// Authentic Roland Juno-106 inspired BBD stereo chorus:
/// - 180° inverted L/R triangle LFO (0.55 Hz) over classic 1.8–4.8 ms BBD delay sweep
/// - 120 Hz wet HPF keeps low-end bass tight and non-phasey
/// - 7.5 kHz BBD anti-aliasing LPF + soft analog warmth
#[derive(Debug, Clone)]
struct TrackChorus {
    buf_l: [f32; 512],
    buf_r: [f32; 512],
    idx: usize,
    lfo_phase: f32,
    hp_l: f32,
    hp_r: f32,
    bbd_lp_l: f32,
    bbd_lp_r: f32,
}

impl Default for TrackChorus {
    fn default() -> Self {
        Self::with_phase(0.0)
    }
}

impl TrackChorus {
    fn with_phase(lfo_phase: f32) -> Self {
        Self {
            buf_l: [0.0; 512],
            buf_r: [0.0; 512],
            idx: 0,
            lfo_phase: lfo_phase.fract().abs(),
            hp_l: 0.0,
            hp_r: 0.0,
            bbd_lp_l: 0.0,
            bbd_lp_r: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, in_l: f32, in_r: f32, mix: f32, sr: f32) -> (f32, f32) {
        // 120 Hz HPF on chorus input so sub-bass stays centered & phase-coherent
        let hp_alpha = (1.0 - (-TAU * 120.0 / sr).exp()).clamp(0.001, 0.5);
        self.hp_l = flush_denormal(self.hp_l + hp_alpha * (in_l - self.hp_l));
        self.hp_r = flush_denormal(self.hp_r + hp_alpha * (in_r - self.hp_r));
        self.buf_l[self.idx] = in_l - self.hp_l;
        self.buf_r[self.idx] = in_r - self.hp_r;

        if mix <= 0.005 {
            self.idx = (self.idx + 1) & 511;
            return (in_l, in_r);
        }

        // Classic Juno-106 triangle LFO (0.55 Hz), inverted 180° between L and R
        self.lfo_phase = (self.lfo_phase + 0.55 / sr).fract();
        let tri = 4.0 * (self.lfo_phase - 0.5).abs() - 1.0; // [-1, 1]
        let center_samples = (0.0033 * sr).clamp(48.0, 260.0);
        let depth_samples = (0.0015 * sr).clamp(16.0, 120.0);
        let mod_l = center_samples + depth_samples * tri;
        let mod_r = center_samples - depth_samples * tri;

        let dl_int = (mod_l.floor() as usize).clamp(2, 508);
        let dl_frac = mod_l - mod_l.floor();
        let raw_l = hermite4(
            self.buf_l[(self.idx + 512 - (dl_int - 1)) & 511],
            self.buf_l[(self.idx + 512 - dl_int) & 511],
            self.buf_l[(self.idx + 512 - (dl_int + 1)) & 511],
            self.buf_l[(self.idx + 512 - (dl_int + 2)) & 511],
            dl_frac,
        );

        let dr_int = (mod_r.floor() as usize).clamp(2, 508);
        let dr_frac = mod_r - mod_r.floor();
        let raw_r = hermite4(
            self.buf_r[(self.idx + 512 - (dr_int - 1)) & 511],
            self.buf_r[(self.idx + 512 - dr_int) & 511],
            self.buf_r[(self.idx + 512 - (dr_int + 1)) & 511],
            self.buf_r[(self.idx + 512 - (dr_int + 2)) & 511],
            dr_frac,
        );

        self.idx = (self.idx + 1) & 511;

        // 10.5 kHz BBD anti-aliasing LPF + subtle analog warmth
        let lp_alpha = (1.0 - (-TAU * 10_500.0 / sr).exp()).clamp(0.10, 0.96);
        self.bbd_lp_l = flush_denormal(self.bbd_lp_l + lp_alpha * (raw_l - self.bbd_lp_l));
        self.bbd_lp_r = flush_denormal(self.bbd_lp_r + lp_alpha * (raw_r - self.bbd_lp_r));
        let wet_l = fast_tanh(self.bbd_lp_l * 1.12);
        let wet_r = fast_tanh(self.bbd_lp_r * 1.12);

        let m = mix.clamp(0.0, 1.0);
        let dry = 1.0 - m * 0.24;
        (in_l * dry + wet_l * m * 0.62, in_r * dry + wet_r * m * 0.62)
    }
}

#[derive(Debug, Clone)]
pub struct LiveTrack {
    pub uid: u64,
    pub id: String,
    pub name: String,
    pub role: TrackRole,
    pub channel: u8,
    pub patch: SynthPatch,
    pub volume: f32,
    pub pan: f32,
    pub mute: bool,
    pub solo: bool,
    pub filter_mode: FilterMode,
    pub filter_cutoff: f32,
    pub filter_resonance: f32,
    pub lfo_rate_hz: f32,
    pub lfo_depth: f32,
    pub drive: f32,
    pub bitcrush: f32,
    pub chorus: f32,
    pub delay_send: f32,
    pub reverb_send: f32,
    pub sidechain_amount: f32,
    pub drum_kit: HashMap<u8, String>,
    pub clips: HashMap<String, Clip>,
    pub active_clip: Option<String>,
    pub queued_clip: Option<Option<String>>,
    filter: StereoSvf,
    track_hp: StereoOnePoleHp,
    chorus_dsp: TrackChorus,
    lfo_phase: f32,
    crush_counter: u32,
    crush_hold: (f32, f32),
    /// Smoothly crossfaded autonomous overlay gain (`0.0..=1.0`) driven by `overlay_density`.
    auto_layer_target: f32,
    auto_layer_gain: f32,
    /// Click-free exponential per-track mute/solo ramp (~5 ms).
    #[allow(dead_code)]
    mute_gain: f32,
}

impl LiveTrack {
    pub fn new_for_style(
        id: String,
        name: String,
        channel: u8,
        patch: SynthPatch,
        style: &str,
    ) -> Self {
        let mut drum_kit = HashMap::new();
        if matches!(patch, SynthPatch::Drums) {
            let s = style.to_lowercase();
            // Universal organic percussion additions from CC0 bank
            drum_kit.insert(43, "conga-low".to_string());
            drum_kit.insert(45, "conga-high".to_string());
            drum_kit.insert(49, "cymbal-909".to_string());
            drum_kit.insert(50, "clave-808".to_string());

            if s.contains("lofi")
                || s.contains("lo-fi")
                || s.contains("jazz")
                || s.contains("ambient")
                || s.contains("drone")
                || s.contains("classic")
                || s.contains("bossa")
                || s.contains("reggae")
                || s.contains("downtempo")
                || s.contains("afro")
            {
                drum_kit.insert(35, "cajon-bass".to_string());
                drum_kit.insert(36, "kick-lofi".to_string());
                drum_kit.insert(37, "cajon-tap".to_string());
                drum_kit.insert(38, "snare-lofi".to_string());
                drum_kit.insert(39, "snap-808".to_string());
                drum_kit.insert(40, "cajon-tap".to_string());
                drum_kit.insert(42, "hat-lofi".to_string());
                drum_kit.insert(44, "real-shaker".to_string());
                drum_kit.insert(46, "hat-open".to_string());
                drum_kit.insert(51, "ride-909".to_string());
            } else if s.contains("synth")
                || s.contains("wave")
                || s.contains("vapor")
                || s.contains("rock")
                || s.contains("gaze")
                || s.contains("soul")
                || s.contains("funk")
            {
                drum_kit.insert(35, "kick-linn".to_string());
                drum_kit.insert(36, "kick-linn".to_string());
                drum_kit.insert(37, "rimshot".to_string());
                drum_kit.insert(38, "snare-linn".to_string());
                drum_kit.insert(39, "clap-909".to_string());
                drum_kit.insert(40, "snare-linn".to_string());
                drum_kit.insert(42, "hat-closed".to_string());
                drum_kit.insert(44, "maraca-808".to_string());
                drum_kit.insert(46, "hat-open".to_string());
                drum_kit.insert(51, "ride-909".to_string());
            } else if s.contains("dnb")
                || s.contains("drum")
                || s.contains("liquid")
                || s.contains("dubstep")
                || s.contains("trap")
            {
                if s.contains("dnb") || s.contains("drum") || s.contains("liquid") {
                    // Tight punchy 909 kick for 172 BPM breakbeats so the Reese bass owns the sub
                    drum_kit.insert(35, "kick-909".to_string());
                    drum_kit.insert(36, "kick-909-punch".to_string());
                } else {
                    drum_kit.insert(35, "sub-kick-long".to_string());
                    drum_kit.insert(36, "kick-808".to_string());
                }
                drum_kit.insert(37, "rim-505".to_string());
                if s.contains("trap") {
                    drum_kit.insert(38, "snare-808".to_string());
                    drum_kit.insert(40, "snare-909".to_string());
                } else {
                    drum_kit.insert(38, "snare-909".to_string());
                    drum_kit.insert(40, "snare-808".to_string());
                }
                drum_kit.insert(39, "clap-808".to_string());
                drum_kit.insert(42, "hat-closed".to_string());
                drum_kit.insert(44, "maraca-808".to_string());
                drum_kit.insert(46, "hat-open".to_string());
                drum_kit.insert(51, "ride-909".to_string());
            } else {
                // Classic Berlin Techno / Acid / House / Dub TR-909 kit
                drum_kit.insert(35, "kick-909".to_string());
                drum_kit.insert(36, "kick-909-punch".to_string());
                drum_kit.insert(37, "rim-505".to_string());
                drum_kit.insert(38, "snare-909".to_string());
                drum_kit.insert(39, "clap-909".to_string());
                drum_kit.insert(40, "snare-909".to_string());
                drum_kit.insert(42, "hat-closed".to_string());
                drum_kit.insert(44, "shaker-dust".to_string());
                drum_kit.insert(46, "hat-open".to_string());
                drum_kit.insert(51, "ride-909".to_string());
            }
        }

        let sc_mult = if LiveGenre::parse(style).uses_club_sidechain() {
            1.0
        } else {
            0.0
        };
        let (volume, cutoff, reso, delay_send, reverb_send, sidechain) = match &patch {
            SynthPatch::Drums => (0.94, 17_500.0, 0.05, 0.02, 0.05, 0.0),
            SynthPatch::AcidBass => (0.66, 7_800.0, 0.24, 0.0, 0.0, 0.34 * sc_mult),
            SynthPatch::SubDrone => (0.54, 4_400.0, 0.12, 0.0, 0.0, 0.28 * sc_mult),
            SynthPatch::SuperSaw => (0.70, 13_500.0, 0.14, 0.26, 0.30, 0.28 * sc_mult),
            SynthPatch::WarmPad => (0.68, 7_200.0, 0.10, 0.26, 0.46, 0.40 * sc_mult),
            SynthPatch::TapePad => (0.76, 7_600.0, 0.10, 0.28, 0.50, 0.36 * sc_mult),
            SynthPatch::ElectricPiano => (0.86, 12_500.0, 0.06, 0.22, 0.30, 0.20 * sc_mult),
            SynthPatch::LoFiKeys => (0.86, 8_600.0, 0.08, 0.24, 0.34, 0.16 * sc_mult),
            SynthPatch::FmBell => (0.76, 14_000.0, 0.08, 0.32, 0.36, 0.14 * sc_mult),
            SynthPatch::GlassPluck => (0.78, 12_500.0, 0.08, 0.34, 0.40, 0.14 * sc_mult),
            SynthPatch::AcousticPluck => (0.88, 12_500.0, 0.06, 0.30, 0.38, 0.12 * sc_mult),
            SynthPatch::Sampler { .. } => (0.92, 13_500.0, 0.08, 0.24, 0.36, 0.22 * sc_mult),
            SynthPatch::SoundFont { program, .. } => match program {
                32..=39 => (0.86, 4_800.0, 0.06, 0.04, 0.10, 0.18 * sc_mult),
                0..=7 => (0.90, 12_000.0, 0.06, 0.22, 0.36, 0.14 * sc_mult),
                _ => (0.86, 13_000.0, 0.06, 0.24, 0.40, 0.14 * sc_mult),
            },
        };

        let (drive, chorus) = match &patch {
            SynthPatch::AcidBass => (0.09, 0.0),
            SynthPatch::SubDrone => (0.04, 0.14),
            SynthPatch::WarmPad | SynthPatch::SuperSaw => (0.02, 0.38),
            SynthPatch::TapePad => (0.04, 0.48),
            SynthPatch::ElectricPiano | SynthPatch::LoFiKeys => (0.04, 0.34),
            SynthPatch::GlassPluck | SynthPatch::AcousticPluck => (0.0, 0.28),
            SynthPatch::Sampler { .. } => (0.02, 0.30),
            _ => (0.0, 0.0),
        };

        let inferred_role = {
            let low = name.to_lowercase();
            if matches!(patch, SynthPatch::Drums) || low.contains("drum") {
                TrackRole::Drums
            } else if matches!(patch, SynthPatch::AcidBass)
                || low.contains("bass")
                || low.contains("sub")
                || low.contains("drone")
            {
                TrackRole::Bass
            } else if low.contains("stab") || low.contains("echo") {
                TrackRole::DubStab
            } else if low.contains("arp") || low.contains("alberti") {
                TrackRole::Arp
            } else if matches!(patch, SynthPatch::WarmPad) || low.contains("pad") {
                TrackRole::Pad
            } else if matches!(patch, SynthPatch::ElectricPiano)
                || low.contains("chord")
                || low.contains("rhodes")
                || low.contains("comp")
            {
                TrackRole::Chords
            } else {
                TrackRole::Lead
            }
        };

        // Deterministic per-track initial chorus LFO phase so tracks don't sweep in lockstep
        let mut phase_hash = 0x811C_9DC5u32;
        for &b in id.as_bytes().iter().chain(name.as_bytes()) {
            phase_hash ^= u32::from(b);
            phase_hash = phase_hash.wrapping_mul(16_777_619);
        }
        let init_chorus_phase = (phase_hash as f32 / u32::MAX as f32).fract();

        Self {
            uid: 0,
            id,
            name,
            role: inferred_role,
            channel: channel.min(15),
            patch,
            volume,
            pan: 0.0,
            mute: false,
            solo: false,
            filter_mode: FilterMode::LowPass,
            filter_cutoff: cutoff,
            filter_resonance: reso,
            lfo_rate_hz: 0.0,
            lfo_depth: 0.0,
            drive,
            bitcrush: 0.0,
            chorus,
            delay_send,
            reverb_send,
            sidechain_amount: sidechain,
            drum_kit,
            clips: HashMap::new(),
            active_clip: None,
            queued_clip: None,
            filter: StereoSvf::default(),
            track_hp: StereoOnePoleHp::default(),
            chorus_dsp: TrackChorus::with_phase(init_chorus_phase),
            lfo_phase: 0.0,
            crush_counter: 0,
            crush_hold: (0.0, 0.0),
            auto_layer_target: 1.0,
            auto_layer_gain: 1.0,
            mute_gain: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackSummary {
    pub id: String,
    pub name: String,
    pub channel: u8,
    pub patch: SynthPatch,
    pub volume: f32,
    pub pan: f32,
    pub mute: bool,
    pub solo: bool,
    pub filter_mode: FilterMode,
    pub filter_cutoff: f32,
    pub filter_resonance: f32,
    pub lfo_rate_hz: f32,
    pub lfo_depth: f32,
    pub drive: f32,
    pub bitcrush: f32,
    pub chorus: f32,
    pub delay_send: f32,
    pub reverb_send: f32,
    pub sidechain_amount: f32,
    pub active_clip: Option<String>,
    pub queued_clip: Option<Option<String>>,
    pub clips: Vec<ClipSummary>,
    pub drum_kit: HashMap<u8, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipSummary {
    pub id: String,
    pub name: String,
    pub bars: u8,
    pub steps_per_bar: u8,
    pub note_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransportState {
    pub playing: bool,
    pub bpm: f32,
    pub swing: f32,
    pub bars: u8,
    pub steps_per_bar: u8,
    pub current_step: u16,
    pub current_bar: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RadioSnapshot {
    pub endless_mode: bool,
    pub frequency_mhz: f32,
    pub station_name: String,
    pub signal_strength: f32,
    pub dj_log: String,
    pub current_genre: LiveGenre,
    pub current_key: String,
    pub energy: f32,
    pub mutation_rate: f32,
    pub radio_static: f32,
    pub tape_wear: f32,
    pub bar_counter: u64,
    pub morph_bars_remaining: u8,
    pub ambience: f32,
    pub vinyl_overlay: f32,
    pub night_overlay: f32,
    pub overlay_density: f32,
    pub active_overlay_count: usize,
    pub mood_macro: f32,
    pub space_macro: f32,
    pub section_name: String,
    pub meter_l: f32,
    pub meter_r: f32,
    pub scope_wave: Vec<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSnapshot {
    pub title: String,
    pub style: String,
    pub key: String,
    pub sample_rate: u32,
    pub audio_active: bool,
    pub active_voices: usize,
    pub transport: TransportState,
    pub master_fx: MasterFx,
    pub radio: RadioSnapshot,
    pub tracks: Vec<TrackSummary>,
    pub samples: Vec<SampleInfo>,
}

#[derive(Debug, Clone)]
enum VoiceKind {
    Synth(SynthPatch),
    Sample {
        data: Arc<SampleData>,
        pos: f64,
        rate_ratio: f64,
        attack_sec: f32,
        release_dur: f32,
        warm_lp_hz: f32,
        loop_range: Option<(f64, f64)>,
        loop_xfade: f64,
        drift_depth: f64,
    },
}

#[derive(Debug, Clone)]
struct Voice {
    track_idx: usize,
    track_uid: u64,
    pitch: u8,
    velocity: f32,
    kind: VoiceKind,
    phases: [f32; 7],
    voice_filter: StereoSvf,
    ladder: StereoLadderFilter,
    voice_hp: StereoOnePoleHp,
    dispersion: f32,
    age_sec: f32,
    start_delay_sec: f32,
    detune_ratio: f32,
    current_freq: f32,
    target_freq: f32,
    glide_rate: f32,
    bend_semitones: f32,
    bend_decay_rate: f32,
    vibrato_rate_hz: f32,
    vibrato_depth_cents: f32,
    vibrato_delay_sec: f32,
    accent: f32,
    gate_sec: Option<f32>,
    released: bool,
    release_sec: f32,
    fast_release_dur: Option<f32>,
    noise_seed: u32,
}

impl Voice {
    #[inline]
    fn is_done(&self) -> bool {
        if let Some(fd) = self.fast_release_dur {
            return self.release_sec >= fd;
        }
        match &self.kind {
            VoiceKind::Sample {
                data,
                pos,
                release_dur,
                loop_range,
                ..
            } => {
                ((loop_range.is_none() || self.released) && *pos >= data.len_frames() as f64)
                    || (self.released && self.release_sec > *release_dur)
            }
            VoiceKind::Synth(SynthPatch::Drums) => self.age_sec > 0.55,
            VoiceKind::Synth(SynthPatch::WarmPad | SynthPatch::TapePad | SynthPatch::SubDrone) => {
                self.released && self.release_sec > 0.85
            }
            VoiceKind::Synth(SynthPatch::GlassPluck | SynthPatch::LoFiKeys) => {
                self.released && self.release_sec > 0.42
            }
            VoiceKind::Synth(_) => self.released && self.release_sec > 0.22,
        }
    }

    #[inline]
    fn render_sample(&mut self, sr: f32) -> (f32, f32) {
        let dt = 1.0 / sr;
        // Sample-accurate micro-timing humanization & chord strumming
        if self.start_delay_sec > 0.0 {
            self.start_delay_sec -= dt;
            return (0.0, 0.0);
        }
        if let Some(gate) = self.gate_sec
            && !self.released
            && self.age_sec >= gate
        {
            self.released = true;
        }
        if self.released {
            self.release_sec += dt;
        }
        let fast_fade = if let Some(fd) = self.fast_release_dur {
            let r = (1.0 - self.release_sec / fd.max(1e-4)).clamp(0.0, 1.0);
            r * r
        } else {
            1.0
        };
        let t = self.age_sec;
        self.age_sec += dt;

        // Smooth monophonic pitch glide (used by legato AcidBass)
        if self.glide_rate > 0.0 {
            self.current_freq += self.glide_rate * (self.target_freq - self.current_freq);
        }
        // Expressive pitch-bend scoop/slide envelope (decays smoothly toward 0 semitones)
        if self.bend_semitones.abs() > 1e-4 {
            self.bend_semitones *= self.bend_decay_rate;
        } else {
            self.bend_semitones = 0.0;
        }
        // Gentle delayed vibrato on sustained expressive leads / Eastern modes
        let vib_semitones = if self.vibrato_depth_cents > 0.1 && t > self.vibrato_delay_sec {
            let ramp = ((t - self.vibrato_delay_sec) / 0.25).clamp(0.0, 1.0);
            let lfo = (TAU * self.vibrato_rate_hz * (t - self.vibrato_delay_sec)).sin();
            (lfo * self.vibrato_depth_cents * ramp) / 100.0
        } else {
            0.0
        };
        let total_mod_st = (self.bend_semitones + vib_semitones).clamp(-12.0, 12.0);
        let pitch_mod_mul = if total_mod_st.abs() > 1e-4 {
            2.0_f32.powf(total_mod_st / 12.0)
        } else {
            1.0
        };

        let base_freq = (if self.current_freq > 10.0 {
            self.current_freq
        } else {
            midi_to_hz(self.pitch) * self.detune_ratio
        }) * pitch_mod_mul;
        let vel = self.velocity;
        let drift_phase_off = (self.noise_seed & 255) as f32 * 0.0245;
        let (out_l, out_r) = match &mut self.kind {
            VoiceKind::Sample {
                data,
                pos,
                rate_ratio,
                attack_sec,
                release_dur,
                warm_lp_hz,
                loop_range,
                loop_xfade,
                drift_depth,
            } => {
                let sample = if let Some((ls, le)) = *loop_range {
                    if !self.released {
                        if *pos >= le {
                            *pos = ls + *loop_xfade + (*pos - le);
                        }
                        data.sample_at_looped(*pos, ls, le, *loop_xfade)
                            .unwrap_or((0.0, 0.0))
                    } else {
                        data.sample_at(*pos).unwrap_or((0.0, 0.0))
                    }
                } else {
                    data.sample_at(*pos).unwrap_or((0.0, 0.0))
                };
                let drift_mul = if *drift_depth > 0.0 {
                    1.0 + *drift_depth * f64::from((TAU * 0.37 * t + drift_phase_off).sin())
                } else {
                    1.0
                };
                *pos += *rate_ratio * drift_mul * f64::from(pitch_mod_mul);
                let vel_atk = *attack_sec * (1.35 - 0.45 * vel);
                let atk_env = if vel_atk > 0.0005 {
                    let p = (t / vel_atk).clamp(0.0, 1.0);
                    1.0 - (1.0 - p) * (1.0 - p)
                } else {
                    1.0
                };
                let rel_env = if self.released {
                    let r = (1.0 - self.release_sec / release_dur.max(0.012)).max(0.0);
                    r * r
                } else {
                    1.0
                };
                let (sl, sr_s) = if *warm_lp_hz < 16_500.0 {
                    self.voice_filter
                        .process(sample.0, sample.1, *warm_lp_hz, 0.08, sr)
                } else {
                    sample
                };
                let gain = vel * atk_env * rel_env;
                let (gl, gr) = (sl * gain, sr_s * gain);
                // Authentic 3D studio stereo drum-kit panning on one-shot drum samples
                if *attack_sec == 0.0 && loop_range.is_none() {
                    let drum_pan: f32 = match self.pitch {
                        35 | 36 | 38 | 40 => 0.0,
                        37 | 39 => 0.12,
                        42 => -0.28,
                        46 => -0.22,
                        44 => 0.34,
                        51 => 0.30,
                        43 => -0.35,
                        45 => 0.35,
                        _ => 0.0,
                    };
                    if drum_pan.abs() > 0.001 {
                        let ang = (drum_pan + 1.0) * 0.5 * FRAC_PI_2;
                        (gl * ang.cos() * 1.414, gr * ang.sin() * 1.414)
                    } else {
                        (gl, gr)
                    }
                } else {
                    (gl, gr)
                }
            }
            VoiceKind::Synth(patch) => match patch {
                SynthPatch::Drums => {
                    let s = render_drum_voice(
                        self.pitch,
                        t,
                        sr,
                        &mut self.phases[0],
                        &mut self.noise_seed,
                    ) * vel;
                    (s, s)
                }
                SynthPatch::AcidBass => {
                    // Authentic Moog / TB-303 Acid Bass:
                    // PolyBLEP saw + PWM square blend + sub-octave sine -> 24 dB/oct Nonlinear ZDF
                    // Transistor Ladder Filter with key-tracking, TB-303 accent & legato pitch glide
                    let acc = self.accent;
                    let disp = self.dispersion;
                    let env = live_adsr(
                        t,
                        self.released,
                        self.release_sec,
                        0.002,
                        0.15 * disp,
                        0.52,
                        0.075,
                    );
                    let drift = 1.0 + (TAU * 0.29 * t + drift_phase_off).sin() * 0.0014;
                    let freq = base_freq * drift;
                    let f_dt = freq / sr;
                    let sub_dt = (freq * 0.5) / sr;
                    self.phases[0] = (self.phases[0] + f_dt).fract();
                    self.phases[1] = (self.phases[1] + sub_dt).fract();

                    let saw = blep_saw(self.phases[0], f_dt);
                    let sq = blep_pulse(self.phases[0], 0.44 + 0.08 * acc, f_dt);
                    let sub = (TAU * self.phases[1]).sin();
                    let raw = 0.56 * saw + 0.22 * sq + 0.42 * sub;

                    // Key-tracked 24 dB/oct ladder VCF with punchy exponential decay + 303 accent
                    let filt_env = (-t * (9.5 - acc * 2.8) / disp).exp();
                    let key_track = (freq * 1.65).clamp(75.0, 1_100.0);
                    let cutoff =
                        ((key_track + filt_env * (1_500.0 + vel * 3_200.0 + acc * 3_400.0)) * disp)
                            .clamp(100.0, 11_800.0);
                    let reso = (0.44 + acc * 0.36).clamp(0.18, 0.84);
                    let drive = 1.65 + acc * 0.85;
                    let (fl, _) = self.ladder.process(raw, raw, cutoff, reso, drive, sr);
                    let warm =
                        fast_tanh(fl * (1.28 + acc * 0.28)) * env * vel * (0.64 + acc * 0.14);
                    (warm, warm)
                }
                SynthPatch::SuperSaw => {
                    // Authentic Roland JP-8000 7-oscillator non-linear SuperSaw (Szabo offsets):
                    // parabolic center/side balance + wide stereo spread + subtle +1 oct air shimmer
                    let disp = self.dispersion;
                    let atk = 0.006 * (1.45 - 0.55 * vel);
                    let env = live_adsr(
                        t,
                        self.released,
                        self.release_sec,
                        atk,
                        0.16 * disp,
                        0.68,
                        0.20,
                    );
                    let drift = 1.0 + (TAU * 0.34 * t + drift_phase_off).sin() * 0.0018;
                    let freq = base_freq * drift;
                    let detune_depth = 0.088 + 0.052 * vel;
                    let mut sum_l = 0.0f32;
                    let mut sum_r = 0.0f32;
                    for i in 0..7 {
                        let ratio = 1.0 + JP8000_DETUNE_OFFSETS[i] * detune_depth;
                        let inc = (freq * ratio) / sr;
                        self.phases[i] = (self.phases[i] + inc).fract();
                        let s = blep_saw(self.phases[i], inc);
                        // Parabolic mix curve: center oscillator holds warm core, 6 sides bloom wide
                        let weight = if i == 3 { 0.38 } else { 0.24 };
                        sum_l += s * weight * JP8000_PAN_L[i];
                        sum_r += s * weight * (1.0 - JP8000_PAN_L[i]);
                    }
                    // Subtle +1 octave upper-harmonic sparkle for synthwave/trance air
                    let oct_inc = (freq * 2.0) / sr;
                    let oct_s = blep_saw((self.phases[3] * 2.0).fract(), oct_inc) * 0.13;
                    sum_l += oct_s * 0.55;
                    sum_r += oct_s * 0.45;

                    // Szabo key-tracked HPF below fundamental cleans sub-fundamental aliasing & mud
                    let (hp_l, hp_r) = self.voice_hp.process(sum_l, sum_r, freq * 0.90, sr);

                    let filt_env = (-t * 4.5 / disp).exp();
                    let key_base = (freq * 3.2).clamp(480.0, 4_200.0);
                    let cutoff = ((key_base + vel * 1_400.0 + filt_env * (5_200.0 * vel)) * disp)
                        .clamp(420.0, 15_500.0);
                    let (fl, fr) = self.voice_filter.process(hp_l, hp_r, cutoff, 0.20, sr);
                    (
                        fast_tanh(fl * 1.15) * env * vel * 0.58,
                        fast_tanh(fr * 1.15) * env * vel * 0.58,
                    )
                }
                SynthPatch::WarmPad => {
                    // Authentic Juno-106 / Prophet-5 Analog Pad:
                    // LFO-modulated PWM pulse + detuned PolyBLEP saw + sub-octave pulse + analog air
                    // through a key-tracked 24 dB/oct Nonlinear Ladder Filter with slow VCF swell
                    let disp = self.dispersion;
                    let atk = 0.16 * (1.40 - 0.50 * vel) * disp;
                    let env = live_adsr(t, self.released, self.release_sec, atk, 0.42, 0.76, 0.82);
                    let pwm_lfo = (TAU * 0.42 * t + drift_phase_off).sin();
                    let drift = (TAU * 0.27 * t + drift_phase_off * 1.3).sin() * 0.0028;
                    let inc1 = (base_freq * (0.9965 + drift)) / sr;
                    let inc2 = (base_freq * (1.0035 - drift)) / sr;
                    let inc_sub = (base_freq * 0.5) / sr;
                    self.phases[0] = (self.phases[0] + inc1).fract();
                    self.phases[1] = (self.phases[1] + inc2).fract();
                    self.phases[2] = (self.phases[2] + inc_sub).fract();

                    let pw_l = 0.50 + 0.28 * pwm_lfo;
                    let pw_r = 0.50 - 0.28 * pwm_lfo;
                    let pwm1 = blep_pulse(self.phases[0], pw_l, inc1);
                    let pwm2 = blep_pulse(self.phases[1], pw_r, inc2);
                    let saw1 = blep_saw(self.phases[0], inc1);
                    let saw2 = blep_saw(self.phases[1], inc2);
                    let sub_sq = blep_pulse(self.phases[2], 0.5, inc_sub) * 0.26;

                    // Subtle warm analog noise floor for vintage Juno air
                    self.noise_seed = self
                        .noise_seed
                        .wrapping_mul(1_664_525)
                        .wrapping_add(1_013_904_223);
                    let air = (((self.noise_seed >> 9) as f32 / (u32::MAX >> 9) as f32) * 2.0
                        - 1.0)
                        * 0.018;

                    let raw_l = pwm1 * 0.36 + saw1 * 0.28 + sub_sq + air;
                    let raw_r = pwm2 * 0.36 + saw2 * 0.28 + sub_sq - air;

                    // Slow per-voice VCF swell + key tracking
                    let vcf_swell = 1.0 - (-t * 2.2 / disp).exp();
                    let key_base = (base_freq * 2.0).clamp(240.0, 1800.0);
                    let cutoff = ((key_base + vcf_swell * (950.0 + vel * 1450.0)) * disp)
                        .clamp(220.0, 6200.0);
                    let (fl, fr) = self.ladder.process(raw_l, raw_r, cutoff, 0.24, 1.25, sr);
                    let (hl, hr) = self.voice_hp.process(fl, fr, 75.0, sr);
                    (hl * env * vel * 0.44, hr * env * vel * 0.44)
                }
                SynthPatch::TapePad => {
                    // Boards-of-Canada / OB-Xa nostalgic warm tape pad:
                    // drifting analog triangles + gentle PWM + soft fifth + warm vintage hiss
                    let disp = self.dispersion;
                    let atk = 0.28 * (1.35 - 0.45 * vel) * disp;
                    let env = live_adsr(t, self.released, self.release_sec, atk, 0.48, 0.78, 0.85);
                    let drift = (TAU * 0.31 * t + drift_phase_off).sin() * 0.0036
                        + (TAU * 0.11 * t + drift_phase_off * 0.7).sin() * 0.0018;
                    let inc1 = (base_freq * (0.9948 + drift)) / sr;
                    let inc2 = (base_freq * (1.0052 - drift)) / sr;
                    let inc_fifth = (base_freq * 1.4983 * (1.0 + drift * 0.5)) / sr;
                    let inc_sub = (base_freq * 0.5) / sr;
                    self.phases[0] = (self.phases[0] + inc1).fract();
                    self.phases[1] = (self.phases[1] + inc2).fract();
                    self.phases[2] = (self.phases[2] + inc_fifth).fract();
                    self.phases[3] = (self.phases[3] + inc_sub).fract();

                    let tri1 = analog_tri(self.phases[0]);
                    let tri2 = analog_tri(self.phases[1]);
                    let pw = 0.5 + 0.22 * (TAU * 0.23 * t + drift_phase_off).sin();
                    let pwm_soft = blep_pulse(self.phases[0], pw, inc1) * 0.20;
                    let fifth = (TAU * self.phases[2]).sin() * 0.16;
                    let sub = (TAU * self.phases[3]).sin() * 0.26;

                    self.noise_seed = self
                        .noise_seed
                        .wrapping_mul(1_664_525)
                        .wrapping_add(1_013_904_223);
                    let tape_air = (((self.noise_seed >> 9) as f32 / (u32::MAX >> 9) as f32) * 2.0
                        - 1.0)
                        * 0.022;

                    let raw_l = tri1 * 0.46 + pwm_soft + fifth + sub + tape_air;
                    let raw_r = tri2 * 0.46 + pwm_soft * 0.85 - fifth * 0.6 + sub - tape_air;
                    let breathe = 0.5 + 0.5 * (TAU * 0.18 * t + drift_phase_off).sin();
                    let key_base = (base_freq * 1.8).clamp(220.0, 1500.0);
                    let cutoff =
                        ((key_base + breathe * 950.0 + vel * 750.0) * disp).clamp(280.0, 4200.0);
                    let (fl, fr) = self.voice_filter.process(raw_l, raw_r, cutoff, 0.24, sr);
                    (
                        fast_tanh(fl * 1.18) * env * vel * 0.44,
                        fast_tanh(fr * 1.18) * env * vel * 0.44,
                    )
                }
                SynthPatch::ElectricPiano => {
                    // Authentic Fender Rhodes Mk1 / DX7 EP (2-pair FM + mechanical hammer + tube bark):
                    // Pair 1: 1:1 FM body with velocity-driven asymmetric tine bark
                    // Pair 2: 1:14 inharmonic bell-tine shimmer with fast decay
                    let disp = self.dispersion;
                    let atk = 0.003 * (1.45 - 0.55 * vel);
                    let env = live_adsr(t, self.released, self.release_sec, atk, 0.62, 0.26, 0.22);
                    let inc = base_freq / sr;
                    self.phases[0] = (self.phases[0] + inc).fract();
                    self.phases[1] = (self.phases[1] + inc * 1.0006).fract();
                    self.phases[2] = (self.phases[2] + inc * 14.0).fract();
                    self.phases[3] = (self.phases[3] + inc * 2.0).fract();

                    // Pair 1: warm Rhodes body + velocity-sensitive 1:1 bark
                    let bark_idx = (0.35 + vel * vel * 1.65) * (-t * 4.8 / disp).exp();
                    let body =
                        (TAU * self.phases[0] + bark_idx * (TAU * self.phases[1]).sin()).sin();

                    // Pair 2: classic Rhodes/DX7 1:14 glassy tine attack
                    let tine_env = (-t * (18.0 + 6.0 * (1.0 - vel))).exp();
                    let tine = (TAU * self.phases[0]
                        + 0.55 * vel * tine_env * (TAU * self.phases[2]).sin())
                    .sin()
                        * 0.28
                        * tine_env
                        + (TAU * self.phases[3]).sin() * 0.14 * (-t * 6.5).exp();

                    // Soft felt/rubber hammer mechanical key-thump
                    let hammer = (TAU * 105.0 * t).sin() * (-t * 95.0).exp() * 0.10 * vel;

                    // Asymmetric tube preamp saturation adds even-order warmth on hard strikes
                    let pre = body * 0.74 + tine * 1.25 + hammer;
                    let tube = fast_tanh((pre + 0.09 * pre * pre) * (1.15 + 0.45 * vel));
                    let key_cut =
                        ((base_freq * 7.0 + vel * 3_400.0) * disp).clamp(2_200.0, 12_500.0);
                    let (fl, _) = self.voice_filter.process(tube, tube, key_cut, 0.10, sr);
                    let raw = fl * env * vel * 0.48;
                    // Classic Rhodes Suitcase wide stereo auto-pan tremolo
                    let trem_l = 0.72 + 0.28 * (TAU * 4.2 * t).sin();
                    let trem_r = 0.72 - 0.28 * (TAU * 4.2 * t).sin();
                    (raw * trem_l, raw * trem_r)
                }
                SynthPatch::LoFiKeys => {
                    // Organic dusty felt upright piano: velocity-shaped felt hammer burst,
                    // stretched acoustic string partials, gentle tape wow, and key-tracked decay LPF
                    let disp = self.dispersion;
                    let atk = 0.005 * (1.45 - 0.55 * vel);
                    let env = live_adsr(t, self.released, self.release_sec, atk, 0.68, 0.24, 0.44);
                    let wow = 1.0 + 0.0022 * (TAU * 0.54 * t + drift_phase_off).sin();
                    let inc = (base_freq * wow) / sr;
                    self.phases[0] = (self.phases[0] + inc).fract();
                    self.phases[1] = (self.phases[1] + inc * 2.0014).fract();
                    self.phases[2] = (self.phases[2] + inc * 3.0038).fract();
                    self.phases[3] = (self.phases[3] + inc * 4.0085).fract();

                    self.noise_seed = self
                        .noise_seed
                        .wrapping_mul(1_664_525)
                        .wrapping_add(1_013_904_223);
                    let w_noise =
                        ((self.noise_seed >> 9) as f32 / (u32::MAX >> 9) as f32) * 2.0 - 1.0;
                    let felt_burst = w_noise * (-t * 140.0).exp() * 0.09 * vel;
                    let hammer_thump = (TAU * 92.0 * t).sin() * (-t * 75.0).exp() * 0.09;

                    let fund = (TAU * self.phases[0]).sin() * 0.68;
                    let h2 = (TAU * self.phases[1]).sin() * 0.25 * (-t * 4.2).exp();
                    let h3 = (TAU * self.phases[2]).sin() * 0.12 * (-t * 9.5).exp();
                    let h4 = (TAU * self.phases[3]).sin() * 0.06 * vel * (-t * 16.0).exp();
                    let raw = fast_tanh((fund + h2 + h3 + h4 + felt_burst + hammer_thump) * 1.15);
                    let decay_cut = ((base_freq * 2.4 + (750.0 + vel * 2100.0) * (-t * 2.6).exp())
                        * disp)
                        .clamp(450.0, 5200.0);
                    let (fl, _) = self.voice_filter.process(raw, raw, decay_cut, 0.12, sr);
                    let pan = ((f32::from(self.pitch) - 60.0) / 36.0).clamp(-0.48, 0.48);
                    let l = fl * (0.5 - pan * 0.5) * 1.48 * env * vel * 0.46;
                    let r = fl * (0.5 + pan * 0.5) * 1.48 * env * vel * 0.46;
                    (l, r)
                }
                SynthPatch::FmBell => {
                    // DX7 / Mutable Plaits stereo inharmonic FM bell/kalimba:
                    // dual detuned stereo carriers + 1:2.756 metallic modulator + warm sub-body
                    let disp = self.dispersion;
                    let atk = 0.002 * (1.45 - 0.55 * vel);
                    let env = live_adsr(t, self.released, self.release_sec, atk, 0.45, 0.14, 0.24);
                    let drift = 1.0 + (TAU * 0.41 * t + drift_phase_off).sin() * 0.0016;
                    let inc_l = (base_freq * 0.9985 * drift) / sr;
                    let inc_r = (base_freq * 1.0015 * drift) / sr;
                    let inc_mod = (base_freq * 2.756 * drift) / sr;
                    self.phases[0] = (self.phases[0] + inc_l).fract();
                    self.phases[1] = (self.phases[1] + inc_r).fract();
                    self.phases[2] = (self.phases[2] + inc_mod).fract();

                    let mod_sig = (TAU * self.phases[2]).sin();
                    let mod_idx = (2.4 * vel) * (-t * 8.5 / disp).exp();
                    let c_l = (TAU * self.phases[0] + mod_idx * mod_sig).sin();
                    let c_r = (TAU * self.phases[1] + mod_idx * 0.92 * mod_sig).sin();
                    let cut = ((base_freq * 4.5 + 2800.0 * (-t * 5.0).exp()) * disp)
                        .clamp(1200.0, 9500.0);
                    let (fl, fr) = self.voice_filter.process(c_l, c_r, cut, 0.14, sr);
                    (fl * env * vel * 0.40, fr * env * vel * 0.40)
                }
                SynthPatch::GlassPluck => {
                    // Organic kalimba / plucked acoustic tine: wooden pluck click + warm body
                    // + rapidly decaying overtones through a key-tracked decay-closing filter
                    let disp = self.dispersion;
                    let atk = 0.002 * (1.45 - 0.55 * vel);
                    let env = live_adsr(t, self.released, self.release_sec, atk, 0.58, 0.12, 0.42);
                    let inc = base_freq / sr;
                    self.phases[0] = (self.phases[0] + inc).fract();
                    self.phases[1] = (self.phases[1] + inc * 2.004).fract();
                    self.phases[2] = (self.phases[2] + inc * 3.994).fract();
                    self.phases[3] = (self.phases[3] + inc * 0.5).fract();

                    self.noise_seed = self
                        .noise_seed
                        .wrapping_mul(1_664_525)
                        .wrapping_add(1_013_904_223);
                    let w_noise =
                        ((self.noise_seed >> 9) as f32 / (u32::MAX >> 9) as f32) * 2.0 - 1.0;
                    let pluck_click = w_noise * (-t * 240.0).exp() * 0.11 * vel;

                    let body = (TAU * self.phases[0]).sin() * 0.68;
                    let shimmer = (TAU * self.phases[1]).sin() * 0.26 * (-t * 5.2).exp()
                        + (TAU * self.phases[2]).sin() * 0.14 * (-t * 14.0).exp();
                    let warmth = (TAU * self.phases[3]).sin() * 0.18 * (-t * 2.8).exp();
                    let raw_l = body + shimmer + warmth + pluck_click;
                    let raw_r = body + shimmer * 0.76 - warmth * 0.48 + pluck_click * 0.8;
                    let cut = ((base_freq * 3.2 + (2000.0 + vel * 1800.0) * (-t * 4.0).exp())
                        * disp)
                        .clamp(900.0, 7200.0);
                    let (fl, fr) = self.voice_filter.process(raw_l, raw_r, cut, 0.14, sr);
                    (fl * env * vel * 0.44, fr * env * vel * 0.44)
                }
                SynthPatch::SubDrone => {
                    // Cinematic Moog / DnB Stereo Reese SubDrone:
                    // Clean mono sub-sine + 3 detuned PolyBLEP saws (snarling stereo Reese midrange
                    // + +1 octave upper harmonic grit) through an animated 24 dB/oct Ladder Filter
                    let disp = self.dispersion;
                    let atk = 0.045 * (1.35 - 0.45 * vel);
                    let env = live_adsr(t, self.released, self.release_sec, atk, 0.36, 0.82, 0.72);
                    let drift = 1.0 + (TAU * 0.23 * t + drift_phase_off).sin() * 0.0020;
                    let freq = base_freq * drift;
                    let inc_sub = freq / sr;
                    let inc_r1 = (freq * 0.9925) / sr;
                    let inc_r2 = (freq * 1.0075) / sr;
                    let inc_oct = (freq * 2.003) / sr;
                    let inc_fifth = (freq * 1.5) / sr;
                    self.phases[0] = (self.phases[0] + inc_sub).fract();
                    self.phases[1] = (self.phases[1] + inc_r1).fract();
                    self.phases[2] = (self.phases[2] + inc_r2).fract();
                    self.phases[3] = (self.phases[3] + inc_fifth).fract();
                    self.phases[4] = (self.phases[4] + inc_oct).fract();

                    let swell =
                        0.30 + 0.70 * (0.5 + 0.5 * (TAU * 0.22 * t + drift_phase_off).sin());
                    let sub = (TAU * self.phases[0]).sin() * 0.28;
                    let reese_l = blep_saw(self.phases[1], inc_r1) * 0.50
                        + blep_saw(self.phases[4], inc_oct) * 0.24;
                    let reese_r = blep_saw(self.phases[2], inc_r2) * 0.50
                        - blep_saw(self.phases[4], inc_oct) * 0.20;
                    let fifth = (TAU * self.phases[3]).sin() * 0.16 * swell;
                    let cutoff = ((freq * 4.2 + swell * 1_950.0 + vel * 1_100.0) * disp)
                        .clamp(260.0, 4_800.0);
                    let (fl, fr) = self.ladder.process(
                        sub + reese_l + fifth,
                        sub + reese_r - fifth * 0.6,
                        cutoff,
                        0.36,
                        1.55,
                        sr,
                    );
                    (fl * env * vel * 0.54, fr * env * vel * 0.54)
                }
                SynthPatch::Sampler { .. }
                | SynthPatch::AcousticPluck
                | SynthPatch::SoundFont { .. } => (0.0, 0.0),
            },
        };
        (out_l * fast_fade, out_r * fast_fade)
    }
}

/// Curved analog-style ADSR envelope (smooth concave attack, exponential-feel decay & release).
#[inline]
fn live_adsr(
    t: f32,
    released: bool,
    release_sec: f32,
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
) -> f32 {
    let base = if t < attack {
        let p = (t / attack.max(1e-5)).clamp(0.0, 1.0);
        1.0 - (1.0 - p) * (1.0 - p)
    } else if t < attack + decay {
        let p = ((t - attack) / decay.max(1e-5)).clamp(0.0, 1.0);
        let q = 1.0 - p;
        sustain + (1.0 - sustain) * q * q
    } else {
        sustain
    };
    if released {
        let rel = (1.0 - release_sec / release.max(1e-5)).max(0.0);
        base * rel * rel
    } else {
        base
    }
}

fn render_drum_voice(pitch: u8, t: f32, sr: f32, phase: &mut f32, seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    let noise = ((*seed >> 9) as f32 / (u32::MAX >> 9) as f32) * 2.0 - 1.0;
    match pitch {
        35 | 36 => {
            let env = (-t * 10.5).exp();
            let freq = 48.0 + 165.0 * (-t * 40.0).exp();
            *phase = (*phase + freq / sr).fract();
            let click = (TAU * 2_400.0 * t).sin() * (-t * 260.0).exp() * 0.22;
            (((TAU * *phase).sin() + click) * 1.25).tanh() * env * 0.90
        }
        38..=40 => {
            let env = (-t * 18.0).exp();
            let body_freq = 190.0 + 65.0 * (-t * 46.0).exp();
            *phase = (*phase + body_freq / sr).fract();
            let body = (TAU * *phase).sin() * 0.36;
            let snap = noise * (-t * 110.0).exp() * 0.38;
            ((noise * 0.68 + body) * env + snap) * 0.64
        }
        _ => {
            let decay = if pitch == 46 || pitch == 51 {
                9.5
            } else {
                52.0
            };
            let metal = tr808_metallic(t) * 0.58 + noise * 0.42;
            metal * (-t * decay).exp() * 0.36
        }
    }
}

/// Roland RE-201 Space Echo inspired stereo tape dub delay:
/// - 180 Hz send HPF keeps kick/sub crystal clear
/// - Subtle slow analog tape wow/flutter modulation inside the delay line
/// - Progressive warm 2.8 kHz tape head LPF + asymmetric `fast_tanh` feedback saturation
struct StereoDelay {
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    write_idx: usize,
    hp_l: f32,
    hp_r: f32,
    lp_l: f32,
    lp_r: f32,
    smoothed_delay: f32,
    wow_phase: f32,
}

impl StereoDelay {
    fn new() -> Self {
        Self {
            buf_l: vec![0.0; MAX_DELAY_SAMPLES],
            buf_r: vec![0.0; MAX_DELAY_SAMPLES],
            write_idx: 0,
            hp_l: 0.0,
            hp_r: 0.0,
            lp_l: 0.0,
            lp_r: 0.0,
            smoothed_delay: 14_700.0,
            wow_phase: 0.0,
        }
    }

    fn clear(&mut self) {
        self.buf_l.fill(0.0);
        self.buf_r.fill(0.0);
        self.hp_l = 0.0;
        self.hp_r = 0.0;
        self.lp_l = 0.0;
        self.lp_r = 0.0;
    }

    #[inline]
    fn read_frac(buf: &[f32], write_idx: usize, delay_samples: f32) -> f32 {
        let clamped = delay_samples.clamp(64.0, (MAX_DELAY_SAMPLES - 4) as f32);
        let d_int = clamped.floor() as usize;
        let frac = clamped - clamped.floor();
        let rm1 = (write_idx + MAX_DELAY_SAMPLES - (d_int - 1)) % MAX_DELAY_SAMPLES;
        let r0 = (write_idx + MAX_DELAY_SAMPLES - d_int) % MAX_DELAY_SAMPLES;
        let r1 = (write_idx + MAX_DELAY_SAMPLES - (d_int + 1)) % MAX_DELAY_SAMPLES;
        let r2 = (write_idx + MAX_DELAY_SAMPLES - (d_int + 2)) % MAX_DELAY_SAMPLES;
        hermite4(buf[rm1], buf[r0], buf[r1], buf[r2], frac)
    }

    #[inline]
    fn process(
        &mut self,
        in_l: f32,
        in_r: f32,
        target_delay_samples: usize,
        feedback: f32,
        sr: f32,
    ) -> (f32, f32) {
        let target = (target_delay_samples as f32).clamp(64.0, (MAX_DELAY_SAMPLES - 3) as f32);
        self.smoothed_delay += 0.0015 * (target - self.smoothed_delay);

        // Subtle Space Echo tape transport wow/flutter (±1.1 ms)
        self.wow_phase = (self.wow_phase + 0.38 / sr).fract();
        let wow_s = (0.0011 * sr) * (TAU * self.wow_phase).sin();

        // ~180 Hz HPF on delay send input keeps low-end bass/kick crystal clear
        let hp_alpha = (1.0 - (-TAU * 180.0 / sr).exp()).clamp(0.001, 0.5);
        self.hp_l = flush_denormal(self.hp_l + hp_alpha * (in_l - self.hp_l));
        self.hp_r = flush_denormal(self.hp_r + hp_alpha * (in_r - self.hp_r));
        let clean_l = in_l - self.hp_l;
        let clean_r = in_r - self.hp_r;

        let raw_l = Self::read_frac(&self.buf_l, self.write_idx, self.smoothed_delay + wow_s);
        let raw_r = Self::read_frac(
            &self.buf_r,
            self.write_idx,
            self.smoothed_delay * 0.75 - wow_s * 0.85,
        );

        // Warm sr-scaled tape head low-pass damping (~2.8 kHz) + asymmetric tape saturation
        let lp_alpha = (1.0 - (-TAU * 2_800.0 / sr).exp()).clamp(0.05, 0.85);
        self.lp_l = flush_denormal(self.lp_l + lp_alpha * (raw_l - self.lp_l));
        self.lp_r = flush_denormal(self.lp_r + lp_alpha * (raw_r - self.lp_r));

        let pre_l = clean_l + self.lp_r * feedback;
        let pre_r = clean_r + self.lp_l * feedback;
        let fb_l = fast_tanh(pre_l * 1.12 + 0.04 * pre_l * pre_l);
        let fb_r = fast_tanh(pre_r * 1.12 + 0.04 * pre_r * pre_r);
        self.buf_l[self.write_idx] = fb_l.clamp(-1.5, 1.5);
        self.buf_r[self.write_idx] = fb_r.clamp(-1.5, 1.5);
        self.write_idx = (self.write_idx + 1) % MAX_DELAY_SAMPLES;

        (self.lp_l, self.lp_r)
    }
}

struct AllpassFilter {
    buf: Vec<f32>,
    idx: usize,
    gain: f32,
}

impl AllpassFilter {
    fn new(len: usize, gain: f32) -> Self {
        Self {
            buf: vec![0.0; len.max(16)],
            idx: 0,
            gain,
        }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let delayed = self.buf[self.idx];
        let out = delayed - input * self.gain;
        self.buf[self.idx] = flush_denormal((input + delayed * self.gain).clamp(-2.0, 2.0));
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }

    fn clear(&mut self) {
        self.buf.fill(0.0);
    }
}

/// Zero-allocation modulated delay line for Dattorro Plate Reverb tank.
struct TankDelay {
    buf: Vec<f32>,
    idx: usize,
}

impl TankDelay {
    fn new(len: usize) -> Self {
        Self {
            buf: vec![0.0; len.max(32)],
            idx: 0,
        }
    }

    fn clear(&mut self) {
        self.buf.fill(0.0);
    }

    #[inline]
    fn write_and_read(&mut self, input: f32) -> f32 {
        let out = self.buf[self.idx];
        self.buf[self.idx] = flush_denormal(input.clamp(-2.5, 2.5));
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }

    #[inline]
    fn tap(&self, offset: usize) -> f32 {
        let len = self.buf.len();
        let o = offset.min(len - 1);
        let pos = (self.idx + len - 1 - o) % len;
        self.buf[pos]
    }
}

/// Zero-allocation modulated allpass diffuser (smooth fractional modulation eliminates metallic ringing).
struct ModAllpass {
    buf: Vec<f32>,
    idx: usize,
    base_delay: f32,
    gain: f32,
}

impl ModAllpass {
    fn new(len: usize, gain: f32) -> Self {
        let cap = (len + 24).max(48);
        Self {
            buf: vec![0.0; cap],
            idx: 0,
            base_delay: len.max(16) as f32,
            gain,
        }
    }

    #[inline]
    fn process(&mut self, input: f32, mod_samples: f32) -> f32 {
        let len = self.buf.len();
        let d = (self.base_delay + mod_samples).clamp(4.0, (len - 3) as f32);
        let d_int = d.floor() as usize;
        let frac = d - d.floor();
        let r0 = (self.idx + len - d_int) % len;
        let r1 = (self.idx + len - (d_int + 1)) % len;
        let delayed = self.buf[r0] + (self.buf[r1] - self.buf[r0]) * frac;

        let v = flush_denormal((input + delayed * self.gain).clamp(-2.5, 2.5));
        self.buf[self.idx] = v;
        self.idx += 1;
        if self.idx >= len {
            self.idx = 0;
        }
        delayed - v * self.gain
    }

    fn clear(&mut self) {
        self.buf.fill(0.0);
    }
}

/// Zero-allocation dual-grain Hann-windowed +1 octave shimmer micro-looper.
struct ShimmerGrain {
    buf: [f32; 2048],
    write_idx: usize,
    phase: f32,
    lp: f32,
}

impl Default for ShimmerGrain {
    fn default() -> Self {
        Self {
            buf: [0.0; 2048],
            write_idx: 0,
            phase: 0.0,
            lp: 0.0,
        }
    }
}

impl ShimmerGrain {
    fn clear(&mut self) {
        self.buf.fill(0.0);
        self.lp = 0.0;
    }
    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        self.buf[self.write_idx] = input;
        self.write_idx = (self.write_idx + 1) & 2047;
        // Advance grain window (~46ms at 44.1kHz)
        self.phase = (self.phase + 1.0 / 2048.0).fract();
        let p1 = self.phase;
        let p2 = (self.phase + 0.5).fract();
        // +1 octave upward shift: read pointer moves backward at 1x relative to write head (net 2x speed)
        let d1 = (1.0 - p1) * 1800.0 + 32.0;
        let d2 = (1.0 - p2) * 1800.0 + 32.0;
        let read = |d: f32| -> f32 {
            let di = d.floor() as usize;
            let f = d - d.floor();
            let r0 = (self.write_idx + 2048 - di) & 2047;
            let r1 = (self.write_idx + 2048 - (di + 1)) & 2047;
            self.buf[r0] + (self.buf[r1] - self.buf[r0]) * f
        };
        let w1 = 0.5 - 0.5 * (TAU * p1).cos();
        let w2 = 0.5 - 0.5 * (TAU * p2).cos();
        let raw = read(d1) * w1 + read(d2) * w2;
        // Soften highs so shimmer glows like warm silk rather than harsh sparkle
        self.lp = flush_denormal(self.lp + 0.22 * (raw - self.lp));
        self.lp
    }
}

/// Studio-grade Jon Dattorro (1997) Figure-8 Modulated Plate Reverb with ~18ms pre-delay,
/// 180 Hz input HPF, sample-rate-scaled taps & damping, and subtle octave shimmer.
/// Studio True-Stereo Valhalla / Lexicon-224 inspired Dattorro Plate Reverb:
/// - True stereo input preserving L/R imaging
/// - 6-tap prime-ratio Stereo Early Reflections matrix for 3D tactile room depth
/// - 18 ms pre-delay + 4 series diffusers + dual-LFO modulated Figure-8 tank
/// - 140 Hz tank HPF + 4.2 kHz high-damping + subtle `fast_tanh` warmth inside the tank
/// - 7-tap decorrelated stereo plate output
struct StereoReverb {
    in_hp_l: f32,
    in_hp_r: f32,
    in_lp_l: f32,
    in_lp_r: f32,
    er_del_l: TankDelay,
    er_del_r: TankDelay,
    er_taps_l: [usize; 6],
    er_taps_r: [usize; 6],
    pre_delay_l: TankDelay,
    pre_delay_r: TankDelay,
    in_ap: [AllpassFilter; 4],
    tank_ap_l1: ModAllpass,
    tank_del_l1: TankDelay,
    tank_lp_l: f32,
    tank_hp_l: f32,
    tank_ap_l2: AllpassFilter,
    tank_del_l2: TankDelay,
    tank_ap_r1: ModAllpass,
    tank_del_r1: TankDelay,
    tank_lp_r: f32,
    tank_hp_r: f32,
    tank_ap_r2: AllpassFilter,
    tank_del_r2: TankDelay,
    tank_out_l: f32,
    tank_out_r: f32,
    lfo_phase: f32,
    shimmer: ShimmerGrain,
    taps_l: [usize; 7],
    taps_r: [usize; 7],
    hp_alpha: f32,
    tank_hp_alpha: f32,
    in_lp_alpha: f32,
    tank_lp_alpha: f32,
    sr: f32,
}

impl StereoReverb {
    fn new(sr: u32) -> Self {
        let sr_f = sr.max(8_000) as f32;
        let scale = sr_f / 29_761.0; // Dattorro canonical sample rate
        let s = |n: usize| ((n as f32 * scale) as usize).max(24);
        let ms = |t_ms: f32| ((sr_f * t_ms * 0.001) as usize).max(16);
        let pre_delay_samples = ms(18.0);
        let er_cap = ms(55.0);
        Self {
            in_hp_l: 0.0,
            in_hp_r: 0.0,
            in_lp_l: 0.0,
            in_lp_r: 0.0,
            er_del_l: TankDelay::new(er_cap),
            er_del_r: TankDelay::new(er_cap),
            er_taps_l: [ms(6.7), ms(12.3), ms(18.9), ms(26.4), ms(33.7), ms(42.1)],
            er_taps_r: [ms(7.9), ms(13.7), ms(20.3), ms(28.1), ms(35.9), ms(44.3)],
            pre_delay_l: TankDelay::new(pre_delay_samples),
            pre_delay_r: TankDelay::new(pre_delay_samples + ms(2.5)),
            in_ap: [
                AllpassFilter::new(s(142), 0.72),
                AllpassFilter::new(s(107), 0.72),
                AllpassFilter::new(s(379), 0.62),
                AllpassFilter::new(s(277), 0.62),
            ],
            tank_ap_l1: ModAllpass::new(s(672), 0.68),
            tank_del_l1: TankDelay::new(s(4453)),
            tank_lp_l: 0.0,
            tank_hp_l: 0.0,
            tank_ap_l2: AllpassFilter::new(s(1800), 0.50),
            tank_del_l2: TankDelay::new(s(3720)),
            tank_ap_r1: ModAllpass::new(s(908), 0.68),
            tank_del_r1: TankDelay::new(s(4217)),
            tank_lp_r: 0.0,
            tank_hp_r: 0.0,
            tank_ap_r2: AllpassFilter::new(s(2656), 0.50),
            tank_del_r2: TankDelay::new(s(3163)),
            tank_out_l: 0.0,
            tank_out_r: 0.0,
            lfo_phase: 0.0,
            shimmer: ShimmerGrain::default(),
            taps_l: [s(266), s(2974), s(1913), s(1996), s(1990), s(187), s(1066)],
            taps_r: [s(353), s(3627), s(1228), s(2673), s(2111), s(335), s(121)],
            hp_alpha: (1.0 - (-TAU * 175.0 / sr_f).exp()).clamp(0.001, 0.5),
            tank_hp_alpha: (1.0 - (-TAU * 135.0 / sr_f).exp()).clamp(0.001, 0.5),
            in_lp_alpha: (1.0 - (-TAU * 7_800.0 / sr_f).exp()).clamp(0.05, 0.90),
            tank_lp_alpha: (1.0 - (-TAU * 4_200.0 / sr_f).exp()).clamp(0.05, 0.85),
            sr: sr_f,
        }
    }

    fn clear(&mut self) {
        self.in_hp_l = 0.0;
        self.in_hp_r = 0.0;
        self.in_lp_l = 0.0;
        self.in_lp_r = 0.0;
        self.er_del_l.clear();
        self.er_del_r.clear();
        self.pre_delay_l.clear();
        self.pre_delay_r.clear();
        for ap in &mut self.in_ap {
            ap.clear();
        }
        self.tank_ap_l1.clear();
        self.tank_del_l1.clear();
        self.tank_lp_l = 0.0;
        self.tank_hp_l = 0.0;
        self.tank_ap_l2.clear();
        self.tank_del_l2.clear();
        self.tank_ap_r1.clear();
        self.tank_del_r1.clear();
        self.tank_lp_r = 0.0;
        self.tank_hp_r = 0.0;
        self.tank_ap_r2.clear();
        self.tank_del_r2.clear();
        self.tank_out_l = 0.0;
        self.tank_out_r = 0.0;
        self.shimmer.clear();
    }

    #[inline]
    fn process(&mut self, in_l: f32, in_r: f32, decay: f32) -> (f32, f32) {
        let fb = decay.clamp(0.25, 0.88);

        // True stereo 175 Hz HPF prevents bass/kick wash while preserving L/R image
        self.in_hp_l = flush_denormal(self.in_hp_l + self.hp_alpha * (in_l - self.in_hp_l));
        self.in_hp_r = flush_denormal(self.in_hp_r + self.hp_alpha * (in_r - self.in_hp_r));
        let clean_l = in_l - self.in_hp_l;
        let clean_r = in_r - self.in_hp_r;

        // 6-tap stereo Early Reflections matrix (immediate tactile 3D room/plate air)
        let _ = self.er_del_l.write_and_read(clean_l);
        let _ = self.er_del_r.write_and_read(clean_r);
        let er_l = 0.24 * self.er_del_l.tap(self.er_taps_l[0])
            - 0.19 * self.er_del_r.tap(self.er_taps_l[1])
            + 0.16 * self.er_del_l.tap(self.er_taps_l[2])
            - 0.13 * self.er_del_r.tap(self.er_taps_l[3])
            + 0.10 * self.er_del_l.tap(self.er_taps_l[4])
            - 0.08 * self.er_del_r.tap(self.er_taps_l[5]);
        let er_r = 0.24 * self.er_del_r.tap(self.er_taps_r[0])
            - 0.19 * self.er_del_l.tap(self.er_taps_r[1])
            + 0.16 * self.er_del_r.tap(self.er_taps_r[2])
            - 0.13 * self.er_del_l.tap(self.er_taps_r[3])
            + 0.10 * self.er_del_r.tap(self.er_taps_r[4])
            - 0.08 * self.er_del_l.tap(self.er_taps_r[5]);

        // Stereo pre-delay preserves dry transient clarity before plate bloom
        let pre_l = self.pre_delay_l.write_and_read(clean_l);
        let pre_r = self.pre_delay_r.write_and_read(clean_r);

        // Subtle celestial octave shimmer fed softly into the plate
        let shim = self
            .shimmer
            .process((self.tank_out_l + self.tank_out_r) * 0.5)
            * (fb * 0.13);

        // Input bandwidth LP + 4 series diffusers on mid + stereo difference injection
        self.in_lp_l =
            flush_denormal(self.in_lp_l + self.in_lp_alpha * (pre_l + shim - self.in_lp_l));
        self.in_lp_r =
            flush_denormal(self.in_lp_r + self.in_lp_alpha * (pre_r + shim - self.in_lp_r));
        let mut diff_mid = (self.in_lp_l + self.in_lp_r) * 0.5;
        let diff_side = (self.in_lp_l - self.in_lp_r) * 0.35;
        for ap in &mut self.in_ap {
            diff_mid = ap.process(diff_mid);
        }

        // Slow quadrature LFO modulates tank allpasses (±8 samples) for silky Lexicon-style motion
        self.lfo_phase = (self.lfo_phase + 0.52 / self.sr).fract();
        let mod_l = 8.0 * (TAU * self.lfo_phase).sin();
        let mod_r = 8.0 * (TAU * self.lfo_phase + FRAC_PI_2).sin();

        // Left half of figure-8 tank (receives feedback from right half + stereo L injection)
        let l_in = fast_tanh((diff_mid + diff_side + self.tank_out_r * fb) * 0.95);
        let l1 = self.tank_ap_l1.process(l_in, mod_l);
        let l2 = self.tank_del_l1.write_and_read(l1);
        self.tank_lp_l =
            flush_denormal(self.tank_lp_l + self.tank_lp_alpha * (l2 - self.tank_lp_l));
        self.tank_hp_l =
            flush_denormal(self.tank_hp_l + self.tank_hp_alpha * (self.tank_lp_l - self.tank_hp_l));
        let l_damped = self.tank_lp_l - self.tank_hp_l;
        let l3 = self.tank_ap_l2.process(l_damped * fb);
        self.tank_out_l = self.tank_del_l2.write_and_read(l3);

        // Right half of figure-8 tank (receives feedback from left half + stereo R injection)
        let r_in = fast_tanh((diff_mid - diff_side + self.tank_out_l * fb) * 0.95);
        let r1 = self.tank_ap_r1.process(r_in, mod_r);
        let r2 = self.tank_del_r1.write_and_read(r1);
        self.tank_lp_r =
            flush_denormal(self.tank_lp_r + self.tank_lp_alpha * (r2 - self.tank_lp_r));
        self.tank_hp_r =
            flush_denormal(self.tank_hp_r + self.tank_hp_alpha * (self.tank_lp_r - self.tank_hp_r));
        let r_damped = self.tank_lp_r - self.tank_hp_r;
        let r3 = self.tank_ap_r2.process(r_damped * fb);
        self.tank_out_r = self.tank_del_r2.write_and_read(r3);

        // Full 7-tap decorrelated Dattorro stereo plate readout + Early Reflections blend
        let late_l = 0.28
            * (self.tank_del_r1.tap(self.taps_l[0]) + self.tank_del_r1.tap(self.taps_l[1])
                - self.tank_del_r2.tap(self.taps_l[2])
                + self.tank_del_l1.tap(self.taps_l[3])
                - self.tank_del_l2.tap(self.taps_l[4])
                + self.tank_del_r1.tap(self.taps_l[5])
                - self.tank_del_l1.tap(self.taps_l[6]));
        let late_r = 0.28
            * (self.tank_del_l1.tap(self.taps_r[0]) + self.tank_del_l1.tap(self.taps_r[1])
                - self.tank_del_l2.tap(self.taps_r[2])
                + self.tank_del_r1.tap(self.taps_r[3])
                - self.tank_del_r2.tap(self.taps_r[4])
                + self.tank_del_l1.tap(self.taps_r[5])
                - self.tank_del_r1.tap(self.taps_r[6]));

        let out_l = late_l * 0.82 + er_l * 0.36;
        let out_r = late_r * 0.82 + er_r * 0.36;
        (out_l.clamp(-1.5, 1.5), out_r.clamp(-1.5, 1.5))
    }
}

/// Zero-allocation Karplus-Strong physical waveguide plucked string resonator.
/// Produces genuinely acoustic nylon-guitar / harp / koto plucks with woody bridge damping.
struct KarplusString {
    active: bool,
    track_idx: usize,
    track_uid: u64,
    buf: [f32; 1024],
    write_idx: usize,
    delay_int: usize,
    ap_coeff: f32,
    ap_prev_in: f32,
    ap_prev_out: f32,
    lp_prev: f32,
    body_z1: f32,
    body_z2: f32,
    decay: f32,
    pan_l: f32,
    pan_r: f32,
    age_sec: f32,
    start_delay_sec: f32,
    energy: f32,
}

impl Default for KarplusString {
    fn default() -> Self {
        Self {
            active: false,
            track_idx: 0,
            track_uid: 0,
            buf: [0.0; 1024],
            write_idx: 0,
            delay_int: 120,
            ap_coeff: 0.0,
            ap_prev_in: 0.0,
            ap_prev_out: 0.0,
            lp_prev: 0.0,
            body_z1: 0.0,
            body_z2: 0.0,
            decay: 0.996,
            pan_l: 0.707,
            pan_r: 0.707,
            age_sec: 0.0,
            start_delay_sec: 0.0,
            energy: 0.0,
        }
    }
}

impl KarplusString {
    #[allow(clippy::too_many_arguments)]
    fn pluck(
        &mut self,
        track_idx: usize,
        track_uid: u64,
        pitch: u8,
        cents_offset: f32,
        vel: f32,
        start_delay_sec: f32,
        sr: f32,
        seed: &mut u32,
    ) {
        let micro_mul = if cents_offset.abs() > 0.01 {
            2.0_f32.powf(cents_offset / 1200.0)
        } else {
            1.0
        };
        let freq = (midi_to_hz(pitch) * micro_mul).clamp(55.0, 2400.0);
        // Compensate 0.45-sample phase delay of the 1-pole bridge averaging filter
        let total_delay = (sr / freq - 0.45).clamp(18.0, 1018.0);
        let d_int = (total_delay.floor() as usize).clamp(16, 1016);
        let frac = (total_delay - d_int as f32).clamp(0.01, 0.99);
        // 1st-order Thiran allpass coefficient for exact pitch intonation across all octaves
        let ap_coeff = (1.0 - frac) / (1.0 + frac);
        let n_fill = (d_int + 1).min(1023);
        self.buf.fill(0.0);

        // Exciting burst: warm low-passed pink-ish noise with pick-position comb notch
        let pick_offset =
            ((n_fill as f32 * 0.24) as usize).clamp(2, n_fill.saturating_sub(1).max(2));
        let mut lp = 0.0f32;
        let mut raw_burst = [0.0f32; 1024];
        for s in raw_burst.iter_mut().take(n_fill) {
            *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let w = ((*seed >> 9) as f32 / (u32::MAX >> 9) as f32) * 2.0 - 1.0;
            lp += (0.34 + vel * 0.42) * (w - lp);
            *s = lp;
        }
        // Apply pick-position comb filter & remove DC offset
        let mut sum = 0.0f32;
        for i in 0..n_fill {
            let combed = if i >= pick_offset {
                raw_burst[i] - raw_burst[i - pick_offset] * 0.62
            } else {
                raw_burst[i]
            };
            self.buf[i] = combed * vel * 0.72;
            sum += self.buf[i];
        }
        let mean = sum / n_fill.max(1) as f32;
        for s in self.buf.iter_mut().take(n_fill) {
            *s -= mean;
        }

        self.active = true;
        self.track_idx = track_idx;
        self.track_uid = track_uid;
        self.write_idx = n_fill & 1023;
        self.delay_int = d_int;
        self.ap_coeff = ap_coeff;
        self.ap_prev_in = 0.0;
        self.ap_prev_out = 0.0;
        self.lp_prev = 0.0;
        self.body_z1 = 0.0;
        self.body_z2 = 0.0;
        // Natural acoustic string decay: lower strings sustain longer than treble strings
        self.decay = (0.9987 - (freq / 2400.0) * 0.0036).clamp(0.992, 0.9989);
        let pan = ((f32::from(pitch) - 60.0) / 28.0).clamp(-0.68, 0.68);
        let angle = (pan + 1.0) * 0.5 * FRAC_PI_2;
        self.pan_l = angle.cos();
        self.pan_r = angle.sin();
        self.age_sec = 0.0;
        self.start_delay_sec = start_delay_sec.clamp(0.0, 0.045);
        self.energy = vel;
    }

    #[inline]
    fn render_sample(&mut self, sr: f32) -> (f32, f32) {
        if !self.active {
            return (0.0, 0.0);
        }
        let dt = 1.0 / sr;
        if self.start_delay_sec > 0.0 {
            self.start_delay_sec -= dt;
            return (0.0, 0.0);
        }
        self.age_sec += dt;

        // Exact-pitch integer tap + 1st-order Thiran allpass fractional delay
        let r0 = (self.write_idx + 1024 - self.delay_int) & 1023;
        let raw = self.buf[r0];
        let sample = flush_denormal(self.ap_coeff * (raw - self.ap_prev_out) + self.ap_prev_in);
        self.ap_prev_in = raw;
        self.ap_prev_out = sample;

        // Warm wooden-bridge averaging damping filter
        let filtered = flush_denormal(0.55 * sample + 0.45 * self.lp_prev);
        self.lp_prev = sample;
        let fb = filtered * self.decay;

        self.buf[self.write_idx] = fb.clamp(-1.5, 1.5);
        self.write_idx = (self.write_idx + 1) & 1023;

        // Subtle wooden spruce top-plate body resonance (~220 Hz, natural Q~8) for acoustic warmth
        let w = TAU * 220.0 / sr;
        let r_pole = 0.955;
        let body = flush_denormal(
            sample * 0.025 + 2.0 * r_pole * w.cos() * self.body_z1
                - (r_pole * r_pole) * self.body_z2,
        );
        self.body_z2 = self.body_z1;
        self.body_z1 = body;
        let out = (sample + body * 0.32).clamp(-1.2, 1.2);

        self.energy = self.energy * 0.9995 + sample.abs() * 0.0005;
        if self.age_sec > 3.6 || (self.age_sec > 0.35 && self.energy < 0.0008) {
            self.active = false;
        }
        (out * self.pan_l, out * self.pan_r)
    }
}

/// Brian Eno / Generative.fm style asynchronous non-grid note cloud:
/// 3 independent incommensurable timers float sparse acoustic plucks & harmonics over the mix.
struct AsyncNoteCloud {
    timers: [f32; 3],
    intervals: [f32; 3],
    seed: u32,
}

impl Default for AsyncNoteCloud {
    fn default() -> Self {
        Self {
            timers: [1.1, 2.8, 4.9],
            intervals: [2.73, 4.41, 7.19],
            seed: 0xE107_1978,
        }
    }
}

impl AsyncNoteCloud {
    fn reset(&mut self) {
        self.timers = [2.6, 5.1, 8.4];
    }

    #[inline]
    fn next_u32(&mut self) -> u32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        self.seed
    }

    /// Tick timers by `dt` seconds; returns `Some((voice_idx, rand_val))` when an async note should float in.
    #[inline]
    fn tick(&mut self, dt: f32, rate_scale: f32) -> Option<(usize, u32)> {
        let s = rate_scale.clamp(0.45, 1.6);
        for i in 0..3 {
            self.timers[i] -= dt * s;
            if self.timers[i] <= 0.0 {
                let r = self.next_u32();
                // Add slight organic jitter (±22%) so intervals never lock to any grid
                let jitter = 0.78 + ((r & 0xFF) as f32 / 255.0) * 0.44;
                self.timers[i] = self.intervals[i] * jitter;
                return Some((i, r));
            }
        }
        None
    }
}

#[derive(Default)]
struct DcBlocker {
    x_l: f32,
    y_l: f32,
    x_r: f32,
    y_r: f32,
}

impl DcBlocker {
    #[inline]
    fn process(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        const R: f32 = 0.996;
        let y_l = flush_denormal(in_l - self.x_l + R * self.y_l);
        self.x_l = in_l;
        self.y_l = y_l;
        let y_r = flush_denormal(in_r - self.x_r + R * self.y_r);
        self.x_r = in_r;
        self.y_r = y_r;
        (y_l, y_r)
    }
}

/// Lightweight stereo-linked Master Bus Glue Compressor:
/// Studio SSL G-Bus / API-2500 inspired soft-knee stereo glue compressor:
/// - 110 Hz sidechain HPF prevents sub-bass kicks from pumping the mids/highs
/// - True dB-domain 6 dB soft-knee curve (-12 dBFS threshold, 3.0:1 ratio)
/// - Dual-stage program-dependent auto-release (fast 55 ms transient + smooth 260 ms body)
/// - Parallel mix (82% wet / 18% dry) + subtle console transformer warmth
#[derive(Default)]
struct BusCompressor {
    sc_hp_l: f32,
    sc_hp_r: f32,
    env_fast: f32,
    env_slow: f32,
    gr_smooth: f32,
}

impl BusCompressor {
    #[inline]
    fn process(&mut self, in_l: f32, in_r: f32, sr: f32) -> (f32, f32) {
        const THRESH_DB: f32 = -16.5;
        const RATIO: f32 = 2.6;
        const KNEE_DB: f32 = 6.0;
        const MAKEUP_LIN: f32 = 1.46; // ~+3.3 dB studio mastering bus glue makeup
        const PARALLEL_WET: f32 = 0.85;

        // 110 Hz sidechain high-pass filter so heavy sub-bass doesn't duck the whole mix
        let sc_alpha = (1.0 - (-TAU * 110.0 / sr).exp()).clamp(0.001, 0.5);
        self.sc_hp_l = flush_denormal(self.sc_hp_l + sc_alpha * (in_l - self.sc_hp_l));
        self.sc_hp_r = flush_denormal(self.sc_hp_r + sc_alpha * (in_r - self.sc_hp_r));
        let det_l = in_l - self.sc_hp_l;
        let det_r = in_r - self.sc_hp_r;

        // Hybrid peak + RMS stereo-linked level detector
        let peak = det_l.abs().max(det_r.abs());
        let rms = ((det_l * det_l + det_r * det_r) * 0.5).sqrt();
        let detector = (peak * 0.65 + rms * 0.35).max(1e-6);

        // Dual-stage program-dependent auto-release (SSL G-Bus secret sauce)
        let atk_fast = 1.0 - (-1.0 / (0.010 * sr)).exp();
        let rel_fast = 1.0 - (-1.0 / (0.055 * sr)).exp();
        let atk_slow = 1.0 - (-1.0 / (0.030 * sr)).exp();
        let rel_slow = 1.0 - (-1.0 / (0.260 * sr)).exp();

        let c_fast = if detector > self.env_fast {
            atk_fast
        } else {
            rel_fast
        };
        let c_slow = if detector > self.env_slow {
            atk_slow
        } else {
            rel_slow
        };
        self.env_fast = flush_denormal(self.env_fast + c_fast * (detector - self.env_fast));
        self.env_slow = flush_denormal(self.env_slow + c_slow * (detector - self.env_slow));
        let env = self.env_fast.max(self.env_slow).max(1e-6);

        // Soft-knee gain computer in dB domain
        let env_db = 20.0 * env.log10();
        let over_db = env_db - THRESH_DB;
        let gr_db = if 2.0 * over_db <= -KNEE_DB {
            0.0
        } else if 2.0 * over_db.abs() <= KNEE_DB {
            let x = over_db + KNEE_DB * 0.5;
            (1.0 / RATIO - 1.0) * (x * x) / (2.0 * KNEE_DB)
        } else {
            (1.0 / RATIO - 1.0) * over_db
        };

        let target_gain = 10.0_f32.powf(gr_db / 20.0);
        let smooth_c = 1.0 - (-1.0 / (0.004 * sr)).exp();
        if self.gr_smooth <= 0.0001 {
            self.gr_smooth = 1.0;
        }
        self.gr_smooth += smooth_c * (target_gain - self.gr_smooth);

        let wet_g = (self.gr_smooth * MAKEUP_LIN).clamp(0.15, 1.35);
        let dry_g = 1.0 - PARALLEL_WET;
        let out_l = fast_tanh((in_l * wet_g * PARALLEL_WET + in_l * dry_g) * 1.04) * 0.96;
        let out_r = fast_tanh((in_r * wet_g * PARALLEL_WET + in_r * dry_g) * 1.04) * 0.96;
        (out_l, out_r)
    }
}

/// Studio 5-stage Biquad Mastering Tone EQ:
/// - 28 Hz 2-pole sub-rumble HPF (cleans infrasonic DC/boom & preserves limiter headroom)
/// - 85 Hz warm Pultec low-shelf (+1.2 dB)
/// - 250 Hz surgical low-mid mud scoop (-2.4 dB, Q=1.1)
/// - 3.6 kHz console presence lift (+1.6 dB, Q=0.8)
/// - 10.5 kHz silky analog air shelf (+3.2 dB)
struct MasterToneEq {
    sub_hp: StereoBiquad,
    low_shelf: StereoBiquad,
    mud_dip: StereoBiquad,
    pres_lift: StereoBiquad,
    air_shelf: StereoBiquad,
}

impl MasterToneEq {
    fn new(sr: u32) -> Self {
        let sr_f = sr.max(8_000) as f32;
        Self {
            sub_hp: StereoBiquad::high_pass(28.0, 0.707, sr_f),
            low_shelf: StereoBiquad::low_shelf(85.0, 0.707, 1.2, sr_f),
            mud_dip: StereoBiquad::peaking(250.0, 1.1, -2.4, sr_f),
            pres_lift: StereoBiquad::peaking(3_600.0, 0.8, 1.6, sr_f),
            air_shelf: StereoBiquad::high_shelf(10_500.0, 0.707, 3.2, sr_f),
        }
    }

    #[inline]
    fn process(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        let (l, r) = self.sub_hp.process(in_l, in_r);
        let (l, r) = self.low_shelf.process(l, r);
        let (l, r) = self.mud_dip.process(l, r);
        let (l, r) = self.pres_lift.process(l, r);
        self.air_shelf.process(l, r)
    }
}

/// Zero-allocation 128-sample (~2.9 ms) Lookahead Transparent Brickwall Limiter:
/// catches fast drum transients cleanly before they clip without harsh distortion.
struct LookaheadLimiter {
    buf_l: [f32; 128],
    buf_r: [f32; 128],
    idx: usize,
    gain: f32,
}

impl Default for LookaheadLimiter {
    fn default() -> Self {
        Self {
            buf_l: [0.0; 128],
            buf_r: [0.0; 128],
            idx: 0,
            gain: 1.0,
        }
    }
}

impl LookaheadLimiter {
    #[inline]
    fn process(&mut self, in_l: f32, in_r: f32, sr: f32) -> (f32, f32) {
        const CEILING: f32 = 0.92; // -0.7 dBFS true-peak safe ceiling

        let del_l = self.buf_l[self.idx];
        let del_r = self.buf_r[self.idx];
        self.buf_l[self.idx] = in_l;
        self.buf_r[self.idx] = in_r;
        self.idx = (self.idx + 1) & 127;

        let ahead_peak = in_l.abs().max(in_r.abs());
        let desired_gain = if ahead_peak > CEILING {
            CEILING / ahead_peak
        } else {
            1.0
        };

        // Fast lookahead attack (1.2 ms) + transparent release (65 ms)
        let coeff = if desired_gain < self.gain {
            1.0 - (-1.0 / (0.0012 * sr)).exp()
        } else {
            1.0 - (-1.0 / (0.065 * sr)).exp()
        };
        self.gain = (self.gain + coeff * (desired_gain - self.gain)).clamp(0.05, 1.0);

        (soft_limit(del_l * self.gain), soft_limit(del_r * self.gain))
    }
}

/// Low-end mono tightener below ~120 Hz on the master bus (1-pole HPF on side channel).
#[derive(Default)]
struct LowEndMono {
    side_lp: f32,
}

impl LowEndMono {
    #[inline]
    fn process(&mut self, in_l: f32, in_r: f32, sr: f32) -> (f32, f32) {
        let mid = (in_l + in_r) * 0.5;
        let side = (in_l - in_r) * 0.5;
        let alpha = (1.0 - (-TAU * 120.0 / sr).exp()).clamp(0.001, 0.5);
        self.side_lp = flush_denormal(self.side_lp + alpha * (side - self.side_lp));
        let side_hp = side - self.side_lp;
        (mid + side_hp, mid - side_hp)
    }
}

/// Transparent soft-knee master limiter: linear 1:1 below 0.72, smooth tanh knee above 0.72.
#[inline]
fn soft_limit(x: f32) -> f32 {
    const KNEE: f32 = 0.72;
    const HEADROOM: f32 = 1.0 - KNEE;
    let ax = x.abs();
    if ax <= KNEE {
        x
    } else {
        let over = (ax - KNEE) / HEADROOM;
        x.signum() * (KNEE + HEADROOM * over.tanh())
    }
}

/// Zero-allocation analog tape wear DSP: 100% wet interpolated delay line (zero comb filtering!),
/// scaling ONLY wow/flutter modulation depth, tape warmth LPF, and soft saturation by `wear`.
struct TapeWearDsp {
    buf_l: [f32; 256],
    buf_r: [f32; 256],
    idx: usize,
    wow_phase: f32,
    flutter_phase: f32,
    hf_l: f32,
    hf_r: f32,
}

impl Default for TapeWearDsp {
    fn default() -> Self {
        Self {
            buf_l: [0.0; 256],
            buf_r: [0.0; 256],
            idx: 0,
            wow_phase: 0.0,
            flutter_phase: 0.0,
            hf_l: 0.0,
            hf_r: 0.0,
        }
    }
}

impl TapeWearDsp {
    #[inline]
    fn process(&mut self, in_l: f32, in_r: f32, wear: f32, sr: f32) -> (f32, f32) {
        self.buf_l[self.idx] = in_l;
        self.buf_r[self.idx] = in_r;

        let w = wear.clamp(0.0, 1.0);
        self.wow_phase = (self.wow_phase + 0.42 / sr).fract();
        self.flutter_phase = (self.flutter_phase + 4.3 / sr).fract();

        // 100% wet Hermite-interpolated delay line (base 16 samples) — zero comb notch & crisp highs
        let mod_samples = 16.0
            + w * (4.5 * (TAU * self.wow_phase).sin() + 0.85 * (TAU * self.flutter_phase).sin());
        let d_int = (mod_samples.floor() as usize).clamp(2, 250);
        let frac = mod_samples - mod_samples.floor();
        let warble_l = hermite4(
            self.buf_l[(self.idx + 256 - (d_int - 1)) & 255],
            self.buf_l[(self.idx + 256 - d_int) & 255],
            self.buf_l[(self.idx + 256 - (d_int + 1)) & 255],
            self.buf_l[(self.idx + 256 - (d_int + 2)) & 255],
            frac,
        );
        let warble_r = hermite4(
            self.buf_r[(self.idx + 256 - (d_int - 1)) & 255],
            self.buf_r[(self.idx + 256 - d_int) & 255],
            self.buf_r[(self.idx + 256 - (d_int + 1)) & 255],
            self.buf_r[(self.idx + 256 - (d_int + 2)) & 255],
            frac,
        );
        self.idx = (self.idx + 1) & 255;

        if w <= 0.0005 {
            self.hf_l = warble_l;
            self.hf_r = warble_r;
            return (warble_l, warble_r);
        }

        // Musical analog tape rolloff: stays airy at low wear (0.15-0.30), warms smoothly at high wear
        let tape_fc = (17_500.0 * (1.0 - w * 0.78)).clamp(2_800.0, 17_500.0);
        let alpha = (1.0 - (-TAU * tape_fc / sr).exp()).clamp(0.18, 0.99);
        self.hf_l = flush_denormal(self.hf_l + alpha * (warble_l - self.hf_l));
        self.hf_r = flush_denormal(self.hf_r + alpha * (warble_r - self.hf_r));

        // Subtle asymmetric 2nd-harmonic tape head warmth scaled smoothly by wear
        let drive = 1.0 + w * 0.48;
        let sat_l =
            fast_tanh((self.hf_l + 0.05 * w * self.hf_l * self.hf_l) * drive) / drive.sqrt();
        let sat_r =
            fast_tanh((self.hf_r + 0.05 * w * self.hf_r * self.hf_r) * drive) / drive.sqrt();
        let out_l = self.hf_l + (sat_l - self.hf_l) * w;
        let out_r = self.hf_r + (sat_r - self.hf_r) * w;
        (out_l, out_r)
    }
}

/// Zero-allocation post-apocalyptic FM radio static, analog heterodyne carrier whistle,
/// and soft analog dust generator.
struct RadioStaticDsp {
    seed: u32,
    lp1_l: f32,
    lp2_l: f32,
    hp_l: f32,
    lp1_r: f32,
    lp2_r: f32,
    hp_r: f32,
    crackle_env: f32,
    crackle_val: f32,
    whistle_phase: f32,
}

impl Default for RadioStaticDsp {
    fn default() -> Self {
        Self {
            seed: 0x4E46_3031,
            lp1_l: 0.0,
            lp2_l: 0.0,
            hp_l: 0.0,
            lp1_r: 0.0,
            lp2_r: 0.0,
            hp_r: 0.0,
            crackle_env: 0.0,
            crackle_val: 0.0,
            whistle_phase: 0.0,
        }
    }
}

impl RadioStaticDsp {
    #[inline]
    fn next_white(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        ((self.seed >> 9) as f32 / (u32::MAX >> 9) as f32) * 2.0 - 1.0
    }

    #[inline]
    fn process(&mut self, amount: f32, tuning_off_center: f32, sr: f32) -> (f32, f32) {
        if amount <= 0.002 && tuning_off_center <= 0.02 {
            self.crackle_env = 0.0;
            return (0.0, 0.0);
        }
        let a = amount.clamp(0.0, 1.0);
        let wl = self.next_white();
        let wr = self.next_white();

        // Warm 2-pole band-pass FM air (removes both DC rumble and piercing digital hiss)
        self.lp1_l = flush_denormal(self.lp1_l + 0.22 * (wl - self.lp1_l));
        self.lp2_l = flush_denormal(self.lp2_l + 0.22 * (self.lp1_l - self.lp2_l));
        self.hp_l = flush_denormal(self.hp_l + 0.04 * (self.lp2_l - self.hp_l));
        let hiss_l = self.lp2_l - self.hp_l;

        self.lp1_r = flush_denormal(self.lp1_r + 0.22 * (wr - self.lp1_r));
        self.lp2_r = flush_denormal(self.lp2_r + 0.22 * (self.lp1_r - self.lp2_r));
        self.hp_r = flush_denormal(self.hp_r + 0.04 * (self.lp2_r - self.hp_r));
        let hiss_r = self.lp2_r - self.hp_r;

        // Soft, rare, exponentially damped vinyl/dust micro-crackle (never harsh full-scale clicks)
        self.crackle_env *= 0.92;
        let pop_threshold = (a * a * 18.0) as u32;
        if pop_threshold > 0 && (self.seed & 0xFFFF) < pop_threshold {
            self.crackle_val = self.next_white();
            self.crackle_env = (0.006 + a * 0.024).min(0.032);
        }
        let crackle = self.crackle_val * self.crackle_env;

        // Subtle analog heterodyne carrier whistle when tuning between FM stations
        let off = tuning_off_center.clamp(0.0, 1.0);
        let whistle = if off > 0.05 {
            let whistle_hz = 640.0 + off * 2_200.0;
            self.whistle_phase = (self.whistle_phase + whistle_hz / sr.max(8_000.0)).fract();
            let env = ((off - 0.05) / 0.95) * (1.0 - off * 0.35);
            (TAU * self.whistle_phase).sin() * env * a * 0.018
        } else {
            0.0
        };

        let gain = a * a * 0.11 + a * 0.018;
        (
            hiss_l * gain + crackle + whistle,
            hiss_r * gain + crackle * 0.72 + whistle * 0.85,
        )
    }
}

/// Zero-allocation multi-layer post-apocalyptic overlay soundscape generator:
/// 1) Cozy bunker rain-on-roof & sweeping wasteland wind (`rain`)
/// 2) Warm analog vinyl / fireplace crackle & room warmth (`vinyl`)
/// 3) Nocturnal forest / distant bunker transformer hum & soft night air (`night`)
struct AmbienceDsp {
    seed: u32,
    rain_lp_l: f32,
    rain_lp_r: f32,
    rain_hp_l: f32,
    rain_hp_r: f32,
    wind_svf: StereoSvf,
    wind_lfo_1: f32,
    wind_lfo_2: f32,
    crackle_env: f32,
    crackle_val: f32,
    hearth_lp: f32,
    hum_phase: f32,
    night_lfo: f32,
}

impl Default for AmbienceDsp {
    fn default() -> Self {
        Self {
            seed: 0xBA5E_1999,
            rain_lp_l: 0.0,
            rain_lp_r: 0.0,
            rain_hp_l: 0.0,
            rain_hp_r: 0.0,
            wind_svf: StereoSvf::default(),
            wind_lfo_1: 0.0,
            wind_lfo_2: 0.37,
            crackle_env: 0.0,
            crackle_val: 0.0,
            hearth_lp: 0.0,
            hum_phase: 0.0,
            night_lfo: 0.0,
        }
    }
}

impl AmbienceDsp {
    #[inline]
    fn next_white(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        ((self.seed >> 9) as f32 / (u32::MAX >> 9) as f32) * 2.0 - 1.0
    }

    #[inline]
    fn process(&mut self, rain: f32, vinyl: f32, night: f32, sr: f32) -> (f32, f32) {
        if rain <= 0.002 && vinyl <= 0.002 && night <= 0.002 {
            self.crackle_env = 0.0;
            return (0.0, 0.0);
        }
        let wl = self.next_white();
        let wr = self.next_white();

        let mut out_l = 0.0f32;
        let mut out_r = 0.0f32;

        // Layer 1: Cozy stereo rain + sweeping wasteland wind
        if rain > 0.002 {
            let a = rain.clamp(0.0, 1.0);
            self.rain_lp_l = flush_denormal(self.rain_lp_l + 0.16 * (wl - self.rain_lp_l));
            self.rain_hp_l =
                flush_denormal(self.rain_hp_l + 0.025 * (self.rain_lp_l - self.rain_hp_l));
            let rain_l = self.rain_lp_l - self.rain_hp_l;

            self.rain_lp_r = flush_denormal(self.rain_lp_r + 0.16 * (wr - self.rain_lp_r));
            self.rain_hp_r =
                flush_denormal(self.rain_hp_r + 0.025 * (self.rain_lp_r - self.rain_hp_r));
            let rain_r = self.rain_lp_r - self.rain_hp_r;

            self.wind_lfo_1 = (self.wind_lfo_1 + 0.055 / sr).fract();
            self.wind_lfo_2 = (self.wind_lfo_2 + 0.083 / sr).fract();
            let wind_hz = 260.0
                + 210.0 * (0.5 + 0.5 * (TAU * self.wind_lfo_1).sin())
                + 120.0 * (0.5 + 0.5 * (TAU * self.wind_lfo_2).sin());
            let (wind_l, wind_r) = self.wind_svf.process_mode(
                wl * 0.45,
                wr * 0.45,
                FilterMode::BandPass,
                wind_hz,
                0.68,
                sr,
            );

            let rain_gain = a * 0.062;
            let wind_gain = a * 0.052 * (0.55 + 0.45 * (TAU * self.wind_lfo_1).sin());
            out_l += rain_l * rain_gain + wind_l * wind_gain;
            out_r += rain_r * rain_gain + wind_r * wind_gain;
        }

        // Layer 2: Warm vinyl / cozy fireplace crackle + subtle sub-hearth warmth
        if vinyl > 0.002 {
            let v = vinyl.clamp(0.0, 1.0);
            self.hearth_lp = flush_denormal(self.hearth_lp + 0.022 * (wl - self.hearth_lp));
            self.crackle_env *= 0.90;
            let thresh = (v * 26.0) as u32;
            if thresh > 0 && (self.seed & 0xFFFF) < thresh {
                self.crackle_val = self.next_white();
                self.crackle_env = (0.010 + v * 0.026).min(0.036);
            }
            let pop = self.crackle_val * self.crackle_env;
            let warmth = self.hearth_lp * v * 0.055;
            out_l += pop + warmth;
            out_r += pop * 0.78 + warmth;
        }

        // Layer 3: Nocturnal bunker room hum & distant harmonic night air
        if night > 0.002 {
            let n = night.clamp(0.0, 1.0);
            self.hum_phase = (self.hum_phase + 55.0 / sr).fract();
            self.night_lfo = (self.night_lfo + 0.11 / sr).fract();
            let swell = 0.5 + 0.5 * (TAU * self.night_lfo).sin();
            let hum = ((TAU * self.hum_phase).sin() * 0.65
                + (TAU * self.hum_phase * 2.0).sin() * 0.25)
                * n
                * 0.022
                * (0.6 + 0.4 * swell);
            out_l += hum;
            out_r += hum * 0.92;
        }

        (out_l, out_r)
    }
}

pub struct SessionState {
    pub title: String,
    pub style: String,
    pub key: String,
    pub sample_rate: u32,
    pub playing: bool,
    pub bpm: f32,
    pub swing: f32,
    pub bars: u8,
    pub steps_per_bar: u8,
    step_accum_samples: f64,
    current_step: u16,
    just_started: bool,
    // NULLFUNK NF-01 Endless Radio & Autonomous DJ state
    pub endless_mode: bool,
    pub frequency_mhz: f32,
    pub station_name: String,
    pub signal_strength: f32,
    pub dj_log: String,
    pub current_genre: LiveGenre,
    pub energy: f32,
    pub mutation_rate: f32,
    pub radio_static: f32,
    pub tape_wear: f32,
    pub ambience: f32,
    pub vinyl_overlay: f32,
    pub night_overlay: f32,
    pub overlay_density: f32,
    pub mood_macro: f32,
    pub space_macro: f32,
    pub bar_counter: u64,
    pub evolution_seed: u64,
    current_progression: Vec<usize>,
    current_chord_degree: usize,
    target_bpm: f32,
    target_cutoff: f32,
    target_resonance: f32,
    target_static: f32,
    target_tape_wear: f32,
    target_delay_mix: f32,
    target_reverb_mix: f32,
    morph_bars_remaining: u8,
    morph_samples_remaining: f32,
    // Per-sample parameter smoothers (prevents clicks/zipper noise during morphs & slider drags)
    sm_cutoff: f32,
    sm_resonance: f32,
    sm_static: f32,
    sm_tape_wear: f32,
    sm_ambience: f32,
    sm_vinyl: f32,
    sm_night: f32,
    sm_delay_mix: f32,
    sm_reverb_mix: f32,
    sm_signal_atten: f32,
    sm_volume: f32,
    sm_play_gate: f32,
    // Lightweight zero-alloc oscilloscope & VU meter telemetry for the GUI
    meter_l: f32,
    meter_r: f32,
    scope_buf: [f32; 128],
    scope_idx: usize,
    scope_div: u32,
    next_track_uid: u64,
    pub tracks: Vec<LiveTrack>,
    pub sample_bank: SampleBank,
    sf2_engine: Option<Sf2Engine>,
    sf2_stage: StereoAcousticStage,
    pub master_fx: MasterFx,
    master_filter: StereoSvf,
    voices: Vec<Voice>,
    karplus_pool: Vec<KarplusString>,
    karplus_next_slot: usize,
    async_cloud: AsyncNoteCloud,
    delay: StereoDelay,
    reverb: StereoReverb,
    tape_dsp: TapeWearDsp,
    static_dsp: RadioStaticDsp,
    ambience_dsp: AmbienceDsp,
    low_end_mono: LowEndMono,
    stereo_imager: MasterStereoImager,
    master_eq: MasterToneEq,
    exciter: HarmonicExciter,
    bus_comp: BusCompressor,
    limiter: LookaheadLimiter,
    dc_blocker: DcBlocker,
    sidechain_env: f32,
    macro_lfo_phase: f32,
    voice_seed: u32,
    pending_triggers: Vec<(usize, u8, u8, Option<f32>, f32)>,
}

impl SessionState {
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8_000);
        let default_fx = MasterFx::default();
        let init_prog = generate_chord_progression(LiveGenre::BerlinTechno, 4, 0x4E46_3031);
        let init_deg = init_prog.first().copied().unwrap_or(0);
        Self {
            title: "NULLFUNK NF-01".to_string(),
            style: "berlin-techno".to_string(),
            key: "F minor".to_string(),
            sample_rate: sr,
            playing: false,
            bpm: 134.0,
            swing: 0.04,
            bars: 4,
            steps_per_bar: 16,
            step_accum_samples: 0.0,
            current_step: 0,
            just_started: true,
            endless_mode: true,
            frequency_mhz: 94.2,
            station_name: "BUNKER 04 // BERLIN DUST".to_string(),
            signal_strength: 1.0,
            dj_log: "NF-01 solar receiver online. Locked onto 94.2 MHz BUNKER 04 // BERLIN DUST."
                .to_string(),
            current_genre: LiveGenre::BerlinTechno,
            energy: 0.72,
            mutation_rate: 0.45,
            radio_static: 0.0,
            tape_wear: 0.14,
            ambience: 0.34,
            vinyl_overlay: 0.24,
            night_overlay: 0.18,
            overlay_density: 0.65,
            mood_macro: 0.68,
            space_macro: 0.48,
            bar_counter: 0,
            evolution_seed: runtime_entropy_seed(),
            current_progression: init_prog,
            current_chord_degree: init_deg,
            target_bpm: 134.0,
            target_cutoff: default_fx.filter_cutoff,
            target_resonance: default_fx.filter_resonance,
            target_static: 0.0,
            target_tape_wear: 0.14,
            target_delay_mix: default_fx.delay_mix,
            target_reverb_mix: default_fx.reverb_mix,
            morph_bars_remaining: 0,
            morph_samples_remaining: 0.0,
            sm_cutoff: default_fx.filter_cutoff,
            sm_resonance: default_fx.filter_resonance,
            sm_static: 0.0,
            sm_tape_wear: 0.14,
            sm_ambience: 0.0,
            sm_vinyl: 0.0,
            sm_night: 0.0,
            sm_delay_mix: default_fx.delay_mix,
            sm_reverb_mix: default_fx.reverb_mix,
            sm_signal_atten: 1.0,
            sm_volume: default_fx.volume,
            sm_play_gate: 0.0,
            meter_l: 0.0,
            meter_r: 0.0,
            scope_buf: [0.0; 128],
            scope_idx: 0,
            scope_div: 0,
            next_track_uid: 1,
            tracks: Vec::with_capacity(MAX_TRACKS_LIVE),
            sample_bank: SampleBank::with_builtin_samples(),
            sf2_engine: Sf2Engine::try_load_default(sr),
            sf2_stage: StereoAcousticStage::new(sr),
            master_fx: default_fx,
            master_filter: StereoSvf::default(),
            voices: Vec::with_capacity(MAX_VOICES),
            karplus_pool: (0..16).map(|_| KarplusString::default()).collect(),
            karplus_next_slot: 0,
            async_cloud: AsyncNoteCloud::default(),
            delay: StereoDelay::new(),
            reverb: StereoReverb::new(sr),
            tape_dsp: TapeWearDsp::default(),
            static_dsp: RadioStaticDsp::default(),
            ambience_dsp: AmbienceDsp::default(),
            low_end_mono: LowEndMono::default(),
            stereo_imager: MasterStereoImager::default(),
            master_eq: MasterToneEq::new(sr),
            exciter: HarmonicExciter::default(),
            bus_comp: BusCompressor::default(),
            limiter: LookaheadLimiter::default(),
            dc_blocker: DcBlocker::default(),
            sidechain_env: 0.0,
            macro_lfo_phase: ((runtime_entropy_seed() & 0xFFFF) as f32) / 65536.0,
            voice_seed: (runtime_entropy_seed() as u32) | 1,
            pending_triggers: Vec::with_capacity(32),
        }
    }

    fn alloc_track_uid(&mut self) -> u64 {
        let uid = self.next_track_uid;
        self.next_track_uid = self.next_track_uid.wrapping_add(1).max(1);
        uid
    }

    pub fn samples_per_step(&self) -> f64 {
        // Keep 16th-note pulse constant regardless of time signature (12 = 3/4, 14 = 7/8, 16 = 4/4, 18 = 9/8, 20 = 5/4)
        let seconds_per_step = (60.0 / f64::from(self.bpm.clamp(40.0, 240.0))) / 4.0;
        seconds_per_step * f64::from(self.sample_rate)
    }

    pub fn load_pattern(&mut self, pattern: &MusicPattern, auto_play: bool) {
        self.title = pattern.title.clone();
        self.style = pattern.style.clone();
        self.key = pattern.key.clone();
        self.bpm = f32::from(pattern.bpm.clamp(40, 240));
        let genre = LiveGenre::parse(&pattern.style);
        self.current_genre = genre;
        let st = station_info_for_genre(genre);
        self.frequency_mhz = st.frequency_mhz;
        self.station_name = st.name.to_string();
        self.signal_strength = 1.0;
        self.target_bpm = self.bpm;
        self.morph_bars_remaining = 0;
        self.morph_samples_remaining = 0.0;
        self.swing = genre.default_swing();
        self.bars = pattern.bars.clamp(1, 16);
        self.steps_per_bar = pattern.steps_per_bar.clamp(4, 32);
        let prog = generate_chord_progression(genre, self.bars.clamp(1, 8), self.evolution_seed);
        self.current_chord_degree = prog.first().copied().unwrap_or(0);
        self.current_progression = prog;
        self.tracks.clear();
        // Gracefully fade out existing ringing synth voices over ~20 ms instead of hard-cutting waveforms
        for v in &mut self.voices {
            v.track_idx = usize::MAX;
            v.released = true;
            v.release_sec = 0.0;
            v.fast_release_dur = Some(0.020);
        }
        // Cleanly silence Karplus-Strong plucks, async cloud, delay/reverb tails, and SF2 voices
        // so previous station plucks ("pling, pling") never bleed into the new station.
        for ks in &mut self.karplus_pool {
            ks.active = false;
            ks.track_idx = 0;
            ks.buf.fill(0.0);
        }
        self.async_cloud.reset();
        self.delay.clear();
        self.reverb.clear();
        if let Some(sf2) = self.sf2_engine.as_mut() {
            sf2.stop_all_immediate();
        }
        self.sidechain_env = 0.0;

        let has_sf2 = self.sf2_engine.is_some();
        for (idx, t) in pattern.tracks.iter().enumerate() {
            let low = t.name.to_lowercase();
            let sampler_or = |sample_name: &str, root: u8, fallback: SynthPatch| {
                if self.sample_bank.get(sample_name).is_some() {
                    SynthPatch::Sampler {
                        sample_name: sample_name.to_string(),
                        pitched: true,
                        root_pitch: root,
                    }
                } else {
                    fallback
                }
            };
            let sf2_or = |program: u8, fallback: SynthPatch| {
                if has_sf2 {
                    SynthPatch::SoundFont { program, bank: 0 }
                } else {
                    fallback
                }
            };
            // Multi-sampled SoundFont2 + CC0 acoustic instruments + VA synths across all 28 genres
            let patch = match genre {
                LiveGenre::LofiHiphop => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => sf2_or(32, SynthPatch::SubDrone), // Acoustic Upright Bass
                    Instrument::Chords => {
                        sf2_or(4, sampler_or("fm-rhodes", 60, SynthPatch::LoFiKeys)) // Rhodes EP
                    }
                    Instrument::Pad => sampler_or("pipe-organ-pad", 48, SynthPatch::TapePad),
                    Instrument::Lead | Instrument::Arp => sampler_or(
                        if low.contains("kalimba") {
                            "kenya-kalimba"
                        } else {
                            "upright-piano"
                        },
                        69,
                        SynthPatch::AcousticPluck,
                    ),
                },
                LiveGenre::Ambient => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => sampler_or("pipe-organ-pad", 48, SynthPatch::SubDrone),
                    Instrument::Pad | Instrument::Chords => {
                        sampler_or("wine-glasses", 63, SynthPatch::TapePad)
                    }
                    Instrument::Lead | Instrument::Arp => {
                        if low.contains("echo") || low.contains("stab") {
                            sampler_or("kenya-kalimba", 69, SynthPatch::GlassPluck)
                        } else {
                            sampler_or("concert-harp", 69, SynthPatch::AcousticPluck)
                        }
                    }
                },
                LiveGenre::DarkAmbient => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => SynthPatch::SubDrone,
                    Instrument::Pad | Instrument::Chords => {
                        sf2_or(19, sampler_or("pipe-organ-pad", 48, SynthPatch::TapePad)) // Pipe Organ
                    }
                    Instrument::Lead | Instrument::Arp => {
                        if low.contains("echo") || low.contains("sub") {
                            sampler_or("wine-glasses", 63, SynthPatch::GlassPluck)
                        } else {
                            sampler_or("hand-chimes", 72, SynthPatch::FmBell)
                        }
                    }
                },
                LiveGenre::Drone => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => SynthPatch::SubDrone,
                    Instrument::Pad => SynthPatch::TapePad,
                    Instrument::Chords => sampler_or("wine-glasses", 63, SynthPatch::WarmPad),
                    Instrument::Lead | Instrument::Arp => {
                        sampler_or("hand-chimes", 72, SynthPatch::GlassPluck)
                    }
                },
                LiveGenre::Jazz => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    // Studio multi-sampled Acoustic Upright Bass (GM 32)
                    Instrument::Bass => sf2_or(32, SynthPatch::AcousticPluck),
                    // Studio multi-sampled Rhodes EP (GM 4) / Acoustic Grand Piano
                    Instrument::Chords | Instrument::Pad => {
                        sf2_or(4, sampler_or("upright-piano", 69, SynthPatch::LoFiKeys))
                    }
                    // Studio multi-sampled Jazz Vibraphone (GM 11) — warm, mellow, zero flute!
                    Instrument::Lead | Instrument::Arp => {
                        sf2_or(11, sampler_or("fm-rhodes", 60, SynthPatch::ElectricPiano))
                    }
                },
                LiveGenre::BossaNova => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => sf2_or(32, SynthPatch::AcousticPluck), // Acoustic Bass
                    Instrument::Chords => {
                        sf2_or(
                            24,
                            sampler_or("concert-harp", 69, SynthPatch::AcousticPluck),
                        ) // Nylon Acoustic Guitar
                    }
                    Instrument::Pad | Instrument::Lead | Instrument::Arp => {
                        sf2_or(4, sampler_or("fm-rhodes", 60, SynthPatch::ElectricPiano)) // Warm Rhodes
                    }
                },
                LiveGenre::SoulFunk => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => sf2_or(36, sf2_or(33, SynthPatch::AcidBass)), // Slap / Finger Bass
                    Instrument::Chords => {
                        sf2_or(7, sampler_or("fm-rhodes", 60, SynthPatch::ElectricPiano)) // Clavinet
                    }
                    Instrument::Pad => sf2_or(4, SynthPatch::WarmPad), // Rhodes
                    Instrument::Lead | Instrument::Arp => {
                        sf2_or(61, SynthPatch::SuperSaw) // Brass Section stabs
                    }
                },
                LiveGenre::ReggaeDub => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => SynthPatch::SubDrone,
                    Instrument::Chords => {
                        sf2_or(16, sf2_or(27, SynthPatch::ElectricPiano)) // Drawbar Organ / Clean Guitar skank
                    }
                    Instrument::Pad => sf2_or(16, SynthPatch::TapePad),
                    Instrument::Lead | Instrument::Arp => {
                        sf2_or(61, sampler_or("dub-chord-stab", 60, SynthPatch::GlassPluck)) // Dub Brass / Stab
                    }
                },
                LiveGenre::Downtempo => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => SynthPatch::SubDrone,
                    Instrument::Chords => {
                        sf2_or(4, sampler_or("fm-rhodes", 60, SynthPatch::LoFiKeys)) // Rhodes
                    }
                    Instrument::Pad => sf2_or(48, SynthPatch::TapePad), // String Ensemble
                    Instrument::Lead | Instrument::Arp => {
                        sampler_or("upright-piano", 69, SynthPatch::AcousticPluck)
                    }
                },
                LiveGenre::Afrobeat => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => sf2_or(33, SynthPatch::AcidBass), // Electric Finger Bass
                    Instrument::Chords => {
                        sf2_or(12, sampler_or("marimba", 60, SynthPatch::ElectricPiano))
                    } // Marimba / Organ
                    Instrument::Pad => sf2_or(16, SynthPatch::WarmPad),
                    Instrument::Lead | Instrument::Arp => {
                        sf2_or(61, SynthPatch::SuperSaw) // Afrobeat Brass Section
                    }
                },
                LiveGenre::Classical => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => {
                        sf2_or(42, sampler_or("pipe-organ-pad", 48, SynthPatch::SubDrone))
                    } // Cello
                    Instrument::Pad => {
                        sf2_or(48, sampler_or("wine-glasses", 63, SynthPatch::TapePad))
                    } // String Ensemble
                    Instrument::Arp => sf2_or(
                        46,
                        sampler_or("concert-harp", 69, SynthPatch::AcousticPluck),
                    ), // Orchestral Harp
                    Instrument::Lead | Instrument::Chords => {
                        sf2_or(0, sampler_or("upright-piano", 69, SynthPatch::LoFiKeys)) // Acoustic Grand Piano
                    }
                },
                LiveGenre::NeoClassical => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => {
                        sf2_or(42, sampler_or("pipe-organ-pad", 48, SynthPatch::SubDrone)) // Solo Cello
                    }
                    Instrument::Chords => {
                        sampler_or("upright-piano", 69, sf2_or(0, SynthPatch::LoFiKeys)) // Intimate felt upright piano
                    }
                    Instrument::Arp => {
                        sampler_or("upright-piano", 69, sf2_or(0, SynthPatch::AcousticPluck))
                    }
                    Instrument::Pad => sf2_or(48, SynthPatch::TapePad),
                    Instrument::Lead => {
                        sf2_or(40, sampler_or("upright-piano", 69, SynthPatch::LoFiKeys)) // Violin / Felt Piano
                    }
                },
                LiveGenre::Rock => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => sf2_or(33, SynthPatch::AcidBass), // Electric Finger Bass
                    Instrument::Chords | Instrument::Lead => sf2_or(29, SynthPatch::SuperSaw), // Overdriven Guitar
                    _ => SynthPatch::from_instrument(t.instrument),
                },
                LiveGenre::Shoegaze => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => sf2_or(33, SynthPatch::AcidBass), // Electric Bass
                    Instrument::Chords => sf2_or(29, SynthPatch::SuperSaw), // Overdriven Wall-of-Sound Guitar
                    Instrument::Pad => SynthPatch::TapePad,
                    Instrument::Lead | Instrument::Arp => SynthPatch::SuperSaw,
                },
                LiveGenre::PostRock => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => sf2_or(33, SynthPatch::SubDrone), // Electric Bass
                    Instrument::Arp | Instrument::Lead => {
                        sf2_or(25, SynthPatch::AcousticPluck) // Steel Acoustic Guitar / Clean Pluck
                    }
                    Instrument::Pad | Instrument::Chords => sf2_or(48, SynthPatch::TapePad), // Soaring String Ensemble
                },
                LiveGenre::MinimalTechno => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => SynthPatch::SubDrone,
                    Instrument::Arp => SynthPatch::GlassPluck,
                    Instrument::Pad => SynthPatch::TapePad,
                    _ => sampler_or("dub-chord-stab", 60, SynthPatch::GlassPluck),
                },
                LiveGenre::DubTechno => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => SynthPatch::SubDrone,
                    Instrument::Pad => sampler_or("pipe-organ-pad", 48, SynthPatch::TapePad),
                    _ => sampler_or("fm-rhodes", 60, SynthPatch::LoFiKeys),
                },
                LiveGenre::DeepHouse => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => SynthPatch::SubDrone,
                    Instrument::Chords => {
                        sf2_or(4, sampler_or("fm-rhodes", 60, SynthPatch::ElectricPiano)) // Warm Rhodes 9ths
                    }
                    Instrument::Pad => SynthPatch::WarmPad,
                    _ => SynthPatch::ElectricPiano,
                },
                LiveGenre::Synthwave => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => SynthPatch::AcidBass, // Classic Moog/Juno pulsing octave bass
                    Instrument::Chords | Instrument::Pad => SynthPatch::WarmPad, // Wide Juno-106 PWM chords
                    Instrument::Arp => SynthPatch::FmBell, // Shimmering DX7 outrun arp
                    Instrument::Lead => SynthPatch::SuperSaw, // Lush wide JP-8000 lead
                },
                LiveGenre::Vaporwave => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => SynthPatch::SubDrone,
                    Instrument::Chords => {
                        sf2_or(4, sampler_or("fm-rhodes", 60, SynthPatch::LoFiKeys)) // Tape-worn Rhodes
                    }
                    Instrument::Pad => SynthPatch::WarmPad,
                    Instrument::Lead | Instrument::Arp => SynthPatch::FmBell, // Shimmering DX7 Bells
                },
                LiveGenre::LiquidDnb => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => SynthPatch::SubDrone,
                    Instrument::Chords => {
                        sf2_or(4, sampler_or("fm-rhodes", 60, SynthPatch::ElectricPiano)) // Lush Liquid Rhodes
                    }
                    Instrument::Pad => SynthPatch::WarmPad,
                    _ => SynthPatch::ElectricPiano,
                },
                _ => {
                    if low.contains("dub-stab") || low.contains("dub-echo") {
                        sampler_or("dub-chord-stab", 60, SynthPatch::WarmPad)
                    } else if low.contains("kalimba") {
                        sampler_or("kenya-kalimba", 69, SynthPatch::GlassPluck)
                    } else if low.contains("drone") || low.contains("sub-bass") {
                        SynthPatch::SubDrone
                    } else if low.contains("tape-pad") || t.instrument == Instrument::Pad {
                        SynthPatch::TapePad
                    } else if low.contains("glass") || low.contains("pluck") {
                        SynthPatch::AcousticPluck
                    } else if t.instrument == Instrument::Chords {
                        sampler_or("fm-rhodes", 60, SynthPatch::ElectricPiano)
                    } else {
                        SynthPatch::from_instrument(t.instrument)
                    }
                }
            };
            let mut track = LiveTrack::new_for_style(
                t.name.clone(),
                t.name.clone(),
                t.channel,
                patch,
                &pattern.style,
            );
            track.uid = self.alloc_track_uid();
            // Wide, studio-staged stereo placement (keep kick & bass dead center)
            track.pan = match track.role {
                TrackRole::Drums | TrackRole::Bass => 0.0,
                TrackRole::Chords => -0.34,
                TrackRole::Pad => -0.20,
                TrackRole::Lead | TrackRole::Arp => 0.38,
                TrackRole::DubStab => {
                    if idx.is_multiple_of(2) {
                        0.34
                    } else {
                        -0.34
                    }
                }
            };
            // Genre-specific headroom balance & signature FX sends across all 28 genres
            match genre {
                LiveGenre::Ambient => {
                    track.volume = (track.volume * 1.72).clamp(0.65, 1.50);
                    track.reverb_send = track.reverb_send.max(0.58);
                    track.delay_send = track.delay_send.max(0.34);
                }
                LiveGenre::DarkAmbient | LiveGenre::Drone => {
                    track.volume = (track.volume * 1.48).clamp(0.55, 1.38);
                    track.reverb_send = track.reverb_send.max(0.56);
                    track.delay_send = track.delay_send.max(0.32);
                    if genre == LiveGenre::Drone {
                        track.chorus = track.chorus.max(0.45);
                    }
                }
                LiveGenre::Classical | LiveGenre::NeoClassical => {
                    track.volume = (track.volume * 1.45).clamp(0.75, 1.45);
                    track.reverb_send = track.reverb_send.max(0.54);
                }
                LiveGenre::Jazz => {
                    if track.role == TrackRole::Bass {
                        track.volume = 0.78;
                    } else if matches!(track.role, TrackRole::Chords | TrackRole::Lead) {
                        track.volume = 1.24;
                    }
                }
                LiveGenre::BossaNova | LiveGenre::SoulFunk | LiveGenre::Afrobeat => {
                    if track.role == TrackRole::Bass {
                        track.volume = 0.56;
                    } else if matches!(
                        track.role,
                        TrackRole::Chords | TrackRole::Lead | TrackRole::DubStab
                    ) {
                        track.volume = 0.94;
                    }
                }
                LiveGenre::ReggaeDub => {
                    if track.role == TrackRole::Bass {
                        track.volume = 0.62;
                    } else if matches!(track.role, TrackRole::Chords | TrackRole::DubStab) {
                        track.delay_send = 0.68;
                        track.reverb_send = 0.44;
                    }
                }
                LiveGenre::DeepHouse => {
                    if matches!(track.role, TrackRole::Chords | TrackRole::Pad) {
                        track.chorus = 0.62;
                        track.reverb_send = 0.42;
                    }
                }
                LiveGenre::Synthwave => {
                    if track.role == TrackRole::Bass {
                        track.volume = 0.48;
                    } else if matches!(track.role, TrackRole::Chords | TrackRole::Pad) {
                        track.volume = 0.96;
                        track.chorus = 0.64;
                        track.reverb_send = 0.52;
                        track.delay_send = 0.30;
                    } else if matches!(track.role, TrackRole::Lead | TrackRole::Arp) {
                        track.volume = 0.94;
                        track.chorus = 0.48;
                        track.delay_send = 0.42;
                        track.reverb_send = 0.38;
                    }
                }
                LiveGenre::Vaporwave => {
                    track.volume = (track.volume * 1.24).clamp(0.65, 1.35);
                    if track.role != TrackRole::Drums {
                        track.chorus = 0.72;
                        track.reverb_send = 0.65;
                        track.delay_send = 0.36;
                    }
                }
                LiveGenre::Shoegaze => {
                    if matches!(track.role, TrackRole::Chords | TrackRole::Pad) {
                        track.reverb_send = 0.68;
                        track.chorus = 0.58;
                        track.volume = (track.volume * 1.12).clamp(0.50, 1.18);
                    }
                }
                LiveGenre::PostRock => {
                    if matches!(track.role, TrackRole::Arp | TrackRole::Pad) {
                        track.reverb_send = 0.60;
                        track.delay_send = 0.44;
                    }
                }
                LiveGenre::Downtempo | LiveGenre::LiquidDnb => {
                    if track.role == TrackRole::Bass {
                        track.volume = 0.54;
                    } else if matches!(track.role, TrackRole::Chords | TrackRole::Pad) {
                        track.reverb_send = 0.44;
                        track.delay_send = 0.36;
                    }
                }
                LiveGenre::LofiHiphop | LiveGenre::DubTechno if track.role == TrackRole::Bass => {
                    track.volume = 0.46;
                }
                _ => {}
            }
            let clip = Clip {
                id: "main".to_string(),
                name: format!("{} main", t.name),
                bars: pattern.bars,
                steps_per_bar: pattern.steps_per_bar,
                notes: t.notes.clone(),
            };
            track.clips.insert("main".to_string(), clip);
            track.active_clip = Some("main".to_string());
            self.tracks.push(track);
        }

        self.current_step = 0;
        self.step_accum_samples = 0.0;
        self.just_started = true;
        if auto_play {
            self.playing = true;
        }
    }

    pub fn export_pattern(&self) -> Result<MusicPattern> {
        let mut tracks = Vec::new();
        for t in &self.tracks {
            if t.mute {
                continue;
            }
            let notes = t
                .active_clip
                .as_ref()
                .and_then(|cid| t.clips.get(cid))
                .map(|c| c.notes.clone())
                .unwrap_or_default();
            if notes.is_empty() {
                continue;
            }
            let inst = t.patch.to_instrument();
            let channel = if inst == Instrument::Drums {
                9
            } else {
                t.channel.min(15)
            };
            tracks.push(Track {
                name: t.name.clone(),
                instrument: inst,
                channel,
                notes,
            });
        }

        let pattern = MusicPattern {
            title: self.title.clone(),
            style: self.style.clone(),
            bpm: self.bpm.round().clamp(40.0, 240.0) as u16,
            key: self.key.clone(),
            bars: self.bars.clamp(1, 16),
            steps_per_bar: self.steps_per_bar.clamp(4, 32),
            tracks,
        };
        pattern.validate()?;
        Ok(pattern)
    }

    pub fn find_track_index(&self, id_or_name: &str) -> Option<usize> {
        self.tracks
            .iter()
            .position(|t| t.id == id_or_name || t.name.eq_ignore_ascii_case(id_or_name))
    }

    pub fn trigger_note_on(
        &mut self,
        track_id: &str,
        pitch: u8,
        velocity: u8,
        gate_sec: Option<f32>,
    ) -> bool {
        let Some(idx) = self.find_track_index(track_id) else {
            return false;
        };
        self.trigger_note_on_idx(idx, pitch, velocity, gate_sec, 0.0);
        true
    }

    fn trigger_note_on_idx(
        &mut self,
        idx: usize,
        pitch: u8,
        velocity: u8,
        gate_sec: Option<f32>,
        start_delay_sec: f32,
    ) {
        let Some(track) = self.tracks.get(idx) else {
            return;
        };
        let vel = f32::from(velocity.clamp(1, 127)) / 127.0;
        let sr = self.sample_rate as f32;

        // Trigger club sidechain ducking when kick fires on a drums track
        if matches!(track.patch, SynthPatch::Drums) && (pitch == 35 || pitch == 36) && !track.mute {
            self.sidechain_env = 1.0;
        }

        // Multi-sampled SoundFont2 acoustic instruments (`rustysynth`)
        if let SynthPatch::SoundFont { program, bank } = track.patch {
            if !track.mute
                && let Some(sf2) = self.sf2_engine.as_mut()
            {
                // Map track idx -> MIDI channel 0..=15 skipping GM percussion channel 9
                let mut ch = (idx % 15) as u8;
                if ch >= 9 {
                    ch += 1;
                }
                let eff_vol = (track.volume * track.auto_layer_gain).clamp(0.05, 1.4);
                sf2.note_on(
                    ch,
                    bank,
                    program,
                    pitch.min(127),
                    velocity.clamp(1, 127),
                    gate_sec,
                    track.pan,
                    eff_vol,
                );
            }
            return;
        }

        let micro_cents = if !matches!(track.patch, SynthPatch::Drums) {
            microtonal_cents_for_pitch(&self.key, pitch.min(127), self.current_genre)
        } else {
            0.0
        };
        let micro_ratio = if micro_cents.abs() > 0.01 {
            2.0_f32.powf(micro_cents / 1200.0)
        } else {
            1.0
        };

        // Physical waveguide Karplus-Strong acoustic pluck uses the zero-alloc resonator pool
        if matches!(track.patch, SynthPatch::AcousticPluck) {
            let track_uid = track.uid;
            let slot = self
                .karplus_pool
                .iter()
                .position(|k| !k.active)
                .unwrap_or_else(|| {
                    let s = self.karplus_next_slot;
                    self.karplus_next_slot = (self.karplus_next_slot + 1) % self.karplus_pool.len();
                    s
                });
            self.karplus_pool[slot].pluck(
                idx,
                track_uid,
                pitch.min(127),
                micro_cents,
                vel,
                start_delay_sec,
                sr,
                &mut self.voice_seed,
            );
            return;
        }

        // Hi-hat choke group: closed hat (42) or pedal/shaker (44) chokes ringing open hat (46) over 15 ms
        if matches!(track.patch, SynthPatch::Drums) && (pitch == 42 || pitch == 44) {
            for v in &mut self.voices {
                if v.track_idx == idx && v.pitch == 46 && v.fast_release_dur.is_none() {
                    v.released = true;
                    v.release_sec = 0.0;
                    v.fast_release_dur = Some(0.015);
                }
            }
        }

        // Advance voice PRNG once for micro-pitch jitter & analog detune
        let mut next_rand = || -> f32 {
            self.voice_seed = self
                .voice_seed
                .wrapping_mul(1_664_525)
                .wrapping_add(1_013_904_223);
            ((self.voice_seed >> 9) as f32 / (u32::MAX >> 9) as f32) * 2.0 - 1.0
        };
        let pitch_jitter_r = next_rand();
        let track_uid = track.uid;

        // True monophonic legato pitch glide (35-60 ms slew) & velocity-driven accent for AcidBass
        if matches!(track.patch, SynthPatch::AcidBass) {
            let target_f =
                midi_to_hz(pitch.min(127)) * micro_ratio * (1.0 + pitch_jitter_r * 0.0018);
            let accent = ((vel - 0.62) / 0.38).clamp(0.0, 1.0);
            if let Some(existing) = self
                .voices
                .iter_mut()
                .rev()
                .find(|v| v.track_idx == idx && !v.released && v.fast_release_dur.is_none())
            {
                existing.pitch = pitch.min(127);
                existing.target_freq = target_f;
                existing.glide_rate = (1.0 - (-1.0 / (0.045 * sr)).exp()).clamp(0.0005, 0.25);
                existing.velocity = vel;
                existing.accent = accent;
                existing.gate_sec = gate_sec.map(|g| existing.age_sec + g);
                if accent > 0.35 {
                    // Re-excite filter envelope on accented legato slides
                    existing.age_sec = 0.0;
                }
                return;
            }
        }

        let is_organic_synth = matches!(
            track.patch,
            SynthPatch::LoFiKeys
                | SynthPatch::TapePad
                | SynthPatch::WarmPad
                | SynthPatch::ElectricPiano
                | SynthPatch::GlassPluck
                | SynthPatch::SuperSaw
                | SynthPatch::AcidBass
                | SynthPatch::SubDrone
                | SynthPatch::FmBell
                | SynthPatch::Sampler { .. }
        );
        let detune_ratio = if is_organic_synth {
            // Subtle ±3-5 cents analog pitch warmth + microtonal scale inflection (Maqam / JI)
            (1.0 + pitch_jitter_r * 0.0022) * micro_ratio
        } else {
            micro_ratio
        };

        let kind = match &track.patch {
            SynthPatch::Drums => {
                if let Some(sample_name) = track.drum_kit.get(&pitch)
                    && let Some(data) = self.sample_bank.get(sample_name)
                {
                    // Anti-machine-gun micro-pitch jitter (±0.4% kicks, ±1.5% hats/snares/perc)
                    let jitter_span = if pitch == 35 || pitch == 36 {
                        0.004
                    } else {
                        0.015
                    };
                    let rate_jitter = 1.0 + f64::from(pitch_jitter_r * jitter_span);
                    // Velocity-to-LPF cutoff (2.5 kHz..18 kHz): ghost notes sound soft & warm
                    let vel_lp = (2_500.0 + vel * vel * 15_500.0).clamp(2_500.0, 18_000.0);
                    VoiceKind::Sample {
                        rate_ratio: (f64::from(data.sample_rate) / f64::from(sr)) * rate_jitter,
                        data,
                        pos: 0.0,
                        attack_sec: 0.0,
                        release_dur: 0.12,
                        warm_lp_hz: vel_lp,
                        loop_range: None,
                        loop_xfade: 0.0,
                        drift_depth: 0.0,
                    }
                } else {
                    VoiceKind::Synth(SynthPatch::Drums)
                }
            }
            SynthPatch::Sampler {
                sample_name,
                pitched,
                root_pitch,
            } => {
                if let Some(data) = self.sample_bank.get(sample_name) {
                    let pitch_ratio = if *pitched {
                        2.0_f64.powf((f64::from(pitch) - f64::from(*root_pitch)) / 12.0)
                            * f64::from(detune_ratio)
                    } else {
                        1.0
                    };
                    let s_low = sample_name.to_lowercase();
                    let (attack_sec, release_dur, base_lp_hz) = if s_low.contains("wine-glasses")
                        || s_low.contains("pipe-organ")
                        || s_low.contains("choir")
                    {
                        (0.18, 0.65, 3_200.0)
                    } else if s_low.contains("tenor-sax") || s_low.contains("baroque-flute") {
                        (0.04, 0.32, 4_200.0)
                    } else if s_low.contains("upright-piano") || s_low.contains("fm-rhodes") {
                        (0.004, 0.38, 4_400.0)
                    } else if s_low.contains("harp") || s_low.contains("kalimba") {
                        (0.002, 0.42, 6_200.0)
                    } else {
                        (0.004, 0.28, 7_500.0)
                    };
                    // Velocity-to-brightness for sampled instruments
                    let warm_lp_hz = (base_lp_hz * (0.55 + 0.60 * vel)).clamp(1_400.0, 16_000.0);
                    // Crossfaded sustain loop for long acoustic pad/wind samples
                    let wants_loop = s_low.contains("pipe-organ")
                        || s_low.contains("wine-glasses")
                        || s_low.contains("tenor-sax")
                        || s_low.contains("baroque-flute");
                    let len_f = data.len_frames() as f64;
                    let (loop_range, loop_xfade) = if wants_loop && len_f > f64::from(sr) * 0.45 {
                        let ls = len_f * 0.25;
                        let le = len_f * 0.85;
                        let xf = (len_f * 0.12).clamp(256.0, 4_410.0).min((le - ls) * 0.4);
                        (Some((ls, le)), xf)
                    } else {
                        (None, 0.0)
                    };
                    VoiceKind::Sample {
                        rate_ratio: (f64::from(data.sample_rate) / f64::from(sr)) * pitch_ratio,
                        data,
                        pos: 0.0,
                        attack_sec,
                        release_dur,
                        warm_lp_hz,
                        loop_range,
                        loop_xfade,
                        drift_depth: if *pitched { 0.0014 } else { 0.0 },
                    }
                } else {
                    VoiceKind::Synth(SynthPatch::LoFiKeys)
                }
            }
            other => VoiceKind::Synth(other.clone()),
        };

        // Click-free voice stealing: apply a quick 3 ms micro-fadeout instead of abrupt removal
        if self.voices.len() >= MAX_VOICES {
            let victim_idx = self
                .voices
                .iter()
                .position(|v| v.released && v.fast_release_dur.is_none())
                .or_else(|| {
                    self.voices
                        .iter()
                        .position(|v| v.fast_release_dur.is_none())
                });
            if let Some(vi) = victim_idx {
                let victim = &mut self.voices[vi];
                victim.released = true;
                victim.release_sec = 0.0;
                victim.fast_release_dur = Some(0.003);
            }
            if self.voices.len() >= MAX_VOICES + 8 {
                self.voices.remove(0);
            }
        }

        // Randomize initial oscillator phases for non-drum synth voices so attacks never phase-stack
        let is_drum_voice = matches!(kind, VoiceKind::Synth(SynthPatch::Drums));
        let mut phases = [0.0f32; 7];
        if !is_drum_voice {
            for p in &mut phases {
                *p = (next_rand() * 0.5 + 0.5).fract();
            }
        }
        // Per-voice analog component dispersion (±6% VCF cutoff / envelope tolerance like Prophet-5/Diva)
        let dispersion = 1.0 + next_rand() * 0.06;
        // Expressive genre- & mode-aware pitch bending & delayed vibrato
        let bend_roll = next_rand() * 0.5 + 0.5; // 0.0..1.0
        let eastern = is_eastern_mode(&self.key);
        let track_role = self.tracks[idx].role;
        let (bend_semitones, bend_tau_sec, vibrato_rate_hz, vibrato_depth_cents, vibrato_delay_sec): (f32, f32, f32, f32, f32) =
            if is_drum_voice {
                (0.0, 0.05, 0.0, 0.0, 0.0)
            } else if track_role == TrackRole::Lead && eastern {
                // Eastern / Maqam / Japanese expressive micro-ornament slide + subtle delayed vibrato
                let bend = if bend_roll < 0.42 {
                    -0.55 - (bend_roll * 1.1) // quarter-tone to semitone scoop-up
                } else if bend_roll < 0.62 {
                    0.50 // graceful micro-slide down
                } else {
                    0.0
                };
                (bend, 0.065, 5.4, 16.0, 0.18)
            } else if track_role == TrackRole::Lead
                && matches!(
                    self.current_genre,
                    LiveGenre::Jazz
                        | LiveGenre::SoulFunk
                        | LiveGenre::Rock
                        | LiveGenre::Shoegaze
                        | LiveGenre::Downtempo
                        | LiveGenre::LofiHiphop
                        | LiveGenre::BossaNova
                )
            {
                // Blues / jazz / rock expressive scoop-up bend & warm vibrato
                let bend = if bend_roll < 0.28 {
                    -1.0 - (bend_roll * 2.5) // -1 to -1.7 semitone blues scoop
                } else if bend_roll < 0.38 {
                    -0.5
                } else {
                    0.0
                };
                (bend, 0.055, 5.0, 11.0, 0.24)
            } else if track_role == TrackRole::Bass
                && matches!(self.current_genre, LiveGenre::Dubstep | LiveGenre::Trap)
                && bend_roll < 0.22
            {
                // Heavy 808 / dubstep pitch drop into root
                (2.0, 0.045, 0.0, 0.0, 0.0)
            } else if matches!(track_role, TrackRole::Lead | TrackRole::Pad)
                && matches!(
                    self.current_genre,
                    LiveGenre::Classical | LiveGenre::NeoClassical | LiveGenre::Ambient
                )
            {
                // Expressive string/wind delayed vibrato (no scoop bend)
                (0.0, 0.05, 4.8, 9.0, 0.30)
            } else {
                (0.0, 0.05, 0.0, 0.0, 0.0)
            };
        let bend_decay_rate = if bend_semitones.abs() > 1e-4 {
            (-1.0 / (bend_tau_sec.max(0.015) * sr)).exp()
        } else {
            0.0
        };

        let init_freq = midi_to_hz(pitch.min(127)) * detune_ratio;
        let accent = ((vel - 0.62) / 0.38).clamp(0.0, 1.0);
        self.voices.push(Voice {
            track_idx: idx,
            track_uid,
            pitch: pitch.min(127),
            velocity: vel,
            kind,
            phases,
            voice_filter: StereoSvf::default(),
            ladder: StereoLadderFilter::default(),
            voice_hp: StereoOnePoleHp::default(),
            dispersion,
            age_sec: 0.0,
            start_delay_sec: start_delay_sec.clamp(0.0, 0.045),
            detune_ratio,
            current_freq: init_freq,
            target_freq: init_freq,
            glide_rate: 0.0,
            bend_semitones,
            bend_decay_rate,
            vibrato_rate_hz,
            vibrato_depth_cents,
            vibrato_delay_sec,
            accent,
            gate_sec,
            released: false,
            release_sec: 0.0,
            fast_release_dur: None,
            noise_seed: self.voice_seed,
        });
    }

    pub fn trigger_note_off(&mut self, track_id: &str, pitch: u8) {
        let Some(idx) = self.find_track_index(track_id) else {
            return;
        };
        if matches!(self.tracks[idx].patch, SynthPatch::SoundFont { .. })
            && let Some(sf2) = self.sf2_engine.as_mut()
        {
            let mut ch = (idx % 15) as u8;
            if ch >= 9 {
                ch += 1;
            }
            sf2.note_off(ch, pitch.min(127));
        }
        let uid = self.tracks[idx].uid;
        for v in &mut self.voices {
            if v.track_uid == uid && v.pitch == pitch && !v.released {
                v.released = true;
            }
        }
    }

    pub fn handle_midi_message(&mut self, msg: &[u8]) {
        if msg.is_empty() {
            return;
        }
        let status = msg[0] & 0xF0;
        let channel = msg[0] & 0x0F;

        let matching_ids: Vec<String> = self
            .tracks
            .iter()
            .filter(|t| t.channel == channel)
            .map(|t| t.id.clone())
            .collect();

        match status {
            0x90 if msg.len() >= 3 => {
                let pitch = msg[1] & 0x7F;
                let vel = msg[2] & 0x7F;
                for tid in matching_ids {
                    if vel == 0 {
                        self.trigger_note_off(&tid, pitch);
                    } else {
                        self.trigger_note_on(&tid, pitch, vel, None);
                    }
                }
            }
            0x80 if msg.len() >= 3 => {
                let pitch = msg[1] & 0x7F;
                for tid in matching_ids {
                    self.trigger_note_off(&tid, pitch);
                }
            }
            0xB0 if msg.len() >= 3 => {
                let cc = msg[1] & 0x7F;
                let norm = f32::from(msg[2] & 0x7F) / 127.0;
                for track in &mut self.tracks {
                    if track.channel != channel {
                        continue;
                    }
                    match cc {
                        7 => track.volume = norm * 1.25,
                        10 => track.pan = norm * 2.0 - 1.0,
                        71 => track.filter_resonance = norm * 0.88,
                        74 => {
                            track.filter_cutoff = 80.0 * (16_500.0_f32 / 80.0).powf(norm);
                        }
                        91 => {
                            track.delay_send = norm * 0.8;
                            track.reverb_send = norm * 0.75;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn trigger_step(&mut self, step: u16) {
        let spb = u16::from(self.steps_per_bar.max(4));
        if step.is_multiple_of(spb) {
            for track in &mut self.tracks {
                if let Some(queued) = track.queued_clip.take() {
                    track.active_clip = queued;
                }
            }
        }

        let sec_per_step = (60.0 / self.bpm.clamp(40.0, 240.0)) / 4.0;
        self.pending_triggers.clear();

        let genre = self.current_genre;
        for (idx, track) in self.tracks.iter().enumerate() {
            let Some(clip_id) = &track.active_clip else {
                continue;
            };
            let Some(clip) = track.clips.get(clip_id) else {
                continue;
            };
            let is_oneshot_drums = matches!(track.patch, SynthPatch::Drums);
            // Trigger chord strumming by track role so sampled Rhodes/Piano/Harp/Glasses strum naturally
            let is_chord_strum = matches!(track.role, TrackRole::Chords | TrackRole::Pad);
            let clip_len = clip.total_steps().max(1);
            let local_step = step % clip_len;
            let chord_note_count = if is_chord_strum {
                clip.notes.iter().filter(|n| n.step == local_step).count()
            } else {
                0
            };
            let strum_down = ((step / 4) + (self.bar_counter as u16)) % 2 == 1;
            let mut chord_voice_n = 0usize;
            let is_probabilistic_layer = self.endless_mode
                && matches!(
                    track.role,
                    TrackRole::Lead | TrackRole::Arp | TrackRole::DubStab | TrackRole::Drums
                );
            for note in &clip.notes {
                if note.step == local_step {
                    self.voice_seed = self
                        .voice_seed
                        .wrapping_mul(1_664_525)
                        .wrapping_add(1_013_904_223);
                    let rand_u32 = self.voice_seed;
                    let rand_01 = ((rand_u32 >> 9) as f32) / ((u32::MAX >> 9) as f32);

                    // Per-note trigger probability in endless mode: non-anchor offbeat notes
                    // occasionally rest so phrases breathe organically instead of looping mechanically
                    if is_probabilistic_layer {
                        let step_in_bar = local_step % spb;
                        let is_anchor = step_in_bar == 0
                            || (is_oneshot_drums
                                && (note.pitch == 36 || note.pitch == 38 || note.pitch == 39));
                        if !is_anchor {
                            let roll = (rand_u32 >> 16) % 100;
                            let keep_pct = (62.0 + self.energy * 30.0) as u32;
                            if roll >= keep_pct {
                                continue;
                            }
                        }
                    }
                    let gate = if is_oneshot_drums {
                        None
                    } else if matches!(track.role, TrackRole::Lead | TrackRole::Arp) {
                        // Expressive human articulation: alternate naturally between breathing staccato & connected legato
                        let art = 0.72 + rand_01 * 0.34;
                        Some(f32::from(note.duration_steps.max(1)) * sec_per_step * art)
                    } else {
                        Some(f32::from(note.duration_steps.max(1)) * sec_per_step * 0.92)
                    };

                    // Natural 4-bar musical phrase breathing contour (swells into bar 2-3, relaxes into bar 4)
                    let phrase_len = (spb * 4).max(16);
                    let phrase_pos = f32::from(local_step % phrase_len) / f32::from(phrase_len);
                    let phrase_contour = 0.90 + 0.14 * (phrase_pos * PI).sin();

                    // Organic stick/finger velocity micro-variation (±6% non-repeating human feel)
                    let vel_jitter = 0.94 + (((rand_u32 >> 20) & 0xFF) as f32 / 255.0) * 0.12;
                    let mut velocity = ((f32::from(note.velocity) * phrase_contour * vel_jitter)
                        .round() as u8)
                        .clamp(18, 127);

                    // 4ms reference pocket lets hats/perc/ghosts push slightly AHEAD (rushed, 0..4ms)
                    // OR pull BEHIND (laid-back, 4..24ms) relative to the kick anchor — genuine human feel!
                    let push_pull = (rand_01 - 0.5) * 2.0; // -1.0..+1.0
                    let micro_delay = if is_chord_strum && chord_note_count > 1 {
                        let order = if strum_down {
                            chord_note_count.saturating_sub(1 + chord_voice_n)
                        } else {
                            chord_voice_n
                        };
                        chord_voice_n += 1;
                        let total_spread = (0.010 + rand_01 * 0.016).clamp(0.010, 0.026);
                        let frac = order as f32 / (chord_note_count - 1).max(1) as f32;
                        // Firm bottom voice, delicate upper extensions (7ths/9ths)
                        let taper = (1.04 - (order as f32) * 0.065).clamp(0.72, 1.05);
                        velocity = ((f32::from(velocity) * taper).round() as u8).clamp(18, 127);
                        (0.004 + frac * total_spread).min(0.040)
                    } else if is_oneshot_drums {
                        // Metric human drummer accents: crisp downbeats/backbeats, softer ghost offbeats
                        let step_in_bar = local_step % spb;
                        if matches!(note.pitch, 42 | 44 | 46 | 51) {
                            let metric_scale = if step_in_bar.is_multiple_of(4) {
                                1.04
                            } else if step_in_bar.is_multiple_of(2) {
                                0.82
                            } else {
                                0.64
                            };
                            velocity =
                                ((f32::from(velocity) * metric_scale).round() as u8).clamp(20, 127);
                        }
                        match (genre, note.pitch) {
                            // Laid-back J Dilla Lo-Fi / Downtempo / Vaporwave snare pocket (+12..22 ms behind kick)
                            (
                                LiveGenre::LofiHiphop | LiveGenre::Downtempo | LiveGenre::Vaporwave,
                                38 | 39,
                            ) => 0.016 + rand_01 * 0.010,
                            // Loose swinging Jazz / Bossa / Reggae / Afrobeat ride & hat pocket (-2..+12 ms around anchor)
                            (
                                LiveGenre::Jazz
                                | LiveGenre::BossaNova
                                | LiveGenre::ReggaeDub
                                | LiveGenre::Afrobeat,
                                42 | 44 | 51,
                            ) => (0.006 + push_pull * 0.006).clamp(0.0, 0.018),
                            // Funk / Rock / DnB snappy slightly-pushed hats (-3..+4 ms around anchor)
                            (
                                LiveGenre::SoulFunk
                                | LiveGenre::Rock
                                | LiveGenre::PostRock
                                | LiveGenre::DrumAndBass
                                | LiveGenre::LiquidDnb,
                                42 | 44 | 46,
                            ) => (0.004 + push_pull * 0.0035).clamp(0.0, 0.012),
                            // Tight anchored kick (tiny ±1 ms organic human micro-move on non-club genres)
                            (_, 36) => {
                                if genre.uses_club_sidechain() {
                                    0.004
                                } else {
                                    (0.004 + push_pull * 0.0012).clamp(0.002, 0.006)
                                }
                            }
                            // Ghost snares sit slightly behind or ahead depending on energy
                            (_, 38 | 39) if velocity < 70 => {
                                (0.007 + push_pull * 0.005).clamp(0.001, 0.016)
                            }
                            // Subtle non-repeating human drummer jitter on hats & percussion (-2.5..+4.5 ms)
                            _ => (0.004 + push_pull * 0.0035).clamp(0.0, 0.012),
                        }
                    } else if track.role == TrackRole::Bass
                        && matches!(genre, LiveGenre::DubTechno | LiveGenre::ReggaeDub)
                    {
                        // Behind-the-beat Dub bass pocket (+5..10 ms behind kick)
                        0.009 + rand_01 * 0.005
                    } else {
                        (0.004 + push_pull * 0.003).clamp(0.0, 0.010)
                    };
                    self.pending_triggers
                        .push((idx, note.pitch, velocity, gate, micro_delay));
                }
            }
        }

        let count = self.pending_triggers.len();
        for i in 0..count {
            let (idx, pitch, vel, gate, micro_delay) = self.pending_triggers[i];
            self.trigger_note_on_idx(idx, pitch, vel, gate, micro_delay);
        }
    }

    fn on_bar_boundary(&mut self) {
        self.bar_counter = self.bar_counter.saturating_add(1);

        // Keep bar-level morph counter synced with continuous per-buffer gliding
        if self.morph_samples_remaining <= 0.0 && self.morph_bars_remaining > 0 {
            self.morph_bars_remaining = 0;
        } else if self.morph_bars_remaining > 0 {
            self.morph_bars_remaining = self.morph_bars_remaining.saturating_sub(1);
        }

        // Synchronized harmonic progression per 4-bar block shared across ALL tracks & AsyncNoteCloud
        let genre = self.current_genre;
        let bar_idx = self.bar_counter;
        let seed = self.evolution_seed;
        let harmonic_block = bar_idx / 4;
        let harmonic_seed = seed.wrapping_add(harmonic_block.wrapping_mul(0x9E37_79B9));
        let shared_prog = generate_chord_progression(genre, 8, harmonic_seed);
        self.current_chord_degree = shared_prog[(bar_idx as usize) % shared_prog.len()];
        self.current_progression = shared_prog.clone();

        // Endless never-repeating procedural clip evolution
        if self.endless_mode {
            let key = self.key.clone();
            let energy = self.energy;
            let mutation_rate = self.mutation_rate;

            for (idx, track) in self.tracks.iter_mut().enumerate() {
                let Some(active_id) = track.active_clip.clone() else {
                    continue;
                };
                // Brian Eno polymetric loop lengths: coprime bar counts (3, 4, 5, 7) drift in and
                // out of phase while staying 100% locked to the shared harmonic progression!
                let poly_bars = match track.role {
                    TrackRole::Lead | TrackRole::Arp => 3,
                    TrackRole::Pad => 5,
                    TrackRole::DubStab => 7,
                    _ => self.bars.clamp(2, 4),
                };
                if bar_idx == 1 || bar_idx.is_multiple_of(u64::from(poly_bars)) {
                    let mut evolved = evolve_track_clip_with_meter(
                        genre,
                        track.role,
                        &key,
                        bar_idx,
                        poly_bars,
                        energy,
                        mutation_rate,
                        seed.wrapping_add((idx as u64 + 1) * 131),
                        &shared_prog,
                        self.steps_per_bar,
                    );
                    evolved.id = active_id.clone();
                    track.clips.insert(active_id, evolved);
                }
            }

            // Every 8 bars on organic/chill stations, gently rotate the accent voice through
            // a GENRE-CURATED acoustic palette (never drops a baroque flute into smoky jazz!).
            if bar_idx > 0
                && bar_idx.is_multiple_of(8)
                && matches!(
                    genre,
                    LiveGenre::Ambient
                        | LiveGenre::DarkAmbient
                        | LiveGenre::Drone
                        | LiveGenre::LofiHiphop
                        | LiveGenre::Jazz
                        | LiveGenre::BossaNova
                        | LiveGenre::Downtempo
                        | LiveGenre::Afrobeat
                        | LiveGenre::Classical
                        | LiveGenre::NeoClassical
                        | LiveGenre::DubTechno
                        | LiveGenre::Vaporwave
                        | LiveGenre::PostRock
                )
            {
                let palette: &[&str] = match genre {
                    LiveGenre::Jazz | LiveGenre::BossaNova => {
                        &["fm-rhodes", "upright-piano", "marimba"]
                    }
                    LiveGenre::LofiHiphop | LiveGenre::Downtempo => {
                        &["fm-rhodes", "upright-piano", "kenya-kalimba", "marimba"]
                    }
                    LiveGenre::Ambient | LiveGenre::DarkAmbient | LiveGenre::Drone => &[
                        "wine-glasses",
                        "concert-harp",
                        "kenya-kalimba",
                        "hand-chimes",
                    ],
                    LiveGenre::Classical | LiveGenre::NeoClassical => {
                        &["upright-piano", "concert-harp", "marimba"]
                    }
                    LiveGenre::Afrobeat => &["marimba", "kenya-kalimba", "fm-rhodes"],
                    LiveGenre::DubTechno | LiveGenre::Vaporwave => {
                        &["fm-rhodes", "marimba", "kenya-kalimba"]
                    }
                    LiveGenre::PostRock => &["concert-harp", "upright-piano", "hand-chimes"],
                    _ => &["fm-rhodes", "upright-piano"],
                };
                let pick = palette[((bar_idx / 8).wrapping_add(seed) as usize) % palette.len()];
                if let Some(sample) = self.sample_bank.get(pick)
                    && let Some(accent) = self
                        .tracks
                        .iter_mut()
                        .find(|t| matches!(t.role, TrackRole::Arp | TrackRole::Lead))
                {
                    accent.patch = SynthPatch::Sampler {
                        sample_name: sample.name.clone(),
                        pitched: true,
                        root_pitch: sample.root_pitch,
                    };
                }
            }

            // Slow Brian-Eno-style organic harmonic/modal drift & subtle tempo breathing every 12 bars
            if bar_idx > 0 && bar_idx.is_multiple_of(12) {
                let drift_hash = seed.wrapping_add(bar_idx.wrapping_mul(0x517C_C1B7));
                let related_keys: &[&str] = match genre {
                    LiveGenre::Jazz | LiveGenre::BossaNova => &[
                        "D dorian",
                        "G mixolydian",
                        "Eb major",
                        "F major",
                        "A dorian",
                    ],
                    LiveGenre::LofiHiphop | LiveGenre::Downtempo | LiveGenre::Vaporwave => {
                        &["D dorian", "C major", "A minor", "F lydian", "G minor"]
                    }
                    LiveGenre::Ambient | LiveGenre::Drone => {
                        &["F lydian", "C major", "Eb major", "D dorian", "A minor"]
                    }
                    LiveGenre::DarkAmbient => &[
                        "C phrygian",
                        "F phrygian",
                        "D minor",
                        "G phrygian",
                        "Bb minor",
                    ],
                    LiveGenre::Classical | LiveGenre::NeoClassical => {
                        &["D minor", "F major", "A minor", "C major", "G minor"]
                    }
                    LiveGenre::SoulFunk | LiveGenre::Afrobeat => &[
                        "E dorian",
                        "G mixolydian",
                        "A dorian",
                        "D mixolydian",
                        "C dorian",
                    ],
                    LiveGenre::ReggaeDub => {
                        &["G minor", "C minor", "D minor", "A minor", "F minor"]
                    }
                    LiveGenre::House | LiveGenre::DeepHouse | LiveGenre::LiquidDnb => {
                        &["C major", "D dorian", "A minor", "F lydian", "G mixolydian"]
                    }
                    LiveGenre::Shoegaze | LiveGenre::PostRock => {
                        &["D major", "G major", "E minor", "A major", "B minor"]
                    }
                    _ => &["F minor", "C minor", "G minor", "E phrygian", "A minor"],
                };
                self.key = related_keys[(drift_hash as usize) % related_keys.len()].to_string();

                // Subtle organic tempo breathing (±2 BPM around genre default, smoothly glided)
                let base_bpm = f32::from(genre.default_bpm());
                let nudge = ((drift_hash >> 8) % 5) as f32 - 2.0; // -2.0 .. +2.0 BPM
                self.target_bpm = (base_bpm + nudge).clamp(55.0, 180.0);
                self.morph_samples_remaining = (self.samples_per_step() * 16.0 * 4.0) as f32;
                self.morph_bars_remaining = 4;
            }

            // Smoothly rotate active musical overlays based on `overlay_density`
            self.update_overlay_layer_targets();
        }
    }

    /// Compute smooth per-track target gains (`auto_layer_target`) from `overlay_density` + bar arc.
    /// Continuously fades layers in from 0% (intimate solo bed) -> 100% (full lush ensemble).
    fn update_overlay_layer_targets(&mut self) {
        let n = self.tracks.len();
        if n == 0 {
            return;
        }
        let d = self.overlay_density.clamp(0.0, 1.0);
        let block = self.bar_counter / 4;
        let section = super::generator::section_for_bar(self.bar_counter, self.evolution_seed);

        // Pick a single primary bed track (prefer Chords, else Pad) that always anchors the harmony
        let bed_idx = self
            .tracks
            .iter()
            .position(|t| t.role == TrackRole::Chords)
            .or_else(|| self.tracks.iter().position(|t| t.role == TrackRole::Pad))
            .unwrap_or(0);

        let extra_count = n.saturating_sub(1).max(1);
        let mut extra_rank = 0usize;
        for (idx, track) in self.tracks.iter_mut().enumerate() {
            if idx == bed_idx {
                track.auto_layer_target = 1.0;
                continue;
            }
            // Rotate priority gently every 4 bars so different instruments take turns in the mix
            let rotated = (extra_rank + (block as usize)) % extra_count;
            let threshold = (rotated as f32 + 0.15) / (extra_count as f32);
            // Smooth linear ramp over a 0.25 window so turning LAYERS produces continuous audible change
            let mut gain = ((d - threshold + 0.25) / 0.25).clamp(0.0, 1.0);
            if matches!(section, super::generator::SectionPhase::Breakdown)
                && track.role == TrackRole::Drums
                && d < 0.85
            {
                gain *= 0.25;
            }
            track.auto_layer_target = gain;
            extra_rank += 1;
        }
    }

    /// Zero-allocation real-time stereo audio render loop.
    pub fn process_stereo_buffer(&mut self, out: &mut [f32]) {
        let sr = self.sample_rate as f32;
        let frames = out.len() / 2;

        // Continuously glide DJ morph targets per buffer across transition_bars (no bar stair-stepping!)
        if self.playing && self.morph_samples_remaining > 0.0 && frames > 0 {
            let step_frames = frames as f32;
            let alpha = (step_frames / self.morph_samples_remaining).clamp(0.0, 1.0);
            self.bpm = (self.bpm + (self.target_bpm - self.bpm) * alpha).clamp(40.0, 240.0);
            self.master_fx.filter_cutoff = (self.master_fx.filter_cutoff
                + (self.target_cutoff - self.master_fx.filter_cutoff) * alpha)
                .clamp(50.0, 18_000.0);
            self.master_fx.filter_resonance = (self.master_fx.filter_resonance
                + (self.target_resonance - self.master_fx.filter_resonance) * alpha)
                .clamp(0.0, 0.88);
            self.radio_static = (self.radio_static
                + (self.target_static - self.radio_static) * alpha)
                .clamp(0.0, 1.0);
            self.tape_wear =
                (self.tape_wear + (self.target_tape_wear - self.tape_wear) * alpha).clamp(0.0, 1.0);
            self.master_fx.delay_mix = (self.master_fx.delay_mix
                + (self.target_delay_mix - self.master_fx.delay_mix) * alpha)
                .clamp(0.0, 1.0);
            self.master_fx.reverb_mix = (self.master_fx.reverb_mix
                + (self.target_reverb_mix - self.master_fx.reverb_mix) * alpha)
                .clamp(0.0, 1.0);
            self.morph_samples_remaining = (self.morph_samples_remaining - step_frames).max(0.0);
            if self.morph_samples_remaining <= 0.0 {
                self.morph_bars_remaining = 0;
            }
        }

        let samples_per_step = self.samples_per_step();
        let spb = u16::from(self.steps_per_bar.max(4));
        let total_steps = u16::from(self.bars.max(1)) * spb;
        let any_solo = self.tracks.iter().any(|t| t.solo);
        let track_count = self.tracks.len().min(MAX_TRACKS_LIVE);
        let delay_samples = ((60.0 / self.bpm.clamp(40.0, 240.0))
            * self.master_fx.delay_division.beat_multiplier()
            * sr) as usize;
        let sc_decay = (-1.0 / (0.14 * sr)).exp();
        let mute_alpha = (1.0 - (-1.0 / (0.005 * sr)).exp()).clamp(0.001, 0.5);
        let use_eighth_swing = matches!(
            self.current_genre,
            LiveGenre::Jazz
                | LiveGenre::LofiHiphop
                | LiveGenre::DubTechno
                | LiveGenre::BossaNova
                | LiveGenre::ReggaeDub
                | LiveGenre::Downtempo
                | LiveGenre::SoulFunk
        );

        // Pre-render SoundFont2 in 64-frame native blocks (64x faster than 1-frame calls)
        let mut sf2_buf_l = [0.0f32; 64];
        let mut sf2_buf_r = [0.0f32; 64];
        let has_sf2_tracks = self.sf2_engine.is_some()
            && self
                .tracks
                .iter()
                .any(|t| matches!(t.patch, SynthPatch::SoundFont { .. }));

        for frame in 0..frames {
            if has_sf2_tracks && (frame & 63) == 0 {
                let chunk = (frames - frame).min(64);
                if let Some(sf2) = self.sf2_engine.as_mut() {
                    let (sl, sr_s) = sf2.render_block(chunk, chunk as f32 / sr);
                    sf2_buf_l[..chunk].copy_from_slice(sl);
                    sf2_buf_r[..chunk].copy_from_slice(sr_s);
                }
            }
            if self.playing {
                if self.just_started {
                    self.just_started = false;
                    self.trigger_step(self.current_step);
                }
                self.step_accum_samples += 1.0;
                let sw = f64::from(self.swing.clamp(0.0, 0.45));
                let swing_mult = if use_eighth_swing {
                    // 8th-note swing: stretches first 8th (steps 0,1) and pulls second 8th (steps 2,3)
                    if (self.current_step / 2).is_multiple_of(2) {
                        1.0 + sw * 0.45
                    } else {
                        1.0 - sw * 0.45
                    }
                } else if self.current_step.is_multiple_of(2) {
                    // 16th-note swing
                    1.0 + sw * 0.5
                } else {
                    1.0 - sw * 0.5
                };
                let step_len = (samples_per_step * swing_mult).max(64.0);
                if self.step_accum_samples >= step_len {
                    self.step_accum_samples -= step_len;
                    self.current_step = (self.current_step + 1) % total_steps.max(1);
                    if self.current_step.is_multiple_of(spb) {
                        self.on_bar_boundary();
                    }
                    self.trigger_step(self.current_step);
                }
            }

            self.sidechain_env *= sc_decay;

            // Brian Eno / Generative.fm asynchronous floating note cloud (strictly for pure ambient/drone genres
            // so stray off-grid "pling, pling" plucks never intrude on groove, jazz, classical, or club stations!)
            if self.playing && self.endless_mode {
                let ambient_only = matches!(
                    self.current_genre,
                    LiveGenre::Ambient | LiveGenre::DarkAmbient | LiveGenre::Drone
                );
                if ambient_only
                    && self.overlay_density > 0.35
                    && let Some((voice_i, rand_v)) = self
                        .async_cloud
                        .tick(1.0 / sr, 0.35 + self.overlay_density * 0.55)
                {
                    let (root, scale) = super::generator::parse_key(&self.key);
                    // Chord-tone offsets relative to active chord degree: root, 3rd, 5th, 7th, 9th
                    const CHORD_OFFSETS: [usize; 5] = [0, 2, 4, 6, 8];
                    let chord_tone = self.current_chord_degree
                        + CHORD_OFFSETS[(rand_v as usize) % CHORD_OFFSETS.len()];
                    let oct_extra = (chord_tone / scale.len()) as i16;
                    let deg = chord_tone % scale.len();
                    let oct_shift = if voice_i == 2 { 2 } else { 1 } + oct_extra;
                    let pitch = (i16::from(root) + oct_shift * 12 + i16::from(scale[deg]))
                        .clamp(48, 84) as u8;
                    let cloud_cents =
                        microtonal_cents_for_pitch(&self.key, pitch, self.current_genre);
                    let vel = 0.22 + (((rand_v >> 8) & 0xFF) as f32 / 255.0) * 0.18;
                    let slot = self
                        .karplus_pool
                        .iter()
                        .position(|k| !k.active)
                        .unwrap_or_else(|| {
                            let s = self.karplus_next_slot;
                            self.karplus_next_slot =
                                (self.karplus_next_slot + 1) % self.karplus_pool.len();
                            s
                        });
                    // usize::MAX marks a free-floating cloud pluck routed softly into master + shimmer plate
                    self.karplus_pool[slot].pluck(
                        usize::MAX,
                        0,
                        pitch,
                        cloud_cents,
                        vel,
                        0.0,
                        sr,
                        &mut self.voice_seed,
                    );
                }
            }

            // Fixed stack array: ZERO heap allocation per audio sample!
            let mut track_mix = [(0.0f32, 0.0f32); MAX_TRACKS_LIVE];
            let mut tail_l = 0.0f32;
            let mut tail_r = 0.0f32;
            for voice in &mut self.voices {
                let (vl, vr) = voice.render_sample(sr);
                if voice.track_idx < track_count {
                    track_mix[voice.track_idx].0 += vl;
                    track_mix[voice.track_idx].1 += vr;
                } else if voice.track_idx == usize::MAX {
                    // Gracefully fading orphan tail from station switch / load_pattern
                    tail_l += vl * 0.55;
                    tail_r += vr * 0.55;
                }
            }
            self.voices.retain(|v| !v.is_done());

            let mut cloud_l = 0.0f32;
            let mut cloud_r = 0.0f32;
            for ks in &mut self.karplus_pool {
                if ks.active {
                    let (kl, kr) = ks.render_sample(sr);
                    if ks.track_idx < track_count {
                        track_mix[ks.track_idx].0 += kl;
                        track_mix[ks.track_idx].1 += kr;
                    } else if ks.track_idx == usize::MAX {
                        cloud_l += kl;
                        cloud_r += kr;
                    }
                }
            }

            let cloud_gain = (0.12 + self.overlay_density * 0.44).clamp(0.0, 0.60);
            let mut master_l = cloud_l * cloud_gain + tail_l;
            let mut master_r = cloud_r * cloud_gain + tail_r;
            let mut delay_in_l = cloud_l * (cloud_gain * 0.60);
            let mut delay_in_r = cloud_r * (cloud_gain * 0.60);
            let mut rev_in_l = cloud_l * (cloud_gain * 1.45);
            let mut rev_in_r = cloud_r * (cloud_gain * 1.45);

            for (idx, track) in self.tracks.iter_mut().take(track_count).enumerate() {
                let audible = if any_solo { track.solo } else { !track.mute };
                let mute_target = if audible { 1.0 } else { 0.0 };
                track.mute_gain =
                    flush_denormal(track.mute_gain + mute_alpha * (mute_target - track.mute_gain));
                let (mut sl, mut sr_s) = track_mix[idx];

                // 0. Studio track HPF (115 Hz) on non-bass/non-drum stems clears low-mid mud
                if !matches!(track.role, TrackRole::Drums | TrackRole::Bass) {
                    let (hl, hr) = track.track_hp.process(sl, sr_s, 115.0, sr);
                    sl = hl;
                    sr_s = hr;
                }

                // 1. Overdrive / analog saturation
                if track.drive > 0.005 {
                    let g = 1.0 + track.drive.clamp(0.0, 1.0) * 6.0;
                    sl = (sl * g).tanh();
                    sr_s = (sr_s * g).tanh();
                }

                // 2. Bitcrusher / Lo-Fi sample-rate & bit-depth reduction
                if track.bitcrush > 0.005 {
                    let hold_n = 1 + (track.bitcrush.clamp(0.0, 1.0) * 18.0) as u32;
                    track.crush_counter = track.crush_counter.wrapping_add(1);
                    if track.crush_counter >= hold_n {
                        track.crush_counter = 0;
                        let levels = (2.0_f32).powf(12.0 - track.bitcrush * 9.0);
                        track.crush_hold = (
                            (sl * levels).round() / levels,
                            (sr_s * levels).round() / levels,
                        );
                    }
                    sl = track.crush_hold.0;
                    sr_s = track.crush_hold.1;
                }

                // 3. Multi-mode resonant SVF filter + auto-filter wobble LFO
                let effective_cutoff = if track.lfo_rate_hz > 0.01 && track.lfo_depth > 0.005 {
                    track.lfo_phase = (track.lfo_phase + track.lfo_rate_hz / sr).fract();
                    let lfo = (TAU * track.lfo_phase).sin();
                    let oct_mod = 2.0_f32.powf(lfo * track.lfo_depth.clamp(0.0, 1.0) * 2.2);
                    (track.filter_cutoff * oct_mod).clamp(60.0, 16_500.0)
                } else {
                    track.filter_cutoff
                };

                let bypass_lp =
                    track.filter_mode == FilterMode::LowPass && effective_cutoff >= 15_800.0;
                let (filt_l, filt_r) = if bypass_lp {
                    (sl, sr_s)
                } else {
                    track.filter.process_mode(
                        sl,
                        sr_s,
                        track.filter_mode,
                        effective_cutoff,
                        track.filter_resonance,
                        sr,
                    )
                };

                // 4. Stereo chorus
                let (ch_l, ch_r) = track.chorus_dsp.process(filt_l, filt_r, track.chorus, sr);

                if track.mute_gain < 1e-5 && !audible {
                    continue;
                }

                // 5. Smooth autonomous overlay crossfade + click-free mute ramp + sidechain ducking & pan
                track.auto_layer_gain +=
                    0.00018 * (track.auto_layer_target - track.auto_layer_gain);
                let duck = 1.0 - (self.sidechain_env * track.sidechain_amount).clamp(0.0, 0.70);
                let pan_angle = (track.pan.clamp(-1.0, 1.0) + 1.0) * 0.5 * FRAC_PI_2;
                let track_env = track.volume * duck * track.auto_layer_gain * track.mute_gain;
                let gain_l = pan_angle.cos() * track_env;
                let gain_r = pan_angle.sin() * track_env;
                let tl = ch_l * gain_l;
                let tr = ch_r * gain_r;

                master_l += tl;
                master_r += tr;
                delay_in_l += tl * track.delay_send;
                delay_in_r += tr * track.delay_send;
                rev_in_l += tl * track.reverb_send;
                rev_in_r += tr * track.reverb_send;
            }

            // Mix multi-sampled SoundFont2 acoustic instruments through our Studio Acoustic Stage
            if has_sf2_tracks {
                let idx64 = frame & 63;
                let (sl, sr_s) = self
                    .sf2_stage
                    .process(sf2_buf_l[idx64] * 1.95, sf2_buf_r[idx64] * 1.95);
                master_l += sl;
                master_r += sr_s;
                delay_in_l += sl * 0.16;
                delay_in_r += sr_s * 0.16;
                rev_in_l += sl * 0.36;
                rev_in_r += sr_s * 0.36;
            }

            // Eno super-slow organic macro breathing LFO (~28 second cycle)
            self.macro_lfo_phase = (self.macro_lfo_phase + 0.036 / sr).fract();
            let macro_breath = (TAU * self.macro_lfo_phase).sin();

            // Per-sample parameter smoothing (~8ms time constant) prevents clicks/zipper noise
            const SM: f32 = 0.003;
            let breathed_cutoff =
                (self.master_fx.filter_cutoff * (1.0 + macro_breath * 0.08)).clamp(50.0, 18_000.0);
            self.sm_cutoff += SM * (breathed_cutoff - self.sm_cutoff);
            self.sm_resonance += SM * (self.master_fx.filter_resonance - self.sm_resonance);
            self.sm_delay_mix += SM * (self.master_fx.delay_mix - self.sm_delay_mix);
            let breathed_rev = (self.master_fx.reverb_mix + macro_breath * 0.04).clamp(0.0, 1.0);
            self.sm_reverb_mix += SM * (breathed_rev - self.sm_reverb_mix);
            self.sm_tape_wear += SM * (self.tape_wear - self.sm_tape_wear);
            self.sm_volume += SM * (self.master_fx.volume.clamp(0.0, 1.5) - self.sm_volume);
            let play_target = if self.playing { 1.0 } else { 0.0 };
            self.sm_play_gate += 0.002 * (play_target - self.sm_play_gate);

            let (del_l, del_r) = self.delay.process(
                delay_in_l,
                delay_in_r,
                delay_samples,
                self.master_fx.delay_feedback.clamp(0.0, 0.85),
                sr,
            );
            let (rev_l, rev_r) =
                self.reverb
                    .process(rev_in_l, rev_in_r, self.master_fx.reverb_decay);

            // Multi-layer post-apocalyptic overlay soundscape (rain + vinyl/hearth + night hum)
            // Routed BEFORE the Master DJ Filter so sweeping LP/HP/BP/Notch shapes the entire
            // radio broadcast cohesively (rain & vinyl warm up when you darken the filter!).
            let target_amb = self.ambience.clamp(0.0, 1.0) * self.sm_play_gate;
            let target_vin = self.vinyl_overlay.clamp(0.0, 1.0) * self.sm_play_gate;
            let target_ngt = self.night_overlay.clamp(0.0, 1.0) * self.sm_play_gate;
            self.sm_ambience += SM * (target_amb - self.sm_ambience);
            self.sm_vinyl += SM * (target_vin - self.sm_vinyl);
            self.sm_night += SM * (target_ngt - self.sm_night);
            let (amb_l, amb_r) =
                self.ambience_dsp
                    .process(self.sm_ambience, self.sm_vinyl, self.sm_night, sr);

            let mut mix_l =
                master_l + del_l * self.sm_delay_mix + rev_l * self.sm_reverb_mix + amb_l;
            let mut mix_r =
                master_r + del_r * self.sm_delay_mix + rev_r * self.sm_reverb_mix + amb_r;

            // Master DJ filter (unconditionally stable Cytomic/TPT SVF: LP / HP / BP / Notch)
            let master_bypass =
                self.master_fx.filter_mode == FilterMode::LowPass && self.sm_cutoff >= 16_800.0;
            if !master_bypass {
                let (ml, mr) = self.master_filter.process_mode(
                    mix_l,
                    mix_r,
                    self.master_fx.filter_mode,
                    self.sm_cutoff,
                    self.sm_resonance,
                    sr,
                );
                mix_l = ml;
                mix_r = mr;
            }

            // Tape Wear: 100% wet interpolated analog wow/flutter + warm tape sheen (zero comb notch)
            let (tape_l, tape_r) = self.tape_dsp.process(mix_l, mix_r, self.sm_tape_wear, sr);
            mix_l = tape_l;
            mix_r = tape_r;

            // Radio Static, Heterodyne Carrier Whistle & Soft Dust
            let tuning_off_center = (1.0 - self.signal_strength).clamp(0.0, 1.0);
            let detune_boost = (0.70 - self.signal_strength).max(0.0) * 1.15;
            let target_static =
                ((self.radio_static + detune_boost).clamp(0.0, 1.0)) * self.sm_play_gate;
            self.sm_static += SM * (target_static - self.sm_static);
            let (st_l, st_r) =
                self.static_dsp
                    .process(self.sm_static, tuning_off_center * self.sm_play_gate, sr);

            let target_atten = (0.35 + 0.65 * self.signal_strength).clamp(0.35, 1.0);
            self.sm_signal_atten += SM * (target_atten - self.sm_signal_atten);
            mix_l = mix_l * self.sm_signal_atten + st_l;
            mix_r = mix_r * self.sm_signal_atten + st_r;

            // Studio master bus finishing:
            // DC blocker -> low-end mono (<120 Hz) -> high-passed M/S stereo imager (>210 Hz)
            // -> 5-stage Biquad Mastering Tone EQ -> SSL-style glue comp -> 2.9 ms lookahead limiter
            let (dc_l, dc_r) = self.dc_blocker.process(mix_l, mix_r);
            let (mono_l, mono_r) = self.low_end_mono.process(dc_l, dc_r, sr);
            let (img_l, img_r) = self.stereo_imager.process(mono_l, mono_r, 1.28, sr);
            let (eq_l, eq_r) = self.master_eq.process(img_l, img_r);
            let (exc_l, exc_r) = self.exciter.process(eq_l, eq_r, 0.16, sr);
            let (comp_l, comp_r) = self.bus_comp.process(exc_l, exc_r, sr);
            let drive = self.master_fx.drive.clamp(0.0, 1.0);
            let master_gain = (1.12 + drive * 0.95) * self.sm_volume;
            let (out_l, out_r) =
                self.limiter
                    .process(comp_l * master_gain, comp_r * master_gain, sr);
            out[frame * 2] = out_l;
            out[frame * 2 + 1] = out_r;

            // Zero-alloc VU meter & oscilloscope telemetry for GUI
            self.meter_l = (self.meter_l * 0.9992).max(out_l.abs());
            self.meter_r = (self.meter_r * 0.9992).max(out_r.abs());
            self.scope_div = self.scope_div.wrapping_add(1);
            if self.scope_div.is_multiple_of(8) {
                self.scope_buf[self.scope_idx] = (out_l + out_r) * 0.5;
                self.scope_idx = (self.scope_idx + 1) & 127;
            }
        }
    }

    pub fn snapshot(&self, audio_active: bool) -> SessionSnapshot {
        let spb = u16::from(self.steps_per_bar.max(4));
        let tracks = self
            .tracks
            .iter()
            .map(|t| {
                let mut clips: Vec<ClipSummary> = t
                    .clips
                    .values()
                    .map(|c| ClipSummary {
                        id: c.id.clone(),
                        name: c.name.clone(),
                        bars: c.bars,
                        steps_per_bar: c.steps_per_bar,
                        note_count: c.notes.len(),
                    })
                    .collect();
                clips.sort_by(|a, b| a.id.cmp(&b.id));
                TrackSummary {
                    id: t.id.clone(),
                    name: t.name.clone(),
                    channel: t.channel,
                    patch: t.patch.clone(),
                    volume: t.volume,
                    pan: t.pan,
                    mute: t.mute,
                    solo: t.solo,
                    filter_mode: t.filter_mode,
                    filter_cutoff: t.filter_cutoff,
                    filter_resonance: t.filter_resonance,
                    lfo_rate_hz: t.lfo_rate_hz,
                    lfo_depth: t.lfo_depth,
                    drive: t.drive,
                    bitcrush: t.bitcrush,
                    chorus: t.chorus,
                    delay_send: t.delay_send,
                    reverb_send: t.reverb_send,
                    sidechain_amount: t.sidechain_amount,
                    active_clip: t.active_clip.clone(),
                    queued_clip: t.queued_clip.clone(),
                    clips,
                    drum_kit: t.drum_kit.clone(),
                }
            })
            .collect();

        SessionSnapshot {
            title: self.title.clone(),
            style: self.style.clone(),
            key: self.key.clone(),
            sample_rate: self.sample_rate,
            audio_active,
            active_voices: self.voices.len(),
            transport: TransportState {
                playing: self.playing,
                bpm: self.bpm,
                swing: self.swing,
                bars: self.bars,
                steps_per_bar: self.steps_per_bar,
                current_step: self.current_step,
                current_bar: self.current_step / spb,
            },
            master_fx: self.master_fx.clone(),
            radio: self.radio_snapshot(),
            tracks,
            samples: self.sample_bank.list(),
        }
    }

    pub fn radio_snapshot(&self) -> RadioSnapshot {
        let mut scope_wave = Vec::with_capacity(128);
        for i in 0..128 {
            scope_wave.push(self.scope_buf[(self.scope_idx + i) & 127]);
        }
        let section_name = super::generator::section_for_bar(self.bar_counter, self.evolution_seed)
            .label()
            .to_string();
        let active_overlay_count = self
            .tracks
            .iter()
            .filter(|t| !t.mute && t.auto_layer_target > 0.5)
            .count();
        RadioSnapshot {
            endless_mode: self.endless_mode,
            frequency_mhz: self.frequency_mhz,
            station_name: self.station_name.clone(),
            signal_strength: self.signal_strength,
            dj_log: self.dj_log.clone(),
            current_genre: self.current_genre,
            current_key: self.key.clone(),
            energy: self.energy,
            mutation_rate: self.mutation_rate,
            radio_static: self.radio_static,
            tape_wear: self.tape_wear,
            bar_counter: self.bar_counter,
            morph_bars_remaining: self.morph_bars_remaining,
            ambience: self.ambience,
            vinyl_overlay: self.vinyl_overlay,
            night_overlay: self.night_overlay,
            overlay_density: self.overlay_density,
            active_overlay_count,
            mood_macro: self.mood_macro,
            space_macro: self.space_macro,
            section_name,
            meter_l: self.meter_l,
            meter_r: self.meter_r,
            scope_wave,
        }
    }
}

/// Thread-safe handle to the real-time audio engine (and optional `cpal` output stream).
pub struct LiveEngine {
    pub state: Arc<Mutex<SessionState>>,
    #[cfg(feature = "desktop")]
    _stream: Option<cpal::Stream>,
    audio_active: bool,
}

impl LiveEngine {
    pub fn start_with_sample_rate(sample_rate: u32) -> Self {
        Self {
            state: Arc::new(Mutex::new(SessionState::new(sample_rate))),
            #[cfg(feature = "desktop")]
            _stream: None,
            audio_active: false,
        }
    }

    #[allow(dead_code)]
    pub fn render_stereo_buffer(&self, out: &mut [f32]) {
        if let Ok(mut guard) = self.state.lock() {
            guard.process_stereo_buffer(out);
        } else {
            out.fill(0.0);
        }
    }

    pub fn start(enable_audio: bool) -> Self {
        if !enable_audio {
            return Self::start_with_sample_rate(SAMPLE_RATE);
        }

        #[cfg(feature = "desktop")]
        match start_cpal_stream() {
            Ok((state, stream)) => Self {
                state,
                _stream: Some(stream),
                audio_active: true,
            },
            Err(err) => {
                eprintln!("[live-engine] Audio output unavailable ({err}); running headless.");
                Self::start_with_sample_rate(SAMPLE_RATE)
            }
        }

        #[cfg(not(feature = "desktop"))]
        {
            Self::start_with_sample_rate(SAMPLE_RATE)
        }
    }

    pub fn audio_active(&self) -> bool {
        self.audio_active
    }

    pub fn snapshot(&self) -> Result<SessionSnapshot> {
        let guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        Ok(guard.snapshot(self.audio_active))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_sample(&self, name: &str, path: &Path, root_pitch: u8) -> Result<SampleInfo> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        guard.sample_bank.load_wav(name, path, root_pitch)
    }

    /// Load a SoundFont2 (`.sf2`) bank directly from in-memory bytes (for WASM / Android).
    #[allow(dead_code)]
    pub fn load_sf2_bytes(&self, bytes: &[u8]) -> Result<()> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        let sf2 = Sf2Engine::from_bytes(bytes, guard.sample_rate)
            .map_err(|e| anyhow!("failed to load SoundFont2 bytes: {e}"))?;
        guard.sf2_engine = Some(sf2);
        Ok(())
    }

    /// Load a `.wav` sample directly from in-memory bytes into the live sample bank.
    #[allow(dead_code)]
    pub fn load_wav_bytes(&self, name: &str, bytes: &[u8]) -> Result<SampleInfo> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        guard.sample_bank.load_wav_bytes(name, bytes)
    }

    /// Set a named faceplate/radio macro safely (`0.0..=1.0`, except `volume` up to `1.5`).
    #[allow(dead_code)]
    pub fn set_macro(&self, name: &str, value: f32) -> Result<()> {
        if !value.is_finite() {
            bail!("macro '{name}' value must be finite");
        }
        let key = name.trim().to_ascii_lowercase();
        let v = value.clamp(0.0, 1.0);
        match key.as_str() {
            "mood" => {
                self.set_mood_macro(v)?;
                return Ok(());
            }
            "space" => {
                self.set_space_macro(v)?;
                return Ok(());
            }
            _ => {}
        }
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        match key.as_str() {
            "energy" => {
                guard.energy = v;
                guard.overlay_density = (0.30 + v * 0.65).clamp(0.15, 1.0);
                guard.update_overlay_layer_targets();
            }
            "radio_static" => {
                guard.radio_static = v;
                guard.target_static = v;
            }
            "tape_wear" => {
                guard.tape_wear = v;
                guard.target_tape_wear = v;
            }
            "rain" | "ambience" => {
                guard.ambience = v;
            }
            "reverb" => {
                guard.master_fx.reverb_mix = v;
                guard.target_reverb_mix = v;
            }
            "delay" => {
                guard.master_fx.delay_mix = v;
                guard.target_delay_mix = v;
            }
            "cutoff" => {
                let hz = if value > 1.0 {
                    value.clamp(80.0, 18_000.0)
                } else {
                    120.0 * (150.0_f32).powf(v)
                };
                guard.master_fx.filter_cutoff = hz.clamp(80.0, 18_000.0);
                guard.target_cutoff = guard.master_fx.filter_cutoff;
            }
            "vinyl" => {
                guard.vinyl_overlay = v;
            }
            "night" => {
                guard.night_overlay = v;
            }
            "mutation_rate" => {
                guard.mutation_rate = v;
            }
            "volume" => {
                guard.master_fx.volume = value.clamp(0.0, 1.5);
            }
            _ => bail!("unknown macro '{name}'"),
        }
        Ok(())
    }

    /// Switch directly to one of the 28 canonical genres by slug (e.g. `"berlin-techno"`).
    #[allow(dead_code)]
    pub fn set_genre(&self, genre_slug: &str) -> Result<RadioSnapshot> {
        let norm = genre_slug.trim().to_ascii_lowercase();
        let genre = LiveGenre::ALL
            .iter()
            .copied()
            .find(|g| g.as_str() == norm)
            .ok_or_else(|| anyhow!("unknown genre slug '{genre_slug}'"))?;
        let st_info = station_info_for_genre(genre);
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        let was_playing = guard.playing;
        let seed = guard
            .evolution_seed
            .wrapping_add(guard.bar_counter.wrapping_mul(37))
            .wrapping_add(runtime_entropy_seed() & 0xFFFF);
        guard.evolution_seed = seed;
        let pattern = generate_genre_session(genre, st_info.default_key, seed);
        guard.load_pattern(&pattern, was_playing);
        guard.current_genre = genre;
        guard.style = genre.as_str().to_string();
        guard.frequency_mhz = st_info.frequency_mhz;
        guard.station_name = st_info.name.to_string();
        guard.signal_strength = 1.0;
        guard.dj_log = format!(
            "Locked to {} ({}, {} BPM).",
            st_info.name,
            genre.display_name(),
            pattern.bpm
        );
        Ok(guard.radio_snapshot())
    }

    pub fn set_playing(&self, playing: bool) -> Result<()> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        guard.playing = playing;
        if playing {
            guard.just_started = true;
        } else {
            for v in &mut guard.voices {
                v.released = true;
            }
        }
        Ok(())
    }

    pub fn set_bpm(&self, bpm: f32) -> Result<f32> {
        let clamped = bpm.clamp(40.0, 240.0);
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        guard.bpm = clamped;
        Ok(clamped)
    }

    pub fn set_swing(&self, swing: f32) -> Result<f32> {
        let clamped = swing.clamp(0.0, 0.45);
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        guard.swing = clamped;
        Ok(clamped)
    }

    pub fn load_pattern(&self, pattern: &MusicPattern, auto_play: bool) -> Result<()> {
        pattern.validate()?;
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        guard.load_pattern(pattern, auto_play);
        Ok(())
    }

    /// Create and immediately queue a brand-new genre-authentic track on the fly!
    pub fn add_genre_track(
        &self,
        genre: LiveGenre,
        role: TrackRole,
        key: Option<&str>,
        seed: u64,
        quantize: LaunchQuantize,
    ) -> Result<String> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        if guard.tracks.len() >= MAX_TRACKS_LIVE {
            bail!("maximum of {MAX_TRACKS_LIVE} tracks reached");
        }
        let active_key = key.unwrap_or(&guard.key).to_string();
        let bars = guard.bars.clamp(1, 4);
        let clip = generate_role_clip(genre, role, &active_key, bars, seed);

        let base = format!("{:?}", role).to_lowercase();
        let mut id = format!("{base}-{}", guard.tracks.len() + 1);
        while guard.find_track_index(&id).is_some() {
            id.push('x');
        }
        let ch = if role == TrackRole::Drums {
            9
        } else {
            (guard.tracks.len() as u8) % 9
        };
        let mut track = LiveTrack::new_for_style(
            id.clone(),
            id.clone(),
            ch,
            role.default_patch(genre),
            genre.as_str(),
        );
        track.uid = guard.alloc_track_uid();
        track.role = role;
        if role != TrackRole::Drums && role != TrackRole::Bass {
            track.pan = if guard.tracks.len().is_multiple_of(2) {
                -0.25
            } else {
                0.25
            };
        }
        let clip_id = clip.id.clone();
        track.clips.insert(clip_id.clone(), clip);
        match quantize {
            LaunchQuantize::Immediate => {
                track.active_clip = Some(clip_id);
            }
            LaunchQuantize::Bar => {
                if guard.playing {
                    track.queued_clip = Some(Some(clip_id));
                } else {
                    track.active_clip = Some(clip_id);
                }
            }
        }
        guard.tracks.push(track);
        Ok(id)
    }

    pub fn create_track(
        &self,
        id: String,
        name: String,
        channel: u8,
        patch: SynthPatch,
    ) -> Result<()> {
        if id.trim().is_empty() {
            bail!("track id must not be empty");
        }
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        if guard.find_track_index(&id).is_some() {
            bail!("track '{id}' already exists");
        }
        if guard.tracks.len() >= MAX_TRACKS_LIVE {
            bail!("maximum of {MAX_TRACKS_LIVE} tracks reached");
        }
        let style = guard.style.clone();
        let mut track = LiveTrack::new_for_style(id, name, channel, patch, &style);
        track.uid = guard.alloc_track_uid();
        guard.tracks.push(track);
        Ok(())
    }

    pub fn delete_track(&self, id: &str) -> Result<()> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        let Some(idx) = guard.find_track_index(id) else {
            bail!("track '{id}' not found");
        };
        let removed_uid = guard.tracks.remove(idx).uid;
        guard.voices.retain(|v| v.track_uid != removed_uid);
        for ks in &mut guard.karplus_pool {
            if ks.track_uid == removed_uid {
                ks.active = false;
            }
        }
        // Re-index remaining voices after track removal
        let uids: Vec<u64> = guard.tracks.iter().map(|t| t.uid).collect();
        for v in &mut guard.voices {
            if let Some(new_idx) = uids.iter().position(|&uid| uid == v.track_uid) {
                v.track_idx = new_idx;
            }
        }
        for ks in &mut guard.karplus_pool {
            if ks.active
                && ks.track_idx != usize::MAX
                && let Some(new_idx) = uids.iter().position(|&uid| uid == ks.track_uid)
            {
                ks.track_idx = new_idx;
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_track(
        &self,
        id: &str,
        volume: Option<f32>,
        pan: Option<f32>,
        mute: Option<bool>,
        solo: Option<bool>,
        filter_cutoff: Option<f32>,
        filter_resonance: Option<f32>,
        delay_send: Option<f32>,
        patch: Option<SynthPatch>,
        drum_kit_entry: Option<(u8, String)>,
    ) -> Result<()> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        let Some(idx) = guard.find_track_index(id) else {
            bail!("track '{id}' not found");
        };
        let track = &mut guard.tracks[idx];
        if let Some(v) = volume {
            track.volume = v.clamp(0.0, 1.5);
        }
        if let Some(p) = pan {
            track.pan = p.clamp(-1.0, 1.0);
        }
        if let Some(m) = mute {
            track.mute = m;
        }
        if let Some(s) = solo {
            track.solo = s;
        }
        if let Some(c) = filter_cutoff {
            track.filter_cutoff = c.clamp(60.0, 18_000.0);
        }
        if let Some(r) = filter_resonance {
            track.filter_resonance = r.clamp(0.0, 0.90);
        }
        if let Some(d) = delay_send {
            track.delay_send = d.clamp(0.0, 0.85);
        }
        if let Some(p) = patch {
            track.patch = p;
        }
        if let Some((pitch, sample_name)) = drum_kit_entry {
            track.drum_kit.insert(pitch.min(127), sample_name);
        }
        Ok(())
    }

    /// Update advanced per-track filters & FX (mode, LFO wobble, drive, bitcrush, chorus, reverb, sidechain).
    #[allow(clippy::too_many_arguments)]
    pub fn update_track_fx(
        &self,
        id: &str,
        filter_mode: Option<FilterMode>,
        lfo_rate_hz: Option<f32>,
        lfo_depth: Option<f32>,
        drive: Option<f32>,
        bitcrush: Option<f32>,
        chorus: Option<f32>,
        reverb_send: Option<f32>,
        sidechain_amount: Option<f32>,
    ) -> Result<()> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        let Some(idx) = guard.find_track_index(id) else {
            bail!("track '{id}' not found");
        };
        let track = &mut guard.tracks[idx];
        if let Some(m) = filter_mode {
            track.filter_mode = m;
        }
        if let Some(r) = lfo_rate_hz {
            track.lfo_rate_hz = r.clamp(0.0, 16.0);
        }
        if let Some(d) = lfo_depth {
            track.lfo_depth = d.clamp(0.0, 1.0);
        }
        if let Some(drv) = drive {
            track.drive = drv.clamp(0.0, 1.0);
        }
        if let Some(bc) = bitcrush {
            track.bitcrush = bc.clamp(0.0, 1.0);
        }
        if let Some(ch) = chorus {
            track.chorus = ch.clamp(0.0, 1.0);
        }
        if let Some(rev) = reverb_send {
            track.reverb_send = rev.clamp(0.0, 0.90);
        }
        if let Some(sc) = sidechain_amount {
            track.sidechain_amount = sc.clamp(0.0, 0.85);
        }
        Ok(())
    }

    /// Update Master Bus FX (DJ filter, delay mix/feedback/division, reverb mix/decay, drive, volume).
    #[allow(clippy::too_many_arguments)]
    pub fn set_master_fx(
        &self,
        volume: Option<f32>,
        drive: Option<f32>,
        filter_mode: Option<FilterMode>,
        filter_cutoff: Option<f32>,
        filter_resonance: Option<f32>,
        delay_mix: Option<f32>,
        delay_feedback: Option<f32>,
        delay_division: Option<DelayDivision>,
        reverb_mix: Option<f32>,
        reverb_decay: Option<f32>,
    ) -> Result<MasterFx> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        let m = &mut guard.master_fx;
        if let Some(v) = volume {
            m.volume = v.clamp(0.0, 1.5);
        }
        if let Some(d) = drive {
            m.drive = d.clamp(0.0, 1.0);
        }
        if let Some(fm) = filter_mode {
            m.filter_mode = fm;
        }
        if let Some(fc) = filter_cutoff {
            m.filter_cutoff = fc.clamp(50.0, 18_000.0);
        }
        if let Some(fr) = filter_resonance {
            m.filter_resonance = fr.clamp(0.0, 0.88);
        }
        if let Some(dm) = delay_mix {
            m.delay_mix = dm.clamp(0.0, 1.0);
        }
        if let Some(df) = delay_feedback {
            m.delay_feedback = df.clamp(0.0, 0.85);
        }
        if let Some(dd) = delay_division {
            m.delay_division = dd;
        }
        if let Some(rm) = reverb_mix {
            m.reverb_mix = rm.clamp(0.0, 1.0);
        }
        if let Some(rd) = reverb_decay {
            m.reverb_decay = rd.clamp(0.25, 0.92);
        }
        Ok(m.clone())
    }

    pub fn upsert_clip(
        &self,
        track_id: &str,
        clip: Clip,
        launch: Option<LaunchQuantize>,
    ) -> Result<()> {
        let max_steps = clip.total_steps();
        for n in &clip.notes {
            if n.step >= max_steps {
                bail!("note step {} out of range 0..{max_steps}", n.step);
            }
            if n.pitch > 127 {
                bail!("note pitch {} out of MIDI range 0..=127", n.pitch);
            }
            if !(1..=127).contains(&n.velocity) {
                bail!("note velocity {} out of MIDI range 1..=127", n.velocity);
            }
            if !(1..=32).contains(&n.duration_steps) {
                bail!(
                    "note duration_steps {} out of range 1..=32",
                    n.duration_steps
                );
            }
        }
        let clip_id = clip.id.clone();
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        let Some(idx) = guard.find_track_index(track_id) else {
            bail!("track '{track_id}' not found");
        };
        let playing = guard.playing;
        let track = &mut guard.tracks[idx];
        track.clips.insert(clip_id.clone(), clip);
        if let Some(q) = launch {
            match q {
                LaunchQuantize::Immediate => {
                    track.active_clip = Some(clip_id);
                    track.queued_clip = None;
                }
                LaunchQuantize::Bar => {
                    if playing {
                        track.queued_clip = Some(Some(clip_id));
                    } else {
                        track.active_clip = Some(clip_id);
                    }
                }
            }
        }
        Ok(())
    }

    pub fn launch_clip(
        &self,
        track_id: &str,
        clip_id: Option<String>,
        quantize: LaunchQuantize,
    ) -> Result<()> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        let Some(idx) = guard.find_track_index(track_id) else {
            bail!("track '{track_id}' not found");
        };
        let playing = guard.playing;
        let track = &mut guard.tracks[idx];
        if let Some(ref cid) = clip_id
            && !track.clips.contains_key(cid)
        {
            bail!("clip '{cid}' not found on track '{track_id}'");
        }
        match quantize {
            LaunchQuantize::Immediate => {
                track.active_clip = clip_id;
                track.queued_clip = None;
            }
            LaunchQuantize::Bar => {
                if playing {
                    track.queued_clip = Some(clip_id);
                } else {
                    track.active_clip = clip_id;
                }
            }
        }
        Ok(())
    }

    pub fn trigger_note(
        &self,
        track_id: &str,
        pitch: u8,
        velocity: u8,
        duration_ms: u32,
    ) -> Result<()> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        let gate = (duration_ms.clamp(20, 10_000) as f32) / 1000.0;
        if !guard.trigger_note_on(track_id, pitch.min(127), velocity.clamp(1, 127), Some(gate)) {
            bail!("track '{track_id}' not found");
        }
        Ok(())
    }

    pub fn export_pattern(&self) -> Result<MusicPattern> {
        let guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        guard.export_pattern()
    }

    /// Return a clean snapshot of the NULLFUNK NF-01 Endless Radio & DJ state.
    pub fn radio_snapshot(&self) -> Result<RadioSnapshot> {
        let guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        Ok(guard.radio_snapshot())
    }

    /// Tune the analog FM dial (`87.5..=108.0 MHz`). Automatically drops signal strength between
    /// stations (raising static) and switches to the new station's genre when locked on.
    pub fn tune_frequency(&self, mhz: f32) -> Result<RadioSnapshot> {
        let clamped_mhz = if mhz.is_finite() {
            mhz.clamp(87.5, 108.0)
        } else {
            94.2
        };
        let (genre, station_name, signal_strength) = station_for_frequency(clamped_mhz);
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;

        let genre_changed = genre != guard.current_genre || guard.tracks.is_empty();
        let was_playing = guard.playing;
        guard.frequency_mhz = clamped_mhz;
        guard.station_name = station_name.to_string();
        guard.signal_strength = signal_strength;

        if genre_changed && signal_strength >= 0.45 {
            let st_info = station_info_for_genre(genre);
            let seed = guard
                .evolution_seed
                .wrapping_add(guard.bar_counter.wrapping_mul(37))
                .wrapping_add(runtime_entropy_seed() & 0xFFFF);
            guard.evolution_seed = seed;
            // Pick a fresh, genre-appropriate modal / Eastern / microtonal key & organic BPM pocket on every tune/launch
            let key_pool: &[&str] = match genre {
                LiveGenre::Jazz | LiveGenre::BossaNova => &[
                    "D dorian",
                    "G mixolydian",
                    "Eb major",
                    "F lydian",
                    "A dorian",
                    "D harmonic minor",
                ],
                LiveGenre::LofiHiphop | LiveGenre::Vaporwave => {
                    &["D dorian", "C major", "A minor", "F lydian", "D hirajoshi"]
                }
                LiveGenre::Downtempo => &[
                    "A minor",
                    "D maqam bayati",
                    "E hijaz",
                    "F lydian",
                    "D hirajoshi",
                ],
                LiveGenre::Ambient | LiveGenre::Drone => &[
                    "F lydian",
                    "D hirajoshi",
                    "C maqam rast",
                    "E in-sen",
                    "D dorian",
                ],
                LiveGenre::DarkAmbient => &[
                    "C phrygian",
                    "C in-sen",
                    "D hijaz",
                    "D maqam saba",
                    "F double harmonic",
                ],
                LiveGenre::Classical | LiveGenre::NeoClassical => &[
                    "D harmonic minor",
                    "A harmonic minor",
                    "C minor",
                    "F major",
                    "E phrygian",
                ],
                LiveGenre::SoulFunk | LiveGenre::Afrobeat => &[
                    "E dorian",
                    "G mixolydian",
                    "A dorian",
                    "D mixolydian",
                    "G hijaz",
                ],
                LiveGenre::ReggaeDub => &["G minor", "D dorian", "A maqam bayati", "E phrygian"],
                LiveGenre::House | LiveGenre::DeepHouse | LiveGenre::LiquidDnb => {
                    &["C major", "D dorian", "A minor", "F lydian"]
                }
                LiveGenre::Shoegaze | LiveGenre::PostRock => {
                    &["D major", "G major", "E minor", "A hirajoshi", "F lydian"]
                }
                LiveGenre::BerlinTechno | LiveGenre::MinimalTechno | LiveGenre::DubTechno => &[
                    "F minor",
                    "E phrygian",
                    "D hijaz",
                    "A harmonic minor",
                    "G minor",
                ],
                _ => &[
                    st_info.default_key,
                    "F minor",
                    "G minor",
                    "E hijaz",
                    "A harmonic minor",
                ],
            };
            let chosen_key = key_pool[(seed as usize) % key_pool.len()];
            let mut pattern = generate_genre_session(genre, chosen_key, seed);
            let bpm_nudge = ((seed >> 5) % 7) as i16 - 3; // ±3 BPM organic pocket
            pattern.bpm = ((pattern.bpm as i16) + bpm_nudge).clamp(55, 180) as u16;
            let meter_lbl = LiveGenre::time_signature_label(pattern.steps_per_bar);
            guard.load_pattern(&pattern, was_playing);
            // Restore exact dial reading & signal strength (load_pattern snaps to station center)
            guard.frequency_mhz = clamped_mhz;
            guard.station_name = station_name.to_string();
            guard.signal_strength = signal_strength;
            guard.dj_log = format!(
                "Tuned to {clamped_mhz:.1} MHz · {station_name} ({}, {} BPM, {}, {meter_lbl}).",
                genre.display_name(),
                pattern.bpm,
                chosen_key,
            );
        }

        Ok(guard.radio_snapshot())
    }

    /// Apply a validated/clamped Autonomous Radio `DjDirective`, steering purely by `genre` +
    /// musical/DSP parameters and smoothly morphing BPM, filter, static, tape wear, delay, and
    /// reverb over `transition_bars`.
    pub fn apply_dj_directive(&self, directive: &DjDirective) -> Result<RadioSnapshot> {
        let safe = directive.clone().clamped();
        let new_genre = LiveGenre::parse(&safe.genre);
        let target_mhz = safe
            .frequency_mhz
            .unwrap_or_else(|| frequency_for_genre(new_genre));
        let (_, _, signal_strength) = station_for_frequency(target_mhz);

        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;

        let was_playing = guard.playing;
        let prev_bpm = guard.bpm;
        let genre_changed = new_genre != guard.current_genre || guard.tracks.is_empty();

        if genre_changed {
            let seed = guard
                .evolution_seed
                .wrapping_add(guard.bar_counter.wrapping_mul(53))
                .wrapping_add(7);
            let pattern = generate_genre_session(new_genre, &safe.key, seed);
            guard.load_pattern(&pattern, was_playing);
            // Keep previous BPM as starting point so it glides smoothly toward target_bpm
            if was_playing && safe.transition_bars > 1 {
                guard.bpm = prev_bpm;
            } else {
                guard.bpm = f32::from(safe.bpm);
            }
        } else {
            let key_changed = guard.key != safe.key;
            guard.key = safe.key.clone();
            if key_changed {
                // Immediately regenerate clips in the new modal scale so the shift is audible now
                guard.evolution_seed = guard.evolution_seed.wrapping_add(13);
                guard.on_bar_boundary();
            }
        }

        guard.current_genre = new_genre;
        guard.style = safe.genre.clone();
        guard.station_name = safe.station_name.clone();
        guard.title = format!("NF-01 · {}", safe.station_name);
        guard.dj_log = safe.dj_log.clone();
        guard.frequency_mhz = target_mhz;
        guard.signal_strength = signal_strength.max(0.85);
        guard.energy = safe.energy;
        guard.mutation_rate = safe.mutation_rate;
        guard.master_fx.filter_mode = FilterMode::parse(&safe.filter_mode);

        // Derive faceplate MOOD / SPACE / LAYERS macros & organic overlays from the directive
        // so both LLM directives and faceplate encoders stay cohesively in sync.
        let mood = ((safe.filter_cutoff.clamp(300.0, 16_500.0) / 300.0).ln()
            / (16_500.0_f32 / 300.0).ln())
        .clamp(0.0, 1.0);
        let space = ((safe.reverb_mix * 0.7 + safe.delay_mix * 0.3) / 0.72).clamp(0.0, 1.0);
        guard.mood_macro = mood;
        guard.space_macro = space;
        guard.overlay_density = (0.30 + safe.energy * 0.65).clamp(0.15, 1.0);
        guard.ambience = (space * 0.45).clamp(0.0, 0.55);
        guard.vinyl_overlay = (0.04 + safe.tape_wear * 0.65).clamp(0.0, 0.42);
        guard.night_overlay = (0.05 + (1.0 - mood) * 0.25).clamp(0.0, 0.35);
        guard.update_overlay_layer_targets();

        // Apply muted roles cleanly
        for track in &mut guard.tracks {
            let role_slug = track.role.as_str();
            track.mute = safe.muted_roles.iter().any(|r| r == role_slug);
        }

        // Configure smooth bar-synced morph targets
        guard.target_bpm = f32::from(safe.bpm);
        guard.target_cutoff = safe.filter_cutoff;
        guard.target_resonance = safe.filter_resonance;
        guard.target_static = safe.radio_static;
        guard.target_tape_wear = safe.tape_wear;
        guard.target_delay_mix = safe.delay_mix;
        guard.target_reverb_mix = safe.reverb_mix;

        if !was_playing || safe.transition_bars <= 1 {
            guard.bpm = guard.target_bpm;
            guard.master_fx.filter_cutoff = guard.target_cutoff;
            guard.master_fx.filter_resonance = guard.target_resonance;
            guard.radio_static = guard.target_static;
            guard.tape_wear = guard.target_tape_wear;
            guard.master_fx.delay_mix = guard.target_delay_mix;
            guard.master_fx.reverb_mix = guard.target_reverb_mix;
            guard.morph_bars_remaining = 0;
            guard.morph_samples_remaining = 0.0;
        } else {
            guard.morph_bars_remaining = safe.transition_bars;
            let samples_per_bar =
                (60.0 / guard.bpm.clamp(40.0, 240.0)) * 4.0 * guard.sample_rate as f32;
            guard.morph_samples_remaining = f32::from(safe.transition_bars) * samples_per_bar;
        }

        Ok(guard.radio_snapshot())
    }

    /// Update endless radio parameters (endless mode toggle, energy, mutation rate, static, tape wear).
    pub fn set_endless_params(
        &self,
        endless_mode: Option<bool>,
        energy: Option<f32>,
        mutation_rate: Option<f32>,
        radio_static: Option<f32>,
        tape_wear: Option<f32>,
    ) -> Result<RadioSnapshot> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        if let Some(em) = endless_mode {
            guard.endless_mode = em;
        }
        if let Some(e) = energy
            && e.is_finite()
        {
            guard.energy = e.clamp(0.0, 1.0);
        }
        if let Some(m) = mutation_rate
            && m.is_finite()
        {
            guard.mutation_rate = m.clamp(0.0, 1.0);
        }
        if let Some(s) = radio_static
            && s.is_finite()
        {
            let clamped = s.clamp(0.0, 1.0);
            guard.radio_static = clamped;
            guard.target_static = clamped;
        }
        if let Some(t) = tape_wear
            && t.is_finite()
        {
            let clamped = t.clamp(0.0, 1.0);
            guard.tape_wear = clamped;
            guard.target_tape_wear = clamped;
        }
        Ok(guard.radio_snapshot())
    }

    /// Update continuous post-apocalyptic overlay soundscapes (rain/wind, vinyl/hearth, night hum).
    pub fn set_overlays(
        &self,
        rain: Option<f32>,
        vinyl: Option<f32>,
        night: Option<f32>,
    ) -> Result<RadioSnapshot> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        if let Some(r) = rain
            && r.is_finite()
        {
            guard.ambience = r.clamp(0.0, 1.0);
        }
        if let Some(v) = vinyl
            && v.is_finite()
        {
            guard.vinyl_overlay = v.clamp(0.0, 1.0);
        }
        if let Some(n) = night
            && n.is_finite()
        {
            guard.night_overlay = n.clamp(0.0, 1.0);
        }
        Ok(guard.radio_snapshot())
    }

    /// Control how many musical & atmospheric overlay layers fade in/out within the current genre (`0.0..=1.0`).
    pub fn set_overlay_density(&self, density: f32) -> Result<RadioSnapshot> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        if density.is_finite() {
            guard.overlay_density = density.clamp(0.0, 1.0);
            guard.update_overlay_layer_targets();
        }
        Ok(guard.radio_snapshot())
    }

    /// Dramatic MOOD macro (`0.0` dark underwater bunker ↔ `1.0` bright sunlit IDM/ambient):
    /// simultaneously sweeps master SVF cutoff, resonance, harmonic energy, and track tone.
    pub fn set_mood_macro(&self, mood: f32) -> Result<RadioSnapshot> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        if mood.is_finite() {
            let m = mood.clamp(0.0, 1.0);
            guard.mood_macro = m;
            // Exponential filter sweep: 300 Hz (deep dark) -> 16.5 kHz (crystal bright)
            guard.master_fx.filter_cutoff = 300.0 * (16_500.0_f32 / 300.0).powf(m);
            guard.master_fx.filter_resonance = (0.28 - m * 0.22).clamp(0.05, 0.30);
            guard.energy = (0.28 + m * 0.56).clamp(0.20, 0.90);
            // Gently open/darken non-drum track filters for cohesive tonal transformation
            for track in &mut guard.tracks {
                if !matches!(track.patch, SynthPatch::Drums | SynthPatch::SubDrone) {
                    track.filter_cutoff =
                        (650.0 * (14_000.0_f32 / 650.0).powf(m)).clamp(500.0, 16_000.0);
                }
            }
        }
        Ok(guard.radio_snapshot())
    }

    /// Dramatic SPACE macro (`0.0` tight dry punchy headphone groove ↔ `1.0` vast rain-soaked shimmer cathedral):
    /// simultaneously sweeps Dattorro plate/shimmer reverb, dub delay, rain/wind, and vinyl warmth.
    pub fn set_space_macro(&self, space: f32) -> Result<RadioSnapshot> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        if space.is_finite() {
            let s = space.clamp(0.0, 1.0);
            guard.space_macro = s;
            guard.master_fx.reverb_mix = (0.04 + s * 0.64).clamp(0.0, 0.72);
            guard.master_fx.reverb_decay = (0.45 + s * 0.40).clamp(0.35, 0.86);
            guard.master_fx.delay_mix = (0.04 + s * 0.42).clamp(0.0, 0.52);
            guard.ambience = (s * 0.52).clamp(0.0, 0.60);
            guard.vinyl_overlay = (0.04 + s * 0.28).clamp(0.0, 0.40);
            guard.tape_wear = (0.03 + s * 0.22).clamp(0.0, 0.30);
        }
        Ok(guard.radio_snapshot())
    }

    /// Immediately advance the generative seed and evolve ALL active tracks for fresh variation.
    pub fn mutate_now(&self) -> Result<RadioSnapshot> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        guard.evolution_seed = guard.evolution_seed.wrapping_add(0x9E37_79B9);
        let genre = guard.current_genre;
        let key = guard.key.clone();
        let bar_idx = guard.bar_counter.saturating_add(1);
        let energy = guard.energy;
        let mutation_rate = guard.mutation_rate.max(0.60);
        let seed = guard.evolution_seed;
        let default_bars = guard.bars.clamp(2, 4);
        let shared_prog = generate_chord_progression(genre, 8, seed);
        guard.current_chord_degree = shared_prog[(bar_idx as usize) % shared_prog.len()];
        guard.current_progression = shared_prog.clone();
        let spb = guard.steps_per_bar;
        for (idx, track) in guard.tracks.iter_mut().enumerate() {
            if let Some(active_id) = track.active_clip.clone() {
                let mut evolved = evolve_track_clip_with_meter(
                    genre,
                    track.role,
                    &key,
                    bar_idx,
                    default_bars,
                    energy,
                    mutation_rate,
                    seed.wrapping_add((idx as u64 + 1) * 131),
                    &shared_prog,
                    spb,
                );
                evolved.id = active_id.clone();
                track.clips.insert(active_id, evolved);
            }
        }
        guard.update_overlay_layer_targets();
        Ok(guard.radio_snapshot())
    }

    /// Change the active musical mode (`minor`, `dorian`, `lydian`, `phrygian`, `pentatonic`, `major`)
    /// keeping the current root note, and regenerate clips immediately so the modal color is heard now.
    pub fn set_key_mode(&self, mode: &str) -> Result<RadioSnapshot> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        let root = guard
            .key
            .split_whitespace()
            .next()
            .unwrap_or("F")
            .to_string();
        guard.key = format!("{root} {}", mode.trim());
        drop(guard);
        self.mutate_now()
    }

    /// Hot-swap a live track's synth or acoustic studio sample by track id or role (`chords`, `arp`, `lead`, `pad`, `bass`).
    pub fn swap_track_instrument(
        &self,
        role_or_id: &str,
        instrument: &str,
    ) -> Result<(String, SynthPatch)> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;

        let key = instrument.trim().to_lowercase();
        let resolved_patch = match key.as_str() {
            "acoustic_pluck" | "karplus" | "guitar" | "pluck" => SynthPatch::AcousticPluck,
            "lofi_keys" | "felt_piano" => SynthPatch::LoFiKeys,
            "tape_pad" => SynthPatch::TapePad,
            "glass_pluck" => SynthPatch::GlassPluck,
            "sub_drone" | "drone" => SynthPatch::SubDrone,
            "warm_pad" | "pad" => SynthPatch::WarmPad,
            "electric_piano" => SynthPatch::ElectricPiano,
            "fm_bell" | "bell" => SynthPatch::FmBell,
            "supersaw" => SynthPatch::SuperSaw,
            "acid_bass" => SynthPatch::AcidBass,
            _ => {
                let sample_name = match key.as_str() {
                    "piano" => "upright-piano",
                    "rhodes" | "epiano" => "fm-rhodes",
                    "harp" => "concert-harp",
                    "kalimba" => "kenya-kalimba",
                    "sax" | "saxophone" => "tenor-sax",
                    "organ" => "pipe-organ-pad",
                    "flute" | "recorder" => "baroque-flute",
                    "chimes" => "hand-chimes",
                    "glass" | "glasses" => "wine-glasses",
                    other => other,
                };
                let sample = guard.sample_bank.get(sample_name).ok_or_else(|| {
                    anyhow!(
                        "unknown instrument or sample '{instrument}' (use list_samples to inspect loaded acoustic WAVs)"
                    )
                })?;
                SynthPatch::Sampler {
                    sample_name: sample.name.clone(),
                    pitched: true,
                    root_pitch: sample.root_pitch,
                }
            }
        };

        let target_lower = role_or_id.trim().to_lowercase();
        let idx = guard
            .tracks
            .iter()
            .position(|t| t.id.eq_ignore_ascii_case(&target_lower))
            .or_else(|| {
                guard
                    .tracks
                    .iter()
                    .position(|t| t.role.as_str() == target_lower)
            })
            .or_else(|| {
                guard.tracks.iter().position(|t| {
                    matches!(
                        t.role,
                        TrackRole::Lead | TrackRole::Arp | TrackRole::Chords | TrackRole::Pad
                    )
                })
            })
            .ok_or_else(|| anyhow!("no matching track found for '{role_or_id}'"))?;

        guard.tracks[idx].patch = resolved_patch.clone();
        guard.tracks[idx].mute = false;
        let track_id = guard.tracks[idx].id.clone();
        Ok((track_id, resolved_patch))
    }
}

#[cfg(feature = "desktop")]
fn start_cpal_stream() -> Result<(Arc<Mutex<SessionState>>, cpal::Stream)> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .context("no default audio output device found")?;
    let default_cfg = device
        .default_output_config()
        .context("failed to query default audio output config")?;

    let sample_rate = default_cfg.sample_rate().0;
    let channels = default_cfg.channels() as usize;
    let state = Arc::new(Mutex::new(SessionState::new(sample_rate)));

    // Use device-native BufferSize::Default first (prevents ALSA/PipeWire `POLLERR` XRUN storms
    // caused by forcing BufferSize::Fixed on pipewire-alsa).
    let base_config: cpal::StreamConfig = default_cfg.clone().into();
    let stream = build_stream_with_config(
        &device,
        default_cfg.sample_format(),
        &base_config,
        channels,
        Arc::clone(&state),
    )?;

    stream
        .play()
        .context("failed to start audio output stream")?;
    Ok((state, stream))
}

#[cfg(feature = "desktop")]
fn build_stream_with_config(
    device: &cpal::Device,
    sample_format: cpal::SampleFormat,
    config: &cpal::StreamConfig,
    channels: usize,
    state_cb: Arc<Mutex<SessionState>>,
) -> Result<cpal::Stream> {
    let err_count = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let err_fn = move |err| {
        let n = err_count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if n == 0 || n.is_multiple_of(500) {
            eprintln!("[cpal-audio] stream error (#{n}): {err}");
        }
    };

    let stream = match sample_format {
        cpal::SampleFormat::F32 => {
            let mut stereo_scratch = Vec::with_capacity(2048);
            device.build_output_stream(
                config,
                move |data: &mut [f32], _| {
                    let frames = data.len() / channels.max(1);
                    stereo_scratch.resize(frames * 2, 0.0);
                    if let Ok(mut guard) = state_cb.lock() {
                        guard.process_stereo_buffer(&mut stereo_scratch);
                    } else {
                        stereo_scratch.fill(0.0);
                    }
                    write_channels_f32(data, &stereo_scratch, channels);
                },
                err_fn,
                None,
            )?
        }
        cpal::SampleFormat::I16 => {
            let mut stereo_scratch = Vec::with_capacity(2048);
            device.build_output_stream(
                config,
                move |data: &mut [i16], _| {
                    let frames = data.len() / channels.max(1);
                    stereo_scratch.resize(frames * 2, 0.0);
                    if let Ok(mut guard) = state_cb.lock() {
                        guard.process_stereo_buffer(&mut stereo_scratch);
                    } else {
                        stereo_scratch.fill(0.0);
                    }
                    write_channels_i16(data, &stereo_scratch, channels);
                },
                err_fn,
                None,
            )?
        }
        cpal::SampleFormat::U16 => {
            let mut stereo_scratch = Vec::with_capacity(2048);
            device.build_output_stream(
                config,
                move |data: &mut [u16], _| {
                    let frames = data.len() / channels.max(1);
                    stereo_scratch.resize(frames * 2, 0.0);
                    if let Ok(mut guard) = state_cb.lock() {
                        guard.process_stereo_buffer(&mut stereo_scratch);
                    } else {
                        stereo_scratch.fill(0.0);
                    }
                    write_channels_u16(data, &stereo_scratch, channels);
                },
                err_fn,
                None,
            )?
        }
        other => bail!("unsupported cpal sample format: {other:?}"),
    };
    Ok(stream)
}

#[cfg(feature = "desktop")]
fn write_channels_f32(out: &mut [f32], stereo: &[f32], channels: usize) {
    let ch = channels.max(1);
    for (frame_idx, chunk) in out.chunks_mut(ch).enumerate() {
        let l = stereo[frame_idx * 2];
        let r = stereo[frame_idx * 2 + 1];
        if ch == 1 {
            chunk[0] = (l + r) * 0.5;
        } else {
            chunk[0] = l;
            chunk[1] = r;
            for extra in chunk.iter_mut().skip(2) {
                *extra = 0.0;
            }
        }
    }
}

#[cfg(feature = "desktop")]
fn write_channels_i16(out: &mut [i16], stereo: &[f32], channels: usize) {
    let ch = channels.max(1);
    for (frame_idx, chunk) in out.chunks_mut(ch).enumerate() {
        let l = (stereo[frame_idx * 2].clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        let r = (stereo[frame_idx * 2 + 1].clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        if ch == 1 {
            chunk[0] = ((i32::from(l) + i32::from(r)) / 2) as i16;
        } else {
            chunk[0] = l;
            chunk[1] = r;
            for extra in chunk.iter_mut().skip(2) {
                *extra = 0;
            }
        }
    }
}

#[cfg(feature = "desktop")]
fn write_channels_u16(out: &mut [u16], stereo: &[f32], channels: usize) {
    let ch = channels.max(1);
    for (frame_idx, chunk) in out.chunks_mut(ch).enumerate() {
        let to_u16 = |v: f32| ((v.clamp(-1.0, 1.0) * 0.5 + 0.5) * u16::MAX as f32) as u16;
        let l = to_u16(stereo[frame_idx * 2]);
        let r = to_u16(stereo[frame_idx * 2 + 1]);
        if ch == 1 {
            chunk[0] = ((u32::from(l) + u32::from(r)) / 2) as u16;
        } else {
            chunk[0] = l;
            chunk[1] = r;
            for extra in chunk.iter_mut().skip(2) {
                *extra = u16::MAX / 2;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headless_engine_renders_nonzero_stereo_audio_from_preset() {
        let engine = LiveEngine::start(false);
        let preset = MusicPattern::demo_preset("berlin-techno");
        engine.load_pattern(&preset, true).expect("load preset");

        let mut buf = vec![0.0f32; 4096 * 2];
        {
            let mut guard = engine.state.lock().expect("lock");
            guard.process_stereo_buffer(&mut buf);
        }
        let peak = buf.iter().fold(0.0f32, |acc, &v| acc.max(v.abs()));
        assert!(
            peak > 0.05,
            "expected audible stereo output, got peak={peak}"
        );
    }

    #[test]
    fn clip_launch_and_midi_cc_control_work() {
        let engine = LiveEngine::start(false);
        engine
            .create_track(
                "stab".to_string(),
                "Dub Stab".to_string(),
                3,
                SynthPatch::Sampler {
                    sample_name: "dub-chord-stab".to_string(),
                    pitched: true,
                    root_pitch: 60,
                },
            )
            .expect("create sampler track");
        engine
            .upsert_clip(
                "stab",
                Clip {
                    id: "c1".to_string(),
                    name: "Offbeat Stab".to_string(),
                    bars: 1,
                    steps_per_bar: 16,
                    notes: vec![NoteEvent {
                        step: 0,
                        pitch: 60,
                        velocity: 110,
                        duration_steps: 4,
                    }],
                },
                Some(LaunchQuantize::Immediate),
            )
            .expect("upsert clip");
        engine.set_playing(true).expect("play");

        {
            let mut guard = engine.state.lock().expect("lock");
            guard.handle_midi_message(&[0xB3, 74, 64]);
            let cutoff = guard.tracks[0].filter_cutoff;
            assert!(
                cutoff < 3000.0 && cutoff > 300.0,
                "unexpected cutoff {cutoff}"
            );
        }
    }

    #[test]
    fn on_the_fly_genre_track_generation_works() {
        let engine = LiveEngine::start(false);
        let id = engine
            .add_genre_track(
                LiveGenre::AcidHouse,
                TrackRole::Bass,
                Some("A minor"),
                42,
                LaunchQuantize::Immediate,
            )
            .expect("add genre track");
        let snap = engine.snapshot().expect("snap");
        assert_eq!(snap.tracks.len(), 1);
        assert_eq!(snap.tracks[0].id, id);
        assert!(snap.tracks[0].clips[0].note_count > 4);
    }

    #[test]
    fn tune_frequency_and_dj_directive_update_radio_state_and_evolve_bars() {
        let engine = LiveEngine::start(false);
        let r1 = engine.tune_frequency(91.3).expect("tune lo-fi");
        assert_eq!(r1.current_genre, LiveGenre::LofiHiphop);
        assert_eq!(r1.station_name, "RUSTY TAPE // LO-FI SHELTER");
        assert!(r1.signal_strength > 0.95);

        let directive = DjDirective {
            station_name: "ACID REACTOR // 303 SECTOR".to_string(),
            dj_log: "Geiger counter ticking in 303 time.".to_string(),
            genre: "acid-house".to_string(),
            frequency_mhz: Some(97.1),
            bpm: 128,
            key: "A minor".to_string(),
            energy: 0.85,
            mutation_rate: 0.70,
            filter_mode: "low_pass".to_string(),
            filter_cutoff: 3200.0,
            filter_resonance: 0.45,
            radio_static: 0.25,
            tape_wear: 0.30,
            delay_mix: 0.40,
            reverb_mix: 0.25,
            transition_bars: 2,
            muted_roles: vec!["pad".to_string()],
        };
        engine.set_playing(true).expect("play");
        let r2 = engine
            .apply_dj_directive(&directive)
            .expect("apply directive");
        assert_eq!(r2.current_genre, LiveGenre::AcidHouse);
        assert_eq!(r2.morph_bars_remaining, 2);

        // Advance audio through > 1 full bar at 82 BPM (~2.93s = ~129k frames)
        let mut buf = vec![0.0f32; 4096 * 2];
        {
            let mut guard = engine.state.lock().expect("lock");
            for _ in 0..36 {
                guard.process_stereo_buffer(&mut buf);
            }
        }
        let r3 = engine.radio_snapshot().expect("radio snap");
        assert!(
            r3.bar_counter >= 1,
            "expected bar_counter to advance, got {}",
            r3.bar_counter
        );
        assert!(
            r3.morph_bars_remaining < 2,
            "expected smooth morph to progress"
        );
    }

    #[test]
    fn stopped_engine_is_completely_silent_with_no_idle_static() {
        let engine = LiveEngine::start(false);
        let mut buf = vec![0.0f32; 4096 * 2];
        {
            let mut guard = engine.state.lock().expect("lock");
            guard.process_stereo_buffer(&mut buf);
        }
        let peak = buf.iter().fold(0.0f32, |acc, &v| acc.max(v.abs()));
        assert!(
            peak < 1e-5,
            "expected dead-silent output when stopped, got peak={peak}"
        );
    }

    #[test]
    fn zdf_svf_stays_stable_at_high_cutoff_and_high_resonance() {
        for mode in [
            FilterMode::LowPass,
            FilterMode::HighPass,
            FilterMode::BandPass,
            FilterMode::Notch,
        ] {
            let mut svf = StereoSvf::default();
            for i in 0..2048 {
                let x = (TAU * 440.0 * i as f32 / 44_100.0).sin() * 0.5;
                let (l, r) = svf.process_mode(x, x, mode, 16_500.0, 0.90, 44_100.0);
                assert!(l.is_finite() && r.is_finite(), "SVF NaN/Inf in {mode:?}");
                assert!(
                    l.abs() < 4.5 && r.abs() < 4.5,
                    "SVF blew up in {mode:?}: l={l}, r={r}"
                );
            }
        }
    }

    #[test]
    fn radio_static_has_no_harsh_full_scale_clicks() {
        let mut static_dsp = RadioStaticDsp::default();
        let mut max_abs = 0.0f32;
        for _ in 0..44_100 {
            let (l, r) = static_dsp.process(0.5, 0.35, 44_100.0);
            max_abs = max_abs.max(l.abs()).max(r.abs());
        }
        assert!(
            max_abs < 0.12,
            "expected smooth radio static without harsh clicks, got max_abs={max_abs}"
        );
    }

    #[test]
    fn dattorro_plate_and_karplus_strong_render_clean_bounded_audio() {
        let mut ks = KarplusString::default();
        let mut rev = StereoReverb::new(44_100);
        let mut seed = 0x1234_5678u32;
        ks.pluck(0, 1, 60, 0.0, 0.85, 0.0, 44_100.0, &mut seed);
        let mut peak = 0.0f32;
        for _ in 0..8_192 {
            let (kl, kr) = ks.render_sample(44_100.0);
            let (rl, rr) = rev.process(kl, kr, 0.78);
            assert!(kl.is_finite() && kr.is_finite() && rl.is_finite() && rr.is_finite());
            peak = peak.max(kl.abs()).max(kr.abs()).max(rl.abs()).max(rr.abs());
        }
        assert!(peak > 0.05 && peak <= 1.5, "unexpected peak={peak}");
    }

    #[test]
    fn tape_wear_dsp_impulse_has_no_comb_filter_double_spike() {
        let mut tape = TapeWearDsp::default();
        let mut ir = Vec::with_capacity(64);
        for i in 0..64 {
            let x = if i == 0 { 1.0 } else { 0.0 };
            let (l, _) = tape.process(x, x, 0.25, 44_100.0);
            ir.push(l);
        }
        // Sample 0 must be silent (no un-delayed dry path leaking through!)
        assert!(
            ir[0].abs() < 1e-6,
            "expected zero dry spike at sample 0 (comb filter leak), got {}",
            ir[0]
        );
        // Single delayed impulse peak around sample 16
        let delayed_peak = ir[12..24].iter().fold(0.0f32, |acc, &v| acc.max(v.abs()));
        assert!(
            delayed_peak > 0.35,
            "expected clean delayed impulse around sample 16, got {delayed_peak}"
        );
    }

    #[test]
    fn hihat_choke_group_silences_open_hat_quickly() {
        let mut state = SessionState::new(44_100);
        let mut track = LiveTrack::new_for_style(
            "drums".to_string(),
            "Drums".to_string(),
            9,
            SynthPatch::Drums,
            "berlin-techno",
        );
        track.uid = state.alloc_track_uid();
        state.tracks.push(track);

        // Trigger open hi-hat (46), let it ring briefly, then choke with closed hi-hat (42)
        state.trigger_note_on_idx(0, 46, 110, None, 0.0);
        let mut buf = vec![0.0f32; 512 * 2];
        state.process_stereo_buffer(&mut buf);
        assert!(
            state.voices.iter().any(|v| v.pitch == 46 && !v.released),
            "open hat should still be ringing before choke"
        );

        state.trigger_note_on_idx(0, 42, 100, None, 0.0);
        assert!(
            state
                .voices
                .iter()
                .any(|v| v.pitch == 46 && v.released && v.fast_release_dur == Some(0.015)),
            "closed hat (42) must choke open hat (46) with 15 ms fast release"
        );

        // After ~25 ms (~1100 frames), the choked open hat must be gone
        let mut after = vec![0.0f32; 1200 * 2];
        state.process_stereo_buffer(&mut after);
        assert!(
            !state.voices.iter().any(|v| v.pitch == 46),
            "choked open hat should finish within 25 ms"
        );
    }

    #[test]
    fn smooth_mute_and_station_switch_have_no_nan_or_extreme_clicks() {
        let engine = LiveEngine::start(false);
        let preset = MusicPattern::demo_preset("berlin-techno");
        engine.load_pattern(&preset, true).expect("load preset");

        let mut buf = vec![0.0f32; 1024 * 2];
        {
            let mut guard = engine.state.lock().expect("lock");
            guard.process_stereo_buffer(&mut buf);
        }
        let last_l = buf[buf.len() - 2];
        let last_r = buf[buf.len() - 1];

        // Mute all tracks mid-playback and switch stations — must stay finite with no hard step discontinuity
        {
            let mut guard = engine.state.lock().expect("lock");
            for t in &mut guard.tracks {
                t.mute = true;
            }
            guard.process_stereo_buffer(&mut buf);
        }
        assert!(buf.iter().all(|v| v.is_finite()));
        let jump_l = (buf[0] - last_l).abs();
        let jump_r = (buf[1] - last_r).abs();
        assert!(
            jump_l < 0.6 && jump_r < 0.6,
            "unexpected mute discontinuity: jump_l={jump_l}, jump_r={jump_r}"
        );

        // Switch station while playing
        engine.tune_frequency(91.3).expect("tune lo-fi");
        {
            let mut guard = engine.state.lock().expect("lock");
            guard.process_stereo_buffer(&mut buf);
        }
        assert!(buf.iter().all(|v| v.is_finite()));
        let peak = buf.iter().fold(0.0f32, |acc, &v| acc.max(v.abs()));
        assert!(peak <= 1.0, "expected bounded output <= 1.0, got {peak}");
    }

    #[test]
    fn bus_compressor_attenuates_loud_signals_smoothly() {
        let sr = 44_100.0;
        let mut comp = BusCompressor::default();
        let mut quiet_peak = 0.0f32;
        for i in 0..4096 {
            let x = 0.12 * (TAU * 440.0 * i as f32 / sr).sin();
            let (l, _) = comp.process(x, x, sr);
            assert!(l.is_finite());
            if i >= 2048 {
                quiet_peak = quiet_peak.max(l.abs());
            }
        }
        // Below threshold (-12 dBFS = 0.25), signal stays near unity * makeup (~1.1x)
        assert!(
            quiet_peak > 0.11 && quiet_peak < 0.17,
            "expected near-unity gain below threshold, got peak={quiet_peak}"
        );

        let mut loud_peak = 0.0f32;
        for i in 0..8192 {
            let x = 0.95 * (TAU * 440.0 * i as f32 / sr).sin();
            let (l, r) = comp.process(x, x, sr);
            assert!(l.is_finite() && r.is_finite());
            if i >= 4096 {
                loud_peak = loud_peak.max(l.abs());
            }
        }
        // Loud 440 Hz tone at 0.95 must be noticeably compressed below uncompressed 0.95
        assert!(
            loud_peak < 0.78,
            "expected SSL-style soft-knee compression on 0.95 440Hz input, got {loud_peak}"
        );
    }

    #[test]
    fn lookahead_limiter_catches_hot_transients_cleanly() {
        let sr = 44_100.0;
        let mut lim = LookaheadLimiter::default();
        let mut max_out = 0.0f32;
        for i in 0..2048 {
            let x = if (200..260).contains(&i) { 2.5 } else { 0.3 };
            let (l, r) = lim.process(x, -x, sr);
            assert!(l.is_finite() && r.is_finite());
            max_out = max_out.max(l.abs()).max(r.abs());
        }
        assert!(max_out <= 1.0, "limiter exceeded 1.0: {max_out}");
    }

    #[test]
    fn eval_all_28_genres_audio_quality() {
        assert_eq!(LiveGenre::ALL.len(), 28);
        let sr = SAMPLE_RATE as usize;
        let total_frames = sr * 2;
        println!(
            "{:<18} | {:>10} | {:>8} | {:>11}",
            "genre", "rms_dbfs", "peak", "stereo_diff"
        );
        println!("{:-<18}-+-{:-<10}-+-{:-<8}-+-{:-<11}", "", "", "", "");

        for (i, &genre) in LiveGenre::ALL.iter().enumerate() {
            let engine = LiveEngine::start(false);
            let st = station_info_for_genre(genre);
            let pattern = generate_genre_session(genre, st.default_key, 1000 + i as u64);
            engine.load_pattern(&pattern, true).expect("load genre");

            let mut block = vec![0.0f32; 1024 * 2];
            let mut sum_sq = 0.0f64;
            let mut peak = 0.0f32;
            let mut diff_sum = 0.0f64;
            let mut rendered = 0usize;

            while rendered < total_frames {
                let n = (total_frames - rendered).min(1024);
                let slice = &mut block[..n * 2];
                {
                    let mut guard = engine.state.lock().expect("lock");
                    guard.process_stereo_buffer(slice);
                }
                for frame in slice.as_chunks::<2>().0 {
                    let l = frame[0];
                    let r = frame[1];
                    assert!(
                        l.is_finite() && r.is_finite(),
                        "genre {} produced NaN/Inf",
                        genre.as_slug()
                    );
                    peak = peak.max(l.abs()).max(r.abs());
                    sum_sq += f64::from(l) * f64::from(l) + f64::from(r) * f64::from(r);
                    diff_sum += f64::from((l - r).abs());
                }
                rendered += n;
            }

            let rms = (sum_sq / (total_frames * 2) as f64).sqrt() as f32;
            let rms_dbfs = if rms > 1e-9 {
                20.0 * rms.log10()
            } else {
                -120.0
            };
            let stereo_diff = (diff_sum / total_frames as f64) as f32;

            println!(
                "{:<18} | {:>7.2} dB | {:>8.4} | {:>11.5}",
                genre.as_slug(),
                rms_dbfs,
                peak,
                stereo_diff
            );

            assert!(
                peak <= 1.0,
                "genre {} clipped: peak={peak}",
                genre.as_slug()
            );
            assert!(
                rms > 0.008,
                "genre {} too quiet: rms={rms} ({rms_dbfs:.2} dBFS)",
                genre.as_slug()
            );
        }
    }

    #[test]
    #[ignore]
    fn record_genre_eval_wavs() {
        let out_dir = std::env::var("EVAL_OUT_DIR").unwrap_or_else(|_| "output/eval".to_string());
        std::fs::create_dir_all(&out_dir).expect("create eval dir");
        let genres: &[(&str, LiveGenre, f32, f32, f32, f32)] = &[
            // (slug, genre, rain, vinyl, night, cutoff)
            ("01_lofi", LiveGenre::LofiHiphop, 0.28, 0.24, 0.12, 6_200.0),
            ("02_ambient", LiveGenre::Ambient, 0.38, 0.16, 0.18, 5_200.0),
            ("03_jazz", LiveGenre::Jazz, 0.18, 0.20, 0.08, 7_200.0),
            ("04_dub", LiveGenre::DubTechno, 0.22, 0.14, 0.12, 5_800.0),
            (
                "05_techno",
                LiveGenre::BerlinTechno,
                0.06,
                0.05,
                0.05,
                8_400.0,
            ),
        ];

        for &(slug, genre, rain, vinyl, night, cutoff) in genres {
            let mhz = crate::engine::generator::frequency_for_genre(genre);
            let engine = LiveEngine::start(false);
            engine
                .set_endless_params(Some(true), Some(0.56), Some(0.58), Some(0.0), Some(0.16))
                .expect("endless params");
            engine
                .set_overlays(Some(rain), Some(vinyl), Some(night))
                .expect("overlays");
            engine
                .set_master_fx(
                    None,
                    None,
                    None,
                    Some(cutoff),
                    Some(0.12),
                    Some(0.28),
                    None,
                    None,
                    Some(0.36),
                    None,
                )
                .expect("master fx");
            engine.tune_frequency(mhz).expect("tune");
            engine.set_playing(true).expect("play");

            let sr = SAMPLE_RATE;
            let total_frames = (sr as usize) * 14;
            let spec = hound::WavSpec {
                channels: 2,
                sample_rate: sr,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            };
            let path = format!("{out_dir}/{slug}.wav");
            let mut writer = hound::WavWriter::create(&path, spec).expect("create wav");
            let mut block = vec![0.0f32; 1024 * 2];
            let mut written = 0usize;
            while written < total_frames {
                let n = (total_frames - written).min(1024);
                let slice = &mut block[..n * 2];
                {
                    let mut guard = engine.state.lock().expect("lock");
                    guard.process_stereo_buffer(slice);
                }
                for &s in slice.iter() {
                    let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                    writer.write_sample(v).expect("write");
                }
                written += n;
            }
            writer.finalize().expect("finalize");
        }
    }

    #[test]
    fn station_switch_clears_karplus_plucks_and_delay_reverb_tails() {
        let mut state = SessionState::new(SAMPLE_RATE);
        let ambient = generate_genre_session(LiveGenre::Ambient, "D hirajoshi", 42);
        state.load_pattern(&ambient, true);
        // Trigger a Karplus pluck and render audio so delay & reverb buffers fill
        state.karplus_pool[0].pluck(
            usize::MAX,
            0,
            69,
            0.0,
            0.9,
            0.0,
            SAMPLE_RATE as f32,
            &mut state.voice_seed,
        );
        let mut buf = vec![0.0f32; 2048];
        state.process_stereo_buffer(&mut buf);
        assert!(state.karplus_pool.iter().any(|k| k.active));

        // Switch station to Berlin Techno -> all Karplus plucks & delay/reverb tails must be cleared
        let techno = generate_genre_session(LiveGenre::BerlinTechno, "F minor", 99);
        state.load_pattern(&techno, true);
        assert!(
            state.karplus_pool.iter().all(|k| !k.active),
            "karplus plucks should be cleared on station switch"
        );
        assert!(
            state.delay.buf_l.iter().all(|&s| s == 0.0),
            "delay buffer should be cleared on station switch"
        );
    }
}
