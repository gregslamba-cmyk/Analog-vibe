//! # greg-bus-comp-engine — MonoEngine per compressore VCA bus
//!
//! Crate rlib che incapsula l'intero stato mono di un compressore VCA bus
//! (Threshold, Ratio, Attack, Release, Auto Release, Makeup, Sidechain HPF,
//! link detector esterno per stereo/surround senza canale `.1` LFE).
//!
//! Elaborazione interna rigorosamente in `f64`, `#![forbid(unsafe_code)]`,
//! zero allocazioni heap in `process()`, silenzio digitale `0.0 -> 0.0`.
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.
//! Dual License: GNU GPLv3 or later + Proprietary Commercial License.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use core_dsp::core_dsp_modules::filters::FilterType;
use core_dsp::core_dsp_modules::realtime_controls::EnvelopeFollower;
use core_dsp::core_dsp_modules::sidechain_processor::SidechainProcessor;

/// Errore di configurazione del motore mono bus compressor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BusCompEngineError {
    /// Sample rate non valido (non finito o <= 0).
    InvalidSampleRate,
    /// Configurazione del filtro sidechain fallita.
    SidechainConfigFailed,
}

/// Parametri del compressore VCA bus mono.
///
/// Tutti i valori sono in unità fisiche: dB per soglia/makeup/detector offset,
/// millisecondi per attack/release, Hz per sidechain HPF, unitless per ratio/knee.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BusCompEngineParams {
    /// Soglia di compressione in dBFS.
    pub threshold_db: f64,
    /// Rapporto di compressione (1.0 = nessuna compressione, > 1.0 = compressione).
    pub ratio: f64,
    /// Tempo di attacco del detector in millisecondi.
    pub attack_ms: f64,
    /// Tempo di rilascio del detector in millisecondi.
    pub release_ms: f64,
    /// Abilita la modalità Auto Release (rilascio adattivo program-dipendente).
    pub auto_release: bool,
    /// Guadagno di makeup in dB applicato dopo la compressione.
    pub makeup_db: f64,
    /// Larghezza del ginocchio (soft knee) in dB.
    pub knee_db: f64,
    /// Offset del detector in dB (es. Thrust per API 2500).
    pub detector_offset_db: f64,
    /// Scala di riduzione del guadagno (es. Tone per API 2500).
    pub reduction_scale: f64,
    /// Frequenza di taglio del filtro HPF sidechain in Hz.
    pub sidechain_hpf_hz: f64,
}

impl Default for BusCompEngineParams {
    fn default() -> Self {
        Self {
            threshold_db: -20.0,
            ratio: 4.0,
            attack_ms: 1.0,
            release_ms: 100.0,
            auto_release: false,
            makeup_db: 0.0,
            knee_db: 6.0,
            detector_offset_db: 0.0,
            reduction_scale: 1.0,
            sidechain_hpf_hz: 80.0,
        }
    }
}
/// Motore mono completo per compressore VCA bus.
///
/// Incapsula l'intero stato mono di un canale: envelope follower, sidechain
/// processor con filtro HPF configurabile, e logica di riduzione del guadagno
/// con soft knee e Auto Release.
///
/// Il motore NON applica gain di ingresso, inversione di polarità, stadi di
/// uscita analogici, oversampling o bypass crossfade: questi restano di
/// competenza del wrapper. Il motore riceve il segnale già "guidato" (dopo
/// input gain e polarità) e restituisce il segnale compresso (dopo gain
/// reduction e makeup).
#[derive(Clone, Debug)]
pub struct BusCompEngine {
    sample_rate: f64,
    sidechain: SidechainProcessor<f64>,
    envelope: EnvelopeFollower<f64>,
    last_reduction_db: f64,
    params: BusCompEngineParams,
    /// Conteggio campioni di silenzio consecutivi per il gate 0.0 -> 0.0.
    silent_run: u32,
    /// Flag per tracciare se il sidechain è configurato.
    sidechain_configured: bool,
}

impl Default for BusCompEngine {
    fn default() -> Self {
        Self::new(48_000.0)
    }
}

impl BusCompEngine {
    /// Crea un nuovo motore mono con parametri default per il sample rate dato.
    pub fn new(sample_rate: f64) -> Self {
        let sr = if sample_rate.is_finite() && sample_rate > 0.0 {
            sample_rate
        } else {
            48_000.0
        };
        let mut engine = Self {
            sample_rate: sr,
            sidechain: SidechainProcessor::default(),
            envelope: EnvelopeFollower::default(),
            last_reduction_db: 0.0,
            params: BusCompEngineParams::default(),
            silent_run: 0,
            sidechain_configured: false,
        };
        engine.initialize_envelope();
        engine
    }

