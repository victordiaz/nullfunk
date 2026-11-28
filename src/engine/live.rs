//! Real-time Ableton Live-inspired audio engine:
//! multi-track session, clip launcher (bar-quantized or immediate), polyphonic synths,
//! WAV sampler, per-track resonant low-pass filters, master tempo-synced stereo delay,
//! and live audio output via `cpal`.

use anyhow::{Context, Result, anyhow, bail};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::path::Path;
use std::sync::{Arc, Mutex};

use super::sampler::{SampleBank, SampleData, SampleInfo};
use super::synth::{SAMPLE_RATE, midi_to_hz};
use crate::schema::{Instrument, MusicPattern, NoteEvent, Track};

const MAX_VOICES: usize = 64;
const MAX_DELAY_SAMPLES: usize = 48_000 * 2; // 2 seconds max stereo delay buffer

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

#[derive(Debug, Clone, Default)]
struct StereoSvf {
    low_l: f32,
    band_l: f32,
    low_r: f32,
    band_r: f32,
}

impl StereoSvf {
    /// Chamberlin 2-pole State Variable Filter (low-pass output, stereo).
    fn process(
        &mut self,
        in_l: f32,
        in_r: f32,
        cutoff_hz: f32,
        resonance: f32,
        sr: f32,
    ) -> (f32, f32) {
        let clamped_hz = cutoff_hz.clamp(60.0, (sr * 0.42).min(18_000.0));
        let f = (2.0 * (PI * clamped_hz / sr).sin()).clamp(0.001, 1.4);
        let q = (1.0 - resonance.clamp(0.0, 0.92)).max(0.08);

        self.low_l += f * self.band_l;
        let high_l = in_l - self.low_l - q * self.band_l;
        self.band_l += f * high_l;
        self.low_l = self.low_l.clamp(-4.0, 4.0);
        self.band_l = self.band_l.clamp(-4.0, 4.0);

        self.low_r += f * self.band_r;
        let high_r = in_r - self.low_r - q * self.band_r;
        self.band_r += f * high_r;
        self.low_r = self.low_r.clamp(-4.0, 4.0);
        self.band_r = self.band_r.clamp(-4.0, 4.0);

        (self.low_l, self.low_r)
    }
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
    pub filter_cutoff: f32,
    pub filter_resonance: f32,
    pub delay_send: f32,
    /// Optional per-MIDI-pitch sample overrides for Drums tracks (e.g. 36 -> "kick-808").
    pub drum_kit: HashMap<u8, String>,
    pub clips: HashMap<String, Clip>,
    pub active_clip: Option<String>,
    pub queued_clip: Option<Option<String>>,
    filter: StereoSvf,
}

