//! `greg-a3a-engine` — MonoEngine rlib per compressore opto-solid-state Greg-A3A.
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.
//! Dual License: GNU GPLv3 or later + Proprietary Commercial License.
#![forbid(unsafe_code)]

use core_dsp::core_dsp_modules::{
    filters::FilterType,
    opto_compressor::{OptoCell, OptoMode, target_solid_state_reduction_db},
    routing_matrix::TrackSpec,
};
use core_dsp::core_dsp_modules::sidechain_processor::SidechainProcessor;

/// Parametri del compressore opto-solid-state Greg-A3A.
#[derive(Clone, Copy, Debug)]
pub struct A3aEngineParams {
    pub peak_reduction_db: f64,
    pub threshold_db: f64,
    pub mode: OptoMode,
    pub sidechain_hpf_active: bool,
    pub sidechain_hpf_freq_hz: f64,
    pub rev_mode: RevMode,
}

impl Default for A3aEngineParams {
    fn default() -> Self {
        Self {
            peak_reduction_db: 0.0,
            threshold_db: 0.0,
            mode: OptoMode::Compress,
            sidechain_hpf_active: false,
            sidechain_hpf_freq_hz: 80.0,
            rev_mode: RevMode::SolidState,
        }
    }
}

/// Modalità revisione hardware.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RevMode {
    #[default]
    SolidState,
    Vintage,
}

/// Motore mono completo per compressore opto-solid-state Greg-A3A.
#[derive(Clone, Debug)]
pub struct A3aEngine {
    pub sample_rate: f64,
    pub opto_cell: OptoCell<f64>,
    pub sidechain: SidechainProcessor<f64>,
    pub params: A3aEngineParams,
    pub rms_left: f64,
    pub rms_right_surround: f64,
    pub initialized: bool,
    pub track_spec: TrackSpec,
}

impl A3aEngine {
    pub fn new(sample_rate: f64, track_spec: TrackSpec) -> Self {
        let mut e = Self::with_params(sample_rate, A3aEngineParams::default(), track_spec);
        e.initialize(sample_rate);
        e
    }
    pub fn with_params(sample_rate: f64, params: A3aEngineParams, track_spec: TrackSpec) -> Self {
        Self {
            sample_rate,
            opto_cell: OptoCell::default(),
            sidechain: SidechainProcessor::default(),
            params,
            rms_left: 0.0,
            rms_right_surround: 0.0,
            initialized: false,
            track_spec,
        }
    }
    pub fn configure(&mut self, params: A3aEngineParams) -> Result<(), String> {
        if params.peak_reduction_db > 100.0 {
            return Err(format!("peak_reduction_db {} exceeds max 100.0", params.peak_reduction_db));
        }
        if params.threshold_db > 0.0 {
            return Err(format!("threshold_db {} should be <= 0.0", params.threshold_db));
        }
        if !(20.0..=500.0).contains(&params.sidechain_hpf_freq_hz) {
            return Err(format!("sidechain_hpf_freq_hz {} must be in range [20.0, 500.0] Hz", params.sidechain_hpf_freq_hz));
        }
        self.params = params;
        Ok(())
    }
    pub fn initialize(&mut self, sample_rate: f64) -> bool {
        if self.configure(self.params).is_err() { return false; }
        if !sample_rate.is_finite() || sample_rate <= 0.0 { return false; }
        if !self.opto_cell.initialize(sample_rate) { return false; }
        if !self.sidechain.configure(sample_rate, FilterType::HighPass, self.params.sidechain_hpf_freq_hz, 0.707, 0.0) { return false; }
        self.rms_left = 0.0;
        self.rms_right_surround = 0.0;
        self.initialized = true;
        true
    }
    pub fn process(&mut self, input: &[f64], output: &mut [f64]) -> usize {
        debug_assert_eq!(input.len(), output.len(), "A3aEngine::process: length mismatch");
        let n = input.len();
        if n == 0 { return 0; }
        if input.iter().all(|&x| x == 0.0) { output.fill(0.0); return n; }
        for (i, &x) in input.iter().enumerate() {
            let mut sample = x;
            if self.params.sidechain_hpf_active { sample = self.sidechain.process(sample); }
            let abs_val = sample.abs();
            let alpha = f64::exp(-1.0 / (0.001 * self.sample_rate.max(1.0)));
            self.rms_left = Self::flush_denormal(alpha * self.rms_left + (1.0 - alpha) * abs_val);
            let det = if self.params.rev_mode == RevMode::Vintage && self.rms_right_surround > 0.0 {
                let s = (self.rms_left * self.rms_left + self.rms_right_surround * self.rms_right_surround).sqrt();
                self.rms_left = s;
                s
            } else { self.rms_left };
            let level_db = 20.0 * det.max(1.0e-12).log10();
            let target = target_solid_state_reduction_db(level_db, self.params.peak_reduction_db, self.params.mode);
            let red = self.opto_cell.process(target);
            if red > 0.0 {
                let att = f64::powf(10.0, -red / 20.0);
                let att = if att.is_finite() { att } else { 0.0 };
                sample *= att;
            }
            output[i] = sample.clamp(-1.0, 1.0);
        }
        n
    }
    pub fn reset(&mut self) {
        self.opto_cell.reset();
        self.sidechain.reset();
        self.rms_left = 0.0;
        self.rms_right_surround = 0.0;
        self.initialized = false;
    }
    #[inline]
    pub fn flush_denormal(x: f64) -> f64 {
        if x.abs() < 1e-30 { 0.0 } else { x }
    }
    pub fn current_reduction_db(&self) -> f64 { self.opto_cell.reduction_db() }
    pub fn params(&self) -> &A3aEngineParams { &self.params }
    pub fn track_spec(&self) -> &TrackSpec { &self.track_spec }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_dsp::core_dsp_modules::routing_matrix::ChannelFormat;

