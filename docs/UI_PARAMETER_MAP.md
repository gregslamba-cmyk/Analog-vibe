# UI Parameter Classification - Greg Audio Plugins (Main vs Advanced)

## 1. Dynamics & Compression

### 1.1 `greg_76` (FET Comp)
- **MAIN**: Threshold, Ratio, Attack, Release, Make-up, Input/Output knob
- **ADVANCED**: Oversampling (2x/4x/8x), Knee type (soft/hard), Side-chain HPF, Channel Setup (Stereo/L-R)

### 1.2 `greg_a2a` (Opto Comp)
- **MAIN**: Threshold, Ratio, Attack, Release, Make-up
- **ADVANCED**: Mode (Fast/Slow), Link (L/R), Input/Output, Drive (valvolare)

### 1.3 `greg_a3a` (Opto Comp)
- **MAIN**: Threshold, Ratio, Attack, Release, Make-up
- **ADVANCED**: Mode (Fast/Slow), Link (L/R), Input/Output, Drive (valvolare)

### 1.4 `greg_2500` (VCA Bus)
- **MAIN**: Threshold, Ratio, Attack, Release, Make-up, Link
- **ADVANCED**: Oversampling, Knee, Side-chain HPF/Filters, Channel Setup (Mono/Stereo)

### 1.5 `greg_bus_comp` (VCA Bus)
- **MAIN**: Threshold, Ratio, Attack, Release, Make-up, Link
- **ADVANCED**: Oversampling, Knee, Side-chain HPF/Filters, Channel Setup (Mono/Stereo)

### 1.6 `greg_child` (Vari-Mu)
- **MAIN**: Threshold, Ratio, Attack, Release, Make-up
- **ADVANCED**: Tube bias, Knee, Auto-Gain, Channel Setup (Stereo)

### 1.7 `greg_160` (VCA)
- **MAIN**: Threshold, Ratio, Attack, Release, Make-up
- **ADVANCED**: Hard Knee/OverEasy, Curve VCA Dbx 202, Output sbilanciata vs bilanciata, Infinity+ compression

### 1.8 `greg_165` (VCA)
- **MAIN**: Threshold, Ratio, Attack, Release, Make-up
- **ADVANCED**: PeakStop Limiter, Hard Knee/OverEasy, Output sbilanciata vs bilanciata, Infinity+ compression

### 1.9 `greg_gate` (Gate/Expander)
- **MAIN**: Threshold, Ratio, Attack, Release, Make-up
- **ADVANCED**: Hysteresis, Sidechain filters, Ducking, SC filtri, Channel Setup

### 1.10 `greg_limiter` (True-Peak Limiter)
- **MAIN**: Ceiling (limite massimo)
- **ADVANCED**: Look-ahead (ms), Oversampling, True-Peak enable, Channel Setup

---

## 2. Equalizzatori

### 2.1 `greg_eqp1a` (Passive EQ)
- **MAIN**: Low-Freq, Low-Gain, High-Freq, High-Gain
- **ADVANCED**: Q Low/High, Curve type (NAB/CCIR), Input/Output trim

### 2.2 `greg_surgical_eq` (Parametric)
- **MAIN**: Freq, Gain, Q, Type (Bell/Notch) per banda
- **ADVANCED**: Dynamic per banda (auto-gain), M/S per banda, Solo per banda, Auto-Gain globale

---

## 3. Utility & Matrices

### 3.1 `greg_ms_encoder` (Matrix)
- **MAIN**: L/R → M/S encoding
- **ADVANCED**: Orthonormal matrix configuration, Channel Setup (Stereo/Mono/Side/Independent)

### 3.2 `greg_ms_decoder` (Matrix)
- **MAIN**: M/S → L/R decoding
- **ADVANCED**: Orthonormal matrix configuration, Channel Setup (Stereo/Mono/Side/Independent)

### 3.3 `greg_phase` (Utility)
- **MAIN**: Polarity/fase per canale o linkato
- **ADVANCED**: Delay di fase, SC Source/Listen, Channel Setup (Stereo/L-R)

---

## 4. Console & Routing

### 4.1 `greg_nl_ch` (Console Channel)
- **MAIN**: Input Trim, Output Trim, Drive, Mode (Pre/Post)
- **ADVANCED**: Console model (sigla tecnica), Bus crosstalk, Auto-Gain

### 4.2 `greg_nl_mixer` (Console Summing)
- **MAIN**: Master Trim, Bus crosstalk, Phase invert
- **ADVANCED**: Mix routing (Mono/Stereo), Oversampling, Metering

### 4.3 `greg_bay` (Modular Patchbay)
- **MAIN**: 4 slot DSP, 6 topologie, PDC automatico
- **ADVANCED**: Sub-host CLAP, Plugin routing, Channel Setup (Mono/Stereo/Multi)

---

## 5. Spazializzazione & Riverbero

### 5.1 `greg_space` (Reverb 3D)
- **MAIN**: Reverb Time, Early Reflections, Density, Width
- **ADVANCED**: Room size, Diffusion, LPF/HPF, M/S, Auto-Gain

### 5.2 `greg_tape` (Tape Machine)
- **MAIN**: Speed (7.5/15/30 ips), Bias, Input trim, Output trim
- **ADVANCED**: EQ Curve (NAB/CCIR), Wow/Flutter, Crosstalk, Auto-Gain

---

## 6. Channel Setup (All Plugins)
All plugins must expose `Channel Setup` manual with options:
- `Auto` (default)
- `Mono`
- `L-R`
- `Mid-Side`
- `Stereo`
- `7.1` (and other multi-channel formats)

---

## 7. Design Compliance Checklist
- [ ] All manopole have tacca rotativa centrata a ore 12 (default/neutro).
- [ ] All knobs use track 270° (da -135° a +135°) except Small Knobs (200°).
- [ ] All parameters are either MAIN or ADVANCED as defined above.
- [ ] No registered marks in any parameter names or UI labels.
- [ ] All widgets use begin_set_parameter / set_parameter_normalized / end_set_parameter for host sync.
- [ ] Meter GR visible in `greg_meter_suite` and per-plugin meters.
- [ ] All plugins pass `clap-signal-host 20/20 PASS` validation.

This document defines the complete parameter classification for all implemented plugins in the Analog-Vibe suite, following the GUI_SPEC.md specifications. All parameters organized into MAIN (essential controls for engineer) and ADVANCED (internal tuning, drift, crosstalk, oversampling, Channel Setup) categories required by project rules.