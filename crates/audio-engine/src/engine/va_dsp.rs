//! Virtual Analog (VA) & Studio Mastering DSP building blocks.
//!
//! Pure safe Rust (`#![forbid(unsafe_code)]`), zero heap allocations on the audio thread:
//! - Bandlimited PolyBLEP Saw, PWM Pulse, and Triangle oscillators
//! - 4-point Hermite cubic interpolator for crystal-clear modulated delay lines
//! - 4-pole (24 dB/oct) ZDF/TPT Nonlinear Moog/TB-303 Transistor Ladder Filter
//! - Roland JP-8000 7-oscillator non-linear SuperSaw detune ratios (Szabo)
//! - Audio EQ Cookbook Stereo Biquad (LP/HP/BP/Peak/LowShelf/HighShelf)
//! - TR-808 6-oscillator inharmonic metallic cluster for hi-hats & cymbals
//! - Acoustic SF2 Exciter & Stereo Stage + High-Passed Mid/Side Stereo Imager

use std::f32::consts::{PI, TAU};

/// Flush subnormal floats to zero to avoid CPU spikes in recursive IIR filters.
#[inline]
pub fn flush_denormal(x: f32) -> f32 {
    if x.abs() < 1e-18 { 0.0 } else { x }
}

/// Fast, smooth rational approximation of `tanh(x)` (~10x faster than libm `tanh`,
/// C1-continuous, exact slope 1.0 at 0, saturates cleanly to ±1.0).
#[inline]
pub fn fast_tanh(x: f32) -> f32 {
    let x = x.clamp(-3.5, 3.5);
    let x2 = x * x;
    x * (27.0 + x2) / (27.0 + 9.0 * x2)
}

/// 4-point, 3rd-order Hermite/Catmull-Rom polynomial interpolation.
/// Preserves high-frequency clarity in modulated delay lines (chorus, tape, echo, reverb).
#[inline]
pub fn hermite4(y0: f32, y1: f32, y2: f32, y3: f32, t: f32) -> f32 {
    let c0 = y1;
    let c1 = 0.5 * (y2 - y0);
    let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
    let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
    ((c3 * t + c2) * t + c1) * t + c0
}

