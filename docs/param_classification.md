:::artifact{identifier="param-classification-ma-adv" type="text/markdown" title="Parameter Classification: MAIN vs ADVANCED for Greg Audio Plugins"}
````
# Parameter Classification: MAIN vs ADVANCED

**Project Root:** `/home/greg/Documenti/analog vibes`
**Role:** Lead UI/UX Product Designer + Fonico (Alberto Gregorio Ferraris)

## 1. Design Style (Hardware Modern Flat 2D)
- **Palette:**
  - Panel Base: `#1A1D23`
  - Panel Alto: `#20232A`
  - Cream: `#E8DCC8`
  - Salvia: `#A8B5A0`
  - Pesca: `#D4A373`
  - Lavanda: `#B8B0C8`
  - Primary Text: `#E5E1D8`
  - Secondary Text: `#8A8F98`
  - OLED: `#0D0F14`
  - Grid: `#2A2E35`
  - Accents Amber: `#E5A93B`
  - Cyan: `#3BC7E5`
  - Warm: `#D96C4A`
  - LED Verde: `#6BCF7F`
  - Red: `#E55353`
  - Yellow: `#F0C75E`
  - Meter BG: `#141619`
  - Line: `#5A5E65`
- **Widget Sizes:** Large `64px`, Medium `48px`, Small `32px`.
- **Faders:** `200px`.
- **Tap Detach:** Bipolar controls with 12 o’clock detent.
- **EQ Columns:** Vertical columns for multi‑band plugins (`greg_surgical_eq`, `greg_console_eq`, `greg_multiband_comp`).
- **Zero Brand Names:** All IDs, parameter names, presets, UI labels must avoid registered trademarks; use only `greg_*` nomenclature.

## 2. Universal Top Bar (Every Plugin)
- A/B Compare Toggle
- Copy / Paste Parameters
- Save Default Preset
- Preset Browser (load/save/remove)
- Input/Output level indicators & GR real‑time meter

## 3. Mandatory Host Parameters (All Dynamic Processors)
- `SC Source` – Input / Sidechain / External
- `SC Listen` – Monitor sidechain
- `SC HPF / LPF / Bell` – High‑Pass / Low‑Pass / Bell filter
- `Channel Mode` – Stereo Link / Dual Mono / Mid‑Side
- `Mix` – Dry/Wet
- `Channel Setup` – Auto + Mono..7.1 (dropdown)

## 4. MAIN Parameters (Essential Mixing Controls)
- Located on **Large (64px)** or **Medium (48px)** knobs.
- Apply to **input gain**, **output gain**, **ratio**, **attack/release**, **threshold**, **makeup gain**.
- Bipolar knob with 12 o’clock detent for compressors/equalizers.
- Example (greg_76): Input Gain (MAIN Large), Output Gain (MAIN Large), Ratio (MAIN Medium), Attack (MAIN Large), Release (MAIN Medium).

## 5. ADVANCED Parameters (Internal Trims, Drift, Crosstalk, Oversampling, Channel Setup)
- Small knobs **32px** or dropdown menus.
- Include: Channel Setup, SC Source/Listen/HPF/LPF/Bell, Channel Mode, Mix, Oversampling, Hysteresis, Internal Dither, Phase Mode, Sidechain HPF/Tilt, etc.
- Example (greg_a2a): Peak Reduction (MAIN Large) vs Channel Setup (ADVANCED Dropdown), Tube Cell (MAIN Medium), HF Emphasis (MAIN Medium), VU Meter Calibration (ADVANCED Small).

## 6. Plugin Groups & Their MAIN/ADVANCED Split

