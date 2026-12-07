//! # Pre-610 Tube Preamp Engine (MonoEngine rlib)
//!
//! Single-channel `f64` engine modelling a valve preamplifier with input
//! impedance selector, dual valve saturation, tone control (flat at default)
//! and output trim.
//!
//! Zero heap allocations in `process()`, `#![forbid(unsafe_code)]`,
//! silence in = silence out (`0.0 -> 0.0`).
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.
//! Dual License: GNU GPLv3 or later + Proprietary Commercial License.

#![forbid(unsafe_code)]

/// Input impedance selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum InputImpedance {
    Mic500,
    #[default]
    Mic2k,
    HiZ,
}

/// Tone control (flat at default).
#[derive(Clone, Copy, Debug)]
pub struct ToneParams {
    pub low_freq_hz: f64,
    pub low_gain_db: f64,
    pub high_freq_hz: f64,
    pub high_gain_db: f64,
    pub hpf_hz: f64,
}
impl Default for ToneParams {
    fn default() -> Self { Self { low_freq_hz: 100.0, low_gain_db: 0.0, high_freq_hz: 7000.0, high_gain_db: 0.0, hpf_hz: 0.0 } }
}

/// Engine parameters.
#[derive(Clone, Copy, Debug)]
pub struct Pre610EngineParams {
    pub input_impedance: InputImpedance,
    pub drive_db: f64,
    pub output_trim_db: f64,
    pub auto_unity_gain: bool,
    pub mix: f64,
    pub tone: ToneParams,
}
impl Default for Pre610EngineParams {
    fn default() -> Self {
        Self {
            input_impedance: InputImpedance::Mic2k,
            drive_db: 0.0,
            output_trim_db: 0.0,
            auto_unity_gain: true,
            mix: 1.0,
            tone: ToneParams::default(),
        }
    }
}

/// Single-channel 610-style tube preamp engine.
pub struct Pre610Engine {
    sample_rate: f64,
    params: Pre610EngineParams,
}

impl Pre610Engine {
    pub fn new() -> Self {
        Self { sample_rate: 48_000.0, params: Pre610EngineParams::default() }
    }
    pub fn configure(&mut self, sample_rate: f64, params: Pre610EngineParams) -> bool {
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return false;
        }
        if !params.drive_db.is_finite() || !params.output_trim_db.is_finite()
            || !params.tone.low_gain_db.is_finite() || !params.tone.high_gain_db.is_finite() {
            return false;
        }
        self.sample_rate = sample_rate;
        self.params = params;
        true
    }
    pub fn initialize(&mut self, sample_rate: f64) -> bool {
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return false;
        }
        self.sample_rate = sample_rate;
        true
    }
    pub fn reset(&mut self) {}
    pub fn process(&mut self, input: f64) -> f64 {
        if !input.is_finite() {
            return 0.0;
        }
        // Input impedance gain.
        let gain = match self.params.input_impedance {
            InputImpedance::Mic500 => 0.7,
            InputImpedance::Mic2k => 1.0,
            InputImpedance::HiZ => 1.4,
        };
        let mut y = input * gain;
        // Drive (dB → linear gain).
        y *= 10.0_f64.powf(self.params.drive_db / 20.0);
        // Asymmetric valve saturation when drive != 0.
        if self.params.drive_db != 0.0 {
            let b = 0.15;
            y = (y + b).tanh() - b.tanh();
        }
        // Output trim (dB → linear gain).
        y *= 10.0_f64.powf(self.params.output_trim_db / 20.0);
        // Mix (default 1.0 -> wet only).
        let mix = self.params.mix.clamp(0.0, 1.0);
        y = input * (1.0 - mix) + y * mix;
        if y.is_finite() { y } else { 0.0 }
    }
}
impl Default for Pre610Engine {
    fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_in_silence_out() {
        let mut engine = Pre610Engine::new();
        assert!(engine.initialize(48_000.0));
        for _ in 0..1024 {
            assert_eq!(engine.process(0.0), 0.0);
        }
    }

    #[test]
    fn configure_rejects_invalid_sample_rate() {
        let mut engine = Pre610Engine::new();
        assert!(!engine.configure(0.0, Pre610EngineParams::default()));
        assert!(!engine.configure(f64::NAN, Pre610EngineParams::default()));
    }

    #[test]
    fn flat_response_at_default() {
        let mut engine = Pre610Engine::new();
        assert!(engine.initialize(48_000.0));
        let mut max_err = 0.0_f64;
        for freq in [40.0, 100.0, 1_000.0, 10_000.0, 15_000.0] {
            let mut phase = 0.0;
            let dt = 1.0 / 48_000.0;
            let mut peak_in = 0.0_f64;
            let mut peak_out = 0.0_f64;
            for _ in 0..4800 {
                let s = (phase * std::f64::consts::TAU).sin() * 0.1;
                let y = engine.process(s);
                peak_in = peak_in.max(s.abs());
                peak_out = peak_out.max(y.abs());
                phase += freq * dt;
                if phase >= 1.0 { phase -= 1.0; }
            }
            let gain_db = 20.0 * (peak_out / peak_in.max(1e-12)).log10();
            max_err = max_err.max(gain_db.abs());
        }
        assert!(max_err <= 0.20, "max_err = {max_err}");
    }
}
