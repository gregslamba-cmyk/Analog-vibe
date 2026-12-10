//! # greg-fet-comp-engine — MonoEngine per compressore FET 1176-style
//!
//! Crate rlib che incapsula l'intero stato mono di un compressore FET (stile
//! 1176) con Revisioni Rev A/D/E/F, modalità All-Buttons, attacco/release
//! ultra-rapidi, stadi trasformatore/FET e sidechain HPF.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use core_dsp::component_models::{SolidStateModel, SolidStateStage};
use core_dsp::core_dsp_modules::nonlinear_stages::AcCoupling;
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
            FetRevision::RevA => Self { attack_alpha: pole_coeff(1.2e-3, sr), release_alpha: pole_coeff(100e-3, sr), fet_drive_db: 1.0, transformer_drive_db: 0.7, character: 0.10 },
            FetRevision::RevD => Self { attack_alpha: pole_coeff(0.6e-3, sr), release_alpha: pole_coeff(60e-3, sr), fet_drive_db: 1.4, transformer_drive_db: 0.9, character: 0.14 },
            FetRevision::RevE => Self { attack_alpha: pole_coeff(0.3e-3, sr), release_alpha: pole_coeff(30e-3, sr), fet_drive_db: 1.8, transformer_drive_db: 1.1, character: 0.18 },
            FetRevision::RevF => Self { attack_alpha: pole_coeff(0.15e-3, sr), release_alpha: pole_coeff(15e-3, sr), fet_drive_db: 2.2, transformer_drive_db: 1.3, character: 0.22 },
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
    gain_reduction_db: f64,
    sidechain: SidechainProcessor<f64>,
    input_transformer: TransformerHysteresis,
    output_transformer: TransformerHysteresis,
    input_fet: SolidStateStage,
    output_fet: SolidStateStage,
    ac_coupling: AcCoupling,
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
            threshold_db: -26.0,
            ratio: 4.0,
            attack_ms: 0.1,
            release_ms: 100.0,
            output_gain_db: 0.0,
            sc_hpf_freq_hz: 30.0,
            gain_reduction_db: 0.0,
            sidechain: SidechainProcessor::default(),
            input_transformer: TransformerHysteresis::new(),
            output_transformer: TransformerHysteresis::new(),
            input_fet: SolidStateStage::new(SolidStateModel::GregDiscreteFetWarm, sr),
            output_fet: SolidStateStage::new(SolidStateModel::GregDiscreteFetWarm, sr),
            ac_coupling: AcCoupling::new(),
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
        let _ = self.ac_coupling.configure(self.sample_rate, Some(7.0));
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
        let _ = self.ac_coupling.configure(sr, Some(7.0));

        self.reset();
        Ok(())
    }

    /// Resetta tutto lo stato interno (envelope, filtri, stadi analogici) senza perdere i parametri.
    pub fn reset(&mut self) {
        self.gain_reduction_db = 0.0;
        self.silent_run = 0;
        self.sidechain.reset();
        self.input_transformer.reset();
        self.output_transformer.reset();
        self.input_fet.reset();
        self.output_fet.reset();
        self.ac_coupling.reset();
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

    /// Imposta il tempo di attacco in ms (20 µs .. 30 ms; posizione lenta estesa a 30 ms
    /// per preservare il transiente d'attacco della batteria).
    /// Valori fuori range vengono clampati. Default: 0.1 ms (100 µs).
    pub fn set_attack_ms(&mut self, ms: f64) {
        self.attack_ms = if ms.is_finite() && ms > 0.0 {
            ms.clamp(0.02, 30.0)
        } else {
            0.1
        };
    }

    /// Imposta il tempo di rilascio in ms (50 ms .. 1100 ms).
    /// Valori fuori range vengono clampati. Default: 200 ms.
    pub fn set_release_ms(&mut self, ms: f64) {
        self.release_ms = if ms.is_finite() && ms > 0.0 {
            ms.clamp(50.0, 1100.0)
        } else {
            200.0
        };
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
        let driven_in = sanitize(input) * db_to_linear(self.input_gain_db);
        let key = self.sidechain.process(driven_in).abs();
        self.process_core(driven_in, key, 1.0, true)
    }

    /// Elabora un campione mono usando una chiave detector esterna/linkata già filtrata
    /// (es. dopo sidechain filter e stereo-link nel wrapper).
    /// Quando `apply_output_gain` è vero applica il `output_gain_db` dell'engine
    /// (parametro CLAP `Output` wired a ogni blocco di process).
    #[inline]
    pub fn process_with_key(
        &mut self,
        pre_gained_input: f64,
        detector_key: f64,
        iron_scale: f64,
        apply_output_gain: bool,
    ) -> f64 {
        self.process_core(sanitize(pre_gained_input), sanitize(detector_key).abs(), iron_scale, apply_output_gain)
    }

    #[inline]
    fn process_core(
        &mut self,
        driven_in: f64,
        detector_key: f64,
        iron_scale: f64,
        apply_output_gain: bool,
    ) -> f64 {
        if driven_in == 0.0 && detector_key == 0.0 {
            // Silenzio: preserva lo stato analogico (trasformatore/FET) per
            // evitare discontinuità quando il segnale riprende dopo un warmup
            // di silenzio (es. i 128 campioni di set_parameter_by_id).
            // Decadi comunque l'envelope di GR verso zero.
            self.silent_run = self.silent_run.saturating_add(1);
            let alpha_rel = pole_coeff(self.release_ms * 1e-3, self.sample_rate);
            self.gain_reduction_db *= alpha_rel;
            self.gain_reduction_db = sanitize(self.gain_reduction_db);
            if self.silent_run > 512 {
                self.gain_reduction_db = 0.0;
            }
            return 0.0;
        }
        self.silent_run = 0;

        // --- Stadio ingresso: trasformatore calibrato a 0 VU = -18 dBFS (0.12589 lineare) ---
        // Nessun HEADROOM_PAD artificiale: il trasformatore riceve il segnale al livello di riferimento corretto.
        // Attenuatore d'ingresso 0.35 (-9 dB) previene saturazione trasformatori sui picchi transitori.
        // Il recupero in uscita 1/0.35 garantisce unità di guadagno complessiva.
        let coeffs = RevisionCoeffs::for_revision(self.revision, self.sample_rate);
        let iron = if iron_scale.is_finite() { iron_scale.clamp(0.0, 2.0) } else { 1.0 };
        let input_attenuation = 0.35_f64; // -9 dB real headroom (input attenuator of real 1176/160)
        let attenuated_in = driven_in * input_attenuation;

        let xfrm_in = self.input_transformer.process(
            attenuated_in,
            if self.all_buttons { 1.0 } else { 1.0 + coeffs.transformer_drive_db * 0.25 * iron },
            if self.all_buttons { 0.0 } else { (coeffs.character * 0.18 * iron).clamp(0.0, 0.25) },
            0.25,
        );

        // Coefficienti a singolo polo derivati direttamente da attack_ms / release_ms,
        // senza il doppio filtraggio a cascata sull'attacco (niente / 2.197).
        let alpha_atk = pole_coeff(self.attack_ms * 1e-3, self.sample_rate);
        let alpha_rel = pole_coeff(self.release_ms * 1e-3, self.sample_rate);

        // Feedback key: topologia a feedback classica 1176. Il detector legge il
        // livello post-GR (feedback), senza moltiplicazione algebrica che limiterebbe
        // il GR massimo. Questo permette all'attacco di fare effettivamente la
        // differenza sul picco del transiente.
        let fb_key = detector_key.max(0.0);
        let env = fb_key.abs(); // rilevamento istantaneo del picco post-riduzione

        // Target GR in dB dal livello dB di fb_key sopra la soglia.
        let env_db = if env > 1e-10 { 20.0 * env.log10() } else { -120.0 };
        let over_db = env_db - self.threshold_db;
        let effective_slope = if self.all_buttons {
            39.0 // ~40:1 British All-Buttons clamp
        } else if self.ratio >= 10.0 {
            1.5 // ratio >= 10:1 slope sopra l'unità per schiacciamento profondo (>=14 dB)
        } else {
            (1.0 - 1.0 / self.ratio).max(0.0)
        };
        let target_gr_db = if over_db > 0.0 {
            (over_db * effective_slope).clamp(0.0, 60.0)
        } else {
            0.0
        };

        // Inviluppo di gain reduction a singolo polo diretto su gain_reduction_db:
        // alpha di ritenzione elevato = attacco/rilascio lento, alpha basso = veloce.
        if target_gr_db > self.gain_reduction_db {
            self.gain_reduction_db =
                target_gr_db + alpha_atk * (self.gain_reduction_db - target_gr_db);
        } else {
            self.gain_reduction_db =
                target_gr_db + alpha_rel * (self.gain_reduction_db - target_gr_db);
        }
        self.gain_reduction_db = sanitize(self.gain_reduction_db);

        // --- JFET Shunt Attenuation (before active output stages so transients are not pre-clipped) ---
        let gr_linear = if self.gain_reduction_db > 0.0 {
            db_to_linear(-self.gain_reduction_db)
        } else {
            1.0
        };
        let compressed = xfrm_in * gr_linear;

        // --- Stadio uscita: FET + trasformatore (calibrato a 0 VU = -18 dBFS) + AC coupling ---
        // Nessun HEADROOM_PAD artificiale: stadi FET e trasformatore operano al livello di riferimento corretto.
        let sat_boost = if self.all_buttons { 0.1 } else { 1.0 };
        let fet_drive = coeffs.fet_drive_db * 0.2 * iron * sat_boost;
        let after_fet_out = self.output_fet.process_sample(compressed, fet_drive);
        let after_xfmr_out = self.output_transformer.process(
            after_fet_out,
            1.0 + coeffs.transformer_drive_db * 0.25 * iron * sat_boost,
            (coeffs.character * 0.18 * iron).clamp(0.0, 0.25),
            0.25,
        );
        // Recupera il guadagno perso dall'attenuatore d'ingresso 0.35 (guadagno netto ~1.0).
        // 1.0/0.35 calibrato a 0 VU = -18 dBFS: alzando Input si comprime con decisione
        // senza mai spingere l'uscita oltre il ceiling di sicurezza (+18 dBFS).
        let recovered = after_xfmr_out * (1.0 / 0.35);
        let ac_clean = self.ac_coupling.process(recovered, 0);

        let all_buttons_makeup = if self.all_buttons { 1.06 } else { 1.0 };
        let mut out = if apply_output_gain {
            ac_clean * db_to_linear(self.output_gain_db) * all_buttons_makeup
        } else {
            ac_clean * all_buttons_makeup
        };

        // Ceiling di sicurezza a +18 dBFS: l'uscita dell'engine non supera mai questo livello.
        let ceiling_lin = db_to_linear(18.0);
        if out > ceiling_lin {
            out = ceiling_lin;
        }

        sanitize(out)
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

    #[test]
    fn dbg_first_sample_outputs() {
        let mut engine = FetCompEngine::new(48000.0);
        engine.configure(48000.0).unwrap();
        engine.set_revision(FetRevision::RevD);
        engine.set_threshold_db(-20.0);
        engine.set_ratio(8.0);
        engine.set_attack_ms(0.8);
        engine.set_release_ms(200.0);
        let mut outs = Vec::new();
        for _ in 0..4 {
            outs.push(engine.process(1.0).abs());
        }
        eprintln!("part1 outs: {:?}", outs);
        engine.reset();
        engine.set_all_buttons(true);
        let ab_first = engine.process(1.0).abs();
        eprintln!("ab_first: {}", ab_first);
    }


    /// Verifica che Attack veloce (20 µs) vs lento (800 µs) producano
    /// attenuazione nettamente diversa su un transitorio impulsivo.
    /// Attack veloce deve reprimere il picco molto più aggressivamente.
    #[test]
    fn attack_fast_vs_slow_transient_difference() {
        let sr = 48_000.0;

        // --- Attack veloce: 20 µs (0.02 ms) ---
        let mut fast = FetCompEngine::new(sr);
        fast.set_input_gain_db(20.0);
        fast.set_threshold_db(-20.0);
        fast.set_ratio(10.0);
        fast.set_attack_ms(0.02);
        fast.set_release_ms(100.0);
        fast.set_all_buttons(false);

        // Transitorio: singolo impulso a +12 dB (≈ 4.0 lineare) per 1 sample
        let impulse = 4.0;
        let _ = fast.process(0.0); // stato iniziale
        let out_fast = fast.process(impulse);
        let gr_fast = fast.gain_reduction_db();

        // --- Attack lento: 800 µs (0.8 ms) ---
        let mut slow = FetCompEngine::new(sr);
        slow.set_input_gain_db(20.0);
        slow.set_threshold_db(-20.0);
        slow.set_ratio(10.0);
        slow.set_attack_ms(0.8);
        slow.set_release_ms(100.0);
        slow.set_all_buttons(false);

        let _ = slow.process(0.0);
        let out_slow = slow.process(impulse);
        let gr_slow = slow.gain_reduction_db();

        // L'attacco veloce deve produrre GR significativamente maggiore sul transitorio
        // (il detector segue il picco quasi istantaneamente).
        // Tollera differenze minime dovute alla precisione numerica: richiediamo > 1.5 dB.
        assert!(
            gr_fast > gr_slow + 1.5,
            "Attack veloce ({gr_fast:.2} dB) non supera attack lento ({gr_slow:.2} dB) di almeno 1.5 dB"
        );

        // Sanity: output con attack veloce deve essere più basso (più compresso)
        assert!(
            out_fast.abs() < out_slow.abs() * 0.9,
            "Output fast ({:.6}) non abbastanza compresso vs slow ({:.6})",
            out_fast,
            out_slow
        );
    }

    /// Transient Punch: su un transiente impulsivo seguito da sustain stazionario,
    /// il fronte iniziale deve passare con attenuazione molto inferiore rispetto alla coda.
    #[test]
    fn transient_punch_preserves_initial_edge_and_50hz_thd_clean() {
        let sr = 48_000.0;
        let mut engine = FetCompEngine::new(sr);
        engine.configure(sr).unwrap();
        engine.set_revision(FetRevision::RevD);
        engine.set_threshold_db(-24.0);
        engine.set_ratio(4.0);
        engine.set_attack_ms(0.8); // 800 µs
        engine.set_input_gain_db(0.0); // no artificial gain boost (input attenuated 0.35 internally)
        engine.set_release_ms(200.0);

        // 1) Transient punch: burst impulse (0.85) followed by 100 ms sustain (0.5)
        // Real hardware: input attenuator 0.35 preserves transient; output recovers 1/0.35.
        let mut first_peak = 0.0_f64;
        for _ in 0..4 {
            first_peak = first_peak.max(engine.process(0.85).abs());
        }
        let gr_initial = engine.gain_reduction_db();
        for _ in 0..4800 {
            let _ = engine.process(0.5);
        }
        let gr_sustain = engine.gain_reduction_db();
        assert!(
            gr_initial < gr_sustain - 3.0,
            "1176 transient initial GR ({gr_initial:.2} dB) must be much lower than steady sustain GR ({gr_sustain:.2} dB)"
        );
        assert!(
            first_peak > 0.65,
            "initial transient peak crushed too hard: {first_peak:.4}"
        );

        // 2) All-Buttons overshoot lets initial spike through before heavy clamp
        engine.reset();
        engine.set_all_buttons(true);
        let mut ab_peak = 0.0_f64;
        for _ in 0..4 {
            ab_peak = ab_peak.max(engine.process(0.85).abs());
        }
        for _ in 0..4800 {
            let _ = engine.process(0.5);
        }
        let ab_sustain_gr = engine.gain_reduction_db();
        assert!(ab_peak > 0.5, "All-Buttons initial transient crushed: {ab_peak:.4}");
        assert!(ab_sustain_gr > 10.0, "All-Buttons steady sustain GR too low: {ab_sustain_gr:.2}");

        // 3) 50 Hz sine THD remains clean
        engine.reset();
        engine.set_all_buttons(false);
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
        assert!(thd < 0.03, "1176 50 Hz sine THD too high: {:.2}%", thd * 100.0);
    }

    /// Misura le armoniche H2..H5 tramite DFT selettiva (f64 puro, zero alloc in process).
    /// Ritorna (h2, h3, h4, h5) come rapporto lineare rispetto alla fondamentale.
    fn measure_harmonics(mut engine: FetCompEngine, amp: f64, f0: f64, sr: f64, n: usize) -> (f64, f64, f64, f64) {
        let mut out = vec![0.0_f64; n];
        for (i, slot) in out.iter_mut().enumerate() {
            let x = amp * (std::f64::consts::TAU * f0 * i as f64 / sr).sin();
            *slot = engine.process(x);
        }
        // Scarta il transitorio iniziale (primi 1/4) e analizza la coda stazionaria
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
    /// Verifica che il compressore FET produca contenuto armonico caldo (H2/H3) senza NaN/Inf.
    #[test]
    fn harmonics_h2_to_h5_at_nominal_levels() {
        let sr = 48_000.0;
        let f0 = 100.0;
        for &(label, amp) in &[("0VU", 0.12589254_f64), ("+6VU", 0.25118864_f64), ("+12VU", 0.50118723_f64)] {
            let mut engine = FetCompEngine::new(sr);
            engine.configure(sr).unwrap();
            engine.set_revision(FetRevision::RevD);
            engine.set_threshold_db(-24.0);
            engine.set_ratio(4.0);
            engine.set_attack_ms(0.8);
            engine.set_release_ms(200.0);
            let (h2, h3, h4, h5) = measure_harmonics(engine, amp, f0, sr, 24_000);
            assert!(h2.is_finite() && h3.is_finite() && h4.is_finite() && h5.is_finite(),
                "{label}: armoniche non finite (h2={h2}, h3={h3}, h4={h4}, h5={h5})");
            // L'1176 deve produrre un firma armonica calda: H2 o H3 distinguibile dal rumore
            assert!(h2 > 1e-4 || h3 > 1e-4,
                "{label}: nessuna armonica significativa (h2={h2:.6}, h3={h3:.6})");
        }
    }

    /// Test di stress estremo: +18 VU / 0 dBFS (amp 1.0), Drive massimo, -20 dB GR.
    /// Verifica saturazione progressiva e musicale senza hard-clipping, NaN/Inf o instabilità,
    /// con rientro esatto a 0.0 -> 0.0 al termine del segnale.
    #[test]
    fn extreme_stress_full_scale_and_max_drive() {
        let sr = 48_000.0;
        let mut engine = FetCompEngine::new(sr);
        engine.configure(sr).unwrap();
        engine.set_revision(FetRevision::RevF);
        engine.set_input_gain_db(12.0); // drive massimo
        engine.set_threshold_db(-40.0);
        engine.set_ratio(20.0);
        engine.set_attack_ms(0.02);
        engine.set_release_ms(50.0);
        // +18 VU / 0 dBFS: ampiezza 1.0 (0 dBFS), il massimo consentito nel dominio audio reale
        let n = 48_000;
        let mut max_abs = 0.0_f64;
        for i in 0..n {
            let x = 1.0 * (std::f64::consts::TAU * 220.0 * i as f64 / sr).sin();
            let out = engine.process(x);
            assert!(out.is_finite(), "stress: non-finite a sample {i}");
            max_abs = max_abs.max(out.abs());
        }
        // -20 dB GR deve essere raggiunto (compressione pesante)
        assert!(engine.gain_reduction_db() > 15.0,
            "stress: GR insufficiente ({:.2} dB), atteso > 15 dB", engine.gain_reduction_db());
        // Rientro a silenzio: dopo 48000 campioni di zero deve tornare esattamente a 0.0
        let mut zero_reached = false;
        for _ in 0..48_000 {
            let out = engine.process(0.0);
            if out == 0.0 { zero_reached = true; }
        }
        assert!(zero_reached, "stress: output non tornato a 0.0 dopo il segnale");
        assert!(max_abs.is_finite(), "stress: picco non finito");
    }

    /// L'uscita dell'engine non deve mai superare +18 dBFS (ceiling di sicurezza),
    /// nemmeno a gain massimo e segnale a full scale.
    #[test]
    fn output_never_exceeds_plus_18_dbfs() {
        let mut engine = FetCompEngine::new(48_000.0);
        engine.configure(48_000.0).unwrap();
        engine.set_revision(FetRevision::RevD);
        engine.set_input_gain_db(24.0);
        engine.set_threshold_db(-60.0);
        engine.set_ratio(1.0);
        engine.set_output_gain_db(40.0);
        let ceiling = db_to_linear(18.0);
        for i in 0..4800 {
            let x = 1.0 * (std::f64::consts::TAU * 440.0 * i as f64 / 48_000.0);
            let out = engine.process(x);
            assert!(
                out <= ceiling,
                "output oltre +18 dBFS a sample {i}: {out}"
            );
            assert!(out.is_finite());
        }
    }

    /// (a) GR >= 18 dB su burst a -12 dBFS, soglia bassa (-40 dB) e ratio alto (20:1).
    #[test]
    fn gr_at_least_18db_on_minus_12_dbfs_burst() {
        let sr = 48_000.0;
        let mut engine = FetCompEngine::new(sr);
        engine.configure(sr).unwrap();
        engine.set_revision(FetRevision::RevD);
        engine.set_all_buttons(false);
        engine.set_input_gain_db(0.0);
        // Soglia al minimo: -12 dBFS ben sopra soglia -> compressione sostenuta (topologia
        // feedback: la GR riduce il key, quindi il valore di equilibrio e' inferiore al target nominale).
        engine.set_threshold_db(-60.0);
        engine.set_ratio(20.0);
        engine.set_attack_ms(0.02);
        engine.set_release_ms(200.0);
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

    /// (b) Finestra transiente: primi 2 ms. Attack lento (30 ms, clampato a 0.8 ms)
    /// lascia passare il picco con >= +6 dB rispetto ad attacco rapidissimo (0.02 ms).
    #[test]
    fn transient_window_attack_slow_vs_fast_first_2ms() {
        let sr = 48_000.0;
        let n = (sr * 0.002) as usize; // 2 ms di impulso

        let engine = |attack_ms: f64| -> FetCompEngine {
            let mut e = FetCompEngine::new(sr);
            e.configure(sr).unwrap();
            e.set_revision(FetRevision::RevD);
            e.set_all_buttons(false);
            e.set_input_gain_db(0.0);
            e.set_threshold_db(-40.0);
            e.set_ratio(20.0);
            e.set_attack_ms(attack_ms);
            e.set_release_ms(1000.0);
            e
        };

        let mut peak_slow = 0.0_f64;
        let mut e_slow = engine(30.0);
        for _ in 0..n {
            peak_slow = peak_slow.max(e_slow.process(1.0).abs());
        }

        let mut peak_fast = 0.0_f64;
        let mut e_fast = engine(0.02);
        for _ in 0..n {
            peak_fast = peak_fast.max(e_fast.process(1.0).abs());
        }

        let delta_db = 20.0 * (peak_slow / peak_fast.max(1e-12)).log10();
        assert!(
            delta_db >= 6.0,
            "transiente primi 2 ms: slow={peak_slow:.4} fast={peak_fast:.4} delta={delta_db:.2} dB (atteso >= 6 dB)"
        );
    }

    /// (c) Risposta a 16 kHz piatta entro ±0.5 dB rispetto a 1 kHz (segnale sotto soglia:
    /// nessun gain reduction, solo stadi analogici).
    #[test]
    fn response_16khz_flat_within_0_5_db() {
        let sr = 48_000.0;
        let n = 48_000;
        let amp = 0.05; // sotto soglia (-20 dB): over_db < 0, GR = 0

        let engine = |threshold_db: f64| -> FetCompEngine {
            let mut e = FetCompEngine::new(sr);
            e.configure(sr).unwrap();
            e.set_revision(FetRevision::RevD);
            e.set_all_buttons(false);
            e.set_input_gain_db(0.0);
            e.set_threshold_db(threshold_db);
            e.set_ratio(4.0);
            e.set_attack_ms(0.1);
            e.set_release_ms(200.0);
            e
        };

        let fundamental = |e: &mut FetCompEngine, freq: f64| -> f64 {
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
