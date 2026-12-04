//! Reusable DSP engine for the Greg 73 VCA compressor.
//!
//! The engine owns one channel of compressor state and delegates its circuit
//! processing to the generic `VcaBusComp` primitive. Processing uses `f64` and
//! performs no heap allocation.
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

#![forbid(unsafe_code)]

use core_dsp::core_dsp_modules::bus_comp::{self, VcaBusComp};

/// Controls for one channel of the compressor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompressorParameters {
    /// Compression threshold in dB.
    pub threshold_db: f64,
    /// Compression ratio, unitless.
    pub ratio: f64,
    /// Detector attack time in milliseconds.
    pub attack_ms: f64,
    /// Detector release time in milliseconds.
    pub release_ms: f64,
    /// Sidechain high-pass cutoff in Hz.
    pub sidechain_hpf_hz: f64,
    /// Input and output VCA drive, normalized to 0.0..=1.0.
    pub vca_drive: f64,
}

impl Default for CompressorParameters {
    fn default() -> Self {
        Self {
            threshold_db: -20.0,
            ratio: 4.0,
            attack_ms: 5.0,
            release_ms: 100.0,
            sidechain_hpf_hz: 80.0,
            vca_drive: 1.0,
        }
    }
}

/// Stateful, reusable compressor processor for one audio channel.
pub struct CompressorEngine {
    compressor: VcaBusComp,
    parameters: CompressorParameters,
}

impl CompressorEngine {
    /// Creates a compressor prepared for `sample_rate` Hz.
    pub fn new(sample_rate: f64) -> Self {
        let mut engine = Self {
            compressor: VcaBusComp::new(sample_rate),
            parameters: CompressorParameters::default(),
        };
        engine.apply_parameters();
        engine
    }

    /// Reconfigures the processor for `sample_rate` Hz outside the audio callback.
    pub fn configure(&mut self, sample_rate: f64) -> bool {
        if !self.compressor.configure(sample_rate) {
            return false;
        }
        self.apply_parameters();
        true
    }

    /// Updates the controls from host parameter values.
    pub fn set_parameters(&mut self, parameters: CompressorParameters) {
        self.parameters = parameters;
        self.apply_parameters();
    }

    /// Processes one sample using the internal detector without heap allocation.
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        bus_comp::process(&mut self.compressor, input)
    }

    /// Processes one sample using an optional external detector signal.
    ///
    /// A missing or non-finite key uses the compressor's internal detector.
    #[inline]
    pub fn process_with_sidechain(&mut self, input: f64, sidechain: Option<f64>) -> f64 {
        bus_comp::process_with_sidechain(&mut self.compressor, input, sidechain)
    }

    /// Clears all compressor and detector state.
    pub fn reset(&mut self) {
        self.compressor.reset();
    }

    /// Restituisce l'ultima riduzione guadagno calcolata in dB (positivo = attenuazione).
    #[inline]
    pub fn gain_reduction_db(&self) -> f64 {
        self.compressor.gain_reduction_db()
    }

    fn apply_parameters(&mut self) {
        bus_comp::set_threshold_db(&mut self.compressor, self.parameters.threshold_db);
        bus_comp::set_ratio(&mut self.compressor, self.parameters.ratio);
        bus_comp::set_attack_ms(&mut self.compressor, self.parameters.attack_ms);
        bus_comp::set_release_ms(&mut self.compressor, self.parameters.release_ms);
        bus_comp::set_sidechain_hpf_hz(&mut self.compressor, self.parameters.sidechain_hpf_hz);
        bus_comp::set_input_imu(&mut self.compressor, self.parameters.vca_drive);
        bus_comp::set_output_imu(&mut self.compressor, self.parameters.vca_drive);
    }
}

#[cfg(test)]
mod tests {
    use super::{CompressorEngine, CompressorParameters};
    use core_dsp::core_dsp_modules::bus_comp::{self, VcaBusComp};

    fn configured_core(parameters: CompressorParameters) -> VcaBusComp {
        let mut compressor = VcaBusComp::new(48_000.0);
        bus_comp::set_threshold_db(&mut compressor, parameters.threshold_db);
        bus_comp::set_ratio(&mut compressor, parameters.ratio);
        bus_comp::set_attack_ms(&mut compressor, parameters.attack_ms);
        bus_comp::set_release_ms(&mut compressor, parameters.release_ms);
        bus_comp::set_sidechain_hpf_hz(&mut compressor, parameters.sidechain_hpf_hz);
        bus_comp::set_input_imu(&mut compressor, parameters.vca_drive);
        bus_comp::set_output_imu(&mut compressor, parameters.vca_drive);
        compressor
    }

    #[test]
    fn engine_matches_core_compressor_for_standalone_parameters() {
        let parameters = CompressorParameters {
            threshold_db: -24.0,
            ratio: 6.0,
            attack_ms: 3.0,
            release_ms: 180.0,
            sidechain_hpf_hz: 100.0,
            vca_drive: 0.8,
        };
        let mut engine = CompressorEngine::new(48_000.0);
        engine.set_parameters(parameters);
        let mut core = configured_core(parameters);

        for input in [0.0, 0.1, 0.75, -0.5, 0.25, 0.0] {
            assert_eq!(engine.process(input), bus_comp::process(&mut core, input));
        }
    }

    #[test]
    fn engine_sidechain_matches_core_and_invalid_key_falls_back() {
        let parameters = CompressorParameters::default();
        let mut engine = CompressorEngine::new(48_000.0);
        engine.set_parameters(parameters);
        let mut core = configured_core(parameters);

        for (input, key) in [(0.1, Some(0.7)), (0.5, Some(f64::NAN)), (-0.3, None)] {
            assert_eq!(
                engine.process_with_sidechain(input, key),
                bus_comp::process_with_sidechain(&mut core, input, key)
            );
        }
    }
}