impl LiveTrack {
    pub fn new(id: String, name: String, channel: u8, patch: SynthPatch) -> Self {
        let mut drum_kit = HashMap::new();
        if matches!(patch, SynthPatch::Drums) {
            drum_kit.insert(35, "kick-909".to_string());
            drum_kit.insert(36, "kick-909".to_string());
            drum_kit.insert(37, "rimshot".to_string());
            drum_kit.insert(38, "snare-909".to_string());
            drum_kit.insert(39, "clap-909".to_string());
            drum_kit.insert(40, "snare-909".to_string());
            drum_kit.insert(42, "hat-closed".to_string());
            drum_kit.insert(44, "hat-closed".to_string());
            drum_kit.insert(46, "hat-open".to_string());
        }
        Self {
            id,
            name,
            channel: channel.min(15),
            patch,
            volume: 0.85,
            pan: 0.0,
            mute: false,
            solo: false,
            filter_cutoff: 16_000.0,
            filter_resonance: 0.15,
            delay_send: 0.12,
            drum_kit,
            clips: HashMap::new(),
            active_clip: None,
            queued_clip: None,
            filter: StereoSvf::default(),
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
    pub filter_cutoff: f32,
    pub filter_resonance: f32,
    pub delay_send: f32,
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
    track_id: String,
    pitch: u8,
    velocity: f32,
    kind: VoiceKind,
    phase1: f32,
    phase2: f32,
    age_sec: f32,
    gate_sec: Option<f32>,
    released: bool,
    release_sec: f32,
    noise_seed: u32,
}

impl Voice {
    fn is_done(&self) -> bool {
        match &self.kind {
            VoiceKind::Sample { data, pos, .. } => {
                *pos >= data.len_frames() as f64 || (self.released && self.release_sec > 0.08)
            }
            VoiceKind::Synth(SynthPatch::Drums) => self.age_sec > 0.6,
            VoiceKind::Synth(SynthPatch::WarmPad) => self.released && self.release_sec > 0.35,
            VoiceKind::Synth(_) => self.released && self.release_sec > 0.14,
        }
    }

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
                    (1.0 - self.release_sec / 0.08).max(0.0)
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
                    let env =
                        live_adsr(t, self.released, self.release_sec, 0.003, 0.09, 0.62, 0.06);
                    self.phase1 = (self.phase1 + freq / sr).fract();
                    self.phase2 = (self.phase2 + (freq * 0.5) / sr).fract();
                    let saw = 2.0 * self.phase1 - 1.0;
                    let sub = (TAU * self.phase2).sin();
                    let out = (0.58 * saw + 0.42 * sub) * env * vel * 0.48;
                    (out, out)
                }
                SynthPatch::SuperSaw => {
                    let env =
                        live_adsr(t, self.released, self.release_sec, 0.006, 0.07, 0.72, 0.10);
                    self.phase1 = (self.phase1 + freq * 0.996 / sr).fract();
                    self.phase2 = (self.phase2 + freq * 1.004 / sr).fract();
                    let s1 = 2.0 * self.phase1 - 1.0;
                    let s2 = 2.0 * self.phase2 - 1.0;
                    let l = (0.65 * s1 + 0.35 * s2) * env * vel * 0.28;
                    let r = (0.35 * s1 + 0.65 * s2) * env * vel * 0.28;
                    (l, r)
                }
                SynthPatch::WarmPad => {
                    let env =
                        live_adsr(t, self.released, self.release_sec, 0.045, 0.20, 0.75, 0.30);
                    self.phase1 = (self.phase1 + freq / sr).fract();
                    self.phase2 = (self.phase2 + freq * 1.003 / sr).fract();
                    let a = (TAU * self.phase1).sin() + 0.22 * (TAU * 2.0 * self.phase1).sin();
                    let b = (TAU * self.phase2).sin() + 0.22 * (TAU * 2.0 * self.phase2).sin();
                    (a * env * vel * 0.22, b * env * vel * 0.22)
                }
                SynthPatch::ElectricPiano => {
                    let env =
                        live_adsr(t, self.released, self.release_sec, 0.004, 0.28, 0.35, 0.12);
                    self.phase1 = (self.phase1 + freq / sr).fract();
                    self.phase2 = (self.phase2 + (freq * 3.0) / sr).fract();
                    let mod_amt = 1.4 * (-t * 11.0).exp();
                    let fm = (TAU * self.phase1 + mod_amt * (TAU * self.phase2).sin()).sin();
                    let out = fm * env * vel * 0.30;
                    (out, out)
                }
                SynthPatch::FmBell => {
                    let env =
                        live_adsr(t, self.released, self.release_sec, 0.002, 0.35, 0.25, 0.14);
                    self.phase1 = (self.phase1 + freq / sr).fract();
                    self.phase2 = (self.phase2 + (freq * 2.756) / sr).fract();
                    let mod_amt = 2.8 * (-t * 7.5).exp();
                    let fm = (TAU * self.phase1 + mod_amt * (TAU * self.phase2).sin()).sin();
                    let out = fm * env * vel * 0.28;
                    (out, out)
                }
                SynthPatch::Sampler { .. } => (0.0, 0.0),
            },
        }
    }
}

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
        base * rel
    } else {
        base
    }
}

fn render_drum_voice(pitch: u8, t: f32, seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    let noise = ((*seed >> 9) as f32 / (u32::MAX >> 9) as f32) * 2.0 - 1.0;
    match pitch {
        35 | 36 => {
            let env = (-t * 14.0).exp();
            let freq = 48.0 + 135.0 * (-t * 34.0).exp();
            (TAU * freq * t).sin() * env * 0.85
        }
        38..=40 => {
            let env = (-t * 22.0).exp();
            let body = (TAU * 185.0 * t).sin() * 0.28;
            (noise * 0.72 + body) * env * 0.58
        }
        _ => {
            let decay = if pitch == 46 || pitch == 51 {
                11.0
            } else {
                44.0
            };
            noise * (-t * decay).exp() * 0.30
        }
    }
}

struct StereoDelay {
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    write_idx: usize,
}

impl StereoDelay {
    fn new() -> Self {
        Self {
            buf_l: vec![0.0; MAX_DELAY_SAMPLES],
            buf_r: vec![0.0; MAX_DELAY_SAMPLES],
            write_idx: 0,
        }
    }

