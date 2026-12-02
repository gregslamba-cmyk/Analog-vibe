# MonoEngine Specifications — Dedicated Sections

## Overview
Each audio effect must implement a pure **MonoEngine** (`rlib`) in Rust:
- `#![forbid(unsafe_code)]`
- Internal math entirely in **`f64`**
- **Zero heap allocations** in `process()` (no `Vec::push`, `Box::new`, `String`, `format!`)
- **Absolute silence guarantee**: input `0.0` → output exactly `0.0` (no default noise/hiss)
- Sanitize any `NaN`/`Inf` → `0.0` before output

### Core Requirements
| Requirement | Detail |
|---|---|
| Precision | `f64` throughout |
| Allocations | Zero heap in `process()` |
| Locking | None inside `process()` |
| Silence | `0.0` in → `0.0` out |
| Trademarks | No registered trademarks in names/IDs/comments |

---

## Effect Categories Requiring Dedicated MonoEngine Spec

Based on analysis of `ARCHITECTURE.md` and core modules `core-dsp/src/core_dsp_modules/`, the following effect categories **lack a dedicated MonoEngine specification section** and therefore need one added:

### 1. Delay Engine
- **Module:** `delay_lines.rs`
- **Plugins:** `greg_delay_studio`, `greg_pingpong`, tap-delay consoles
- **Why needed:** Delay is a fundamental real-time effect requiring precise phase/frequency control across multiple channels; currently no standalone MonoEngine rlib.

### 2. Reverb Engine
- **Module:** `fdn_reverb.rs`
- **Plugins:** `greg_space`, room simulation (hall, church, cabinet), verb plugins
- **Why needed:** FDN feedback network requires orthogonal matrix handling; needs its own MonoEngine contract.

### 3. Nonlinear / Saturation Engine
- **Modules:** `nonlinear_stages.rs`, `zdf_filters.rs`, `transformer_hysteresis.rs`
- **Plugins:** `greg-a3a`, `greg-child`, `greg-bus-comp`, tube saturation, solid-state distortion
- **Why needed:** Asymmetric valve hysteresis & solid-state stages need independent MonoEngine behavior.

### 4. Linear Phase EQ Engine
- **Modules:** `biquad_zdf.rs`, `filters.rs`
- **Plugins:** `greg-eqp1a`, `greg-surgical-eq`, `greg-lin_eq`, parametric surgical EQ
- **Why needed:** Parametric EQ with high-Q curves requires linear-phase preservation; separate MonoEngine ensures stability.

### 5. Dynamics Engine (Compressor/Limiter/Gate Variants)
- **Module:** `dynamics.rs`
- **Plugins:** `greg-76`, `greg-a2a`, `greg-2500`, gate, limiter variants
- **Why needed:** Multiple compression/release modes (soft/hard knee, sidechain, lookahead) need distinct MonoEngine implementations.

---

## Exact List of Required MonoEngine Specifications

| # | Effect Category | Source Module | Target Plugin(s) | Status |
|---|---|---|---|---|
| 1 | Delay | `delay_lines.rs` | `greg_delay_studio`, `greg_pingpong` | ❌ BLOCCATO |
| 2 | Reverb | `fdn_reverb.rs` | `greg_space`, room sims | ❌ BLOCCATO |
| 3 | Nonlinear / Saturation | `nonlinear_stages.rs`, `zdf_filters.rs` | `greg-a3a`, `greg-child`, `greg-bus-comp` | ❌ BLOCCATO |
| 4 | Linear Phase EQ | `biquad_zdf.rs`, `filters.rs` | `greg-eqp1a`, `greg-surgical-eq` | ⚪ BIANCO |
| 5 | Dynamics | `dynamics.rs` | `greg-76`, `greg-a2a`, `greg-160` | ⚪ BIANCO |

---

## Proposed Structure of a MonoEngine Spec Document (per effect)

Create a new file per effect, e.g., `MonoEngine_Delay.rs` inside `core-dsp/src/core_dsp_modules/` or as part of the main `core_dsp_mod.rs`. Content template:

```markdown
# MonoEngine: <Effect Name>

## 1. Guarantees
- f64 internal processing
- #![forbid(unsafe_code)]
- Zero heap allocations in `process()`
- Absolute silence: 0.0 → 0.0
- NaN/Inf → 0.0

## 2. General Contract
- Engine type: Pure MonoEngine rlib (1 ch)
- Scalability: 1..=8 ch via routing matrix
- Channel layout: `[TapeEngine<f64>; MAX_AUDIO_CHANNELS]`

## 3. MAIN Parameters (Hardware Essential)
- Input gain, Output gain, Mix dry/wet, Mode (Pass/Through/Feedback), Sync type (A/B/C)

## 4. ADVANCED Parameters
- Sidechain HPF, Filter options (HPF/LPF/Q/Type), Ping-pong, Modulation depth
- Channel sync, Auto-mix, Oversampling 1x..8x

## 5. Initialization Protocol
- `configure()` then `initialize()` per channel
- Return Err on failure

## 6. Tests (regression)
- Round-trip encode→decode transparent within tolerance
- Silence 0.0→0.0
- Clippy 0 warnings
- clap-signal-host PASS

## 7. Channels
- `num_channels: u32` from audio layout
```

---

## Integration Notes
- Existing engines (Tape, FET Comp, 73-Gain, 73-EQ, 73-Comp) serve as **partial** replacements; new MonoEngine specs define complete contracts.
- Wrappers (`greg_...`) migrate to use these new engines.
- All tests run via `cargo test --offline -p <crate> -p <plugin>`; clippy must show 0 warnings.
- Every plugin MUST expose `MAIN` (hardware controls) + `ADVANCED` (Channel Setup, Sidechain, Mix Dry/Wet, Oversampling).

---

## Files to Create
- `core-dsp/src/core_dsp_modules/MonoEngine_Delay.rs`
- `core-dsp/src/core_dsp_modules/MonoEngine_Reverb.rs`
- `core-dsp/src/core_dsp_modules/MonoEngine_Nonlinear.rs`
- `core-dsp/src/core_dsp_modules/MonoEngine_LinearEQ.rs`
- `core-dsp/src/core_dsp_modules/MonoEngine_Dynamics.rs`

---
*Classification per bug audit:* NERO/ROSSO where applicable. See `STATE.md` for task status.
:::