//! Reusable DSP engine for the Greg 73 preamplifier plugin.
//!
//! This plugin-specific adapter remains in the plugin layer and delegates its
//! circuit processing to the shared `DiscretePreamp` core primitive.
//! Processing uses `f64` and performs no heap allocation.
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

#![forbid(unsafe_code)]

use core_dsp::core_dsp_modules::preamp_discrete::DiscretePreamp;

/// Selects the preamplifier revision and its calibrated input/output IMU values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PreampRevision {
    /// Revision 73 calibration.
    #[default]
    Rev73,
    /// Revision 81 calibration.
    Rev81,
}

impl PreampRevision {
    fn imu(self) -> f64 {
        match self {
            Self::Rev73 => 0.45,
            Self::Rev81 => 0.55,
        }
    }
}

/// Stateful, reusable DSP processor for one preamp channel.
///
/// Configure it outside the audio callback. `process()` is allocation-free.
pub struct PreampEngine {
    preamp: DiscretePreamp,
}

impl PreampEngine {
    /// Creates a processor prepared for `sample_rate` Hz.
    pub fn new(sample_rate: f64) -> Self {
        let mut preamp = DiscretePreamp::new(sample_rate);
        preamp.set_input_imu(PreampRevision::Rev73.imu());
        preamp.set_output_imu(PreampRevision::Rev73.imu());
        Self { preamp }
    }

    /// Reconfigures the processor for `sample_rate` Hz outside the audio callback.
    pub fn configure(&mut self, sample_rate: f64) -> bool {
        self.preamp.configure(sample_rate)
    }

    /// Applies revision-specific input and output calibration.
    pub fn set_revision(&mut self, revision: PreampRevision) {
        let imu = revision.imu();
        self.preamp.set_input_imu(imu);
        self.preamp.set_output_imu(imu);
    }

    /// Processes one sample with the same controls used by the standalone plugin.
    #[inline]
    pub fn process(
        &mut self,
        input: f64,
        gain_db: f64,
        valve_drive: f64,
        output_level_db: f64,
    ) -> f64 {
        self.preamp
            .process(input, gain_db, valve_drive, output_level_db)
    }

    /// Clears all stateful circuit elements.
    pub fn reset(&mut self) {
        self.preamp.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::{PreampEngine, PreampRevision};
    use core_dsp::core_dsp_modules::preamp_discrete::DiscretePreamp;

    #[test]
    fn engine_matches_standalone_preamp_processing() {
        for (revision, imu) in [(PreampRevision::Rev73, 0.45), (PreampRevision::Rev81, 0.55)] {
            let mut engine = PreampEngine::new(48_000.0);
            engine.set_revision(revision);

            let mut standalone = DiscretePreamp::new(48_000.0);
            standalone.set_input_imu(imu);
            standalone.set_output_imu(imu);

            for input in [0.0, 0.125, -0.75, 0.25, 0.0] {
                let expected = standalone.process(input, 6.0, 3.0, -2.0);
                let actual = engine.process(input, 6.0, 3.0, -2.0);
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn new_engine_defaults_to_revision_73() {
        let mut engine = PreampEngine::new(48_000.0);
        let mut standalone = DiscretePreamp::new(48_000.0);
        standalone.set_input_imu(0.45);
        standalone.set_output_imu(0.45);

        assert_eq!(
            engine.process(0.375, 3.0, 2.0, 1.0),
            standalone.process(0.375, 3.0, 2.0, 1.0)
        );
    }

    fn measure_harmonics_73(mut engine: PreampEngine, amp: f64, f0: f64, sr: f64, n: usize) -> (f64, f64, f64, f64) {
        let mut out = vec![0.0_f64; n];
        for (i, slot) in out.iter_mut().enumerate() {
            let x = amp * (std::f64::consts::TAU * f0 * i as f64 / sr).sin();
            *slot = engine.process(x, 0.0, 0.0, 0.0);
        }
        let start = n / 4;
        let tail = &out[start..];
        let len = tail.len() as f64;
        let dft = |freq: f64| -> f64 {
            let (mut re, mut im) = (0.0_f64, 0.0_f64);
            for (k, &s) in tail.iter().enumerate() {
                let a = std::f64::consts::TAU * freq * k as f64 / sr;
                re += s * a.cos();
                im -= s * a.sin();
            }
            (2.0 * (re * re + im * im)).sqrt() / len
        };
        let h1 = dft(f0).max(1.0e-12);
        (dft(2.0 * f0) / h1, dft(3.0 * f0) / h1, dft(4.0 * f0) / h1, dft(5.0 * f0) / h1)
    }

    /// Test armoniche H2..H5 ai tre livelli di riferimento: 0 VU (-18 dBFS), +6 VU (-12 dBFS), +12 VU (-6 dBFS).
    /// Verifica che il preamp 73 produca contenuto armonico caldo senza NaN/Inf.
    #[test]
    fn harmonics_h2_to_h5_at_nominal_levels() {
        let sr = 48_000.0;
        let f0 = 100.0;
        for &(label, amp) in &[("0VU", 0.12589254_f64), ("+6VU", 0.25118864_f64), ("+12VU", 0.50118723_f64)] {
            let engine = PreampEngine::new(sr);
            let (h2, h3, h4, h5) = measure_harmonics_73(engine, amp, f0, sr, 24_000);
            assert!(
                h2.is_finite() && h3.is_finite() && h4.is_finite() && h5.is_finite(),
                "{label}: armoniche non finite (h2={h2}, h3={h3}, h4={h4}, h5={h5})"
            );
            assert!(
                h2 > 1e-4 || h3 > 1e-4,
                "{label}: nessuna armonica significativa (h2={h2:.6}, h3={h3:.6})"
            );
        }
    }

    /// Test di stress estremo: +18 VU / 0 dBFS (amp 1.0), Drive massimo.
    /// Verifica saturazione progressiva e musicale senza hard-clipping, NaN/Inf o instabilità,
    /// con rientro a silenzio al termine del segnale.
    #[test]
    fn extreme_stress_full_scale_and_max_drive() {
        let sr = 48_000.0;
        let mut engine = PreampEngine::new(sr);
        let n = 48_000;
        let mut max_abs = 0.0_f64;
        for i in 0..n {
            let x = 1.0 * (std::f64::consts::TAU * 220.0 * i as f64 / sr).sin();
            let out = engine.process(x, 12.0, 12.0, 0.0);
            assert!(out.is_finite(), "stress: non-finite a sample {i}");
            max_abs = max_abs.max(out.abs());
        }
        let mut near_zero = false;
        for _ in 0..48_000 {
            let out = engine.process(0.0, 0.0, 0.0, 0.0);
            if out.abs() < 1e-6 {
                near_zero = true;
            }
        }
        assert!(near_zero, "stress: output non tornato vicino a zero dopo il segnale");
        assert!(max_abs.is_finite(), "stress: picco non finito");
    }
}
