# Greg Audio UI Design Document

**Version:** 1.0 (2026)
**Author:** Particle-1, Lead UI/UX Product Designer
**Property:** Greg Audio (Alberto Gregorio Ferraris)
**Style:** Hardware Moderno Piatto 2D Ibrido (Analog Vintage Pastello + Pulizia Digitale)
**Palette:**
- Panel Base: `#1A1D23`
- Panel Alto: `#20232A`
- Crema: `#E8DCC8`
- Salvia: `#A8B5A0`
- Pesca: `#D4A373`
- Lavanda: `#B8B0C8`
- Testo: `#E5E1D8`
- Accento Primario: `#E5A93B` (ambra)
- Accento Secondario: `#3BC7E5` (ciano)

**Font:** Inter/Roboto/IBM Plex Sans (geometrico sans)
**Grid:** 8px
**Knob Sizes:**
- Large: 64px (64px diameter, 14px border, 3px indicator)
- Medium: 48px (48px diameter, 14px border, 3px indicator)
- Small: 32px (32px diameter, 14px border, 2px indicator)

**Visual Rules:**
- No finto 3D, no wood-panel kitsch, no glassmorphism, no neon
- Bipolari con tacca a ore 12, zero a ore 12
- EQ a colonne verticali per multi-band plugin
- Meter GR centrale sotto i parametri principali (120×40px)
- Nessun marchio registrato in UI (solo `greg_*` nomenclature)

## 1. Plugin Design Guidelines

### 1.1 Universal Top Bar
- A/B Compare Toggle
- Copy / Paste Parameters
- Save Default Preset
- Preset Browser (load/save/remove)
- Input/Output level indicators & GR real-time meter

### 1.2 Mandatory Host Parameters (All Dynamic Processors)
- `SC Source` (Input / Sidechain / External)
- `SC Listen` (monitor sidechain)
- `SC HPF / LPF / Bell` (filtri sidechain)
- `Channel Mode` (Stereo Link / Dual Mono / Mid-Side)
- `Mix` (dry/wet)
- `Channel Setup` (Auto + Mono..7.1)

### 1.3 MAIN Parameters (Essential Mixing Controls)
- **Large (64px)** or **Medium (48px)** knobs
- Bipolar con 12 o'clock detent (center = default)
- Apply to: input gain, output gain, ratio, attack/release, threshold, makeup gain

### 1.4 ADVANCED Parameters (Internal Trims, Drift, Crosstalk, etc.)
- **Small (32px)** knobs or dropdown menus
- Include: Channel Setup, SC Source/Listen/HPF/LPF/Bell, Channel Mode, Mix, Oversampling, Hysteresis, Internal Dither, Phase Mode

## 2. Plugin-by-Plugin Design Specification

### 2.1 greg_76 — FET Compressor (rev A/D/E/F + All-Buttons)
- **Archetype:** RackCompressor
- **MAIN:**
  - Input Gain (Large)
  - Output Gain (Large)
  - Attack (Large)
  - Release (Large)
  - Ratio (Medium)
- **ADVANCED:**
  - Revision (Medium)
  - All-Buttons Mode (Toggle)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
  - Meter Calibration (Small)
- **Metering:** IN, OUT (no GR)
- **Layout:** Vertical layout, meter at top, knobs in 2 columns

### 2.2 greg-a2a — Optical Compressor (Silverface/Vintage)
- **Archetype:** PassiveTubeEq
- **MAIN:**
  - Input Gain (Large)
  - Output Gain (Large)
  - Peak Reduction (Large)
