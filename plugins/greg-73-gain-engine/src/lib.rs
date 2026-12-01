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
}
