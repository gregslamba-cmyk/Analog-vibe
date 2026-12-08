# Architecture of Core Analog DSP Modules (`core-dsp`)

This document details the public API signatures, architectural design, and guarantees of the pure analog DSP modules implemented in `core-dsp/src/core_dsp_modules`.

## General Guarantees
- **Internal Processing**: Computed entirely in `f64`.
- **Safety**: Zero `.unwrap()`, zero `.expect()`, zero heap allocations or panics in the audio processing path; full NaN/Inf sanitization.
- **Silence & Noise Policy**: Thermal noise and ripple generators are explicitly **OFF BY DEFAULT** (`0.0` / `false`), ensuring absolute digital silence at rest.

---

## Dynamic Multi-Channel Routing (Mono → 7.1)

This document describes the dynamic channel-count handling across all plugins in the suite, enabling upgrade from **Mono (1)** to **7.1 (8 channels)**.

### Supported channel counts

| Count | Format | Typical use | Sidechain aux |
|-------|--------|-------------|---------------|
| 1 | Mono | Single channel processing | MONO |
| 2 | Stereo L/R | Stereo processing | MONO / STEREO |
| 3 | LCR | Left / Center / Right | MONO / STEREO |
| 4 | Quad / 4.0 | L / R / Ls / Rs | MONO / STEREO |
| 5 | 5.0 | L / R / C / Ls / Rs | MONO / STEREO |
| 6 | 5.1 / 6.0 | L / R / C / LFE / Ls / Rs | MONO / STEREO |
| 7 | 7.0 | L / R / C / Ls / Rs / Lrs / Rrs | MONO / STEREO |
| 8 | 7.1 | L / R / C / LFE / Ls / Rs / Lrs / Rrs | MONO / STEREO |

Channel position mapping follows the standard film/TV surround convention where position `0` = Left, `1` = Right, `2` = Center, `3` = LFE, `4` = Left Surround, `5` = Right Surround, `6` = Left Rear Surround, `7` = Right Rear Surround.

### `plugin-support/src/lib.rs` — I/O layout constants

- **`CHANNELS = [2, 1, 3, 4, 5, 6, 7, 8]`** — Stereo first, then Mono, LCR, Quad, 5.0, 5.1, 7.0, 7.1.
- **`SURROUND_IO_LAYOUTS`**: 8 layouts (Stereo/Mono/LCR/Quad/5.0/5.1/7.0/7.1) without aux sidechain. Used by utility plugins without sidechain (Phase, M/S Encoder/Decoder, Surgical EQ, EQ).
- **`DYNAMICS_IO_LAYOUTS`**: 21 layouts (Stereo, Mono, Quad, 5.0, 5.1, 7.0, 7.1 × each aux sidechain MONO or STEREO). Used by dynamics plugins (compressors, limiters, gates). Every layout declares the aux `Sidechain` port, so sidechain is always exposed when the plugin has it.

Each layout declares `main_input_channels`, `main_output_channels`, and optionally `aux_input_ports` with port name `"Sidechain"`. The host negotiates one layout per plugin instance.

### `core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix`

- `configure(channel_count: usize, mode: RoutingMode) -> bool` — validates `1 ≤ channel_count ≤ 8` and stores mode.
- `mode() -> RoutingMode`: `Mono` | `Stereo` | `DualMono` | `MidSide` | `Multichannel`.
- `channel_count() -> usize` — active channel count reported to telemetry.
- `accepts_frame(channels) -> bool` — true iff `channels.len() == channel_count`.
- `encode_input(channels) -> bool` — orthonormal L/R→M/S encoding when mode=MidSide on 2 channels.
- `decode_output(channels) -> bool` — orthonormal M/S→L/R decoding when mode=MidSide on 2 channels.
- `route_channels(channels, mode)` — applies routing across all channels in-place.
- `decode_mid_side_channels(channels)` — decodes all stereo pairs from M/S to L/R.
- `sidechain_channel(audio_channel, sidechain_channels) -> Option<usize>` — maps each audio channel to a sidechain channel index:
  - `sidechain_channels == 0` → `None` (no sidechain)
  - `sidechain_channels == 1` → `Some(0)` (mono sidechain feeds all channels)
  - `audio_channel < sidechain_channels` → `Some(audio_channel)` (stereo sidechain mirrors channels)
  - otherwise → `None`

### Telemetry (per plugin `process()`)

Every plugin now reports the actual channel count to the GUI telemetry instead of a hardcoded `2`:

```rust
self.telemetry.num_channels.store(self.routing_matrix.channel_count() as u32, Ordering::Relaxed);
```

The telemetry snapshots (`input_peak_dbfs`, `output_peak_dbfs`, `gain_reduction_db`, `phase_correlation`) are published once per block after `metering.publish_block()`.

### Multi-channel stereo-link

For plugins exposing `stereo_link` (Bus Comp, Child, Limiter, 2500, 160/165), linking no longer binds only channels 0 and 1. Instead it:

1. Computes `max_key = max(keys[0..channel_count])` across all active channels.
2. Writes `max_key` back to every channel `0..channel_count`.

This guarantees shared gain reduction across every channel when Stereo Link is enabled, preserving stereo image integrity in 5.1 / 7.1 configurations.

### MS Encoder/Decoder

`[BypassCrossfade<f32>; 2]` arrays replaced with `Vec<BypassCrossfade<f32>>` sized to `channel_count` in `initialize()`. Mono input passes through unchanged; stereo input applies full M/S encoding/decoding.

### Routing modes by plugin category

| Plugin category | Default `RoutingMode` | Reason |
|-----------------|----------------------|--------|
| Dynamics (compressors/limiters/gates) | `DualMono` | Independent detector per channel; optional stereo-link couples keys. |
| Utility (Phase, M/S, Surgical EQ) | `Multichannel` / `MidSide` | Transparent passthrough or explicit M/S transform on channel pairs. |

### Real-time safety guarantees

- All channel arrays sized `MAX_AUDIO_CHANNELS = 8` — no per-block allocation.
- `process()` iterates `buffer.iter_samples()`; inner loops use `0..channel_count` derived from `routing_matrix.channel_count()`.
- No `.unwrap()`, `.expect()`, `Vec::push`, or `Box::new` in the audio path.
- NaN/Inf sanitized per sample via `finite()` before DSP and post-processing.


## Public Signatures & Modules

### 1. `zdf_filters` (`zdf_filters.rs`) ...
Topology-Preserving Transform (TPT / Zero-Delay Feedback) State Variable Filter with integrated `tanh` feedback saturation solved via Newton-Raphson iterations (1-2 iterations).

```rust
pub struct ZdfSvf {
    // ... private state
}

impl ZdfSvf {
    pub fn new() -> Self;
    pub fn configure(
        &mut self,
        sample_rate: f64,
        kind: FilterType,
        frequency: f64,
        q: f64,
        gain_db: f64,
        non_linearity: f64,
    ) -> bool;
    pub fn process(&mut self, input: f64) -> f64;
    pub fn reset(&mut self);
}
```

### 2. `transformer_hysteresis` (`transformer_hysteresis.rs`)
Physical magnetic hysteresis model of audio transformers and frequency-dependent saturation (eddy current damping).

```rust
pub struct TransformerHysteresis {
    // ... private state
}

impl TransformerHysteresis {
    pub fn new() -> Self;
    pub fn process(
        &mut self,
        input: f64,
        drive: f64,
        hysteresis: f64,
        frequency_dependency: f64,
    ) -> f64;
    pub fn reset(&mut self);
}
```

### 3. `nonlinear_stages` (`nonlinear_stages.rs`)
Nonlinear saturation modes, dynamic mirror pre/de-emphasis, physical slew-rate limiting, and inter-stage AC coupling.

```rust
pub const REFERENCE_VU_DBFS: f64 = -18.0;
pub const REFERENCE_VU_LINEAR: f64 = 0.125_892_541_179_416_7; // 10^(-18/20)

pub fn flush_denormal(x: f64) -> f64; // NaN/Inf/sfdenormal → 0.0
pub fn drive_with_unity_compensation(sample: f64, drive: f64, mode: NonlinearMode) -> f64;
pub fn process_nonlinear(sample: f64, drive: f64, mode: NonlinearMode) -> f64;
pub fn soft_clip<T: Float>(sample: T, drive: T) -> T;
pub fn tube_saturate<T: Float>(sample: T, drive: T) -> T;

pub struct SlewRateLimiter { /* ... */ }
pub struct AcCoupling { /* 1-pole HPF DC blocker ~5–10 Hz */ }
impl AcCoupling {
    pub fn configure(&mut self, sample_rate: f64, cutoff_hz: Option<f64>) -> bool;
    pub fn reset(&mut self);
    pub fn process(&mut self, sample: f64) -> f64;
}
```
`AcCoupling` is a clean one-pole high-pass (DC blocker) with a sample-rate-dependent cutoff (default ~7 Hz) and must be configured via `configure` before processing; call it at the end of any asymmetric non-linear chain to avoid DC-offset accumulation. `flush_denormal` is applied to feedback states throughout the core-dsp loop (ZDF SVF, transformer/AC-coupling states, FDN damping states).

### 4. `psu_sag` (`psu_sag.rs`)
Power supply voltage sag under heavy load transients with zero noise/ripple by default.

```rust
pub struct PsuSag<T: Float> {
    // ...
}

impl<T: Float> PsuSag<T> {
    pub fn new() -> Self;
    pub fn initialize(&mut self, sample_rate: T, recovery_seconds: T, depth: T) -> bool;
    pub fn set_noise_and_ripple(&mut self, noise_level: T, ripple_enabled: bool);
    pub fn gain(&mut self, input_level: T) -> T;
    pub fn reset(&mut self);
}
```

### 5. `analog_variance` (`analog_variance.rs`)
Deterministic instance-based L/R micro-tolerance and crosstalk generator.

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnalogVariance {
    pub left_gain: f64,
    pub right_gain: f64,
    pub left_time_scale: f64,
    pub right_time_scale: f64,
    pub crosstalk: f64,
}

