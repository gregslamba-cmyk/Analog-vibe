//! `greg-nl-ch-engine` — MonoEngine rlib per channel strip non-lineare console.
//! Estratto e ripulito da `plugins/greg_nl_ch` per la condivisione multipiattaforma.
//! Garantisce elaborazione `f64`, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`,
//! e `initialize()` che fallisce se `configure()` restituisce errore.
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.
//! Dual License: GNU GPLv3 or later + Proprietary Commercial License.

#![forbid(unsafe_code)]
#![allow(unused_imports)]

use core_dsp::core_dsp_modules::{
    filters::FilterType,
    nonlinear_stages::{process_nonlinear, NonlinearMode},
    realtime_controls::{BypassCrossfade, LatencyDelay},
    resampler_bitdepth::Oversampler,
    routing_matrix::RoutingMatrix,
    transformer_hysteresis::TransformerHysteresis,
    zdf_filters::ZdfSvf,
};

/// Modello di console fisico che determina la caratteristica del preamplificatore
/// e dello stadio di uscita.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConsoleModel {
    /// Modello discreto a transistor singolo (Neve 1073-style)
    #[default]
    DiscreteOpAmp,
    /// Modello operazionale moderno
    OpAmp,
    /// Modello valvolare a singolo stadio
    Tube,
    /// Modello console broadcast
    Broadcast,
}

/// Parametri completi per il motore channel strip non-lineare mono.
#[derive(Clone, Copy, Debug)]
pub struct NlChEngineParams {
    /// Guadagno preamplificatore in dB (-12..+12, default 0.0)
    pub input_gain_db: f64,
    /// Guadagno drive in dB (-12..+18, default 0.0)
    pub drive_db: f64,
    /// Trim output in dB (-12..+12, default 0.0)
    pub output_trim_db: f64,
    /// Modello console fisico selezionato
    pub console_model: ConsoleModel,
    /// ID canale deterministico (0..7 per 1..=8 canali)
    pub channel_id: u8,
    /// Livello crosstalk tra canali in dB (-90..-20, default -65.0)
    pub crosstalk_db: f64,
    /// Mix dry/wet (0.0..1.0, default 1.0 = solo dry)
    pub mix: f64,
    /// Invert canale left polarity
    pub invert_left: bool,
    /// Sopra/sovracampionamento 1x/2x/4x/8x
    pub oversampling: u32,
}

/// Default manuale per avere crosstalk_db = -65.0 (valido in range [-90, -20]).
impl Default for NlChEngineParams {
    fn default() -> Self {
        Self {
            input_gain_db: 0.0,
            drive_db: 0.0,
            output_trim_db: 0.0,
            console_model: ConsoleModel::DiscreteOpAmp,
            channel_id: 0,
            crosstalk_db: -65.0,
            mix: 1.0,
            invert_left: false,
            oversampling: 1,
        }
    }
}

/// Motore mono completo per channel strip non-lineare console.
/// Incapsula stato mono: preamp discreto/op-amp, EQ 3 bande, drive saturo, output trim, transformer.
#[derive(Clone, Debug)]
pub struct NlChEngine {
    pub sample_rate: f64,
    pub params: NlChEngineParams,
    pub routing_matrix: RoutingMatrix,
    pub preamp_transformer: TransformerHysteresis,
    pub input_hpf: ZdfSvf,
    pub eq_low: ZdfSvf,
    pub eq_mid: ZdfSvf,
    pub eq_high: ZdfSvf,
    pub oversampler: Oversampler<f64>,
    pub dry_delay: LatencyDelay<f64, 32>,
    pub bypass_crossfade: BypassCrossfade<f64>,
    pub output_trim_lin: f64,
    pub last_bypassed: bool,
    pub last_oversampling: u32,
}

impl NlChEngine {
    /// Crea un nuovo motore con parametri default e inizializza internamente.
    pub fn new(sample_rate: f64) -> Self {
        let mut engine = Self::default_raw(sample_rate);
        let _ = engine.configure(NlChEngineParams::default());
        engine.initialize(sample_rate);
        engine
    }

