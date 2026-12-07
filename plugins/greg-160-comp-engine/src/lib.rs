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

use core_dsp::core_dsp_modules::nonlinear_stages::AcCoupling;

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
    fn value(self) -> f64 {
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
    ratio: f64,
    knee_width: f64,
    attack_ms: f64,
    release_ms: f64,
    output_gain_db: f64,
    sidechain_hpf_hz: f64,
    peakstop_enabled: bool,
    peakstop_threshold_db: f64,
    env_fast: f64,
    env_slow: f64,
    gain_reduction_db: f64,
    sidechain: SidechainProcessor<f64>,
    input_transformer: TransformerHysteresis,
    output_transformer: TransformerHysteresis,
    input_fet: SolidStateStage,
    output_fet: SolidStateStage,
    ac_coupling: AcCoupling,
    silent_run: u32,
}

impl Vca160Engine {
    /// Crea un nuovo motore con i parametri di default al sample rate dato.
    pub fn new(sample_rate: f64) -> Self {
        let sr = sample_rate.max(1.0);
        let mut engine = Self {
            sample_rate: sr,
            version: Vca160Model::default(),
            threshold_db: -10.0,
            ratio: DbxRatio::R4.value(),
            knee_width: 1.5,
            attack_ms: 5.0,
            release_ms: 100.0,
            output_gain_db: 0.0,
            sidechain_hpf_hz: 30.0,
            peakstop_enabled: false,
            peakstop_threshold_db: -6.0,
            env_fast: 0.0,
            env_slow: 0.0,
            gain_reduction_db: 0.0,
            sidechain: SidechainProcessor::default(),
            input_transformer: TransformerHysteresis::new(),
            output_transformer: TransformerHysteresis::new(),
            input_fet: SolidStateStage::new(SolidStateModel::GregDiscreteVcaGold, sr),
            output_fet: SolidStateStage::new(SolidStateModel::GregDiscreteVcaGold, sr),
            ac_coupling: AcCoupling::new(),
            silent_run: 0,
        };
        let _ = engine.configure(sr);
        engine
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
        let _ = self.ac_coupling.configure(sr, Some(7.0));
        self.update_envelope_times();
        self.reset();
        Ok(())
    }

    /// Resetta lo stato interno del motore preservando sample rate e costanti di tempo.
    pub fn reset(&mut self) {
        self.env_fast = 0.0;
        self.env_slow = 0.0;
        self.gain_reduction_db = 0.0;
        self.silent_run = 0;
        self.sidechain.reset();
        self.input_transformer.reset();
        self.output_transformer.reset();
        self.input_fet.reset();
        self.output_fet.reset();
        self.ac_coupling.reset();
    }

    /// Imposta il modello hardware.
    pub fn set_version(&mut self, version: Vca160Model) {
        self.version = version;
    }

    /// Imposta la soglia di compressione in dB.
    pub fn set_threshold_db(&mut self, db: f64) {
        self.threshold_db = if db.is_finite() { db } else { -10.0 };
    }

    /// Imposta il rapporto di compressione (valore negativo = Infinity+).
    pub fn set_ratio(&mut self, ratio: f64) {
        self.ratio = if ratio.is_finite() && ratio != 0.0 {
            ratio
        } else {
            1.0
        };
    }

    /// Abilita/configura il limitatore `PeakStop` (165A).
    /// Quando disabilitato o sotto soglia, è completamente trasparente.
    pub fn set_peakstop(&mut self, enabled: bool, threshold_db: f64) {
        self.peakstop_enabled = enabled;
        self.peakstop_threshold_db = if threshold_db.is_finite() {
            threshold_db.clamp(-24.0, 24.0)
        } else {
            -6.0
        };
    }

    /// Imposta la larghezza del knee in dB.
    pub fn set_knee_width(&mut self, knee_width: f64) {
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
        // Kept for API compatibility; attack/release times are now handled directly
        // in process_with_detector_key using single-pole 1.5ms detector.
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
        let key = self.sidechain.process_key(driven, external_key, use_external);
        self.process_with_detector_key(driven, key)
    }

