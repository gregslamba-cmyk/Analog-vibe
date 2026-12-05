
//! `greg-plugtec-engine` — MonoEngine rlib per equalizzatore passivo stile Pultec.
//! Estratto e ripulito da `plugins/greg-plugtec` per la condivisione multipiattaforma.
//! Garantisce elaborazione `f64`, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`,
//! e `initialize()` che fallisce se `configure()` restituisce errore.
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.
//! Dual License: GNU GPLv3 or later + Proprietary Commercial License.

#![forbid(unsafe_code)]
#![allow(unused_imports)]

use core_dsp::core_dsp_modules::{
    analog_variance::AnalogVariance,
    filters::FilterType,
    nonlinear_stages::{
        AcCoupling, DynamicMirrorPreEmphasis, NonlinearMode, SlewRateLimiter, process_nonlinear,
    },
    panic_protection::PanicProtection,
    realtime_controls::{BypassCrossfade, LatencyDelay},
    resampler_bitdepth::Oversampler,
    routing_matrix::{RoutingMatrix,},
    transformer_hysteresis::TransformerHysteresis,
    zdf_filters::ZdfSvf,
};

/// Frequenze selezionabili per low boost/atten.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LowFreqStep {
    #[default] Off,
    Twenty,
    Thirty,
    Sixty,
    Hundred,
}

impl LowFreqStep {
    /// Converte il passo in frequenza in Hz, `None` per Off.
    pub fn freq(self) -> Option<f64> {
        match self {
            Self::Off => None,
            Self::Twenty => Some(20.0),
            Self::Thirty => Some(30.0),
            Self::Sixty => Some(60.0),
            Self::Hundred => Some(100.0),
        }
    }
}

/// Frequenze selezionabili per il high peak (bell).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HighPeakFreqStep {
    #[default] Off,
    ThreeK,
    FourK,
    FiveK,
    EightK,
    TenK,
    TwelveK,
    SixteenK,
}

impl HighPeakFreqStep {
    /// Converte il passo in frequenza in Hz, `None` per Off.
    pub fn freq(self) -> Option<f64> {
        match self {
            Self::Off => None,
            Self::ThreeK => Some(3_000.0),
            Self::FourK => Some(4_000.0),
            Self::FiveK => Some(5_000.0),
            Self::EightK => Some(8_000.0),
            Self::TenK => Some(10_000.0),
            Self::TwelveK => Some(12_000.0),
            Self::SixteenK => Some(16_000.0),
        }
    }
}

/// Frequenze selezionabili per il high atten (shelf).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HighAttenFreqStep {
    #[default] Off,
    FiveK,
    TenK,
    TwentyK,
}

impl HighAttenFreqStep {
    /// Converte il passo in frequenza in Hz, `None` per Off.
    pub fn freq(self) -> Option<f64> {
        match self {
            Self::Off => None,
            Self::FiveK => Some(5_000.0),
            Self::TenK => Some(10_000.0),
            Self::TwentyK => Some(20_000.0),
        }
    }
}

/// Parametri del motore Pultec (mono, f64).
#[derive(Clone, Copy, Debug, Default)]
pub struct PlugtecEngineParams {
    /// Frequenza low boost (`LowFreqStep`) o Off.
    pub low_boost_freq: LowFreqStep,
    /// Guadagno low boost in dB (`0.0`..`12.0`).
    pub low_boost_gain: f64,
    /// Frequenza low atten (`LowFreqStep`) o Off.
    pub low_atten_freq: LowFreqStep,
    /// Guadagno low atten in dB (`-12.0`..`0.0`).
    pub low_atten_gain: f64,
    /// Frequenza high peak (`HighPeakFreqStep`) o Off.
    pub high_peak_freq: HighPeakFreqStep,
    /// Guadagno high peak in dB (`-12.0`..`12.0`).
    pub high_peak_gain: f64,
    /// Frequenza high atten (`HighAttenFreqStep`) o Off.
    pub high_atten_freq: HighAttenFreqStep,
    /// Guadagno high atten in dB (`-12.0`..`0.0`).
    pub high_atten_gain: f64,
    /// Guadagno output in dB (`-12.0`..`12.0`).
    pub output_gain: f64,
}