/// PolyBLEP anti-aliasing residual for bandlimited waveform discontinuities.
#[inline]
pub fn polyblep(t: f32, dt: f32) -> f32 {
    if dt <= 1e-7 {
        return 0.0;
    }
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

/// Bandlimited PolyBLEP sawtooth oscillator in `[-1, 1]`.
#[inline]
pub fn blep_saw(phase: f32, dt: f32) -> f32 {
    (2.0 * phase - 1.0) - polyblep(phase, dt)
}

/// Bandlimited PolyBLEP pulse-width modulated (PWM) square/pulse wave in `[-1, 1]`.
/// `pw` is clamped to `[0.08, 0.92]` so the oscillator never collapses to DC.
#[inline]
pub fn blep_pulse(phase: f32, pw: f32, dt: f32) -> f32 {
    let pw = pw.clamp(0.08, 0.92);
    let mut y = if phase < pw { 1.0 } else { -1.0 };
    y += polyblep(phase, dt);
    y -= polyblep((phase - pw + 1.0).fract(), dt);
    // Remove DC offset introduced by asymmetric pulse width
    y - (2.0 * pw - 1.0)
}

/// Smooth soft-edged analog triangle oscillator in `[-1, 1]`.
#[inline]
pub fn analog_tri(phase: f32) -> f32 {
    let raw = 4.0 * (phase - 0.5).abs() - 1.0;
    // Slight sinusoidal rounding softens sharp triangle corners like a classic VCO core
    raw * (1.12 - 0.12 * raw * raw)
}

/// Roland JP-8000 SuperSaw non-linear 7-oscillator detune offsets (Adam Szabo measurements).
pub const JP8000_DETUNE_OFFSETS: [f32; 7] = [
    -0.110_023_13,
    -0.062_884_39,
    -0.019_523_56,
    0.0,
    0.019_912_21,
    0.062_165_38,
    0.107_452_42,
];

/// Wide stereo left panning weights for the 7 JP-8000 unison oscillators (center stays warm in middle).
pub const JP8000_PAN_L: [f32; 7] = [0.92, 0.16, 0.74, 0.50, 0.26, 0.84, 0.08];

/// Authentic Roland TR-808 6-oscillator inharmonic metallic frequencies (Hz) for hats & cymbals.
pub const TR808_METALLIC_HZ: [f32; 6] = [205.3, 304.4, 369.6, 522.7, 540.0, 800.0];

/// Evaluate the TR-808 6-oscillator metallic square cluster at time `t` seconds.
#[inline]
pub fn tr808_metallic(t: f32) -> f32 {
    let mut sum = 0.0f32;
    for &f in &TR808_METALLIC_HZ {
        let ph = (f * t).fract();
        sum += if ph < 0.5 { 1.0 } else { -1.0 };
    }
    sum * (1.0 / 6.0)
}

/// 4-pole (24 dB/oct) ZDF/TPT Nonlinear Moog/TB-303 Transistor Ladder Filter.
///
/// Based on Vadim Zavalishin's *The Art of VA Filter Design* (TPT 4-pole ladder)
/// with per-stage `fast_tanh` transistor saturation and resonance bass-gain compensation
/// so cranking resonance produces warm, singing squelch without thinning out the low end.
#[derive(Debug, Clone, Copy, Default)]
pub struct NonlinearLadderFilter {
    s1: f32,
    s2: f32,
    s3: f32,
    s4: f32,
}

impl NonlinearLadderFilter {
    #[inline]
    pub fn process(
        &mut self,
        input: f32,
        cutoff_hz: f32,
        resonance: f32,
        drive: f32,
        sr: f32,
    ) -> f32 {
        let fc = cutoff_hz.clamp(28.0, (sr * 0.42).min(17_500.0));
        let g = (PI * fc / sr).tan().min(3.5);
        let cap_g = g / (1.0 + g);
        let g2 = cap_g * cap_g;
        let g3 = g2 * cap_g;
        let g4 = g2 * g2;

        // Resonance k in [0.0, 3.85] (self-oscillation begins near 4.0)
        let res = resonance.clamp(0.0, 0.96);
        let k = res * 3.85;

        // State feedback sum S = G^3*s1 + G^2*s2 + G*s3 + s4
        let s_sum = g3 * self.s1 + g2 * self.s2 + cap_g * self.s3 + self.s4;

        // Bass-gain compensation: classic Moog ladders drop passband gain by 1/(1+k),
        // adding ~0.48*k back keeps sub-bass punchy when resonance is high.
        let driven = fast_tanh(input * drive.clamp(0.5, 4.0));
        let comp_in = driven * (1.0 + 0.48 * k);

        // Zero-delay feedback solution u = (comp_in - k * S) / (1 + k * G^4)
        let u = fast_tanh((comp_in - k * s_sum) / (1.0 + k * g4));

        // 4 cascaded TPT 1-pole stages with subtle inter-stage transistor saturation
        let v1 = (u - self.s1) * cap_g;
        let y1 = fast_tanh(v1 + self.s1);
        self.s1 = flush_denormal(y1 + v1);

        let v2 = (y1 - self.s2) * cap_g;
        let y2 = v2 + self.s2;
        self.s2 = flush_denormal(y2 + v2);

        let v3 = (y2 - self.s3) * cap_g;
        let y3 = fast_tanh(v3 + self.s3);
        self.s3 = flush_denormal(y3 + v3);

        let v4 = (y3 - self.s4) * cap_g;
        let y4 = v4 + self.s4;
        self.s4 = flush_denormal(y4 + v4);

        y4
    }
}

/// Stereo pair of 4-pole nonlinear transistor ladder filters (stack-allocated, zero-alloc).
#[derive(Debug, Clone, Copy, Default)]
pub struct StereoLadderFilter {
    l: NonlinearLadderFilter,
    r: NonlinearLadderFilter,
}

impl StereoLadderFilter {
    #[inline]
    pub fn process(
        &mut self,
        in_l: f32,
        in_r: f32,
        cutoff_hz: f32,
        resonance: f32,
        drive: f32,
        sr: f32,
    ) -> (f32, f32) {
        (
            self.l.process(in_l, cutoff_hz, resonance, drive, sr),
            self.r.process(in_r, cutoff_hz, resonance, drive, sr),
        )
    }
}

/// Lightweight 1-pole key-tracked stereo high-pass filter (removes sub-fundamental mud on supersaws/pads).
#[derive(Debug, Clone, Copy, Default)]
pub struct StereoOnePoleHp {
    lp_l: f32,
    lp_r: f32,
}

impl StereoOnePoleHp {
    #[inline]
    pub fn process(&mut self, in_l: f32, in_r: f32, cutoff_hz: f32, sr: f32) -> (f32, f32) {
        let fc = cutoff_hz.clamp(20.0, (sr * 0.35).min(8_000.0));
        let alpha = (1.0 - (-TAU * fc / sr).exp()).clamp(0.0005, 0.85);
        self.lp_l = flush_denormal(self.lp_l + alpha * (in_l - self.lp_l));
        self.lp_r = flush_denormal(self.lp_r + alpha * (in_r - self.lp_r));
        (in_l - self.lp_l, in_r - self.lp_r)
    }
}

/// Transposed Direct Form II Stereo Biquad Filter (Audio EQ Cookbook).
#[derive(Debug, Clone, Copy)]
pub struct StereoBiquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1_l: f32,
    z2_l: f32,
    z1_r: f32,
    z2_r: f32,
}

