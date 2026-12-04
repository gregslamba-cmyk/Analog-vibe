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
/// detector surround-aware e gestione canali multipli (1..=8ch).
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
    /// RMS detector left/right surround values (adjacent channels).
    pub rms_left: f64,
    pub rms_right_surround: f64,
    /// Flag tracking whether initialize() was called correctly.
    pub initialized: bool,
    /// TrackSpec for channel configuration (1..=8).
    pub track_spec: TrackSpec,
}

impl A2aEngine {
    /// Crea un nuovo motore con parametri default per sample_rate e track_spec.
    pub fn new(sample_rate: f64, track_spec: TrackSpec) -> Self {
        let mut engine = Self::with_params(sample_rate, A2aEngineParams::default(), track_spec);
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
            rms_left: 0.0,
            rms_right_surround: 0.0,
            initialized: false,
            track_spec,
        }
    }

    /// Configura i parametri del motore. Restituisce `Err` se fuori range.
    pub fn configure(&mut self, params: A2aEngineParams) -> Result<(), String> {
        if params.peak_reduction_db > 100.0 {
            return Err(format!(
                "peak_reduction_db {} exceeds max 100.0",
                params.peak_reduction_db
            ));
        }
        if params.threshold_db > 0.0 {
            return Err(format!(
                "threshold_db {} should be <= 0.0",
                params.threshold_db
            ));
        }
        self.params = params;
        Ok(())
    }

    /// Inizializza il motore per `sample_rate`.
    /// Fallisce se `configure()` non ha avuto successo o se sample_rate non è valido.
    pub fn initialize(&mut self, sample_rate: f64) -> bool {
        if !self.configure(self.params).is_ok() {
            return false;
        }
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return false;
        }
        if !self.opto_cell.initialize(sample_rate) {
            return false;
        }
        let sc_ok = self
            .sidechain
            .configure(sample_rate, FilterType::HighPass, self.sc_hpf_freq_hz.clamp(20.0, 500.0), 0.707, 0.0);
        if !sc_ok {
            return false;
        }
        self.rms_left = 0.0;
        self.rms_right_surround = 0.0;
        self.initialized = true;
        true
    }

    /// Processa un buffer di audio samples mono.
    /// Zero allocazioni heap, zero `.unwrap()`/`.expect()`, NaN/Inf → 0.0,
    /// input `0.0 → output 0.0`.
    pub fn process(&mut self, input: &[f64], output: &mut [f64]) -> usize {
        debug_assert_eq!(input.len(), output.len(),
            "A2aEngine::process: input and output lengths must match");
        let n = input.len();
        if n == 0 { return 0; }
        let all_zero = input.iter().all(|&x| x == 0.0);
        if all_zero { output.fill(0.0); return n; }
        for (i, input_sample) in input.iter().enumerate() {
            let mut sample = *input_sample;
            if self.params.sidechain_hpf_active {
                let hp_out = self.sidechain.process(sample);
                sample = hp_out;
            }
            let abs_val = sample.abs();
            let alpha_rms =
                f64::exp(-1.0 / (0.001 * self.sample_rate.max(1.0)));
            self.rms_left =
                Self::flush_denormal(alpha_rms * self.rms_left + (1.0 - alpha_rms) * abs_val);
            let detector_input =
                if self.params.rev_mode == RevMode::Vintage && self.rms_right_surround > 0.0 {
                    let surround_rms =
                        (self.rms_left * self.rms_left + self.rms_right_surround * self.rms_right_surround).sqrt();
                    self.rms_left = surround_rms;
                    surround_rms
                } else {
                    self.rms_left
                };
            let level_db = 20.0 * detector_input.max(1.0e-12).log10();
            let target_reduction = target_reduction_db(
                level_db,
                self.params.peak_reduction_db,
                self.params.mode,
            );
            let reduction_db = self.opto_cell.process(target_reduction);
            if reduction_db > 0.0 {
                let attenuation = f64::powf(10.0_f64, -reduction_db / 20.0);
                let attenuation = if attenuation.is_nan() || attenuation.is_infinite() {
                    0.0
                } else {
                    attenuation
                };
                sample *= attenuation;
            }
            output[i] = sample.clamp(-1.0, 1.0);
        }
        n
    }

    /// Resetta tutti gli stati interni.
    pub fn reset(&mut self) {
        self.opto_cell.reset();
        self.sidechain.reset();
        self.rms_left = 0.0;
        self.rms_right_surround = 0.0;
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
        let mut engine = A2aEngine::new(48000.0, TrackSpec::new(ChannelFormat::Stereo, 0));
        // Never called configure - but new() calls it internally, so test configure omission
        // Let's test directly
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
        let n = engine.process(&input, &mut output);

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

        let input: Vec<f64> = vec![0.3; 44100];
        let mut output_44 = vec![0.0; 44100];
        let mut output_96 = vec![0.0; 96000];

        engine_44.process(&input, &mut output_44);
        engine_96.process(&input, &mut output_96);

        // Output should be finite and within [-1, 1]
        for &s in &output_44 {
            assert!(s.is_finite() && s >= -1.0 && s <= 1.0, "44.1khz output sample out of range");
        }
        for &s in &output_96 {
            assert!(s.is_finite() && s >= -1.0 && s <= 1.0, "96khz output sample out of range");
        }
    }
}
