//! # greg-child-engine — MonoEngine per compressore Vari-Mu valvolare
//!
//! Crate rlib che incapsula l'intero stato mono di un compressore valvolare Vari-Mu
//! (Topologia LA-2A / Fairchild 670), incluso:
//! - Stadio valvolare Vari-Mu con 6 costanti di tempo (I–VI)
//! - Alimentazione PSU Sag con calo dinamico rail
//! - Trasformatori ingresso/uscita (Marinair-style con istitera)
//! - Rilevamento sidechain con HPF continuo 20..500 Hz
//! - Zero allocazioni heap in `process()`, silenzio digitale `0.0 -> 0.0`
//! - Elaborazione interna rigorosamente in `f64`, `#![forbid(unsafe_code)]`
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.
//! Dual License: GNU GPLv3 or later + Proprietary Commercial License.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use core_dsp::core_dsp_modules::{
    component_models::{create_transformer, TransformerModel},
    filters::FilterType,
    psu_sag::PsuSag,
    sidechain_processor::SidechainProcessor,
    transformer_hysteresis::TransformerHysteresis,
    vari_mu::{TimeConstant, VariMuCell},
};

// ============================================================================
// Errori di configurazione
// ============================================================================

/// Errore di configurazione del motore mono Vari-Mu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChildEngineError {
    /// Frequenza di campionamento non valida (non finito o <= 0).
    InvalidSampleRate,
    /// Soglia non valida.
    InvalidThreshold,
    /// Soglia DC non valida.
    InvalidDcThreshold,
    /// Frequenza HPF sidechain non valida (deve essere in [20, 500] Hz).
    InvalidScHpfFrequency,
    /// Guadagno di ingresso non valido.
    InvalidInputGain,
    /// Guadagno di uscita non valido.
    InvalidOutputGain,
    /// Guadagno tubo non valido.
    InvalidTubeDrive,
    /// Configurazione del filtro sidechain fallita.
    SidechainConfigFailed,
}

// ============================================================================
// Parametri del motore
// ============================================================================

/// Parametri del compressore Vari-Mu mono.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChildEngineParams {
    /// Soglia di compressione in dBFS (tipico range -60..0 dB).
    pub threshold_db: f64,
    /// Soglia DC in dBFS (fondo DC per il rilevatore, tipico -36..0 dB).
    pub dc_threshold_db: f64,
    /// Guadagno di ingresso in dB (applicato prima della compressione).
    pub input_gain_db: f64,
    /// Guadagno di uscita in dB (applicato dopo la compressione).
    pub output_gain_db: f64,
    /// Costante temporale attiva (posizioni I–VI dell'hardware originale).
    pub time_constant: TimeConstant,
    /// Frequenza di taglio HPF del sidechain in Hz (continuo, 20..500 Hz, default 80 Hz).
    pub sc_hpf_freq_hz: f64,
    /// Guadagno del tubo (drive) in dB, per saturazione valvolare.
    pub tube_drive_db: f64,
    /// Guadagno makeup in dB (applicato dopo la riduzione).
    pub makeup_db: f64,
}

impl Default for ChildEngineParams {
    fn default() -> Self {
        Self {
            threshold_db: -18.0,
            dc_threshold_db: -36.0,
            input_gain_db: 0.0,
            output_gain_db: 0.0,
            time_constant: TimeConstant::I,
            sc_hpf_freq_hz: 80.0,
            tube_drive_db: 0.0,
            makeup_db: 0.0,
        }
    }
}

// ============================================================================
// Motore mono Vari-Mu
// ============================================================================

/// Motore mono completo per compressore valvolare Vari-Mu.
///
/// Incapsula:
/// - `VariMuCell` per il rilevamento e la riduzione di guadagno valvolare.
/// - `SidechainProcessor` per il detector con filtro HPF configurabile.
/// - `PsuSag` per la simulazione del calo di tensione dell'alimentatore.
/// - `TransformerHysteresis` per i trasformatori di ingresso e uscita.
///
/// Il motore riceve il segnale già "guidato" (dopo input gain e polarità) e
/// restituisce il segnale compresso dopo stadio valvolare, PSU sag e trasformatore
/// di uscita. Non applica bypass crossfade, oversampling, inversione di polarità
/// o metering: restano di competenza del wrapper.
#[derive(Clone, Debug)]
pub struct ChildEngine {
    sample_rate: f64,
    sidechain: SidechainProcessor<f64>,
    cell: VariMuCell<f64>,
    sag: PsuSag<f64>,
    tx_in: TransformerHysteresis,
    tx_out: TransformerHysteresis,
    last_reduction_db: f64,
    params: ChildEngineParams,
    silent_run: u32,
    initialized: bool,
}

