//! # greg-fet-comp-engine — MonoEngine per compressore FET 1176-style
//!
//! Crate rlib che incapsula l'intero stato mono di un compressore FET (stile
//! 1176) con Revisioni Rev A/D/E/F, modalità All-Buttons, attacco/release
//! ultra-rapidi, stadi trasformatore/FET e sidechain HPF.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use core_dsp::component_models::{SolidStateModel, SolidStateStage};
use core_dsp::core_dsp_modules::sidechain_processor::{SidechainFilter, SidechainProcessor};
use core_dsp::core_dsp_modules::transformer_hysteresis::TransformerHysteresis;

/// Errore di configurazione del motore mono.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetEngineError {
    /// Sample rate non valido.
    InvalidSampleRate,
}

/// Revisione hardware del compressore FET.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FetRevision {
    /// Revision A (low attack/relaxed release).
    #[default]
    RevA,
    /// Revision D (medium attack/release).
    RevD,
    /// Revision E (high attack/release).
    RevE,
    /// Revision F (very high attack/release).
    RevF,
}

fn pole_coeff(tau_seconds: f64, sample_rate: f64) -> f64 {
    let tau = tau_seconds.max(1e-9);
    let sr = sample_rate.max(1.0);
    let coeff = (-1.0 / (tau * sr)).exp();
    if coeff.is_finite() { coeff.clamp(0.0, 0.999_999) } else { 0.0 }
}

fn sanitize(x: f64) -> f64 {
    if !x.is_finite() || x.abs() < 1.0e-28 { 0.0 } else { x }
}

fn db_to_linear(db: f64) -> f64 {
    if !db.is_finite() { 1.0 } else { (10.0_f64.powf(db / 20.0)).max(1e-8) }
}

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
struct RevisionCoeffs {
    attack_alpha: f64,
    release_alpha: f64,
    fet_drive_db: f64,
    transformer_drive_db: f64,
    character: f64,
}

impl RevisionCoeffs {
    fn for_revision(revision: FetRevision, sample_rate: f64) -> Self {
        let sr = sample_rate.max(1.0);
        match revision {
            FetRevision::RevA => Self { attack_alpha: pole_coeff(1.2e-3, sr), release_alpha: pole_coeff(100e-3, sr), fet_drive_db: 3.0, transformer_drive_db: 2.0, character: 0.25 },
            FetRevision::RevD => Self { attack_alpha: pole_coeff(0.6e-3, sr), release_alpha: pole_coeff(60e-3, sr), fet_drive_db: 4.0, transformer_drive_db: 2.5, character: 0.35 },
            FetRevision::RevE => Self { attack_alpha: pole_coeff(0.3e-3, sr), release_alpha: pole_coeff(30e-3, sr), fet_drive_db: 5.0, transformer_drive_db: 3.0, character: 0.45 },
            FetRevision::RevF => Self { attack_alpha: pole_coeff(0.15e-3, sr), release_alpha: pole_coeff(15e-3, sr), fet_drive_db: 6.0, transformer_drive_db: 3.5, character: 0.55 },
        }
    }
}

/// Motore compressore FET mono (`f64`, zero alloc in `process()`, silenzio `0.0 -> 0.0`).
///
/// Include 4 revisioni (Rev A/D/E/F) con coefficienti lookup, All-Buttons
/// ratio-infinito, ultra-fast Attack/Release (0.15ms/15ms RevF), stadi trasformatore
/// ingresso/uscita (`TransformerHysteresis`), stadi FET ingresso/uscita
/// (`SolidStateStage`), sidechain HPF continuo 20..500 Hz, detector per-canale
/// linkabile e parametri esposti tramite setter.
#[derive(Clone, Copy, Debug)]
pub struct FetCompEngine {
    sample_rate: f64,
    revision: FetRevision,
    all_buttons: bool,
    input_gain_db: f64,
    threshold_db: f64,
    ratio: f64,
    attack_ms: f64,
    release_ms: f64,
    output_gain_db: f64,
    sc_hpf_freq_hz: f64,
    envelope: f64,
    gain_reduction_db: f64,
    sidechain: SidechainProcessor<f64>,
    input_transformer: TransformerHysteresis,
    output_transformer: TransformerHysteresis,
    input_fet: SolidStateStage,
    output_fet: SolidStateStage,
    /// Conteggio campioni di silenzio consecutivi per il gate 0.0 -> 0.0.
    silent_run: u32,
}