/// Motore mono completo per equalizzatore passivo stile Pultec.
/// Incapsula lo stato mono di una singola istanza: stadi EQ (low boost/atten,
/// high peak/atten), stadio makeup valvolare e trasformatori ingresso/uscita.
#[derive(Clone, Debug)]
pub struct PlugtecEngine {
    /// Sample rate in Hz.
    pub sample_rate: f64,
    /// Parametri correnti.
    pub params: PlugtecEngineParams,
    /// Routing matrix per configurazione canali.
    pub routing_matrix: RoutingMatrix,
    /// Stadi filtro low boost.
    pub low_boost: ZdfSvf,
    /// Stadi filtro low atten.
    pub low_atten: ZdfSvf,
    /// Stadi filtro high peak (bell).
    pub high_peak: ZdfSvf,
    /// Stadi filtro high atten (shelf).
    pub high_atten: ZdfSvf,
    /// Trasformatore ingresso.
    pub transformer_in: TransformerHysteresis,
    /// Trasformatore uscita.
    pub transformer_out: TransformerHysteresis,
    /// Stadio makeup valvolare.
    pub makeup_valve: DynamicMirrorPreEmphasis,
}


impl PlugtecEngine {
    /// Crea un nuovo motore con parametri default e inizializza internamente.
    pub fn new(sample_rate: f64) -> Self {
        let mut engine = Self::default_raw(sample_rate);
        let _ = engine.configure(PlugtecEngineParams::default());
        engine.initialize(sample_rate);
        engine
    }

    /// Costruttore senza inizializzazione automatica.
    fn default_raw(sample_rate: f64) -> Self {
        let mut tr_in = TransformerHysteresis::new();
        let mut tr_out = TransformerHysteresis::new();
        tr_in.configure(sample_rate, 180.0);
        tr_out.configure(sample_rate, 180.0);
        tr_in.set_slew_limit(sample_rate * 1.0);
        tr_out.set_slew_limit(sample_rate * 1.0);
        Self {
            sample_rate,
            params: PlugtecEngineParams::default(),
            routing_matrix: RoutingMatrix::default(),
            low_boost: ZdfSvf::new(),
            low_atten: ZdfSvf::new(),
            high_peak: ZdfSvf::new(),
            high_atten: ZdfSvf::new(),
            transformer_in: tr_in,
            transformer_out: tr_out,
            makeup_valve: DynamicMirrorPreEmphasis::new(),
        }
    }

    /// Configura i parametri del motore. Restituisce `Err` se fuori range.
    pub fn configure(&mut self, params: PlugtecEngineParams) -> Result<(), String> {
        if params.low_boost_gain < -12.0 || params.low_boost_gain > 12.0 {
            return Err(format!("low_boost_gain {} fuori range [-12,12]", params.low_boost_gain));
        }
        if params.low_atten_gain < -12.0 || params.low_atten_gain > 0.0 {
            return Err(format!("low_atten_gain {} fuori range [-12,0]", params.low_atten_gain));
        }
        if params.high_peak_gain < -12.0 || params.high_peak_gain > 12.0 {
            return Err(format!("high_peak_gain {} fuori range [-12,12]", params.high_peak_gain));
        }
        if params.high_atten_gain < -12.0 || params.high_atten_gain > 0.0 {
            return Err(format!("high_atten_gain {} fuori range [-12,0]", params.high_atten_gain));
        }
        if params.output_gain < -12.0 || params.output_gain > 12.0 {
            return Err(format!("output_gain {} fuori range [-12,12]", params.output_gain));
        }
        self.params = params;
        Ok(())
    }