    /// Processa un campione usando una chiave detector già filtrata e opzionalmente linkata tra canali.
    #[inline]
    pub fn process_with_detector_key(&mut self, driven: f64, detector_key: f64) -> f64 {
        if !driven.is_finite() {
            return 0.0;
        }
        let clean_key = if detector_key.is_finite() { detector_key } else { 0.0 };

        // Silenzio digitale assoluto: traccia i campioni di zero consecutivi
        // e, dopo una soglia, forza l'uscita a esattamente 0.0 (0.0 -> 0.0).
        if driven == 0.0 && clean_key == 0.0 {
            self.silent_run = self.silent_run.saturating_add(1);
        } else {
            self.silent_run = 0;
        }
        if self.silent_run > 512 && self.gain_reduction_db < 1e-3 {
            return 0.0;
        }

        // --- Sidechain RMS logaritmico veloce a 1-pole (1.5 ms, 65% peak / 35% RMS) ---
        // Sostituisce il vecchio RMS a 2 poli (ripple < 0.1 dB @ 50 Hz) con un integratore
        // a singolo polo che garantisce attacco reattivo e transienti pieni e brillanti.
        let key_abs = clean_key.abs();
        // Coefficiente alpha per tau = 1.5 ms a 48 kHz: alpha = exp(-1.0 / (tau * fs))
        // con tau = 1.5e-3 / 2.3 ≈ 0.65 ms per salita 10-90%, quindi a 48 kHz:
        let tau_1ms = 1.5e-3_f64; // 1.5 ms attack time constant
        let alpha = (-1.0 / (tau_1ms * self.sample_rate)).exp().clamp(0.0, 1.0);
        // Miscelazione 65% picco / 35% RMS: takes the faster peak-following path
        let peak_component = if key_abs > self.env_fast { key_abs } else { 0.0 };
        self.env_fast = alpha * peak_component + (1.0 - alpha) * self.env_fast;
        let rms_component = key_abs * key_abs;
        self.env_slow = alpha * rms_component + (1.0 - alpha) * self.env_slow;
        // Mix: 65% picco (ampiezza) + 35% RMS (potenza) per caratteristica tonale DBX.
        // env_slow traccia il mean-square: 10*log10(mean-square) = 20*log10(RMS), quindi
        // entrambe le componenti sono in dBFS reali sul detector (0 VU = -18 dBFS).
        let peak_db = 20.0 * self.env_fast.max(1.0e-24).log10();
        let rms_db = 10.0 * self.env_slow.max(1.0e-24).log10();
        let mut level_db = 0.65 * peak_db + 0.35 * rms_db;
        if level_db.is_nan() || level_db.is_infinite() {
            level_db = 0.0;
        }

        // --- Calcolo gain reduction target (OverEasy / Hard Knee C1) ---
        let over_db = level_db - self.threshold_db;
        let knee = self.knee_width.max(0.001);
        let half_knee = 0.5 * knee;

        let target_reduction = if self.ratio < 0.0 {
            // Infinity+ (DBX 160X/A): compressione inversa sotto soglia, limiting sopra soglia
            if level_db < self.threshold_db {
                ((self.threshold_db - level_db) * 0.5).clamp(0.0, 24.0)
            } else {
                (over_db * 0.99).clamp(0.0, 60.0)
            }
        } else {
            let ratio = if self.ratio.is_finite() && self.ratio >= 1.0 {
                self.ratio
            } else {
                1.0
            };
            let slope = 1.0 - 1.0 / ratio;
            if over_db <= -half_knee {
                0.0
            } else if over_db >= half_knee {
                (over_db * slope).clamp(0.0, 60.0)
            } else {
                let u = over_db + half_knee;
                (slope * u * u / (2.0 * knee)).clamp(0.0, 60.0)
            }
        };

        // --- Inviluppo logaritmico reale della gain reduction: attacco e rilascio
        // calcolati da attack_ms / release_ms (niente tempi hardcoded a 0 ms / 0.001).
        // alpha = exp(-1 / (tau * sample_rate)) è il coefficiente di ritenzione IIR a
        // singolo polo: valore vicino a 1.0 = lento, vicino a 0.0 = istantaneo. ---
        let a_atk = (-1.0 / ((self.attack_ms.max(0.05) * 1e-3) * self.sample_rate)).exp();
        let a_rel = (-1.0 / ((self.release_ms.max(5.0) * 1e-3) * self.sample_rate)).exp();
        if target_reduction > self.gain_reduction_db {
            self.gain_reduction_db =
                target_reduction + a_atk * (self.gain_reduction_db - target_reduction);
        } else {
            self.gain_reduction_db =
                target_reduction + a_rel * (self.gain_reduction_db - target_reduction);
        }
        self.gain_reduction_db = self.gain_reduction_db.clamp(0.0, 60.0);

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

        let input_attenuation = 0.35_f64; // -9 dB real headroom (input attenuator of real 1176/160)
        let attenuated_driven = driven * input_attenuation;

        let mut post_vca = attenuated_driven * gr_linear * makeup;

        // --- PeakStop (165A): trasparente se disattivato o sotto soglia; limita dolcemente solo l'eccesso ---
        if self.peakstop_enabled {
            let thresh_lin = 10.0_f64.powf(self.peakstop_threshold_db.clamp(-24.0, 24.0) / 20.0);
            let abs_v = post_vca.abs();
            if abs_v > thresh_lin {
                let excess = abs_v - thresh_lin;
                let soft_range = (thresh_lin * 0.15).max(1.0e-6);
                let limited = thresh_lin + soft_range * (excess / soft_range).tanh();
                post_vca = post_vca.signum() * limited;
            }
        }

        // --- Stadio uscita fisico VCA (calibrato a 0 VU = -18 dBFS) ---
        // Nessun HEADROOM_PAD artificiale: VCA e trasformatore operano al livello di riferimento corretto.
        let after_vca_out = self.output_fet.process_sample(post_vca, 0.25);
        let after_xfmr_out = self.output_transformer.process(after_vca_out, 1.0, 0.03, 0.1);
        // Recupera il guadagno dall'attenuatore d'ingresso 0.35 (guadagno netto = 1.0)
        let recovered = after_xfmr_out * (1.0 / input_attenuation);
        let out = self.ac_coupling.process(recovered, 0);

        if out.is_finite() {
            out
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
        engine.set_ratio(f64::INFINITY);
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

    #[test]
    fn transient_punch_and_50hz_thd_and_peakstop_transparency() {
        let sr = 48_000.0;
        let mut engine = Vca160Engine::new(sr);
        engine.configure(sr).unwrap();
        engine.set_threshold_db(-20.0);
        engine.set_ratio(8.0);
        engine.set_knee_width(1.5);
        engine.set_attack_ms(10.0);
        engine.set_release_ms(100.0);
        engine.set_peakstop(false, -6.0);

        // 1) Transient punch: initial spike (1.0) vs steady sustain (0.5)
        let mut initial_peak = 0.0_f64;
        for _ in 0..8 {
            initial_peak = initial_peak.max(engine.process(0.85).abs());
        }
        let gr_initial = engine.gain_reduction_db();
        for _ in 0..4800 {
            let _ = engine.process(0.5);
        }
        let gr_sustain = engine.gain_reduction_db();
        assert!(
            gr_initial < gr_sustain - 5.0,
            "DBX 160/165 initial transient GR ({gr_initial:.2} dB) must be much lower than sustain GR ({gr_sustain:.2} dB)"
        );
        assert!(initial_peak > 0.75, "initial transient peak attenuated too much: {initial_peak:.4}");

        // 2) PeakStop disabled or below threshold must NOT clip transients
        let mut clean = Vca160Engine::new(sr);
        clean.configure(sr).unwrap();
        clean.set_threshold_db(0.0);
        clean.set_ratio(1.0);
        clean.set_peakstop(false, -12.0);
        let out_off = clean.process(0.8);

        clean.reset();
        clean.set_peakstop(true, 0.0); // threshold 0 dB (1.0) > input 0.8
        let out_below = clean.process(0.8);
        assert!(
            (out_off - out_below).abs() < 1e-6,
            "PeakStop below threshold altered transient: off={out_off}, below={out_below}"
        );
        assert!(out_off > 0.35, "PeakStop disabled clipped transient: {out_off}");

        // 3) 50 Hz sine THD remains clean
        engine.reset();
        engine.set_ratio(4.0);
        let n = 48_000;
        let mut out = vec![0.0_f64; n];
        for (i, slot) in out.iter_mut().enumerate() {
            let x = 0.5 * (std::f64::consts::TAU * 50.0 * i as f64 / sr).sin();
            *slot = engine.process(x);
        }
        let tail = &out[24_000..];
        let len = tail.len() as f64;
        let (mut re1, mut im1) = (0.0_f64, 0.0_f64);
        let mut energy = 0.0_f64;
        for (k, &s) in tail.iter().enumerate() {
            let a = std::f64::consts::TAU * 50.0 * k as f64 / sr;
            re1 += s * a.cos();
            im1 -= s * a.sin();
            energy += s * s;
        }
        let fund = 2.0 * (re1 * re1 + im1 * im1) / (len * len);
        let thd = ((energy / len - fund).max(0.0) / fund.max(1e-24)).sqrt();
        assert!(thd < 0.02, "DBX 160/165 50 Hz sine THD too high: {:.2}%", thd * 100.0);
    }

    fn measure_harmonics(mut engine: Vca160Engine, amp: f64, f0: f64, sr: f64, n: usize) -> (f64, f64, f64, f64) {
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

    #[test]
    fn harmonics_h2_to_h5_at_nominal_levels() {
        let sr = 48_000.0;
        let f0 = 100.0;
        for &(label, amp) in &[("0VU", 0.12589254_f64), ("+6VU", 0.25118864_f64), ("+12VU", 0.50118723_f64)] {
            let mut engine = Vca160Engine::new(sr);
            engine.configure(sr).unwrap();
            engine.set_threshold_db(-24.0);
            engine.set_ratio(8.0);
            engine.set_knee_width(1.5);
            engine.set_attack_ms(0.1);
            engine.set_release_ms(100.0);
            engine.set_peakstop(false, -6.0);
            let (h2, h3, h4, h5) = measure_harmonics(engine, amp, f0, sr, 24_000);
            assert!(h2.is_finite() && h3.is_finite() && h4.is_finite() && h5.is_finite(),
                "{label}: armoniche non finite (h2={h2}, h3={h3}, h4={h4}, h5={h5})");
            assert!(h2 > 1e-4 || h3 > 1e-4,
                "{label}: nessuna armonica significativa (h2={h2:.6}, h3={h3:.6})");
        }
    }

    #[test]
    fn extreme_stress_full_scale_and_max_drive() {
        let sr = 48_000.0;
        let mut engine = Vca160Engine::new(sr);
        engine.configure(sr).unwrap();
        engine.set_threshold_db(-40.0);
        engine.set_ratio(20.0);
        engine.set_knee_width(1.5);
        engine.set_attack_ms(0.02);
        engine.set_release_ms(50.0);
        engine.set_peakstop(false, -6.0);
        let n = 48_000;
        let mut max_abs = 0.0_f64;
        for i in 0..n {
            let x = 1.0 * (std::f64::consts::TAU * 220.0 * i as f64 / sr).sin();
            let out = engine.process(x);
            assert!(out.is_finite(), "stress: non-finite a sample {i}");
            max_abs = max_abs.max(out.abs());
        }
        assert!(engine.gain_reduction_db() > 10.0,
            "stress: GR insufficiente ({:.2} dB)", engine.gain_reduction_db());
        let mut zero_reached = false;
        for _ in 0..48_000 {
            let out = engine.process(0.0);
            if out == 0.0 { zero_reached = true; }
        }
        assert!(zero_reached, "stress: output non tornato a 0.0 dopo il segnale");
        assert!(max_abs.is_finite(), "stress: picco non finito");
    }

    /// (a) GR >= 18 dB su burst a -12 dBFS, soglia minima (-60 dB) e ratio Infinity (100:1).
    #[test]
    fn gr_at_least_18db_on_minus_12_dbfs_burst() {
        let sr = 48_000.0;
        let mut engine = Vca160Engine::new(sr);
        engine.configure(sr).unwrap();
        engine.set_threshold_db(-60.0);
        engine.set_ratio(100.0); // Infinity
        engine.set_knee_width(0.01);
        engine.set_attack_ms(0.02);
        engine.set_release_ms(200.0);
        engine.set_output_gain_db(0.0);
        engine.set_peakstop(false, -6.0);
        engine.set_sidechain_hpf_hz(30.0);
        let amp = 0.251_188_64_f64; // -12 dBFS
        for _ in 0..5000 {
            engine.process(amp);
        }
        assert!(
            engine.gain_reduction_db() >= 18.0,
            "GR burst -12 dBFS: {:.2} dB (atteso >= 18 dB)",
            engine.gain_reduction_db()
        );
    }

    /// (b) Finestra transiente: primi 2 ms. Attack 30 ms vs 0.02 ms, delta >= 6 dB sul picco.
    #[test]
    fn transient_window_attack_slow_vs_fast_first_2ms() {
        let sr = 48_000.0;
        let n = (sr * 0.002) as usize;

        let make = |attack_ms: f64| -> Vca160Engine {
            let mut e = Vca160Engine::new(sr);
            e.configure(sr).unwrap();
            e.set_threshold_db(-40.0);
            e.set_ratio(100.0);
            e.set_knee_width(0.01);
            e.set_attack_ms(attack_ms);
            e.set_release_ms(1000.0);
            e.set_output_gain_db(0.0);
            e.set_peakstop(false, -6.0);
            e.set_sidechain_hpf_hz(30.0);
            e
        };

        let mut peak_slow = 0.0_f64;
        let mut e_slow = make(30.0);
        for _ in 0..n {
            peak_slow = peak_slow.max(e_slow.process(1.0).abs());
        }

        let mut peak_fast = 0.0_f64;
        let mut e_fast = make(0.02);
        for _ in 0..n {
            peak_fast = peak_fast.max(e_fast.process(1.0).abs());
        }

        let delta_db = 20.0 * (peak_slow / peak_fast.max(1e-12)).log10();
        assert!(
            delta_db >= 6.0,
            "transiente primi 2 ms: slow={peak_slow:.4} fast={peak_fast:.4} delta={delta_db:.2} dB (atteso >= 6 dB)"
        );
    }

    /// (c) Risposta a 16 kHz piatta entro ±0.5 dB rispetto a 1 kHz (sotto soglia: GR = 0).
    #[test]
    fn response_16khz_flat_within_0_5_db() {
        let sr = 48_000.0;
        let n = 48_000;
        let amp = 0.05;

        let engine = |threshold_db: f64| -> Vca160Engine {
            let mut e = Vca160Engine::new(sr);
            e.configure(sr).unwrap();
            e.set_threshold_db(threshold_db);
            e.set_ratio(8.0);
            e.set_knee_width(1.5);
            e.set_attack_ms(5.0);
            e.set_release_ms(100.0);
            e.set_output_gain_db(0.0);
            e.set_peakstop(false, -6.0);
            e.set_sidechain_hpf_hz(30.0);
            e
        };

        let fundamental = |e: &mut Vca160Engine, freq: f64| -> f64 {
            let (mut re, mut im) = (0.0_f64, 0.0_f64);
            for i in 0..n {
                let x = amp * (std::f64::consts::TAU * freq * i as f64 / sr).sin();
                let y = e.process(x);
                let a = std::f64::consts::TAU * freq * i as f64 / sr;
                re += y * a.cos();
                im -= y * a.sin();
            }
            2.0 * (re * re + im * im).sqrt() / n as f64
        };

        let mut e1k = engine(-20.0);
        let mut e16k = engine(-20.0);
        let g1k = fundamental(&mut e1k, 1_000.0) / amp;
        let g16k = fundamental(&mut e16k, 16_000.0) / amp;
        let delta_db = 20.0 * (g16k / g1k.max(1e-12)).log10();
        assert!(
            delta_db.abs() <= 0.5,
            "risposta 16 kHz vs 1 kHz: {delta_db:.3} dB (atteso entro ±0.5 dB)"
        );
    }
}