impl AnalogVariance {
    pub fn from_seed(seed: u64, tolerance: f64, crosstalk_max: f64, analog_drift: f64) -> Self;
}
```

### 6. `plugin_export` (`plugin_export.rs`)
Unified metadata constants, categories, deterministic VST3 Class ID calculation (UUID RFC 4122 v4), and the `export_greg_plugin!` macro exporting natively both CLAP and VST3.

```rust
pub const VENDOR: &str = "Greg Audio";
pub const URL: &str = "https://github.com/gregslamba-cmyk/Analog-vibe";
pub const SUPPORT_URL: Option<&str> = Some("https://github.com/gregslamba-cmyk/Analog-vibe/issues");
pub const MANUAL_URL: Option<&str> = Some("https://github.com/gregslamba-cmyk/Analog-vibe");
pub const EMAIL: &str = "support@example.invalid";

pub mod categories {
    pub const DYNAMICS_COMPRESSOR_CLAP: &[ClapFeature];
    pub const DYNAMICS_COMPRESSOR_VST3: &[Vst3SubCategory];
    pub const DYNAMICS_LIMITER_CLAP: &[ClapFeature];
    pub const DYNAMICS_LIMITER_VST3: &[Vst3SubCategory];
    pub const EQUALIZER_CLAP: &[ClapFeature];
    pub const EQUALIZER_VST3: &[Vst3SubCategory];
    pub const UTILITY_CLAP: &[ClapFeature];
    pub const UTILITY_VST3: &[Vst3SubCategory];
}

pub const fn make_vst3_cid(id: &str) -> [u8; 16];

#[macro_export]
macro_rules! export_greg_plugin {
    // ($plugin_ty, $clap_id, $description)
    // ($plugin_ty, $clap_id, $description, compressor | limiter | equalizer | utility)
    // ($plugin_ty, $clap_id, $description, $clap_features, $vst3_subcategories)
    // ($plugin_ty, $clap_id, $description, $clap_features, $vst3_subcategories, $vst3_cid)
}
```

---

## Multi-Format Pipeline (CLAP, VST3, LV2, AUv2)

- **CLAP & VST3**: Dual-exported natively from the same compiled `cdylib` binary using `export_greg_plugin!`, exporting `clap_entry` alongside `GetPluginFactory` / `ModuleEntry`.
- **LV2 & AUv2**: Packaged via `scripts/package_all_formats.sh` conforming to `clap-wrapper` (MIT) specifications into standard `.lv2` (Linux) and `.component` (macOS) bundles.
- **Licensing**: Dual-licensed under GNU GPLv3 or later (open-source) and low-cost proprietary commercial license on request.

---

## 40. `spatial_3d` (`spatial_3d.rs`)

3D spatial positioning with binaural HRIR rendering, first-order Ambisonics, and VBAP panning.

```rust
pub struct SpeakerPosition { azimuth: f64, elevation: f64 }
pub struct HrtfCoefficients { gain_l: f64, gain_r: f64, itd_sec: f64, ild_db: f64 }
pub struct AmbisonicCoefficients { w: f64, x: f64, y: f64, z: f64 }
pub struct VbapState { positions: [SpeakerPosition; 64], num_speakers: usize, ... }

pub struct Spatial3dConfig {
    pub ambi_norm: bool,
    pub binaural: bool,
    pub sample_rate: f64,
    pub global_gain: f64,
}

impl Spatial3dConfig {
    pub fn new(sample_rate: f64) -> Self;
    pub fn defaults() -> Self;
}

pub struct Spatial3d {
    // private
}

impl Spatial3d {
    pub fn new() -> Self;
    pub fn configure(&mut self, config: Spatial3dConfig) -> bool;
    pub fn reset(&mut self);
    pub fn set_sample_rate(&mut self, sr: f64);

    pub fn process_sample(&mut self, input: f64, az: f64, el: f64, dist_m: f64) -> f64;
    pub fn process_stereo(&mut self, left: f64, right: f64, az: f64, el: f64, dist_m: f64) -> (f64, f64);
    pub fn process_ambisonic(&mut self, w: f64, x: f64, y: f64, z: f64) -> (f64, f64);

    pub fn hrtf_coefficients(az: f64, el: f64, dist_m: f64) -> HrtfCoefficients;
    pub fn ambisonic_from_direction(az: f64, el: f64) -> AmbisonicCoefficients;
    pub fn ambisonic_to_stereo(coeffs: AmbisonicCoefficients) -> (f64, f64);
}

impl VbapState {
    pub fn new() -> Self;
    pub fn configure_speakers(&mut self, speakers: &[SpeakerPosition]);
    pub fn vbap_weights(&mut self, az: f64, el: f64) -> (Option<[usize; 3]>, Vec<f64>);
}
```

Zero allocations in `process_*` after `configure()`. All f64 internal; NaN/Inf sanitized to 0.0.

---

## 41. `loudness_metering` (`loudness_metering.rs`)

EBU R128 / ITU-R BS.1770-4 loudness metering with K-weighting filter bank, momentary/short-term/integrated LUFS, absolute (-70 LUFS) and relative (-10 LU) gating, LRA, true-peak dBTP estimation (1.25× inter-sample factor), goniometer ring buffer, and lock-free `MasteringTelemetrySnapshot` publisher.

```rust
pub const REF_LUFS: f64 = -23.0;
pub const ABSOLUTE_GATE_LUFS: f64 = -70.0;
pub const RELATIVE_GATE_OFFSET_LU: f64 = -10.0;
pub const MOMENTARY_BLOCK_SEC: f64 = 0.4;
pub const SHORTTERM_BLOCK_SEC: f64 = 3.0;

pub struct KWeightHighShelf;
impl KWeightHighShelf { pub fn configure(&mut self, sample_rate: f64); pub fn process(&mut self, x: f64) -> f64; pub fn reset(&mut self); }

pub struct KWeightHighPass; // same API as KWeightHighShelf

pub struct KWeightFilter { hs: KWeightHighShelf, hp: KWeightHighPass };
impl KWeightFilter { pub fn configure(&mut self, sample_rate: f64); pub fn process(&mut self, x: f64) -> f64; pub fn reset(&mut self); }

pub struct GoniometerRing;
impl GoniometerRing { pub fn new(capacity: usize) -> Self; pub fn push(&mut self, left: f64, right: f64); pub fn snapshot(&self) -> (Vec<f64>, Vec<f64>); }

pub struct TruePeakDetector;
impl TruePeakDetector { pub fn new() -> Self; pub fn reset(&mut self); pub fn process(&mut self, x: f64); pub fn true_peak_amplitude(&self) -> f64; }

pub struct LoudnessEngine {
    k_weight: KWeightFilter,
    true_peak: TruePeakDetector,
    goniometer: GoniometerRing,
    /* sliding-window sums + integrated block history */
}

impl LoudnessEngine {
    pub fn new(sample_rate: f64, goniometer_capacity: usize) -> Self;
    pub fn configure_sample_rate(&mut self, sample_rate: f64);
    pub fn reset(&mut self);
    pub fn process_sample(&mut self, left: f64, right: f64);
    pub fn add_block(&mut self, ms_sum_sq: f64);
    pub fn momentary_lufs(&self) -> f64;
    pub fn short_term_lufs(&self) -> f64;
    pub fn integrated_lufs(&self) -> f64;
    pub fn lra(&self) -> f64;
    pub fn true_peak_dbtp(&self) -> f64;
    pub fn goniometer_snapshot(&self) -> (Vec<f64>, Vec<f64>);
}

pub struct MasteringTelemetrySnapshot {
    pub momentary_lufs: f64, pub short_term_lufs: f64, pub integrated_lufs: f64,
    pub lra_lu: f64, pub true_peak_dbtp: f64, pub crest_factor_db: f64,
    pub psr_db: f64, pub phase_correlation: f64, pub dominant_peak_hz: f64,
}

impl MasteringTelemetrySnapshot { /* publishable atomic snapshot */ }

pub struct MasteringTelemetryPublisher; // atomic [AtomicU64; 9] Relaxed snapshot
impl MasteringTelemetryPublisher {
    pub fn new() -> Self;
    pub fn publish(&self, s: &MasteringTelemetrySnapshot);
    pub fn snapshot(&self) -> MasteringTelemetrySnapshot;
}
```

Thread-safe audio→UI communication via `[AtomicU64; 9]` stores with `Ordering::Relaxed`. Zero locks, zero heap in `process_sample`. Silence-at-rest: all meters read `-120 dBFS` / `-70 LUFS` before signal present.

---

## 33. `psychoacoustics` — Psychoacoustic Engine

The `psychoacoustics` module provides real-time safe psychoacoustic processing
for perceptual audio metering, loudness compensation, and noise-shaped dithering.

### Key Components

- [`EqualLoudnessContour`]: ISO 226:2003 equal-loudness contours (20 Hz – 20 kHz,
  0 – 120 Phon) + Terhardt absolute threshold of hearing (ATH). Enables
  loudness-compensated auto-gain and Fletcher-Munson contour visualization.

- [`WeightingFilter`]: Multi-channel (1–8) calibrated IIR biquads for A/B/C/D/Z
  (flat) / ITU-R 468 weightings with K-weighting bridge to LUFS (ITU-R BS.1770).

- Critical band conversions: `hz_to_bark`, `hz_to_erb`, `hz_to_mel`.

- [`SpecificLoudness`]: Zwicker 24-band specific loudness in Sone.

- [`MaskingModel`]: Simultaneous and temporal (pre/post) masking estimation.

- [`SpatialPsychoacoustics`]: ITD/ILD binaural sensitivity and Haas effect.

- [`NoiseShapingDither`]: Psychoacoustic FIR coefficients connectable to 16/24-bit
  quantizer in `resampler_bitdepth.rs`.

### Real-time Safety

- `#![forbid(unsafe_code)]` enforced
- Zero heap allocations in `process()` — all states pre-allocated
- NaN/Inf sanitization to 0.0 inline
- Deterministic sample-rate reset/initialize cycle

### Integration

- Used by `loudness_metering.rs` for LUFS measurement
- Connected to `sidechain_processor.rs` for sidechain filtering
- Feeds spatial_3d.rs binaural rendering parameters
- Exposes coefficients to `resampler_bitdepth.rs` for noise-shaped dither

### Unit Tests

