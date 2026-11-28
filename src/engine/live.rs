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

use super::generator::{LiveGenre, TrackRole, generate_role_clip};
use super::sampler::{SampleBank, SampleData, SampleInfo};
use super::synth::{SAMPLE_RATE, midi_to_hz};
use crate::schema::{Instrument, MusicPattern, NoteEvent, Track};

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
    ElectricPiano,
    FmBell,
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
            SynthPatch::AcidBass => Instrument::Bass,
            SynthPatch::ElectricPiano => Instrument::Chords,
            SynthPatch::WarmPad => Instrument::Pad,
            SynthPatch::SuperSaw | SynthPatch::FmBell => Instrument::Lead,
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
            volume: 1.0,
            drive: 0.08,
            filter_mode: FilterMode::LowPass,
            filter_cutoff: 18_000.0,
            filter_resonance: 0.10,
            delay_mix: 0.42,
            delay_feedback: 0.34,
            delay_division: DelayDivision::DottedEighth,
            reverb_mix: 0.34,
            reverb_decay: 0.77,
        }
    }
}

#[derive(Debug, Clone, Default)]
struct StereoSvf {
    low_l: f32,
    band_l: f32,
    low_r: f32,
    band_r: f32,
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
        let clamped_hz = cutoff_hz.clamp(50.0, (sr * 0.40).min(16_500.0));
        let f = (2.0 * (PI * clamped_hz / sr).sin()).clamp(0.001, 1.35);
        let q = (1.0 - resonance.clamp(0.0, 0.90)).max(0.10);

        self.low_l += f * self.band_l;
        let high_l = in_l - self.low_l - q * self.band_l;
        self.band_l += f * high_l;
        self.low_l = self.low_l.clamp(-3.5, 3.5);
        self.band_l = self.band_l.clamp(-3.5, 3.5);

        self.low_r += f * self.band_r;
        let high_r = in_r - self.low_r - q * self.band_r;
        self.band_r += f * high_r;
        self.low_r = self.low_r.clamp(-3.5, 3.5);
        self.band_r = self.band_r.clamp(-3.5, 3.5);

