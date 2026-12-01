use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU64, Ordering},
};

pub(super) struct SidechainBuffer {
    samples: Vec<AtomicU64>,
    enabled: AtomicBool,
}

impl SidechainBuffer {
    pub(super) fn new(max_block_size: usize) -> Arc<Self> {
        Arc::new(Self {
            samples: (0..max_block_size.max(1))
                .map(|_| AtomicU64::new(f64::NAN.to_bits()))
                .collect(),
            enabled: AtomicBool::new(false),
        })
    }

    pub(super) fn write_block(&self, input: Option<&[f64]>, num_samples: usize) {
        let Some(input) = input else {
            self.enabled.store(false, Ordering::Relaxed);
            return;
        };
        for (index, slot) in self.samples.iter().take(num_samples).enumerate() {
            let sample = input.get(index).copied().unwrap_or(f64::NAN);
            slot.store(sample.to_bits(), Ordering::Relaxed);
        }
        self.enabled.store(true, Ordering::Relaxed);
    }

    pub(super) fn sample(&self, index: usize) -> Option<f64> {
        if !self.enabled.load(Ordering::Relaxed) {
            return None;
        }
        self.samples
            .get(index)
            .map(|sample| f64::from_bits(sample.load(Ordering::Relaxed)))
    }

    pub(super) fn disable(&self) {
        self.enabled.store(false, Ordering::Relaxed);
    }
}