    /// Costruttore senza inizializzazione automatica.
    pub fn default_raw(sample_rate: f64) -> Self {
        let sr = sample_rate.max(1.0);
        Self {
            sample_rate: sr,
            params: NlChEngineParams::default(),
            routing_matrix: RoutingMatrix::default(),
            preamp_transformer: TransformerHysteresis::new(),
            input_hpf: ZdfSvf::new(),
            eq_low: ZdfSvf::new(),
            eq_mid: ZdfSvf::new(),
            eq_high: ZdfSvf::new(),
            oversampler: Oversampler::<f64>::default(),
            dry_delay: LatencyDelay::default(),
            bypass_crossfade: BypassCrossfade::default(),
            output_trim_lin: 1.0,
            last_bypassed: false,
            last_oversampling: 1,
        }
    }

    /// Configura i parametri del motore. Restituisce `Err` se fuori range.
    pub fn configure(&mut self, params: NlChEngineParams) -> Result<(), String> {
        if params.input_gain_db < -12.0 || params.input_gain_db > 12.0 {
            return Err(format!("input_gain_db {} fuori range [-12,12]", params.input_gain_db));
        }
        if params.drive_db < -12.0 || params.drive_db > 18.0 {
            return Err(format!("drive_db {} fuori range [-12,18]", params.drive_db));
        }
        if params.output_trim_db < -12.0 || params.output_trim_db > 12.0 {
            return Err(format!("output_trim_db {} fuori range [-12,12]", params.output_trim_db));
        }
        if params.crosstalk_db < -90.0 || params.crosstalk_db > -20.0 {
            return Err(format!("crosstalk_db {} fuori range [-90,-20]", params.crosstalk_db));
        }
        if params.mix < 0.0 || params.mix > 1.0 {
            return Err(format!("mix {} fuori range [0,1]", params.mix));
        }
        self.params = params;
        self.output_trim_lin = 10.0_f64.powf(params.output_trim_db / 20.0);
        self.input_hpf.configure(self.sample_rate, FilterType::HighPass, 7.0, 1.0, 0.0, 0.5);
        match params.console_model {
            ConsoleModel::DiscreteOpAmp => {
                self.eq_low.configure(self.sample_rate, FilterType::LowShelf, 80.0, 0.707, params.input_gain_db, 0.5);
                self.eq_mid.configure(self.sample_rate, FilterType::Bell, 500.0, 1.0, params.input_gain_db, 0.5);
                self.eq_high.configure(self.sample_rate, FilterType::HighShelf, 4000.0, 0.707, params.input_gain_db, 0.5);
            }
            ConsoleModel::OpAmp => {
                self.eq_low.configure(self.sample_rate, FilterType::LowShelf, 100.0, 0.8, params.input_gain_db, 0.5);
                self.eq_mid.configure(self.sample_rate, FilterType::Bell, 800.0, 1.2, params.input_gain_db, 0.5);
                self.eq_high.configure(self.sample_rate, FilterType::HighShelf, 3000.0, 0.9, params.input_gain_db, 0.5);
            }
            ConsoleModel::Tube => {
                self.eq_low.configure(self.sample_rate, FilterType::LowShelf, 60.0, 0.6, params.input_gain_db, 0.5);
                self.eq_mid.configure(self.sample_rate, FilterType::Bell, 250.0, 1.5, params.input_gain_db, 0.5);
                self.eq_high.configure(self.sample_rate, FilterType::HighShelf, 2000.0, 0.6, params.input_gain_db, 0.5);
            }
            ConsoleModel::Broadcast => {
                self.eq_low.configure(self.sample_rate, FilterType::LowShelf, 120.0, 0.9, params.input_gain_db, 0.5);
                self.eq_mid.configure(self.sample_rate, FilterType::Bell, 1000.0, 2.0, params.input_gain_db, 0.5);
                self.eq_high.configure(self.sample_rate, FilterType::HighShelf, 6000.0, 1.1, params.input_gain_db, 0.5);
            }
        }
        self.preamp_transformer.configure(self.sample_rate, 150.0);
        self.preamp_transformer.set_slew_limit(self.sample_rate * 1.0);
        Ok(())
    }
    /// Inizializza il motore per `sample_rate`.
    pub fn initialize(&mut self, sample_rate: f64) -> bool {
        if !sample_rate.is_finite() || sample_rate <= 0.0 { return false; }
        // Valida tutti i parametri tramite `configure`, che restituisce Err se fuori range.
        if self.configure(self.params).is_err() {
            return false;
        }
        self.sample_rate = sample_rate;
        if !self.routing_matrix.configure(1, core_dsp::core_dsp_modules::routing_matrix::RoutingMode::Mono) { return false; }
        self.input_hpf.reset();
        self.eq_low.reset();
        self.eq_mid.reset();
        self.eq_high.reset();
        self.preamp_transformer.reset();
        self.oversampler.reset();
        self.dry_delay.reset();
        self.bypass_crossfade.set_bypassed(false, 0);
        true
    }