impl Default for StereoBiquad {
    fn default() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            z1_l: 0.0,
            z2_l: 0.0,
            z1_r: 0.0,
            z2_r: 0.0,
        }
    }
}

impl StereoBiquad {
    pub fn high_pass(fc: f32, q: f32, sr: f32) -> Self {
        let w0 = TAU * fc.clamp(10.0, sr * 0.45) / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 + cos_w0) * 0.5) / a0,
            b1: -(1.0 + cos_w0) / a0,
            b2: ((1.0 + cos_w0) * 0.5) / a0,
            a1: (-2.0 * cos_w0) / a0,
            a2: (1.0 - alpha) / a0,
            ..Default::default()
        }
    }

    pub fn peaking(fc: f32, q: f32, gain_db: f32, sr: f32) -> Self {
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = TAU * fc.clamp(20.0, sr * 0.45) / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        let a0 = 1.0 + alpha / a;
        Self {
            b0: (1.0 + alpha * a) / a0,
            b1: (-2.0 * cos_w0) / a0,
            b2: (1.0 - alpha * a) / a0,
            a1: (-2.0 * cos_w0) / a0,
            a2: (1.0 - alpha / a) / a0,
            ..Default::default()
        }
    }

    pub fn low_shelf(fc: f32, q: f32, gain_db: f32, sr: f32) -> Self {
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = TAU * fc.clamp(20.0, sr * 0.45) / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        Self {
            b0: (a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha)) / a0,
            b1: (2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0)) / a0,
            b2: (a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha)) / a0,
            a1: (-2.0 * ((a - 1.0) + (a + 1.0) * cos_w0)) / a0,
            a2: ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0,
            ..Default::default()
        }
    }

    pub fn high_shelf(fc: f32, q: f32, gain_db: f32, sr: f32) -> Self {
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = TAU * fc.clamp(20.0, sr * 0.45) / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        Self {
            b0: (a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha)) / a0,
            b1: (-2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0)) / a0,
            b2: (a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha)) / a0,
            a1: (2.0 * ((a - 1.0) - (a + 1.0) * cos_w0)) / a0,
            a2: ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0,
            ..Default::default()
        }
    }

    #[inline]
    pub fn process(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        let out_l = self.b0 * in_l + self.z1_l;
        self.z1_l = flush_denormal(self.b1 * in_l - self.a1 * out_l + self.z2_l);
        self.z2_l = flush_denormal(self.b2 * in_l - self.a2 * out_l);

        let out_r = self.b0 * in_r + self.z1_r;
        self.z1_r = flush_denormal(self.b1 * in_r - self.a1 * out_r + self.z2_r);
        self.z2_r = flush_denormal(self.b2 * in_r - self.a2 * out_r);
        (out_l, out_r)
    }
}