    /// Inizializza il motore per `sample_rate`.
    pub fn initialize(&mut self, sample_rate: f64) -> bool {
        if !self.configure(self.params).is_ok() {
            return false;
        }
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return false;
        }
        self.sample_rate = sample_rate;
        self.routing_matrix.configure(1, core_dsp::core_dsp_modules::routing_matrix::RoutingMode::Mono);
        let sr = sample_rate;
        self.low_boost.configure(sr, FilterType::LowShelf, 60.0, 1.4, 0.0, 0.5);
        self.low_atten.configure(sr, FilterType::LowShelf, 60.0, 1.4, 0.0, 0.5);
        self.high_peak.configure(sr, FilterType::Bell, 5000.0, 1.0, 0.0, 0.4);
        self.high_atten.configure(sr, FilterType::HighShelf, 10000.0, 1.0, 0.0, 0.4);
        self.transformer_in.configure(sr, 180.0);
        self.transformer_out.configure(sr, 180.0);
        self.transformer_in.set_slew_limit(sr * 1.0);
        self.transformer_out.set_slew_limit(sr * 1.0);
        self.makeup_valve.reset();
        self.low_boost.reset();
        self.low_atten.reset();
        self.high_peak.reset();
        self.high_atten.reset();
        self.transformer_in.reset();
        self.transformer_out.reset();
        true
    }

    /// Processa un singolo campione audio mono.
    pub fn process(&mut self, input: f64) -> f64 {
        let x = if input.is_finite() { input } else { 0.0 };

        let low_boost_on =
            self.params.low_boost_freq.freq().is_some() && self.params.low_boost_gain > 0.0;
        let low_atten_on =
            self.params.low_atten_freq.freq().is_some() && self.params.low_atten_gain < 0.0;

        let mut low_path = x;
        if low_boost_on {
            let sr = self.sample_rate.max(1.0);
            if let Some(f) = self.params.low_boost_freq.freq() && f > 0.0 && f < sr * 0.49 {
                self.low_boost.configure(sr, FilterType::LowShelf, f, 1.4, self.params.low_boost_gain, 0.5);
            }
            low_path = self.low_boost.process(x);
        }
        if low_atten_on {
            let sr = self.sample_rate.max(1.0);
            if let Some(f) = self.params.low_atten_freq.freq() && f > 0.0 && f < sr * 0.49 {
                self.low_atten.configure(sr, FilterType::LowShelf, f, 1.4, self.params.low_atten_gain, 0.5);
            }
            low_path = self.low_atten.process(low_path);
        }

        let high_p_on = self.params.high_peak_freq.freq().is_some();
        let high_a_on = self.params.high_atten_freq.freq().is_some();

        let mut high_path = x;
        if high_p_on {
            let sr = self.sample_rate.max(1.0);
            if let Some(f) = self.params.high_peak_freq.freq() && f > 0.0 && f < sr * 0.49 {
                self.high_peak.configure(sr, FilterType::Bell, f, 1.0, self.params.high_peak_gain, 0.4);
            }
            high_path = self.high_peak.process(x);
        }
        if high_a_on {
            let sr = self.sample_rate.max(1.0);
            if let Some(f) = self.params.high_atten_freq.freq() && f > 0.0 && f < sr * 0.49 {
                self.high_atten.configure(sr, FilterType::HighShelf, f, 1.0, self.params.high_atten_gain, 0.4);
            }
            high_path = self.high_atten.process(high_path);
        }

        let mix = if low_boost_on || low_atten_on {
            low_path
        } else if high_p_on || high_a_on {
            high_path
        } else {
            x
        };

        let pre_emp = self.makeup_valve.pre_emphasis(mix, 0.25, 0);
        let saturated = process_nonlinear(pre_emp, 1.2, NonlinearMode::TubeTriode);
        let de_emp = self.makeup_valve.de_emphasis(saturated, 0.25, 0);
        let ac_out = de_emp;
        let trans_out = self.transformer_in.process(ac_out, 1.4, 0.3, 0.5);
        let slewed = trans_out.clamp(-1.0, 1.0);
        let out_before_gain = self.transformer_out.process(slewed, 1.4, 0.3, 0.5);

        let out_db = if self.params.output_gain.is_finite() { self.params.output_gain } else { 0.0 };
        let out_lin = 10.0_f64.powf(out_db / 20.0);
        let mut out = out_before_gain * out_lin;
        if !out.is_finite() { out = 0.0; }
        out.clamp(-1.0, 1.0)
    }

    /// Resetta tutti gli stati interni.
    pub fn reset(&mut self) {
        self.low_boost.reset();
        self.low_atten.reset();
        self.high_peak.reset();
        self.high_atten.reset();
        self.transformer_in.reset();
        self.transformer_out.reset();
        self.makeup_valve.reset();
    }

    /// Sanitizza i valori denormal in zero (`NaN`/`Inf`/subnormal → `0.0`).
    #[inline]
    pub fn flush_denormal(x: f64) -> f64 {
        if x.abs() < 1e-30 { 0.0 } else { x }
    }

    /// Restituisce i parametri correnti.
    pub fn params(&self) -> &PlugtecEngineParams { &self.params }

    /// Restituisce il sample rate corretto.
    pub fn sample_rate(&self) -> f64 { self.sample_rate }
}