    fn process(&mut self, in_l: f32, in_r: f32, delay_samples: usize, feedback: f32) -> (f32, f32) {
        let d_l = delay_samples.clamp(64, MAX_DELAY_SAMPLES - 1);
        let d_r = ((delay_samples as f32 * 0.75) as usize).clamp(64, MAX_DELAY_SAMPLES - 1);
        let read_l = (self.write_idx + MAX_DELAY_SAMPLES - d_l) % MAX_DELAY_SAMPLES;
        let read_r = (self.write_idx + MAX_DELAY_SAMPLES - d_r) % MAX_DELAY_SAMPLES;

        let wet_l = self.buf_l[read_l];
        let wet_r = self.buf_r[read_r];

        // Ping-pong cross feedback for lush Ableton-style dub delay
        self.buf_l[self.write_idx] = (in_l + wet_r * feedback).clamp(-2.0, 2.0);
        self.buf_r[self.write_idx] = (in_r + wet_l * feedback).clamp(-2.0, 2.0);
        self.write_idx = (self.write_idx + 1) % MAX_DELAY_SAMPLES;

        (wet_l, wet_r)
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
    voices: Vec<Voice>,
    delay: StereoDelay,
    voice_seed: u32,
}

impl SessionState {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            title: "Live Session".to_string(),
            style: "berlin-techno".to_string(),
            key: "F minor".to_string(),
            sample_rate: sample_rate.max(8_000),
            playing: false,
            bpm: 130.0,
            swing: 0.0,
            bars: 4,
            steps_per_bar: 16,
            step_accum_samples: 0.0,
            current_step: 0,
            just_started: true,
            tracks: Vec::new(),
            sample_bank: SampleBank::with_builtin_samples(),
            voices: Vec::with_capacity(MAX_VOICES),
            delay: StereoDelay::new(),
            voice_seed: 0xA1B2_C3D4,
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
        self.bars = pattern.bars.clamp(1, 16);
        self.steps_per_bar = pattern.steps_per_bar.clamp(4, 32);
        self.tracks.clear();
        self.voices.clear();

        for (idx, t) in pattern.tracks.iter().enumerate() {
            let patch = SynthPatch::from_instrument(t.instrument);
            let mut track = LiveTrack::new(t.name.clone(), t.name.clone(), t.channel, patch);
            // Slight stereo spread for non-drum/non-bass tracks
            if t.instrument != Instrument::Drums && t.instrument != Instrument::Bass {
                track.pan = if idx % 2 == 0 { -0.18 } else { 0.18 };
                track.delay_send = 0.22;
            } else {
                track.delay_send = 0.04;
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
        let track = &self.tracks[idx];
        let vel = f32::from(velocity.clamp(1, 127)) / 127.0;
        let sr = self.sample_rate as f32;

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

        if self.voices.len() >= MAX_VOICES {
            self.voices.remove(0);
        }
        self.voice_seed = self.voice_seed.wrapping_add(0x9E37_79B9);
        self.voices.push(Voice {
            track_id: track.id.clone(),
            pitch: pitch.min(127),
            velocity: vel,
            kind,
            phase1: 0.0,
            phase2: 0.0,
            age_sec: 0.0,
            gate_sec,
            released: false,
            release_sec: 0.0,
            noise_seed: self.voice_seed,
        });
        true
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

        // Find all tracks listening on this MIDI channel (or first track if channel 0 has no match)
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
                        71 => track.filter_resonance = norm * 0.9,
                        74 => {
                            // Exponential cutoff mapping 80 Hz .. 18000 Hz
                            track.filter_cutoff = 80.0 * (18_000.0_f32 / 80.0).powf(norm);
                        }
                        91 => track.delay_send = norm * 0.8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn trigger_step(&mut self, step: u16) {
        let spb = u16::from(self.steps_per_bar.max(4));
        let is_bar_boundary = step.is_multiple_of(spb);
        if is_bar_boundary {
            for track in &mut self.tracks {
                if let Some(queued) = track.queued_clip.take() {
                    track.active_clip = queued;
                }
            }
        }

        let sec_per_step = (60.0 / self.bpm.clamp(40.0, 240.0)) * 4.0 / f32::from(spb);
        let mut to_trigger: Vec<(String, u8, u8, f32)> = Vec::new();

        for track in &self.tracks {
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
                    let gate = f32::from(note.duration_steps.max(1)) * sec_per_step * 0.92;
                    to_trigger.push((track.id.clone(), note.pitch, note.velocity, gate));
                }
            }
        }

        for (tid, pitch, vel, gate) in to_trigger {
            self.trigger_note_on(&tid, pitch, vel, Some(gate));
        }
    }