8 tests covering: ISO 226 gain at 1 kHz/40/80 phon, ATH threshold,
 phon-to-sone conversion, zero-input silence, A-weighting magnitude at 1 kHz,
 Z-weighting flat response, and 0.0 in → 0.0 out.

## 42. `dsp_graph` — Topological Audio Graph & Automatic PDC Engine

### Guarantees
- Real-time execution via `CompiledAudioGraph::process()`: zero heap allocations (`Vec::new()`, `Box::new()`), zero locks, pre-allocated `AudioEdgeBuffer` up to `MAX_AUDIO_CHANNELS = 8` channels.
- Cycle validation: cycle detection during `AudioGraphBuilder::compile()` forbids illegal un-delayed loops, while allowing explicit feedback loops via `FeedbackDelayZ1Node`.
- Automatic Plugin Delay Compensation (PDC): calculates cumulative branch latency across parallel execution paths and automatically injects sample-accurate delay compensation nodes before summing nodes.
- Full `NaN`/`Inf` sanitization and `PanicProtection` per-node execution boundary.

### Public Signatures

```rust
pub const MAX_AUDIO_CHANNELS: usize = 8;

pub trait DspGraphNode {
    fn initialize(&mut self, sample_rate: f64, max_block_size: usize);
    fn initialize_with_channels(
        &mut self,
        sample_rate: f64,
        max_block_size: usize,
        num_channels: usize,
    );
    fn reset(&mut self);
    fn latency_samples(&self) -> usize;
    fn output_port_count(&self) -> usize;
    fn take_process_error(&mut self) -> bool;
    fn process_node(
        &mut self,
        inputs: &[&[f64]],
        outputs: &mut [&mut [f64]],
        num_channels: usize,
        num_samples: usize,
    );
    fn offload_eligible(&self) -> bool;
    fn node_name(&self) -> &'static str;
}

// Built-in Nodes
pub struct GainPanNode; // smoothed gain + pan node
pub struct SplitterNode; // 1-to-N parallel signal splitter
pub struct SummerMixerNode; // N-to-1 summing mixer
pub struct ParallelDryWetNode; // phase-aligned parallel dry/wet crossfader
pub struct FeedbackDelayZ1Node; // 1-sample feedback delay for closed loops

pub struct AudioGraphBuilder {
    pub fn new() -> Self;
    pub fn add_node(&mut self, node: Box<dyn DspGraphNode + Send>) -> usize;
    pub fn connect(&mut self, from_node: usize, from_port: usize, to_node: usize, to_port: usize);
    pub fn compile(self, sample_rate: f64, max_block_size: usize) -> Result<CompiledAudioGraph, GraphError>;
}

pub struct CompiledAudioGraph {
    pub fn process(&mut self, inputs: &[&[f64]], outputs: &mut [&mut [f64]], num_channels: usize, num_samples: usize);
    pub fn reset(&mut self);
    pub fn total_latency_samples(&self) -> usize;
    pub fn take_process_errors(&mut self) -> Vec<&'static str>;
}

#[derive(Debug)]
pub enum GraphError {
    CycleDetected,
    InvalidNodeIndex(usize),
    NoNodes,
    ChannelCountExceeded,
}
```

---

## Channel Strip modulare e riuso degli engine

- Ogni engine plugin-specifico (`greg-73-gain-engine`, `greg-73-eq-engine`, `greg-73-comp-engine`) è un crate `rlib` senza dipendenze host o GUI; il wrapper del plugin resta `cdylib`.
- `ChannelStripChannel` rappresenta un singolo canale con stato DSP indipendente e grafo precompilato `Preamp → EQ/HPF → Compressor → OutputColor`.
- `ChannelStripMultiChannel` replica il canale in stato indipendente e prepara il routing host da 1 a 8 canali fuori dal callback audio. Sidechain e parametri raggiungono i nodi attraverso buffer preallocati e valori atomici.
- Il wrapper non carica plugin CLAP/VST3 annidati: invoca gli engine Rust direttamente e comunica con la DAW tramite le normali porte plugin.
- Stato: la strip usa gli engine condivisi; i wrapper standalone non sono ancora migrati. Le funzioni avanzate e i limiti correnti sono registrati in `doit.txt` e nella scheda tecnica `docs/plugins/greg_73_strip.txt`.

---

## 43. `analog_summing` — Physical Non-Linear Console Summing & Crosstalk

### Guarantees
- `AdjacentCrosstalkMatrix`: models physical capacitive and inductive bleeding between adjacent console channels (`N ↔ N+1`) and stereo pairs (`L ↔ R`) via one-pole high-pass coupling filters with calibrated attenuation in dB. Zero heap in `process()`.
- `VirtualEarthSummer`: models the non-linear physics of a 32-channel (16 stereo pairs) virtual earth summing mix bus. Dynamically computes instantaneous power supply rail droop (PSU sag) proportional to total summed current, bus impedance compression, and smooth saturation before the master output stage. Zero `NaN`/`Inf`.

### Public Signatures

```rust
pub struct AdjacentCrosstalkMatrix {
    pub fn new(crosstalk_db: f64, sample_rate: f64) -> Self;
    pub fn set_crosstalk_db(&mut self, db: f64);
    pub fn initialize(&mut self, sample_rate: f64);
    pub fn reset(&mut self);
    pub fn process(&mut self, channels: &mut [&mut [f64]], num_samples: usize);
}

pub struct VirtualEarthSummer {
    pub fn new(max_channels: usize, sample_rate: f64) -> Self;
    pub fn set_bus_drive(&mut self, drive_db: f64);
    pub fn set_psu_sag(&mut self, sag_amount: f64);
    pub fn initialize(&mut self, sample_rate: f64);
    pub fn reset(&mut self);
    pub fn process_sum(
        &mut self,
        stereo_pairs: &[(&[f64], &[f64])],
        out_left: &mut [f64],
        out_right: &mut [f64],
        num_samples: usize,
    );
}
```

---

## 44. `synth_engine` — Universal Polyphonic Synthesis Engine (MPE + Step Sequencer)

### Guarantees
- `f64` internal processing, `#![forbid(unsafe_code)]`, zero heap allocation in `process()`.
- PolyBLEP-antialiased oscillators (sine, square, saw, triangle, deterministic noise).
- Multimode ZDF state-variable filter (LowPass / HighPass / BandPass / Notch).
- ADSR envelope with sample-rate-scaled attack/decay/release and gate hysteresis.
- MPE (MIDI Polyphonic Expression) manager: per-note pitch-bend, timbre (CC74), and pressure with configurable zones.
- Step sequencer with per-step trigger, roll, gate, probability, and BPM-synced timing via `tempo_sync`.
- NaN/Inf sanitized to `0.0`; digital silence at rest (`0.0 in -> 0.0 out`).

### Public Signatures

```rust
pub struct Oscillator { /* phase, waveform, seed */ }
pub enum OscillatorWaveform { Sine, Square, Saw, Triangle, Noise }
impl Oscillator {
    pub fn new(waveform: OscillatorWaveform) -> Self;
    pub fn reset(&mut self);
    pub fn process(&mut self, freq_hz: f64, sample_rate: f64) -> f64; // BLEP
}

pub enum FilterMode { LowPass, HighPass, BandPass, Notch }
pub struct MultiModeFilter { /* ZdfSvf + mode */ }
impl MultiModeFilter {
    pub fn new() -> Self;
    pub fn configure(&mut self, sample_rate: f64, freq_hz: f64, q: f64, mode: FilterMode) -> bool;
    pub fn set_mode(&mut self, mode: FilterMode);
    pub fn reset(&mut self);
    pub fn process(&mut self, input: f64) -> f64;
}

pub enum EnvelopeStage { Idle, Attack, Decay, Sustain, Release }
pub struct AdsrEnvelope { /* stage, value, coeffs, gate */ }
impl AdsrEnvelope {
    pub fn new() -> Self;
    pub fn configure(&mut self, sample_rate: f64, attack_ms: f64, decay_ms: f64, sustain: f64, release_ms: f64) -> bool;
    pub fn set_gate(&mut self, gate: bool);
    pub fn reset(&mut self);
    pub fn process(&mut self) -> f64;
    pub fn is_idle(&self) -> bool;
}

pub struct Voice { /* oscillator + filter + envelope + params */ }
impl Voice {
    pub fn new(note_number: u8, velocity: f64, sample_rate: f64) -> Self;
    pub fn note_on(&mut self, note_number: u8, velocity: f64, sample_rate: f64);
    pub fn note_off(&mut self, sample_rate: f64);
    pub fn set_waveform(&mut self, waveform: OscillatorWaveform);
    pub fn set_filter_mode(&mut self, mode: FilterMode);
    pub fn reset(&mut self);
    pub fn process(&mut self) -> f64;
}

pub struct MpeZone { lower_channel: u8, upper_channel: u8, pitch_bend_range_semitones: f64, per_note_pitch_bend: bool }
impl MpeZone {
    pub fn new(lower: u8, upper: u8, range: f64) -> Self;
    pub fn default_lower() -> Self;
    pub fn default_upper() -> Self;
    pub fn contains_channel(&self, ch: u8) -> bool;
}

pub struct MpeManager { lower_zone: MpeZone, upper_zone: MpeZone, note_states: [MpeNoteState; 128] }
impl MpeManager {
    pub fn new() -> Self;
    pub fn configure_zones(&mut self, lower: MpeZone, upper: MpeZone);
    pub fn handle_note_on(&mut self, channel: u8, note: u8, velocity: f64);
    pub fn handle_note_off(&mut self, channel: u8, note: u8);
    pub fn handle_pitch_bend(&mut self, channel: u8, value: i16);
    pub fn handle_cc74(&mut self, channel: u8, value: u8);
    pub fn handle_pressure(&mut self, channel: u8, value: u8);
    pub fn get_note_state(&self, note: u8) -> MpeNoteState;
    pub fn reset(&mut self);
}

pub fn pitch_bend_to_ratio(bend: f64, range_semitones: f64) -> f64;
pub fn timbre_to_filter_mod(timbre: f64, base_freq: f64, max_mod: f64) -> f64;
pub fn pressure_to_amp_mod(pressure: f64) -> f64;

pub struct SynthEngine { voices: [Voice; 64], num_voices: usize, sample_rate: f64, mpe: MpeManager }
impl SynthEngine {
    pub fn new(sample_rate: f64, max_voices: usize) -> Self;
    pub fn reset(&mut self);
    pub fn set_sample_rate(&mut self, sample_rate: f64);
    pub fn note_on(&mut self, note: u8, velocity: f64) -> bool;
    pub fn note_off(&mut self, note: u8);
}
```

