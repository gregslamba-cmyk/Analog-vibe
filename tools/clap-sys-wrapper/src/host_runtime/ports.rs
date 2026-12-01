use crate::ffi::clap_audio_buffer;

pub(crate) struct PortBuffer {
    channels32: Vec<Vec<f32>>,
    pointers32: Vec<*mut f32>,
    channels64: Vec<Vec<f64>>,
    pointers64: Vec<*mut f64>,
    pub(crate) buffer: clap_audio_buffer,
}

impl PortBuffer {
    pub(crate) fn new(channels: usize, block_size: usize, use_f64: bool) -> Self {
        let mut channels32 = if use_f64 {
            Vec::new()
        } else {
            (0..channels).map(|_| vec![0.0; block_size]).collect()
        };
        let mut channels64 = if use_f64 {
            (0..channels).map(|_| vec![0.0; block_size]).collect()
        } else {
            Vec::new()
        };
        let pointers32 = channels32.iter_mut().map(Vec::as_mut_ptr).collect();
        let pointers64 = channels64.iter_mut().map(Vec::as_mut_ptr).collect();
        let mut port = Self {
            channels32,
            pointers32,
            channels64,
            pointers64,
            buffer: unsafe { std::mem::zeroed() },
        };
        port.update_buffer();
        port
    }

    fn update_buffer(&mut self) {
        let use_f64 = !self.channels64.is_empty();
        self.buffer = clap_audio_buffer {
            data32: if use_f64 {
                std::ptr::null_mut()
            } else {
                self.pointers32.as_mut_ptr()
            },
            data64: if use_f64 {
                self.pointers64.as_mut_ptr()
            } else {
                std::ptr::null_mut()
            },
            channel_count: self.channels32.len().max(self.channels64.len()) as u32,
            latency: 0,
            constant_mask: 0,
        };
    }

    pub(crate) fn clear(&mut self, frames: usize) {
        if self.channels64.is_empty() {
            for channel in &mut self.channels32 {
                channel[..frames].fill(0.0);
            }
        } else {
            for channel in &mut self.channels64 {
                channel[..frames].fill(0.0);
            }
        }
    }

    pub(crate) fn copy_input(&mut self, channel_index: usize, input: &[f64], frames: usize) {
        if self.channels64.is_empty() {
            if let Some(channel) = self.channels32.get_mut(channel_index) {
                for (destination, source) in channel[..frames].iter_mut().zip(&input[..frames]) {
                    *destination = if source.is_finite() {
                        *source as f32
                    } else {
                        0.0
                    };
                }
            }
        } else if let Some(channel) = self.channels64.get_mut(channel_index) {
            for (destination, source) in channel[..frames].iter_mut().zip(&input[..frames]) {
                *destination = if source.is_finite() { *source } else { 0.0 };
            }
        }
    }

    pub(crate) fn copy_output(&self, channel_index: usize, output: &mut [f64], frames: usize) {
        if self.channels64.is_empty() {
            if let Some(channel) = self.channels32.get(channel_index) {
                for (destination, source) in output[..frames].iter_mut().zip(&channel[..frames]) {
                    *destination = f64::from(*source);
                }
            }
        } else if let Some(channel) = self.channels64.get(channel_index) {
            output[..frames].copy_from_slice(&channel[..frames]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f32_bridge_sanitizes_input_and_copies_processed_output() {
        let mut port = PortBuffer::new(1, 3, false);
        port.copy_input(0, &[0.25, f64::NAN, -0.5], 3);
        assert_eq!(port.channels32[0], [0.25_f32, 0.0, -0.5]);

        let mut output = [0.0_f64; 3];
        port.copy_output(0, &mut output, 3);
        assert_eq!(output, [0.25, 0.0, -0.5]);
    }

    #[test]
    fn f64_bridge_retains_double_precision() {
        let mut port = PortBuffer::new(1, 1, true);
        let input = [0.1_f64];
        port.copy_input(0, &input, 1);
        let mut output = [0.0_f64; 1];
        port.copy_output(0, &mut output, 1);
        assert_eq!(output[0], input[0]);
    }
}
