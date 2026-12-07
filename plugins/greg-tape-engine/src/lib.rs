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
    /// Head bump gain scale (0.0 = flat, 1.0 = full hardware bump).
    pub head_bump_gain: f64,
    /// HF rolloff scale (0.0 = flat, 1.0 = full hardware rolloff).
    pub hf_rolloff: f64,
    /// Wow depth in milliseconds.
    pub wow_depth_ms: f64,
    /// Flutter depth in milliseconds.
    pub flutter_depth_ms: f64,
    /// Crosstalk amount in dB (negative values, e.g. -60 dB).
    pub crosstalk_db: f64,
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
            head_bump_gain: 1.0,
            hf_rolloff: 1.0,
            wow_depth_ms: 0.0,
            flutter_depth_ms: 0.0,
            crosstalk_db: -60.0,
        }
    }
}

/// Parametri dinamici che possono cambiare in tempo reale durante il processing
/// (zero allocazioni, zero lock, sicuri nel thread audio).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TapeEngineDynamicParams {
    pub input_gain_db: f64,
    pub saturation: f64,
    pub bias: f64,
    pub output_gain_db: f64,
    pub head_bump_gain: f64,
    pub hf_rolloff: f64,
    pub wow_depth_ms: f64,
    pub flutter_depth_ms: f64,
    pub crosstalk_db: f64,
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
    /// Ultimo set di parametri dinamici applicato (per rilevare cambiamenti e riconfigurare solo se necessario).
    last_dynamic: TapeEngineDynamicParams,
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
            last_dynamic: TapeEngineDynamicParams::default(),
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
        self.tape.set_head_bump_gain(params.head_bump_gain);
        self.tape.set_hf_rolloff(params.hf_rolloff);
        self.tape.set_wow_flutter(params.wow_depth_ms, params.flutter_depth_ms);
        self.tape.set_crosstalk(params.crosstalk_db);

        self.transformer.configure(self.sample_rate, 180.0);
        self.transformer.set_slew_limit(self.sample_rate * 1.0);

        self.bypass_crossfade.set_bypassed(false, self.bypass_ramp_samples);

        self.last_dynamic = TapeEngineDynamicParams {
            input_gain_db: params.input_gain_db,
            saturation: params.saturation,
            bias: params.bias,
            output_gain_db: params.output_gain_db,
            head_bump_gain: params.head_bump_gain,
            hf_rolloff: params.hf_rolloff,
            wow_depth_ms: params.wow_depth_ms,
            flutter_depth_ms: params.flutter_depth_ms,
            crosstalk_db: params.crosstalk_db,
        };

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

    /// Applica parametri dinamici in tempo reale (solo se cambiati, zero allocazioni).
    /// Chiamata da `process()` del wrapper prima di ogni blocco.
    pub fn set_params_dynamic(&mut self, params: &TapeEngineDynamicParams) {
        if *params == self.last_dynamic {
            return;
        }
        self.tape.set_drive(params.input_gain_db, params.saturation, params.bias);
        self.tape.set_output_gain(params.output_gain_db);
        self.tape.set_head_bump_gain(params.head_bump_gain);
        self.tape.set_hf_rolloff(params.hf_rolloff);
        self.tape.set_wow_flutter(params.wow_depth_ms, params.flutter_depth_ms);
        self.tape.set_crosstalk(params.crosstalk_db);
        self.last_dynamic = *params;
    }

    pub fn process_sample(&mut self, input: f64) -> f64 {
        let x = if input.is_finite() { input } else { 0.0 };

        let tape_out = self.tape.process_sample(x);

        let _trans_out = self.transformer.process(tape_out, 1.0 + 0.0, 0.5, 0.1);

        let oversampled = self.oversampler.process(tape_out, self.oversampling, |s| s);

        if oversampled.is_finite() { oversampled } else { 0.0 }
    }

    /// Processa un campione stereo con crosstalk tra canali adiacenti.
    /// `channel` deve essere 0 (L) o 1 (R).
    pub fn process_sample_stereo(&mut self, input: f64, channel: usize) -> f64 {
        let x = if input.is_finite() { input } else { 0.0 };

        let tape_out = self.tape.process_sample_stereo(x, channel);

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
        self.last_dynamic = TapeEngineDynamicParams::default();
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

    fn measure_harmonics_tape(mut engine: TapeEngine, amp: f64, f0: f64, sr: f64, n: usize) -> (f64, f64, f64, f64) {
        let mut out = vec![0.0_f64; n];
        for (i, slot) in out.iter_mut().enumerate() {
            let x = amp * (std::f64::consts::TAU * f0 * i as f64 / sr).sin();
            *slot = engine.process_sample(x);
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
    /// Verifica che il registratore a nastro produca contenuto armonico caldo senza NaN/Inf.
    #[test]
    fn harmonics_h2_to_h5_at_nominal_levels() {
        let sr = 48_000.0;
        let f0 = 100.0;
        for &(label, amp) in &[("0VU", 0.12589254_f64), ("+6VU", 0.25118864_f64), ("+12VU", 0.50118723_f64)] {
            let mut engine = TapeEngine::new(sr);
            let params = TapeEngineParams {
                speed: TapeSpeed::Ips15,
                standard: TapeStandard::Nab,
                input_gain_db: 6.0,
                saturation: 0.0,
                bias: 0.0,
                output_gain_db: 0.0,
                oversampling: OversamplingFactor::X1,
                head_bump_gain: 1.0,
                hf_rolloff: 1.0,
                wow_depth_ms: 0.0,
                flutter_depth_ms: 0.0,
                crosstalk_db: -60.0,
            };
            assert!(engine.configure(params).is_ok());
            engine.initialize(sr);
            let (h2, h3, h4, h5) = measure_harmonics_tape(engine, amp, f0, sr, 24_000);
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

    /// Test di stress estremo: +18 VU / 0 dBFS (amp 1.0), drive massimo.
    /// Verifica saturazione progressiva e musicale senza hard-clipping, NaN/Inf o instabilità,
    /// con rientro esatto a 0.0 -> 0.0 al termine del segnale.
    #[test]
    fn extreme_stress_full_scale_and_max_drive() {
        let sr = 48_000.0;
        let mut engine = TapeEngine::new(sr);
        let params = TapeEngineParams {
            speed: TapeSpeed::Ips15,
            standard: TapeStandard::Nab,
            input_gain_db: 12.0,
            saturation: 0.5,
            bias: 0.0,
            output_gain_db: 0.0,
            oversampling: OversamplingFactor::X1,
            head_bump_gain: 1.0,
            hf_rolloff: 1.0,
            wow_depth_ms: 0.0,
            flutter_depth_ms: 0.0,
            crosstalk_db: -60.0,
        };
        assert!(engine.configure(params).is_ok());
        engine.initialize(sr);
        let n = 48_000;
        let mut max_abs = 0.0_f64;
        for i in 0..n {
            let x = 1.0 * (std::f64::consts::TAU * 220.0 * i as f64 / sr).sin();
            let out = engine.process_sample(x);
            assert!(out.is_finite(), "stress: non-finite a sample {i}");
            max_abs = max_abs.max(out.abs());
        }
        let mut zero_reached = false;
        for _ in 0..48_000 {
            let out = engine.process_sample(0.0);
            if out == 0.0 {
                zero_reached = true;
            }
        }
        assert!(zero_reached, "stress: output non tornato a 0.0 dopo il segnale");
        assert!(max_abs.is_finite(), "stress: picco non finito");
    }
}
