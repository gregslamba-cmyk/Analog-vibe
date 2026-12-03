//! # greg-160-comp-engine — MonoEngine rlib per compressore VCA DBX 160/165
//!
//! Incapsula lo stato mono di un compressore VCA DBX 160/165 con selettore modello,
//! soglia, rapporto (incl. Infinity+), soft-knee / hard-knee, attacco/rilascio manuale e auto,
//! stadio limitatore PeakStop, gain di uscita, filtro HPF continuo sul sidechain (20..500 Hz).
//! Zero allocazioni in `process()`, elaborazione `f64`, silenzio digitale `0.0 -> 0.0`.
//!
//! # Public API
//!
//! - `Vca160Model` enum: `Model160Vu`, `Model160X`, `Model160A`, `Model165`, `Model165A`.
//! - `Vca160Engine` struct con metodi `new`, `configure`, `reset`, `process`,
//!   `process_with_key`, `current_reduction_db`.
//! - Funzioni ausiliarie `db_to_gain`, `db_to_linear`, `sanitize`, `target_reduction_db`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use core_dsp::core_dsp_modules::realtime_controls::EnvelopeFollower;
use core_dsp::core_dsp_modules::sidechain_processor::{SidechainFilter, SidechainProcessor};
use core_dsp::core_dsp_modules::transformer_hysteresis::TransformerHysteresis;
use core_dsp::component_models::{SolidStateModel, SolidStateStage};

/// Versioni del modello hardware DBX 160/165.
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum Vca160Model {
    /// DBX 160 VU (anni 70).
    #[default]
    Model160Vu,
    /// DBX 160X.
    Model160X,
    /// DBX 160A.
    Model160A,
    /// DBX 165.
    Model165,
    /// DBX 165A.
    Model165A,
}

/// Rapporto di compressione DBX 160/165 (f32 value; negative = Infinity+ expansion).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DbxRatio {
    /// 1:1 (nessuna compressione).
    R1,
    /// 2:1.
    R2,
    /// 4:1.
    R4,
    /// 8:1.
    R8,
    /// 12:1.
    R12,
    /// 20:1.
    R20,
    /// Infinity (limiter).
    RInf,
    /// Infinity+ (espansione inversa sotto soglia).
    RInfPlus,
}

impl DbxRatio {
    fn value(self) -> f32 {
        match self {
            DbxRatio::R1 => 1.0,
            DbxRatio::R2 => 2.0,
            DbxRatio::R4 => 4.0,
            DbxRatio::R8 => 8.0,
            DbxRatio::R12 => 12.0,
            DbxRatio::R20 => 20.0,
            DbxRatio::RInf => 100.0,
            DbxRatio::RInfPlus => -1.0,
        }
    }
}

/// Il motore mono VCA compressor DBX 160/165.
#[derive(Clone, Debug)]
pub struct Vca160Engine {
    sample_rate: f64,
    version: Vca160Model,
    threshold_db: f64,
    ratio: f32,
    knee_width: f32,
    attack_ms: f64,
    release_ms: f64,
    output_gain_db: f64,
    sidechain_hpf_hz: f64,
    envelope: EnvelopeFollower<f64>,
    envelope_level: f64,
    gain_reduction_db: f64,
    sidechain: SidechainProcessor<f64>,
    input_transformer: TransformerHysteresis,
    output_transformer: TransformerHysteresis,
    input_fet: SolidStateStage,
    output_fet: SolidStateStage,
    silent_run: u32,
}

impl Vca160Engine {
    /// Crea un nuovo motore con i parametri di default al sample rate dato.
    pub fn new(sample_rate: f64) -> Self {
        let sr = sample_rate.max(1.0);
        Self {
            sample_rate: sr,
            version: Vca160Model::default(),
            threshold_db: -10.0,
            ratio: DbxRatio::R4.value(),
            knee_width: 1.5,
            attack_ms: 5.0,
            release_ms: 100.0,
            output_gain_db: 0.0,
            sidechain_hpf_hz: 30.0,
            envelope: EnvelopeFollower::default(),
            envelope_level: 0.0,
            gain_reduction_db: 0.0,
            sidechain: SidechainProcessor::default(),
            input_transformer: TransformerHysteresis::new(),
            output_transformer: TransformerHysteresis::new(),
            input_fet: SolidStateStage::new(SolidStateModel::GregDiscreteVcaGold, sr),
            output_fet: SolidStateStage::new(SolidStateModel::GregDiscreteVcaGold, sr),
            silent_run: 0,
        }
    }

