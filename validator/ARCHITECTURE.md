# Architecture — Validation Hosts

## Modules
- **clap-validator-host**: Reference profile matching (THD H2–H5 dBc, tolerance ±0.35 dB, attack/release times). Used by `clap-validator-host --match-reference`.
- **clap-signal-host**: Signal path analysis, crossfade bypass/dry-wet, buffer out-of-bounds checks.
- **Test Runner**: Unit tests, clippy, NaN/Inf zeroing, real-time allocation scan, lock-free telemetry.
- **Git Subtrees**: dsp, gui, validator synced on origin main.

## Workflow
1. Push changes to root `main`.
2. Each modified subtree pushed separately (`git subtree push --prefix=core-dsp dsp main`, etc.).
3. On merge, run full validation suite before enabling plugins.

## Security
- No unsafe code; all math in f64.
- Zero heap allocations and zero mutex/lock/I/O inside process().
- Absolute silence: 0.0 in → 0.0 out.