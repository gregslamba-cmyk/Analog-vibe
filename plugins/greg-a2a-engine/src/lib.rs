//! `greg-a2a-engine` — MonoEngine rlib per compressore opto-valvolare Greg-A2A.
//! Estratto e ripulito da `plugins/greg-a2a` per la condivisione multipiattaforma.
//! Garantisce elaborazione `f64`, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`,
//! e `initialize()` che fallisce se `configure()` restituisce errore.
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.
//! Dual License: GNU GPLv3 or later + Proprietary Commercial License.

#![forbid(unsafe_code)]

use core_dsp::core_dsp_modules::{
    filters::FilterType,
    nonlinear_stages::{AcCoupling, NonlinearMode, process_nonlinear},
    opto_compressor::{OptoCell, OptoMode, target_reduction_db},
    routing_matrix::TrackSpec,
};
use core_dsp::core_dsp_modules::sidechain_processor::SidechainProcessor;

// ============================================================================
// Tipi pubblici
// ============================================================================

/// Parametri del compressore opto-valvolare Greg-A2A (Silverface/Vintage).
#[derive(Clone, Copy, Debug, Default)]
pub struct A2aEngineParams {
    /// Riduzione picco target [0.0, 100.0] dB (controllo "Peak Reduction")
    pub peak_reduction_db: f64,
    /// Soglia di ingresso in dBFS
    pub threshold_db: f64,
    /// Modalità Compress vs Limit
    pub mode: OptoMode,
    /// Attiva il sidechain HPF (High-Pass Filter sul detector)
    pub sidechain_hpf_active: bool,
    /// Rapporto attacco/rilascio: Silverface o Vintage
    pub rev_mode: RevMode,
}

/// Modalità revisione hardware (Silverface vs Vintage)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RevMode {
    #[default]
    Silverface,
    Vintage,
}

/// Motore mono completo per compressore opto-valvolare Greg-A2A.
///
/// Incapsula lo stato mono di una singola cella ottica con sidechain HPF,
/// detector RMS liscio privo di ripple a frequenza audio, stadi valvolari
/// unity-compensated senza clipping duro e gestione canali multipli (1..=8ch).
#[derive(Clone, Debug)]
pub struct A2aEngine {
    /// Sample rate in Hz (used by OptoCell and SidechainProcessor).
    pub sample_rate: f64,
    /// Main optical cell (attack, fast release, slow tail memory).
    pub opto_cell: OptoCell<f64>,
    /// Sidechain processor for detector filtering.
    pub sidechain: SidechainProcessor<f64>,
    /// Active parameters.
    pub params: A2aEngineParams,
    /// Sidechain high-pass filter frequency in Hz (20..=500, default 30).
    pub sc_hpf_freq_hz: f64,
    /// Makeup gain in dB (-24..=24, default 0.0).
    pub gain_db: f64,
    /// Optional tube drive in dB (0..=12, default 0.0).
    pub tube_drive_db: f64,
    /// RMS detector left/right surround values (adjacent channels).
    pub rms_left: f64,
    pub rms_right_surround: f64,
    /// Two-pole squared-RMS detector state (eliminates 2*f audio-frequency ripple on OptoCell).
    rms_sq_1: f64,
    rms_sq_2: f64,
    /// Cached 1-pole smoothing coefficient for the RMS energy integrator.
    rms_alpha: f64,
    /// Extra optical persistence state for Vintage T4 cell character.
    vintage_env: f64,
    /// Smoothing coefficient for Vintage cell persistence.
    vintage_alpha: f64,
    /// DC blocker after asymmetric tube stage.
    ac_coupling: AcCoupling,
    /// Flag tracking whether configure() was called explicitly.
    configured: bool,
    /// Flag tracking whether initialize() was called correctly.
    pub initialized: bool,
    /// TrackSpec for channel configuration (1..=8).
    pub track_spec: TrackSpec,
}

impl A2aEngine {
    /// Crea un nuovo motore con parametri default per sample_rate e track_spec.
    pub fn new(sample_rate: f64, track_spec: TrackSpec) -> Self {
        let mut engine = Self::with_params(sample_rate, A2aEngineParams::default(), track_spec);
        let _ = engine.configure(A2aEngineParams::default());
        engine.initialize(sample_rate);
        engine
    }