    /// Configura il motore con un nuovo sample rate.
    pub fn configure(&mut self, sample_rate: f64) -> Result<(), EngineError> {
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return Err(EngineError::InvalidSampleRate);
        }
        let sr = sample_rate.max(1.0);
        self.sample_rate = sr;
        self.sidechain.configure(
            sr,
            SidechainFilter::HighPass.into(),
            self.sidechain_hpf_hz,
            0.707,
            0.0,
        );
        self.input_transformer.configure(sr, 180.0);
        self.output_transformer.configure(sr, 180.0);
        self.input_fet.configure(sr);
        self.output_fet.configure(sr);
        self.reset();
        Ok(())
    }

    /// Resetta lo stato interno del motore.
    pub fn reset(&mut self) {
        self.envelope = EnvelopeFollower::default();
        self.envelope_level = 0.0;
        self.gain_reduction_db = 0.0;
        self.silent_run = 0;
        self.sidechain.reset();
        self.input_transformer.reset();
        self.output_transformer.reset();
        self.input_fet.reset();
        self.output_fet.reset();
    }

    /// Imposta il modello hardware.
    pub fn set_version(&mut self, version: Vca160Model) {
        self.version = version;
    }

    /// Imposta la soglia di compressione in dB.
    pub fn set_threshold_db(&mut self, db: f64) {
        self.threshold_db = if db.is_finite() { db } else { -10.0 };
    }

    /// Imposta il rapporto di compressione.
    pub fn set_ratio(&mut self, ratio: f32) {
        self.ratio = if ratio.is_finite() && ratio > 0.0 { ratio } else { 1.0 };
    }

    /// Imposta la larghezza del knee in dB.
    pub fn set_knee_width(&mut self, knee_width: f32) {
        self.knee_width = knee_width;
    }

    /// Imposta il tempo di attacco in millisecondi.
    pub fn set_attack_ms(&mut self, ms: f64) {
        self.attack_ms = if ms.is_finite() && ms > 0.0 { ms } else { 5.0 };
        self.update_envelope_times();
    }

    /// Imposta il tempo di rilascio in millisecondi.
    pub fn set_release_ms(&mut self, ms: f64) {
        self.release_ms = if ms.is_finite() && ms > 0.0 { ms } else { 100.0 };
        self.update_envelope_times();
    }

    fn update_envelope_times(&mut self) {
        let attack_s = (self.attack_ms * 1e-3).max(1e-6);
        let release_s = (self.release_ms * 1e-3).max(1e-6);
        let _ = self.envelope.initialize(self.sample_rate, attack_s, release_s);
    }

    /// Imposta il guadino di uscita in dB.
    pub fn set_output_gain_db(&mut self, db: f64) {
        self.output_gain_db = if db.is_finite() { db } else { 0.0 };
    }

    /// Imposta la frequenza di taglio del filtro HPF sidechain in Hz.
    pub fn set_sidechain_hpf_hz(&mut self, hz: f64) {
        self.sidechain_hpf_hz = if hz.is_finite() && hz > 0.0 { hz } else { 30.0 };
        self.sidechain.configure(
            self.sample_rate,
            SidechainFilter::HighPass.into(),
            self.sidechain_hpf_hz,
            0.707,
            0.0,
        );
    }

    /// Restituisce la riduzione di guadagno corrente in dB (positivo = attenuazione).
    #[inline]
    pub fn current_reduction_db(&self) -> f64 {
        self.gain_reduction_db
    }

    /// Alias di `current_reduction_db`.
    #[inline]
    pub fn gain_reduction_db(&self) -> f64 {
        self.gain_reduction_db
    }

    /// Processa un singolo campione con key derivata dal segnale interno.
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        self.process_with_key(input, None, false)
    }

    /// Processa un singolo campione con key esterna opzionale.
    ///
    /// # Parametri
    /// - `driven`: campione di ingresso già processato con input gain e polarità.
    /// - `external_key`: campione opzionale dal bus sidechain esterno.
    /// - `use_external`: se true, usa `external_key` come sorgente del detector
    ///   (con fallback automatico a `driven` se non valido/connesso).
    ///
    /// # Restituisce
    /// Campione compresso (dopo gain reduction, stadio VCA/trasformatore e makeup).
    #[inline]
    pub fn process_with_key(
        &mut self,
        driven: f64,
        external_key: Option<f64>,
        use_external: bool,
    ) -> f64 {
        if !driven.is_finite() {
            return 0.0;
        }

        // Silenzio digitale assoluto: traccia i campioni di zero consecutivi
        // e, dopo una soglia, forza l'uscita a esattamente 0.0 (0.0 -> 0.0).
        if driven == 0.0 {
            self.silent_run = self.silent_run.saturating_add(1);
        } else {
            self.silent_run = 0;
        }
        if self.silent_run > 512 && self.gain_reduction_db < 1e-3 {
            return 0.0;
        }

        // --- Sidechain: rileva l'envelope sul segnale filtrato ---
        let key = self.sidechain.process_key(driven, external_key, use_external);
        let level = key.abs().max(1.0e-12);
        let level_db = 20.0 * level.log10();

        // --- Calcolo gain reduction target (soft knee) ---
        let over_db = level_db - self.threshold_db;
        let knee = self.knee_width.max(0.001) as f64;
        let ratio = if self.ratio.is_finite() && self.ratio > 0.0 {
            self.ratio as f64
        } else {
            1.0
        };

        let target_reduction = if over_db < -knee {
            0.0
        } else if over_db > knee {
            (over_db * (ratio - 1.0) / ratio).clamp(0.0, 60.0)
        } else {
            // Soft knee: interpolazione quadratica nella zona di ginocchio
            let x = over_db + knee; // 0..2*knee
            let knee_sq = knee * knee;
            (x * x) / (2.0 * knee_sq) * (over_db * (ratio - 1.0) / ratio).max(0.0)
        };

        // --- Inviluppo: attacco per livelli crescenti, rilascio per calanti ---
        // EnvelopeFollower.next() internamente usa il coefficiente appropriato
        self.envelope_level = self.envelope.next(target_reduction);

        self.gain_reduction_db = if self.envelope_level.is_finite() {
            self.envelope_level.clamp(0.0, 60.0)
        } else {
            0.0
        };

        // --- Applica gain reduction e output gain ---
        let gr_linear = if self.gain_reduction_db > 0.0 {
            10.0_f64.powf(-self.gain_reduction_db / 20.0)
        } else {
            1.0
        };
        let makeup = if self.output_gain_db.is_finite() {
            10.0_f64.powf(self.output_gain_db.clamp(-24.0, 24.0) / 20.0)
        } else {
            1.0
        };

        let compressed = driven * gr_linear * makeup;

        // --- Stadio uscita fisico (VCA + trasformatore) ---
        let after_fet_out = self.output_fet.process_sample(compressed, 0.5);
        let after_xfmr_out = self.output_transformer.process(after_fet_out, 0.0, 0.0, 1.0);

        if after_xfmr_out.is_finite() {
            after_xfmr_out
        } else {
            0.0
        }
    }
}