        match mode {
            FilterMode::LowPass => (self.low_l, self.low_r),
            FilterMode::HighPass => (high_l.clamp(-3.5, 3.5), high_r.clamp(-3.5, 3.5)),
            FilterMode::BandPass => (self.band_l, self.band_r),
            FilterMode::Notch => (
                (high_l + self.low_l).clamp(-3.5, 3.5),
                (high_r + self.low_r).clamp(-3.5, 3.5),
            ),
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

/// Zero-allocation stereo chorus line (512-sample ring buffer per track).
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
        self.lfo_phase = (self.lfo_phase + 0.85 / sr).fract();
        let mod_l = 160.0 + 90.0 * (TAU * self.lfo_phase).sin();
        let mod_r = 160.0 + 90.0 * (TAU * self.lfo_phase + FRAC_PI_2).sin();
        let rd_l = (self.idx + 512 - mod_l as usize) & 511;
        let rd_r = (self.idx + 512 - mod_r as usize) & 511;
        self.idx = (self.idx + 1) & 511;

        let wet_l = self.buf_l[rd_l];
        let wet_r = self.buf_r[rd_r];
        let dry = 1.0 - mix * 0.4;
        (
            in_l * dry + wet_l * mix * 0.65,
            in_r * dry + wet_r * mix * 0.65,
        )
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
    pub drum_kit: HashMap<u8, String>,
    pub clips: HashMap<String, Clip>,
    pub active_clip: Option<String>,
    pub queued_clip: Option<Option<String>>,
    filter: StereoSvf,
    chorus_dsp: TrackChorus,
    lfo_phase: f32,
    crush_counter: u32,
    crush_hold: (f32, f32),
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
            if s.contains("lofi") || s.contains("lo-fi") || s.contains("jazz") {
                drum_kit.insert(35, "kick-lofi".to_string());
                drum_kit.insert(36, "kick-lofi".to_string());
                drum_kit.insert(37, "rimshot".to_string());
                drum_kit.insert(38, "snare-lofi".to_string());
                drum_kit.insert(39, "clap-808".to_string());
                drum_kit.insert(40, "snare-lofi".to_string());
                drum_kit.insert(42, "hat-lofi".to_string());
                drum_kit.insert(44, "hat-lofi".to_string());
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
                drum_kit.insert(44, "hat-closed".to_string());
                drum_kit.insert(46, "hat-open".to_string());
                drum_kit.insert(51, "ride-909".to_string());
            } else if s.contains("dnb")
                || s.contains("drum")
                || s.contains("dubstep")
                || s.contains("trap")
            {
                drum_kit.insert(35, "kick-808".to_string());
                drum_kit.insert(36, "kick-808".to_string());
                drum_kit.insert(37, "rimshot".to_string());
                drum_kit.insert(38, "snare-909".to_string());
                drum_kit.insert(39, "clap-808".to_string());
                drum_kit.insert(42, "hat-closed".to_string());
                drum_kit.insert(46, "hat-open".to_string());
                drum_kit.insert(51, "ride-909".to_string());
            } else {
                // Classic Berlin Techno / Acid / House TR-909 kit
                drum_kit.insert(35, "kick-909".to_string());
                drum_kit.insert(36, "kick-909-punch".to_string());
                drum_kit.insert(37, "rimshot".to_string());
                drum_kit.insert(38, "snare-909".to_string());
                drum_kit.insert(39, "clap-909".to_string());
                drum_kit.insert(40, "snare-909".to_string());
                drum_kit.insert(42, "hat-closed".to_string());
                drum_kit.insert(44, "hat-closed".to_string());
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
            SynthPatch::Drums => (0.95, 16_500.0, 0.08, 0.04, 0.14, 0.0),
            SynthPatch::AcidBass => (0.82, 2_200.0, 0.35, 0.06, 0.05, 0.38 * sc_mult),
            SynthPatch::SuperSaw => (0.64, 4_200.0, 0.22, 0.28, 0.30, 0.25 * sc_mult),
            SynthPatch::WarmPad => (0.58, 2_400.0, 0.14, 0.24, 0.48, 0.42 * sc_mult),
            SynthPatch::ElectricPiano => (0.72, 6_500.0, 0.10, 0.20, 0.34, 0.20 * sc_mult),
            SynthPatch::FmBell => (0.68, 7_500.0, 0.12, 0.32, 0.36, 0.15 * sc_mult),
            SynthPatch::Sampler { .. } => (0.80, 3_600.0, 0.22, 0.45, 0.40, 0.28 * sc_mult),
        };

        let (drive, chorus) = match &patch {
            SynthPatch::AcidBass => (0.18, 0.0),
            SynthPatch::WarmPad | SynthPatch::SuperSaw => (0.05, 0.22),
            SynthPatch::ElectricPiano => (0.06, 0.16),
            _ => (0.0, 0.0),
        };

        Self {
            id,
            name,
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
pub struct SessionSnapshot {
    pub title: String,
    pub style: String,
    pub key: String,
    pub sample_rate: u32,
    pub audio_active: bool,
    pub active_voices: usize,
    pub transport: TransportState,
    pub master_fx: MasterFx,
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
    },
}

#[derive(Debug, Clone)]
struct Voice {
    track_idx: usize,
    track_id: String,
    pitch: u8,
    velocity: f32,
    kind: VoiceKind,
    phases: [f32; 5],
    voice_filter: StereoSvf,
    age_sec: f32,
    gate_sec: Option<f32>,
    released: bool,
    release_sec: f32,
    noise_seed: u32,
}

impl Voice {
    #[inline]
    fn is_done(&self) -> bool {
        match &self.kind {
            VoiceKind::Sample { data, pos, .. } => {
                *pos >= data.len_frames() as f64 || (self.released && self.release_sec > 0.09)
            }
            VoiceKind::Synth(SynthPatch::Drums) => self.age_sec > 0.55,
            VoiceKind::Synth(SynthPatch::WarmPad) => self.released && self.release_sec > 0.45,
            VoiceKind::Synth(_) => self.released && self.release_sec > 0.18,
        }
    }

    #[inline]
    fn render_sample(&mut self, sr: f32) -> (f32, f32) {
        let dt = 1.0 / sr;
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

        let freq = midi_to_hz(self.pitch);
        let vel = self.velocity;

        match &mut self.kind {
            VoiceKind::Sample {
                data,
                pos,
                rate_ratio,
            } => {
                let sample = data.sample_at(*pos).unwrap_or((0.0, 0.0));
                *pos += *rate_ratio;
                let rel_env = if self.released {
                    (1.0 - self.release_sec / 0.09).max(0.0)
                } else {
                    1.0
                };
                (sample.0 * vel * rel_env, sample.1 * vel * rel_env)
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
                    let env = live_adsr(t, self.released, self.release_sec, 0.12, 0.35, 0.72, 0.42);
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
                SynthPatch::ElectricPiano => {
                    // Warm Rhodes Mk1: sine fundamental + soft bell tine + subtle stereo tremolo
                    let env =
                        live_adsr(t, self.released, self.release_sec, 0.004, 0.45, 0.28, 0.16);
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
                SynthPatch::FmBell => {
                    // Clean musical pluck/marimba FM
                    let env =
                        live_adsr(t, self.released, self.release_sec, 0.002, 0.38, 0.18, 0.15);
                    let inc = freq / sr;
                    self.phases[0] = (self.phases[0] + inc).fract();
                    self.phases[1] = (self.phases[1] + inc * 2.0).fract();
                    let mod_idx = (1.8 * vel) * (-t * 10.0).exp();
                    let fm = (TAU * self.phases[0] + mod_idx * (TAU * self.phases[1]).sin()).sin();
                    let out = fm * env * vel * 0.36;
                    (out, out)
                }
                SynthPatch::Sampler { .. } => (0.0, 0.0),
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
}

impl StereoDelay {
    fn new() -> Self {
        Self {
            buf_l: vec![0.0; MAX_DELAY_SAMPLES],
            buf_r: vec![0.0; MAX_DELAY_SAMPLES],
            write_idx: 0,
            lp_l: 0.0,
            lp_r: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, in_l: f32, in_r: f32, delay_samples: usize, feedback: f32) -> (f32, f32) {
        let d_l = delay_samples.clamp(64, MAX_DELAY_SAMPLES - 1);
        let d_r = ((delay_samples as f32 * 0.75) as usize).clamp(64, MAX_DELAY_SAMPLES - 1);
        let read_l = (self.write_idx + MAX_DELAY_SAMPLES - d_l) % MAX_DELAY_SAMPLES;
        let read_r = (self.write_idx + MAX_DELAY_SAMPLES - d_r) % MAX_DELAY_SAMPLES;

        // Warm tape low-pass damping on feedback repeats
        self.lp_l += 0.35 * (self.buf_l[read_l] - self.lp_l);
        self.lp_r += 0.35 * (self.buf_r[read_r] - self.lp_r);

        self.buf_l[self.write_idx] = (in_l + self.lp_r * feedback).clamp(-1.8, 1.8);
        self.buf_r[self.write_idx] = (in_r + self.lp_l * feedback).clamp(-1.8, 1.8);
        self.write_idx = (self.write_idx + 1) % MAX_DELAY_SAMPLES;

        (self.lp_l, self.lp_r)
    }
}

/// Lightweight zero-allocation stereo Schroeder reverb (4 damped comb filters per channel).
struct StereoReverb {
    combs_l: [CombFilter; 4],
    combs_r: [CombFilter; 4],
}

struct CombFilter {
    buf: Vec<f32>,
    idx: usize,
    lp: f32,
    feedback: f32,
}

impl CombFilter {
    fn new(len: usize, feedback: f32) -> Self {
        Self {
            buf: vec![0.0; len.max(16)],
            idx: 0,
            lp: 0.0,
            feedback,
        }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let out = self.buf[self.idx];
        self.lp += 0.28 * (out - self.lp);
        self.buf[self.idx] = (input + self.lp * self.feedback).clamp(-1.8, 1.8);
        self.idx += 1;
        if self.idx >= self.buf.len() {
            self.idx = 0;
        }
        out
    }
}

impl StereoReverb {
    fn new(sr: u32) -> Self {
        let scale = sr as f32 / 44_100.0;
        let s = |n: usize| ((n as f32 * scale) as usize).max(32);
        Self {
            combs_l: [
                CombFilter::new(s(1557), 0.78),
                CombFilter::new(s(1617), 0.77),
                CombFilter::new(s(1491), 0.76),
                CombFilter::new(s(1422), 0.75),
            ],
            combs_r: [
                CombFilter::new(s(1580), 0.78),
                CombFilter::new(s(1640), 0.77),
                CombFilter::new(s(1514), 0.76),
                CombFilter::new(s(1445), 0.75),
            ],
        }
    }

    #[inline]
    fn process(&mut self, in_l: f32, in_r: f32, decay: f32) -> (f32, f32) {
        let fb = decay.clamp(0.25, 0.92);
        let mut l = 0.0f32;
        let mut r = 0.0f32;
        for (i, c) in self.combs_l.iter_mut().enumerate() {
            c.feedback = (fb - i as f32 * 0.012).clamp(0.2, 0.92);
            l += c.process(in_l);
        }
        for (i, c) in self.combs_r.iter_mut().enumerate() {
            c.feedback = (fb - i as f32 * 0.012).clamp(0.2, 0.92);
            r += c.process(in_r);
        }
        (l * 0.25, r * 0.25)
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
        let y_l = in_l - self.x_l + R * self.y_l;
        self.x_l = in_l;
        self.y_l = y_l;
        let y_r = in_r - self.x_r + R * self.y_r;
        self.x_r = in_r;
        self.y_r = y_r;
        (y_l, y_r)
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
    pub tracks: Vec<LiveTrack>,
    pub sample_bank: SampleBank,
    pub master_fx: MasterFx,
    master_filter: StereoSvf,
    voices: Vec<Voice>,
    delay: StereoDelay,
    reverb: StereoReverb,
    dc_blocker: DcBlocker,
    sidechain_env: f32,
    voice_seed: u32,
    pending_triggers: Vec<(usize, String, u8, u8, f32)>,
}

impl SessionState {
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate.max(8_000);
        Self {
            title: "Taktwerk Live".to_string(),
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
            tracks: Vec::with_capacity(MAX_TRACKS_LIVE),
            sample_bank: SampleBank::with_builtin_samples(),
            master_fx: MasterFx::default(),
            master_filter: StereoSvf::default(),
            voices: Vec::with_capacity(MAX_VOICES),
            delay: StereoDelay::new(),
            reverb: StereoReverb::new(sr),
            dc_blocker: DcBlocker::default(),
            sidechain_env: 0.0,
            voice_seed: 0xA1B2_C3D4,
            pending_triggers: Vec::with_capacity(32),
        }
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
        self.swing = LiveGenre::parse(&pattern.style).default_swing();
        self.bars = pattern.bars.clamp(1, 16);
        self.steps_per_bar = pattern.steps_per_bar.clamp(4, 32);
        self.tracks.clear();
        self.voices.clear();
        self.sidechain_env = 0.0;

        for (idx, t) in pattern.tracks.iter().enumerate() {
            let patch = if t.name.to_lowercase().contains("dub-stab") {
                SynthPatch::Sampler {
                    sample_name: "dub-chord-stab".to_string(),
                    pitched: true,
                    root_pitch: 60,
                }
            } else {
                SynthPatch::from_instrument(t.instrument)
            };
            let mut track = LiveTrack::new_for_style(
                t.name.clone(),
                t.name.clone(),
                t.channel,
                patch,
                &pattern.style,
            );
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
        self.trigger_note_on_idx(idx, pitch, velocity, gate_sec);
        true
    }

    fn trigger_note_on_idx(&mut self, idx: usize, pitch: u8, velocity: u8, gate_sec: Option<f32>) {
        let Some(track) = self.tracks.get(idx) else {
            return;
        };
        let vel = f32::from(velocity.clamp(1, 127)) / 127.0;
        let sr = self.sample_rate as f32;

        // Trigger club sidechain ducking when kick fires on a drums track
        if matches!(track.patch, SynthPatch::Drums) && (pitch == 35 || pitch == 36) && !track.mute {
            self.sidechain_env = 1.0;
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
                    VoiceKind::Sample {
                        rate_ratio: (f64::from(data.sample_rate) / f64::from(sr)) * pitch_ratio,
                        data,
                        pos: 0.0,
                    }
                } else {
                    VoiceKind::Synth(SynthPatch::SuperSaw)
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

        if self.voices.len() >= MAX_VOICES {
            self.voices.remove(0);
        }
        self.voice_seed = self.voice_seed.wrapping_add(0x9E37_79B9);
        self.voices.push(Voice {
            track_idx: idx,
            track_id: track.id.clone(),
            pitch: pitch.min(127),
            velocity: vel,
            kind,
            phases: [0.0; 5],
            voice_filter: StereoSvf::default(),
            age_sec: 0.0,
            gate_sec,
            released: false,
            release_sec: 0.0,
            noise_seed: self.voice_seed,
        });
    }

    pub fn trigger_note_off(&mut self, track_id: &str, pitch: u8) {
        for v in &mut self.voices {
            if v.track_id == track_id && v.pitch == pitch && !v.released {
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
            let clip_len = clip.total_steps().max(1);
            let local_step = step % clip_len;
            for note in &clip.notes {
                if note.step == local_step {
                    let gate = f32::from(note.duration_steps.max(1)) * sec_per_step * 0.90;
                    self.pending_triggers.push((
                        idx,
                        track.id.clone(),
                        note.pitch,
                        note.velocity,
                        gate,
                    ));
                }
            }
        }

        let count = self.pending_triggers.len();
        for i in 0..count {
            let (idx, _, pitch, vel, gate) = self.pending_triggers[i];
            self.trigger_note_on_idx(idx, pitch, vel, Some(gate));
        }
    }

    /// Zero-allocation real-time stereo audio render loop.
    pub fn process_stereo_buffer(&mut self, out: &mut [f32]) {
        let sr = self.sample_rate as f32;
        let frames = out.len() / 2;
        let samples_per_step = self.samples_per_step();
        let total_steps = u16::from(self.bars.max(1)) * u16::from(self.steps_per_bar.max(4));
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
                    self.trigger_step(self.current_step);
                }
            }

            self.sidechain_env *= sc_decay;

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

            let mut master_l = 0.0f32;
            let mut master_r = 0.0f32;
            let mut delay_in_l = 0.0f32;
            let mut delay_in_r = 0.0f32;
            let mut rev_in_l = 0.0f32;
            let mut rev_in_r = 0.0f32;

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

                // 5. Sidechain ducking & constant-power pan
                let duck = 1.0 - (self.sidechain_env * track.sidechain_amount).clamp(0.0, 0.70);
                let pan_angle = (track.pan.clamp(-1.0, 1.0) + 1.0) * 0.5 * FRAC_PI_2;
                let gain_l = pan_angle.cos() * track.volume * duck;
                let gain_r = pan_angle.sin() * track.volume * duck;
                let tl = ch_l * gain_l;
                let tr = ch_r * gain_r;

                master_l += tl;
                master_r += tr;
                delay_in_l += tl * track.delay_send;
                delay_in_r += tr * track.delay_send;
                rev_in_l += tl * track.reverb_send;
                rev_in_r += tr * track.reverb_send;
            }

            let (del_l, del_r) = self.delay.process(
                delay_in_l,
                delay_in_r,
                delay_samples,
                self.master_fx.delay_feedback.clamp(0.0, 0.85),
            );
            let (rev_l, rev_r) =
                self.reverb
                    .process(rev_in_l, rev_in_r, self.master_fx.reverb_decay);

            let mut mix_l =
                master_l + del_l * self.master_fx.delay_mix + rev_l * self.master_fx.reverb_mix;
            let mut mix_r =
                master_r + del_r * self.master_fx.delay_mix + rev_r * self.master_fx.reverb_mix;

            // Master DJ filter (LP / HP / BP / Notch)
            let master_bypass = self.master_fx.filter_mode == FilterMode::LowPass
                && self.master_fx.filter_cutoff >= 15_800.0;
            if !master_bypass {
                let (ml, mr) = self.master_filter.process_mode(
                    mix_l,
                    mix_r,
                    self.master_fx.filter_mode,
                    self.master_fx.filter_cutoff,
                    self.master_fx.filter_resonance,
                    sr,
                );
                mix_l = ml;
                mix_r = mr;
            }

            let (dc_l, dc_r) = self.dc_blocker.process(mix_l, mix_r);
            let master_gain = (0.78 + self.master_fx.drive.clamp(0.0, 1.0) * 1.4)
                * self.master_fx.volume.clamp(0.0, 1.5);
            out[frame * 2] = (dc_l * master_gain).tanh();
            out[frame * 2 + 1] = (dc_r * master_gain).tanh();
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
            tracks,
            samples: self.sample_bank.list(),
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
        guard
            .tracks
            .push(LiveTrack::new_for_style(id, name, channel, patch, &style));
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
        let removed_id = guard.tracks.remove(idx).id;
        guard.voices.retain(|v| v.track_id != removed_id);
        // Re-index remaining voices after track removal
        let ids: Vec<String> = guard.tracks.iter().map(|t| t.id.clone()).collect();
        for v in &mut guard.voices {
            if let Some(new_idx) = ids.iter().position(|tid| tid == &v.track_id) {
                v.track_idx = new_idx;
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

    // Prefer low-latency 256-frame buffer (~5.8ms), falling back cleanly if unsupported
    let base_config: cpal::StreamConfig = default_cfg.clone().into();
    let mut low_lat_config = base_config.clone();
    low_lat_config.buffer_size = cpal::BufferSize::Fixed(256);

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
}