    /// Processa un singolo campione audio mono.
    pub fn process(&mut self, input: f64) -> f64 {
        let x = if input.is_finite() { input } else { 0.0 };
        let hp_out = self.input_hpf.process(x);
        let pre_emp = self.preamp_transformer.process(hp_out, 1.0, 0.3, 0.3);
        let eq_low_out = self.eq_low.process(pre_emp);
        let eq_mid_out = self.eq_mid.process(eq_low_out);
        let eq_out = self.eq_high.process(eq_mid_out);
        let drive_lin = 10.0_f64.powf(self.params.drive_db / 20.0);
        let sat_input = eq_out * drive_lin;
        let saturated = process_nonlinear(sat_input, 1.0, NonlinearMode::TubeTriode);
        let mix = self.params.mix.clamp(0.0, 1.0);
        let dry_part = eq_out * (1.0 - mix);
        let wet_part = saturated * mix;
        let pre_out = dry_part + wet_part;
        let out_before_trim = self.preamp_transformer.process(pre_out, 1.0, 0.3, 0.3);
        let out_limited = out_before_trim * self.output_trim_lin;
        let out = if !out_limited.is_finite() { 0.0 } else { out_limited };
        self.bypass_crossfade.process(0.0, out)
    }

    /// Resetta tutti gli stati interni.
    pub fn reset(&mut self) {
        self.input_hpf.reset();
        self.eq_low.reset();
        self.eq_mid.reset();
        self.eq_high.reset();
        self.preamp_transformer.reset();
        self.oversampler.reset();
        self.dry_delay.reset();
        self.bypass_crossfade.set_bypassed(self.last_bypassed, 0);
        self.last_bypassed = self.params.drive_db >= 0.0;
    }