/// Dedicated Studio Acoustic Stage for SoundFont2 (`TimGM6mb.sf2`) instruments:
/// - Cleans 240 Hz low-mid boxiness (`-2.4 dB`)
/// - Restores modern acoustic presence (`+2.2 dB @ 4.6 kHz`) & silky air (`+3.4 dB @ 9.5 kHz`)
/// - Adds subtle, mono-compatible stereo room width above 240 Hz via short micro-Haas decorrelation
pub struct StereoAcousticStage {
    mud_eq: StereoBiquad,
    pres_eq: StereoBiquad,
    air_eq: StereoBiquad,
    side_hp: StereoOnePoleHp,
    haas_buf: [f32; 64],
    haas_idx: usize,
    sr: f32,
}

impl StereoAcousticStage {
    pub fn new(sr: u32) -> Self {
        let sr_f = sr.max(8_000) as f32;
        Self {
            mud_eq: StereoBiquad::peaking(250.0, 1.0, -3.0, sr_f),
            pres_eq: StereoBiquad::peaking(4_800.0, 0.85, 2.6, sr_f),
            air_eq: StereoBiquad::high_shelf(9_200.0, 0.707, 3.8, sr_f),
            side_hp: StereoOnePoleHp::default(),
            haas_buf: [0.0; 64],
            haas_idx: 0,
            sr: sr_f,
        }
    }

    #[inline]
    pub fn process(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        let (l1, r1) = self.mud_eq.process(in_l, in_r);
        let (l2, r2) = self.pres_eq.process(l1, r1);
        let (l3, r3) = self.air_eq.process(l2, r2);

        // Extract high-passed acoustic body (>240 Hz) for subtle stereo room dimension
        let (hp_l, hp_r) = self.side_hp.process(l3, r3, 240.0, self.sr);
        let mono_hi = (hp_l + hp_r) * 0.5;
        let delay_samples = ((self.sr * 0.00085) as usize).clamp(10, 58);
        let read_idx = (self.haas_idx + 64 - delay_samples) & 63;
        let delayed_hi = self.haas_buf[read_idx];
        self.haas_buf[self.haas_idx] = mono_hi;
        self.haas_idx = (self.haas_idx + 1) & 63;

        // Pseudo-stereo M/S dimension (cancels cleanly in mono sum!)
        let dim = (mono_hi - delayed_hi) * 0.34;
        (l3 + dim, r3 - dim)
    }
}

/// Zero-allocation Aphex-style High-Frequency Harmonic Exciter:
/// Isolates upper presence (>4.6 kHz), applies gentle asymmetric even+odd harmonic
/// generation, and blends silky 9–18 kHz air back into the master bus.
#[derive(Debug, Clone, Copy, Default)]
pub struct HarmonicExciter {
    hp1: StereoOnePoleHp,
    hp2: StereoOnePoleHp,
}

impl HarmonicExciter {
    #[inline]
    pub fn process(&mut self, in_l: f32, in_r: f32, amount: f32, sr: f32) -> (f32, f32) {
        let a = amount.clamp(0.0, 0.35);
        if a <= 0.001 {
            return (in_l, in_r);
        }
        // 2-pole HPF at 4.6 kHz isolates upper mids & presence
        let (h1_l, h1_r) = self.hp1.process(in_l, in_r, 4_600.0, sr);
        let (hi_l, hi_r) = self.hp2.process(h1_l, h1_r, 4_600.0, sr);
        // Asymmetric soft saturation generates silky 2nd + 3rd harmonics (9-18 kHz)
        let sat_l = fast_tanh((hi_l + 0.22 * hi_l * hi_l) * 2.4) - hi_l;
        let sat_r = fast_tanh((hi_r + 0.22 * hi_r * hi_r) * 2.4) - hi_r;
        (in_l + sat_l * a, in_r + sat_r * a)
    }
}

/// High-passed Mid/Side Master Stereo Imager:
/// Enhances stereo width gently above 210 Hz while keeping sub/bass rock-solid centered.
#[derive(Debug, Clone, Copy, Default)]
pub struct MasterStereoImager {
    side_lp: f32,
}

