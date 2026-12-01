//! Reusable DSP engine for the Greg 73 inductor equalizer.
//!
//! The engine owns one channel of state and delegates its filters to the
//! generic `InductorEq` primitive. Processing uses `f64` and allocates no heap
//! memory; configure and parameter updates are performed at block boundaries.
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

#![forbid(unsafe_code)]

use core_dsp::core_dsp_modules::inductor_eq::InductorEq;

/// EQ revision controlling the low-frequency shelf calibration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EqRevision {
    /// Revision 73 uses an 80 Hz low shelf.
    #[default]
    Rev73,
    /// Revision 81 uses a 100 Hz low shelf.
    Rev81,
}

/// Parameters for one channel of the inductor EQ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EqParameters {
    /// Hardware revision.
    pub revision: EqRevision,
    /// High-pass cutoff in Hz; zero disables the filter.
    pub hpf_freq_hz: f64,
    /// Low-shelf frequency in Hz; zero selects the revision calibration.
    pub low_freq_hz: f64,
    /// Low-shelf gain in dB.
    pub low_gain_db: f64,
    /// Mid-bell center frequency in Hz.
    pub mid_freq_hz: f64,
    /// Mid-bell gain in dB.
    pub mid_gain_db: f64,
    /// Mid-bell quality factor.
    pub mid_q: f64,
    /// High-shelf gain in dB.
    pub high_gain_db: f64,
}

impl Default for EqParameters {
    fn default() -> Self {
        Self {
            revision: EqRevision::Rev73,
            hpf_freq_hz: 0.0,
            low_freq_hz: 0.0,
            low_gain_db: -12.0,
            mid_freq_hz: 700.0,
            mid_gain_db: -18.0,
            mid_q: 1.0,
            high_gain_db: -16.0,
        }
    }
}

/// Stateful, reusable EQ processor for one audio channel.
pub struct EqEngine {
    eq: InductorEq,
    parameters: EqParameters,
}

impl EqEngine {
    /// Creates an EQ processor for `sample_rate` Hz with standalone defaults.
    pub fn new(sample_rate: f64) -> Self {
        let mut engine = Self {
            eq: InductorEq::new(sample_rate),
            parameters: EqParameters::default(),
        };
        engine.apply_parameters();
        engine
    }

    /// Reconfigures the filter sample rate outside the audio callback.
    pub fn configure(&mut self, sample_rate: f64) -> bool {
        if !self.eq.configure(sample_rate) {
            return false;
        }
        self.apply_parameters();
        true
    }

    /// Updates the filter coefficients from the current host parameter values.
    pub fn set_parameters(&mut self, parameters: EqParameters) {
        self.parameters = parameters;
        self.apply_parameters();
    }

    /// Processes one sample through HPF, LF shelf, MF bell, and HF shelf.
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        self.eq.process(input)
    }

    /// Clears all filter state.
    pub fn reset(&mut self) {
        self.eq.reset();
    }

    fn apply_parameters(&mut self) {
        let low_freq_hz = if self.parameters.low_freq_hz > 0.0 {
            self.parameters.low_freq_hz
        } else {
            match self.parameters.revision {
                EqRevision::Rev73 => 80.0,
                EqRevision::Rev81 => 100.0,
            }
        };
        self.eq.set_hpf(self.parameters.hpf_freq_hz);
        self.eq
            .set_lf_shelf(low_freq_hz, self.parameters.low_gain_db);
        self.eq.set_mf_bell(
            self.parameters.mid_freq_hz,
            self.parameters.mid_gain_db,
            self.parameters.mid_q,
        );
        self.eq.set_hf_shelf(self.parameters.high_gain_db);
    }
}

#[cfg(test)]
mod tests {
    use super::{EqEngine, EqParameters, EqRevision};
    use core_dsp::core_dsp_modules::inductor_eq::InductorEq;

    #[test]
    fn engine_matches_standalone_eq_for_both_revisions() {
        for revision in [EqRevision::Rev73, EqRevision::Rev81] {
            let parameters = EqParameters {
                revision,
                hpf_freq_hz: 80.0,
                low_freq_hz: 60.0,
                low_gain_db: 5.5,
                mid_freq_hz: 1_600.0,
                mid_gain_db: -3.0,
                mid_q: 1.4,
                high_gain_db: 2.0,
            };
            let mut engine = EqEngine::new(48_000.0);
            engine.set_parameters(parameters);

            let mut standalone = InductorEq::new(48_000.0);
            let low_freq_hz = parameters.low_freq_hz;
            standalone.set_hpf(parameters.hpf_freq_hz);
            standalone.set_lf_shelf(low_freq_hz, parameters.low_gain_db);
            standalone.set_mf_bell(
                parameters.mid_freq_hz,
                parameters.mid_gain_db,
                parameters.mid_q,
            );
            standalone.set_hf_shelf(parameters.high_gain_db);

            for input in [0.0, 0.125, -0.75, 0.25, 0.0] {
                assert_eq!(engine.process(input), standalone.process(input));
            }
        }
    }

    #[test]
    fn engine_defaults_to_revision_73_parameters() {
        let mut engine = EqEngine::new(48_000.0);
        let mut standalone = InductorEq::new(48_000.0);
        standalone.set_lf_shelf(80.0, -12.0);
        standalone.set_mf_bell(700.0, -18.0, 1.0);
        standalone.set_hf_shelf(-16.0);

        assert_eq!(engine.process(0.0), 0.0);
        assert_eq!(engine.process(0.2), standalone.process(0.2));
    }
}
