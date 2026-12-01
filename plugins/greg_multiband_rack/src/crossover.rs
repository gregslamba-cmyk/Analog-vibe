use core_dsp::core_dsp_modules::{
    filters::{Biquad, FilterType},
    linear_phase_fir::LinearPhaseCrossover,
};
use nih_plug::prelude::Enum;

const FIR_TAPS: usize = 127;
const MAX_BANDS: usize = 4;

/// Number of active bands in the rack.
#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum BandCount {
    #[id = "2"]
    #[name = "2 Bands"]
    Two,
    #[id = "3"]
    #[name = "3 Bands"]
    Three,
    #[id = "4"]
    #[name = "4 Bands"]
    Four,
}

impl BandCount {
    /// Returns the active number of bands.
    pub fn count(self) -> usize {
        match self {
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
        }
    }
}

/// Selects minimum-phase LR4 or linear-phase FIR splitting.
#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrossoverMode {
    #[id = "minimum_phase"]
    #[name = "LR4 Minimum Phase"]
    MinimumPhase,
    #[id = "linear_phase"]
    #[name = "Linear Phase FIR"]
    LinearPhase,
}

impl CrossoverMode {
    /// Returns the algorithmic latency for this crossover mode, in samples.
    pub fn latency_samples(self) -> u32 {
        match self {
            Self::MinimumPhase => 0,
            Self::LinearPhase => ((FIR_TAPS - 1) / 2) as u32,
        }
    }
}

/// Prepared per-channel crossover bank. All filter history is owned by the channel.
pub(super) struct ChannelCrossover {
    lr4: Lr4Crossover,
    fir_2: LinearPhaseCrossover,
    fir_3: LinearPhaseCrossover,
    fir_4: LinearPhaseCrossover,
}

impl ChannelCrossover {
    pub(super) fn new(sample_rate: f64) -> Option<Self> {
        let splits = split_frequencies(sample_rate);
        let lr4 = Lr4Crossover::new(sample_rate, splits)?;
        Some(Self {
            lr4,
            fir_2: LinearPhaseCrossover::new_2band(sample_rate, splits[0], FIR_TAPS),
            fir_3: LinearPhaseCrossover::new_3band(sample_rate, splits[0], splits[1], FIR_TAPS),
            fir_4: LinearPhaseCrossover::new_4band(
                sample_rate,
                splits[0],
                splits[1],
                splits[2],
                FIR_TAPS,
            ),
        })
    }

    pub(super) fn reset(&mut self) {
        self.lr4.reset();
        self.fir_2.reset();
        self.fir_3.reset();
        self.fir_4.reset();
    }

    pub(super) fn process_sample(
        &mut self,
        input: f64,
        mode: CrossoverMode,
        band_count: BandCount,
        outputs: &mut [f64; MAX_BANDS],
    ) {
        outputs.fill(0.0);
        match (mode, band_count) {
            (CrossoverMode::MinimumPhase, bands) => {
                self.lr4.process_sample(input, bands.count(), outputs);
            }
            (CrossoverMode::LinearPhase, BandCount::Two) => {
                self.fir_2.process_sample(input, &mut outputs[..2]);
            }
            (CrossoverMode::LinearPhase, BandCount::Three) => {
                self.fir_3.process_sample(input, &mut outputs[..3]);
            }
            (CrossoverMode::LinearPhase, BandCount::Four) => {
                self.fir_4.process_sample(input, outputs);
            }
        }
    }
}

struct Lr4Crossover {
    low: [[Biquad<f64>; 2]; 3],
    high: [[Biquad<f64>; 2]; 3],
    compensation: [[AllpassLr4; 3]; 3],
}

impl Lr4Crossover {
    fn new(sample_rate: f64, splits: [f64; 3]) -> Option<Self> {
        let mut crossover = Self {
            low: [[Biquad::default(); 2]; 3],
            high: [[Biquad::default(); 2]; 3],
            compensation: std::array::from_fn(|_| std::array::from_fn(|_| AllpassLr4::default())),
        };
        for (split, frequency) in splits.into_iter().enumerate() {
            for stage in 0..2 {
                if !crossover.low[split][stage].configure(
                    sample_rate,
                    FilterType::LowPass,
                    frequency,
                    std::f64::consts::FRAC_1_SQRT_2,
                    0.0,
                ) || !crossover.high[split][stage].configure(
                    sample_rate,
                    FilterType::HighPass,
                    frequency,
                    std::f64::consts::FRAC_1_SQRT_2,
                    0.0,
                ) {
                    return None;
                }
            }
        }
        for (band, row) in crossover.compensation.iter_mut().enumerate() {
            for (allpass, frequency) in row.iter_mut().zip(splits).skip(band + 1) {
                if !allpass.configure(sample_rate, frequency) {
                    return None;
                }
            }
        }
        Some(crossover)
    }

    fn reset(&mut self) {
        for split in 0..3 {
            for stage in 0..2 {
                self.low[split][stage].reset();
                self.high[split][stage].reset();
            }
        }
        for band in &mut self.compensation {
            for allpass in band {
                allpass.reset();
            }
        }
    }

