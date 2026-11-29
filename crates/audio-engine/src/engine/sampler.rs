//! Sample loader (WAV via `hound`), auto-loader for `samples/*.wav`, and built-in
//! procedural fallback sample bank for the live audio engine.

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f32::consts::TAU;
#[cfg(not(target_arch = "wasm32"))]
use std::fs;
use std::io::Cursor;
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Component, Path};
use std::sync::Arc;

use super::synth::SAMPLE_RATE;
use super::va_dsp::{NonlinearLadderFilter, blep_saw, tr808_metallic};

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

    /// 4-point Catmull-Rom cubic interpolated stereo sample lookup at fractional frame position `pos`.
    pub fn sample_at(&self, pos: f64) -> Option<(f32, f32)> {
        if pos < 0.0 || self.left.is_empty() {
            return None;
        }
        let len = self.left.len();
        let idx = pos as usize;
        if idx >= len {
            return None;
        }
        let t = (pos - idx as f64) as f32;
        let i0 = idx.saturating_sub(1);
        let i1 = idx;
        let i2 = (idx + 1).min(len - 1);
        let i3 = (idx + 2).min(len - 1);
        let l = catmull_rom(
            self.left[i0],
            self.left[i1],
            self.left[i2],
            self.left[i3],
            t,
        );
        let r = catmull_rom(
            self.right[i0],
            self.right[i1],
            self.right[i2],
            self.right[i3],
            t,
        );
        Some((l, r))
    }

    /// Stereo sample lookup with equal-power raised-cosine crossfade across `[loop_end - xfade, loop_end)`
    /// into `[loop_start, loop_start + xfade)` for seamless acoustic sustain loops.
    #[allow(dead_code)]
    pub fn sample_at_looped(
        &self,
        pos: f64,
        loop_start: f64,
        loop_end: f64,
        xfade_frames: f64,
    ) -> Option<(f32, f32)> {
        let base = self.sample_at(pos)?;
        let xfade_start = loop_end - xfade_frames;
        if xfade_frames > 1.0 && pos >= xfade_start && pos < loop_end {
            let offset = pos - xfade_start;
            let alpha = (offset / xfade_frames).clamp(0.0, 1.0) as f32;
            let w_in = 0.5 - 0.5 * (std::f32::consts::PI * alpha).cos();
            let w_out = 1.0 - w_in;
            if let Some(loop_in) = self.sample_at(loop_start + offset) {
                return Some((
                    base.0 * w_out + loop_in.0 * w_in,
                    base.1 * w_out + loop_in.1 * w_in,
                ));
            }
        }
        Some(base)
    }
}