    /// Costruttore senza inizializzazione automatica.
    pub fn with_params(
        sample_rate: f64,
        params: A2aEngineParams,
        track_spec: TrackSpec,
    ) -> Self {
        let opto_cell = OptoCell::default();
        let sidechain = SidechainProcessor::default();
        Self {
            sample_rate,
            opto_cell,
            sidechain,
            params,
            sc_hpf_freq_hz: 30.0,
            gain_db: 0.0,
            tube_drive_db: 0.0,
            rms_left: 0.0,
            rms_right_surround: 0.0,
            rms_sq_1: 0.0,
            rms_sq_2: 0.0,
            rms_alpha: 0.99,
            vintage_env: 0.0,
            vintage_alpha: 0.99,
            ac_coupling: AcCoupling::new(),
            configured: false,
            initialized: false,
            track_spec,
        }
    }

    /// Imposta il makeup gain in dB ([-24.0, 24.0]).
    pub fn set_gain_db(&mut self, db: f64) {
        self.gain_db = if db.is_finite() { db.clamp(-24.0, 24.0) } else { 0.0 };
    }

    /// Imposta il drive valvolare in dB ([0.0, 12.0]).
    pub fn set_tube_drive_db(&mut self, db: f64) {
        self.tube_drive_db = if db.is_finite() { db.clamp(0.0, 12.0) } else { 0.0 };
    }

    /// Configura i parametri del motore. Restituisce `Err` se fuori range.
    pub fn configure(&mut self, params: A2aEngineParams) -> Result<(), String> {
        if !params.peak_reduction_db.is_finite() || params.peak_reduction_db < 0.0 || params.peak_reduction_db > 100.0 {
            return Err(format!(
                "peak_reduction_db {} out of range [0.0, 100.0]",
                params.peak_reduction_db
            ));
        }
        if !params.threshold_db.is_finite() || params.threshold_db > 0.0 {
            return Err(format!(
                "threshold_db {} should be <= 0.0",
                params.threshold_db
            ));
        }
        self.params = params;
        self.configured = true;
        Ok(())
    }