- **ADVANCED:**
  - Tube Cell (Medium)
  - HF Emphasis (Medium)
  - VU Meter Calibration (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT (no GR)
- **Layout:** Single column, large knobs for gain, medium for ratio

### 2.3 greg-a3a — Optical Compressor + Discrete Preamp
- **Archetype:** PassiveTubeEq
- **MAIN:**
  - Input Gain (Large)
  - Output Gain (Large)
  - Peak Reduction (Large)
- **ADVANCED:**
  - Preamp Stage (Medium)
  - Tube Cell (Medium)
  - HF Emphasis (Medium)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT (no GR)
- **Layout:** Dual column (gain on left, ratio on right)

### 2.4 greg_2500 — VCA Bus Compressor (Mix/Blend, THRUST)
- **Archetype:** RackCompressor
- **MAIN:**
  - Input Gain (Large)
  - Output Gain (Large)
  - Ratio (Medium)
  - Attack (Large)
  - Release (Large)
- **ADVANCED:**
  - Mix (Medium)
  - THRUST (Medium)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT, GR (central)
- **Layout:** 3-column layout with meter centered

### 2.5 greg-bus-comp — VCA Bus Compressor (SSL-style)
- **Archetype:** RackCompressor
- **MAIN:**
  - Input Gain (Large)
  - Output Gain (Large)
  - Ratio (Medium)
  - Attack (Large)
  - Release (Large)
- **ADVANCED:**
  - Sidechain HPF (Small)
  - Sidechain Tilt (Small)
  - Internal Crosstalk (Medium)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT, GR (central)
- **Layout:** Wide layout with meter centered

### 2.6 greg-child — Vari-Mu Compressor (Stereo/Mono)
- **Archetype:** RackCompressor
- **MAIN:**
  - Input Gain (Large)
  - Output Gain (Large)
  - Ratio (Medium)
  - Attack (Large)
  - Release (Large)
- **ADVANCED:**
  - Stereo Link (Toggle)
  - Dual Mono (Toggle)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT, GR (central)
- **Layout:** Dual meters (L/R) with central GR

### 2.7 greg_160 — VCA Compressor (VU/160X/160A)
- **Archetype:** RackCompressor
- **MAIN:**
  - Input Gain (Large)
  - Output Gain (Large)
  - Ratio (Medium)
  - Attack (Large)
  - Release (Large)
- **ADVANCED:**
  - Mode (Dropdown)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT (no GR)
- **Layout:** Single column, large knobs

### 2.8 greg_165 — VCA Compressor (165/165A, PeakStop Limiter)
- **Archetype:** RackCompressor
- **MAIN:**
  - Input Gain (Large)
  - Output Gain (Large)
  - Ratio (Medium)
  - Attack (Large)
  - Release (Large)
- **ADVANCED:**
  - PeakStop Mode (Dropdown)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT, GR (central)
- **Layout:** Wide layout with meter centered

### 2.9 greg-gate — Noise Gate & Downward Expander
- **Archetype:** RackCompressor
- **MAIN:**
  - Threshold (Large)
  - Range (Medium)
  - Attack (Large)
  - Release (Large)
  - Makeup (Large)
- **ADVANCED:**
  - Sidechain HPF (Small)
  - Sidechain Tilt (Small)
  - Hysteresis (Medium)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT (no GR)
- **Layout:** Single column, large knobs

### 2.10 greg-limiter — True-Peak Limiter (Lookahead)
- **Archetype:** RackCompressor
- **MAIN:**
  - Threshold (Large)
  - Ceiling (Medium)
  - Attack (Large)
  - Release (Large)
  - Lookahead (Medium)
- **ADVANCED:**
  - Oversampling (Small)
  - Lookahead Tilt (Small)
  - Internal Dither (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT, GR (central)
- **Layout:** Wide layout with meter centered

### 2.11 greg-eqp1a — Passive Tube EQ (Pultec-style)
- **Archetype:** PassiveTubeEq
- **MAIN:**
  - Low Shelf Freq (Medium)
  - Low Shelf Gain (Medium)
  - High Shelf Freq (Medium)
  - High Shelf Gain (Medium)
  - Tilt (Large)
- **ADVANCED:**
  - Low Shelf Q (Small)
  - High Shelf Q (Small)
  - Internal Noise Floor (Small)
  - Calibration Offset (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT (no GR)
- **Layout:** Vertical columns for each band

### 2.12 greg-surgical-eq — Surgical EQ (8-Band Multi-Band)
- **Archetype:** ParametricEqRack
- **MAIN:**
  - 8 Vertical Columns (Large)
  - Each column: Freq (Large), Gain (Large), Q (Medium), Type (Medium)
- **ADVANCED:**
  - Band Shape (Small)
  - M/S Balance per Band (Small)
  - Dynamic EQ Threshold per Band (Small)
  - Auto-Gain Compensation per Band (Small)
  - Internal Dither (Small)
  - Oversampling (Small)
  - Phase Mode (Small)
- **Metering:** IN, OUT, Spectro (central)
- **Layout:** 8 vertical columns, meter centered below

### 2.13 greg_air_eq — Air/Presence EQ
- **Archetype:** ParametricEqRack
- **MAIN:**
  - Sub-Bass Freq (Large)
  - Sub-Bass Gain (Large)
  - Air Freq (Large)
  - Air Gain (Large)
  - Presence Freq (Large)
  - Presence Gain (Large)
- **ADVANCED:**
  - Air Curve Shape (Small)
  - Sub-Bass Curve (Small)
  - Internal Saturation Mix (Small)
  - High-Frequency Roll-off (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT (no GR)
- **Layout:** 3 vertical columns (Sub-Bass, Presence, Air)

### 2.14 greg_console_eq — Console Channel EQ
- **Archetype:** ParametricEqRack
- **MAIN:**
  - 4 Vertical Columns (Large)
  - Each column: Freq (Large), Gain (Large), Q (Medium), Type (Medium)
- **ADVANCED:**
  - Band Interaction (Small)
  - Phase Shift Compensation (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT (no GR)
- **Layout:** 4 vertical columns, meter centered below

### 2.15 greg_tilt_eq — Tilt EQ
- **Archetype:** PassiveTubeEq
- **MAIN:**
  - Tilt Freq (Large)
  - Tilt Gain (Large)
  - Pivot Freq (Medium)
  - Pivot Gain (Medium)
- **ADVANCED:**
  - Low Shelf Q (Small)
  - High Shelf Q (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT (no GR)
- **Layout:** Dual column layout

### 2.16 greg-ms-encoder / greg-ms-decoder — M/S Matrix
- **Archetype:** SpatialAndUtility
- **MAIN:**
  - Width (Large)
  - Balance (Medium)
  - Mono Mix (Medium)
- **ADVANCED:**
  - Phase Alignment (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT, Correlation (central)
- **Layout:** Single column, large width knob

### 2.17 greg-phase — Phase/Polarity Corrector
- **Archetype:** SpatialAndUtility
- **MAIN:**
  - Phase Rotate (Large)
  - Polarity Invert (Toggle)
  - Delay Align (Medium)
- **ADVANCED:**
  - All-Pass Order (Small)
  - Phase Link Mode (Dropdown)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT, Phase Correlation (central)
- **Layout:** Single column, large phase rotate knob

### 2.18 greg_nl_ch — Channel Strip (Neve/SSL/API emulation)
- **Archetype:** ChannelStripVertical
- **MAIN:**
  - Preamp Gain (Large)
  - HPF Freq (Large)
  - HPF Slope (Medium)
  - EQ Bands: 4 vertical columns (Freq Large, Gain Large, Q Medium)
  - Compressor: Threshold (Large), Ratio (Medium), Attack (Large), Release (Large), Makeup (Large)
  - Gate: Threshold (Large), Range (Medium), Attack (Large), Release (Large)
  - Pan (Large)
  - Fader (Large)
- **ADVANCED:**
  - Preamp Saturation (Small)
  - Transformer Model (Dropdown)
  - EQ Interaction (Small)
  - Compressor Sidechain HPF (Small)
  - Compressor Sidechain Tilt (Small)
  - Gate Hysteresis (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT, GR (central), VU (post-fader)
- **Layout:** Full channel strip vertical flow

### 2.19 greg_nl_mixer — Summing Mixer
- **Archetype:** ConsoleMixer
- **MAIN:**
  - 16 Channels: Gain (Medium), Pan (Medium), Mute/Solo (Toggle)
  - Master Fader (Large)
  - Stereo Width (Large)
- **ADVANCED:**
  - Channel Crosstalk (Small)
  - Internal Summing Headroom (Small)
  - Saturation per Channel (Small)
  - Channel Setup per Channel (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** 16 Channel Meters + Master Meter (IN/OUT)
- **Layout:** Console-style horizontal channel strips

### 2.20 greg_bay — Patch Bay
- **Archetype:** SpatialAndUtility
- **MAIN:**
  - Patch Canvas (4 slots, drag cables)
  - Preset Browser
- **ADVANCED:**
  - Normalization Mode (Dropdown)
  - Cable Delay Compensation (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** Input/Output per patch point
- **Layout:** Patch canvas with preset sidebar

### 2.21 greg_space — Reverb/Ambience
- **Archetype:** SpatialAndUtility
- **MAIN:**
  - Decay Time (Large)
  - Pre-Delay (Large)
  - Mix (Large)
  - Room Size (Large)
  - Damping (Medium)
  - Width (Medium)
- **ADVANCED:**
  - Early Reflections Level (Small)
  - Late Reflections Level (Small)
  - Modulation Depth (Small)
  - Modulation Rate (Small)
  - Internal Diffusion (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT (no GR)
- **Layout:** Large knobs in 2 rows

### 2.22 greg_tape — Tape Machine (Tube/Discrete/Cassette)
- **Archetype:** TapeMachine
- **MAIN:**
  - Input Drive (Large)
  - Output Trim (Large)
  - Bias (Large)
  - Saturation (Large)
  - Wow/Flutter (Medium)
  - Asperity (Medium)
- **ADVANCED:**
  - Machine Type (Dropdown: Tube/Discrete/Cassette)
  - Formula (Dropdown: 456/900/GP9/Chrome)
  - Azimuth (Small)
  - NrCompander Mode (Dropdown)
  - Internal Crosstalk (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT, VU (calibrated)
- **Layout:** Large knobs in 2 rows, dropdowns at bottom

### 2.23 greg_meter — Meter Suite
- **Archetype:** SpatialAndUtility
- **MAIN:**
  - Loudness LUFS (Momentary/Short-Term/Integrated)
  - LRA
  - True-Peak dBTP
  - Target Line
- **ADVANCED:**
  - Meter Ballistics (Dropdown)
  - Scale Range (Dropdown)
  - Calibration Offset (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** Loudness LUFS, Phase Correlation, Goniometer, Spectrum
- **Layout:** Multi-meter vertical stack

### 2.24 greg_spectrum — High-Res Spectrum Analyzer
- **Archetype:** SpatialAndUtility
- **MAIN:**
  - Spectrum Display (Pre/Post)
  - Resolution (1024-8192)
  - Slope Tilt
  - Peak Hold
- **ADVANCED:**
  - Window Type (Dropdown)
  - Overlap Factor (Small)
  - Averaging Time (Small)
  - Sonogram/Waterfall Mode (Toggle)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** Spectrum + Sonogram
- **Layout:** Full-width spectrum with controls at bottom

### 2.25 greg_oscilloscope — Oscilloscope & Transient View
- **Archetype:** SpatialAndUtility
- **MAIN:**
  - Timebase (Large)
  - Trigger Level (Large)
  - Trigger Slope (Medium)
  - Persistence (Medium)
- **ADVANCED:**
  - XY Mode (Toggle)
  - Lissajous Display (Toggle)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** Waveform + Lissajous
- **Layout:** Full-width scope with controls at bottom

### 2.26 greg_panner — Spatial 3D Panner & Surround Radar
- **Archetype:** SpatialAndUtility
- **MAIN:**
  - Azimuth (Large)
  - Elevation (Large)
  - Distance (Large)
  - Spread (Medium)
- **ADVANCED:**
  - Format (Dropdown: 5.1/7.1/Ambisonics)
  - Divergence (Small)
  - Height Gain (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** Radar Map + Level Meters
- **Layout:** 3D radar center, knobs on sides

### 2.27 greg_acoustic — Acoustic Room Geometry Canvas
- **Archetype:** SpatialAndUtility
- **MAIN:**
  - Room Dimensions (Large)
  - Material Absorption (Medium)
  - Source Position (Large)
  - Listener Position (Large)
- **ADVANCED:**
  - Ray Tracing Order (Dropdown)
  - Air Absorption (Small)
  - Diffraction Model (Dropdown)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** RT60, Frequency Response, Impulse Response
- **Layout:** Canvas center, controls on sides

## 3. App Projects (Standalone Applications)

### 3.1 greg_drums — Drum Channel Strip
- **Archetype:** ChannelStripVertical
- **MAIN:**
  - Preamp Gain (Large)
  - HPF (Large)
  - 4-Band EQ (Vertical columns)
  - Compressor: Threshold, Ratio, Attack, Release, Makeup (Large/Medium)
  - Gate: Threshold, Range, Attack, Release
  - Transient Shaper: Attack, Sustain (Large)
  - Pan (Large), Fader (Large)
- **ADVANCED:**
  - Drum Type Presets (Dropdown)
  - Transformer Model (Dropdown)
  - Saturation Mix (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT, GR, VU
- **Layout:** Full channel strip with transient shaper

### 3.2 greg_bass — Bass Channel Strip
- **Archetype:** ChannelStripVertical
- **MAIN:**
  - Preamp Gain (Large)
  - HPF (Large)
  - 3-Band EQ (Vertical columns)
  - Compressor: Threshold, Ratio, Attack, Release, Makeup (Large/Medium)
  - Saturation: Drive, Tone, Mix (Large)
  - Sub Enhancer: Freq, Gain (Large)
  - Pan (Large), Fader (Large)
- **ADVANCED:**
  - Amp Sim Model (Dropdown)
  - Cabinet Sim (Dropdown)
  - Sub Harmonic Generator (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT, GR, VU
- **Layout:** Full channel strip with sub enhancer

### 3.3 greg_guitar — Guitar Channel Strip
- **Archetype:** ChannelStripVertical
- **MAIN:**
  - Preamp Gain (Large)
  - HPF (Large)
  - 4-Band EQ (Vertical columns)
  - Compressor: Threshold, Ratio, Attack, Release, Makeup (Large/Medium)
  - Amp Sim: Gain, Tone, Master (Large)
  - Cabinet Sim: Mic, Position, Mix (Medium)
  - Modulation: Rate, Depth, Mix (Medium)
  - Pan (Large), Fader (Large)
- **ADVANCED:**
  - Amp Model (Dropdown)
  - Cabinet Model (Dropdown)
  - Mic Model (Dropdown)
  - Room Reverb (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT, GR, VU
- **Layout:** Full channel strip with amp/cab/mod sections

### 3.4 greg_analog_xover — Analog Crossover
- **Archetype:** ParametricEqRack
- **MAIN:**
  - 4 Bands: Freq (Large), Slope (Large), Polarity (Toggle)
  - Solo/Mute per Band (Toggle)
  - Master Level (Large)
- **ADVANCED:**
  - Filter Type per Band (Dropdown)
  - Phase Alignment per Band (Small)
  - Level Trim per Band (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT per Band + Master
- **Layout:** 4 vertical columns, master at right

### 3.5 greg_digital_xover — Digital Crossover (Linear Phase)
- **Archetype:** ParametricEqRack
- **MAIN:**
  - 8 Bands: Freq (Large), Slope (Large), Polarity (Toggle)
  - Solo/Mute per Band (Toggle)
  - Master Level (Large)
- **ADVANCED:**
  - Filter Type per Band (Dropdown)
  - Latency Compensation (Small)
  - Dither per Band (Small)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** IN, OUT per Band + Master
- **Layout:** 8 vertical columns, master at right

### 3.6 greg_ambient_designer — Acoustic Room Designer
- **Archetype:** SpatialAndUtility
- **MAIN:**
  - Room Canvas (Geometry, Materials, Sources, Listeners)
  - Room Presets (Dropdown)
  - Export IR (Button)
- **ADVANCED:**
  - Ray Tracing Quality (Dropdown)
  - Air Absorption Model (Dropdown)
  - Diffraction Model (Dropdown)
  - Channel Setup (Dropdown)
  - SC Source (Dropdown)
  - SC Listen (Toggle)
- **Metering:** RT60, Frequency Response, Impulse Response, SPL Map
- **Layout:** Canvas center, sidebar for parameters

## 4. Visual Implementation Checklist

- [ ] All plugin IDs use `greg_*` nomenclature (no brand names)
- [ ] All parameter names are original Greg Audio terms
- [ ] All presets use original names (no vendor references)
- [ ] Knob sizes match spec: Large 64px, Medium 48px, Small 32px
- [ ] Bipolar knobs have 12 o'clock detent
- [ ] EQ plugins use vertical column layout
- [ ] GR meter centered below main controls (120×40px min)
- [ ] Universal top bar present on all dynamic processors
- [ ] Mandatory host parameters in ADVANCED section
- [ ] Color palette: `#1A1D23` / `#20232A` panels, `#E5E1D8` text, `#E5A93B` accent
- [ ] Font: Inter/Roboto/IBM Plex Sans
- [ ] Grid: 8px
- [ ] No gradients, no glassmorphism, no neon, no skeuomorphism
- [ ] All meters use specified styles (VU, LED, Gain Reduction, etc.)

## 5. Quality Gate

**PASS Criteria:**
- All 27 items (18 plugins + 6 apps + 3 utilities) have MAIN/ADVANCED classification
- All knobs sized per spec
- Zero trademarked names in UI
- All meters assigned correctly
- Layout follows flat 2D hardware-modern style
- Universal top bar on all dynamic processors
- Mandatory host parameters in ADVANCED section

**FAIL Criteria:**
- Any trademarked name appears in UI
- Knob size mismatch
- Missing host parameters
- Gradient/glassmorphism/neon/skeuomorphism present
- Missing GR meter on compressors/limiters
- EQ not in vertical columns

---
*Document generated by Particle-1 for Greg Audio. All specifications subject to implementation review.*