#[inline]
fn catmull_rom(y0: f32, y1: f32, y2: f32, y3: f32, t: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * y1)
        + (-y0 + y2) * t
        + (2.0 * y0 - 5.0 * y1 + 4.0 * y2 - y3) * t2
        + (-y0 + 3.0 * y1 - 3.0 * y2 + y3) * t3)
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
        bank.insert(build_snare_808());
        bank.insert(build_clap_909());
        bank.insert(build_hat_closed());
        bank.insert(build_hat_open());
        bank.insert(build_rimshot());
        bank.insert(build_acid_stab());
        bank.insert(build_dub_chord_stab());
        bank.insert(build_bunker_chord_wash());
        bank.insert(build_kalimba_pluck());
        bank.insert(build_tape_choir());
        bank.insert(build_sonar_ping());
        bank.insert(build_shaker_dust());

        // Auto-load real studio CC0 WAV samples from ./samples (or crate manifest dir) if present
        #[cfg(not(target_arch = "wasm32"))]
        {
            let cwd_samples = Path::new("samples");
            if cwd_samples.is_dir() {
                bank.load_directory(cwd_samples);
            } else {
                let manifest_samples = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples");
                let lab_samples =
                    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../labs/audio-engine/samples");
                if manifest_samples.is_dir() {
                    bank.load_directory(&manifest_samples);
                } else if let Ok(canon_lab) = lab_samples.canonicalize()
                    && canon_lab.is_dir()
                {
                    bank.load_directory(&canon_lab);
                }
            }
        }
        bank
    }

    /// Load all `.wav` files in `dir`, naming each sample after its file stem (e.g. `kick-909.wav` -> `kick-909`).
    #[cfg(not(target_arch = "wasm32"))]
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

    /// Load a `.wav` sample directly from in-memory bytes (works on native, WASM, and Android).
    #[allow(dead_code)]
    pub fn load_wav_bytes(&mut self, name: &str, bytes: &[u8]) -> Result<SampleInfo> {
        let clean_name = name.trim();
        if clean_name.is_empty() {
            bail!("sample name must not be empty");
        }
        if bytes.len() as u64 > MAX_SAMPLE_FILE_BYTES {
            bail!(
                "sample '{}' ({} bytes) exceeds maximum limit ({MAX_SAMPLE_FILE_BYTES} bytes)",
                clean_name,
                bytes.len()
            );
        }
        let reader = hound::WavReader::new(Cursor::new(bytes))
            .with_context(|| format!("failed to decode WAV bytes for '{clean_name}'"))?;
        let root_pitch = guess_root_pitch(clean_name);
        self.decode_wav_reader(clean_name, root_pitch, "memory".to_string(), reader)
    }

    /// Load a `.wav` file from disk into the sample bank with normalization and click-free fades.
    #[cfg(not(target_arch = "wasm32"))]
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

        let reader = hound::WavReader::open(path)
            .with_context(|| format!("failed to open WAV file '{}'", path.display()))?;
        self.decode_wav_reader(clean_name, root_pitch, path.display().to_string(), reader)
    }

    fn decode_wav_reader<R: std::io::Read>(
        &mut self,
        clean_name: &str,
        root_pitch: u8,
        source: String,
        mut reader: hound::WavReader<R>,
    ) -> Result<SampleInfo> {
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
            bail!("WAV source '{source}' contains no audio samples");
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
            source,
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
    if lower.contains("upright-piano")
        || lower.contains("concert-harp")
        || lower.contains("kenya-kalimba")
    {
        69 // A4
    } else if lower.contains("glockenspiel") {
        72 // C5
    } else if lower.contains("wine-glasses") {
        63 // D#4
    } else if lower.contains("pipe-organ") {
        48 // C3
    } else if lower.contains("fm-rhodes")
        || lower.contains("tenor-sax")
        || lower.contains("baroque-flute")
        || lower.contains("marimba")
        || lower.contains("hand-chimes")
    {
        60 // C4
    } else if lower.contains("kick") || lower.contains("bd") || lower.contains("cajon-bass") {
        36
    } else if lower.contains("rim") || lower.contains("cajon-tap") {
        37
    } else if lower.contains("snare") || lower.contains("sd") {
        38
    } else if lower.contains("clap") || lower.contains("cp") || lower.contains("snap") {
        39
    } else if lower.contains("open") || lower.contains("ohh") {
        46
    } else if lower.contains("hat") || lower.contains("hh") || lower.contains("shaker") {
        42
    } else if lower.contains("ride") || lower.contains("cymbal") {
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
    let sr_f = sr as f32;
    let len = (sr_f * 0.44) as usize;
    let mut left = Vec::with_capacity(len);
    let mut phase = 0.0f32;
    let mut seed = 0x9090_BEEFu32;
    let mut hp_prev = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr_f;
        // Classic TR-909 pitch envelope: sharp 220 Hz punch settling to 48 Hz chest thump
        let freq = 48.0 + 175.0 * (-t * 42.0).exp() + 45.0 * (-t * 140.0).exp();
        phase += TAU * freq / sr_f;
        let body = phase.sin() * (-t * 9.2).exp();
        // Crisp 2.6 kHz beater transient + micro noise burst for club cut-through
        let n = lcg_noise(&mut seed);
        let hp_n = n - hp_prev * 0.85;
        hp_prev = n;
        let click = ((TAU * 2_600.0 * t).sin() * 0.28 + hp_n * 0.22) * (-t * 280.0).exp();
        let s = ((body + click) * 1.38).tanh() * 0.92;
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
    let sr_f = sr as f32;
    let len = (sr_f * 0.85) as usize;
    let mut left = Vec::with_capacity(len);
    let mut phase = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr_f;
        let freq = 42.0 + 105.0 * (-t * 32.0).exp();
        phase += TAU * freq / sr_f;
        let env = (-t * 3.9).exp();
        let punch = (TAU * 1_400.0 * t).sin() * (-t * 320.0).exp() * 0.16;
        let s = ((phase.sin() * 1.25 + punch) * 1.15).tanh() * env * 0.88;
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
    let sr_f = sr as f32;
    let len = (sr_f * 0.28) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    let mut seed_l = 0x1234_5678u32;
    let mut seed_r = 0x8765_4321u32;
    let mut prev_l = 0.0f32;
    let mut prev_r = 0.0f32;
    let mut p1 = 0.0f32;
    let mut p2 = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr_f;
        // Dual shell modes (195 Hz + 335 Hz) with punchy pitch drop
        let f1 = 192.0 + 75.0 * (-t * 48.0).exp();
        let f2 = 335.0 + 45.0 * (-t * 55.0).exp();
        p1 += TAU * f1 / sr_f;
        p2 += TAU * f2 / sr_f;
        let body = (p1.sin() * 0.48 + p2.sin() * 0.22) * (-t * 21.0).exp();
        // Crisp stereo snare-wire rattle (HPF noise + sharp attack crack)
        let nl = lcg_noise(&mut seed_l);
        let nr = lcg_noise(&mut seed_r);
        let hp_l = nl - prev_l * 0.84;
        let hp_r = nr - prev_r * 0.84;
        prev_l = nl;
        prev_r = nr;
        let snap = (-t * 120.0).exp() * 0.45;
        let wire_env = (-t * 14.0).exp() * 0.68 + snap;
        left.push(((body + hp_l * wire_env) * 1.15).tanh() * 0.84);
        right.push(((body + hp_r * wire_env) * 1.15).tanh() * 0.84);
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

fn build_snare_808() -> SampleData {
    let sr = SAMPLE_RATE;
    let sr_f = sr as f32;
    let len = (sr_f * 0.25) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    let mut seed_l = 0x8080_1234u32;
    let mut seed_r = 0x8080_5678u32;
    let mut prev_l = 0.0f32;
    let mut prev_r = 0.0f32;
    let mut p1 = 0.0f32;
    let mut p2 = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr_f;
        // Classic TR-808 dual bridged-T resonant tones (~180 Hz & ~330 Hz) + snappy HP noise
        p1 = (p1 + 180.0 / sr_f).fract();
        p2 = (p2 + 330.0 / sr_f).fract();
        let body = ((TAU * p1).sin() * 0.48 + (TAU * p2).sin() * 0.24) * (-t * 23.0).exp();
        let nl = lcg_noise(&mut seed_l);
        let nr = lcg_noise(&mut seed_r);
        let hp_l = nl - prev_l * 0.86;
        let hp_r = nr - prev_r * 0.86;
        prev_l = nl;
        prev_r = nr;
        let snappy = (-t * 16.5).exp() * 0.72 + (-t * 130.0).exp() * 0.35;
        left.push(((body + hp_l * snappy) * 1.15).tanh() * 0.84);
        right.push(((body + hp_r * snappy) * 1.15).tanh() * 0.84);
    }
    SampleData {
        name: "snare-808".to_string(),
        sample_rate: sr,
        root_pitch: 38,
        source: "builtin".to_string(),
        left,
        right,
    }
}

fn build_clap_909() -> SampleData {
    let sr = SAMPLE_RATE;
    let sr_f = sr as f32;
    let len = (sr_f * 0.30) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    let mut seed_l = 0xCAFE_BABEu32;
    let mut seed_r = 0xDEAD_BEEFu32;
    // Simple 1.15 kHz resonant bandpass for authentic TR-909 handclap crack
    let mut bp_l1 = 0.0f32;
    let mut bp_l2 = 0.0f32;
    let mut bp_r1 = 0.0f32;
    let mut bp_r2 = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr_f;
        let burst = |delay: f32| {
            if t >= delay {
                (-(t - delay) * 125.0).exp()
            } else {
                0.0
            }
        };
        let env = burst(0.0) * 0.85
            + burst(0.0095) * 0.90
            + burst(0.0195) * 0.95
            + if t >= 0.028 {
                (-(t - 0.028) * 15.0).exp() * 0.58
            } else {
                0.0
            };
        let nl = lcg_noise(&mut seed_l);
        let nr = lcg_noise(&mut seed_r);
        // Bandpass shaping (~900 Hz - 4.5 kHz) removes muddy lows & keeps clap crisp
        bp_l1 += 0.36 * (nl - bp_l1);
        bp_l2 += 0.09 * (bp_l1 - bp_l2);
        bp_r1 += 0.36 * (nr - bp_r1);
        bp_r2 += 0.09 * (bp_r1 - bp_r2);
        let sl = (bp_l1 - bp_l2) * 1.9;
        let sr_v = (bp_r1 - bp_r2) * 1.9;
        left.push((sl * env * 0.82).tanh());
        right.push((sr_v * env * 0.82).tanh());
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
    let sr_f = sr as f32;
    let len = (sr_f * 0.085) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    let mut seed_l = 0x1111_2222u32;
    let mut seed_r = 0x3333_4444u32;
    let mut hp1_l = 0.0f32;
    let mut hp2_l = 0.0f32;
    let mut hp1_r = 0.0f32;
    let mut hp2_r = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr_f;
        // TR-808 6-oscillator metallic square cluster + airy stereo noise sizzle
        let metal = tr808_metallic(t);
        let raw_l = metal * 0.62 + lcg_noise(&mut seed_l) * 0.38;
        let raw_r = metal * 0.62 + lcg_noise(&mut seed_r) * 0.38;
        // 2-stage high-pass (~7.5 kHz) for crisp shimmering metallic hat
        hp1_l += 0.55 * (raw_l - hp1_l);
        let h1_l = raw_l - hp1_l;
        hp2_l += 0.45 * (h1_l - hp2_l);
        let out_l = h1_l - hp2_l;

        hp1_r += 0.55 * (raw_r - hp1_r);
        let h1_r = raw_r - hp1_r;
        hp2_r += 0.45 * (h1_r - hp2_r);
        let out_r = h1_r - hp2_r;

        let env = (-t * 54.0).exp();
        left.push((out_l * 1.65).tanh() * env * 0.56);
        right.push((out_r * 1.65).tanh() * env * 0.56);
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
    let sr_f = sr as f32;
    let len = (sr_f * 0.36) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    let mut seed_l = 0x5555_6666u32;
    let mut seed_r = 0x7777_8888u32;
    let mut hp1_l = 0.0f32;
    let mut hp2_l = 0.0f32;
    let mut hp1_r = 0.0f32;
    let mut hp2_r = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr_f;
        let metal = tr808_metallic(t);
        let raw_l = metal * 0.58 + lcg_noise(&mut seed_l) * 0.42;
        let raw_r = metal * 0.58 + lcg_noise(&mut seed_r) * 0.42;
        hp1_l += 0.52 * (raw_l - hp1_l);
        let h1_l = raw_l - hp1_l;
        hp2_l += 0.40 * (h1_l - hp2_l);
        let out_l = h1_l - hp2_l;

        hp1_r += 0.52 * (raw_r - hp1_r);
        let h1_r = raw_r - hp1_r;
        hp2_r += 0.40 * (h1_r - hp2_r);
        let out_r = h1_r - hp2_r;

        let env = (-t * 8.8).exp();
        left.push((out_l * 1.55).tanh() * env * 0.52);
        right.push((out_r * 1.55).tanh() * env * 0.52);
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
        let s = ((TAU * 480.0 * t).sin() * 0.55
            + (TAU * 1_650.0 * t).sin() * 0.35
            + (TAU * 3_400.0 * t).sin() * 0.18 * (-t * 200.0).exp())
            * (-t * 92.0).exp()
            * 0.78;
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
    let sr_f = sr as f32;
    let len = (sr_f * 0.45) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    let freq = 261.6256f32; // C4 (MIDI 60)
    let dt_l = freq / sr_f;
    let dt_r = (freq * 1.0045) / sr_f;
    let mut lad_l = NonlinearLadderFilter::default();
    let mut lad_r = NonlinearLadderFilter::default();
    for i in 0..len {
        let t = i as f32 / sr_f;
        let saw_l = blep_saw((freq * t).fract(), dt_l);
        let saw_r = blep_saw((freq * 1.0045 * t).fract(), dt_r);
        let cutoff = 320.0 + 4_600.0 * (-t * 13.0).exp();
        let fl = lad_l.process(saw_l, cutoff, 0.58, 1.8, sr_f);
        let fr = lad_r.process(saw_r, cutoff, 0.58, 1.8, sr_f);
        let env = (t / 0.003).min(1.0) * (-t * 6.2).exp();
        left.push(fl * env * 0.72);
        right.push(fr * env * 0.72);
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
    let sr_f = sr as f32;
    let len = (sr_f * 0.85) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    // Warm C minor 9 chord (C4, Eb4, G4, Bb4, D5) with bandlimited PolyBLEP saws & 24dB ladder
    let freqs = [261.6256f32, 311.127, 391.995, 466.164, 587.33];
    let mut lad_l = NonlinearLadderFilter::default();
    let mut lad_r = NonlinearLadderFilter::default();
    for i in 0..len {
        let t = i as f32 / sr_f;
        let mut sl = 0.0f32;
        let mut sr_v = 0.0f32;
        for (idx, &f) in freqs.iter().enumerate() {
            let detune = 1.0 + (idx as f32 - 2.0) * 0.0028;
            let fl_hz = f * detune;
            let fr_hz = f / detune;
            sl += blep_saw((fl_hz * t).fract(), fl_hz / sr_f);
            sr_v += blep_saw((fr_hz * t).fract(), fr_hz / sr_f);
        }
        sl /= freqs.len() as f32;
        sr_v /= freqs.len() as f32;
        let cutoff = 380.0 + 3_900.0 * (-t * 8.5).exp();
        let yl = lad_l.process(sl, cutoff, 0.36, 1.45, sr_f);
        let yr = lad_r.process(sr_v, cutoff, 0.36, 1.45, sr_f);
        let env = (t / 0.005).min(1.0) * (-t * 4.0).exp();
        left.push(yl * env * 0.78);
        right.push(yr * env * 0.78);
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

/// Lush wide minor-9th tape chord wash for ambient, dub, and lo-fi broadcasts.
fn build_bunker_chord_wash() -> SampleData {
    let sr = SAMPLE_RATE;
    let len = (sr as f32 * 2.2) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    // C minor 9 open voicing: C3, G3, Bb3, D4, Eb4, G4
    let freqs = [130.81f32, 196.00, 233.08, 293.66, 311.13, 392.00];
    let mut lp_l = 0.0f32;
    let mut lp_r = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let wow = 1.0 + 0.0022 * (TAU * 0.48 * t).sin();
        let mut sl = 0.0f32;
        let mut sr_v = 0.0f32;
        for (idx, &f) in freqs.iter().enumerate() {
            let det = 1.0 + (idx as f32 - 2.5) * 0.0018;
            let ph_l = TAU * f * det * wow * t;
            let ph_r = TAU * f / det * wow * t + 0.7;
            sl += ph_l.sin() * 0.7 + (ph_l * 2.0).sin() * 0.2;
            sr_v += ph_r.sin() * 0.7 + (ph_r * 2.0).sin() * 0.2;
        }
        sl /= freqs.len() as f32;
        sr_v /= freqs.len() as f32;
        let alpha = (0.04 + 0.14 * (-t * 1.4).exp()).clamp(0.02, 0.25);
        lp_l += alpha * (sl - lp_l);
        lp_r += alpha * (sr_v - lp_r);
        let attack = (t / 0.18).min(1.0);
        let tail = (-t * 1.15).exp();
        let fade_end = ((len - i) as f32 / (sr as f32 * 0.06)).min(1.0);
        let env = attack * tail * fade_end;
        left.push(lp_l * env * 0.85);
        right.push(lp_r * env * 0.85);
    }
    SampleData {
        name: "bunker-chord-wash".to_string(),
        sample_rate: sr,
        root_pitch: 60,
        source: "builtin".to_string(),
        left,
        right,
    }
}

/// Woody kalimba / thumb-piano resonant pluck (pitched C4 = MIDI 60).
fn build_kalimba_pluck() -> SampleData {
    let sr = SAMPLE_RATE;
    let len = (sr as f32 * 0.95) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    let f = 261.6256f32;
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let fundamental = (TAU * f * t).sin() * (-t * 4.2).exp();
        let tine2 = (TAU * f * 2.98 * t).sin() * (-t * 16.0).exp() * 0.32;
        let click = (TAU * f * 6.2 * t).sin() * (-t * 68.0).exp() * 0.18;
        let atk = (t / 0.002).min(1.0);
        let s = (fundamental + tine2 + click) * atk * 0.72;
        let pan_l = 0.85 + 0.15 * (TAU * 2.1 * t).sin();
        left.push(s * pan_l);
        right.push(s * (1.7 - pan_l));
    }
    SampleData {
        name: "kalimba-pluck".to_string(),
        sample_rate: sr,
        root_pitch: 60,
        source: "builtin".to_string(),
        left,
        right,
    }
}

/// Ethereal Mellotron-style vocal tape choir swell (pitched C4 = MIDI 60).
fn build_tape_choir() -> SampleData {
    let sr = SAMPLE_RATE;
    let len = (sr as f32 * 1.9) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    let f = 261.6256f32;
    let mut seed = 0x5441_5045u32;
    let mut breath_lp = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let vib = 1.0 + 0.0035 * (TAU * 4.6 * t).sin();
        let h1 = (TAU * f * vib * t).sin() * 0.55;
        let h2 = (TAU * f * 2.0 * vib * t).sin() * 0.30;
        let h3 = (TAU * f * 3.0 * vib * t).sin() * 0.18;
        let h4 = (TAU * f * 4.0 * vib * t).sin() * 0.08;
        let breath = lcg_noise(&mut seed);
        breath_lp += 0.12 * (breath - breath_lp);
        let atk = (t / 0.28).min(1.0);
        let rel = ((len - i) as f32 / (sr as f32 * 0.35)).min(1.0);
        let env = atk * rel;
        let l = (h1 + h2 + h3 + breath_lp * 0.06) * env * 0.62;
        let r = (h1 + h2 * 0.92 + h4 + breath_lp * 0.06) * env * 0.62;
        left.push(l);
        right.push(r);
    }
    SampleData {
        name: "tape-choir".to_string(),
        sample_rate: sr,
        root_pitch: 60,
        source: "builtin".to_string(),
        left,
        right,
    }
}

/// Distant bunker sonar / submarine radio beacon ping (pitched C5 = MIDI 72).
fn build_sonar_ping() -> SampleData {
    let sr = SAMPLE_RATE;
    let len = (sr as f32 * 1.6) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    let f = 523.2511f32;
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let atk = (t / 0.005).min(1.0);
        let ping = (TAU * f * t).sin() * (-t * 2.8).exp()
            + (TAU * f * 2.005 * t).sin() * (-t * 7.5).exp() * 0.22;
        // Subtle stereo delay reflection inside the sample
        let echo = if t > 0.28 {
            (TAU * f * (t - 0.28)).sin() * (-(t - 0.28) * 3.0).exp() * 0.32
        } else {
            0.0
        };
        left.push((ping * atk + echo * 0.5) * 0.52);
        right.push((ping * atk * 0.75 + echo) * 0.52);
    }
    SampleData {
        name: "sonar-ping".to_string(),
        sample_rate: sr,
        root_pitch: 72,
        source: "builtin".to_string(),
        left,
        right,
    }
}