---

## Nuovi Moduli Console & Routing (`core-dsp`)
- **`aux_send` (`core_dsp_modules::aux_send`):** Deviazione di segnale multi-mandata Pre/Post-Fader a zero allocazioni heap, con smussamento anti-zipper del livello di mandata (`-∞ .. +6 dB`) e instradamento verso bus interni o porte Aux esterne CLAP/VST3.
- **`fader_console` (`core_dsp_modules::fader_console`):** Stadio fader professionale da console analogica (`-∞ .. +10 dB` con legge balistica reale da banco), leggi di Pan costante (`-3.0 dB`, `-4.5 dB`, `-6.0 dB`), `Mute` click-free e gestione `Solo / Solo-Safe`.

---

## Pattern Multicanale a Grafo (`MonoChannelProcessor` + `MultiChannelGraph<P>`)
- **Principio:** Ogni plugin istanzia un array pre-allocato in `initialize()` di `N` motori mono indipendenti (`[P; MAX_AUDIO_CHANNELS]`, dove `P: MonoChannelProcessor`) gestiti da un grafo interno (`MultiChannelGraph<P>`).
- **Flusso del Grafo:**
  1. **Pre-Routing (`RoutingMatrix`):** Pass-through diretto `0..N` oppure codifica ortonormale `Mid/Side` (`L/R → M/S`) prima dei motori mono.
  2. **Detector Link Opzionale:** Per i processori dinamici in modalità `Stereo Link` / `Surround Link`, il grafo calcola la gain reduction condivisa tra i canali attivi lasciando indipendenti gli stadi fisici (trasformatori, valvole, filtri).
  3. **Post-Routing & PDC:** Decodifica `M/S → L/R` (se attiva), compensazione latenza Dry/Wet al singolo campione e `BypassCrossfade` click-free.
  4. **Detector Multicanale Adattivo (`N` canali):**
     - Rilevamento automatico dei canali attivi (`buffer.channels()`, sovrascrivibile tramite `Channel Setup`).
     - Supporto a 4 logiche di link del detector: **Unlinked (Multi-Mono)**, **All-Linked (Stereo/Bus Link)**, **Surround 5.1/7.1 Stem Link** (esclude il canale LFE `.1` dal trigger comune per evitare pumping da sub) e **Mid/Side (`M/S`)**.
### Sidechain Aux + Stereo/Surround Link — Flusso Dati (ASCII)

```markdown
### Sidechain Aux + Stereo/Surround Link — Flusso Dati (ASCII)

```
                    ┌──────────────────────────────────────────────────────┐
                    │                MULTI-CHANNEL GRAPH                   │
                    │  (MultiChannelGraph<P>  •  P: MonoChannelProcessor)  │
                    └──────────────────────────┬───────────────────────────┘
                                               │
              ┌────────────────────────────────┼────────────────────────────────┐
              ▼                                ▼                                ▼
    ┌─────────────────────┐          ┌─────────────────────┐          ┌─────────────────────┐
    │   Pre-Routing       │          │  Detector Link      │          │  Post-Routing &     │
    │   (RoutingMatrix)   │          │  (compute_linked_   │          │  PDC                │
    │                     │          │   _gain_reduction)  │          │                     │
    │ • Pass-through      │          │                     │          │ • M/S → L/R decode  │
    │   0..N channels     │          │ • Stereo Link       │          │   (if M/S mode)     │
    │ • Mid/Side encode   │          │   max(|L|,|R|)      │          │ • Latency           │
    │   L/R → M/S         │          │ • Surround Link     │          │   compensation      │
    │                     │          │   max over adjacent │          │ • BypassCrossfade   │
    └──────────┬──────────┘          │   pairs (L/R,       │          │   5 ms default      │
               │                     │   Ls/Rs, Lrs/Rrs)   │          └──────────┬──────────┘
               │                     │   LFE index 3       │                     │
               │                     └──────────┬──────────┘                     │
               │                                │                                │
               ▼                                ▼                                ▼
    ┌─────────────────────────────────────────────────────────────────────────────────┐
    │                     PER-CHANNEL MONO ENGINES [P; 8]                             │
    │  ┌─────┐  ┌─────┐  ┌─────┐  ┌─────┐  ┌─────┐  ┌─────┐  ┌─────┐  ┌─────┐  ┌─────┐       │
    │  │Ch 0 │  │Ch 1 │  │Ch 2 │  │Ch 3 │  │Ch 4 │  │Ch 5 │  │Ch 6 │  │Ch 7 │       │
    │  │ L   │  │ R   │  │ C   │  │ LFE │  │ Ls  │  │ Rs  │  │ Lrs │  │ Rrs │       │
    │  └─────┘  └─────┘  └─────┘  └─────┘  └─────┘  └─────┘  └─────┘  └─────┘       │
    │   │       │       │       │       │       │       │       │       │            │
    │   ▼       ▼       ▼       ▼       ▼       ▼       ▼       ▼       ▼            │
    │ GR  ───► GR  ──► GR  ──► ───►    GR  ──► GR  ──► GR  ──► GR                   │
    │ (shared gain reduction from detector link)                                     │
    └─────────────────────────────────────────────────────────────────────────────────┘
                    ▲
                    │
          ┌─────────┴─────────┐
          │  Sidechain Aux    │
          │  (External Key)   │
          │                   │
          │  MONO aux:        │  All channels share single mono key
          │  ch0 → key[0]     │
          │                   │
          │  STEREO aux:      │  ch0 → key[0], ch1 → key[1],
          │  ch0→key[0], ch1→key[1], │  others → key[0/1] mirror
          │  ch2+→key[0/1]    │
          │                   │
          │  0 aux:           │  No sidechain → GR = 0
          └───────────────────┘
```

**Key Implementation Details** (`core_dsp_modules/dsp_graph.rs`):

| Function | Purpose |
|----------|---------|
| `build_surround_adjacent_pairs(count)` | Returns 4 adjacent channel pairs for Stereo/LCR/Quad/5.1/7.1; `usize::MAX` for unused slots |
| `lfe_index_for_channel_count(count)` | Returns `Some(3)` for 5.1 (6ch) and 7.1 (8ch); `None` otherwise |
| `compute_linked_gain_reduction(keys, mode, pairs, lfe_idx)` | Computes `max(|key_a|, |key_b|)` over adjacent pairs, skipping LFE; returns shared GR |
| `apply_linked_gain_reduction(channels, gr, lfe_idx)` | Applies `1.0 - gr` gain to all channels except LFE |
| `SidechainAuxDetector` | HPF + peak state per channel pair (future: per-pair HPF) |
| `SurroundAdjacentPairs` | Typed wrapper: `pairs: [(usize,usize);4]`, `lfe_isolated: bool` |

---

## Evoluzioni v2.0 Previste per `core-dsp` (Neural, Object-Based 128ch, Smart Sampler)
- **`neural_capture` (`core_dsp_modules::neural_capture`):** Inferenza real-time zero-alloc in Rust puro per modelli già addestrati (`.nam` / `RTNeural` / `LSTM` / `WaveNet` caricati in `initialize()`) + identificazione matematica rapida *Hammerstein-Wiener* senza addestramento GPU.
- **`spatial_3d` & `routing_matrix` (128 Canali Object-Based):** Estensione dei buffer statici da `8` a `128` canali (7.1.4, 9.1.6, Atmos object-based) con `AudioObjectPanner` (Azimuth, Elevation, Distance, Spread) smussato e downmix HRIR binaurale simultaneo.
- **`mpc_sampler_engine` & `pitch_shifter` (Smart Multisample & Round-Robin):** Generazione di round-robin organici anti-mitragliatrice (micro-variazioni di fase, risonanza ZDF e transiente), interpolazione continua su 127 velocity layer da 2–4 sample reali e trasposizione *formant-preserving*.

---

## Host riusabile di plugin (`crates/greg_plugin_host`)

- **Decisione:** riusare ed estendere questa crate; non crearne una seconda e non spostare il caricamento dinamico in `core-dsp`.
- **Stato verificato:** `greg_plugin_host` carica CLAP reali tramite `clap-sys-wrapper`, espone descrittori e selezione per ID, lifecycle, porte/layout, processing f32/f64 preallocato, parametri/eventi, stato, latenza e adapter `DspGraphNode`. La prova d'integrazione con `greg_fet_comp` mantiene attive 20 istanze e verifica un nodo CLAP nel grafo con blocchi irregolari. `greg_bay` non usa ancora l'host: mantiene topologie interne predefinite e non offre editing libero della patchbay.
- **Confine FFI:** il codice unsafe resta confinato a un adattatore CLAP riusabile, sul modello di `tools/clap-sys-wrapper`; `greg_plugin_host` e `core-dsp` espongono API safe e mantengono `#![forbid(unsafe_code)]`.
- **Fasi formato:** CLAP reale per primo; VST3 come backend successivo dietro la stessa API. LV2, LADSPA e AUv2 non fanno parte del perimetro approvato corrente.
- **Adattatore grafo:** l'istanza hosted processa il segnale effettivo, legge la latenza CLAP e riporta gli errori senza allocare nel callback; i guasti del nodo sono consultabili fuori dal callback tramite `take_process_errors()`. `ParameterControlHandle` usa atomiche per accodare eventi al blocco successivo. Lo stato si salva/carica fuori dal callback. È gestita la porta audio principale; gli ingressi ausiliari ricevono silenzio e le uscite ausiliarie vengono ignorate, quindi il sidechain esterno non è ancora instradabile.
- **Real-time e scalabilità:** nessun limite artificiale al numero di istanze; il collaudo minimo è 20 plugin attivi per catena/host, con limiti pratici dettati da CPU e memoria. Caricamento, chiusura, editor nativo e sostituzione del grafo avvengono fuori dal thread audio; le istanze CLAP non sono sandbox e il codice del plugin può avere costi real-time propri.
- **Grafo attuale:** `dsp_graph` supporta ingressi nominati, fan-out, mixer multi-input, uscite multiple indicizzate, routing multicanale e PDC per-edge/per-terminale. Il compile passa il layout canali ai nodi e gli errori di processing si interrogano sul thread di controllo.
- **Prodotti distinti:** `greg_bay` è ancora su topologie predefinite e non integra nodi hosted; `greg_multiband_rack` resta un prototipo LR4/FIR per 2–4 bande, con gain/bypass, tagli fissi e senza catene hosted. Il backend host è ora disponibile come prerequisito. `greg_multiband_comp` resta un compressore multibanda dedicato.
- **Limiti backend CLAP corrente:** caricamento dinamico implementato per librerie Unix; il layout esposto al grafo è la porta principale, senza routing selezionabile delle porte ausiliarie. Le richieste di rescan, restart e modifica stato sono segnalate al controllo host, ma non ricompilano automaticamente il grafo. Gli eventi plugin in uscita non supportati sono rifiutati esplicitamente. MIDI/trasporto e editor nativo CLAP non sono implementati; la gestione GUI resta sul thread principale da integrare.

