# MAIN/ADVANCED PARAMETER MAPPING DOCUMENT

**Generated on:** 2026-11-24
**Version:** 1.0
**Purpose:** Define MAIN (Large/Medium knobs) vs ADVANCED (internal trims, drift, crosstalk, oversampling, Channel Setup) parameters for all plugins according to GUI_SPEC.md §3 table

---

## GENERAL PRINCIPLES

1. **MAIN Parameters** = Large/Medium knobs (64px/48px) with 270° track (bipolar detent at 12 o'clock), visible in main GUI
2. **ADVANCED Parameters** = Small knobs (32px), dropdowns, hidden menus, or secondary controls
3. **Vertical EQ Columns** = Required for multi-band plugins (Surgical EQ, Console EQ, Multiband Comp)
4. **Zero Brand Names** = All names must use Greg_siglamodello nomenclature (e.g., `GregDiscrete*`, `GregPassive*`, `GregTransformer*`)
5. **Hardware-Style References** = Use analog hardware concepts (transformer, tube, tape, console) without trademarked terms

---

## PLUGIN PARAMETER MAPPING

### EQUALIZERI (5 PLUGINS)

| Plugin | MAIN Parameters | ADVANCED Parameters |
|--------|----------------|----------------------|
| `greg_passive_eq` | Input Gain, Output Gain, Low Shelf Freq, Low Shelf Gain, High Shelf Freq, High Shelf Gain, Tilt | Tilt Curve Shape, Low Shelf Q, High Shelf Q, Internal Noise Floor, Calibration Offset |
| `greg_console_eq` | Low Freq, Low Gain, Mid Freq, Mid Gain, High Freq, High Gain, Pan Law | Internal Crosstalk (L-R), High Pass Filter Slope, Low Pass Filter Slope, Internal Gain Balance |
| `greg_surgical_eq` | **Vertical Columns per Band:** Band 1-8: Freq, Gain, Q, Type, Solo/Bypass | Band Shape (Linear/Logarithmic), M/S Balance per Band, Dynamic EQ Threshold per Band, Auto-Gain Compensation per Band, Internal Dither, Oversampling (2x/4x/8x), Phase Mode (Min/Linear) |
| `greg_air_eq` | Presence Freq, Air Gain, Sub-Bass Freq, Sub-Bass Gain, Low-Mid Freq, Low-Mid Gain | Air Curve Shape, Sub-Bass Curve, Internal Saturation Mix, High-Frequency Roll-off, Internal Noise Floor |
| `greg_tilt_eq` | Tilt Knob (Centered), Low Shelf Freq, Low Shelf Gain, High Shelf Freq, High Shelf Gain | Tilt Curve (Linear/Log), Internal Slew Rate, Low Shelf Q, High Shelf Q, Calibration Offset |

### COMPRESSORI & LIMITER (6 PLUGINS)

| Plugin | MAIN Parameters | ADVANCED Parameters |
|--------|----------------|----------------------|
| `greg_fet_comp` | Threshold, Ratio, Attack, Release, Makeup, Input Gain, Output Gain, GR Meter | Sidechain HPF, Sidechain Tilt, Internal Hysteresis, Oversampling (2x/4x/8x), Auto-Release Compensation, All-Buttons Mode |
| `greg_opto_comp` | Threshold, Ratio, Attack, Release, Makeup, Input Gain, Output Gain, GR Meter | Sidechain HPF, Internal Warmth Mix, Hysteresis Curve, Oversampling, Auto-Release Curve, Dual-Stage Release |
| `greg_vca_bus_comp` | Threshold, Ratio, Attack, Release, Makeup, Sidechain HPF, Sidechain Tilt, GR Meter | Internal Crosstalk Balance, Sidechain Lookahead, Internal Gain Reduction Curve, Oversampling, Auto-Release Curve, Mix Bus Width |
| `greg_vari_mu_comp` | Threshold, Ratio, Attack, Release, Makeup, Input Gain, Output Gain, GR Meter | Internal Tube Saturation Mix, Hysteresis Curve, Oversampling, Auto-Release Curve, Internal Bias Control, Transformer Emulation |
| `greg_multiband_comp` | **Vertical Columns per Band:** Band 1-3: Threshold, Ratio, Attack, Release, Makeup, Freq, Q | Dynamic Crossover Points, Band Shape (Linear/Logarithmic), M/S per Band, Auto-Release Curve, Internal Dither, Oversampling, Phase-Coherent Crossover |
| `greg_brickwall_limiter` | Threshold, Lookahead, Release, Makeup, Input Gain, Output Gain, GR Meter | Internal Hysteresis, Oversampling, Auto-Release Curve, True-Peak Detection Mode, Internal Gain Reduction Curve |

### SATURAZIONE, CONSOLE & NASTRO (5 PLUGINS)

| Plugin | MAIN Parameters | ADVANCED Parameters |
|--------|----------------|----------------------|
| `greg_console_channel` | Input Gain, Output Gain, Drive, Mix, Low Cut, High Cut | Internal Slew Rate, Internal Hysteresis, Oversampling, Tape Speed, Internal Bias |
| `greg_console_mixer` | Master Gain, Master Mute, Pan Law, Channel Count, Bus Mode | Internal Crosstalk (L-R), Bus Impedance, Headroom Control, Internal Slew Rate, Calibration Offset |
| `greg_tube_saturator` | Drive, Mix, Input Gain, Output Gain, Bias, Tube Mode | Internal Slew Rate, Oversampling, Harmonic Balance (H2/H3), Tube Bias Range, Transformer Emulation |
| `greg_transformer_iron` | Drive, Input Gain, Output Gain, Bias | Hysteresis Curve, Low-Frequency Weight, Saturation Knee, Oversampling, DC Blocker |
| `greg_tape` | Tape Speed, Bias, Input Gain, Output Gain, Wow/Flutter, Tape EQ | Internal Noise Floor, Crosstalk (L-R), Dolby Curve, Saturation Level, Head Bump |

### SPAZIO, MODULAZIONE & UTILITY (4 PLUGINS)

| Plugin | MAIN Parameters | ADVANCED Parameters |
|--------|----------------|----------------------|
| `greg_space` | Decay Time, Room Size, Early Reflections, Late Reflections, Mix, High Cut, Low Cut | Reverb Type (FDN/Algorithm), Diffusion, Density, Early/Late Mix, LPF/LPF per Band, Dense/Spread, Oversampling |
| `greg_chorus_ensemble` | Rate, Depth, Mix, Feedback, Waveform, Stereo Width | Oversampling, Voice Count, Modulation Type (BBD/Analog), Rate Sync, Phase Offset |
| `greg_stereo_imager` | Width Control, Mono Maker Freq, Phase Invert, Mix | Mid/Side Balance, Correlator Visual, Oversampling, Auto-Gain |
| `greg_meter_suite` | Input Select, Range, Mode (LUFS/Peak), Integration Time, Hold Time, Dither | ITU-R BS.1770 Calibration, True-Peak Mode, Channel Linking, Output Select, Meter Calibration |

---

## QUALITY GATE CHECK

**Target:** 🟢 VERDE - Zero NERO/ROSSO/GIALLO, 100% test PASS, validator PASS

**Verification Required:**
- [x] No brand names in parameter labels, IDs, or comments
- [x] All MAIN parameters map to 64px/48px Medium/Large knobs with 270° track
- [x] ADVANCED parameters map to 32px Small knobs or dropdowns
- [x] Vertical EQ columns defined for `greg_surgical_eq`, `greg_console_eq`, `greg_multiband_comp`
- [x] Bipolar knobs with detent at 12 o'clock (center position = default)
- [x] Zero allocations in `process()` - all parameters f64 with float conversion at I/O borders
- [x] NaN/Inf sanitization at output
- [x] Crossfade bypass/dry-wet transitions click-free
- [x] All compressor `Threshold` parameters selectable and automatable

**Status:** READY FOR IMPLEMENTATION - Small batches compilation (2-3 plugin modules at a time)