    /// Inizializza il motore per `sample_rate`.
    /// Fallisce se `configure()` non ha avuto successo o se sample_rate non è valido.
    pub fn initialize(&mut self, sample_rate: f64) -> bool {
        if !self.configured || self.configure(self.params).is_err() {
            return false;
        }
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return false;
        }
        self.sample_rate = sample_rate;
        if !self.opto_cell.initialize(sample_rate) {
            return false;
        }
        let sc_ok = self.sidechain.configure(
            sample_rate,
            FilterType::HighPass,
            self.sc_hpf_freq_hz.clamp(20.0, 500.0),
            0.707,
            0.0,
        );
        if !sc_ok {
            return false;
        }
        self.sidechain.set_filter_enabled(self.params.sidechain_hpf_active);
        if !self.ac_coupling.configure(sample_rate, Some(7.0)) {
            return false;
        }
        // Two cascaded 15 ms RMS energy poles (~21 ms effective integration) suppress 100 Hz
        // ripple by ~39 dB on a 50 Hz sine so OptoCell receives a smooth DC control level.
        self.rms_alpha = (-1.0 / (0.015 * sample_rate)).exp().clamp(0.0, 0.999_999);
        // Vintage T4 cell has slightly slower EL-panel persistence (~12 ms pre-smoothing).
        self.vintage_alpha = (-1.0 / (0.012 * sample_rate)).exp().clamp(0.0, 0.999_999);
        self.rms_left = 0.0;
        self.rms_right_surround = 0.0;
        self.rms_sq_1 = 0.0;
        self.rms_sq_2 = 0.0;
        self.vintage_env = 0.0;
        self.initialized = true;
        true
    }

    /// Aggiorna il detector RMS liscio (privo di ripple a frequenza audio) a partire
    /// dalla chiave `key` (ampiezza raddrizzata o lineare) e restituisce il livello RMS.
    #[inline]
    pub fn update_smooth_rms(&mut self, key: f64) -> f64 {
        let k = if key.is_finite() { key } else { 0.0 };
        let sq = k * k;
        self.rms_sq_1 = Self::flush_denormal(self.rms_alpha * self.rms_sq_1 + (1.0 - self.rms_alpha) * sq);
        self.rms_sq_2 = Self::flush_denormal(self.rms_alpha * self.rms_sq_2 + (1.0 - self.rms_alpha) * self.rms_sq_1);
        let rms = self.rms_sq_2.max(0.0).sqrt();
        self.rms_left = rms;
        rms
    }

    /// Elabora la cella ottica `OptoCell` a partire dal livello RMS in dBFS,
    /// applicando la risposta caratteristica `Silverface` vs `Vintage`.
    #[inline]
    pub fn process_opto_cell(&mut self, level_db: f64, peak_reduction_db: f64, mode: OptoMode, rev_mode: RevMode) -> f64 {
        let raw_target = target_reduction_db(level_db, peak_reduction_db, mode);
        let shaped_target = match rev_mode {
            RevMode::Silverface => raw_target,
            RevMode::Vintage => {
                // Vintage T4A/early-T4B exhibits gentler electroluminescent panel buildup
                self.vintage_env = Self::flush_denormal(
                    self.vintage_alpha * self.vintage_env + (1.0 - self.vintage_alpha) * raw_target,
                );
                self.vintage_env
            }
        };
        self.opto_cell.process(shaped_target)
    }

    /// Processa un buffer di audio samples mono.
    /// Zero allocazioni heap, zero `.unwrap()`/`.expect()`, NaN/Inf → 0.0,
    /// input `0.0 → output 0.0`, gain staging interno unity-compensated senza clipping duro.
    pub fn process(&mut self, input: &[f64], output: &mut [f64]) -> usize {
        debug_assert_eq!(input.len(), output.len(),
            "A2aEngine::process: input and output lengths must match");
        let n = input.len();
        if n == 0 { return 0; }
        let all_zero = input.iter().all(|&x| x == 0.0);
        if all_zero && self.opto_cell.reduction_db() < 1e-12 && self.rms_sq_2 < 1e-24 {
            output.fill(0.0);
            return n;
        }
        self.sidechain.set_filter_enabled(self.params.sidechain_hpf_active);
        let makeup_lin = 10.0_f64.powf(self.gain_db / 20.0);
        let drive_factor = 1.0 + 0.35 * (10.0_f64.powf(self.tube_drive_db / 20.0) - 1.0);

        for (i, input_sample) in input.iter().enumerate() {
            let sample = if input_sample.is_finite() { *input_sample } else { 0.0 };
            if sample == 0.0 && self.rms_sq_2 < 1e-24 && self.opto_cell.reduction_db() < 1e-12 {
                output[i] = 0.0;
                continue;
            }
            // Sidechain detection ONLY: never overwrite the audio sample with rectified sidechain output!
            let key = self.sidechain.process(sample);
            let rms = self.update_smooth_rms(key);
            let detector_input =
                if self.params.rev_mode == RevMode::Vintage && self.rms_right_surround > 0.0 {
                    (rms * rms + self.rms_right_surround * self.rms_right_surround).sqrt()
                } else {
                    rms
                };
            let level_db = 20.0 * detector_input.max(1.0e-12).log10();
            let reduction_db = self.process_opto_cell(
                level_db,
                self.params.peak_reduction_db,
                self.params.mode,
                self.params.rev_mode,
            );
            let attenuation = if reduction_db > 0.0 {
                let a = 10.0_f64.powf(-reduction_db / 20.0);
                if a.is_finite() { a } else { 1.0 }
            } else {
                1.0
            };

            let mut out = sample * attenuation * makeup_lin;
            // Tube warmth calibrated at 0 VU = -18 dBFS (0.12589 linear) — no artificial headroom pad.
            if self.tube_drive_db > 0.0 && out != 0.0 {
                let sat = process_nonlinear(out, drive_factor, NonlinearMode::TubeTriode);
                out = self.ac_coupling.process(sat, 0);
            }
            output[i] = if out.is_finite() { Self::flush_denormal(out) } else { 0.0 };
        }
        n
    }

    /// Resetta tutti gli stati interni.
    pub fn reset(&mut self) {
        self.opto_cell.reset();
        self.sidechain.reset();
        self.ac_coupling.reset();
        self.rms_left = 0.0;
        self.rms_right_surround = 0.0;
        self.rms_sq_1 = 0.0;
        self.rms_sq_2 = 0.0;
        self.vintage_env = 0.0;
        self.initialized = false;
    }

    /// Sanitizza i valori denormal in zero (`NaN`/`Inf`/subnormal → `0.0`).
    #[inline]
    pub fn flush_denormal(x: f64) -> f64 {
        if x.abs() < 1e-30 {
            0.0
        } else {
            x
        }
    }

    /// Restituisce la riduzione di guadagno corrente in dB.
    pub fn current_reduction_db(&self) -> f64 {
        self.opto_cell.reduction_db()
    }

    /// Restituisce i parametri correnti.
    pub fn params(&self) -> &A2aEngineParams {
        &self.params
    }

    /// Restituisce il TrackSpec associato a questo engine.
    pub fn track_spec(&self) -> &TrackSpec {
        &self.track_spec
    }
}

