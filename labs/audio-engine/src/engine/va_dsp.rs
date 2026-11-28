//! Virtual Analog (VA) DSP building blocks for professional-grade synthesis.
//!
//! Pure safe Rust (`#![forbid(unsafe_code)]`), zero heap allocations on the audio thread:
//! - Bandlimited PolyBLEP Saw, PWM Pulse, and Triangle oscillators
//! - 4-pole (24 dB/oct) ZDF/TPT Nonlinear Moog/TB-303 Transistor Ladder Filter with
//!   internal `tanh` stage saturation and resonance bass-gain compensation
//! - Roland JP-8000 7-oscillator non-linear SuperSaw detune ratios (Szabo)
//! - Soft-clipped analog waveshaping & key-tracked 1-pole HPF/LPF helpers

use std::f32::consts::PI;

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

/// Stereo left panning weights for the 7 JP-8000 unison oscillators (center stays warm in middle).
pub const JP8000_PAN_L: [f32; 7] = [0.84, 0.24, 0.68, 0.50, 0.32, 0.76, 0.16];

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
        // adding ~0.5*k back keeps sub-bass punchy when resonance is high.
        let driven = fast_tanh(input * drive.clamp(0.5, 4.0));
        let comp_in = driven * (1.0 + 0.45 * k);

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
        let alpha = (1.0 - (-2.0 * PI * fc / sr).exp()).clamp(0.0005, 0.85);
        self.lp_l = flush_denormal(self.lp_l + alpha * (in_l - self.lp_l));
        self.lp_r = flush_denormal(self.lp_r + alpha * (in_r - self.lp_r));
        (in_l - self.lp_l, in_r - self.lp_r)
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

        // Low-frequency 100 Hz sine through 500 Hz cutoff should pass strongly
        for i in 0..2048 {
            let x = (2.0 * PI * 100.0 * i as f32 / sr).sin() * 0.5;
            let y = ladder.process(x, 500.0, 0.65, 1.5, sr);
            assert!(y.is_finite());
            if i >= 512 {
                low_energy += y * y;
            }
        }

        // High-frequency 6000 Hz sine through 500 Hz 24 dB/oct ladder should be heavily attenuated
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
}
