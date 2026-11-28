//! Sample loader (WAV via `hound`), auto-loader for `samples/*.wav`, and built-in
//! procedural fallback sample bank for the live audio engine.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::fs;
use std::path::{Component, Path};
use std::sync::Arc;

use super::synth::SAMPLE_RATE;

/// Maximum WAV file size allowed to prevent memory exhaustion on untrusted paths.
pub const MAX_SAMPLE_FILE_BYTES: u64 = 32 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct SampleData {
    pub name: String,
    pub sample_rate: u32,
    pub root_pitch: u8,
    pub source: String,
    pub left: Vec<f32>,
    pub right: Vec<f32>,
}

impl SampleData {
    pub fn len_frames(&self) -> usize {
        self.left.len()
    }

    pub fn duration_seconds(&self) -> f32 {
        self.left.len() as f32 / self.sample_rate.max(1) as f32
    }

    /// Linearly interpolated stereo sample lookup at fractional frame position `pos`.
    pub fn sample_at(&self, pos: f64) -> Option<(f32, f32)> {
        if pos < 0.0 || self.left.is_empty() {
            return None;
        }
        let idx = pos as usize;
        if idx >= self.left.len() {
            return None;
        }
        let frac = (pos - idx as f64) as f32;
        let next = (idx + 1).min(self.left.len() - 1);
        let l = self.left[idx] + (self.left[next] - self.left[idx]) * frac;
        let r = self.right[idx] + (self.right[next] - self.right[idx]) * frac;
        Some((l, r))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SampleInfo {
    pub name: String,
    pub sample_rate: u32,
    pub frames: usize,
    pub duration_seconds: f32,
    pub root_pitch: u8,
    pub source: String,
}

#[derive(Debug, Clone)]
pub struct SampleBank {
    samples: HashMap<String, Arc<SampleData>>,
}

impl Default for SampleBank {
    fn default() -> Self {
        Self::with_builtin_samples()
    }
}

impl SampleBank {
    /// Create a sample bank pre-loaded with procedural fallbacks and auto-loaded `samples/*.wav`.
    pub fn with_builtin_samples() -> Self {
        let mut bank = Self {
            samples: HashMap::new(),
        };
        // Procedural starter bank (guaranteed available even without disk assets)
        bank.insert(build_kick_909());
        bank.insert(build_kick_808());
        bank.insert(build_snare_909());
        bank.insert(build_clap_909());
        bank.insert(build_hat_closed());
        bank.insert(build_hat_open());
        bank.insert(build_rimshot());
        bank.insert(build_acid_stab());
        bank.insert(build_dub_chord_stab());

        // Auto-load real studio CC0 WAV samples from ./samples if present
        bank.load_directory(Path::new("samples"));
        bank
    }

    /// Load all `.wav` files in `dir`, naming each sample after its file stem (e.g. `kick-909.wav` -> `kick-909`).
    pub fn load_directory(&mut self, dir: &Path) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        let mut paths: Vec<_> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("wav"))
                    .unwrap_or(false)
            })
            .collect();
        paths.sort();

        for path in paths {
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let root_pitch = guess_root_pitch(stem);
            if let Err(err) = self.load_wav(stem, &path, root_pitch) {
                eprintln!("[sampler] skipped '{}': {err}", path.display());
            }
        }
    }

    pub fn insert(&mut self, data: SampleData) {
        self.samples.insert(data.name.clone(), Arc::new(data));
    }

    pub fn get(&self, name: &str) -> Option<Arc<SampleData>> {
        self.samples.get(name).cloned()
    }

    pub fn list(&self) -> Vec<SampleInfo> {
        let mut items: Vec<SampleInfo> = self
            .samples
            .values()
            .map(|s| SampleInfo {
                name: s.name.clone(),
                sample_rate: s.sample_rate,
                frames: s.len_frames(),
                duration_seconds: s.duration_seconds(),
                root_pitch: s.root_pitch,
                source: s.source.clone(),
            })
            .collect();
        items.sort_by(|a, b| a.name.cmp(&b.name));
        items
    }

    /// Load a `.wav` file from disk into the sample bank with normalization and click-free fades.
    pub fn load_wav(&mut self, name: &str, path: &Path, root_pitch: u8) -> Result<SampleInfo> {
        let clean_name = name.trim();
        if clean_name.is_empty() {
            bail!("sample name must not be empty");
        }
        for comp in path.components() {
            if matches!(comp, Component::ParentDir) {
                bail!(
                    "refusing sample path '{}' containing parent directory traversal ('..')",
                    path.display()
                );
            }
        }
        let meta = fs::metadata(path)
            .with_context(|| format!("failed to stat sample file '{}'", path.display()))?;
        if meta.len() > MAX_SAMPLE_FILE_BYTES {
            bail!(
                "sample file '{}' ({} bytes) exceeds maximum limit ({MAX_SAMPLE_FILE_BYTES} bytes)",
                path.display(),
                meta.len()
            );
        }

        let mut reader = hound::WavReader::open(path)
            .with_context(|| format!("failed to open WAV file '{}'", path.display()))?;
        let spec = reader.spec();
        let channels = spec.channels.max(1) as usize;

        let interleaved: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Float => reader
                .samples::<f32>()
                .map(|s| s.map(|v| v.clamp(-1.0, 1.0)))
                .collect::<std::result::Result<Vec<_>, _>>()
                .context("failed decoding float WAV samples")?,
            hound::SampleFormat::Int => {
                let bits = spec.bits_per_sample.clamp(8, 32);
                let scale = (1i64 << (bits - 1)) as f32;
                reader
                    .samples::<i32>()
                    .map(|s| s.map(|v| (v as f32 / scale).clamp(-1.0, 1.0)))
                    .collect::<std::result::Result<Vec<_>, _>>()
                    .context("failed decoding integer WAV samples")?
            }
        };

        if interleaved.is_empty() {
            bail!("WAV file '{}' contains no audio samples", path.display());
        }

        let frames = interleaved.len() / channels;
        let mut left = Vec::with_capacity(frames);
        let mut right = Vec::with_capacity(frames);
        let mut peak = 0.0f32;

        for frame in 0..frames {
            let base = frame * channels;
            let (l, r) = if channels == 1 {
                let s = interleaved[base];
                (s, s)
            } else {
                (interleaved[base], interleaved[base + 1])
            };
            peak = peak.max(l.abs()).max(r.abs());
            left.push(l);
            right.push(r);
        }

        // Normalize quiet samples gently to 0.90 peak (never boost near-silence)
        if peak > 0.01 && peak < 0.85 {
            let gain = (0.90 / peak).min(4.0);
            for (l, r) in left.iter_mut().zip(right.iter_mut()) {
                *l = (*l * gain).clamp(-1.0, 1.0);
                *r = (*r * gain).clamp(-1.0, 1.0);
            }
        }

        // Tiny 1.5ms tail fade-out to guarantee zero end-of-sample clicks
        let fade_len = ((spec.sample_rate as f32 * 0.0015) as usize).min(frames / 4);
        if fade_len > 0 {
            for i in 0..fade_len {
                let g = (fade_len - 1 - i) as f32 / fade_len as f32;
                let idx = frames - fade_len + i;
                left[idx] *= g;
                right[idx] *= g;
            }
        }

        let data = SampleData {
            name: clean_name.to_string(),
            sample_rate: spec.sample_rate.max(8000),
            root_pitch: root_pitch.min(127),
            source: path.display().to_string(),
            left,
            right,
        };
        let info = SampleInfo {
            name: data.name.clone(),
            sample_rate: data.sample_rate,
            frames: data.len_frames(),
            duration_seconds: data.duration_seconds(),
            root_pitch: data.root_pitch,
            source: data.source.clone(),
        };
        self.insert(data);
        Ok(info)
    }
}