    /// Configura il motore con un nuovo sample rate.
    ///
    /// Fallisce se il sample rate non è valido. Deve essere chiamato prima di
    /// `process()`. Riconfigura envelope e sidechain.
    pub fn configure(&mut self, sample_rate: f64) -> Result<(), BusCompEngineError> {
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return Err(BusCompEngineError::InvalidSampleRate);
        }
        self.sample_rate = sample_rate;
        self.initialize_envelope();
        self.reset();
        Ok(())
    }

    /// Inizializza l'envelope follower con i parametri correnti.
    fn initialize_envelope(&mut self) {
        let attack_s = (self.params.attack_ms * 1e-3).max(1e-6);
        let release_s = (self.params.release_ms * 1e-3).max(1e-6);
        let _ = self.envelope.initialize(self.sample_rate, attack_s, release_s);
    }

    /// Configura il filtro sidechain.
    ///
    /// `filter_enabled` abilita il filtraggio del detector.
    /// `filter_type` è il tipo di filtro biquad (HighPass, LowPass, Bell, LowShelf, HighShelf).
    /// `frequency` è la frequenza di taglio/centro in Hz.
    /// `q` è il fattore di risonanza.
    /// `gain_db` è il guadagno in dB per Bell/Shelf.
    pub fn configure_sidechain(
        &mut self,
        filter_enabled: bool,
        filter_type: FilterType,
        frequency: f64,
        q: f64,
        gain_db: f64,
    ) -> Result<(), BusCompEngineError> {
        let freq = if frequency.is_finite() && frequency > 0.0 {
            frequency.min(self.sample_rate * 0.49)
        } else {
            80.0
        };
        let q_val = if q.is_finite() && q > 0.0 { q } else { 0.707 };
        let gain = if gain_db.is_finite() { gain_db } else { 0.0 };

        if !self.sidechain.configure(self.sample_rate, filter_type, freq, q_val, gain) {
            return Err(BusCompEngineError::SidechainConfigFailed);
        }
        self.sidechain.set_filter_enabled(filter_enabled);
        self.sidechain_configured = true;
        Ok(())
    }

    /// Abilita o disabilita la modalità Sidechain Listen.
    pub fn set_sidechain_listen(&mut self, listen: bool) {
        self.sidechain.set_listen(listen);
    }

    /// Restituisce la riduzione di guadagno corrente in dB (positivo = attenuazione).
    #[inline]
    pub fn gain_reduction_db(&self) -> f64 {
        self.last_reduction_db
    }

    /// Restituisce i parametri correnti.
    pub fn params(&self) -> &BusCompEngineParams {
        &self.params
    }

    /// Aggiorna i parametri del motore.
    ///
    /// Ricalcola i coefficienti dell'envelope se attack/release sono cambiati.
    pub fn set_params(&mut self, params: BusCompEngineParams) {
        let attack_changed = (params.attack_ms - self.params.attack_ms).abs() > 1e-9;
        let release_changed = (params.release_ms - self.params.release_ms).abs() > 1e-9;
        self.params = params;
        if attack_changed || release_changed {
            self.initialize_envelope();
        }
    }

    /// Resetta tutto lo stato interno (envelope, sidechain, riduzione) senza
    /// perdere i parametri.
    pub fn reset(&mut self) {
        self.envelope.reset();
        self.sidechain.reset();
        self.last_reduction_db = 0.0;
        self.silent_run = 0;
    }

    /// Restituisce il sample rate corrente.
    pub fn sample_rate(&self) -> f64 {
        self.sample_rate
    }

    /// Elabora un singolo campione mono.
    ///
    /// # Parametri
    /// - `driven`: campione di ingresso già processato con input gain e polarità.
    /// - `external_key`: campione opzionale dal bus sidechain esterno.
    /// - `use_external`: se true, usa `external_key` come sorgente del detector
    ///   (con fallback automatico a `driven` se non valido/connesso).
    ///
    /// # Restituisce
    /// Campione compresso (dopo gain reduction e makeup).
    ///
    /// Zero allocazioni heap, zero lock, nessuna chiamata I/O. Sicuro per il
    /// thread audio real-time.
    #[inline]
    pub fn process(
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
        if self.silent_run > 512 && self.last_reduction_db < 1e-3 {
            return 0.0;
        }

        // --- Sidechain: rilevamento istantaneo del picco sul key PRIMA dell'inviluppo
        // (niente pre-smoothing RMS lento che mangerebbe i transienti prima dell'attacco). ---
        let key = self.sidechain.process_key(driven, external_key, use_external);
        let level = key.abs();
        let level_db = 20.0 * level.max(1.0e-12).log10() + self.params.detector_offset_db;

        // --- Calcolo gain reduction target (soft knee) ---
        let over_db = level_db - self.params.threshold_db;
        let knee = self.params.knee_db.max(0.001);
        let ratio = if self.params.ratio.is_finite() && self.params.ratio >= 1.0 {
            self.params.ratio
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

        let scaled_reduction = (target_reduction * self.params.reduction_scale).clamp(0.0, 60.0);

        // --- Inviluppo: attacco per livelli crescenti, rilascio per calanti ---
        // Auto Release: se abilitato, il rilascio si adatta al livello del segnale
        // (rilascio più veloce per segnali forti, più lento per segnali deboli).
        let reduction_db = if self.params.auto_release {
            self.auto_release_envelope(scaled_reduction, level_db)
        } else {
            self.envelope.next(scaled_reduction)
        };

        self.last_reduction_db = if reduction_db.is_finite() {
            reduction_db.clamp(0.0, 60.0)
        } else {
            0.0
        };

        // --- Applica gain reduction e makeup ---
        let gr_linear = if self.last_reduction_db > 0.0 {
            10.0_f64.powf(-self.last_reduction_db / 20.0)
        } else {
            1.0
        };
        let makeup = if self.params.makeup_db.is_finite() {
            10.0_f64.powf(self.params.makeup_db.clamp(-24.0, 24.0) / 20.0)
        } else {
            1.0
        };

        let out = driven * gr_linear * makeup;
        if out.is_finite() {
            out
        } else {
            0.0
        }
    }

    /// Inviluppo con Auto Release: il tempo di rilascio si adatta al livello.
    ///
    /// Per segnali forti (sopra la soglia) usa un rilascio più veloce (0.5x),
    /// per segnali deboli usa il rilascio nominale. Transizione smooth.
    fn auto_release_envelope(&mut self, target: f64, level_db: f64) -> f64 {
        let level = self.envelope.next(target);
        // Se il livello del segnale è sopra la soglia, il rilascio è più veloce
        let over = level_db - self.params.threshold_db;
        let release_scale = if over > 0.0 {
            // Rilascio accelerato: 0.5x del tempo nominale
            0.5
        } else {
            1.0
        };
        // Ricalcola il coefficiente di rilascio al volo
        let release_s = (self.params.release_ms * 1e-3 * release_scale).max(1e-6);
        let attack_s = (self.params.attack_ms * 1e-3).max(1e-6);
        let _ = self.envelope.set_times(attack_s, release_s);
        level
    }
}