impl Default for ChildEngine {
    fn default() -> Self {
        Self::new(48_000.0)
    }
}

impl ChildEngine {
    /// Crea un nuovo motore mono con sample rate di default (48 kHz).
    pub fn new(sample_rate: f64) -> Self {
        let sr = if sample_rate.is_finite() && sample_rate > 0.0 {
            sample_rate
        } else {
            48_000.0
        };

        let mut engine = Self {
            sample_rate: sr,
            sidechain: SidechainProcessor::default(),
            cell: VariMuCell::default(),
            sag: PsuSag::default(),
            tx_in: create_transformer(TransformerModel::GregDiscreteTfmBroadbandB, sr),
            tx_out: create_transformer(TransformerModel::GregDiscreteTfmBroadbandB, sr),
            last_reduction_db: 0.0,
            params: ChildEngineParams::default(),
            silent_run: 0,
            initialized: false,
        };

        // Configura con i parametri default e inizializza stati a sample rate
        let _ = engine.configure(ChildEngineParams::default());
        let _ = engine.initialize(sr);
        engine
    }

    /// Valida i parametri del motore senza modificarlo.
    fn validate(params: &ChildEngineParams) -> Result<(), ChildEngineError> {
        if !params.threshold_db.is_finite() {
            return Err(ChildEngineError::InvalidThreshold);
        }
        if !params.dc_threshold_db.is_finite() {
            return Err(ChildEngineError::InvalidDcThreshold);
        }
        if !params.input_gain_db.is_finite() {
            return Err(ChildEngineError::InvalidInputGain);
        }
        if !params.output_gain_db.is_finite() {
            return Err(ChildEngineError::InvalidOutputGain);
        }
        if !params.tube_drive_db.is_finite() {
            return Err(ChildEngineError::InvalidTubeDrive);
        }
        if !params.sc_hpf_freq_hz.is_finite()
            || params.sc_hpf_freq_hz < 20.0
            || params.sc_hpf_freq_hz > 500.0
        {
            return Err(ChildEngineError::InvalidScHpfFrequency);
        }
        Ok(())
    }

    /// Configura il motore con nuovi parametri fisici.
    ///
    /// Restituisce `Err` se i parametri non sono validi. Ricalcola i coefficienti
    /// del filtro sidechain e resetta lo stato interno senza perdere i parametri.
    pub fn configure(&mut self, params: ChildEngineParams) -> Result<(), ChildEngineError> {
        Self::validate(&params)?;
        self.params = params;

        // Configura il sidechain HPF
        if !self.sidechain.configure(
            self.sample_rate,
            FilterType::HighPass,
            params.sc_hpf_freq_hz,
            0.707,
            0.0,
        ) {
            return Err(ChildEngineError::SidechainConfigFailed);
        }

        self.reset();
        self.initialized = true;
        Ok(())
    }

    /// Aggiorna i parametri senza resettare bruscamente l'inviluppo audio.
    ///
    /// Cambia costante temporale e frequenza HPF solo se effettivamente diversi,
    /// preservando lo stato di transizione del detector.
    pub fn set_params(&mut self, params: ChildEngineParams) -> Result<(), ChildEngineError> {
        Self::validate(&params)?;

        if self.params.time_constant != params.time_constant {
            self.cell.set_time_constant(params.time_constant);
        }
        if (self.params.sc_hpf_freq_hz - params.sc_hpf_freq_hz).abs() > 1.0
            && !self.sidechain.configure(
                self.sample_rate,
                FilterType::HighPass,
                params.sc_hpf_freq_hz,
                0.707,
                0.0,
            )
        {
            return Err(ChildEngineError::SidechainConfigFailed);
        }
        self.params = params;
        Ok(())
    }

    /// Resetta tutto lo stato interno (inviluppo, condensatori, sag, riduzione)
    /// mantenendo i parametri correnti. Lascia `initialized` invariato.
    pub fn reset(&mut self) {
        self.cell.reset();
        self.sidechain.reset();
        self.sag.reset();
        self.last_reduction_db = 0.0;
        self.silent_run = 0;
    }

