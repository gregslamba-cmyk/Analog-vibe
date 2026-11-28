# Validator Subtree — clap-validator-host & clap-signal-host

## Purpose
Hosts for automated validation of plugins:
- `clap-validator-host --match-reference` (reference profiles: THD H2–H5, tolerance ±0.35 dB, attack/release times).
- `clap-signal-host` (signal integrity, crossfade bypass/dry-wet, buffer checks).
- Runs unit tests, clippy, NaN/Inf sanitization, real-time allocation scan.
- Git subtree sync for pushes.

## Role
Ensures every plugin passes electroacoustic simulation, f64 math, zero heap allocations, no lock/mutex/I/O in process(), and no registered trademarks in names/IDs/comments.

## Structure
- tools/validator-host/
- target/release/test suite
- CI integration via git subtrees (dsp, gui, validator).

## Safety
- Zero unsafe code, strict f64 internal, no heap (`Vec`, `String`, `Box`) or locks inside process().
- Silence absolute: 0.0 input → exactly 0.0 output.