---

## Mattoni Core per Enhancer Basse & Suite Metering (`core-dsp`)
- **`sub_harmonic_synth` (`core_dsp_modules::sub_harmonic_synth`):** Divisore di frequenza PLL / zero-crossing zero-alloc per generare sub-ottave reali (-1/-2 ottave) + serie armonica psicoacustica sulle basse frequenze.
- **`scope_telemetry` & `tonal_reference` (in `metering.rs` & `spectral_analyzer.rs`):** Ring-buffer lock-free con trigger su zero-crossing per oscilloscopio stabile, correlometro di fase a 3 bande e accumulatore spettrale mediato nel tempo (*Long-Term Spectral Average*) per `greg_scope_analyzer` e `greg_tonal_balance`.

---

## Moduli di Controllo Dinamico, Risonanze & Comunicazione Inter-Plugin
- **`auto_gain_matcher` (in `metering.rs`):** Misura differenziale RMS/K-weighted ingresso/uscita per compensazione di ascolto opzionale (rigorosamente **OFF di default** nei plugin per preservare il gain staging manuale).
- **`transient_splitter` (`core_dsp_modules::transient_splitter`):** Separazione real-time zero-alloc a ricostruzione perfetta tra componente impulsiva (*Transient*) e continua (*Sustain*).
- **`resonance_suppressor` (in `spectral_restoration.rs`):** Rilevamento spettrale automatico dei picchi risonanti (`20 Hz – 20 kHz`) con banco di filtri dinamici a Q stretto e **maschere di esclusione/blocco per singola banda o frequenza** (per `greg_resonance_killer_eq` e `greg_deharsh`).
- **`inter_plugin_bus` (in `plugin-support`):** Bus telemetrico lock-free locale per visualizzare collisioni spettrali tra istanze e collegare `greg_nl_ch` con `greg_nl_mixer`.
- **`sampler_engine` (Non-Destructive Sample Editor & Waveform Telemetry):** Supporto nativo per ciascun layer a `trim_start`, `trim_end`, `fade_in_samples`, `fade_out_samples` (con curva equal-power/lineare e snap automatico allo zero-crossing), `reverse`, `pitch_semitones`, `phase_invert` ed estrazione pre-calcolata di un array di picchi min/max per il rendering della forma d'onda nella GUI senza toccare il thread audio.

---

## Mattoni per Console & Mini-DAW (`core-dsp` + `plugin-support`)
- **`console_mixer` (`core_dsp_modules::console_mixer`):** Fader logaritmico reale (`-∞ .. +12 dB`) anti-zipper, Pan Law (`0 / -3 / -4.5 / -6 dB`), fino a **16 Aux Send Pre/Post-Fader** per canale, **Gruppi Bus** gerarchici (Canale → Group Bus → Master) con PDC automatico, **Mute/Solo (SIP/AFL/PFL)** e **VCA Group Faders**.
- **`transport_timeline` (`core_dsp_modules::transport_timeline`):** Timeline sample-accurate (Play/Stop/Rec, Loop, Tempo Map, Bar/Beat/Sample), playback multi-traccia di regioni/clip audio & MIDI con fade/crossfade equal-power e curve di automazione sample-accurate (`Linear`, `Exp`, `SCurve`, `Step`).
- **`disk_streamer` & `engine_host` (in `plugin-support`):** Ring-buffer lock-free per disk-streaming multi-traccia (lettura/scrittura WAV/FLAC fuori dal thread audio) + orchestratore di sessione pronto per backend audio di sistema (JACK / PipeWire / ALSA / CoreAudio / WASAPI).

---

## Enciclopedia Musicale Mondiale & Griglie Metriche (`core-dsp`)
- **`music_theory` (`core_dsp_modules::music_theory`):** Enciclopedia completa e real-time safe (`f64`, `#![forbid(unsafe_code)]`, zero allocazioni in `process()`) delle tradizioni musicali mondiali:
  - **Occidentale & Jazz:** Maggiore, Minore Naturale/Armonica/Melodica, 7 Modi diatonici, 7 Modi della Minore Melodica, 7 Modi della Minore Armonica, Pentatoniche, Blues (Major/Minor), Esatonale (Whole-Tone), Ottofonica/Diminuita (`H-W` / `W-H`), Bebop (Dominant, Major, Minor, Dorian), Altered/Super Locrian, Lydian Dominant, Prometheus, Enigmatic.
  - **Araba, Mediorientale & Mediterranea (Maqam / Jins):** Hijaz, Hijaz Kar, Nahawand, Rast, Bayati, Saba, Sikah, Kurd, Ajam, Nawa Athar, Nikriz, Phrygian Dominant / Freygish, Double Harmonic Major (Byzantine), Hungarian Minor/Major, Spanish 8-Tone, Flamenco.
  - **Indiana (Thaat & Raga):** Bilawal, Kalyan, Khamaj, Bhairav, Poorvi, Marwa, Kafi, Asavari, Bhairavi, Todi, Charukeshi, Kirwani, Madhuvanti, Mohanam, Hamsadhwani.
  - **Estremo Oriente & Sud-Est Asiatico:** Giapponese (*Hirajoshi, In Sen, Iwato, Yo, Kumoi, Hon Kumoi Joshi, Ritsu, Ryo*), Cinese (*Gong, Shang, Jiao, Zhi, Yu*), Indonesiana (*Pelog, Slendro* gamelan).
  - **Balcanica, Africana & Tradizioni Popolari:** Scale Rom/Balcaniche, Pentatoniche Etiopi (*Tizita, Bati, Ambassel, Anchihoye*), Scale Klezmer, Celtiche e Polinesiane.
  - **Microtonalità & Armonia:** Supporto nativo a quarti di tono (24-EDO), sistemi a `N`-EDO arbitrari, parser/esportatore di tabelle **Scala (`.scl`)**, quantizzatore di nota/pitch su scala (*Snap-to-Scale*), riconoscimento automatico di scala/tonalità da insiemi di note e dizionario completo di accordi e voicing.
- **`transport_timeline` (`TimeSignature` & Griglia Metrica):** Supporto completo a qualsiasi metro musicale `N/D` (`2/4`, `3/4`, `4/4`, `5/4`, `6/8`, `7/8`, `8/8`, `9/8`, `11/8`, `12/8`, tempi additivi `3+2+2/8` e polimetrie), coordinate `Bar : Beat : Tick`, accenti metrici e quantizzazione ritmica con swing.
  - **Suddivisioni Metriche & Cicli Ritmici Etnici (`MetricGrid` & `EthnicRhythmCycle`):**
    - **Aksak / Balcanici & Mediterranei:** `5/8` (`2+3`, `3+2`), `7/8` (`2+2+3`, `3+2+2`, `2+3+2`), `8/8` (`3+3+2` Tresillo), `9/8` (`2+2+2+3` Karsilamas/Zeibekiko), `11/8` (`2+2+3+2+2` Kopanitsa), `13/8`, `15/8`.
    - **Tala Indiani:** *Dadra* (6), *Rupak* (7), *Keherwa* (8), *Jhaptaal* (10), *Ektaal* (12), *Dhamar* (14), *Teentaal* (16) con accenti *Sam / Tali / Khali*.
    - **Iqa'at Arabi & Usul Ottomani:** *Maqsum*, *Baladi*, *Saidi*, *Malfuf*, *Ayyoub*, *Samai Thaqil* (`10/8`), *Dawr Hindi* (`7/8`), *Mudawwar* (`12/4`) con pattern di accenti *Dum / Tak*.
    - **Poliritmie & Clave Afro-Cubane / Brasiliane / Africane:** *Son Clave* (`3-2`/`2-3`), *Rumba Clave*, *Bossa Clave*, *Bembe 12/8*, *Gahu*, *Partido Alto* e poliritmie `3:2`, `4:3`, `5:4`, `7:4`.
    - **Tuplet & Groove Micro-Timing:** Quintine (`5:4`), Settimine (`7:4`), Novine (`9:8`), Swing e template di micro-timing.

---

## Sincronizzazione Video & Timecode SMPTE (`core-dsp` + `greg_video_sync`)
- **Livello Core (`transport_timeline` in `core-dsp`):** Motore matematico sample-accurate (`#![forbid(unsafe_code)]`) per **SMPTE Timecode (`HH:MM:SS:FF`)**, frame rate standard (`23.976, 24, 25, 29.97 DF/NDF, 30, 50, 59.94, 60 fps`), offset al quarto di frame e conversione **Pull-Up / Pull-Down (`±0.1%`)**.
- **Livello Media (`crates/greg_video_sync` — Standalone DAW):** Decoder asincrono su thread separato (FFmpeg/GStreamer) agganciato al contatore atomico dei campioni di `transport_timeline` per playback video sincronizzato, thumbnail strip sulla timeline e post-produzione/ADR/Foley.

---