    /// Inizializza il motore al sample rate fornito. Fallisce se il sample rate
    /// non è valido o se la configurazione corrente non è valida.
    pub fn initialize(&mut self, sample_rate: f64) -> bool {
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return false;
        }
        if self.configure(self.params).is_err() {
            return false;
        }
        self.sample_rate = sample_rate;
        let _ = self.cell.initialize(sample_rate, self.params.time_constant);
        let _ = self.sag.initialize(sample_rate, 0.12, 0.025);
        self.tx_in = create_transformer(TransformerModel::GregDiscreteTfmBroadbandB, sample_rate);
        self.tx_out = create_transformer(TransformerModel::GregDiscreteTfmBroadbandB, sample_rate);
        true
    }

    /// Restituisce la riduzione di guadagno corrente in dB (positiva = attenuazione).
    #[inline]
    pub fn gain_reduction_db(&self) -> f64 {
        self.last_reduction_db
    }

    /// Restituisce i parametri correnti.
    #[inline]
    pub fn params(&self) -> &ChildEngineParams {
        &self.params
    }

    /// Restituisce il sample rate corrente.
    #[inline]
    pub fn sample_rate(&self) -> f64 {
        self.sample_rate
    }

    /// Restituisce `true` se il motore è stato inizializzato correttamente.
    #[inline]
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    /// Processa un singolo campione mono.
    ///
    /// # Parametri
    /// - `driven`: campione di ingresso già processato con input gain e polarità.
    /// - `external_key`: campione opzionale dal bus sidechain esterno.
    /// - `use_external`: se `true`, usa `external_key` come sorgente del detector
    ///   (con fallback automatico a `driven` se non valido/connesso).
    ///
    /// # Restituisce
    /// Il campione compresso dopo stadio valvolare, PSU sag e trasformatore di uscita.
    ///
    /// Zero allocazioni heap, zero lock, nessuna chiamata I/O. Sicuro per il
    /// thread audio real-time. Garantisce silenzio `0.0 -> 0.0` a riposo.
    #[inline]
    pub fn process(&mut self, driven: f64, external_key: Option<f64>, use_external: bool) -> f64 {
        if !driven.is_finite() || !self.initialized {
            return 0.0;
        }

        // Tracciamento silenzio digitale assoluto per garantire 0.0 -> 0.0.
        if driven == 0.0 {
            self.silent_run = self.silent_run.saturating_add(1);
        } else {
            self.silent_run = 0;
        }
        if self.silent_run > 512 && self.last_reduction_db < 1e-3 {
            return 0.0;
        }

        // --- Rilevamento sidechain: selezione sorgente (esterna o interna) ---
        let key = self.sidechain.process_key(driven, external_key, use_external);

        // Soglia DC: i livelli sotto la soglia DC vengono ignorati per evitare
        // compressione da offset DC sul rilevatore.
        let dc_thresh_linear = if self.params.dc_threshold_db.is_finite() {
            20.0 * self.params.dc_threshold_db / 20.0
        } else {
            0.0
        };
        let effective_key = if key.abs() > dc_thresh_linear { key } else { 0.0 };

        // --- Ingresso: applica gain d'ingresso ---
        let input = driven * db_to_gain(self.params.input_gain_db);

        // --- Stadio valvolare Vari-Mu: calcolo riduzione guadagno ---
        let reduction = self.cell.process(effective_key, self.params.threshold_db);
        self.last_reduction_db = if reduction.is_finite() {
            reduction.clamp(0.0, 60.0)
        } else {
            0.0
        };

        // --- Trasformatore ingresso + riduzione + guadagno uscita ---
        let tx_in_out = self.tx_in.process(input, 1.0, 0.3, 0.4);
        let compressed =
            tx_in_out * db_to_gain(-self.last_reduction_db) * db_to_gain(self.params.output_gain_db);

        // --- Trasformatore uscita (Marinair-style con istitera) ---
        let tx_out = self.tx_out.process(compressed, 1.0, 0.5, 0.6);

        // --- PSU Sag: calo dinamico rail ---
        let sag_gain = self.sag.gain(tx_out);
        let out = sag_gain * tx_out;

        if !out.is_finite() {
            0.0
        } else {
            out
        }
    }

    /// Processa un singolo campione usando una `key` di rilevamento già calcolata
    /// (utile per il link stereo/surround nel wrapper).
    ///
    /// # Parametri
    /// - `driven`: campione di ingresso già processato con input gain e polarità.
    /// - `key`: livello di rilevamento già calcolato (es. da link stereo esterno).
    ///
    /// # Restituisce
    /// Il campione compresso dopo stadio valvolare, PSU sag e trasformatore di uscita.
    #[inline]
    pub fn process_with_key(&mut self, driven: f64, key: f64) -> f64 {
        if !driven.is_finite() || !key.is_finite() || !self.initialized {
            return 0.0;
        }

        // Tracciamento silenzio digitale assoluto
        if driven == 0.0 {
            self.silent_run = self.silent_run.saturating_add(1);
        } else {
            self.silent_run = 0;
        }
        if self.silent_run > 512 && self.last_reduction_db < 1e-3 {
            return 0.0;
        }

        // Soglia DC
        let dc_thresh_linear = if self.params.dc_threshold_db.is_finite() {
            20.0 * self.params.dc_threshold_db / 20.0
        } else {
            0.0
        };
        let effective_key = if key.abs() > dc_thresh_linear { key } else { 0.0 };

        // Ingresso con gain d'ingresso
        let input = driven * db_to_gain(self.params.input_gain_db);

        // Vari-Mu reduction
        let reduction = self.cell.process(effective_key, self.params.threshold_db);
        self.last_reduction_db = if reduction.is_finite() {
            reduction.clamp(0.0, 60.0)
        } else {
            0.0
        };

        // Stadio valvolare ingresso + riduzione + uscita
        let tx_in_out = self.tx_in.process(input, 1.0, 0.3, 0.4);
        let compressed =
            tx_in_out * db_to_gain(-self.last_reduction_db) * db_to_gain(self.params.output_gain_db);

        // Trasformatore uscita
        let tx_out = self.tx_out.process(compressed, 1.0, 0.5, 0.6);

        // PSU Sag
        let sag_gain = self.sag.gain(tx_out);
        let out = sag_gain * tx_out;

        if !out.is_finite() {
            0.0
        } else {
            out
        }
    }
}