    /// Render `frames` stereo frames into interleaved `[L, R, L, R, ...]` output buffer.
    pub fn process_stereo_buffer(&mut self, out: &mut [f32]) {
        let sr = self.sample_rate as f32;
        let frames = out.len() / 2;
        let samples_per_step = self.samples_per_step();
        let total_steps = u16::from(self.bars.max(1)) * u16::from(self.steps_per_bar.max(4));
        let any_solo = self.tracks.iter().any(|t| t.solo);

        // Dotted-eighth delay time synced to BPM
        let delay_samples = ((60.0 / self.bpm.clamp(40.0, 240.0)) * 0.75 * sr) as usize;

        for frame in 0..frames {
            if self.playing {
                if self.just_started {
                    self.just_started = false;
                    self.trigger_step(self.current_step);
                }
                self.step_accum_samples += 1.0;
                // Apply subtle swing to odd 16th steps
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

            // Accumulate voices per track
            let mut track_mix: Vec<(f32, f32)> = vec![(0.0, 0.0); self.tracks.len()];
            for voice in &mut self.voices {
                let (vl, vr) = voice.render_sample(sr);
                if let Some(tidx) = self.tracks.iter().position(|t| t.id == voice.track_id) {
                    track_mix[tidx].0 += vl;
                    track_mix[tidx].1 += vr;
                }
            }
            self.voices.retain(|v| !v.is_done());

            let mut master_l = 0.0f32;
            let mut master_r = 0.0f32;
            let mut send_l = 0.0f32;
            let mut send_r = 0.0f32;

            for (idx, track) in self.tracks.iter_mut().enumerate() {
                let audible = if any_solo { track.solo } else { !track.mute };
                let (raw_l, raw_r) = track_mix[idx];
                let (filt_l, filt_r) = if track.filter_cutoff < 15_500.0 {
                    track.filter.process(
                        raw_l,
                        raw_r,
                        track.filter_cutoff,
                        track.filter_resonance,
                        sr,
                    )
                } else {
                    (raw_l, raw_r)
                };

                if !audible {
                    continue;
                }

                // Constant-power pan
                let pan_angle = (track.pan.clamp(-1.0, 1.0) + 1.0) * 0.5 * FRAC_PI_2;
                let gain_l = pan_angle.cos() * track.volume;
                let gain_r = pan_angle.sin() * track.volume;
                let tl = filt_l * gain_l;
                let tr = filt_r * gain_r;

                master_l += tl;
                master_r += tr;
                send_l += tl * track.delay_send;
                send_r += tr * track.delay_send;
            }

            let (wet_l, wet_r) = self.delay.process(send_l, send_r, delay_samples, 0.36);
            out[frame * 2] = ((master_l + wet_l * 0.45) * 0.72).tanh();
            out[frame * 2 + 1] = ((master_r + wet_r * 0.45) * 0.72).tanh();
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
                    filter_cutoff: t.filter_cutoff,
                    filter_resonance: t.filter_resonance,
                    delay_send: t.delay_send,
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
    /// Start the live audio engine. If `enable_audio` is true, opens the default stereo output
    /// device via `cpal`; if audio hardware is unavailable, logs to stderr and falls back cleanly.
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
        if guard.tracks.len() >= 16 {
            bail!("maximum of 16 tracks reached");
        }
        guard.tracks.push(LiveTrack::new(id, name, channel, patch));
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
            track.filter_resonance = r.clamp(0.0, 0.92);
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
    let state_cb = Arc::clone(&state);

    let err_fn = |err| eprintln!("[cpal-audio] stream error: {err}");

    let stream = match default_cfg.sample_format() {
        cpal::SampleFormat::F32 => {
            let mut stereo_scratch = Vec::new();
            device.build_output_stream(
                &default_cfg.into(),
                move |data: &mut [f32], _| {
                    let frames = data.len() / channels.max(1);
                    stereo_scratch.resize(frames * 2, 0.0);
                    if let Ok(mut guard) = state_cb.try_lock() {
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
            let mut stereo_scratch = Vec::new();
            device.build_output_stream(
                &default_cfg.into(),
                move |data: &mut [i16], _| {
                    let frames = data.len() / channels.max(1);
                    stereo_scratch.resize(frames * 2, 0.0);
                    if let Ok(mut guard) = state_cb.try_lock() {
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
            let mut stereo_scratch = Vec::new();
            device.build_output_stream(
                &default_cfg.into(),
                move |data: &mut [u16], _| {
                    let frames = data.len() / channels.max(1);
                    stereo_scratch.resize(frames * 2, 0.0);
                    if let Ok(mut guard) = state_cb.try_lock() {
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

    stream
        .play()
        .context("failed to start audio output stream")?;
    Ok((state, stream))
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

        // Send MIDI CC 74 (filter cutoff) on channel 3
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
}
