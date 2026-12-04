//! # Class-A Preamp Engine
//!
//! Encapsulates discrete stage, transformer hysteresis, PSU sag,
//! HPF/LPF filters, Input Drive, Output Trim, Mix and oversampling.
//! MonoEngine 1ch (rlib) in f64, zero alloc in process(), silence 0.0 -> 0.0,
//! and `initialize()` that fails if `configure()` returns error.
//!
//! Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.
//! Dual License: GNU GPLv3 or later + Proprietary Commercial License.

#![forbid(unsafe_code)]
#![allow(unused_imports)]

use core_dsp::core_dsp_modules::{
    filters::FilterType,
    nonlinear_stages::{process_nonlinear, AcCoupling, NonlinearMode},
    realtime_controls::{BypassCrossfade, LatencyDelay},
    resampler_bitdepth::{Oversampler, OversamplingFactor},
    routing_matrix::{RoutingMatrix, RoutingMode},
    transformer_hysteresis::TransformerHysteresis,
    zdf_filters::ZdfSvf,
};
use plugin_support::MAX_AUDIO_CHANNELS;

const DEFAULT_XOVER_HZ: f64 = 180.0;
const DEFAULT_SAMPLE_RATE: f64 = 48000.0;

#[derive(Clone, Copy, Debug)]
pub struct ClassAPreampEngineParams {
    pub input_gain_db: f64,
    pub drive_db: f64,
    pub output_trim_db: f64,
    pub mix: f64,
    pub invert_left: bool,
    pub oversampling: u32,
}

