# Digital-Vibe Suite — Digital Audio Plugins

Digital counterpart for digital processing: EQ, compressors, delay networks, reverbs, mastering.
Implemented in Rust DSP modules within core-dsp, exposed via digital-vibes plugins.
Focus: phase-locked harmonizer, bitcrushers, anti-resonances, multi-motor delay.

## Key Concepts
- Chirurgico digitale, creativo, mastering.
- Anti-risonanze, delay multi-motore, harmonizer phase-locked.
- Modulazioni, bitcrusher, risonatori.
- Restauro audio, de-intersample clipper, loudness ITU-R BS.1770-4.

## Tech
- Rust f64, #![forbid(unsafe_code)]
- Zero allocations in process(), lock-free telemetry.
- Silence absolute: 0.0 input → exactly 0.0 output.