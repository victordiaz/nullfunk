//! Real-time Ableton Live-inspired audio engine:
//! - Low-latency zero-allocation stereo audio callback via `cpal`
//! - PolyBLEP anti-aliased oscillators + per-voice resonant 2-pole filter envelopes
//! - Real studio CC0 WAV drum kits (TR-909, TR-808, LinnDrum, Cassette Lo-Fi) + pitched sampler
//! - Automatic kick-triggered sidechain ducking for club glue
//! - Per-track resonant SVF filter + tempo-synced ping-pong dub delay + stereo Schroeder reverb
//! - Bar-quantized or immediate Ableton-style clip launcher

use anyhow::{Context, Result, anyhow, bail};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::path::Path;
use std::sync::{Arc, Mutex};

use super::generator::{
    LiveGenre, TrackRole, evolve_track_clip, generate_genre_session, generate_role_clip,
    station_for_frequency, station_info_for_genre,
};
use super::sampler::{SampleBank, SampleData, SampleInfo};
use super::synth::{SAMPLE_RATE, midi_to_hz};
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

        // Left channel
        let v3_l = in_l - self.ic2_l;
        let v1_l = a1 * self.ic1_l + a2 * v3_l;
        let v2_l = self.ic2_l + a2 * self.ic1_l + a3 * v3_l;
        self.ic1_l = flush_denormal((2.0 * v1_l - self.ic1_l).clamp(-4.0, 4.0));
        self.ic2_l = flush_denormal((2.0 * v2_l - self.ic2_l).clamp(-4.0, 4.0));

        // Right channel
        let v3_r = in_r - self.ic2_r;
        let v1_r = a1 * self.ic1_r + a2 * v3_r;
        let v2_r = self.ic2_r + a2 * self.ic1_r + a3 * v3_r;
        self.ic1_r = flush_denormal((2.0 * v1_r - self.ic1_r).clamp(-4.0, 4.0));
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

/// Zero-allocation stereo chorus line (512-sample ring buffer with linear fractional interpolation).
#[derive(Debug, Clone)]
struct TrackChorus {
    buf_l: [f32; 512],
    buf_r: [f32; 512],
    idx: usize,
    lfo_phase: f32,
}

impl Default for TrackChorus {
    fn default() -> Self {
        Self {
            buf_l: [0.0; 512],
            buf_r: [0.0; 512],
            idx: 0,
            lfo_phase: 0.0,
        }
    }
}

impl TrackChorus {
    #[inline]
    fn process(&mut self, in_l: f32, in_r: f32, mix: f32, sr: f32) -> (f32, f32) {
        self.buf_l[self.idx] = in_l;
        self.buf_r[self.idx] = in_r;
        if mix <= 0.005 {
            self.idx = (self.idx + 1) & 511;
            return (in_l, in_r);
        }
        self.lfo_phase = (self.lfo_phase + 0.65 / sr).fract();
        let mod_l = 160.0 + 75.0 * (TAU * self.lfo_phase).sin();
        let mod_r = 160.0 + 75.0 * (TAU * self.lfo_phase + FRAC_PI_2).sin();

        // Linear fractional interpolation eliminates integer-jump zipper noise
        let dl_int = (mod_l.floor() as usize).clamp(1, 509);
        let dl_frac = mod_l - mod_l.floor();
        let rl0 = (self.idx + 512 - dl_int) & 511;
        let rl1 = (self.idx + 512 - (dl_int + 1)) & 511;
        let wet_l = self.buf_l[rl0] + (self.buf_l[rl1] - self.buf_l[rl0]) * dl_frac;

        let dr_int = (mod_r.floor() as usize).clamp(1, 509);
        let dr_frac = mod_r - mod_r.floor();
        let rr0 = (self.idx + 512 - dr_int) & 511;
        let rr1 = (self.idx + 512 - (dr_int + 1)) & 511;
        let wet_r = self.buf_r[rr0] + (self.buf_r[rr1] - self.buf_r[rr0]) * dr_frac;

        self.idx = (self.idx + 1) & 511;

        let m = mix.clamp(0.0, 1.0);
        let dry = 1.0 - m * 0.35;
        (in_l * dry + wet_l * m * 0.58, in_r * dry + wet_r * m * 0.58)
    }
}

/// PolyBLEP anti-aliasing correction for band-limited saw/square oscillators.
#[inline]
fn polyblep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

#[inline]
fn blep_saw(phase: f32, dt: f32) -> f32 {
    (2.0 * phase - 1.0) - polyblep(phase, dt)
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
    chorus_dsp: TrackChorus,
    lfo_phase: f32,
    crush_counter: u32,
    crush_hold: (f32, f32),
    /// Smoothly crossfaded autonomous overlay gain (`0.0..=1.0`) driven by `overlay_density`.
    auto_layer_target: f32,
    auto_layer_gain: f32,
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
            } else if s.contains("synth") || s.contains("wave") || s.contains("rock") {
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
                || s.contains("dubstep")
                || s.contains("trap")
            {
                drum_kit.insert(35, "sub-kick-long".to_string());
                drum_kit.insert(36, "kick-808".to_string());
                drum_kit.insert(37, "rim-505".to_string());
                drum_kit.insert(38, "snare-909".to_string());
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
            SynthPatch::Drums => (0.88, 16_500.0, 0.05, 0.02, 0.03, 0.0),
            SynthPatch::AcidBass => (0.76, 2_200.0, 0.28, 0.0, 0.0, 0.36 * sc_mult),
            SynthPatch::SubDrone => (0.78, 950.0, 0.12, 0.0, 0.0, 0.28 * sc_mult),
            SynthPatch::SuperSaw => (0.56, 4_200.0, 0.18, 0.24, 0.24, 0.28 * sc_mult),
            SynthPatch::WarmPad => (0.52, 2_400.0, 0.12, 0.22, 0.42, 0.42 * sc_mult),
            SynthPatch::TapePad => (0.54, 2_200.0, 0.14, 0.28, 0.48, 0.38 * sc_mult),
            SynthPatch::ElectricPiano => (0.68, 6_500.0, 0.08, 0.20, 0.26, 0.20 * sc_mult),
            SynthPatch::LoFiKeys => (0.70, 3_600.0, 0.10, 0.22, 0.32, 0.16 * sc_mult),
            SynthPatch::FmBell => (0.60, 7_500.0, 0.10, 0.30, 0.30, 0.14 * sc_mult),
            SynthPatch::GlassPluck => (0.66, 6_800.0, 0.12, 0.34, 0.38, 0.14 * sc_mult),
            SynthPatch::AcousticPluck => (0.74, 6_200.0, 0.08, 0.30, 0.38, 0.12 * sc_mult),
            SynthPatch::Sampler { .. } => (0.74, 4_200.0, 0.14, 0.28, 0.32, 0.24 * sc_mult),
        };

        let (drive, chorus) = match &patch {
            SynthPatch::AcidBass => (0.07, 0.0),
            SynthPatch::SubDrone => (0.03, 0.12),
            SynthPatch::WarmPad | SynthPatch::SuperSaw => (0.02, 0.22),
            SynthPatch::TapePad => (0.04, 0.32),
            SynthPatch::ElectricPiano | SynthPatch::LoFiKeys => (0.04, 0.18),
            SynthPatch::GlassPluck | SynthPatch::AcousticPluck => (0.0, 0.14),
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
            chorus_dsp: TrackChorus::default(),
            lfo_phase: 0.0,
            crush_counter: 0,
            crush_hold: (0.0, 0.0),
            auto_layer_target: 1.0,
            auto_layer_gain: 1.0,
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
    },
}

