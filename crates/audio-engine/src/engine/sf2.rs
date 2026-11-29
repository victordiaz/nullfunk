//! Pure-safe-Rust SoundFont2 (`.sf2`) multi-sampled acoustic instrument engine powered by `rustysynth`.
//!
//! Auto-discovers `TimGM6mb.sf2` (or any `.sf2` in `NULLFUNK_SF2`, `./samples/`, or
//! `/usr/share/soundfonts/`) with graceful fallback if no SoundFont file is present.
//! Renders zero-allocation stereo audio directly into the NULLFUNK NF-01 Radio DSP bus
//! (with `rustysynth`'s built-in reverb/chorus disabled so our studio Dattorro plate,
//! tape wear, and SSL bus compressor unify all acoustic & synth voices).

use rustysynth::{SoundFont, Synthesizer, SynthesizerSettings};
#[cfg(not(target_arch = "wasm32"))]
use std::fs::File;
use std::io::Cursor;
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};
use std::sync::Arc;

const MAX_SCRATCH_FRAMES: usize = 4096;

#[derive(Debug, Clone, Copy)]
struct ActiveGate {
    channel: i32,
    pitch: i32,
    remaining_sec: f32,
}

pub struct Sf2Engine {
    synth: Synthesizer,
    channel_program: [u16; 16],
    active_gates: Vec<ActiveGate>,
    scratch_l: Vec<f32>,
    scratch_r: Vec<f32>,
}

impl Sf2Engine {
    /// Try loading a SoundFont2 bank from `NULLFUNK_SF2`, `./samples/`, `labs/audio-engine/samples/`,
    /// or system soundfont directories. Returns `None` gracefully if unavailable (always `None` on wasm32).
    pub fn try_load_default(sample_rate: u32) -> Option<Self> {
        #[cfg(target_arch = "wasm32")]
        {
            let _ = sample_rate;
            None
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = discover_sf2_path()?;
            Self::from_path(&path, sample_rate).ok()
        }
    }

    /// Load a SoundFont2 bank directly from in-memory bytes (works on native, WASM, and Android).
    #[allow(dead_code)]
    pub fn from_bytes(bytes: &[u8], sample_rate: u32) -> Result<Self, String> {
        let mut cursor = Cursor::new(bytes);
        let sound_font =
            Arc::new(SoundFont::new(&mut cursor).map_err(|e| format!("parse sf2: {e}"))?);
        Self::from_sound_font(&sound_font, sample_rate)
    }

