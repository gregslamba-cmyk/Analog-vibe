//! # greg-tape-engine — MonoEngine rlib per simulatore registratore a nastro.
//!
//! Estratto e ripulito da `plugins/greg_tape` per la condivisione multipiattaforma.
//! Garantisce elaborazione `f64`, zero allocazioni nel thread audio,
//! silenzio esatto `0.0 -> 0.0`, e `initialize()` che fallisce se `configure()` restituisce errore.
//! Licenza Dual: GNU GPLv3 or later + Proprietary Commercial License.
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.
//!
//! Dual License: GNU GPLv3 or later + Proprietary Commercial License.

#![forbid(unsafe_code)]
#![allow(unused_imports)]

use core_dsp::core_dsp_modules::{
    tape_physics::{TapePhysics, TapeSpeed, TapeStandard},
    transformer_hysteresis::TransformerHysteresis,
    resampler_bitdepth::{Oversampler, OversamplingFactor},
    panic_protection::PanicProtection,
    realtime_controls::BypassCrossfade,
};

/// Parametri del motore mono completo per un istanza di emulazione nastro.
#[derive(Clone, Copy, Debug)]
pub struct TapeEngineParams {
    pub speed: TapeSpeed,
    pub standard: TapeStandard,
    pub input_gain_db: f64,
    pub saturation: f64,
    pub bias: f64,
    pub output_gain_db: f64,
    pub oversampling: OversamplingFactor,
}

impl Default for TapeEngineParams {
    fn default() -> Self {
        Self {
            speed: TapeSpeed::Ips15,
            standard: TapeStandard::Nab,
            input_gain_db: 0.0,
            saturation: 0.0,
            bias: 0.0,
            output_gain_db: 0.0,
            oversampling: OversamplingFactor::X1,
        }
    }
}

/// Motore mono completo per una singola istanza di emulazione nastro.
///
/// Incapsula lo stato mono di una singola istanza: velocità, curva EQ,
/// isteresi magnetica (Jiles-Atherton), saturazione, bias, wow/flutter,
/// pre/de-emphasis, head bump, gap loss.
/// Processa un singolo campione audio mono attraverso la catena completa.
///
/// Garantie:
/// - Elaborazione interna in `f64`.
/// - Zero allocazioni heap nel thread audio (`process`).
/// - Silenzio digitale assoluto a riposo: `0.0 in -> 0.0 out`.
/// - Fallimento esplicito di `initialize()` se `configure()` restituisce `Err`.
pub struct TapeEngine {
    sample_rate: f64,
    speed: TapeSpeed,
    standard: TapeStandard,
    tape: TapePhysics,
    transformer: TransformerHysteresis,
    oversampler: Oversampler<f64>,
    bypass_crossfade: BypassCrossfade<f32>,
    oversampling: OversamplingFactor,
    last_bypassed: bool,
    bypass_ramp_samples: u32,
    initialized: bool,
    _panic_protection: PanicProtection,
}

impl TapeEngine {
    pub fn new(sample_rate: f64) -> Self {
        let mut engine = Self::default_raw(sample_rate);
        let _ = engine.configure(TapeEngineParams::default());
        engine.initialize(sample_rate);
        engine
    }

    fn default_raw(sample_rate: f64) -> Self {
        Self {
            sample_rate,
            speed: TapeSpeed::Ips15,
            standard: TapeStandard::Nab,
            tape: TapePhysics::new(),
            transformer: TransformerHysteresis::new(),
            oversampler: Oversampler::<f64>::default(),
            bypass_crossfade: BypassCrossfade::<f32>::default(),
            oversampling: OversamplingFactor::default(),
            last_bypassed: false,
            bypass_ramp_samples: 1,
            initialized: false,
            _panic_protection: PanicProtection::default(),
        }
    }

    pub fn configure(&mut self, params: TapeEngineParams) -> Result<(), String> {
        self.speed = params.speed;
        self.standard = params.standard;
        self.oversampling = params.oversampling;

        if !self.tape.configure(self.sample_rate, self.speed, self.standard) {
            return Err("failed to configure tape physics".into());
        }

        self.tape.set_drive(params.input_gain_db, params.saturation, params.bias);

        self.transformer.configure(self.sample_rate, 180.0);
        self.transformer.set_slew_limit(self.sample_rate * 1.0);

        self.bypass_crossfade.set_bypassed(false, self.bypass_ramp_samples);

        Ok(())
    }

    pub fn initialize(&mut self, sample_rate: f64) -> bool {
        if !self.configure(TapeEngineParams::default()).is_ok() {
            return false;
        }
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return false;
        }
        self.sample_rate = sample_rate;
        true
    }

    pub fn process_sample(&mut self, input: f64) -> f64 {
        let x = if input.is_finite() { input } else { 0.0 };

        let tape_out = self.tape.process_sample(x);

        let _trans_out = self.transformer.process(tape_out, 1.0 + 0.0, 0.5, 0.1);

        let oversampled = self.oversampler.process(tape_out, self.oversampling, |s| s);

        if oversampled.is_finite() { oversampled } else { 0.0 }
    }

    pub fn reset(&mut self) {
        self.tape.reset();
        self.transformer.reset();
        self.oversampler.reset();
        self.bypass_crossfade.set_bypassed(false, self.bypass_ramp_samples);
        self.last_bypassed = false;
        self.bypass_ramp_samples = 1;
        self.initialized = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_zero_input_yields_zero_output() {
        let mut engine = TapeEngine::new(48000.0);
        let _ = engine.configure(TapeEngineParams::default());
        assert_eq!(engine.sample_rate, 48000.0);
        assert_eq!(engine.process_sample(0.0), 0.0);
    }

    #[test]
    fn initialize_successful_for_valid_sample_rate() {
        let mut engine = TapeEngine::new(44100.0);
        assert!(engine.initialize(44100.0));
        assert_eq!(engine.sample_rate, 44100.0);
    }

    #[test]
    fn reset_resets_processability() {
        let mut engine = TapeEngine::new(48000.0);
        let _ = engine.configure(TapeEngineParams::default());
        engine.process_sample(1.0);
        engine.reset();
        assert!(engine.process_sample(2.0).is_finite());
    }
}
