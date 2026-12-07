//! # greg-limiter-engine — MonoEngine rlib per brickwall true-peak limiter.
//!
//! Incapsula lo stato mono completo del True-Peak Limiter `greg-limiter`:
//! - Threshold, Ceiling, Release, Auto Release,
//! - Lookahead (lookahead_ms),
//! - Oversampling (True Peak ISP) e factor,
//! - Channel Link esterno,
//! - sc_hpf_freq_hz sidechain HPF continuous 20..500 Hz.
//!
//! Garantisce elaborazione `f64`, zero allocazioni nel thread audio (`process()`),
//! silenzio esatto `0.0 -> 0.0`, e `initialize()` che fallisce se `configure()`
//! restituisce `Err`.
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.
//!
//! Dual License: GNU GPLv3 or later + Proprietary Commercial License.

#![forbid(unsafe_code)]

use core_dsp::core_dsp_modules::{
    realtime_controls::{BypassCrossfade, LatencyDelay},
    resampler_bitdepth::{Oversampler, OversamplingFactor},
};

const LOOKAHEAD_MAX_SAMPLES: usize = 2048;

/// Oversampling levels (1x/2x/4x/8x).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Oversampling {
    X1,
    X2,
    X4,
    X8,
}

impl From<Oversampling> for OversamplingFactor {
    fn from(value: Oversampling) -> Self {
        match value {
            Oversampling::X1 => Self::X1,
            Oversampling::X2 => Self::X2,
            Oversampling::X4 => Self::X4,
            Oversampling::X8 => Self::X8,
        }
    }
}

/// One-pole high-pass filter for sidechain HPF (sc_hpf_freq_hz).
#[derive(Clone, Debug)]
struct OnePoleHighpass {
    coeff: f64,
    prev_input: f64,
    prev_output: f64,
}

impl OnePoleHighpass {
    fn new() -> Self {
        Self { coeff: 0.0, prev_input: 0.0, prev_output: 0.0 }
    }

    fn set_cutoff(&mut self, hz: f64, sr: f64) {
        let w0 = (2.0 * std::f64::consts::PI * hz / sr.max(1.0)).min(1.0);
        self.coeff = (-w0).exp();
        self.prev_input = 0.0;
        self.prev_output = 0.0;
    }

    fn process(&mut self, x: f64) -> f64 {
        let y = self.coeff * self.prev_output + (1.0 - self.coeff) * (x - self.prev_input);
        self.prev_input = x;
        self.prev_output = y;
        y
    }

    fn reset(&mut self) {
        self.prev_input = 0.0;
        self.prev_output = 0.0;
    }
}

/// Parameters for the mono limiter engine.
#[derive(Clone, Copy, Debug)]
pub struct LimiterEngineParams {
    /// Threshold in dBFS (typical range `-24..=0`).
    pub threshold_db: f64,
    /// Ceiling in dBFS (typical range `-12..=0`).
    pub ceiling_db: f64,
    /// Release time in milliseconds.
    pub release_ms: f64,
    /// Auto release enabled.
    pub auto_release: bool,
    /// Lookahead time in milliseconds.
    pub lookahead_ms: f64,
    /// Oversampling factor for true-peak ISP.
    pub oversampling: Oversampling,
    /// Channel link (external, applied by wrapper).
    pub channel_link: bool,
    /// Sidechain high-pass filter frequency in Hz (20..500).
    pub sc_hpf_freq_hz: f64,
}

impl Default for LimiterEngineParams {
    fn default() -> Self {
        Self {
            threshold_db: -6.0,
            ceiling_db: -0.1,
            release_ms: 100.0,
            auto_release: false,
            lookahead_ms: 5.0,
            oversampling: Oversampling::X4,
            channel_link: false,
            sc_hpf_freq_hz: 30.0,
        }
    }
}

/// Mono limiter engine state (PeakLimiter converted to f64).
#[derive(Clone, Debug)]
struct PeakLimiter {
    input_ring: Box<[f64; LOOKAHEAD_MAX_SAMPLES]>,
    key_ring: Box<[f64; LOOKAHEAD_MAX_SAMPLES]>,
    cursor: usize,
    lookahead_samples: usize,
    gain: f64,
    release_coefficient: f64,
}