    /// Load a specific `.sf2` SoundFont file.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_path(path: &Path, sample_rate: u32) -> Result<Self, String> {
        let mut file = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
        let sound_font =
            Arc::new(SoundFont::new(&mut file).map_err(|e| format!("parse sf2: {e}"))?);
        Self::from_sound_font(&sound_font, sample_rate)
    }

    fn from_sound_font(sound_font: &Arc<SoundFont>, sample_rate: u32) -> Result<Self, String> {
        let mut settings = SynthesizerSettings::new(sample_rate.clamp(16_000, 192_000) as i32);
        settings.enable_reverb_and_chorus = false;
        let synth =
            Synthesizer::new(sound_font, &settings).map_err(|e| format!("init synth: {e}"))?;

        Ok(Self {
            synth,
            channel_program: [u16::MAX; 16],
            active_gates: Vec::with_capacity(64),
            scratch_l: vec![0.0; MAX_SCRATCH_FRAMES],
            scratch_r: vec![0.0; MAX_SCRATCH_FRAMES],
        })
    }

    /// Trigger a multi-sampled GM SoundFont note on a MIDI channel (`0..=15`, avoiding ch 9 for tonal).
    #[allow(clippy::too_many_arguments)]
    pub fn note_on(
        &mut self,
        channel: u8,
        bank: u8,
        program: u8,
        pitch: u8,
        velocity: u8,
        gate_sec: Option<f32>,
        pan: f32,
        volume: f32,
    ) {
        let ch = (channel & 0x0F) as usize;
        let ch_i = ch as i32;
        let key_prog = (u16::from(bank) << 8) | u16::from(program & 0x7F);
        if self.channel_program[ch] != key_prog {
            // CC 0 = Bank Select MSB, 0xC0 = Program Change
            self.synth
                .process_midi_message(ch_i, 0xB0, 0, i32::from(bank & 0x7F));
            self.synth
                .process_midi_message(ch_i, 0xC0, i32::from(program & 0x7F), 0);
            self.channel_program[ch] = key_prog;
        }
        // CC 7 = Channel Volume, CC 10 = Pan
        let cc_vol = ((volume.clamp(0.0, 1.4) / 1.4) * 127.0).round() as i32;
        let cc_pan = (((pan.clamp(-1.0, 1.0) + 1.0) * 0.5) * 127.0).round() as i32;
        self.synth
            .process_midi_message(ch_i, 0xB0, 7, cc_vol.clamp(1, 127));
        self.synth
            .process_midi_message(ch_i, 0xB0, 10, cc_pan.clamp(0, 127));

        let p = i32::from(pitch.min(127));
        let v = i32::from(velocity.clamp(1, 127));
        self.synth.note_on(ch_i, p, v);

        if let Some(gate) = gate_sec {
            // Replace any existing gate on the same (ch, pitch)
            if let Some(existing) = self
                .active_gates
                .iter_mut()
                .find(|g| g.channel == ch_i && g.pitch == p)
            {
                existing.remaining_sec = gate.max(0.02);
            } else if self.active_gates.len() < 128 {
                self.active_gates.push(ActiveGate {
                    channel: ch_i,
                    pitch: p,
                    remaining_sec: gate.max(0.02),
                });
            }
        }
    }

    pub fn note_off(&mut self, channel: u8, pitch: u8) {
        let ch_i = i32::from(channel & 0x0F);
        let p = i32::from(pitch.min(127));
        self.synth.note_off(ch_i, p);
        self.active_gates
            .retain(|g| !(g.channel == ch_i && g.pitch == p));
    }

    #[allow(dead_code)]
    pub fn note_off_all(&mut self) {
        self.synth.note_off_all(false);
        self.active_gates.clear();
    }

    /// Immediately stop all sounding SoundFont voices (used on station switch to prevent lingering tails).
    pub fn stop_all_immediate(&mut self) {
        self.synth.note_off_all(true);
        self.active_gates.clear();
    }

    /// Advance active note gates and render stereo SoundFont audio into `scratch_l/r`.
    /// Returns slices `(left, right)` of length `frames.min(MAX_SCRATCH_FRAMES)`.
    pub fn render_block(&mut self, frames: usize, dt_block_sec: f32) -> (&[f32], &[f32]) {
        let n = frames.min(MAX_SCRATCH_FRAMES);
        // Release any notes whose gate elapsed
        let mut i = 0;
        while i < self.active_gates.len() {
            self.active_gates[i].remaining_sec -= dt_block_sec;
            if self.active_gates[i].remaining_sec <= 0.0 {
                let g = self.active_gates.swap_remove(i);
                self.synth.note_off(g.channel, g.pitch);
            } else {
                i += 1;
            }
        }
        self.synth
            .render(&mut self.scratch_l[..n], &mut self.scratch_r[..n]);
        (&self.scratch_l[..n], &self.scratch_r[..n])
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn discover_sf2_path() -> Option<PathBuf> {
    if let Ok(env_path) = std::env::var("NULLFUNK_SF2") {
        let p = PathBuf::from(env_path.trim());
        if p.is_file() {
            return Some(p);
        }
    }
    let candidates = [
        PathBuf::from("samples/TimGM6mb.sf2"),
        PathBuf::from("labs/audio-engine/samples/TimGM6mb.sf2"),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("samples/TimGM6mb.sf2"),
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../labs/audio-engine/samples/TimGM6mb.sf2"),
        PathBuf::from("/usr/share/soundfonts/GeneralUser.sf2"),
        PathBuf::from("/usr/share/soundfonts/FluidR3_GM.sf2"),
        PathBuf::from("/usr/share/sounds/sf2/FluidR3_GM.sf2"),
    ];
    candidates.into_iter().find(|c| c.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_timgm6mb_and_renders_nonzero_acoustic_jazz_chord() {
        let Some(mut sf2) = Sf2Engine::try_load_default(44_100) else {
            panic!("Expected TimGM6mb.sf2 to be discoverable in samples/");
        };
        // Play a warm GM Rhodes EP (program 4) + Acoustic Upright Bass (program 32)
        sf2.note_on(0, 0, 32, 45, 100, Some(0.4), 0.0, 1.0); // Upright Bass A2
        sf2.note_on(1, 0, 4, 60, 92, Some(0.4), -0.15, 1.0); // Rhodes C4
        sf2.note_on(1, 0, 4, 64, 88, Some(0.4), 0.15, 1.0); // Rhodes E4
        sf2.note_on(1, 0, 4, 67, 85, Some(0.4), 0.25, 1.0); // Rhodes G4

        let (l, r) = sf2.render_block(2048, 2048.0 / 44_100.0);
        let peak_l = l.iter().fold(0.0f32, |a, &v| a.max(v.abs()));
        let peak_r = r.iter().fold(0.0f32, |a, &v| a.max(v.abs()));
        assert!(l.iter().all(|v| v.is_finite()) && r.iter().all(|v| v.is_finite()));
        assert!(
            peak_l > 0.01 && peak_r > 0.01,
            "expected audible SoundFont2 output, got peak_l={peak_l}, peak_r={peak_r}"
        );
    }
}
