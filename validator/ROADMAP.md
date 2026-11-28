# Roadmap — Validation Tools

## v1.0 (current)
- Initial hosts, basic test suite, ITU-R BS.1770-4 metering.
- Psychoacoustics curves, psychoacoustic module.

## v1.1
- GPU offloading daemon (`gpu-dsp-daemon`).
- Live-stage host (`live-stage-host`).
- Signal path analysis (`clap-signal-host` edge cases).

## v2.0
- Full reference profile matching (`clap-validator-host --match-reference`).
- Automated audit of DSP modules (allocations, NaN/Inf, phase stability).
- Real-time safety scans before each push.