    pub fn params(&self) -> &NlChEngineParams { &self.params }
    pub fn sample_rate(&self) -> f64 { self.sample_rate }
    pub fn channel_id(&self) -> u8 { self.params.channel_id }
    pub fn console_model(&self) -> ConsoleModel { self.params.console_model }
    #[inline] pub fn flush_denormal(x: f64) -> f64 { if x.abs() < 1e-30 { 0.0 } else { x } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nlch_engine_new_default() {
        let engine = NlChEngine::new(48000.0);
        assert_eq!(engine.sample_rate(), 48000.0);
        assert_eq!(engine.params().input_gain_db, 0.0);
        assert_eq!(engine.params().drive_db, 0.0);
        assert_eq!(engine.params().console_model, ConsoleModel::DiscreteOpAmp);
        assert_eq!(engine.params().channel_id, 0);
    }

    #[test]
    fn test_nlch_engine_configure_and_initialize() {
        let mut engine = NlChEngine::new(48000.0);
        let params = NlChEngineParams { input_gain_db: 6.0, drive_db: 6.0, ..Default::default() };
        engine.configure(params).expect("configure should succeed");
        assert!(engine.initialize(48000.0), "initialize should succeed after configure");
    }

    #[test]
    fn test_nlch_engine_initialize_fails_without_configure() {
        let mut engine2 = NlChEngine::default_raw(48000.0);
        engine2.params.input_gain_db = 100.0;
        let init_ok = engine2.initialize(48000.0);
        assert!(!init_ok, "initialize should fail if configure returns Err");
    }

    #[test]
    fn test_nlch_engine_silence_input_output() {
        let mut engine = NlChEngine::new(48000.0);
        let params = NlChEngineParams::default();
        engine.configure(params).expect("configure should succeed");
        assert!(engine.initialize(48000.0), "initialize should succeed");
        for _ in 0..480 {
            let out = engine.process(0.0);
            assert_eq!(out, 0.0, "Silence input must produce silence output (0.0 -> 0.0)");
        }
    }

    #[test]
    fn test_nlch_engine_channel_independence_reset() {
        let mut engine1 = NlChEngine::new(48000.0);
        let mut engine2 = NlChEngine::new(48000.0);
        let params = NlChEngineParams { input_gain_db: 6.0, drive_db: 6.0, ..Default::default() };
        engine1.configure(params).expect("configure ok");
        assert!(engine1.initialize(48000.0), "init ok");
        engine2.configure(params).expect("configure ok");
        assert!(engine2.initialize(48000.0), "init ok");
        for i in 0..100 {
            let input = 0.2 * (i as f64 * 0.1).sin();
            let out1 = engine1.process(input);
            let out2 = engine2.process(input);
            assert!((out1 - out2).abs() < 1e-12, "Engines must be independent but deterministic");
        }
        engine1.reset();
        engine2.reset();
        for i in 0..100 {
            let input = 0.2 * (i as f64 * 0.1).sin();
            let out1 = engine1.process(input);
            let out2 = engine2.process(input);
            assert!((out1 - out2).abs() < 1e-12, "After reset engines must match");
        }
    }

    #[test]
    fn test_nlch_engine_different_sample_rates() {
        for sr in [44100.0, 48000.0, 96000.0, 192000.0] {
            let mut engine = NlChEngine::new(sr);
            let params = NlChEngineParams { input_gain_db: 3.0, drive_db: 3.0, ..Default::default() };
            engine.configure(params).expect("configure ok");
            assert!(engine.initialize(sr), "initialize at {}", sr);
            for i in 0..100 {
                let out = engine.process(0.1 * (i as f64 * 0.01).sin());
                assert!((-1.0..=1.0).contains(&out), "output range at {}", sr);
            }
        }
    }

    #[test]
    fn test_nlch_engine_different_console_models() {
        for model in [
            ConsoleModel::DiscreteOpAmp,
            ConsoleModel::OpAmp,
            ConsoleModel::Tube,
            ConsoleModel::Broadcast,
        ] {
            let mut engine = NlChEngine::new(48000.0);
            let params = NlChEngineParams { input_gain_db: 0.0, drive_db: 0.0, console_model: model, ..Default::default() };
            engine.configure(params).expect("configure should succeed for model");
            assert!(engine.initialize(48000.0), "initialize should succeed for model {:?}", model);
            for _ in 0..100 {
                let out = engine.process(0.0);
                assert_eq!(out, 0.0, "Silence input must produce silence output for model {:?}", model);
            }
        }
    }

    #[test]
    fn test_nlch_engine_drive_parameter() {
        let mut engine = NlChEngine::new(48000.0);
        let params = NlChEngineParams { input_gain_db: 0.0, drive_db: 12.0, ..Default::default() };
        engine.configure(params).expect("configure should succeed");
        assert!(engine.initialize(48000.0), "initialize should succeed");
        for i in 0..480 {
            let input = 0.5 * ((i as f64 * 0.01).sin());
            let out = engine.process(input);
            assert!(out.is_finite(), "output must be finite with drive=12dB at sample {}", i);
        }
    }

    #[test]
    fn test_nlch_engine_mix_parameter() {
        let mut engine = NlChEngine::new(48000.0);
        let params = NlChEngineParams { input_gain_db: 0.0, drive_db: 6.0, mix: 0.5, ..Default::default() };
        engine.configure(params).expect("configure should succeed");
        assert!(engine.initialize(48000.0), "initialize should succeed");
        for i in 0..480 {
            let input = 0.3 * ((i as f64 * 0.01).sin());
            let out = engine.process(input);
            assert!(out.is_finite(), "output must be finite with mix=0.5 at sample {}", i);
        }
    }
}