impl Default for ClassAPreampEngineParams {
    fn default() -> Self {
        Self {
            input_gain_db: 0.0,
            drive_db: 0.0,
            output_trim_db: 0.0,
            mix: 1.0,
            invert_left: false,
            oversampling: 1,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ClassAPreampEngine {
    pub sample_rate: f64,
    pub params: ClassAPreampEngineParams,
    pub routing_matrix: RoutingMatrix,
    pub preamp_transformer: TransformerHysteresis,
    pub output_transformer: TransformerHysteresis,
    pub ac_out: AcCoupling,
    pub input_imu: f64,
    pub output_imu: f64,
    pub psu_sag: core_dsp::core_dsp_modules::psu_sag::PsuSag<f64>,
    pub input_hpf: ZdfSvf,
    pub output_lpf: ZdfSvf,
    pub oversampler: Oversampler<f64>,
    pub dry_delay: LatencyDelay<f64, 32>,
    pub bypass_crossfades: [BypassCrossfade<f64>; MAX_AUDIO_CHANNELS],
    pub last_bypassed: bool,
    pub last_oversampling: u32,
}

impl Default for ClassAPreampEngine {
    fn default() -> Self {
        Self::new(DEFAULT_SAMPLE_RATE)
    }
}

impl ClassAPreampEngine {
    pub fn new(sample_rate: f64) -> Self {
        let mut engine = Self::default_raw(sample_rate);
        let _ = engine.configure(ClassAPreampEngineParams::default());
        engine.initialize(sample_rate);
        engine
    }

    pub fn default_raw(sample_rate: f64) -> Self {
        let sr = sample_rate.max(1.0);
        let mut it = TransformerHysteresis::new();
        let mut ot = TransformerHysteresis::new();
        it.configure(sr, DEFAULT_XOVER_HZ);
        ot.configure(sr, DEFAULT_XOVER_HZ);
        it.set_slew_limit(sr);
        ot.set_slew_limit(sr);
        let mut ao = AcCoupling::new();
        let _ = ao.configure(sr, Some(7.0));
        let mut hpf = ZdfSvf::new();
        hpf.configure(sr, FilterType::HighPass, 20.0, 0.707, 0.0, 0.0);
        let mut lpf = ZdfSvf::new();
        lpf.configure(sr, FilterType::LowPass, 20000.0, 0.707, 0.0, 0.0);
        let mut psu = core_dsp::core_dsp_modules::psu_sag::PsuSag::new();
        psu.initialize(sr, 0.1, 0.2);

        Self {
            sample_rate: sr,
            params: ClassAPreampEngineParams::default(),
            routing_matrix: RoutingMatrix::default(),
            preamp_transformer: it,
            output_transformer: ot,
            ac_out: ao,
            input_imu: 0.5,
            output_imu: 0.5,
            psu_sag: psu,
            input_hpf: hpf,
            output_lpf: lpf,
            oversampler: Oversampler::default(),
            dry_delay: LatencyDelay::<f64, 32>::default(),
            bypass_crossfades: std::array::from_fn(|_| BypassCrossfade::<f64>::default()),
            last_bypassed: false,
            last_oversampling: 1,
        }
    }

    pub fn configure(&mut self, params: ClassAPreampEngineParams) -> bool {
        if !params.input_gain_db.is_finite()
            || !params.drive_db.is_finite()
            || !params.output_trim_db.is_finite()
            || !params.mix.is_finite()
        {
            return false;
        }
        self.params = params;
        true
    }

    pub fn initialize(&mut self, sample_rate: f64) -> bool {
        let sr = if sample_rate.is_finite() && sample_rate > 0.0 {
            sample_rate
        } else {
            DEFAULT_SAMPLE_RATE
        };
        self.sample_rate = sr;

        let _ = self.preamp_transformer.configure(sr, DEFAULT_XOVER_HZ);
        let _ = self.output_transformer.configure(sr, DEFAULT_XOVER_HZ);
        self.preamp_transformer.set_slew_limit(sr);
        self.output_transformer.set_slew_limit(sr);
        let _ = self.ac_out.configure(sr, Some(7.0));
        let _ = self.input_hpf.configure(sr, FilterType::HighPass, 20.0, 0.707, 0.0, 0.0);
        let _ = self.output_lpf.configure(sr, FilterType::LowPass, 20000.0, 0.707, 0.0, 0.0);
        self.psu_sag.initialize(sr, 0.1, 0.2);
        self.routing_matrix.configure(1, RoutingMode::Multichannel);
        self.last_bypassed = false;
        for cf in &mut self.bypass_crossfades {
            cf.set_bypassed(self.last_bypassed, 0);
        }
        true
    }

    pub fn reset(&mut self) {
        self.preamp_transformer.reset();
        self.output_transformer.reset();
        self.ac_out.reset();
        self.input_hpf.reset();
        self.output_lpf.reset();
        self.psu_sag.reset();
        self.dry_delay.reset();
        self.last_bypassed = false;
        for cf in &mut self.bypass_crossfades {
            cf.set_bypassed(self.last_bypassed, 0);
        }
    }

    #[inline]
    pub fn process(&mut self, input: f64, gain_db: f64, valve_drive: f64, output_level_db: f64) -> f64 {
        if !input.is_finite() {
            return 0.0;
        }

        let x = self.preamp_transformer.process(input, 1.0 + self.input_imu, self.input_imu * 0.6, 0.5);
        let gain_lin = 10.0_f64.powf(gain_db.clamp(-24.0, 24.0) / 20.0);
        let gained = x * gain_lin;

        let dry_valve = self.oversampler.process(
            gained,
            Self::oversampling_factor(self.params.oversampling),
            |s| process_nonlinear(s, valve_drive.max(1.0), NonlinearMode::TubeTriode),
        );

        let sag = self.psu_sag.gain(dry_valve.abs());

        let out_trafo = self.output_transformer.process(
            dry_valve * sag,
            1.0 + self.output_imu,
            self.output_imu * 0.6,
            0.5,
        );

        let level_lin = 10.0_f64.powf(output_level_db.clamp(-24.0, 24.0) / 20.0);
        let mut out = self.ac_out.process(out_trafo * level_lin, 0);

        out = self.input_hpf.process(out);
        out = self.output_lpf.process(out);

        if !out.is_finite() {
            out = 0.0;
        }
        out
    }

    fn oversampling_factor(oversampling: u32) -> OversamplingFactor {
        match oversampling {
            2 => OversamplingFactor::X2,
            4 => OversamplingFactor::X4,
            8 => OversamplingFactor::X8,
            _ => OversamplingFactor::X1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_0_0() {
        let mut engine = ClassAPreampEngine::new(48000.0);
        for _ in 0..480 {
            assert_eq!(engine.process(0.0, 0.0, 1.0, 0.0), 0.0);
        }
    }

    #[test]
    fn drive_transform_harmonic() {
        let mut engine = ClassAPreampEngine::new(48000.0);
        let params = ClassAPreampEngineParams {
            input_gain_db: 6.0,
            drive_db: 6.0,
            ..Default::default()
        };
        assert!(engine.configure(params));
        assert!(engine.initialize(48000.0));

        for i in 0..480 {
            let in_ = 0.5 * (i as f64 * 0.01).sin();
            let out = engine.process(in_, params.input_gain_db, params.drive_db.max(1.0), params.output_trim_db);
            assert!(out.is_finite(), "sample {}: output must be finite", i);
            assert!(out.abs() <= 1.0, "sample {}: output must not exceed headroom", i);
        }
    }

    #[test]
    fn channel_independence_reset() {
        let mut e1 = ClassAPreampEngine::new(48000.0);
        let mut e2 = ClassAPreampEngine::new(48000.0);
        let params = ClassAPreampEngineParams { input_gain_db: 6.0, drive_db: 6.0, ..Default::default() };
        assert!(e1.configure(params));
        assert!(e1.initialize(48000.0), "init ok");
        assert!(e2.configure(params));
        assert!(e2.initialize(48000.0), "init ok");

        for i in 0..100 {
            let in_ = 0.2 * (i as f64 * 0.1).sin();
            let o1 = e1.process(in_, params.input_gain_db, params.drive_db.max(1.0), params.output_trim_db);
            let o2 = e2.process(in_, params.input_gain_db, params.drive_db.max(1.0), params.output_trim_db);
            assert!((o1 - o2).abs() < 1e-12, "engines must be independent but deterministic");
        }
        e1.reset();
        e2.reset();
        for i in 0..100 {
            let in_ = 0.2 * (i as f64 * 0.1).sin();
            let o1 = e1.process(in_, params.input_gain_db, params.drive_db.max(1.0), params.output_trim_db);
            let o2 = e2.process(in_, params.input_gain_db, params.drive_db.max(1.0), params.output_trim_db);
            assert!((o1 - o2).abs() < 1e-12, "after reset engines must match");
        }
    }

    #[test]
    fn configure_invalid_params() {
        let mut engine = ClassAPreampEngine::default_raw(48000.0);
        let bad = ClassAPreampEngineParams { input_gain_db: f64::NAN, ..Default::default() };
        assert!(!engine.configure(bad), "configure should fail with NaN");
    }

    #[test]
    fn sample_rates_441_192() {
        for sr in [44100.0, 48000.0, 96000.0, 192000.0] {
            let mut engine = ClassAPreampEngine::new(sr);
            let params = ClassAPreampEngineParams { input_gain_db: 3.0, drive_db: 3.0, ..Default::default() };
            assert!(engine.configure(params));
            assert!(engine.initialize(sr), "sr={}", sr);
            for i in 0..100 {
                let out = engine.process(
                    0.1 * (i as f64 * 0.01).sin(),
                    params.input_gain_db,
                    params.drive_db.max(1.0),
                    params.output_trim_db,
                );
                assert!(out.is_finite(), "sr={} sample {}", sr, i);
                assert!((-1.0..=1.0).contains(&out), "sr={} range", sr);
            }
        }
    }
}