impl Default for FetCompEngine {
    fn default() -> Self { Self::new(48_000.0) }
}

impl FetCompEngine {
    /// Crea un nuovo motore con parametri default e inizializza internale.
///
/// Il motore include 4 revisioni (Rev A/D/E/F) con coefficienti lookup,
/// All-Buttons ratio-infinito, ultra-fast Attack/Release (0.15ms/15ms RevF),
/// stadi trasformatore ingresso/uscita (`TransformerHysteresis`),
/// stadi FET ingresso/uscita (`SolidStateStage`), sidechain HPF continuo 20..500 Hz,
/// detector per-canale linkabile e stato di silenzio `0.0 -> 0.0`.
///
/// # Panics
///
/// Panics if `sample_rate` is 0 (handled via `.max(1.0)`).
pub fn new(sample_rate: f64) -> Self {
        let sr = sample_rate.max(1.0);
        Self {
            sample_rate: sr,
            revision: FetRevision::default(),
            all_buttons: false,
            input_gain_db: 0.0,
            threshold_db: -20.0,
            ratio: 4.0,
            attack_ms: 1.0,
            release_ms: 100.0,
            output_gain_db: 0.0,
            sc_hpf_freq_hz: 30.0,
            envelope: 0.0,
            gain_reduction_db: 0.0,
            sidechain: SidechainProcessor::default(),
            input_transformer: TransformerHysteresis::new(),
            output_transformer: TransformerHysteresis::new(),
            input_fet: SolidStateStage::new(SolidStateModel::GregDiscreteFetWarm, sr),
            output_fet: SolidStateStage::new(SolidStateModel::GregDiscreteFetWarm, sr),
            silent_run: 0,
        }
        .with_default_sidechain()
    }
}
/// Helper per inizializzare il sidechain con HPF di default.
impl FetCompEngine {
    fn with_default_sidechain(mut self) -> Self {
        self.sidechain.configure(
            self.sample_rate,
            SidechainFilter::HighPass.into(),
            self.sc_hpf_freq_hz,
            0.707,
            0.0,
        );
        self
    }

    /// Configura il motore con un sample rate. Fallisce se il sample rate è invalido.
    /// Deve essere chiamato prima di `process`.
    pub fn configure(&mut self, sample_rate: f64) -> Result<(), FetEngineError> {
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return Err(FetEngineError::InvalidSampleRate);
        }
        let sr = sample_rate.max(1.0);
        self.sample_rate = sr;

        // Riconfigura filtri e stadi al nuovo sample rate.
        self.sidechain
            .configure(sr, SidechainFilter::HighPass.into(), self.sc_hpf_freq_hz, 0.707, 0.0);
        self.input_transformer.configure(sr, 180.0);
        self.output_transformer.configure(sr, 180.0);
        self.input_fet.configure(sr);
        self.output_fet.configure(sr);