fn guess_root_pitch(stem: &str) -> u8 {
    let lower = stem.to_lowercase();
    if lower.contains("kick") || lower.contains("bd") {
        36
    } else if lower.contains("rim") {
        37
    } else if lower.contains("snare") || lower.contains("sd") {
        38
    } else if lower.contains("clap") || lower.contains("cp") {
        39
    } else if lower.contains("open") || lower.contains("ohh") {
        46
    } else if lower.contains("hat") || lower.contains("hh") {
        42
    } else if lower.contains("ride") {
        51
    } else {
        60
    }
}

fn lcg_noise(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    ((*seed >> 9) as f32 / (u32::MAX >> 9) as f32) * 2.0 - 1.0
}

fn build_kick_909() -> SampleData {
    let sr = SAMPLE_RATE;
    let len = (sr as f32 * 0.42) as usize;
    let mut left = Vec::with_capacity(len);
    let mut phase = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let freq = 46.0 + 165.0 * (-t * 38.0).exp();
        phase += TAU * freq / sr as f32;
        let body = phase.sin() * (-t * 9.5).exp();
        let click = (TAU * 1800.0 * t).sin() * (-t * 220.0).exp() * 0.25;
        let s = ((body + click) * 1.25).tanh() * 0.90;
        left.push(s);
    }
    SampleData {
        name: "kick-909".to_string(),
        sample_rate: sr,
        root_pitch: 36,
        source: "builtin".to_string(),
        right: left.clone(),
        left,
    }
}