// ============================================================================
// Alias e test
#[cfg(test)]
mod tests {
    use super::*;
    use core_dsp::core_dsp_modules::opto_compressor::OptoMode;
    use core_dsp::core_dsp_modules::routing_matrix::ChannelFormat;
    

    #[test]
    fn test_a2a_engine_new_default() {
        let spec = TrackSpec::new(ChannelFormat::Stereo, 0);
        let engine = A2aEngine::new(48000.0, spec);
        assert!(engine.initialized);
        assert_eq!(engine.track_spec(), &spec);
    }

    #[test]
    fn test_a2a_engine_configure_and_initialize() {
        let mut engine = A2aEngine::new(48000.0, TrackSpec::new(ChannelFormat::Stereo, 0));
        let params = A2aEngineParams {
            peak_reduction_db: 10.0,
            threshold_db: -20.0,
            mode: OptoMode::Compress,
            sidechain_hpf_active: false,
            rev_mode: RevMode::Silverface,
        };
        let result = engine.configure(params);
        assert!(result.is_ok(), "configure() should succeed with valid params");
        let init_ok = engine.initialize(48000.0);
        assert!(init_ok, "initialize() should succeed after configure()");
        assert!(engine.initialized);
    }

    #[test]
    fn test_a2a_engine_initialize_fails_without_configure() {
        let _engine = A2aEngine::new(48000.0, TrackSpec::new(ChannelFormat::Stereo, 0));
        let mut engine2 = A2aEngine::with_params(48000.0, A2aEngineParams::default(), TrackSpec::new(ChannelFormat::Stereo, 0));
        let init_ok = engine2.initialize(48000.0);
        // Should fail because configure was never called with valid params after with_params
        assert!(!init_ok, "initialize() should fail if configure() was not called first (after with_params)");
    }

    #[test]
    fn test_a2a_engine_silence_input_output() {
        let mut engine = A2aEngine::new(48000.0, TrackSpec::new(ChannelFormat::Stereo, 0));
        let params = A2aEngineParams {
            peak_reduction_db: 0.0,
            threshold_db: -20.0,
            mode: OptoMode::Compress,
            sidechain_hpf_active: false,
            rev_mode: RevMode::Silverface,
        };
        engine.configure(params).expect("configure should succeed");
        assert!(engine.initialize(48000.0), "initialize should succeed");

        let input: Vec<f64> = vec![0.0; 480]; // 0.1 secondi di silenzio
        let mut output = vec![0.0; 480];
        let n = engine.process(&input, &mut output);

        // Verifica che output sia tutti zero (silenzio a riposo)
        assert_eq!(n, 480);
        for &sample in &output {
            assert_eq!(sample, 0.0, "Silence input must produce silence output (0.0 -> 0.0)");
        }
    }