// ============================================================================
// Test di regressione
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    /// Test 1: compressione sopra soglia.
    #[test]
    fn compression_above_threshold() {
        let mut engine = BusCompEngine::new(48_000.0);
        let params = BusCompEngineParams {
            threshold_db: -20.0,
            ratio: 4.0,
            attack_ms: 1.0,
            release_ms: 100.0,
            ..Default::default()
        };
        engine.set_params(params);

        let mut max_gr = 0.0_f64;
        let mut out_peak = 0.0_f64;
        for i in 0..4800 {
            let x = 0.5 * (std::f64::consts::TAU * 440.0 * i as f64 / 48_000.0).sin();
            let out = engine.process(x, None, false);
            assert!(out.is_finite(), "output non-finito a campione {}", i);
            max_gr = max_gr.max(engine.gain_reduction_db());
            out_peak = out_peak.max(out.abs());
        }

        assert!(max_gr > 0.0, "deve esserci riduzione di guadagno sopra soglia");
        assert!(out_peak < 0.5, "picco di uscita {} deve essere < 0.5", out_peak);
    }

    /// Test 2: modalità Auto Release.
    #[test]
    fn auto_release_mode() {
        let mut engine_auto = BusCompEngine::new(48_000.0);
        let mut engine_fixed = BusCompEngine::new(48_000.0);

        let params_auto = BusCompEngineParams {
            threshold_db: -20.0,
            ratio: 4.0,
            attack_ms: 1.0,
            release_ms: 500.0,
            auto_release: true,
            ..Default::default()
        };
        let params_fixed = BusCompEngineParams {
            auto_release: false,
            ..params_auto
        };

        engine_auto.set_params(params_auto);
        engine_fixed.set_params(params_fixed);

        for i in 0..2400 {
            let x = 0.8 * (std::f64::consts::TAU * 200.0 * i as f64 / 48_000.0).sin();
            let _ = engine_auto.process(x, None, false);
            let _ = engine_fixed.process(x, None, false);
        }

        let gr_auto_before = engine_auto.gain_reduction_db();
        let gr_fixed_before = engine_fixed.gain_reduction_db();
        assert!(gr_auto_before > 0.0, "GR auto deve essere > 0 dopo segnale forte");
        assert!(gr_fixed_before > 0.0, "GR fixed deve essere > 0 dopo segnale forte");

        for _ in 0..4800 {
            let _ = engine_auto.process(0.0, None, false);
            let _ = engine_fixed.process(0.0, None, false);
        }

        let gr_auto_after = engine_auto.gain_reduction_db();
        let gr_fixed_after = engine_fixed.gain_reduction_db();

        assert!(
            gr_auto_after <= gr_fixed_after + 1.0,
            "Auto Release GR ({}) deve decadere almeno quanto Fixed ({})",
            gr_auto_after,
            gr_fixed_after
        );
    }

    /// (a) GR >= 18 dB su burst a -12 dBFS, soglia minima (-60 dB) e ratio 100:1.
    #[test]
    fn gr_at_least_18db_on_minus_12_dbfs_burst() {
        let mut engine = BusCompEngine::new(48_000.0);
        engine.set_params(BusCompEngineParams {
            threshold_db: -60.0,
            ratio: 100.0,
            attack_ms: 0.01,
            release_ms: 200.0,
            auto_release: false,
            makeup_db: 0.0,
            knee_db: 0.01,
            detector_offset_db: 0.0,
            reduction_scale: 1.0,
            sidechain_hpf_hz: 0.0,
        });
        engine.configure_sidechain(false, FilterType::HighPass, 30.0, 0.707, 0.0).unwrap();
        let amp = 0.251_188_64_f64; // -12 dBFS
        for _ in 0..5000 {
            engine.process(amp, None, false);
        }
        assert!(
            engine.gain_reduction_db() >= 18.0,
            "GR burst -12 dBFS: {:.2} dB (atteso >= 18 dB)",
            engine.gain_reduction_db()
        );
    }

    /// (b) Finestra transiente: primi 2 ms. Attack 30 ms vs 0.1 ms, delta >= 6 dB sul picco.
    #[test]
    fn transient_window_attack_30ms_vs_01ms_first_2ms() {
        let sr = 48_000.0;
        let n = (sr * 0.002) as usize;

        let make = |attack_ms: f64| -> BusCompEngine {
            let mut e = BusCompEngine::new(sr);
            e.set_params(BusCompEngineParams {
                threshold_db: -40.0,
                ratio: 100.0,
                attack_ms,
                release_ms: 1000.0,
                auto_release: false,
                makeup_db: 0.0,
                knee_db: 0.0,
                detector_offset_db: 0.0,
                reduction_scale: 1.0,
                sidechain_hpf_hz: 0.0,
            });
            e.configure_sidechain(false, FilterType::HighPass, 30.0, 0.707, 0.0).unwrap();
            e
        };

        let mut peak_slow = 0.0_f64;
        let mut e_slow = make(30.0);
        for _ in 0..n {
            peak_slow = peak_slow.max(e_slow.process(1.0, None, false).abs());
        }

        let mut peak_fast = 0.0_f64;
        let mut e_fast = make(0.1);
        for _ in 0..n {
            peak_fast = peak_fast.max(e_fast.process(1.0, None, false).abs());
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

        let engine = |threshold_db: f64| -> BusCompEngine {
            let mut e = BusCompEngine::new(sr);
            e.set_params(BusCompEngineParams {
                threshold_db,
                ratio: 4.0,
                attack_ms: 1.0,
                release_ms: 100.0,
                auto_release: false,
                makeup_db: 0.0,
                knee_db: 0.0,
                detector_offset_db: 0.0,
                reduction_scale: 1.0,
                sidechain_hpf_hz: 0.0,
            });
            e.configure_sidechain(false, FilterType::HighPass, 30.0, 0.707, 0.0).unwrap();
            e
        };

        let fundamental = |e: &mut BusCompEngine, freq: f64| -> f64 {
            let (mut re, mut im) = (0.0_f64, 0.0_f64);
            for i in 0..n {
                let x = amp * (std::f64::consts::TAU * freq * i as f64 / sr).sin();
                let y = e.process(x, None, false);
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