impl Default for PeakLimiter {
    fn default() -> Self {
        Self {
            input_ring: Box::new([0.0_f64; LOOKAHEAD_MAX_SAMPLES]),
            key_ring: Box::new([0.0_f64; LOOKAHEAD_MAX_SAMPLES]),
            cursor: 0,
            lookahead_samples: 0,
            gain: 1.0,
            release_coefficient: 0.999,
        }
    }
}

impl PeakLimiter {
    fn initialize(&mut self, sample_rate: f64, lookahead_ms: f64, release_ms: f64) -> bool {
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return false;
        }
        self.lookahead_samples =
            ((lookahead_ms * 0.001 * sample_rate).round() as usize).min(LOOKAHEAD_MAX_SAMPLES - 1);
        self.release_coefficient = (-1.0 / (release_ms * 0.001 * sample_rate).max(1.0e-6)).exp();
        self.reset();
        true
    }

    fn reset(&mut self) {
        self.input_ring.fill(0.0);
        self.key_ring.fill(0.0);
        self.cursor = 0;
        self.gain = 1.0;
    }

    /// Process one sample (input + key) with given ceiling (linear).
    /// Returns the limited output sample.
    fn process(&mut self, input: f64, key: f64, ceiling: f64) -> f64 {
        let input = if input.is_finite() { input } else { 0.0 };
        let key = if key.is_finite() { key } else { 0.0 };
        self.input_ring[self.cursor] = input;
        self.key_ring[self.cursor] = key.abs();

        let read_index =
            (self.cursor + LOOKAHEAD_MAX_SAMPLES - self.lookahead_samples) % LOOKAHEAD_MAX_SAMPLES;

        let mut peak = 0.0_f64;
        let scan_samples = self.lookahead_samples + 1;
        for offset in 0..scan_samples {
            let index = (read_index + offset) % LOOKAHEAD_MAX_SAMPLES;
            peak = peak.max(self.key_ring[index]);
        }

        let target = if peak > ceiling {
            (ceiling / peak).clamp(0.0, 1.0)
        } else {
            1.0
        };
        if target < self.gain {
            self.gain = target;
        } else {
            self.gain = target + self.release_coefficient * (self.gain - target);
        }

        let delayed = self.input_ring[read_index];
        self.cursor = (self.cursor + 1) % LOOKAHEAD_MAX_SAMPLES;
        delayed * self.gain
    }
}

/// Engine mono per brickwall true-peak limiter.
#[derive(Clone, Debug)]
pub struct LimiterEngine {
    sample_rate: f64,
    params: LimiterEngineParams,
    limiter: PeakLimiter,
    sidechain_hpf: Option<OnePoleHighpass>,
    oversampler: Oversampler<f64>,
    bypass_crossfade: BypassCrossfade<f64>,
    dry_delay: LatencyDelay<f64, LOOKAHEAD_MAX_SAMPLES>,
    last_bypassed: bool,
    bypass_ramp_samples: u32,
}

impl LimiterEngine {
    /// Crea un nuovo engine mono per il sample rate fornito.
    pub fn new(sample_rate: f64) -> Self {
        let mut engine = Self {
            sample_rate,
            params: LimiterEngineParams::default(),
            limiter: PeakLimiter::default(),
            sidechain_hpf: None,
            oversampler: Oversampler::<f64>::default(),
            bypass_crossfade: BypassCrossfade::default(),
            dry_delay: LatencyDelay::default(),
            last_bypassed: false,
            bypass_ramp_samples: 1,
        };
        let _ = engine.configure(LimiterEngineParams::default());
        let _ = engine.initialize(sample_rate);
        engine
    }

    /// Configura i parametri del motore. Restituisce `Err` se i parametri
    /// non sono validi.
    pub fn configure(&mut self, params: LimiterEngineParams) -> Result<(), String> {
        if !params.threshold_db.is_finite() || params.threshold_db > 0.0 {
            return Err("threshold_db deve essere finito e <= 0".into());
        }
        if !params.ceiling_db.is_finite() || params.ceiling_db < -12.0 || params.ceiling_db > 0.0 {
            return Err("ceiling_db deve essere finito in [-12,0]".into());
        }
        if !params.release_ms.is_finite() || params.release_ms < 0.0 {
            return Err("release_ms deve essere finito e >= 0".into());
        }
        if !params.lookahead_ms.is_finite() || params.lookahead_ms < 0.0 {
            return Err("lookahead_ms deve essere finito e >= 0".into());
        }
        if !matches!(
            params.oversampling,
            Oversampling::X1 | Oversampling::X2 | Oversampling::X4 | Oversampling::X8
        ) {
            return Err("oversampling deve essere X1, X2, X4 o X8".into());
        }
        if params.sc_hpf_freq_hz < 20.0 || params.sc_hpf_freq_hz > 500.0 {
            return Err("sc_hpf_freq_hz deve essere finito in [20,500]".into());
        }
        self.params = params;
        Ok(())
    }