## Algoritmi Matematici State-of-the-Art (Opt-In, Zero Breaking Changes)
- **ADAA 1° & 2° Ordine (`nonlinear_stages`):** Antiderivative Anti-Aliasing analitico (Parker et al., DAFx) per tanh, soft-clip, hard-clip e wavefolder con soglia di stabilità numerica $|x_n - x_{n-1}| < 10^{-7}$ in `f64`.
- **Pitch-Shifting Polifonico (`pitch_shifter`):** Modalità `PitchQualityMode::PolyphonicStudio` con Phase-Locking verticale attorno ai picchi spettrali (Laroche & Dolson), rilevamento transienti a flusso spettrale con re-inizializzazione delle fasi e preservazione formanti cepstrale.
- **FDN Reverb di Riferimento (`fdn_reverb`):** Diffusori di ingresso Velvet-Noise / All-Pass in cascata, modulazione LFO asimmetrica incommensurabile delle linee di ritardo e filtri di assorbimento ZDF multi-banda.

---

## Algoritmi Matematici 10/10 State-of-the-Art (Zero Breaking Changes)
- **ADAA 1° & 2° Ordine (`nonlinear_stages`):** Antiderivative Anti-Aliasing analitico (Parker et al., DAFx) con fallback di stabilità $|x_n - x_{n-1}| < 10^{-7}$ in `f64`.
- **Pitch-Shifting Polifonico (`pitch_shifter`):** Modalità `PolyphonicStudio` con Peak Phase-Locking verticale (Laroche & Dolson), separazione transiente/tonale con reset di fase e inviluppo formanti cepstrale.
- **FDN Reverb di Riferimento (`fdn_reverb`):** Diffusori Velvet-Noise/All-Pass, modulazione LFO asimmetrica incommensurabile e damping ZDF multi-banda.
- **Restauro MMSE-LSA (`spectral_restoration`):** Stimatore log-spettrale Ephraim-Malah per abbattimento del *musical noise*.
- **Fisica del Nastro (`tape_physics`):** Head-bump risonante dipendente da velocità (`7.5/15/30 ips`), gap-loss e auto-smagnetizzazione.
- **Oscillatori Band-Limited (`synth_engine`):** PolyBLEP e PolyBLAMP analitici in `f64`.
- **Audio 3D Continuo (`spatial_3d`):** Interpolazione sferica HRIR bilineare senza artefatti di commutazione.
- **Dinamica Dual-Stage (`component_models`):** Rilascio program-dependent a doppio condensatore accoppiato.

---

## Two-Tier Compressor Functional Standard (MAIN / ADVANCED)

Ogni suite di compressione (`greg_76`, `greg-a2a`, `greg-a3a`, `greg-child`, `greg_dbx_160`, `greg_dbx_165`, `greg_api_2500`, `greg-bus-comp`, …) espone i controlli organizzati in due sezioni formali, ereditabili da `plugin-support` e coerenti con `GUI_SPEC.md`:

### MAIN — Controlli Hardware-Stile (architettonici, processano il segnale)
Questa sezione replica i comandi fisici dell'unità di riferimento e influenza direttamente il percorso audio:

| Controllo | Tipo | Default | Range | Note |
|---|---|---|---|---|
| **Input** | Gain in ingresso (dB) | `0.0` | −24 … +24 dB | Guida il trasformatore/valvola di ingresso |
| **Threshold** | Soglia di compressione | −10 dBu | −20 … +10 dBu | Punto di attivazione del gain reduction |
| **Ratio** | Tasto rapporto | 2:1 | 1:1 … ∞:1 | Scelta del rapporto hardware |
| **Knee** | Morbidezza ginocchio | Hard | Hard / Soft | Geometria del ginocchio |
| **Attack** | Tempo di attacco | 1 ms | 0.03 … 30 ms | |
| **Release** | Tempo di rilascio | 1 s | 0.05 … 2.0 s | |
| **Makeup / Output Gain** | Guida in uscita | 0 dB | −20 … +20 dB | Tarato a 0 VU = −18 dBFS |
| **VU / GR Meter** | Misuratori | — | — | Ingresso, Uscita, Gain Reduction; 0 VU = −18 dBFS |

Tutti i controlli MAIN sono parametri esportati da `export_greg_plugin!` (licenza `GPL-3.0-or-later`) e rimangono attivi con bypass click-free e sample-rate dinamico (`initialize()` / `reset()`).

### ADVANCED — Controlli Moderni di Mixing (opzionali, paralleli al percorso MAIN)
Questa sezione aggiunge funzionalità da mixing moderno senza alterare il comportamento hardware di MAIN:

| Controllo | Tipo | Default | Range | Note |
|---|---|---|---|---|
| **Mix / Dry-Wet** | Parallelo fase-compensato | 100 % | 0 % … 100 % | 0 % = solo Dry, 100 % = solo Wet |
| **Sidechain HPF** | Filtro passa-alto sidechain | Off | Off / 20 Hz … 500 Hz | Simbolo filtro; esclude le basse dal rilevatore |
| **External Sidechain** | Sidechain esterno | Off | Off / On | Attiva l'ingresso aux sidechain |
| **Stereo Link** | Collegamento canali | 100 % Linked | 0 % Dual-Mono … 100 % Linked | |
| **Oversampling** | Anti-aliasing | 1x | 1x / 2x / 4x / 8x | Latenza esatta (0/15/22/25 campioni) compensata sul Dry |
| **Auto-Gain / Output Trim** | Guida automatica | Off | Off / On | Calibrato a 0 VU = −18 dBFS |

Il parametro **Mix Dry/Wet** compensa esattamente la latenza di oversampling (`Oversampler::latency_samples`) tramite `LatencyDelay` sul percorso Dry, evitando pettinature (comb filtering).

Il mix di output si applica sempre *dopo* il bypass crossfade (`BypassCrossfade`), quindi bypassato → Dry puro indipendentemente da Mix.

**Implementazione reference:** `plugins/greg_api_2500` (`mix_blend`, `external_sidechain`, `sc_filter`/`sc_freq`, `stereo_link`, `oversampling`, `makeup_gain`); `plugins/greg_dbx_160` / `greg_dbx_165` (`DynamicsExtendedParams` / `CommonChannelParams`).

**Stato di completamento per suite:** vedi `STATE.md` e `TODO.md`.


## Regola Topologia Canali Adiacenti (Stereo, Mid/Side, Surround & TrackSpec)
In `core-dsp` (`routing_matrix.rs` / `analog_summing.rs`), `ChannelFormat` e `TrackSpec` devono definire esplicitamente la mappa dei **canali fisicamente adiacenti** per il crosstalk (`AdjacentCrosstalkMatrix`) e il link di dinamica:
- **Mono (1ch):** nessun canale adiacente.
- **Stereo (2ch):** `0 <-> 1` (`L <-> R`).
- **Mid/Side (2ch):** `0 <-> 1` (`Mid <-> Side`).
- **LCR (3ch):** `0 <-> 2 <-> 1` (`L <-> C <-> R`).
- **Quad (4ch):** `0 <-> 1` (`L <-> R`) e `2 <-> 3` (`Ls <-> Rs`).
- **Surround 5.1 (6ch SMPTE: L, R, C, LFE, Ls, Rs):** `L <-> R`, `L <-> C <-> R`, `Ls <-> Rs`; canale `LFE` (indice 3) **sempre isolato** dal crosstalk.
- **Surround 7.1 (8ch SMPTE: L, R, C, LFE, Ls, Rs, Lrs, Rrs):** `L <-> R`, `Ls <-> Rs`, `Lrs <-> Rrs`; canale `LFE` (indice 3) **sempre isolato**.
- **Isolamento tra Tracce:** Nei plugin standard (`greg_76`, `greg-a2a`, ecc.) il crosstalk opera esclusivamente tra canali appartenenti alla stessa `TrackSpec`; solo in `greg_nl_mixer` opera anche tra strisce adiacenti del banco.

---

## Standard Universale Copia/Incolla Parametri & A/B Compare (`greg_gui_core`)
Ogni plugin della suite eredita automaticamente dalla barra superiore di `greg_gui_core` (eseguita interamente nel thread UI, zero I/O o allocazioni nel thread audio `process()`) i seguenti strumenti di workflow:
- **`A / B` Compare:** Doppio slot istantaneo in memoria UI per confrontare al volo due impostazioni sullo stesso plugin.
- **`Copy` / `Paste` Parametri (Cross-Instance & Cross-Plugin):** Serializza lo stato correnti di tutti i parametri (`MAIN` + `ADVANCED`) in JSON (`{ "param_id": value }`) nella clipboard condivisa (`~/.cache/analog-vibe/param_clipboard.json`). Il comando **`Paste`** ripristina tutti i parametri sullo stesso plugin e trasferisce automaticamente anche i parametri comuni (`threshold`, `ratio`, `attack`, `release`, `mix`, `sc_hpf`, `stereo_link`, `oversampling`) quando si incolla tra due plugin diversi della stessa famiglia (es. da `greg_76` a `greg-a2a` o da `g3` a `g8`).
- **`Save Default`:** Salva lo stato corrente come default utente permanente in `~/.config/analog-vibe/<plugin_id>.json` caricato esclusivamente in `initialize()`.

---

## Standard Universale Preset a File Singolo (`greg_gui_core`)
Tutti i plugin della suite condividono il **Preset Manager** integrato nella barra superiore di `greg_gui_core` (eseguito esclusivamente nel thread UI, zero I/O nel thread audio):
- **Un file per singolo preset:** Ogni preset è salvato come file JSON autonomo e condivisibile in `~/.config/analog-vibe/presets/<plugin_id>/<preset_name>.json` (affiancato ai preset factory integrati), contenente metadati (`plugin_id`, `author`, `category`) e mappa completa `{ "param_id": value }` (`MAIN` + `ADVANCED`).
- **Controlli Barra Superiore:** Selettore a tendina con frecce `<` / `>` per scorrimento rapido, tasto **`Save Preset`** (scrive il singolo file `.json` condivisibile) e tasto **`Open Folder`** per aprire direttamente la cartella dei preset dell'utente e facilitare lo scambio tra produttori.

---

## Nuovi Moduli Core-DSP (Task 2 — Re-export Completo & Estensioni)

Il modulo `core-dsp/src/lib.rs` ora ri-esporta tutti i 46 moduli di `core_dsp_modules/` tramite `pub use core_dsp_modules::*`, in aggiunta ai moduli singoli già esposti.

Tre nuove estensioni mirate per le suite future sono state aggiunte a `core-dsp`:

- **`core_dsp_modules::synth_engine::WavetableOscillator`** (`synth_engine/wavetable_oscillator.rs`): oscillatore Wavetable band-limited con tabelle mip-mappate (`NUM_LEVELS` di risoluzione, `TABLE_SIZE` campioni), morphing continuo tra due forme d'onda (`morph` 0.0–1.0), selezione automatica del livello mip basata sulla frequenza per evitare aliasing. Elaborazione interna `f64`, zero allocazioni in `process()`, `NaN`/`Inf` sanificati a `0.0`, `0.0 in → 0.0 out` a frequenza nulla.

- **`core_dsp_modules::PitchTracker`** (`pitch_shifter.rs`): rilevatore di frequenza fondamentale monofonico YIN (autocorrelazione deterministica su finestra) e pYIN (raffinazione iterativa), con estrattore di formanti tramite DFT di magnitudine su 1024 bin e peak-picking su picchi spettrali. Restituisce `440.0` come fallback su silenzio / nessun tono rilevato.

- **`core_dsp_modules::AutoPhaseAligner`** (`routing_matrix.rs`): allineatore di fase automatico che stima il ritardo tra segnale e riferimento tramite cross-correlazione su finestra mobile e applica correzione tramite coefficiente all-pass (`allpass_coef`). Zero allocazioni heap nel percorso real-time.


---

## Suddivisione Ecosistema: Analog-Vibe vs Digital-Vibe vs Mastering-Vibe

L'ecosistema Greg Audio (`core-dsp` + `greg_gui_core` + `clap-validator-host`) è organizzato in tre suite distinte per filosofia sonora e flusso di lavoro in studio:

### 1. `Analog-Vibe` (`~/analog-vibes`) — Hardware Modeling & Colore Analogico
* **Concetto:** Emulazione fisica e circuitale di macchine da studio classiche (valvole termoioniche, trasformatori con isteresi magnetica, induttori, stadi FET/Opto/VCA/Vari-Mu, console e registratori a nastro) con dispersione dei componenti (`analog_variance`), alimentazione (`psu_sag`) e sovracampionamento ADAA1/ADAA2.
* **Catalogo (59 Plugin tra implementati e pianificati):**
  * *Compressori Hardware (20):* `greg_76`, `greg_a2a`, `greg_a3a`, `greg_child`, `greg_bus_comp`, `greg_160`, `greg_165`, `greg_2500`, `greg_sr22`, `greg_225l`, `greg_t25`, `greg_525`, `greg_527`, `greg_529`, `greg_2254_comp`, `greg_4000_dyn`, `greg_32c_comp`, `greg_vari_mu_comp`, `greg_xpress_comp`, `greg_doublewide`.
  * *EQ & Preamp da Banco / Serie 500 (15):* `greg_eqp1a`, `greg_4000_pre`, `greg_292_242_eq`, `greg_1073_pre`, `greg_1073_1081_eq`, `greg_512_pre`, `greg_550_560_eq`, `greg_32c_pre`, `greg_32c_eq`, `greg_massive_eq`, `greg_gama_pre`, `greg_redblue_pre`, `greg_12428_pre`, `greg_air_eq`, `greg_tape_500`.
  * *Saturatori & Coloratori Analogici (6):* `greg_tape`, `greg_tube_drive`, `greg_xfmr_box`, `greg_multiband_sat`, `greg_wavefolder_clip`, `greg_diode_sat`.
  * *Console & Channel Strip (18):* `greg_nl_ch`, `greg_nl_mixer`, `greg_bay` + 15 Channel Strip (`greg_1073_strip` .. `greg_jh500_strip`).

### 2. Concetto & Architettura `Digital-Vibe` (`~/Documenti/digital-vibes`) — Precisione Chirurgica & Sound Design `f64`
* **Concetto:** Processori audio puramente digitali in doppia precisione `f64`, privi di qualsiasi emulazione analogica, rumore di fondo o saturazione parassita non richiesta. Progettati per massima trasparenza chirurgica, controllo dinamico/spettrale, spazializzazione 3D, pitch-shifting polifonico phase-locked senza artefatti e sound design creativo.
* **Catalogo Completo (31 Plugin):**
  * *EQ & Dinamica Chirurgica (11):* `greg_surgical_eq`, `greg_lin_eq`, `greg_resonance_killer_eq` (1..15 bande + Band Solo), `greg_deharsh`, `greg_de_esser`, `greg_limiter`, `greg_lin_comp`, `greg_multiband_comp`, `greg_gate`, `greg_split_dyn`, `greg_trans_mono` & `greg_trans_multi`.
  * *Pitch, Voce & Drum Trigger (4):* `greg_harmonizer` (4 voci indipendenti Phase-Locked COLA + Formant Preservation + scale `music_theory.rs` / MIDI + Micro-Pitch Doubler + Ducking), `greg_pitch_clean`, `greg_pitch_formant`, `greg_trigger` (multi-layer + mini-editor per layer).
  * *Spazio, Riverberi & Multi-Delay (4):* `greg_space` (3D/FDN), `greg_ir_reverb` (`partitioned_convolver`), `greg_delay_studio` (8 motori: Pure Digital, Dual/Ping-Pong, 8-Tap Pattern, BBD, Multi-Head Tape Echo, Diffusion Cloud, Shimmer Pitch-Delay, Reverse/Freeze + filtri ZDF nel feedback + Ducking), `greg_pingpong`.
  * *Modulazioni Studio & Sound Design (6):* `greg_mod_studio` (Through-Zero Flanger, Tri-Chorus 3–6 voci, Multi-Stage Phaser 2–24 poli, Rotary Doppler, Rhythmic Tremolo & Auto-Panner), `greg_bitcrusher` (`greg_destroyer`: 1–24 bit, Sample-Rate Reducer, Jitter, TPDF/Noise-Shaped Dither), `greg_freq_shifter` (Hilbert + Ring Mod), `greg_granular` (Granular Cloud & Spectral Freeze), `greg_vocoder` (16–32 bande), `greg_filter_motion` (Auto-Wah & Morphing Formant).
  * *Immagine Stereo, Fase & Utility `f64` (6):* `greg_phase`, `greg_remic` (Auto-Align multi-microfono), `greg_ms_encoder`, `greg_ms_decoder`, `greg_stereo_imager` (Multiband Width + Mono-Maker + Haas).

### 3. `Mastering-Vibe` (`~/Documenti/mastering-vibes`) — Mastering, Restauro Audio & Metering
* **Concetto:** Strumenti di chiusura, analisi broadcast/streaming ITU-R BS.1770-4, simulazione di ascolto in studio/ambiente e restauro chirurgico non distruttivo.
* **Catalogo (15 Plugin):**
  * *Restauro Audio (5):* `greg_de_intersample_clipper` (rimozione clip, click, pop e picchi intersample True-Peak ISP 4x/8x con `Delta / Listen Diff`), `greg_denoiser`, `greg_declipper`, `greg_dehummer`, `greg_declicker`.
  * *Mastering Enhancer (6):* `greg_sub_synth`, `greg_harmonic_bass`, `greg_low_enhancer`, `greg_air_exciter`, `greg_exciter`, `greg_dynamic_tilt`.
  * *Metering & Simulazione Ascolti (4):* `greg_master_meter`, `greg_scope_analyzer`, `greg_tonal_balance`, `greg_speaker_sim` (32 Diffusori x 10 Ambienti + SPL/Codec/Noise Check).

## Layout System (Option B — Decentralized)

### Philosophy
Each plugin owns its **LayoutProvider** implementation. The core **does NOT** maintain a global catalog of layout IDs. A plugin registers itself under a unique name (e.g., `"greg-nl-mixer"`, `"greg-tape"`, `"greg-fet-comp"`). When the host creates an editor instance, it asks the plugin for its `LayoutCtx` and builds the UI from the plugin-provided primitives.

### LayoutCtx — Public API (constrained)
The `LayoutCtx` exposed by the host contains **only** these methods:

```rust
pub struct LayoutCtx {
    pub toolbar(): Toolbar,
    pub channel_column(): ChannelColumn,
    pub adv_panel(): AdvancedPanel,
    pub preset_browser(): PresetBrowser,
    pub knobs(): KnobRegistry,
    pub meters(): MeterRegistry,
}

impl LayoutCtx {
    fn build(
        &self,
        ctx: &LayoutCtxBase,
        params: &ParamSnapshot,
        bands: &[BandSpec],
    ) -> View {
        // Constructs MAIN + ADVANCED + toolbar + preset browser based on plugin-specific config.
        // All heavy work stays off the audio thread; only final View creation runs on the GUI thread.
    }
}
```

### Primitive Widget Types
- `Toolbar`: A/B, Copy/Paste, Save Default, Preset Browser, level/GR indicators.
- `ChannelColumn`: meter + pan + mute/solo/fader.
- `AdvancedPanel`: Transformer/Iron%, Analog Drift, PSU Sag/Overdrive, spatial, etc.
- `PresetBrowser`: swatch theme selector.
- `KnobRegistry`: RotaryKnob, ToggleSwitch, EnumSwitch, DropdownSelect, DualKnob, BipolarDetent...
- `MeterRegistry`: AnalogVuMeter, LedPeakMeter, GainReductionMeter...

All widget implementations live inside each plugin's `editor.rs`. The core never sees concrete widgets; it only receives the composed `View`.

### Presets as Composition Templates
A plugin supplies a small JSON template (or Rust struct) defining which primitives to enable/disable and their parameters. Example for `greg-nr-compander`:

```json
{
  "layout": "encode",
  "params": { "type": "Type A (4-Band)", ... },
  "bands": [{ "name": "band1", "freq": 200Hz }, ...]
}
```

The host merges these into `LayoutCtx::build(...)` → `Vec<Box<dyn Widget>>`.

### Dynamic Band Support
EQ/multiband modules expose `Vec<Band>` allocated at runtime. The core treats `channel_count()` as dynamic; no fixed-size arrays. `process()` loops over `0..channel_count()`.

### Zero-Alloc Audio Thread
All buffer processing remains pure `f64` in the audio thread. Only the final `View` construction (which may allocate `Vec<Box<dyn Widget>>`) happens on the GUI thread, outside the audio loop.