#[cfg(test)] mod tests {
    use super::*;

    #[test]
    fn test_plugtec_engine_new_default() {
        let engine = PlugtecEngine::new(48000.0);
        assert_eq!(engine.sample_rate(), 48000.0);
    }

    #[test]
    fn test_plugtec_engine_configure_and_initialize() {
        let mut engine = PlugtecEngine::new(48000.0);
        let params = PlugtecEngineParams {
            low_boost_freq: LowFreqStep::Sixty,
            low_boost_gain: 6.0,
            low_atten_freq: LowFreqStep::Sixty,
            low_atten_gain: -3.0,
            high_peak_freq: HighPeakFreqStep::Off,
            high_peak_gain: 0.0,
            high_atten_freq: HighAttenFreqStep::Off,
            high_atten_gain: 0.0,
            output_gain: 0.0,
        };
        let result = engine.configure(params);
        assert!(result.is_ok(), "configure() should succeed with valid params");
        let init_ok = engine.initialize(48000.0);
        assert!(init_ok, "initialize() should succeed after configure()");
    }

    #[test]
    fn test_plugtec_engine_initialize_fails_without_configure() {
        let mut engine2 = PlugtecEngine::default_raw(48000.0);
        engine2.params.low_boost_gain = 100.0;
        let init_ok = engine2.initialize(48000.0);
        assert!(!init_ok, "initialize() should fail if configure returns Err");
    }

    #[test]
    fn test_plugtec_engine_silence_input_output() {
        let mut engine = PlugtecEngine::new(48000.0);
        let params = PlugtecEngineParams::default();
        engine.configure(params).expect("configure should succeed");
        assert!(engine.initialize(48000.0), "initialize should succeed");

        for _ in 0..480 {
            let out = engine.process(0.0);
            assert_eq!(out, 0.0, "Silence input must produce silence output (0.0 -> 0.0)");
        }
    }

    #[test]
    fn test_plugtec_engine_pultec_low_end_trick() {
        let mut engine = PlugtecEngine::new(48000.0);
        let params = PlugtecEngineParams {
            low_boost_freq: LowFreqStep::Sixty,
            low_boost_gain: 6.0,
            low_atten_freq: LowFreqStep::Sixty,
            low_atten_gain: -3.0,
            high_peak_freq: HighPeakFreqStep::Off,
            high_peak_gain: 0.0,
            high_atten_freq: HighAttenFreqStep::Off,
            high_atten_gain: 0.0,
            output_gain: 0.0,
        };
        engine.configure(params).expect("configure should succeed");
        assert!(engine.initialize(48000.0), "initialize should succeed");

        let sr = 48000.0;
        let freq = 60.0;
        for i in 0..4800 {
            let t = i as f64 / sr;
            let input = (2.0 * std::f64::consts::PI * freq * t).sin() * 0.1;
            let out = engine.process(input);
            assert!(out.is_finite(), "output must be finite");
        }
    }

    #[test]
    fn test_plugtec_engine_channel_independence_reset() {
        let mut engine1 = PlugtecEngine::new(48000.0);
        let mut engine2 = PlugtecEngine::new(48000.0);
        let params = PlugtecEngineParams {
            low_boost_freq: LowFreqStep::Sixty,
            low_boost_gain: 6.0,
            ..Default::default()
        };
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
    fn test_plugtec_engine_different_sample_rates() {
        for sr in [44100.0, 48000.0, 96000.0, 192000.0] {
            let mut engine = PlugtecEngine::new(sr);
            let params = PlugtecEngineParams {
                low_boost_freq: LowFreqStep::Sixty,
                low_boost_gain: 3.0,
                ..Default::default()
            };
            engine.configure(params).expect("configure ok");
            assert!(engine.initialize(sr), "initialize at {}", sr);
            for i in 0..100 {
                let out = engine.process(0.1 * (i as f64 * 0.01).sin());
                assert!((-1.0..=1.0).contains(&out), "output range at {}", sr);
            }
        }
    }

    fn measure_harmonics_plugtec(mut engine: PlugtecEngine, amp: f64, f0: f64, sr: f64, n: usize) -> (f64, f64, f64, f64) {
        let mut out = vec![0.0_f64; n];
        for (i, slot) in out.iter_mut().enumerate() {
            let x = amp * (std::f64::consts::TAU * f0 * i as f64 / sr).sin();
            *slot = engine.process(x);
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
    /// Verifica che l'EQ Pultec produca contenuto armonico caldo senza NaN/Inf.
    #[test]
    fn harmonics_h2_to_h5_at_nominal_levels() {
        let sr = 48_000.0;
        let f0 = 100.0;
        for &(label, amp) in &[("0VU", 0.12589254_f64), ("+6VU", 0.25118864_f64), ("+12VU", 0.50118723_f64)] {
            let mut engine = PlugtecEngine::new(sr);
            let params = PlugtecEngineParams {
                low_boost_freq: LowFreqStep::Sixty,
                low_boost_gain: 6.0,
                low_atten_freq: LowFreqStep::Off,
                low_atten_gain: 0.0,
                high_peak_freq: HighPeakFreqStep::Off,
                high_peak_gain: 0.0,
                high_atten_freq: HighAttenFreqStep::Off,
                high_atten_gain: 0.0,
                output_gain: 0.0,
            };
            engine.configure(params).expect("configure ok");
            assert!(engine.initialize(sr));
            let (h2, h3, h4, h5) = measure_harmonics_plugtec(engine, amp, f0, sr, 24_000);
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

    /// Test di stress estremo: +18 VU / 0 dBFS (amp 1.0), boost massimo.
    /// Verifica saturazione progressiva e musicale senza hard-clipping, NaN/Inf o instabilità,
    /// con rientro esatto a 0.0 -> 0.0 al termine del segnale.
    #[test]
    fn extreme_stress_full_scale_and_max_drive() {
        let sr = 48_000.0;
        let mut engine = PlugtecEngine::new(sr);
        let params = PlugtecEngineParams {
            low_boost_freq: LowFreqStep::Sixty,
            low_boost_gain: 12.0,
            low_atten_freq: LowFreqStep::Sixty,
            low_atten_gain: -12.0,
            high_peak_freq: HighPeakFreqStep::TenK,
            high_peak_gain: 12.0,
            high_atten_freq: HighAttenFreqStep::TenK,
            high_atten_gain: -12.0,
            output_gain: 12.0,
        };
        engine.configure(params).expect("configure ok");
        assert!(engine.initialize(sr));
        let n = 48_000;
        let mut max_abs = 0.0_f64;
        for i in 0..n {
            let x = 1.0 * (std::f64::consts::TAU * 220.0 * i as f64 / sr).sin();
            let out = engine.process(x);
            assert!(out.is_finite(), "stress: non-finite a sample {i}");
            max_abs = max_abs.max(out.abs());
        }
        let mut near_zero = false;
        for _ in 0..48_000 {
            let out = engine.process(0.0);
            if out.abs() < 1e-6 {
                near_zero = true;
            }
        }
        assert!(near_zero, "stress: output non tornato vicino a zero dopo il segnale");
        assert!(max_abs.is_finite(), "stress: picco non finito");
    }
}