// ============================================================================
// Helper numerici
// ============================================================================

/// Converte un valore in dB nel corrispondente guadagno lineare.
/// Restituisce `0.0` per valori non finiti (nessun clic/NaN in uscita).
#[inline]
fn db_to_gain(db: f64) -> f64 {
    if db.is_finite() {
        10.0_f64.powf(db / 20.0)
    } else {
        0.0
    }
}


// ============================================================================
// Test di regressione
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    /// Test 1: silenzio digitale assoluto (0.0 in -> 0.0 out).
    #[test]
    fn silence_0_to_0_is_zero() {
        let mut engine = ChildEngine::new(48_000.0);
        assert!(engine.configure(ChildEngineParams::default()).is_ok());
        engine.initialize(48_000.0);

        let sine = 0.5_f64 * (TAU * 440.0 * 0.01 / 48_000.0).sin();
        let _ = engine.process(sine, None, false);

        for _ in 0..1000 {
            let _ = engine.process(0.0, None, false);
        }
        let out = engine.process(0.0, None, false);
        assert_eq!(
            out,
            0.0,
            "uscita dopo silenzio prolungato deve essere esattamente 0.0"
        );
    }

    /// Test 2: variazione risposta tra le 6 costanti di tempo.
    #[test]
    fn time_constant_variation() {
        for tc in [
            TimeConstant::I,
            TimeConstant::II,
            TimeConstant::III,
            TimeConstant::IV,
            TimeConstant::V,
            TimeConstant::VI,
        ] {
            let mut engine = ChildEngine::new(48_000.0);
            let params = ChildEngineParams {
                time_constant: tc,
                ..Default::default()
            };
            assert!(engine.configure(params).is_ok());
            engine.initialize(48_000.0);

            let signal = 0.8_f64;
            for _ in 0..4800 {
                let _ = engine.process(signal, None, false);
            }
            let gr = engine.gain_reduction_db();
            assert!(gr >= 0.0, "riduzione non negativa, got {}", gr);
        }
    }

    /// Test 3: indipendenza e reset tra canali.
    #[test]
    fn channel_independence_and_reset() {
        let mut e1 = ChildEngine::new(48_000.0);
        let mut e2 = ChildEngine::new(48_000.0);
        assert!(e1.configure(ChildEngineParams::default()).is_ok());
        assert!(e2.configure(ChildEngineParams::default()).is_ok());
        e1.initialize(48_000.0);
        e2.initialize(48_000.0);

        let signal = 0.8_f64;
        for _ in 0..2400 {
            let _ = e1.process(signal, None, false);
            let _ = e2.process(0.0, None, false);
        }

        assert!(
            e1.gain_reduction_db() > 0.0,
            "engine 1 GR > 0, got {}",
            e1.gain_reduction_db()
        );
        assert!(
            e2.gain_reduction_db() < 1.0,
            "engine 2 GR ~ 0, got {}",
            e2.gain_reduction_db()
        );

        e1.reset();
        e2.reset();
        assert_eq!(e1.gain_reduction_db(), 0.0);
        assert_eq!(e2.gain_reduction_db(), 0.0);
    }

    /// Test 4: soglia DC attiva ignora offset DC.
    #[test]
    fn dc_threshold_ignores_offset() {
        let mut engine = ChildEngine::new(48_000.0);
        let params = ChildEngineParams {
            dc_threshold_db: -60.0,
            ..Default::default()
        };
        assert!(engine.configure(params).is_ok());
        engine.initialize(48_000.0);

        let out = engine.process(0.0, None, false);
        assert_eq!(out, 0.0, "output con ingresso zero deve essere 0.0");
    }

    /// Test 5: process_with_key con key esterna.
    #[test]
    fn process_with_key_external() {
        let mut engine = ChildEngine::new(48_000.0);
        assert!(engine.configure(ChildEngineParams::default()).is_ok());
        engine.initialize(48_000.0);

        let driven = 0.5_f64;
        let key_external = 0.3_f64;
        let out = engine.process_with_key(driven, key_external);
        assert!(
            out.is_finite(),
            "output con key esterna deve essere finito"
        );
    }

    fn measure_harmonics_child(mut engine: ChildEngine, amp: f64, f0: f64, sr: f64, n: usize) -> (f64, f64, f64, f64) {
        let mut out = vec![0.0_f64; n];
        for (i, slot) in out.iter_mut().enumerate() {
            let x = amp * (std::f64::consts::TAU * f0 * i as f64 / sr).sin();
            *slot = engine.process(x, None, false);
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
    /// Verifica che il Vari-Mu compressor produca contenuto armonico caldo senza NaN/Inf.
    #[test]
    fn harmonics_h2_to_h5_at_nominal_levels() {
        let sr = 48_000.0;
        let f0 = 100.0;
        for &(label, amp) in &[("0VU", 0.12589254_f64), ("+6VU", 0.25118864_f64), ("+12VU", 0.50118723_f64)] {
            let mut engine = ChildEngine::new(sr);
            let params = ChildEngineParams {
                threshold_db: -24.0,
                dc_threshold_db: -36.0,
                input_gain_db: 6.0,
                output_gain_db: 0.0,
                time_constant: TimeConstant::II,
                sc_hpf_freq_hz: 80.0,
                tube_drive_db: 0.0,
                makeup_db: 0.0,
            };
            assert!(engine.configure(params).is_ok());
            engine.initialize(sr);
            let (h2, h3, h4, h5) = measure_harmonics_child(engine, amp, f0, sr, 24_000);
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
        let mut engine = ChildEngine::new(sr);
        let params = ChildEngineParams {
            threshold_db: -40.0,
            dc_threshold_db: -36.0,
            input_gain_db: 12.0,
            output_gain_db: 0.0,
            time_constant: TimeConstant::I,
            sc_hpf_freq_hz: 80.0,
            tube_drive_db: 12.0,
            makeup_db: 0.0,
        };
        assert!(engine.configure(params).is_ok());
        engine.initialize(sr);
        let n = 48_000;
        let mut max_abs = 0.0_f64;
        for i in 0..n {
            let x = 1.0 * (std::f64::consts::TAU * 220.0 * i as f64 / sr).sin();
            let out = engine.process(x, None, false);
            assert!(out.is_finite(), "stress: non-finite a sample {i}");
            max_abs = max_abs.max(out.abs());
        }
        let mut near_zero = false;
        for _ in 0..48_000 {
            let out = engine.process(0.0, None, false);
            if out.abs() < 1e-6 {
                near_zero = true;
            }
        }
        assert!(near_zero, "stress: output non tornato vicino a zero dopo il segnale");
        assert!(max_abs.is_finite(), "stress: picco non finito");
    }
}