### Migration Tasks
- Add `LayoutProvider` trait to `lib.rs`.
- Implement `create_greg_editor_full` returning `(GuiTheme, SurfaceMaterial)` per plugin.
- Replace stub `editor.rs` calls with `plugin_layout.provider().build(...)`.
- Update `knobs.rs` re-exports to include missing widgets.
- Ensure `cargo test --offline -p greg_gui_core` PASS and `scripts/check_architecture.sh` verifies layout completeness.

### Acceptance Criteria
- Every plugin has a working `LayoutProvider` and a `build()` method.
- No hardcoded layout IDs in core; all IDs are strings provided by plugins.
- Zero `.unwrap()`/`.expect()`/alloc/panic in audio path.
- `cargo clippy --workspace -D warnings` 0 warning across gui crate.
- `examples/preview.rs --all-plugins` renders without panic.

---


## Spatial & Reverb Engines (`Mono-to-Stereo` / `Mono-to-Surround` `1..=8 in -> 2..=8 out`)
- I processori spaziali (riverberi FDN, delay stereo/ping-pong, chorus/dimension, spatializer 3D) usano un `SpatialEngine` (`rlib`, `f64`, zero-alloc, `#![forbid(unsafe_code)]`, `0.0 -> 0.0`) con matrice FDN decorrelata N-in -> M-out.
- In `plugin-support/src/lib.rs`, `SPATIAL_IO_LAYOUTS` dichiara esplicitamente sia i layout simmetrici (`1->1`, `2->2`, `6->6`, `8->8`) sia i layout asimmetrici **`Mono -> Stereo` (`1 in -> 2 out`)** e **`Mono -> 5.1 / 7.1` (`1 in -> 6/8 out`)**, generando uscite realmente decorrelate (mai semplice copia `L = R`) e rispettando l'isolamento del canale `.1 LFE`.

## Architettura "Plugin del Plugin" & Moduli Componibili (`ChannelStageModule` / `.gstrip.toml`)
- **Perimetro di applicazione:** I plugin dedicati a singola macchina restano compatti e monolitici nel loro `MonoEngine` (`rlib`), mentre **`greg_nl_ch`**, **`greg_nl_mixer`**, i canali della **DAW** e la suite **`Creative-Vibe`** adottano il modello **"plugin del plugin"** (telaio modulare dove l'utente può scegliere, mescolare e scambiare il carattere dei singoli stadi DSP).
- **Contratto DSP (`ChannelStageModule` & `ChannelStripProfile`):** Ogni stadio (`Preamp`, `EQ`, `Dinamica`, `Saturazione/OutputColor`) implementa un'interfaccia `f64` real-time safe (`#![forbid(unsafe_code)]`, zero allocazioni sul thread audio, `0.0 -> 0.0`), configurabile tramite profili dichiarativi **`.gstrip.toml` / `.json`** salvabili, versionabili e condivisibili anche da terzi senza ricompilare i binari.


---

## Motore Vettoriale Sinusoidale + Transienti + Residuo (`vector_sms` in `core-dsp`)
- **`VectorSmsEngine` (`core_dsp_modules::vector_sms`):** Motore `f64` real-time safe (`#![forbid(unsafe_code)]`, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`) basato su scomposizione vettoriale continua (*Sinusoidal + Transient + Residual Modeling*):
  1. **Tracciamento Traiettorie Armoniche (`PartialTrack`):** Estrazione ed evoluzione continua nel tempo di `[frequenza(t), ampiezza(t), fase(t)]` per ogni parziale armonica con interpolazione cubica di fase per time-stretch (`0.25x .. 4.0x`) e pitch-shift (`-24 .. +24 semitoni`) senza effetto acquatico (*phasiness*).
  2. **Preservazione Formanti & Transienti:** Disaccoppiamento dell'inviluppo formantico dalla trasposizione + separazione dei vettori impulsivi (*Transient*) e del residuo stocastico (*Noise*) affinché gli attacchi restino nitidi al millisecondo senza *pre-echo*.
  3. **Destinazioni:** Utilizzato sia dal plugin dedicato **`Greg Vector Pitch` (`greg_vector_pitch`, `Digital-Vibe`)** sia dal time-stretch non distruttivo delle regioni audio in **`AI-Native-DAW` (`transport_timeline`)**.

---

## Libreria Condivisa Tabelle Continue Multi-Risoluzione (`crates/greg-continuous-lut` — `rlib`)
- **Obiettivo:** Fornire a tutti gli engine e wrapper della suite un motore `rlib` riusabile (`#![forbid(unsafe_code)]`, `f64`, zero allocazioni in `process()`, `0.0 -> 0.0` esatto) basato su tabelle continue multi-risoluzione ultra-fitte intorno allo `0.0` (`-60 .. -120 dBFS`) con interpolazione cubica Hermite a 4 punti e anti-cancellazione numerica (`|dx| < 1e-7`).
- **Componenti Principali:**
  - `ContinuousCurveLut`: tabelle precalcolate delle antiderivate prima `F1(x)` e seconda `F2(x)` per curve `TanhSymmetric`, `TriodeAsymmetric`, `PentodeWarm`, `TransformerCore` e `DiodeClipper`.
  - `SmartStageProcessor`: API unificata (`process_sample`, `process_block`) priva di jitter sub-zero e sanificata contro `NaN`/`Inf`.

---

## Libreria di Composizione Visiva e Conoscenza Grafica (`crates/greg-ui-layout` — `rlib`)

Crate dedicato, totalmente separato da `core-dsp` e dal thread audio reale, che racchiude la conoscenza completa del design industriale e grafico professionale per tutta la suite plugin e la futura DAW.

- **Garanzie real-time e sicurezza:** `#![forbid(unsafe_code)]`, zero `.unwrap()`/`.expect()`, zero allocazioni heap e zero lock sul thread audio, silenzio/niente stato DSP. Dipendenze std-only.
- **Gestione livelli e Z-Order PNG (`LayerStack` / `RenderLayer` / `ZOrder`):** stack ordinato `BasePanel (0) -> SilkscreenScales (1) -> HardwareBezels (2) -> DynamicNeedlesGraphs (3) -> InteractiveControls (4) -> TypographyReadouts (5) -> AdvModalOverlay (6)`. `LayerStack::validate_z_order` valida automaticamente che: (a) gli `ZOrder` siano strettamente crescenti e senza duplicati, (b) nessuno strato superiore venga coperto da uno sfondo opaco inferiore (eccetto lo sfondo di base `BasePanel`). `Rect` modella i bounds in pixel con test di contenimento e area.
- **Scienza del design e grammatiche (`DesignGrammar`):**
  - `AnalogIndustrial`: griglia `4/8 px`, margine viti rack `36 px`, gerarchia manopole primarie `68–84 px` vs secondarie `52–62 px`, legge di Fitts (`>= 44 px` controlli primari), allineamento ottico assi, luce `120°`.
  - `WaWabiSabi`: spazio negativo *Ma (間)* imposto matematicamente (`45%..60%` area libera su Washi/Sumi-e), asimmetria *Fukinsei*, accento Rosso Mattone *Urushi* (`#C8523B`, `<= 5%` area), zero cornici chiuse (solo angoli `⌜` `⌟`).
  - `MinimalStudio`: gerarchia tipografica a 4 livelli con cifre tabulari monospace e contrasto riposante.
- **Enciclopedia archetipi (`PanelArchetype` — 0 marchi commerciali):** `FetFastLimiter2U`, `OptoTubeLeveler2U`, `VariMuDual3U`, `VcaBusComp1U`, `PassiveProgramEq2U`, `ConsoleStrip500`, `ReelToReelTape3U`, `ConsoleChannelStrip`, `SurgicalSpectrumEq`, `MultibandRack`, `Spatial3DRadar`, `PadSampler4x4`, `ModularSynthFlow` più le viste DAW (`DawTransportBar`, `DawArrangeTimeline`, `DawMixerConsole`, `DawPianoRoll`). Ogni archetipo espone nome, dimensioni default, grammatica suggerita e stack di livelli tipico.
- **Calcolo dimensione finestra e revisore (`WindowSpec`, `auto_fit_width`, `auto_fit_height`, `DesignCritiqueAuditor`):** `auto_fit_width` calcola la larghezza ottimale (controlli + margini, arrotondato alla griglia 8 px, mai inferiore al default dell'archetipo) per evitare tagli laterali. `DesignCritiqueAuditor` esegue su `#[test]` i controlli di overlap, bounds, gerarchia ZOrder, spazio negativo *Ma* e integrità dell'intestazione PNG.
- **Test e qualità:** 27 unit test (tutti PASS), `cargo clippy --all-targets -- -D warnings` → 0 warning.

### Integrazione sul pilota `Greg 1176 FET` (`plugins/greg_fet_comp`)
- **Fix riapertura finestra:** la cache delle `ImageId` (`TextureStore` in `crates/greg_gui_core/src/texture_skin.rs`) è ora associata all'istanza dell'editor (`Arc<TextureStore>` per-istanza) attraverso `PanelBg`, `TexturedKnob`, `TexturedVuMeter`, `TexturedToggle`, `PushBankButton` e helper `draw_*`, invece del `OnceLock` globale che invalidava le texture quando Reaper chiude e riapre la GUI.
- Aggiunto `create_greg_editor_with_params_sized(..., window_size: (u32, u32))` per finestre a dimensione esplicita (affianca `create_greg_editor_full` a `820×360`).
- L'editor `Greg 1176 FET` adotta `greg-ui-layout`: finestra `820 × 360 px` calcolata con `auto_fit_width(PanelArchetype::FetFastLimiter2U, ...)`, margini sinistro/destro `36 px` pieni, colonna centrale `Ratio`+`Revision` compatta in `VStack` da `150 px`, tutti i controlli e la scritta `INPUT` interamente dentro il pannello con zero tagli.
- Verifiche: `cargo test --offline -j 3 -p greg-ui-layout -p greg_gui_core` → **61 PASS, 0 failed**; `cargo clippy --offline -j 3 -p greg-ui-layout -p greg_gui_core -p greg_fet_comp --all-targets -- -D warnings` → **0 warning**; `cargo build --release -j 3 -p greg_fet_comp` PASS, `.so` installato in `~/.clap/Analog-vibe/greg_fet_comp.clap`. DSP e `tools/clap-signal-host` NON toccati.
