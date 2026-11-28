# Architecture — Digital Plugins

## Modules
- `oversampler.rs` — 2x/4x/8x linear phase oversampling for aliasing removal.
- `fdn_reverb.rs` — 8/16 line Feedback Delay Network with orthogonal Hadamard matrix.
- `psychoacoustics.rs` — Fletcher-Munson curves, masking.
- `resampler_bitdepth.rs` — dither TPDF/noise shaping.
- `dsp_graph.rs` — zero-allocation modular routing engine.
- `reference_profiles.rs` — hardware targets (THD H2–H5 dBc, tolerance ±0.35 dB).

## Structure
- `core-dsp/src/core_dsp_modules/` — shared DSP algorithms.
- `digital-vibes/` — plugin wrappers and suite-specific features.

## Safety
- Rust `f64`, `#![forbid(unsafe_code)]`.
- Zero allocations, zero locks/mutex/I/O inside process().
- Absolute silence: 0.0 in → 0.0 out.