/// Soft dusty vinyl / sand shaker for organic lo-fi & ambient micro-grooves.
fn build_shaker_dust() -> SampleData {
    let sr = SAMPLE_RATE;
    let len = (sr as f32 * 0.14) as usize;
    let mut left = Vec::with_capacity(len);
    let mut right = Vec::with_capacity(len);
    let mut seed_l = 0x7171_8282u32;
    let mut seed_r = 0x9393_A4A4u32;
    let mut lp_l = 0.0f32;
    let mut lp_r = 0.0f32;
    let mut hp_l = 0.0f32;
    let mut hp_r = 0.0f32;
    for i in 0..len {
        let t = i as f32 / sr as f32;
        let nl = lcg_noise(&mut seed_l);
        let nr = lcg_noise(&mut seed_r);
        lp_l += 0.45 * (nl - lp_l);
        hp_l += 0.15 * (lp_l - hp_l);
        lp_r += 0.45 * (nr - lp_r);
        hp_r += 0.15 * (lp_r - hp_r);
        let env = (t / 0.018).min(1.0) * (-t * 28.0).exp();
        left.push((lp_l - hp_l) * env * 0.36);
        right.push((lp_r - hp_r) * env * 0.36);
    }
    SampleData {
        name: "shaker-dust".to_string(),
        sample_rate: sr,
        root_pitch: 44,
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

    #[test]
    fn catmull_rom_interpolation_accurately_reconstructs_curved_waveform() {
        let sr = 44_100u32;
        let freq = 1_102.5f32; // ~40 samples per cycle, strong curvature between samples
        let frames = 256usize;
        let left: Vec<f32> = (0..frames)
            .map(|i| (TAU * freq * i as f32 / sr as f32).sin())
            .collect();
        let sample = SampleData {
            name: "sine-test".to_string(),
            sample_rate: sr,
            root_pitch: 69,
            source: "test".to_string(),
            right: left.clone(),
            left,
        };

        let mut max_cubic_err = 0.0f32;
        let mut max_lin_err = 0.0f32;
        for step in 10..200 {
            let pos = step as f64 + 0.37;
            let expected = (TAU * freq * pos as f32 / sr as f32).sin();
            let (interp_l, _) = sample.sample_at(pos).expect("valid sample");
            let lin = sample.left[step] + (sample.left[step + 1] - sample.left[step]) * 0.37;
            max_cubic_err = max_cubic_err.max((interp_l - expected).abs());
            max_lin_err = max_lin_err.max((lin - expected).abs());
        }
        assert!(
            max_cubic_err < 0.0005,
            "expected Catmull-Rom error < 5e-4, got {max_cubic_err}"
        );
        assert!(
            max_cubic_err < max_lin_err * 0.15,
            "expected Catmull-Rom ({max_cubic_err}) to significantly outperform linear ({max_lin_err})"
        );
    }
}