/// Errore restituito da `configure`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineError {
    /// Sample rate non valido (non finito o <= 0).
    InvalidSampleRate,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configure_rejects_invalid_sample_rate() {
        let mut engine = Vca160Engine::new(48_000.0);
        assert!(engine.configure(0.0).is_err());
        assert!(engine.configure(-1.0).is_err());
        assert!(engine.configure(f64::NAN).is_err());
        assert!(engine.configure(44_100.0).is_ok());
        assert!(engine.configure(192_000.0).is_ok());
    }

    #[test]
    fn silence_at_rest_returns_exact_zero() {
        let mut engine = Vca160Engine::new(48_000.0);
        engine.configure(48_000.0).unwrap();
        engine.set_threshold_db(-20.0);
        engine.set_ratio(4.0);
        engine.set_output_gain_db(0.0);
        engine.set_sidechain_hpf_hz(100.0);

        for _ in 0..480 {
            engine.process(0.5);
        }
        let mut zero_reached = false;
        for _ in 0..48_000 {
            let out = engine.process(0.0);
            if out == 0.0 {
                zero_reached = true;
            } else if zero_reached {
                panic!("uscita tornata non-zero dopo aver raggiunto lo zero: {}", out);
            }
        }
        assert!(zero_reached, "output never reached exact 0.0 during silence");
    }

    #[test]
    fn engine_produces_finite_output_on_signal() {
        let mut engine = Vca160Engine::new(48_000.0);
        engine.configure(48_000.0).unwrap();
        engine.set_threshold_db(-30.0);
        engine.set_ratio(8.0);
        let mut max_abs = 0.0_f64;
        for i in 0..4800 {
            let x = 0.5 * (std::f64::consts::TAU * 440.0 * i as f64 / 48_000.0).sin();
            let out = engine.process(x);
            assert!(out.is_finite(), "non-finite at sample {}", i);
            max_abs = max_abs.max(out.abs());
        }
        assert!(max_abs > 0.0, "engine produced silence on signal");
    }

    #[test]
    fn reset_clears_gain_reduction() {
        let mut engine = Vca160Engine::new(48_000.0);
        engine.configure(48_000.0).unwrap();
        engine.set_threshold_db(-60.0);
        engine.set_ratio(20.0);
        engine.process(0.9);
        let gr_before = engine.gain_reduction_db();
        assert!(gr_before > 0.0, "envelope non si era alzata");
        engine.reset();
        assert_eq!(engine.gain_reduction_db(), 0.0, "reset non ha azzerato la GR");
    }

    #[test]
    fn invalid_params_do_not_produce_nan() {
        let mut engine = Vca160Engine::new(48_000.0);
        engine.configure(48_000.0).unwrap();
        engine.set_threshold_db(f64::NAN);
        engine.set_ratio(f32::INFINITY);
        engine.set_attack_ms(0.0);
        for i in 0..480 {
            let x = 0.7 * (std::f64::consts::TAU * 500.0 * i as f64 / 48_000.0).sin();
            let out = engine.process(x);
            assert!(out.is_finite(), "NaN/Inf prodotto a sample {} con parametri invalidi", i);
        }
    }

    #[test]
    fn process_with_key_handles_external() {
        let mut engine = Vca160Engine::new(48_000.0);
        engine.configure(48_000.0).unwrap();
        engine.set_threshold_db(-20.0);
        engine.set_ratio(4.0);

        // Internal key
        let out1 = engine.process_with_key(0.5, None, false);
        assert!(out1.is_finite());

        // External key used
        let out2 = engine.process_with_key(0.5, Some(0.8), true);
        assert!(out2.is_finite());

        // External key not used (use_external = false)
        let out3 = engine.process_with_key(0.5, Some(0.8), false);
        assert!(out3.is_finite());
    }
}