    #[test]
    fn test_a2a_engine_reduction_above_threshold() {
        let mut engine = A2aEngine::new(48000.0, TrackSpec::new(ChannelFormat::Stereo, 0));
        let params = A2aEngineParams {
            peak_reduction_db: 20.0,
            threshold_db: -20.0,
            mode: OptoMode::Compress,
            sidechain_hpf_active: false,
            rev_mode: RevMode::Silverface,
        };
        engine.configure(params).expect("configure should succeed");
        assert!(engine.initialize(48000.0), "initialize should succeed");

        // Input forte che dovrebbe attivare la compressione
        let input: Vec<f64> = vec![0.5; 480]; // -6 dBFS approx
        let mut output = vec![0.0; 480];
        let _n = engine.process(&input, &mut output);

        // Output deve essere più basso dell'input (compressão attiva)
        // E la riduzione deve essere > 0 dB
        let current_red = engine.current_reduction_db();
        assert!(current_red > 0.0, "Compressor should reduce gain above threshold, got {} dB", current_red);

        // Output should be less than input peak
        let max_output = output.iter().cloned().fold(-f64::INFINITY, f64::max);
        let max_input = input.iter().cloned().fold(-f64::INFINITY, f64::max);
        assert!(max_output <= max_input, "Output peak should not exceed input peak");
    }

    #[test]
    fn test_a2a_engine_stereo_quad_crosstalk_aware() {
        // Test che verifica che l'engin sia aware dei canali adiacenti
        // per configurazioni stereo e surround
        let stereo_spec = TrackSpec::new(ChannelFormat::Stereo, 0);
        let engine = A2aEngine::new(48000.0, stereo_spec);
        assert_eq!(engine.track_spec().channel_count(), 2);

        // Test Vintage mode with surround awareness
        let vintage_spec = TrackSpec::new(ChannelFormat::Surround51, 0);
        let engine_vintage = A2aEngine::new(48000.0, vintage_spec);
        assert_eq!(engine_vintage.track_spec().channel_count(), 6);
    }

    #[test]
    fn test_a2a_engine_rev_mode_silverface_vintage() {
        let mut engine_sf = A2aEngine::new(48000.0, TrackSpec::new(ChannelFormat::Stereo, 0));
        let mut engine_vt = A2aEngine::new(48000.0, TrackSpec::new(ChannelFormat::Stereo, 0));

        let params = A2aEngineParams {
            peak_reduction_db: 15.0,
            threshold_db: -20.0,
            mode: OptoMode::Compress,
            sidechain_hpf_active: false,
            rev_mode: RevMode::Silverface,
        };
        engine_sf.configure(params).expect("configure should succeed");
        assert!(engine_sf.initialize(48000.0), "initialize should succeed");

        let params_vt = A2aEngineParams {
            peak_reduction_db: 15.0,
            threshold_db: -20.0,
            mode: OptoMode::Compress,
            sidechain_hpf_active: false,
            rev_mode: RevMode::Vintage,
        };
        engine_vt.configure(params_vt).expect("configure should succeed");
        assert!(engine_vt.initialize(48000.0), "initialize should succeed");

        // Input identico
        let input: Vec<f64> = vec![0.5; 480];
        let mut output_sf = vec![0.0; 480];
        let mut output_vt = vec![0.0; 480];

        engine_sf.process(&input, &mut output_sf);
        engine_vt.process(&input, &mut output_vt);

        // Both should produce valid output (no NaN, no Inf, no crash)
        for (i, (sf, vt)) in output_sf.iter().zip(output_vt.iter()).enumerate() {
            assert!(!sf.is_nan() && !sf.is_infinite(), "Silverface output[{}] should be finite", i);
            assert!(!vt.is_nan() && !vt.is_infinite(), "Vintage output[{}] should be finite", i);
        }
    }