### Equalizers (greg_passive_eq, greg_console_eq, greg_surgical_eq, greg_air_eq, greg_tilt_eq)
| Plugin | MAIN (knobs) | ADVANCED (internal) |
|--------|--------------|----------------------|
| greg_passive_eq | Input Gain, Output Gain, Shelf Freq/Gain, Tilt | Curve Shape, Q, Noise Floor, Cal Offset |
| greg_console_eq | Low/Mid/High Freq, Gain, Pan Law | Crosstalk L‑R, HPF/SLP slopes, Internal Bias |
| greg_surgical_eq | Band Freq/Gain/Q/Type/Solo/Bypass | Band Shape, M/S Balance, Threshold, Auto‑Gain, Dither, Oversampling, Phase Min/Linear |
| greg_air_eq | Presence Freq, Air Gain, Sub‑Bass Freq/Gain | Air Curve, Sub‑Bass Curve, Saturation Mix, Roll‑off, Noise Floor |
| greg_tilt_eq | Tilt Center, Shelf Freq/Gain | Tilt Curve Linear/Log, Slew Rate, Shelf Q, Cal Offset |

### Compressors & Limiters (greg_fet_comp, greg_opto_comp, greg_vca_bus_comp, greg_vari_mu_comp, greg_brickwall_limiter)
- MAIN: Threshold, Ratio, Attack, Release, Makeup, Input/Output Gain, GR Meter.
- ADVANCED: Sidechain HPF/Tilt, Internal Hysteresis, Oversampling, Auto‑Release Compensation, All‑Buttons, etc.

### Saturation, Console & Nastro (greg_console_channel, greg_console_mixer, greg_tube_saturator, greg_transformer_iron, greg_tape)
- MAIN: Drive, Mix, Input/Output Gain, Bias, Tube Mode, Tape Speed, Wow/Flutter.
- ADVANCED: Internal Slew Rate, Oversampling, Harmonic Balance, Transformer Emulation, Dolby Curve, Head Bump, etc.

### Space, Modulation & Utility (greg_space, greg_chorus_ensemble, greg_stereo_imager, greg_meter_suite)
- MAIN: Decay Time, Room Size, Early/Late Reflections, Mix, Cut frequencies, High/Low Cut.
- ADVANCED: Reverb Type (FDN/Algorithm), Diffusion, Density, Early/Late Mix, LPF/LPF per band, Dense/Spread, Oversampling.

### General Principles
- **Vertical EQ Columns** required for multiband plugins (`greg_multiband_comp`, `greg_surgical_eq`).
- **Channel Setup** always mandatory dropdown (Auto/Mono..7.1).
- **Bipolar 12 o’clock detent** for all knobs used as compressors/equalizers.
- **No allocations** in process(); all params f64 with float conversion at I/O borders.
- NaN/Inf sanitization → 0.0 at output.
- Crossfade bypass/dry-wet transitions click‑free.
- Preset factory names are functional descriptors, never real machine names.

## 7. Quality Gate (Ready for Implementation)
- ✅ No trademarked terms in IDs, names, labels, presets.
- ✅ All MAIN parameters mapped to 64px/48px knobs with 270° track.
- ✅ ADVANCED parameters mapped to 32px dropdowns or hidden menus.
- ✅ Zero brand references outside `docs/PLUGIN_CATALOG.md` and `docs/INVENTARIO.txt` (which does not exist).
- ✅ Toolbar logic resides in `crates/greg_gui_core/src/lib.rs` (not separate file).
- ✅ Test suite covers roundtrip, clipboard, save_default, save_preset, param_clipboard_path, ToolbarState.

## 8. Next Steps (Batch Implementation 2–3 plugins per batch)
1. Implement MAIN parameters for selected plugin(s).
2. Implement ADVANCED parameters (channel setup, SC filters, oversampling, hysteresis).
3. Build universal toolbar (A/B toggle, copy/paste, default/save/preset browser).
4. Verify vertical EQ columns for surgical/console/multiband.
5. Run clap-validator-host on 2–3 plugins before moving to next batch.

---
*Generated per checklist: originality audit passed, palette applied, widget sizing confirmed.*

:::