fn build_kick_808() -> SampleData {
    let sr = SAMPLE_RATE;
    let len = (sr as f32 * 0.85) as usize;
    let mut left = Vec::with_capacity(len);
    let mut phase = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let freq = 40.0 + 95.0 * (-t * 28.0).exp();
        phase += TAU * freq / sr as f32;
        let env = (-t * 3.8).exp();
        let s = (phase.sin() * 1.2).tanh() * env * 0.88;
        left.push(s);
    }
    SampleData {
        name: "kick-808".to_string(),
        sample_rate: sr,
        root_pitch: 36,
        source: "builtin".to_string(),
        right: left.clone(),
        left,
    }
}

fn build_snare_909() -> SampleData {
    let sr = SAMPLE_RATE;
    let len = (sr as f32 * 0.26) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    let mut seed_l = 0x1234_5678u32;
    let mut seed_r = 0x8765_4321u32;
    let mut prev_l = 0.0f32;
    let mut prev_r = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let body = (TAU * (185.0 + 60.0 * (-t * 40.0).exp()) * t).sin() * (-t * 22.0).exp() * 0.55;
        let nl = lcg_noise(&mut seed_l);
        let nr = lcg_noise(&mut seed_r);
        let hp_l = nl - prev_l * 0.7;
        let hp_r = nr - prev_r * 0.7;
        prev_l = nl;
        prev_r = nr;
        let noise_env = (-t * 15.0).exp() * 0.62;
        left.push(((body + hp_l * noise_env) * 1.05).tanh() * 0.78);
        right.push(((body + hp_r * noise_env) * 1.05).tanh() * 0.78);
    }
    SampleData {
        name: "snare-909".to_string(),
        sample_rate: sr,
        root_pitch: 38,
        source: "builtin".to_string(),
        left,
        right,
    }
}

fn build_clap_909() -> SampleData {
    let sr = SAMPLE_RATE;
    let len = (sr as f32 * 0.28) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    let mut seed_l = 0xCAFE_BABEu32;
    let mut seed_r = 0xDEAD_BEEFu32;
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let burst = |delay: f32| {
            if t >= delay {
                (-(t - delay) * 110.0).exp()
            } else {
                0.0
            }
        };
        let env = burst(0.0) * 0.8
            + burst(0.010) * 0.85
            + burst(0.021) * 0.9
            + if t >= 0.028 {
                (-(t - 0.028) * 16.0).exp() * 0.55
            } else {
                0.0
            };
        left.push((lcg_noise(&mut seed_l) * env * 0.72).tanh());
        right.push((lcg_noise(&mut seed_r) * env * 0.72).tanh());
    }
    SampleData {
        name: "clap-909".to_string(),
        sample_rate: sr,
        root_pitch: 39,
        source: "builtin".to_string(),
        left,
        right,
    }
}

fn build_hat_closed() -> SampleData {
    let sr = SAMPLE_RATE;
    let len = (sr as f32 * 0.08) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    let mut seed_l = 0x1111_2222u32;
    let mut seed_r = 0x3333_4444u32;
    let mut prev_l = 0.0f32;
    let mut prev_r = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let nl = lcg_noise(&mut seed_l);
        let nr = lcg_noise(&mut seed_r);
        let hp_l = nl - prev_l * 0.88;
        let hp_r = nr - prev_r * 0.88;
        prev_l = nl;
        prev_r = nr;
        let env = (-t * 58.0).exp();
        left.push(hp_l * env * 0.40);
        right.push(hp_r * env * 0.40);
    }
    SampleData {
        name: "hat-closed".to_string(),
        sample_rate: sr,
        root_pitch: 42,
        source: "builtin".to_string(),
        left,
        right,
    }
}

fn build_hat_open() -> SampleData {
    let sr = SAMPLE_RATE;
    let len = (sr as f32 * 0.34) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    let mut seed_l = 0x5555_6666u32;
    let mut seed_r = 0x7777_8888u32;
    let mut prev_l = 0.0f32;
    let mut prev_r = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let nl = lcg_noise(&mut seed_l);
        let nr = lcg_noise(&mut seed_r);
        let hp_l = nl - prev_l * 0.90;
        let hp_r = nr - prev_r * 0.90;
        prev_l = nl;
        prev_r = nr;
        let env = (-t * 9.5).exp();
        left.push(hp_l * env * 0.38);
        right.push(hp_r * env * 0.38);
    }
    SampleData {
        name: "hat-open".to_string(),
        sample_rate: sr,
        root_pitch: 46,
        source: "builtin".to_string(),
        left,
        right,
    }
}

