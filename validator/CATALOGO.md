# Catalog — Validation Tests & Hosts

| Name | Function | Parameters |
|------|----------|------------|
| clap-validator-host --match-reference | Match hardware reference profiles | THD H2–H5, tolerance ±0.35 dB, attack/release |
| clap-signal-host | Signal integrity, edge cases | Crossfade bypass, dry-wet, buffer overflow |
| UnitTestRunner | Run all plugin tests | f64 only, no heap, no locks |
| clippy | Lint & warnings | 0 warning required |

## Integration
- Called from core-dsp modules during build.
- Results feed STATE.md and CI status.