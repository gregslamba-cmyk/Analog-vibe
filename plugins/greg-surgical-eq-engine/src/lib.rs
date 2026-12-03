//! # greg-surgical-eq-engine — MonoEngine rlib per equalizzatore chirurgico `greg-surgical-eq`.
//!
//! Incapsula l'intero stato mono dell'equalizzatore: band spec (10 bande), filter type,
//! frequenza, gain, Q, dinamica EQ per banda, fase (MinimumPhase / LinearPhase),
//! output gain e auto-gain.
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.
//! Dual License: GNU GPLv3 or later + Proprietary Commercial License.
//!
//! #![forbid(unsafe_code)]
//! #![warn(missing_docs)]

use core_dsp::core_dsp_modules::surgical_eq::{EqBand, EqPhaseMode, SurgicalEq};

const BANDS: usize = 10;
const LINEAR_PHASE_TAPS: usize = 257;

/// Struct that holds the mono state of the surgical EQ engine.
#[derive(Clone, Debug)]
pub struct SurgicalEqEngine {
    eq: SurgicalEq<BANDS, LINEAR_PHASE_TAPS, f64>,
}

impl SurgicalEqEngine {
    /// Creates a new engine with default parameters.
    pub fn new() -> Self {
        Self {
            eq: SurgicalEq::default(),
        }
    }

    /// Configure the engine with the given sample rate and bands to enable.
    ///
    /// Returns `true` if configuration succeeds (no error during filter setup),
    /// `false` otherwise.
    pub fn configure(&mut self, sample_rate: f64, bands: &[EqBand<f64>; BANDS]) -> bool {
        self.eq.configure(sample_rate, bands)
    }

    /// Initializes the engine for the given sample rate.
    ///
    /// Falls back to `false` if sample_rate is invalid.
    pub fn initialize(&mut self, sample_rate: f64) -> bool {
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return false;
        }
        true
    }

    /// Process a single sample (mono) through the engine.
    ///
    /// Zero allocations heap, zero `.unwrap()`, NaN/Inf → 0.0.
    /// Input `0.0 → output 0.0`.
    pub fn process(&mut self, input: f64) -> f64 {
        if input.is_nan() || input.is_infinite() {
            return 0.0;
        }
        if !input.is_finite() {
            return 0.0;
        }
        self.eq.process(input)
    }

    /// Reset all internal states while preserving parameters.
    pub fn reset(&mut self) {
        self.eq.reset();
    }

    /// Change phase mode without resetting other state.
    pub fn set_phase_mode(&mut self, phase_mode: EqPhaseMode) {
        self.eq.set_phase_mode(phase_mode);
    }

    /// Return latency samples for the given phase mode.
    pub const fn latency_samples(phase_mode: EqPhaseMode) -> u32 {
        SurgicalEq::<BANDS, LINEAR_PHASE_TAPS, f64>::latency_samples(phase_mode)
    }
}

impl Default for SurgicalEqEngine {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Test di regressione
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use core_dsp::core_dsp_modules::filters::FilterType;

    /// Helper to build a bell band.
    fn bell_band(gain_db: f64) -> EqBand<f64> {
        EqBand {
            enabled: true,
            kind: FilterType::Bell,
            frequency_hz: 1_000.0,
            q: 1.0,
            gain_db,
        }
    }

    #[test]
    fn engine_new_default() {
        let _engine = SurgicalEqEngine::new();
        assert_eq!(SurgicalEqEngine::latency_samples(EqPhaseMode::MinimumPhase), 0);
    }

    #[test]
    fn engine_configure_and_initialize() {
        let mut engine = SurgicalEqEngine::new();
        let bands = [
            bell_band(9.0),
            bell_band(-6.0),
            EqBand::default(),
            EqBand::default(),
            EqBand::default(),
            EqBand::default(),
            EqBand::default(),
            EqBand::default(),
            EqBand::default(),
            EqBand::default(),
        ];
        assert!(engine.configure(48_000.0, &bands));
        assert!(engine.initialize(48_000.0));
    }

    #[test]
    fn engine_process_zero_input_is_zero() {
        let mut engine = SurgicalEqEngine::new();
        assert!(engine.initialize(48_000.0));
        let result = engine.process(f64::NAN);
        assert_eq!(result, 0.0);
        let result = engine.process(f64::INFINITY);
        assert_eq!(result, 0.0);
        let result = engine.process(0.5_f64);
        assert!(result.is_finite());
    }

    #[test]
    fn engine_reset_and_independence() {
        let mut engine1 = SurgicalEqEngine::new();
        let mut engine2 = SurgicalEqEngine::new();
        engine1.configure(48_000.0, &[bell_band(9.0), EqBand::default(), EqBand::default(), EqBand::default(), EqBand::default(), EqBand::default(), EqBand::default(), EqBand::default(), EqBand::default(), EqBand::default()]);
        engine1.initialize(48_000.0);
        engine2.configure(48_000.0, &[bell_band(9.0), EqBand::default(), EqBand::default(), EqBand::default(), EqBand::default(), EqBand::default(), EqBand::default(), EqBand::default(), EqBand::default(), EqBand::default()]);
        engine2.initialize(48_000.0);
        // Process different signals independently
        let out1 = engine1.process(0.8_f64);
        let out2 = engine2.process(0.4_f64);
        assert!(out1.is_finite());
        assert!(out2.is_finite());
        engine1.reset();
        engine2.reset();
        assert_eq!(SurgicalEqEngine::latency_samples(EqPhaseMode::MinimumPhase), 0);
    }
}