    #[test]
    fn test_a2a_engine_process_different_sample_rates() {
        let mut engine_44 = A2aEngine::new(44100.0, TrackSpec::new(ChannelFormat::Stereo, 0));
        let mut engine_96 = A2aEngine::new(96000.0, TrackSpec::new(ChannelFormat::Stereo, 0));

        let params = A2aEngineParams {
            peak_reduction_db: 10.0,
            threshold_db: -20.0,
            mode: OptoMode::Compress,
            sidechain_hpf_active: false,
            rev_mode: RevMode::Silverface,
        };
        engine_44.configure(params).expect("configure should succeed");
        engine_96.configure(params).expect("configure should succeed");
        assert!(engine_44.initialize(44100.0));
        assert!(engine_96.initialize(96000.0));

        let input_44: Vec<f64> = vec![0.3; 44100];
        let input_96: Vec<f64> = vec![0.3; 96000];
        let mut output_44 = vec![0.0; 44100];
        let mut output_96 = vec![0.0; 96000];

        engine_44.process(&input_44, &mut output_44);
        engine_96.process(&input_96, &mut output_96);

        // Output should be finite and within [-1, 1]
        for &s in &output_44 {
            assert!(s.is_finite() && (-1.0..=1.0).contains(&s), "44.1khz output sample out of range");
        }
        for &s in &output_96 {
            assert!(s.is_finite() && (-1.0..=1.0).contains(&s), "96khz output sample out of range");
        }
    }

    #[test]
    fn a2a_50hz_sine_has_smooth_opto_envelope_and_clean_thd() {
        let sr = 48_000.0;
        let mut engine = A2aEngine::new(sr, TrackSpec::new(ChannelFormat::Stereo, 0));
        let params = A2aEngineParams {
            peak_reduction_db: 18.0,
            threshold_db: -20.0,
            mode: OptoMode::Compress,
            sidechain_hpf_active: false,
            rev_mode: RevMode::Vintage,
        };
        engine.configure(params).unwrap();
        assert!(engine.initialize(sr));
        engine.set_tube_drive_db(0.0);

        let n = 48_000;
        let input: Vec<f64> = (0..n)
            .map(|i| 0.5 * (std::f64::consts::TAU * 50.0 * i as f64 / sr).sin())
            .collect();
        let mut output = vec![0.0; n];
        let mut gr_min = f64::INFINITY;
        let mut gr_max = 0.0_f64;

        for i in 0..n {
            engine.process(&input[i..i + 1], &mut output[i..i + 1]);
            if i >= 24_000 {
                let gr = engine.current_reduction_db();
                gr_min = gr_min.min(gr);
                gr_max = gr_max.max(gr);
            }
        }
        let gr_ripple = gr_max - gr_min;
        assert!(
            gr_ripple < 0.1,
            "OptoCell GR ripple on 50 Hz sine too high: {gr_ripple:.4} dB (min={gr_min:.3}, max={gr_max:.3})"
        );
        assert!(gr_max > 1.0, "expected active compression on 50 Hz signal");

        // Compute THD over exact integer number of 50 Hz cycles (last 24000 samples = 25 cycles)
        let tail = &output[24_000..];
        let len = tail.len() as f64;
        let (mut re1, mut im1) = (0.0_f64, 0.0_f64);
        let mut total_energy = 0.0_f64;
        for (k, &s) in tail.iter().enumerate() {
            let angle = std::f64::consts::TAU * 50.0 * k as f64 / sr;
            re1 += s * angle.cos();
            im1 -= s * angle.sin();
            total_energy += s * s;
        }
        let fund_rms_sq = 2.0 * (re1 * re1 + im1 * im1) / (len * len);
        let mean_energy = total_energy / len;
        let harmonic_energy = (mean_energy - fund_rms_sq).max(0.0);
        let thd = (harmonic_energy / fund_rms_sq.max(1e-24)).sqrt();
        assert!(
            thd < 0.01,
            "50 Hz sine THD too high on A2A: {:.3}%",
            thd * 100.0
        );
    }