    fn process_sample(&mut self, input: f64, bands: usize, outputs: &mut [f64; MAX_BANDS]) {
        let mut remainder = if input.is_finite() { input } else { 0.0 };
        let split_count = bands.saturating_sub(1).min(3);
        for (split, output) in outputs.iter_mut().enumerate().take(split_count) {
            let mut low = remainder;
            let mut high = remainder;
            for stage in 0..2 {
                low = self.low[split][stage].process(low);
                high = self.high[split][stage].process(high);
            }
            *output = low;
            remainder = high;
        }
        for (band, (output, compensation)) in outputs
            .iter_mut()
            .zip(self.compensation.iter_mut())
            .enumerate()
            .take(split_count)
        {
            for allpass in compensation.iter_mut().take(split_count).skip(band + 1) {
                *output = allpass.process(*output);
            }
        }
        outputs[bands.saturating_sub(1).min(MAX_BANDS - 1)] = if remainder.is_finite() {
            remainder
        } else {
            0.0
        };
    }
}

#[derive(Default)]
struct AllpassLr4 {
    low: [Biquad<f64>; 2],
    high: [Biquad<f64>; 2],
    active: bool,
}

impl AllpassLr4 {
    fn configure(&mut self, sample_rate: f64, frequency: f64) -> bool {
        for stage in 0..2 {
            if !self.low[stage].configure(
                sample_rate,
                FilterType::LowPass,
                frequency,
                std::f64::consts::FRAC_1_SQRT_2,
                0.0,
            ) || !self.high[stage].configure(
                sample_rate,
                FilterType::HighPass,
                frequency,
                std::f64::consts::FRAC_1_SQRT_2,
                0.0,
            ) {
                return false;
            }
        }
        self.active = true;
        true
    }

    fn reset(&mut self) {
        for filter in &mut self.low {
            filter.reset();
        }
        for filter in &mut self.high {
            filter.reset();
        }
    }

    fn process(&mut self, input: f64) -> f64 {
        if !self.active {
            return input;
        }
        let mut low = input;
        let mut high = input;
        for stage in 0..2 {
            low = self.low[stage].process(low);
            high = self.high[stage].process(high);
        }
        let output = low + high;
        if output.is_finite() { output } else { 0.0 }
    }
}

fn split_frequencies(sample_rate: f64) -> [f64; 3] {
    let nyquist = sample_rate * 0.5;
    let low = 150.0_f64.min(nyquist * 0.1).max(10.0);
    let mid = 1_500.0_f64.min(nyquist * 0.4).max(low * 1.5);
    let high = 6_000.0_f64.min(nyquist * 0.8).max(mid * 1.5);
    [low, mid.min(nyquist * 0.8), high.min(nyquist * 0.9)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fir_bands_reconstruct_the_declared_delayed_impulse() {
        let mut crossover = ChannelCrossover::new(48_000.0).expect("valid sample rate");
        let latency = CrossoverMode::LinearPhase.latency_samples() as usize;
        for bands in [BandCount::Two, BandCount::Three, BandCount::Four] {
            crossover.reset();
            for sample_index in 0..FIR_TAPS {
                let input = if sample_index == 0 { 1.0 } else { 0.0 };
                let mut split = [0.0; MAX_BANDS];
                crossover.process_sample(input, CrossoverMode::LinearPhase, bands, &mut split);
                let sum: f64 = split[..bands.count()].iter().sum();
                let expected = if sample_index == latency { 1.0 } else { 0.0 };
                assert!((sum - expected).abs() < 1.0e-10);
            }
        }
    }

    #[test]
    fn lr4_recombination_has_flat_steady_state_magnitude() {
        const SAMPLE_RATE: f64 = 48_000.0;
        const WARMUP_SAMPLES: usize = 24_000;
        const MEASURE_SAMPLES: usize = 48_000;
        for frequency in [
            30.0, 75.0, 150.0, 300.0, 750.0, 1_500.0, 3_000.0, 6_000.0, 12_000.0, 18_000.0,
        ] {
            for band_count in [BandCount::Two, BandCount::Three, BandCount::Four] {
                let mut crossover = ChannelCrossover::new(SAMPLE_RATE).expect("valid sample rate");
                let mut input_sine = 0.0;
                let mut input_cosine = 0.0;
                let mut output_sine = 0.0;
                let mut output_cosine = 0.0;
                for sample_index in 0..(WARMUP_SAMPLES + MEASURE_SAMPLES) {
                    let phase =
                        std::f64::consts::TAU * frequency * sample_index as f64 / SAMPLE_RATE;
                    let input = phase.sin();
                    let mut split = [0.0; MAX_BANDS];
                    crossover.process_sample(
                        input,
                        CrossoverMode::MinimumPhase,
                        band_count,
                        &mut split,
                    );
                    let output: f64 = split[..band_count.count()].iter().sum();
                    if sample_index >= WARMUP_SAMPLES {
                        input_sine += input * phase.sin();
                        input_cosine += input * phase.cos();
                        output_sine += output * phase.sin();
                        output_cosine += output * phase.cos();
                    }
                }
                let input_magnitude = input_sine.hypot(input_cosine);
                let output_magnitude = output_sine.hypot(output_cosine);
                let ratio = output_magnitude / input_magnitude;
                assert!(
                    (ratio - 1.0).abs() < 1.0e-5,
                    "{band_count:?} magnitude ratio at {frequency} Hz was {ratio}"
                );
            }
        }
    }
}