fn build_rimshot() -> SampleData {
    let sr = SAMPLE_RATE;
    let len = (sr as f32 * 0.07) as usize;
    let mut left = Vec::with_capacity(len);
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let s = ((TAU * 480.0 * t).sin() * 0.6 + (TAU * 1650.0 * t).sin() * 0.4)
            * (-t * 95.0).exp()
            * 0.72;
        left.push(s);
    }
    SampleData {
        name: "rimshot".to_string(),
        sample_rate: sr,
        root_pitch: 37,
        source: "builtin".to_string(),
        right: left.clone(),
        left,
    }
}

fn build_acid_stab() -> SampleData {
    let sr = SAMPLE_RATE;
    let len = (sr as f32 * 0.45) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    let freq = 261.6256f32; // C4 (MIDI 60)
    let mut lp_l = 0.0f32;
    let mut lp_r = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let saw_l = 2.0 * (freq * t).fract() - 1.0;
        let saw_r = 2.0 * (freq * 1.004 * t).fract() - 1.0;
        let cutoff_alpha = (0.03 + 0.42 * (-t * 14.0).exp()).clamp(0.01, 0.75);
        lp_l += cutoff_alpha * (saw_l - lp_l);
        lp_r += cutoff_alpha * (saw_r - lp_r);
        let env = (t / 0.004).min(1.0) * (-t * 6.5).exp();
        left.push((lp_l * 1.5).tanh() * env * 0.65);
        right.push((lp_r * 1.5).tanh() * env * 0.65);
    }
    SampleData {
        name: "acid-stab".to_string(),
        sample_rate: sr,
        root_pitch: 60,
        source: "builtin".to_string(),
        left,
        right,
    }
}

fn build_dub_chord_stab() -> SampleData {
    let sr = SAMPLE_RATE;
    let len = (sr as f32 * 0.85) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    // Warm C minor 9 chord (C4, Eb4, G4, Bb4, D5)
    let freqs = [261.6256f32, 311.127, 391.995, 466.164, 587.33];
    let mut lp_l = 0.0f32;
    let mut lp_r = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let mut sl = 0.0f32;
        let mut sr_v = 0.0f32;
        for (idx, &f) in freqs.iter().enumerate() {
            let detune = 1.0 + (idx as f32 - 2.0) * 0.0022;
            sl += 2.0 * (f * detune * t).fract() - 1.0;
            sr_v += 2.0 * (f / detune * t).fract() - 1.0;
        }
        sl /= freqs.len() as f32;
        sr_v /= freqs.len() as f32;
        let alpha = (0.025 + 0.30 * (-t * 9.0).exp()).clamp(0.01, 0.65);
        lp_l += alpha * (sl - lp_l);
        lp_r += alpha * (sr_v - lp_r);
        let env = (t / 0.006).min(1.0) * (-t * 4.2).exp();
        left.push((lp_l * 1.35).tanh() * env * 0.72);
        right.push((lp_r * 1.35).tanh() * env * 0.72);
    }
    SampleData {
        name: "dub-chord-stab".to_string(),
        sample_rate: sr,
        root_pitch: 60,
        source: "builtin".to_string(),
        left,
        right,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::synth::encode_wav;

    #[test]
    fn builtin_sample_bank_has_drums_and_stabs() {
        let bank = SampleBank::with_builtin_samples();
        let names: Vec<String> = bank.list().into_iter().map(|s| s.name).collect();
        assert!(names.contains(&"kick-909".to_string()));
        assert!(names.contains(&"snare-909".to_string()));
        assert!(names.contains(&"acid-stab".to_string()));
        assert!(names.contains(&"dub-chord-stab".to_string()));
    }

    #[test]
    fn loads_wav_roundtrip_into_sample_bank() {
        let mut bank = SampleBank::with_builtin_samples();
        let dir = std::env::temp_dir().join("techno_oligarchs_sampler_test");
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("tone.wav");

        let pcm: Vec<f32> = (0..4410)
            .map(|i| (TAU * 440.0 * i as f32 / 44_100.0).sin() * 0.5)
            .collect();
        fs::write(&path, encode_wav(&pcm, 44_100)).expect("write wav");

        let info = bank.load_wav("test-tone", &path, 69).expect("load wav");
        assert_eq!(info.name, "test-tone");
        assert_eq!(info.frames, 4410);
        assert_eq!(info.root_pitch, 69);
        assert!(bank.get("test-tone").is_some());

        let _ = fs::remove_file(&path);
    }
}