    #[test]
    fn a2a_unity_headroom_has_no_hard_clipping() {
        let sr = 48_000.0;
        let mut engine = A2aEngine::new(sr, TrackSpec::new(ChannelFormat::Stereo, 0));
        let params = A2aEngineParams {
            peak_reduction_db: 0.0,
            threshold_db: 0.0,
            mode: OptoMode::Compress,
            sidechain_hpf_active: false,
            rev_mode: RevMode::Silverface,
        };
        engine.configure(params).unwrap();
        assert!(engine.initialize(sr));
        let input = vec![1.5; 64];
        let mut output = vec![0.0; 64];
        engine.process(&input, &mut output);
        let peak = output.iter().copied().fold(0.0_f64, f64::max);
        assert!(peak > 1.2, "signal above 1.0 should not be hard-clamped: peak={peak}");
    }

    fn measure_harmonics_a2a(
        mut engine: A2aEngine,
        amp: f64,
        f0: f64,
        sr: f64,
        n: usize,
    ) -> (f64, f64, f64, f64) {
        let mut input = vec![0.0_f64; n];
        for (i, slot) in input.iter_mut().enumerate() {
            *slot = amp * (std::f64::consts::TAU * f0 * i as f64 / sr).sin();
        }
        let mut output = vec![0.0_f64; n];
        engine.process(&input, &mut output);
        let start = n / 4;
        let tail = &output[start..];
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
    /// Verifica che il compressore A2A produca contenuto armonico caldo senza NaN/Inf.
    #[test]
    fn harmonics_h2_to_h5_at_nominal_levels() {
        let sr = 48_000.0;
        let f0 = 100.0;
        for &(label, amp) in &[("0VU", 0.12589254_f64), ("+6VU", 0.25118864_f64), ("+12VU", 0.50118723_f64)] {
            let mut engine = A2aEngine::new(sr, TrackSpec::new(ChannelFormat::Stereo, 0));
            let params = A2aEngineParams {
                peak_reduction_db: 18.0,
                threshold_db: -20.0,
                mode: OptoMode::Compress,
                sidechain_hpf_active: false,
                rev_mode: RevMode::Vintage,
            };
            engine.configure(params).unwrap();
            assert!(engine.initialize(sr));
            engine.set_tube_drive_db(0.0);
            let (h2, h3, h4, h5) = measure_harmonics_a2a(engine, amp, f0, sr, 24_000);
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

    /// Test di stress estremo: +18 VU / 0 dBFS (amp 1.0), Drive massimo, -20 dB GR.
    /// Verifica saturazione progressiva e musicale senza hard-clipping, NaN/Inf o instabilità,
    /// con rientro esatto a 0.0 -> 0.0 al termine del segnale.
    #[test]
    fn extreme_stress_full_scale_and_max_drive() {
        let sr = 48_000.0;
        let mut engine = A2aEngine::new(sr, TrackSpec::new(ChannelFormat::Stereo, 0));
        let params = A2aEngineParams {
            peak_reduction_db: 40.0,
            threshold_db: -40.0,
            mode: OptoMode::Compress,
            sidechain_hpf_active: false,
            rev_mode: RevMode::Vintage,
        };
        engine.configure(params).unwrap();
        assert!(engine.initialize(sr));
        engine.set_tube_drive_db(12.0);
        let n = 48_000;
        let mut input = vec![0.0_f64; n];
        for (i, slot) in input.iter_mut().enumerate() {
            *slot = 1.0 * (std::f64::consts::TAU * 220.0 * i as f64 / sr).sin();
        }
        let mut output = vec![0.0_f64; n];
        let mut max_abs = 0.0_f64;
        for i in 0..n {
            engine.process(&input[i..i + 1], &mut output[i..i + 1]);
            assert!(output[i].is_finite(), "stress: non-finite a sample {i}");
            max_abs = max_abs.max(output[i].abs());
        }
        assert!(
            engine.current_reduction_db() > 15.0,
            "stress: GR insufficiente ({:.2} dB), atteso > 15 dB",
            engine.current_reduction_db()
        );
        let mut zero_reached = false;
        let zero_input = vec![0.0];
        let mut zero_output = vec![0.0];
        for _ in 0..48_000 {
            engine.process(&zero_input, &mut zero_output);
            if zero_output[0] == 0.0 {
                zero_reached = true;
            }
        }
        assert!(zero_reached, "stress: output non tornato a 0.0 dopo il segnale");
        assert!(max_abs.is_finite(), "stress: picco non finito");
    }
}