    fn valid_params() -> A3aEngineParams {
        A3aEngineParams {
            peak_reduction_db: 10.0,
            threshold_db: -20.0,
            mode: OptoMode::Compress,
            sidechain_hpf_active: false,
            sidechain_hpf_freq_hz: 80.0,
            rev_mode: RevMode::SolidState,
        }
    }

    #[test]
    fn new_default_initializes() {
        let spec = TrackSpec::new(ChannelFormat::Stereo, 0);
        let e = A3aEngine::new(48000.0, spec);
        assert!(e.initialized);
        assert_eq!(e.track_spec(), &spec);
    }

    #[test]
    fn configure_valid_and_invalid_freq() {
        let mut e = A3aEngine::new(48000.0, TrackSpec::new(ChannelFormat::Stereo, 0));
        assert!(e.configure(valid_params()).is_ok());
        let mut p = valid_params();
        p.sidechain_hpf_freq_hz = 1000.0;
        assert!(e.configure(p).is_err());
        p.sidechain_hpf_freq_hz = 10.0;
        assert!(e.configure(p).is_err());
        p.sidechain_hpf_freq_hz = 600.0;
        assert!(e.configure(p).is_err());
        p.sidechain_hpf_freq_hz = 500.0;
        assert!(e.configure(p).is_ok());
        p.sidechain_hpf_freq_hz = 20.0;
        assert!(e.configure(p).is_ok());
    }

    #[test]
    fn silence_in_silence_out() {
        let mut e = A3aEngine::new(48000.0, TrackSpec::new(ChannelFormat::Stereo, 0));
        e.configure(valid_params()).expect("configure");
        assert!(e.initialize(48000.0));
        let input = vec![0.0_f64; 480];
        let mut output = vec![0.0_f64; 480];
        let n = e.process(&input, &mut output);
        assert_eq!(n, 480);
        assert!(output.iter().all(|&s| s == 0.0));
    }

    #[test]
    fn reduction_above_threshold() {
        let mut e = A3aEngine::new(48000.0, TrackSpec::new(ChannelFormat::Stereo, 0));
        let mut p = valid_params();
        p.peak_reduction_db = 20.0;
        e.configure(p).expect("configure");
        assert!(e.initialize(48000.0));
        let input = vec![0.5_f64; 480];
        let mut output = vec![0.0_f64; 480];
        e.process(&input, &mut output);
        assert!(e.current_reduction_db() > 0.0);
        assert!(output.iter().all(|&s| s <= 0.5));
    }

    #[test]
    fn track_spec_channels() {
        let e = A3aEngine::new(48000.0, TrackSpec::new(ChannelFormat::Stereo, 0));
        assert_eq!(e.track_spec().format.channels(), 2);
        let e6 = A3aEngine::new(48000.0, TrackSpec::new(ChannelFormat::Surround51, 0));
        assert_eq!(e6.track_spec().format.channels(), 6);
    }

    #[test]
    fn different_sample_rates_finite() {
        let mut e44 = A3aEngine::new(44100.0, TrackSpec::new(ChannelFormat::Stereo, 0));
        let mut e96 = A3aEngine::new(96000.0, TrackSpec::new(ChannelFormat::Stereo, 0));
        e44.configure(valid_params()).expect("configure");
        e96.configure(valid_params()).expect("configure");
        let input = vec![0.3_f64; 4096];
        let mut o44 = vec![0.0_f64; 4096];
        let mut o96 = vec![0.0_f64; 4096];
        e44.process(&input, &mut o44);
        e96.process(&input, &mut o96);
        assert!(o44.iter().all(|&s| s.is_finite() && (-1.0..=1.0).contains(&s)));
        assert!(o96.iter().all(|&s| s.is_finite() && (-1.0..=1.0).contains(&s)));
    }

    #[test]
    fn reset_clears_state() {
        let mut e = A3aEngine::new(48000.0, TrackSpec::new(ChannelFormat::Stereo, 0));
        e.configure(valid_params()).expect("configure");
        assert!(e.initialize(48000.0));
        e.reset();
        assert!(!e.initialized);
        assert_eq!(e.current_reduction_db(), 0.0);
    }
}
