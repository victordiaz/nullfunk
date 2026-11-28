//! Polyphonic pure-Rust software synthesizer and 16-bit PCM WAV renderer.

use crate::schema::{Instrument, MusicPattern};
use std::f32::consts::TAU;

pub const SAMPLE_RATE: u32 = 44_100;

/// Convert MIDI pitch (0..=127) to frequency in Hz (A4 = 69 = 440 Hz).
pub fn midi_to_hz(pitch: u8) -> f32 {
    440.0 * 2.0_f32.powf((f32::from(pitch) - 69.0) / 12.0)
}

/// Render a `MusicPattern` into mono floating-point PCM audio samples.
pub fn render_pcm(pattern: &MusicPattern) -> Vec<f32> {
    let seconds_per_bar = (60.0 / f32::from(pattern.bpm.max(40))) * 4.0;
    let seconds_per_step = seconds_per_bar / f32::from(pattern.steps_per_bar.max(4));
    let total_seconds = f32::from(pattern.total_steps()) * seconds_per_step + 0.5;
    let total_samples = (total_seconds * SAMPLE_RATE as f32) as usize;

    let mut buffer = vec![0.0f32; total_samples];

    for track in &pattern.tracks {
        for note in &track.notes {
            let start_sec = f32::from(note.step) * seconds_per_step;
            let dur_sec = f32::from(note.duration_steps.max(1)) * seconds_per_step;
            let start_idx = (start_sec * SAMPLE_RATE as f32) as usize;
            let num_samples = ((dur_sec + 0.12) * SAMPLE_RATE as f32) as usize;
            let vel = f32::from(note.velocity) / 127.0;
            let freq = midi_to_hz(note.pitch);

            let mut drum_phase = 0.0f32;
            for i in 0..num_samples {
                let idx = start_idx + i;
                if idx >= total_samples {
                    break;
                }
                let t = i as f32 / SAMPLE_RATE as f32;
                let sample = match track.instrument {
                    Instrument::Drums => synth_drum(note.pitch, t, vel, &mut drum_phase),
                    Instrument::Bass => synth_bass(freq, t, dur_sec, vel),
                    Instrument::Chords | Instrument::Pad => synth_pad(freq, t, dur_sec, vel),
                    Instrument::Lead | Instrument::Arp => synth_lead(freq, t, dur_sec, vel),
                };
                buffer[idx] += sample;
            }
        }
    }

    // Soft tanh limiter to prevent digital clipping
    for s in &mut buffer {
        *s = (*s * 0.65).tanh();
    }

    buffer
}

fn synth_drum(pitch: u8, t: f32, vel: f32, phase: &mut f32) -> f32 {
    match pitch {
        35 | 36 => {
            // Punchy 909-style kick with continuous phase integration
            let env = (-t * 14.0).exp();
            let freq = 48.0 + 135.0 * (-t * 34.0).exp();
            *phase = (*phase + freq / SAMPLE_RATE as f32).fract();
            (TAU * *phase).sin() * env * vel * 0.85
        }
        38..=40 => {
            // Snare / clap with phase-integrated pitched body
            let env = (-t * 22.0).exp();
            let noise = pseudo_noise(t) * 0.72;
            let body_freq = 185.0 + 55.0 * (-t * 42.0).exp();
            *phase = (*phase + body_freq / SAMPLE_RATE as f32).fract();
            let body = (TAU * *phase).sin() * 0.28;
            (noise + body) * env * vel * 0.55
        }
        _ => {
            // Closed/open hi-hat / ride
            let decay = if pitch == 46 || pitch == 51 {
                11.0
            } else {
                44.0
            };
            let env = (-t * decay).exp();
            pseudo_noise(t) * env * vel * 0.30
        }
    }
}

/// PolyBLEP anti-aliasing correction for band-limited sawtooth waves.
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

fn synth_bass(freq: f32, t: f32, dur: f32, vel: f32) -> f32 {
    let env = adsr(t, dur, 0.004, 0.08, 0.65, 0.05);
    let dt = freq / SAMPLE_RATE as f32;
    let phase = (freq * t).fract();
    let saw = blep_saw(phase, dt);
    let sub = (TAU * freq * t).sin();
    (0.50 * saw + 0.50 * sub) * env * vel * 0.45
}

fn synth_lead(freq: f32, t: f32, dur: f32, vel: f32) -> f32 {
    let env = adsr(t, dur, 0.008, 0.06, 0.70, 0.06);
    let dt1 = freq / SAMPLE_RATE as f32;
    let dt2 = (freq * 1.004) / SAMPLE_RATE as f32;
    let p1 = (freq * t).fract();
    let p2 = (freq * 1.004 * t).fract();
    let saw = blep_saw(p1, dt1) * 0.5 + blep_saw(p2, dt2) * 0.5;
    saw * env * vel * 0.24
}

fn synth_pad(freq: f32, t: f32, dur: f32, vel: f32) -> f32 {
    let env = adsr(t, dur, 0.04, 0.15, 0.72, 0.12);
    let s1 = (TAU * freq * t).sin();
    let s2 = (TAU * freq * 2.0 * t).sin() * 0.22;
    (s1 + s2) * env * vel * 0.20
}

fn adsr(t: f32, dur: f32, attack: f32, decay: f32, sustain: f32, release: f32) -> f32 {
    if t < 0.0 {
        0.0
    } else if t < attack {
        t / attack.max(1e-5)
    } else if t < attack + decay {
        let p = (t - attack) / decay.max(1e-5);
        1.0 - p * (1.0 - sustain)
    } else if t < dur {
        sustain
    } else if t < dur + release {
        let p = (t - dur) / release.max(1e-5);
        sustain * (1.0 - p)
    } else {
        0.0
    }
}

fn pseudo_noise(t: f32) -> f32 {
    let sample_idx = (t * SAMPLE_RATE as f32).round() as u32;
    let mut x = sample_idx
        .wrapping_mul(747_796_405)
        .wrapping_add(2_891_336_453);
    x = ((x >> ((x >> 28).wrapping_add(4))) ^ x).wrapping_mul(277_803_737);
    x ^= x >> 22;
    ((x >> 9) as f32 / (u32::MAX >> 9) as f32) * 2.0 - 1.0
}

/// Encode mono 32-bit float PCM samples into a 16-bit PCM WAV byte buffer.
pub fn encode_wav(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let file_len = 36 + data_len;
    let mut wav = Vec::with_capacity(44 + data_len as usize);

    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&file_len.to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());

    for &s in samples {
        let clamped = s.clamp(-1.0, 1.0);
        let pcm16 = (clamped * i16::MAX as f32) as i16;
        wav.extend_from_slice(&pcm16.to_le_bytes());
    }
    wav
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_valid_wav_bytes() {
        let pattern = MusicPattern::demo_preset("synthwave");
        let pcm = render_pcm(&pattern);
        let wav = encode_wav(&pcm, SAMPLE_RATE);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert!(wav.len() > 44_100);
    }
}