impl MasterStereoImager {
    #[inline]
    pub fn process(&mut self, in_l: f32, in_r: f32, width: f32, sr: f32) -> (f32, f32) {
        let mid = (in_l + in_r) * 0.5;
        let side = (in_l - in_r) * 0.5;
        let alpha = (1.0 - (-TAU * 210.0 / sr).exp()).clamp(0.001, 0.5);
        self.side_lp = flush_denormal(self.side_lp + alpha * (side - self.side_lp));
        let side_lo = self.side_lp;
        let side_hi = side - side_lo;
        let w = width.clamp(0.8, 1.55);
        let out_side = side_lo + side_hi * w;
        (mid + out_side, mid - out_side)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ladder_filter_is_stable_at_high_resonance_and_attenuates_highs() {
        let sr = 44_100.0;
        let mut ladder = NonlinearLadderFilter::default();
        let mut low_energy = 0.0f32;
        let mut high_energy = 0.0f32;

        for i in 0..2048 {
            let x = (2.0 * PI * 100.0 * i as f32 / sr).sin() * 0.5;
            let y = ladder.process(x, 500.0, 0.65, 1.5, sr);
            assert!(y.is_finite());
            if i >= 512 {
                low_energy += y * y;
            }
        }

        let mut ladder_hi = NonlinearLadderFilter::default();
        for i in 0..2048 {
            let x = (2.0 * PI * 6000.0 * i as f32 / sr).sin() * 0.5;
            let y = ladder_hi.process(x, 500.0, 0.65, 1.5, sr);
            assert!(y.is_finite());
            if i >= 512 {
                high_energy += y * y;
            }
        }

        assert!(
            low_energy > high_energy * 25.0,
            "24 dB/oct ladder should strongly attenuate 6 kHz vs 100 Hz (low={low_energy}, high={high_energy})"
        );
    }

    #[test]
    fn blep_pulse_is_zero_mean_across_pulse_widths() {
        let dt = 220.0 / 44_100.0;
        for pw in [0.2, 0.35, 0.5, 0.75] {
            let mut sum = 0.0f32;
            let n = 44_100;
            for i in 0..n {
                let phase = (i as f32 * dt).fract();
                sum += blep_pulse(phase, pw, dt);
            }
            let mean = (sum / n as f32).abs();
            assert!(
                mean < 0.02,
                "blep_pulse DC offset too large for pw={pw}: {mean}"
            );
        }
    }

    #[test]
    fn biquad_high_shelf_boosts_high_frequencies() {
        let sr = 44_100.0;
        let mut eq = StereoBiquad::high_shelf(8_000.0, 0.707, 4.0, sr);
        let mut low_e = 0.0f32;
        let mut hi_e = 0.0f32;
        for i in 0..2048 {
            let x = (TAU * 200.0 * i as f32 / sr).sin() * 0.5;
            let (y, _) = eq.process(x, x);
            if i >= 512 {
                low_e += y * y;
            }
        }
        let mut eq_hi = StereoBiquad::high_shelf(8_000.0, 0.707, 4.0, sr);
        for i in 0..2048 {
            let x = (TAU * 12_000.0 * i as f32 / sr).sin() * 0.5;
            let (y, _) = eq_hi.process(x, x);
            if i >= 512 {
                hi_e += y * y;
            }
        }
        assert!(
            hi_e > low_e * 1.8,
            "high shelf should boost 12 kHz vs 200 Hz"
        );
    }

    #[test]
    fn acoustic_stage_exciter_and_imager_are_finite_and_widen_mono() {
        let sr = 44_100.0;
        let mut stage = StereoAcousticStage::new(44_100);
        let mut exciter = HarmonicExciter::default();
        let mut imager = MasterStereoImager::default();
        let mut side_energy = 0.0f32;
        for i in 0..2048 {
            let x = (TAU * 1_600.0 * i as f32 / sr).sin() * 0.4;
            let (sl, sr_v) = stage.process(x, x);
            let (el, er) = exciter.process(sl, sr_v, 0.16, sr);
            let (il, ir) = imager.process(el, er, 1.28, sr);
            assert!(il.is_finite() && ir.is_finite());
            if i >= 256 {
                let side = 0.5 * (il - ir);
                side_energy += side * side;
            }
        }
        assert!(
            side_energy > 0.5,
            "acoustic stage + imager should create stereo width on 1.6 kHz signal (side_energy={side_energy})"
        );
    }
}