#[derive(Debug, Clone)]
struct Voice {
    track_idx: usize,
    track_uid: u64,
    pitch: u8,
    velocity: f32,
    kind: VoiceKind,
    phases: [f32; 5],
    voice_filter: StereoSvf,
    age_sec: f32,
    start_delay_sec: f32,
    detune_ratio: f32,
    gate_sec: Option<f32>,
    released: bool,
    release_sec: f32,
    noise_seed: u32,
}

impl Voice {
    #[inline]
    fn is_done(&self) -> bool {
        match &self.kind {
            VoiceKind::Sample {
                data,
                pos,
                release_dur,
                ..
            } => {
                *pos >= data.len_frames() as f64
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
        let t = self.age_sec;
        self.age_sec += dt;

        let freq = midi_to_hz(self.pitch) * self.detune_ratio;
        let vel = self.velocity;

        match &mut self.kind {
            VoiceKind::Sample {
                data,
                pos,
                rate_ratio,
                attack_sec,
                release_dur,
                warm_lp_hz,
            } => {
                let sample = data.sample_at(*pos).unwrap_or((0.0, 0.0));
                *pos += *rate_ratio;
                let atk_env = if *attack_sec > 0.0005 {
                    (t / *attack_sec).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                let rel_env = if self.released {
                    let r = (1.0 - self.release_sec / release_dur.max(0.02)).max(0.0);
                    r * r
                } else {
                    1.0
                };
                let (sl, sr_s) = if *warm_lp_hz < 16_000.0 {
                    self.voice_filter
                        .process(sample.0, sample.1, *warm_lp_hz, 0.08, sr)
                } else {
                    sample
                };
                let gain = vel * atk_env * rel_env;
                (sl * gain, sr_s * gain)
            }
            VoiceKind::Synth(patch) => match patch {
                SynthPatch::Drums => {
                    let s = render_drum_voice(self.pitch, t, &mut self.noise_seed) * vel;
                    (s, s)
                }
                SynthPatch::AcidBass => {
                    // TB-303 / Moog-style PolyBLEP saw + sub sine + resonant filter envelope
                    let env =
                        live_adsr(t, self.released, self.release_sec, 0.002, 0.14, 0.52, 0.07);
                    let f_dt = freq / sr;
                    let sub_dt = (freq * 0.5) / sr;
                    self.phases[0] = (self.phases[0] + f_dt).fract();
                    self.phases[1] = (self.phases[1] + sub_dt).fract();

                    let saw = blep_saw(self.phases[0], f_dt);
                    let sub = (TAU * self.phases[1]).sin();
                    let raw = 0.62 * saw + 0.48 * sub;

                    // Punchy exponential filter envelope
                    let filt_env = (-t * 11.5).exp();
                    let cutoff = (170.0 + filt_env * (1600.0 + vel * 2100.0)).clamp(120.0, 6500.0);
                    let (fl, _) = self.voice_filter.process(raw, raw, cutoff, 0.46, sr);
                    let warm = (fl * 1.45).tanh() * env * vel * 0.62;
                    (warm, warm)
                }
                SynthPatch::SuperSaw => {
                    // 5-voice stereo detuned PolyBLEP unison supersaw + warm filter envelope
                    let env =
                        live_adsr(t, self.released, self.release_sec, 0.008, 0.12, 0.65, 0.14);
                    const DETUNES: [f32; 5] = [0.9935, 0.9972, 1.0, 1.0028, 1.0065];
                    const PAN_L: [f32; 5] = [0.85, 0.68, 0.50, 0.32, 0.15];
                    let mut sum_l = 0.0f32;
                    let mut sum_r = 0.0f32;
                    for i in 0..5 {
                        let inc = (freq * DETUNES[i]) / sr;
                        self.phases[i] = (self.phases[i] + inc).fract();
                        let s = blep_saw(self.phases[i], inc);
                        sum_l += s * PAN_L[i];
                        sum_r += s * (1.0 - PAN_L[i]);
                    }
                    sum_l *= 0.28;
                    sum_r *= 0.28;

                    let filt_env = (-t * 6.5).exp();
                    let cutoff = (520.0 + filt_env * (2600.0 * vel)).clamp(300.0, 9000.0);
                    let (fl, fr) = self.voice_filter.process(sum_l, sum_r, cutoff, 0.24, sr);
                    (fl * env * vel * 0.52, fr * env * vel * 0.52)
                }
                SynthPatch::WarmPad => {
                    // Analog Juno strings pad: slow attack, chorus LFO, soft low-pass
                    let env = live_adsr(t, self.released, self.release_sec, 0.14, 0.35, 0.72, 0.75);
                    let lfo = (TAU * 0.45 * t).sin() * 0.0025;
                    let inc1 = (freq * (0.996 + lfo)) / sr;
                    let inc2 = (freq * (1.004 - lfo)) / sr;
                    let inc_sub = (freq * 0.5) / sr;
                    self.phases[0] = (self.phases[0] + inc1).fract();
                    self.phases[1] = (self.phases[1] + inc2).fract();
                    self.phases[2] = (self.phases[2] + inc_sub).fract();

                    let l =
                        blep_saw(self.phases[0], inc1) * 0.45 + (TAU * self.phases[2]).sin() * 0.35;
                    let r =
                        blep_saw(self.phases[1], inc2) * 0.45 + (TAU * self.phases[2]).sin() * 0.35;
                    let (fl, fr) = self
                        .voice_filter
                        .process(l, r, 1350.0 + vel * 650.0, 0.18, sr);
                    (fl * env * vel * 0.36, fr * env * vel * 0.36)
                }
                SynthPatch::TapePad => {
                    // Boards-of-Canada / WALL-E nostalgic warm tape pad:
                    // soft detuned triangle + gentle saw + slow per-voice pitch drift + breathing LPF
                    let env = live_adsr(t, self.released, self.release_sec, 0.28, 0.45, 0.76, 0.82);
                    let drift =
                        (TAU * 0.31 * t + (self.noise_seed & 255) as f32 * 0.025).sin() * 0.0032;
                    let inc1 = (freq * (0.995 + drift)) / sr;
                    let inc2 = (freq * (1.005 - drift)) / sr;
                    let inc_fifth = (freq * 1.4983 * (1.0 + drift * 0.5)) / sr;
                    let inc_sub = (freq * 0.5) / sr;
                    self.phases[0] = (self.phases[0] + inc1).fract();
                    self.phases[1] = (self.phases[1] + inc2).fract();
                    self.phases[2] = (self.phases[2] + inc_fifth).fract();
                    self.phases[3] = (self.phases[3] + inc_sub).fract();

                    let tri1 = 4.0 * (self.phases[0] - 0.5).abs() - 1.0;
                    let tri2 = 4.0 * (self.phases[1] - 0.5).abs() - 1.0;
                    let saw_soft = blep_saw(self.phases[0], inc1) * 0.24;
                    let fifth = (TAU * self.phases[2]).sin() * 0.18;
                    let sub = (TAU * self.phases[3]).sin() * 0.28;

                    let raw_l = tri1 * 0.48 + saw_soft + fifth + sub;
                    let raw_r = tri2 * 0.48 + saw_soft * 0.85 - fifth * 0.6 + sub;
                    let breathe = 0.5 + 0.5 * (TAU * 0.18 * t).sin();
                    let cutoff = (580.0 + breathe * 950.0 + vel * 550.0).clamp(320.0, 3200.0);
                    let (fl, fr) = self.voice_filter.process(raw_l, raw_r, cutoff, 0.22, sr);
                    (fl * env * vel * 0.42, fr * env * vel * 0.42)
                }
                SynthPatch::ElectricPiano => {
                    // Warm Rhodes Mk1: sine fundamental + soft bell tine + subtle stereo tremolo
                    let env =
                        live_adsr(t, self.released, self.release_sec, 0.004, 0.45, 0.28, 0.18);
                    let inc = freq / sr;
                    self.phases[0] = (self.phases[0] + inc).fract();
                    self.phases[1] = (self.phases[1] + inc * 2.0).fract();
                    self.phases[2] = (self.phases[2] + inc * 4.0).fract();

                    let body = (TAU * self.phases[0]).sin();
                    let tine = (TAU * self.phases[1]).sin() * 0.28 * (-t * 7.0).exp()
                        + (TAU * self.phases[2]).sin() * 0.12 * vel * (-t * 16.0).exp();
                    let raw = ((body + tine) * 1.15).tanh() * env * vel * 0.38;
                    let trem = 0.85 + 0.15 * (TAU * 3.8 * t).sin();
                    (raw * trem, raw * (1.7 - trem))
                }
                SynthPatch::LoFiKeys => {
                    // Organic dusty felt upright piano: velocity-shaped felt hammer burst,
                    // stretched acoustic string partials, gentle tape wow, and natural decay LPF
                    let env =
                        live_adsr(t, self.released, self.release_sec, 0.005, 0.65, 0.26, 0.42);
                    let wow = 1.0 + 0.0020 * (TAU * 0.54 * t).sin();
                    let inc = (freq * wow) / sr;
                    self.phases[0] = (self.phases[0] + inc).fract();
                    self.phases[1] = (self.phases[1] + inc * 2.0014).fract();
                    self.phases[2] = (self.phases[2] + inc * 3.0038).fract();

                    self.noise_seed = self
                        .noise_seed
                        .wrapping_mul(1_664_525)
                        .wrapping_add(1_013_904_223);
                    let w_noise =
                        ((self.noise_seed >> 9) as f32 / (u32::MAX >> 9) as f32) * 2.0 - 1.0;
                    let felt_burst = w_noise * (-t * 140.0).exp() * 0.09 * vel;
                    let hammer_thump = (TAU * 92.0 * t).sin() * (-t * 75.0).exp() * 0.09;

                    let fund = (TAU * self.phases[0]).sin() * 0.72;
                    let h2 = (TAU * self.phases[1]).sin() * 0.24 * (-t * 4.5).exp();
                    let h3 = (TAU * self.phases[2]).sin() * 0.11 * (-t * 10.5).exp();
                    let raw = fund + h2 + h3 + felt_burst + hammer_thump;
                    let decay_cut =
                        (620.0 + (950.0 + vel * 1650.0) * (-t * 2.4).exp()).clamp(450.0, 3800.0);
                    let (fl, _) = self.voice_filter.process(raw, raw, decay_cut, 0.10, sr);
                    let pan = ((f32::from(self.pitch) - 60.0) / 36.0).clamp(-0.48, 0.48);
                    let l = fl * (0.5 - pan * 0.5) * 1.48 * env * vel * 0.46;
                    let r = fl * (0.5 + pan * 0.5) * 1.48 * env * vel * 0.46;
                    (l, r)
                }
                SynthPatch::FmBell => {
                    // Clean musical pluck/marimba FM
                    let env =
                        live_adsr(t, self.released, self.release_sec, 0.002, 0.38, 0.18, 0.18);
                    let inc = freq / sr;
                    self.phases[0] = (self.phases[0] + inc).fract();
                    self.phases[1] = (self.phases[1] + inc * 2.0).fract();
                    let mod_idx = (1.8 * vel) * (-t * 10.0).exp();
                    let fm = (TAU * self.phases[0] + mod_idx * (TAU * self.phases[1]).sin()).sin();
                    let out = fm * env * vel * 0.36;
                    (out, out)
                }
                SynthPatch::GlassPluck => {
                    // Organic kalimba / plucked acoustic tine: wooden pluck click + warm body
                    // + rapidly decaying overtones through a natural decay-closing filter
                    let env =
                        live_adsr(t, self.released, self.release_sec, 0.002, 0.58, 0.12, 0.42);
                    let inc = freq / sr;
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
                    let (fl, fr) = self.voice_filter.process(
                        raw_l,
                        raw_r,
                        (1800.0 + 3200.0 * (-t * 4.0).exp()).clamp(900.0, 5600.0),
                        0.12,
                        sr,
                    );
                    (fl * env * vel * 0.44, fr * env * vel * 0.44)
                }
                SynthPatch::SubDrone => {
                    // Deep post-apocalyptic cinematic sub + slow breathing fifth harmonic drone
                    let env = live_adsr(t, self.released, self.release_sec, 0.18, 0.40, 0.82, 0.80);
                    let inc_sub = freq / sr;
                    let inc_fifth = (freq * 1.5) / sr;
                    let inc_oct = (freq * 2.0) / sr;
                    self.phases[0] = (self.phases[0] + inc_sub).fract();
                    self.phases[1] = (self.phases[1] + inc_fifth).fract();
                    self.phases[2] = (self.phases[2] + inc_oct).fract();

                    let swell = 0.35 + 0.65 * (0.5 + 0.5 * (TAU * 0.14 * t).sin());
                    let sub = (TAU * self.phases[0]).sin() * 0.78;
                    let fifth = (TAU * self.phases[1]).sin() * 0.18 * swell;
                    let oct = (TAU * self.phases[2]).sin() * 0.14 * swell;
                    let (fl, fr) = self.voice_filter.process(
                        sub + fifth + oct,
                        sub - fifth * 0.6 + oct,
                        320.0 + swell * 420.0,
                        0.15,
                        sr,
                    );
                    (fl * env * vel * 0.56, fr * env * vel * 0.56)
                }
                SynthPatch::Sampler { .. } | SynthPatch::AcousticPluck => (0.0, 0.0),
            },
        }
    }
}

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
        t / attack.max(1e-5)
    } else if t < attack + decay {
        let p = (t - attack) / decay.max(1e-5);
        1.0 - p * (1.0 - sustain)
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

fn render_drum_voice(pitch: u8, t: f32, seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    let noise = ((*seed >> 9) as f32 / (u32::MAX >> 9) as f32) * 2.0 - 1.0;
    match pitch {
        35 | 36 => {
            let env = (-t * 12.0).exp();
            let freq = 46.0 + 145.0 * (-t * 36.0).exp();
            (TAU * freq * t).sin() * env * 0.85
        }
        38..=40 => {
            let env = (-t * 20.0).exp();
            let body = (TAU * 185.0 * t).sin() * 0.32;
            (noise * 0.68 + body) * env * 0.56
        }
        _ => {
            let decay = if pitch == 46 || pitch == 51 {
                10.5
            } else {
                48.0
            };
            noise * (-t * decay).exp() * 0.28
        }
    }
}

struct StereoDelay {
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    write_idx: usize,
    lp_l: f32,
    lp_r: f32,
    smoothed_delay: f32,
}

impl StereoDelay {
    fn new() -> Self {
        Self {
            buf_l: vec![0.0; MAX_DELAY_SAMPLES],
            buf_r: vec![0.0; MAX_DELAY_SAMPLES],
            write_idx: 0,
            lp_l: 0.0,
            lp_r: 0.0,
            smoothed_delay: 14_700.0,
        }
    }

    #[inline]
    fn read_frac(buf: &[f32], write_idx: usize, delay_samples: f32) -> f32 {
        let clamped = delay_samples.clamp(64.0, (MAX_DELAY_SAMPLES - 3) as f32);
        let d_int = clamped.floor() as usize;
        let frac = clamped - clamped.floor();
        let r0 = (write_idx + MAX_DELAY_SAMPLES - d_int) % MAX_DELAY_SAMPLES;
        let r1 = (write_idx + MAX_DELAY_SAMPLES - (d_int + 1)) % MAX_DELAY_SAMPLES;
        buf[r0] + (buf[r1] - buf[r0]) * frac
    }

    #[inline]
    fn process(
        &mut self,
        in_l: f32,
        in_r: f32,
        target_delay_samples: usize,
        feedback: f32,
    ) -> (f32, f32) {
        let target = (target_delay_samples as f32).clamp(64.0, (MAX_DELAY_SAMPLES - 3) as f32);
        self.smoothed_delay += 0.0015 * (target - self.smoothed_delay);

        let raw_l = Self::read_frac(&self.buf_l, self.write_idx, self.smoothed_delay);
        let raw_r = Self::read_frac(&self.buf_r, self.write_idx, self.smoothed_delay * 0.75);

        // Warm tape low-pass damping on feedback repeats
        self.lp_l = flush_denormal(self.lp_l + 0.30 * (raw_l - self.lp_l));
        self.lp_r = flush_denormal(self.lp_r + 0.30 * (raw_r - self.lp_r));

        self.buf_l[self.write_idx] = (in_l + self.lp_r * feedback).clamp(-1.5, 1.5);
        self.buf_r[self.write_idx] = (in_r + self.lp_l * feedback).clamp(-1.5, 1.5);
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

/// Studio-grade Jon Dattorro (1997) Figure-8 Modulated Plate Reverb with subtle octave shimmer.
/// Completely eliminates the metallic ringing of basic Schroeder combs.
struct StereoReverb {
    in_lp: f32,
    in_ap: [AllpassFilter; 4],
    tank_ap_l1: ModAllpass,
    tank_del_l1: TankDelay,
    tank_lp_l: f32,
    tank_ap_l2: AllpassFilter,
    tank_del_l2: TankDelay,
    tank_ap_r1: ModAllpass,
    tank_del_r1: TankDelay,
    tank_lp_r: f32,
    tank_ap_r2: AllpassFilter,
    tank_del_r2: TankDelay,
    tank_out_l: f32,
    tank_out_r: f32,
    lfo_phase: f32,
    shimmer: ShimmerGrain,
    sr: f32,
}

impl StereoReverb {
    fn new(sr: u32) -> Self {
        let scale = sr as f32 / 29_761.0; // Dattorro canonical sample rate
        let s = |n: usize| ((n as f32 * scale) as usize).max(24);
        Self {
            in_lp: 0.0,
            in_ap: [
                AllpassFilter::new(s(142), 0.72),
                AllpassFilter::new(s(107), 0.72),
                AllpassFilter::new(s(379), 0.60),
                AllpassFilter::new(s(277), 0.60),
            ],
            tank_ap_l1: ModAllpass::new(s(672), 0.68),
            tank_del_l1: TankDelay::new(s(4453)),
            tank_lp_l: 0.0,
            tank_ap_l2: AllpassFilter::new(s(1800), 0.50),
            tank_del_l2: TankDelay::new(s(3720)),
            tank_ap_r1: ModAllpass::new(s(908), 0.68),
            tank_del_r1: TankDelay::new(s(4217)),
            tank_lp_r: 0.0,
            tank_ap_r2: AllpassFilter::new(s(2656), 0.50),
            tank_del_r2: TankDelay::new(s(3163)),
            tank_out_l: 0.0,
            tank_out_r: 0.0,
            lfo_phase: 0.0,
            shimmer: ShimmerGrain::default(),
            sr: sr.max(8_000) as f32,
        }
    }

    #[inline]
    fn process(&mut self, in_l: f32, in_r: f32, decay: f32) -> (f32, f32) {
        let fb = decay.clamp(0.25, 0.88);
        let mono_in = (in_l + in_r) * 0.5;
        // Subtle celestial octave shimmer fed softly into the plate
        let shim = self
            .shimmer
            .process((self.tank_out_l + self.tank_out_r) * 0.5);
        let excited = mono_in + shim * (fb * 0.14);

        // Input bandwidth LP + 4 series input diffusers
        self.in_lp = flush_denormal(self.in_lp + 0.68 * (excited - self.in_lp));
        let mut diff = self.in_lp;
        for ap in &mut self.in_ap {
            diff = ap.process(diff);
        }

        // Slow quadrature LFO modulates tank allpasses (±7 samples) for lush chorus-plate shimmer
        self.lfo_phase = (self.lfo_phase + 0.55 / self.sr).fract();
        let mod_l = 7.0 * (TAU * self.lfo_phase).sin();
        let mod_r = 7.0 * (TAU * self.lfo_phase + FRAC_PI_2).sin();

        // Left half of figure-8 tank (receives feedback from right half)
        let l_in = diff + self.tank_out_r * fb;
        let l1 = self.tank_ap_l1.process(l_in, mod_l);
        let l2 = self.tank_del_l1.write_and_read(l1);
        self.tank_lp_l = flush_denormal(self.tank_lp_l + 0.58 * (l2 - self.tank_lp_l));
        let l3 = self.tank_ap_l2.process(self.tank_lp_l * fb);
        self.tank_out_l = self.tank_del_l2.write_and_read(l3);

        // Right half of figure-8 tank (receives feedback from left half)
        let r_in = diff + self.tank_out_l * fb;
        let r1 = self.tank_ap_r1.process(r_in, mod_r);
        let r2 = self.tank_del_r1.write_and_read(r1);
        self.tank_lp_r = flush_denormal(self.tank_lp_r + 0.58 * (r2 - self.tank_lp_r));
        let r3 = self.tank_ap_r2.process(self.tank_lp_r * fb);
        self.tank_out_r = self.tank_del_r2.write_and_read(r3);

        // Decorrelated multi-tap stereo plate output
        let out_l = 0.34
            * (self.tank_del_r1.tap(394) + self.tank_del_r1.tap(2100) - self.tank_del_r2.tap(1490)
                + self.tank_del_l1.tap(1990)
                - self.tank_del_l2.tap(880));
        let out_r = 0.34
            * (self.tank_del_l1.tap(520) + self.tank_del_l1.tap(2450) - self.tank_del_l2.tap(1620)
                + self.tank_del_r1.tap(1810)
                - self.tank_del_r2.tap(940));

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
    delay_len: f32,
    lp_prev: f32,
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
            delay_len: 120.0,
            lp_prev: 0.0,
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
        vel: f32,
        start_delay_sec: f32,
        sr: f32,
        seed: &mut u32,
    ) {
        let freq = midi_to_hz(pitch).clamp(55.0, 2400.0);
        let len = (sr / freq).clamp(18.0, 1020.0);
        let n_fill = (len.ceil() as usize).min(1023);
        self.buf.fill(0.0);

        // Exciting burst: warm low-passed pink-ish noise with pick-position comb notch
        let pick_offset =
            ((n_fill as f32 * 0.28) as usize).clamp(2, n_fill.saturating_sub(1).max(2));
        let mut lp = 0.0f32;
        let mut raw_burst = [0.0f32; 1024];
        for s in raw_burst.iter_mut().take(n_fill) {
            *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let w = ((*seed >> 9) as f32 / (u32::MAX >> 9) as f32) * 2.0 - 1.0;
            lp += (0.28 + vel * 0.38) * (w - lp);
            *s = lp;
        }
        // Apply pick-position comb filter & remove DC offset
        let mut sum = 0.0f32;
        for i in 0..n_fill {
            let combed = if i >= pick_offset {
                raw_burst[i] - raw_burst[i - pick_offset] * 0.65
            } else {
                raw_burst[i]
            };
            self.buf[i] = combed * vel * 0.68;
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
        self.delay_len = len;
        self.lp_prev = 0.0;
        // Natural acoustic string decay: lower strings sustain longer than treble strings
        self.decay = (0.9986 - (freq / 2400.0) * 0.0038).clamp(0.992, 0.9988);
        let pan = ((f32::from(pitch) - 60.0) / 34.0).clamp(-0.55, 0.55);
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

        // Fractional linear interpolation read from waveguide
        let d_int = self.delay_len.floor() as usize;
        let frac = self.delay_len - self.delay_len.floor();
        let r0 = (self.write_idx + 1024 - d_int) & 1023;
        let r1 = (self.write_idx + 1024 - (d_int + 1)) & 1023;
        let sample = self.buf[r0] + (self.buf[r1] - self.buf[r0]) * frac;

        // Warm wooden-bridge averaging damping filter
        let filtered = flush_denormal(0.55 * sample + 0.45 * self.lp_prev);
        self.lp_prev = sample;
        let fb = filtered * self.decay;

        self.buf[self.write_idx] = fb.clamp(-1.5, 1.5);
        self.write_idx = (self.write_idx + 1) & 1023;

        self.energy = self.energy * 0.9995 + sample.abs() * 0.0005;
        if self.age_sec > 3.6 || (self.age_sec > 0.35 && self.energy < 0.0008) {
            self.active = false;
        }
        (sample * self.pan_l, sample * self.pan_r)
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

/// Zero-allocation analog tape wear DSP: subtle musical wow/flutter + warm gentle tape sheen.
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
        if wear <= 0.005 {
            self.idx = (self.idx + 1) & 255;
            return (in_l, in_r);
        }
        let w = wear.clamp(0.0, 1.0);
        self.wow_phase = (self.wow_phase + 0.42 / sr).fract();
        self.flutter_phase = (self.flutter_phase + 4.3 / sr).fract();

        // Musical analog tape wow & subtle flutter (never seasick or aliased)
        let mod_samples = 16.0
            + w * (4.5 * (TAU * self.wow_phase).sin() + 0.85 * (TAU * self.flutter_phase).sin());
        let d_int = (mod_samples.floor() as usize).clamp(1, 250);
        let frac = mod_samples - mod_samples.floor();
        let r0 = (self.idx + 256 - d_int) & 255;
        let r1 = (self.idx + 256 - (d_int + 1)) & 255;
        self.idx = (self.idx + 1) & 255;

        let warble_l = self.buf_l[r0] + (self.buf_l[r1] - self.buf_l[r0]) * frac;
        let warble_r = self.buf_r[r0] + (self.buf_r[r1] - self.buf_r[r0]) * frac;

        // Gentle analog tape high-frequency warmth rolloff
        let alpha = (0.78 - w * 0.45).clamp(0.25, 0.90);
        self.hf_l = flush_denormal(self.hf_l + alpha * (warble_l - self.hf_l));
        self.hf_r = flush_denormal(self.hf_r + alpha * (warble_r - self.hf_r));

        // Subtle warm tape saturation (only noticeable when wear is cranked)
        let drive = 1.0 + w * 0.42;
        let sat_l = (self.hf_l * drive).tanh() / drive.sqrt();
        let sat_r = (self.hf_r * drive).tanh() / drive.sqrt();
        let out_l = in_l * (1.0 - w) + sat_l * w;
        let out_r = in_r * (1.0 - w) + sat_r * w;
        (out_l, out_r)
    }
}

/// Zero-allocation post-apocalyptic FM radio static & soft analog dust generator.
/// Uses band-passed warm FM air and softly decaying micro-crackles (never harsh single-sample spikes).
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
    fn process(&mut self, amount: f32) -> (f32, f32) {
        if amount <= 0.002 {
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

        let gain = a * a * 0.11 + a * 0.018;
        (hiss_l * gain + crackle, hiss_r * gain + crackle * 0.72)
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
    target_bpm: f32,
    target_cutoff: f32,
    target_resonance: f32,
    target_static: f32,
    target_tape_wear: f32,
    target_delay_mix: f32,
    target_reverb_mix: f32,
    morph_bars_remaining: u8,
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
            frequency_mhz: 95.1,
            station_name: "BUNKER 04 TECHNO".to_string(),
            signal_strength: 1.0,
            dj_log: "NF-01 solar receiver online. Locked onto 95.1 MHz BUNKER 04 TECHNO."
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
            evolution_seed: 0x4E46_3031,
            target_bpm: 134.0,
            target_cutoff: default_fx.filter_cutoff,
            target_resonance: default_fx.filter_resonance,
            target_static: 0.0,
            target_tape_wear: 0.14,
            target_delay_mix: default_fx.delay_mix,
            target_reverb_mix: default_fx.reverb_mix,
            morph_bars_remaining: 0,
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
            dc_blocker: DcBlocker::default(),
            sidechain_env: 0.0,
            macro_lfo_phase: 0.0,
            voice_seed: 0xA1B2_C3D4,
            pending_triggers: Vec::with_capacity(32),
        }
    }

    fn alloc_track_uid(&mut self) -> u64 {
        let uid = self.next_track_uid;
        self.next_track_uid = self.next_track_uid.wrapping_add(1).max(1);
        uid
    }

    pub fn samples_per_step(&self) -> f64 {
        let seconds_per_bar = (60.0 / f64::from(self.bpm.clamp(40.0, 240.0))) * 4.0;
        let seconds_per_step = seconds_per_bar / f64::from(self.steps_per_bar.max(4));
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
        self.swing = genre.default_swing();
        self.bars = pattern.bars.clamp(1, 16);
        self.steps_per_bar = pattern.steps_per_bar.clamp(4, 32);
        self.tracks.clear();
        self.voices.clear();
        for ks in &mut self.karplus_pool {
            ks.active = false;
        }
        self.sidechain_env = 0.0;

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
            // Heavily sample-based acoustic & vintage instruments for natural, non-synthetic lo-fi/ambient tone
            let patch = match genre {
                LiveGenre::LofiHiphop => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => SynthPatch::SubDrone,
                    Instrument::Chords => sampler_or("fm-rhodes", 60, SynthPatch::LoFiKeys),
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
                LiveGenre::Jazz => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => SynthPatch::SubDrone,
                    Instrument::Chords | Instrument::Pad => {
                        sampler_or("upright-piano", 69, SynthPatch::LoFiKeys)
                    }
                    Instrument::Lead | Instrument::Arp => {
                        sampler_or("tenor-sax", 60, SynthPatch::ElectricPiano)
                    }
                },
                LiveGenre::Classical => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => sampler_or("pipe-organ-pad", 48, SynthPatch::SubDrone),
                    Instrument::Pad => sampler_or("wine-glasses", 63, SynthPatch::TapePad),
                    Instrument::Arp => sampler_or("concert-harp", 69, SynthPatch::AcousticPluck),
                    Instrument::Lead | Instrument::Chords => {
                        sampler_or("upright-piano", 69, SynthPatch::LoFiKeys)
                    }
                },
                LiveGenre::DubTechno => match t.instrument {
                    Instrument::Drums => SynthPatch::Drums,
                    Instrument::Bass => SynthPatch::SubDrone,
                    Instrument::Pad => sampler_or("pipe-organ-pad", 48, SynthPatch::TapePad),
                    _ => sampler_or("fm-rhodes", 60, SynthPatch::LoFiKeys),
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
            if t.instrument != Instrument::Drums && t.instrument != Instrument::Bass {
                track.pan = if idx.is_multiple_of(2) { -0.22 } else { 0.22 };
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
                vel,
                start_delay_sec,
                sr,
                &mut self.voice_seed,
            );
            return;
        }

        let kind = match &track.patch {
            SynthPatch::Drums => {
                if let Some(sample_name) = track.drum_kit.get(&pitch)
                    && let Some(data) = self.sample_bank.get(sample_name)
                {
                    VoiceKind::Sample {
                        rate_ratio: f64::from(data.sample_rate) / f64::from(sr),
                        data,
                        pos: 0.0,
                        attack_sec: 0.0,
                        release_dur: 0.12,
                        warm_lp_hz: 18_000.0,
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
                    } else {
                        1.0
                    };
                    // Shape attack, release & warm tape LPF by acoustic instrument family
                    // Crisp, tight release prevents note smear and keeps grooves punchy
                    let s_low = sample_name.to_lowercase();
                    let (attack_sec, release_dur, warm_lp_hz) = if s_low.contains("wine-glasses")
                        || s_low.contains("pipe-organ")
                        || s_low.contains("choir")
                    {
                        (0.18, 0.65, 3_200.0)
                    } else if s_low.contains("tenor-sax") {
                        (0.04, 0.32, 4_200.0)
                    } else if s_low.contains("upright-piano") || s_low.contains("fm-rhodes") {
                        (0.004, 0.38, 4_400.0)
                    } else if s_low.contains("harp") || s_low.contains("kalimba") {
                        (0.002, 0.42, 6_200.0)
                    } else {
                        (0.004, 0.28, 7_500.0)
                    };
                    VoiceKind::Sample {
                        rate_ratio: (f64::from(data.sample_rate) / f64::from(sr)) * pitch_ratio,
                        data,
                        pos: 0.0,
                        attack_sec,
                        release_dur,
                        warm_lp_hz,
                    }
                } else {
                    VoiceKind::Synth(SynthPatch::LoFiKeys)
                }
            }
            other => VoiceKind::Synth(other.clone()),
        };

        // Monophonic re-trigger cleanup for AcidBass so bass notes stay punchy & clean
        if matches!(track.patch, SynthPatch::AcidBass) {
            for v in &mut self.voices {
                if v.track_idx == idx && !v.released {
                    v.released = true;
                }
            }
        }

        // Smooth voice stealing: prefer already-released oldest voice
        if self.voices.len() >= MAX_VOICES {
            if let Some(rel_idx) = self.voices.iter().position(|v| v.released) {
                self.voices.remove(rel_idx);
            } else {
                self.voices.remove(0);
            }
        }
        let track_uid = track.uid;
        let is_organic_synth = matches!(
            track.patch,
            SynthPatch::LoFiKeys
                | SynthPatch::TapePad
                | SynthPatch::WarmPad
                | SynthPatch::ElectricPiano
                | SynthPatch::GlassPluck
        );
        self.voice_seed = self
            .voice_seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        let detune_ratio = if is_organic_synth {
            // Subtle ±3 cents analog pitch warmth per voice
            let r = ((self.voice_seed >> 9) as f32 / (u32::MAX >> 9) as f32) * 2.0 - 1.0;
            1.0 + r * 0.0017
        } else {
            1.0
        };
        self.voices.push(Voice {
            track_idx: idx,
            track_uid,
            pitch: pitch.min(127),
            velocity: vel,
            kind,
            phases: [0.0; 5],
            voice_filter: StereoSvf::default(),
            age_sec: 0.0,
            start_delay_sec: start_delay_sec.clamp(0.0, 0.045),
            detune_ratio,
            gate_sec,
            released: false,
            release_sec: 0.0,
            noise_seed: self.voice_seed,
        });
    }

    pub fn trigger_note_off(&mut self, track_id: &str, pitch: u8) {
        let Some(idx) = self.find_track_index(track_id) else {
            return;
        };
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

        let sec_per_step = (60.0 / self.bpm.clamp(40.0, 240.0)) * 4.0 / f32::from(spb);
        self.pending_triggers.clear();

        for (idx, track) in self.tracks.iter().enumerate() {
            let Some(clip_id) = &track.active_clip else {
                continue;
            };
            let Some(clip) = track.clips.get(clip_id) else {
                continue;
            };
            let is_oneshot_drums = matches!(track.patch, SynthPatch::Drums);
            let is_chord_strum = matches!(
                track.patch,
                SynthPatch::LoFiKeys
                    | SynthPatch::ElectricPiano
                    | SynthPatch::TapePad
                    | SynthPatch::WarmPad
            );
            let clip_len = clip.total_steps().max(1);
            let local_step = step % clip_len;
            let mut chord_voice_n = 0u32;
            let is_probabilistic_layer = self.endless_mode
                && matches!(
                    track.role,
                    TrackRole::Lead | TrackRole::Arp | TrackRole::DubStab | TrackRole::Drums
                );
            for note in &clip.notes {
                if note.step == local_step {
                    // Per-note trigger probability in endless mode: non-anchor offbeat notes
                    // occasionally rest so phrases breathe organically instead of looping mechanically
                    if is_probabilistic_layer {
                        let step_in_bar = local_step % 16;
                        let is_anchor = step_in_bar == 0
                            || (is_oneshot_drums
                                && (note.pitch == 36 || note.pitch == 38 || note.pitch == 39));
                        if !is_anchor {
                            self.voice_seed = self
                                .voice_seed
                                .wrapping_mul(1_664_525)
                                .wrapping_add(1_013_904_223);
                            let roll = (self.voice_seed >> 16) % 100;
                            let keep_pct = (62.0 + self.energy * 30.0) as u32;
                            if roll >= keep_pct {
                                continue;
                            }
                        }
                    }
                    let gate = if is_oneshot_drums {
                        None
                    } else {
                        Some(f32::from(note.duration_steps.max(1)) * sec_per_step * 0.90)
                    };
                    // Organic micro-timing: gentle 14ms guitar/piano strum across chord tones,
                    // subtle ±5ms human pocket jitter on offbeat percussion & melodies
                    let micro_delay = if is_chord_strum {
                        let d = (chord_voice_n as f32 * 0.011).min(0.040);
                        chord_voice_n += 1;
                        d
                    } else if is_oneshot_drums && note.pitch != 36 {
                        (((u32::from(step) * 31 + u32::from(note.pitch) * 17) % 9) as f32) * 0.0008
                    } else if !is_oneshot_drums {
                        (((u32::from(step) * 19 + u32::from(note.pitch) * 13) % 7) as f32) * 0.0012
                    } else {
                        0.0
                    };
                    self.pending_triggers
                        .push((idx, note.pitch, note.velocity, gate, micro_delay));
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

        // Smoothly glide parameters toward DJ targets over transition_bars
        if self.morph_bars_remaining > 0 {
            let alpha = 1.0 / f32::from(self.morph_bars_remaining);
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
            self.morph_bars_remaining -= 1;
        }

        // Endless never-repeating procedural clip evolution
        if self.endless_mode {
            let genre = self.current_genre;
            let key = self.key.clone();
            let bar_idx = self.bar_counter;
            let energy = self.energy;
            let mutation_rate = self.mutation_rate;
            let seed = self.evolution_seed;

            for (idx, track) in self.tracks.iter_mut().enumerate() {
                let Some(active_id) = track.active_clip.clone() else {
                    continue;
                };
                // Brian Eno polymetric loop lengths: coprime bar counts (3, 4, 5, 7) drift in and
                // out of phase. Only evolve each track when its OWN loop finishes so 4-bar chord
                // progressions and 3/5/7-bar motifs actually complete before mutating!
                let poly_bars = match track.role {
                    TrackRole::Lead | TrackRole::Arp => 3,
                    TrackRole::Pad => 5,
                    TrackRole::DubStab => 7,
                    _ => self.bars.clamp(2, 4),
                };
                if bar_idx == 1 || bar_idx.is_multiple_of(u64::from(poly_bars)) {
                    let mut evolved = evolve_track_clip(
                        genre,
                        track.role,
                        &key,
                        bar_idx,
                        poly_bars,
                        energy,
                        mutation_rate,
                        seed.wrapping_add((idx as u64 + 1) * 131),
                    );
                    evolved.id = active_id.clone();
                    track.clips.insert(active_id, evolved);
                }
            }

            // Every 8 bars on organic/chill stations, gently rotate the accent voice's real CC0
            // acoustic timbre so the endless broadcast evolves naturally across instruments.
            if bar_idx > 0
                && bar_idx.is_multiple_of(8)
                && matches!(
                    genre,
                    LiveGenre::Ambient
                        | LiveGenre::LofiHiphop
                        | LiveGenre::Jazz
                        | LiveGenre::Classical
                        | LiveGenre::DubTechno
                )
            {
                const ACOUSTIC_ROTATION: &[&str] = &[
                    "kenya-kalimba",
                    "marimba",
                    "baroque-flute",
                    "hand-chimes",
                    "concert-harp",
                    "glockenspiel",
                    "upright-piano",
                    "fm-rhodes",
                ];
                let pick = ACOUSTIC_ROTATION
                    [((bar_idx / 8).wrapping_add(seed) as usize) % ACOUSTIC_ROTATION.len()];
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
        let samples_per_step = self.samples_per_step();
        let spb = u16::from(self.steps_per_bar.max(4));
        let total_steps = u16::from(self.bars.max(1)) * spb;
        let any_solo = self.tracks.iter().any(|t| t.solo);
        let track_count = self.tracks.len().min(MAX_TRACKS_LIVE);
        let delay_samples = ((60.0 / self.bpm.clamp(40.0, 240.0))
            * self.master_fx.delay_division.beat_multiplier()
            * sr) as usize;
        let sc_decay = (-1.0 / (0.14 * sr)).exp();

        for frame in 0..frames {
            if self.playing {
                if self.just_started {
                    self.just_started = false;
                    self.trigger_step(self.current_step);
                }
                self.step_accum_samples += 1.0;
                let swing_mult = if self.current_step.is_multiple_of(2) {
                    1.0 + f64::from(self.swing.clamp(0.0, 0.45)) * 0.5
                } else {
                    1.0 - f64::from(self.swing.clamp(0.0, 0.45)) * 0.5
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

            // Brian Eno / Generative.fm asynchronous floating note cloud (completely off the 16th grid!)
            if self.playing && self.endless_mode {
                let ambient_friendly = matches!(
                    self.current_genre,
                    LiveGenre::Ambient
                        | LiveGenre::LofiHiphop
                        | LiveGenre::DubTechno
                        | LiveGenre::Classical
                        | LiveGenre::Jazz
                ) || matches!(
                    super::generator::section_for_bar(self.bar_counter, self.evolution_seed),
                    super::generator::SectionPhase::Drift
                        | super::generator::SectionPhase::Breakdown
                );
                if ambient_friendly
                    && self.overlay_density > 0.20
                    && let Some((voice_i, rand_v)) = self
                        .async_cloud
                        .tick(1.0 / sr, 0.50 + self.overlay_density * 0.90)
                {
                    let (root, scale) = super::generator::parse_key(&self.key);
                    // Pentatonic-biased degrees (0, 2, 3, 4, 6) so floating notes ALWAYS blend harmoniously
                    const CLOUD_DEGS: [usize; 5] = [0, 2, 3, 4, 6];
                    let deg = CLOUD_DEGS[(rand_v as usize) % CLOUD_DEGS.len()];
                    let oct_shift = if voice_i == 2 { 2 } else { 1 };
                    let pitch =
                        (i16::from(root) + oct_shift * 12 + i16::from(scale[deg % scale.len()]))
                            .clamp(48, 84) as u8;
                    let vel = 0.28 + (((rand_v >> 8) & 0xFF) as f32 / 255.0) * 0.24;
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
                        vel,
                        0.0,
                        sr,
                        &mut self.voice_seed,
                    );
                }
            }

            // Fixed stack array: ZERO heap allocation per audio sample!
            let mut track_mix = [(0.0f32, 0.0f32); MAX_TRACKS_LIVE];
            for voice in &mut self.voices {
                let (vl, vr) = voice.render_sample(sr);
                if voice.track_idx < track_count {
                    track_mix[voice.track_idx].0 += vl;
                    track_mix[voice.track_idx].1 += vr;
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
            let mut master_l = cloud_l * cloud_gain;
            let mut master_r = cloud_r * cloud_gain;
            let mut delay_in_l = cloud_l * (cloud_gain * 0.60);
            let mut delay_in_r = cloud_r * (cloud_gain * 0.60);
            let mut rev_in_l = cloud_l * (cloud_gain * 1.45);
            let mut rev_in_r = cloud_r * (cloud_gain * 1.45);

            for (idx, track) in self.tracks.iter_mut().take(track_count).enumerate() {
                let audible = if any_solo { track.solo } else { !track.mute };
                let (mut sl, mut sr_s) = track_mix[idx];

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

                if !audible {
                    continue;
                }

                // 5. Smooth autonomous overlay crossfade + sidechain ducking & constant-power pan
                track.auto_layer_gain +=
                    0.00018 * (track.auto_layer_target - track.auto_layer_gain);
                let duck = 1.0 - (self.sidechain_env * track.sidechain_amount).clamp(0.0, 0.70);
                let pan_angle = (track.pan.clamp(-1.0, 1.0) + 1.0) * 0.5 * FRAC_PI_2;
                let gain_l = pan_angle.cos() * track.volume * duck * track.auto_layer_gain;
                let gain_r = pan_angle.sin() * track.volume * duck * track.auto_layer_gain;
                let tl = ch_l * gain_l;
                let tr = ch_r * gain_r;

                master_l += tl;
                master_r += tr;
                delay_in_l += tl * track.delay_send;
                delay_in_r += tr * track.delay_send;
                rev_in_l += tl * track.reverb_send;
                rev_in_r += tr * track.reverb_send;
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

            // Tape Wear: musical analog wow/flutter + gentle warm tape sheen
            let (tape_l, tape_r) = self.tape_dsp.process(mix_l, mix_r, self.sm_tape_wear, sr);
            mix_l = tape_l;
            mix_r = tape_r;

            // Radio Static & Soft Dust (kept outside filter as authentic FM carrier hiss when detuned)
            let detune_boost = (0.70 - self.signal_strength).max(0.0) * 1.15;
            let target_static =
                ((self.radio_static + detune_boost).clamp(0.0, 1.0)) * self.sm_play_gate;
            self.sm_static += SM * (target_static - self.sm_static);
            let (st_l, st_r) = self.static_dsp.process(self.sm_static);

            let target_atten = (0.35 + 0.65 * self.signal_strength).clamp(0.35, 1.0);
            self.sm_signal_atten += SM * (target_atten - self.sm_signal_atten);
            mix_l = mix_l * self.sm_signal_atten + st_l;
            mix_r = mix_r * self.sm_signal_atten + st_r;

            let (dc_l, dc_r) = self.dc_blocker.process(mix_l, mix_r);
            let drive = self.master_fx.drive.clamp(0.0, 1.0);
            let master_gain = (0.82 + drive * 0.95) * self.sm_volume;
            let out_l = soft_limit(dc_l * master_gain);
            let out_r = soft_limit(dc_r * master_gain);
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
    _stream: Option<cpal::Stream>,
    audio_active: bool,
}

impl LiveEngine {
    pub fn start(enable_audio: bool) -> Self {
        if !enable_audio {
            return Self {
                state: Arc::new(Mutex::new(SessionState::new(SAMPLE_RATE))),
                _stream: None,
                audio_active: false,
            };
        }

        match start_cpal_stream() {
            Ok((state, stream)) => Self {
                state,
                _stream: Some(stream),
                audio_active: true,
            },
            Err(err) => {
                eprintln!("[live-engine] Audio output unavailable ({err}); running headless.");
                Self {
                    state: Arc::new(Mutex::new(SessionState::new(SAMPLE_RATE))),
                    _stream: None,
                    audio_active: false,
                }
            }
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

    pub fn load_sample(&self, name: &str, path: &Path, root_pitch: u8) -> Result<SampleInfo> {
        let mut guard = self
            .state
            .lock()
            .map_err(|_| anyhow!("session state mutex poisoned"))?;
        guard.sample_bank.load_wav(name, path, root_pitch)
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
            95.1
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
                .wrapping_add(11);
            let pattern = generate_genre_session(genre, st_info.default_key, seed);
            guard.load_pattern(&pattern, was_playing);
            // Restore exact dial reading & signal strength (load_pattern snaps to station center)
            guard.frequency_mhz = clamped_mhz;
            guard.station_name = station_name.to_string();
            guard.signal_strength = signal_strength;
            guard.dj_log = format!(
                "Tuned to {clamped_mhz:.1} MHz · {station_name} ({}, {} BPM).",
                genre.display_name(),
                pattern.bpm
            );
        }

        Ok(guard.radio_snapshot())
    }

    /// Apply a validated/clamped Autonomous Radio `DjDirective`, smoothly morphing BPM, filter,
    /// static, tape wear, delay, and reverb over `transition_bars`.
    pub fn apply_dj_directive(&self, directive: &DjDirective) -> Result<RadioSnapshot> {
        let safe = directive.clone().clamped();
        let new_genre = LiveGenre::parse(&safe.genre);
        let (_, _, signal_strength) = station_for_frequency(safe.frequency_mhz);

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
        guard.frequency_mhz = safe.frequency_mhz;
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
        } else {
            guard.morph_bars_remaining = safe.transition_bars;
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
        for (idx, track) in guard.tracks.iter_mut().enumerate() {
            if let Some(active_id) = track.active_clip.clone() {
                let mut evolved = evolve_track_clip(
                    genre,
                    track.role,
                    &key,
                    bar_idx,
                    default_bars,
                    energy,
                    mutation_rate,
                    seed.wrapping_add((idx as u64 + 1) * 131),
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

    // Prefer a rock-solid 1024-frame buffer (~21.3ms at 48kHz — zero underruns on PipeWire/ALSA),
    // falling back cleanly to device default if fixed size is unsupported.
    let base_config: cpal::StreamConfig = default_cfg.clone().into();
    let mut low_lat_config = base_config.clone();
    low_lat_config.buffer_size = cpal::BufferSize::Fixed(1024);

    let stream = build_stream_with_config(
        &device,
        default_cfg.sample_format(),
        &low_lat_config,
        channels,
        Arc::clone(&state),
    )
    .or_else(|_| {
        build_stream_with_config(
            &device,
            default_cfg.sample_format(),
            &base_config,
            channels,
            Arc::clone(&state),
        )
    })?;

    stream
        .play()
        .context("failed to start audio output stream")?;
    Ok((state, stream))
}

fn build_stream_with_config(
    device: &cpal::Device,
    sample_format: cpal::SampleFormat,
    config: &cpal::StreamConfig,
    channels: usize,
    state_cb: Arc<Mutex<SessionState>>,
) -> Result<cpal::Stream> {
    let err_fn = |err| eprintln!("[cpal-audio] stream error: {err}");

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
        let r1 = engine.tune_frequency(90.9).expect("tune lo-fi");
        assert_eq!(r1.current_genre, LiveGenre::LofiHiphop);
        assert_eq!(r1.station_name, "SPREE RAIN LO-FI");
        assert!(r1.signal_strength > 0.95);

        let directive = DjDirective {
            station_name: "ACID FALLOUT".to_string(),
            dj_log: "Geiger counter ticking in 303 time.".to_string(),
            genre: "acid-house".to_string(),
            frequency_mhz: 96.5,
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
            let (l, r) = static_dsp.process(0.5);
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
        ks.pluck(0, 1, 60, 0.85, 0.0, 44_100.0, &mut seed);
        let mut peak = 0.0f32;
        for _ in 0..8_192 {
            let (kl, kr) = ks.render_sample(44_100.0);
            let (rl, rr) = rev.process(kl, kr, 0.78);
            assert!(kl.is_finite() && kr.is_finite() && rl.is_finite() && rr.is_finite());
            peak = peak.max(kl.abs()).max(kr.abs()).max(rl.abs()).max(rr.abs());
        }
        assert!(peak > 0.05 && peak <= 1.5, "unexpected peak={peak}");
    }
}