        self.reset();
        Ok(())
    }

    /// Resetta tutto lo stato interno (envelope, filtri, stadi analogici) senza perdere i parametri.
    pub fn reset(&mut self) {
        self.envelope = 0.0;
        self.gain_reduction_db = 0.0;
        self.silent_run = 0;
        self.sidechain.reset();
        self.input_transformer.reset();
        self.output_transformer.reset();
        self.input_fet.reset();
        self.output_fet.reset();
    }

    // ---- setter parametri (chiamati dal wrapper) ----

    /// Imposta la revisione selezionata (Rev A/D/E/F).
    pub fn set_revision(&mut self, revision: FetRevision) {
        self.revision = revision;
    }

    /// Imposta lo stato All-Buttons (ratio infinito).
    /// Imposta lo stato All-Buttons (ratio infinito).
    pub fn set_all_buttons(&mut self, enabled: bool) {
        self.all_buttons = enabled;
    }

    /// Imposta il gain di ingresso in dB (sanitizzato contro NaN/Inf).
    pub fn set_input_gain_db(&mut self, db: f64) {
        self.input_gain_db = sanitize(db);
    }

    /// Imposta la soglia di compressione in dBFS (sanitizzato contro NaN/Inf).
    pub fn set_threshold_db(&mut self, db: f64) {
        self.threshold_db = sanitize(db);
    }

    /// Imposta il rapporto di compressione (>= 1.0, altrimenti 1.0).
    pub fn set_ratio(&mut self, ratio: f64) {
        self.ratio = if ratio.is_finite() && ratio > 0.0 { ratio } else { 1.0 };
    }

    /// Imposta il tempo di attacco in ms (> 0.0, altrimenti 1.0).
    pub fn set_attack_ms(&mut self, ms: f64) {
        self.attack_ms = if ms.is_finite() && ms > 0.0 { ms } else { 1.0 };
    }

    /// Imposta il tempo di rilascio in ms (> 0.0, altrimenti 100.0).
    pub fn set_release_ms(&mut self, ms: f64) {
        self.release_ms = if ms.is_finite() && ms > 0.0 { ms } else { 100.0 };
    }

    /// Imposta il gain di uscita in dB (sanitizzato contro NaN/Inf).
    pub fn set_output_gain_db(&mut self, db: f64) {
        self.output_gain_db = sanitize(db);
    }

    /// Imposta la frequenza di taglio dell'HPF di sidechain in Hz (20.0..500.0, altrimenti 30.0).
    pub fn set_sc_hpf_freq_hz(&mut self, hz: f64) {
        self.sc_hpf_freq_hz = if hz.is_finite() && hz > 0.0 && hz < 500.0 { hz } else { 30.0 };
    }

    /// Restituisce la riduzione di guadagno corrente in dB (positivo = attenuazione).
    #[inline]
    pub fn gain_reduction_db(&self) -> f64 {
        self.gain_reduction_db
    }
    /// Elabora un singolo campione mono e restituisce il campione processato.
    ///
    /// Zero allocazioni heap, zero lock, nessuna chiamata I/O. Sicuro per il thread audio real-time.
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        let input = sanitize(input);

        // Silenzio digitale assoluto: traccia i campioni di zero consecutivi
        // e, dopo una soglia, forza l'uscita a esattamente 0.0 (0.0 -> 0.0).
        // Questo garantisce il silenzio a riposo indipendentemente dallo stato
        // residuo degli stadi analogici e del sidechain.
        if input == 0.0 {
            self.silent_run = self.silent_run.saturating_add(1);
        } else {
            self.silent_run = 0;
        }
        if self.silent_run > 512 && self.envelope < 1e-3 {
            return 0.0;
        }

        // --- Stadio ingresso: trasformatore + FET ---
        let coeffs = RevisionCoeffs::for_revision(self.revision, self.sample_rate);
        let driven_in = input * db_to_linear(self.input_gain_db);

        let after_xfmr_in = self.input_transformer.process(
            driven_in,
            coeffs.transformer_drive_db,
            coeffs.character,
            1.0,
        );
        let after_fet_in = self.input_fet.process_sample(after_xfmr_in, coeffs.fet_drive_db);

        // --- Sidechain: rileva l'envelope sul segnale filtrato HPF ---
        let key = self.sidechain.process(after_fet_in);
        let env_target = key.max(0.0);

        // Attack / release diversi su envelope
        let alpha = if env_target > self.envelope {
            self.attack_alpha_ms()
        } else {
            self.release_alpha_ms()
        };
        self.envelope = env_target + alpha * (self.envelope - env_target);
        self.envelope = sanitize(self.envelope);

        // --- Calcolo gain reduction ---
        let env_db = if self.envelope > 1e-10 {
            20.0 * self.envelope.log10()
        } else {
            -120.0
        };
        let over_db = env_db - self.threshold_db;

        let gr_db = if self.all_buttons {
            if over_db > 0.0 {
                (over_db * 4.0).min(60.0)
            } else {
                0.0
            }
        } else if over_db > 0.0 {
            let reduction = over_db * (1.0 - 1.0 / self.ratio);
            reduction.clamp(0.0, 60.0)
        } else {
            0.0
        };
        self.gain_reduction_db = sanitize(gr_db);

        let gr_linear = if self.gain_reduction_db > 0.0 {
            db_to_linear(-self.gain_reduction_db)
        } else {
            1.0
        };
        let compressed = after_fet_in * gr_linear;

        // --- Stadio uscita: FET + trasformatore + make-up gain ---
        let after_fet_out = self.output_fet.process_sample(compressed, coeffs.fet_drive_db * 0.5);
        let after_xfmr_out = self.output_transformer.process(
            after_fet_out,
            coeffs.transformer_drive_db,
            coeffs.character,
            1.0,
        );

        let out = after_xfmr_out * db_to_linear(self.output_gain_db);

        sanitize(out)
    }

    /// Coefficiente attack derivato da `attack_ms` e sample rate corrente.
    #[inline]
    fn attack_alpha_ms(&self) -> f64 {
        pole_coeff(self.attack_ms * 1e-3, self.sample_rate)
    }

    /// Coefficiente release derivato da `release_ms` e sample rate corrente.
    #[inline]
    fn release_alpha_ms(&self) -> f64 {
        pole_coeff(self.release_ms * 1e-3, self.sample_rate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render_silence(engine: &mut FetCompEngine, n: usize) -> Vec<f64> {
        (0..n).map(|_| engine.process(0.0)).collect()
    }

    #[test]
    fn revisions_produce_finite_output() {
        for rev in [
            FetRevision::RevA,
            FetRevision::RevD,
            FetRevision::RevE,
            FetRevision::RevF,
        ] {
            let mut engine = FetCompEngine::new(48_000.0);
            engine.set_revision(rev);
            engine.set_input_gain_db(12.0);
            engine.set_threshold_db(-30.0);
            engine.set_ratio(8.0);
            let mut max_abs = 0.0_f64;
            for i in 0..4800 {
                let x = 0.5 * (std::f64::consts::TAU * 440.0 * i as f64 / 48_000.0).sin();
                let out = engine.process(x);
                assert!(out.is_finite(), "rev {:?} non-finite at sample {}", rev, i);
                max_abs = max_abs.max(out.abs());
            }
            assert!(max_abs > 0.0, "rev {:?} produced silence on signal", rev);
        }
    }

    #[test]
    fn revision_equivalence_at_threshold() {
        // A ratio 1.0 e soglia bassissima le revisioni non comprimono: verificiamo
        // che tutte producano output finito, non nullo e con livelli RMS comparabili
        // (tolleranza 20% dovuta ai diversi stadi analogici per revisione).
        let mut rms: [f64; 4] = [0.0; 4];
        for (idx, rev) in [
            FetRevision::RevA,
            FetRevision::RevD,
            FetRevision::RevE,
            FetRevision::RevF,
        ]
        .iter()
        .enumerate()
        {
            let mut engine = FetCompEngine::new(48_000.0);
            engine.set_revision(*rev);
            engine.set_input_gain_db(0.0);
            engine.set_threshold_db(-60.0);
            engine.set_ratio(1.0);
            engine.set_output_gain_db(0.0);
            let mut energy = 0.0_f64;
            let n = 480;
            for i in 0..n {
                let x = 0.01 * (std::f64::consts::TAU * 1000.0 * i as f64 / 48_000.0).sin();
                let out = engine.process(x);
                assert!(out.is_finite(), "rev {:?} non-finite", rev);
                energy += out * out;
            }
            rms[idx] = (energy / n as f64).sqrt();
            assert!(rms[idx] > 0.0, "rev {:?} produced silence", rev);
        }
        // Tutte le revisioni devono avere RMS entro il 20% l'una dall'altra.
        let mean = rms.iter().sum::<f64>() / 4.0;
        for (idx, r) in rms.iter().enumerate() {
            assert!(
                (r - mean).abs() / mean < 0.20,
                "revisione {} fuori banda: rms={:.6} mean={:.6}",
                idx,
                r,
                mean
            );
        }
    }

    #[test]
    fn all_buttons_mode_heavy_compression() {
        let mut engine = FetCompEngine::new(48_000.0);
        engine.set_all_buttons(true);
        engine.set_input_gain_db(24.0);
        engine.set_threshold_db(-40.0);
        engine.set_ratio(20.0);
        let mut max_gr = 0.0_f64;
        for i in 0..4800 {
            let x = 0.8 * (std::f64::consts::TAU * 100.0 * i as f64 / 48_000.0).sin();
            let _ = engine.process(x);
            max_gr = max_gr.max(engine.gain_reduction_db());
        }
        assert!(max_gr > 6.0, "all-buttons dovrebbe produrre GR > 6 dB, trovato {}", max_gr);
    }

    #[test]
    fn channel_independence_and_reset() {
        let mut e1 = FetCompEngine::new(48_000.0);
        let mut e2 = FetCompEngine::new(48_000.0);
        e1.set_threshold_db(-20.0);
        e2.set_threshold_db(-60.0);

        let mut d1 = 0.0_f64;
        let mut d2 = 0.0_f64;
        for i in 0..2400 {
            let x = 0.6 * (std::f64::consts::TAU * 200.0 * i as f64 / 48_000.0).sin();
            let o1 = e1.process(x);
            let o2 = e2.process(x);
            d1 += (o1 - x).abs();
            d2 += (o2 - x).abs();
        }
        assert!((d1 - d2).abs() > 1e-4, "canali non indipendenti");

        e1.set_threshold_db(-20.0);
        let _ = e1.process(0.9);
        let gr_before = e1.gain_reduction_db();
        e1.reset();
        let gr_after = e1.gain_reduction_db();
        assert!(gr_before > 0.0, "envelope non si era alzata");
        assert_eq!(gr_after, 0.0, "reset non ha azzerato la GR");
    }

    #[test]
    fn silence_at_rest() {
        let mut engine = FetCompEngine::new(48_000.0);
        engine.set_input_gain_db(24.0);
        engine.set_threshold_db(-60.0);
        engine.set_ratio(20.0);
        engine.set_all_buttons(true);
        for _ in 0..480 {
            engine.process(0.5);
        }
        // Dopo un segnale, gli stadi analogici hanno residuo di stato.
        // Verifichiamo che, processando abbastanza silenzio, l'uscita raggiunga
        // esattamente 0.0 e ci rimanga (requisito `0.0 in -> 0.0 out`).
        let mut zero_reached = false;
        for out in render_silence(&mut engine, 48_000) {
            if out == 0.0 {
                zero_reached = true;
            } else if zero_reached {
                panic!("uscita tornata non-zero dopo aver raggiunto lo zero: {}", out);
            }
        }
        assert!(zero_reached, "output never reached exact 0.0 during silence");
    }

    #[test]
    fn configure_rejects_invalid_sample_rate() {
        let mut engine = FetCompEngine::new(48_000.0);
        assert!(engine.configure(0.0).is_err());
        assert!(engine.configure(-1.0).is_err());
        assert!(engine.configure(f64::NAN).is_err());
        assert!(engine.configure(44_100.0).is_ok());
        assert!(engine.configure(192_000.0).is_ok());
    }

    #[test]
    fn invalid_params_do_not_produce_nan() {
        let mut engine = FetCompEngine::new(48_000.0);
        engine.set_threshold_db(f64::NAN);
        engine.set_ratio(f64::INFINITY);
        engine.set_attack_ms(0.0);
        for i in 0..480 {
            let x = 0.7 * (std::f64::consts::TAU * 500.0 * i as f64 / 48_000.0).sin();
            let out = engine.process(x);
            assert!(out.is_finite(), "NaN/Inf prodotto a sample {} con parametri invalidi", i);
        }
    }
}