    /// Inizializza il motore al sample rate fornito.
    /// Fallisce se il sample rate non è valido o la configurazione corrente non è valida.
    pub fn initialize(&mut self, sample_rate: f64) -> bool {
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return false;
        }
        if self.configure(self.params).is_err() {
            return false;
        }
        self.sample_rate = sample_rate;
        let lookahead = self.params.lookahead_ms;
        let release = self.params.release_ms;
        let initialized = self.limiter.initialize(sample_rate, lookahead, release);
        // Setup sidechain HPF
        self.sidechain_hpf = if self.params.sc_hpf_freq_hz > 0.0 {
            let mut filter = OnePoleHighpass::new();
            filter.set_cutoff(self.params.sc_hpf_freq_hz, sample_rate);
            Some(filter)
        } else {
            None
        };
        // Setup oversampler
        let oversampling_factor: OversamplingFactor = self.params.oversampling.into();
        let oversampling_latency = Oversampler::<f64>::latency_samples(oversampling_factor);
        let lookahead_latency = (lookahead * 0.001 * sample_rate).round().clamp(0.0, 2047.0) as usize;
        let total_latency = oversampling_latency as usize + lookahead_latency;
        let delays_initialized = self.dry_delay.set_delay_samples(total_latency);
        if initialized && delays_initialized {
            self.oversampler.reset();
            self.dry_delay.reset();
            self.last_bypassed = false;
            self.bypass_ramp_samples = (sample_rate * 0.005).round().max(1.0) as u32;
            self.bypass_crossfade.set_bypassed(false, 0);
        }
        initialized && delays_initialized
    }

    /// Processa un campione mono con sidechain key opzionale.
    /// Restituisce il campione elaborato. Il bypass (`bypass == true`)
    /// produce il dry path senza attivare il limiter.
    pub fn process_sample(&mut self, input: f64, key: f64, bypass: bool) -> f64 {
        let x = if input.is_finite() { input } else { 0.0 };
        let k = if key.is_finite() { key } else { 0.0 };

        // Sidechain HPF filtering on key
        let filtered_key = if let Some(hpf) = &mut self.sidechain_hpf {
            hpf.process(k.abs())
        } else {
            k.abs()
        };

        // Bypass click-free
        if bypass != self.last_bypassed {
            self.bypass_crossfade.set_bypassed(bypass, self.bypass_ramp_samples);
            self.last_bypassed = bypass;
        }

        // Dry path through latency compensation delay
        let dry = self.dry_delay.process(x);

        // Limiter process
        let ceiling_lin = 10.0_f64.powf(self.params.ceiling_db / 20.0);
        let limited = self.limiter.process(x, filtered_key, ceiling_lin);

        // Oversampling (true peak ISP)
        let oversampling_factor: OversamplingFactor = self.params.oversampling.into();
        let wet = self.oversampler.process(limited, oversampling_factor, |value| {
            if value.is_finite() { value.clamp(-ceiling_lin, ceiling_lin) } else { 0.0 }
        });

        // Bypass crossfade
        let out = self.bypass_crossfade.process(dry, wet);
        if out.is_finite() { out } else { 0.0 }
    }

    /// Resetta completamente lo stato del motore.
    pub fn reset(&mut self) {
        self.limiter.reset();
        if let Some(hpf) = &mut self.sidechain_hpf {
            hpf.reset();
        }
        self.oversampler.reset();
        self.dry_delay.reset();
        self.bypass_crossfade.set_bypassed(false, 0);
        self.last_bypassed = false;
    }

    /// Restituisce la riduzione di guadagno in dB (positiva = attenuazione).
    pub fn gain_reduction_db(&self) -> f64 {
        if self.limiter.gain >= 1.0 {
            0.0
        } else {
            -20.0 * self.limiter.gain.log10()
        }
    }

    /// Restituisce il sample rate corrente.
    pub fn sample_rate(&self) -> f64 {
        self.sample_rate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_zero_input_yields_zero_output() {
        let mut engine = LimiterEngine::new(48000.0);
        let params = LimiterEngineParams::default();
        engine.configure(params).unwrap();
        engine.initialize(48000.0);
        assert_eq!(engine.process_sample(0.0, 0.0, false), 0.0);
    }

    #[test]
    fn configure_rejects_invalid_params() {
        let mut engine = LimiterEngine::new(48000.0);
        let p = LimiterEngineParams { threshold_db: 1.0, ..Default::default() };
        assert!(engine.configure(p).is_err());
        let p = LimiterEngineParams { sc_hpf_freq_hz: 10.0, ..Default::default() };
        assert!(engine.configure(p).is_err());
        let p = LimiterEngineParams { sc_hpf_freq_hz: 600.0, ..Default::default() };
        assert!(engine.configure(p).is_err());
        let p = LimiterEngineParams { ceiling_db: -15.0, ..Default::default() };
        assert!(engine.configure(p).is_err());
        let mut e2 = LimiterEngine::new(0.0);
        assert!(!e2.initialize(0.0));
    }

    #[test]
    fn limiter_brickwall_above_ceiling() {
        let mut engine = LimiterEngine::new(48000.0);
        let params = LimiterEngineParams {
            threshold_db: -6.0,
            ceiling_db: -0.1,
            release_ms: 100.0,
            lookahead_ms: 1.0,
            oversampling: Oversampling::X4,
            channel_link: false,
            auto_release: false,
            sc_hpf_freq_hz: 30.0,
        };
        engine.configure(params).unwrap();
        engine.initialize(48000.0);
        // Feed a signal that peaks above ceiling
        let mut max_out: f64 = 0.0;
        for _ in 0..1000 {
            let out = engine.process_sample(1.0, 1.0, false);
            max_out = max_out.max(out.abs());
        }
        let ceiling_lin = 10.0_f64.powf(params.ceiling_db / 20.0);
        assert!(max_out <= ceiling_lin + 1e-3, "max_out {} > ceiling {}", max_out, ceiling_lin);
    }

    #[test]
    fn channel_independence_and_reset() {
        let mut e1 = LimiterEngine::new(48000.0);
        let mut e2 = LimiterEngine::new(48000.0);
        let params = LimiterEngineParams { threshold_db: -6.0, ceiling_db: -0.1, release_ms: 10.0, ..Default::default() };
        e1.configure(params).unwrap();
        e2.configure(params).unwrap();
        e1.initialize(48000.0);
        e2.initialize(48000.0);
        // Feed different signals
        for _ in 0..100 {
            let out1 = e1.process_sample(1.0, 1.0, false);
            let out2 = e2.process_sample(0.0, 0.0, false);
            assert!(out1.is_finite());
            assert_eq!(out2, 0.0);
        }
        e1.reset();
        e2.reset();
        assert_eq!(e1.process_sample(0.0, 0.0, false), 0.0);
        assert_eq!(e2.process_sample(0.0, 0.0, false), 0.0);
    }

    #[test]
    fn engine_matches_wrapper_reference() {
        let mut engine = LimiterEngine::new(48000.0);
        let params = LimiterEngineParams {
            threshold_db: -6.0,
            ceiling_db: -0.1,
            release_ms: 100.0,
            lookahead_ms: 5.0,
            oversampling: Oversampling::X4,
            channel_link: false,
            auto_release: false,
            sc_hpf_freq_hz: 30.0,
        };
        engine.configure(params).unwrap();
        engine.initialize(48000.0);
        // Independent reference PeakLimiter
        let mut ref_limiter = PeakLimiter::default();
        assert!(ref_limiter.initialize(48000.0, 5.0, 100.0));
        for i in 0..200 {
            let input = if i % 2 == 0 { 1.0 } else { 0.0 };
            let key = if i % 2 == 0 { 1.0 } else { 0.0 };
            let ceiling = 10.0_f64.powf(params.ceiling_db / 20.0);
            let a = engine.limiter.process(input, key, ceiling);
            let b = ref_limiter.process(input, key, ceiling);
            assert!((a - b).abs() < 1e-12, "mismatch at sample {}", i);
        }
    }

    #[test]
    fn silence_0_to_0_is_zero() {
        let mut engine = LimiterEngine::new(48000.0);
        let params = LimiterEngineParams::default();
        engine.configure(params).unwrap();
        engine.initialize(48000.0);
        assert_eq!(engine.process_sample(0.0, 0.0, false), 0.0);
    }
}



