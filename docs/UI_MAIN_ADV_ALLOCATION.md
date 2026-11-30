# GREG AUDIO — ALLOCATIONE PARAMETRI MAIN / ADVANCED
Proprietà: Alberto Gregorio Ferraris | Lead UI/UX Product Designer
Riferimenti: GUI_SPEC.md · docs/INVENTARIO.txt · docs/PLUGIN_CATALOG.md
Stato: PROGETTAZIONE UI — pre-implementazione Cline

================================================================================
0. PRINCIPI DI PARTIZIONE (validi per TUTTI i plugin)
================================================================================
MAIN  = ciò che il fonico tocca per FARE MUSICA. Manopole Large (64px) / Medium
        (48px), tacca a ore 12 sul default. Sempre visibili nella Main Area.
ADV   = tarature interne, fisica circuitale, quality-engineering. Nascoste nel
        pannello bottom (#20232A) apribile con toggle "+ADV" in top bar.
        Include: Oversampling, Drift/Variance, Crosstalk, Channel Setup,
        Sidechain completo, Knee/curve, Polarity/Bypass, Metering internals,
        Hysteresis/Bias fisici, Linear/Min phase, Lookahead, Dither.

Regola d'oro: se un controllo serve a "registrare/rifinire il suono" → MAIN.
Se serve a "tarare la macchina o il motore" → ADV.

Stile: hardware moderno piatto 2D (niente finto 3D). Controlli bipolari con tacca
a ore 12. EQ a colonne verticali. Zero marchi registrati in nomi/ID/preset/UI.

================================================================================
1. DINAMICA (10 plugin)
================================================================================

--- greg_76 (FET, Rev A/D/E/F + All-Buttons) ---
MAIN: Input Gain (Large) · Output Gain (Large) · Attack (Medium) · Release
      (Medium) · Ratio (Medium, 4/8/12/20/All) · Revision (A/D/E/F, selector) ·
      Meter GR/VU.
ADV:  All-Buttons mode · SC Source · SC Listen · SC HPF/LPF/Bell · Channel Mode
      (Link/Dual/MS) · Mix · Channel Setup · Oversampling · Transformer model
      (UTC O-12/A-10) · Bypass · Polarity.

--- greg_a2a (Opto valvolare, Silverface/Vintage) ---
MAIN: Peak Reduction/Threshold (Large) · Gain (Large) · Comp/Knee switch ·
      Meter GR/VU · Cell Select (Silverface/Vintage).
ADV:  SC Source/Listen/HPF · Channel Mode · Mix · Channel Setup · Oversampling ·
      Tube bias/drift · Bypass · Polarity.

--- greg_a3a (Opto a stato solido discreto) ---
MAIN: Threshold (Large) · Gain (Large) · Comp/Limit switch · Meter GR/VU.
ADV:  SC Source/Listen/HPF · Channel Mode · Mix · Channel Setup · Oversampling ·
      Discreet stage trim · Bypass · Polarity.

--- greg_2500 (VCA bus, 2500/2500+) ---
MAIN: Threshold (Large) · Ratio (Medium) · Attack (Medium) · Release (Medium) ·
      Mix/Blend (Medium) · Detector (RMS/Peak) · Version (2500/2500+).
ADV:  THRUST HPF · SC Listen/HPF/LPF/Bell · Channel Mode · Knee · Channel Setup ·
      Oversampling · VCA curve trim · Bypass · Polarity.

--- greg_bus_comp (VCA bus mix) ---
MAIN: Threshold (Large) · Ratio (Medium) · Attack (Medium) · Release (Medium) ·
      Mix (Medium) · Meter GR.
ADV:  SC HPF · Channel Mode · Knee (Soft/Hard) · Channel Setup · Oversampling ·
      VCA trim · Bypass · Polarity.

--- greg_child (Vari-Mu 670/660) ---
MAIN: Input (Large) · Threshold (Large) · Output (Medium) · Attack (Medium) ·
      Release (Medium) · Ratio (Medium) · Version (670/660).
ADV:  SC Source/Listen/HPF · Channel Mode · Mix · Channel Setup · Oversampling ·
      Tube/ Vari-Mu drift · Sidechain · Bypass · Polarity.

--- greg_160 (VCA, 160VU/160X/160A) ---
MAIN: Threshold (Large) · Ratio/OverEasy (Medium) · Output (Medium) · Version
      (160VU/160X/160A) · Meter GR.
ADV:  SC Source/Listen/HPF · Channel Mode · Mix · Knee (Hard/OverEasy) ·
      Infinity+ · Channel Setup · Oversampling · Bypass · Polarity.

--- greg_165 (VCA, 165/165A PeakStop) ---
MAIN: Threshold (Large) · Ratio (Medium) · Output (Medium) · PeakStop toggle ·
      Version (165/165A) · Meter GR.
ADV:  SC Source/Listen/HPF · Channel Mode · Mix · Knee · Channel Setup ·
      Oversampling · Limiter threshold trim · Bypass · Polarity.

--- greg_gate (Gate/Downward Expander) ---
MAIN: Threshold (Large) · Range/Depth (Large) · Attack (Medium) · Hold (Medium) ·
      Release (Medium) · Hysteresis (Medium) · Meter GR.
ADV:  SC Source/Listen/HPF/LPF/Bell · Lookahead · Channel Mode · Mix · Channel
      Setup · Oversampling · Ducking · Bypass · Polarity.

--- greg_limiter (True-Peak brickwall) ---
MAIN: Ceiling/Threshold (Large) · Release (Medium) · Input Gain (Medium) ·
      GR Meter · True-Peak readout.
ADV:  Lookahead · Oversampling (2/4/8x) · Channel Mode (Link/Dual/MS) · Channel
      Setup · Knee · Dither · Bypass · Polarity.

================================================================================
2. EQUALIZZATORI (2 plugin)
================================================================================

--- greg_eqp1a (Passivo valvolare, EQP-1A/EQP-1A3) ---
MAIN: Low Boost (Large) · Low Atten (Large) · High Boost (Large) · High Atten
      (Large) · Version (EQP-1A/EQP-1A3) · Tube drive.
ADV:  Boost/Atten interaction trim · SC (n/a EQ ma: Channel Setup) · Channel
      Setup · Oversampling · Tube bias/drift · Output transformer · Bypass ·
      Polarity.

--- greg_surgical_eq (Parametrico chirurgico, colonne verticali) ---
LAYOUT: 1..15 colonne verticali (banda per colonna). Ogni colonna raggruppa:
        Freq · Gain · Q · Type · Solo/Bypass banda.
MAIN (per colonna, Large/Medium): Freq · Gain · Q · Type · In/On.
      + Globali MAIN: Auto-Gain toggle · Analyzer on/off · A/B curve.
ADV (per colonna): Dynamic EQ (threshold/ratio/attack/release) · M/S per banda ·
      Solo/Sweep (Resonance Hunt) · Phase mode (Linear/Min) global · Channel
      Setup · Oversampling · FFT resolution · Peak hold · Bypass · Polarity.

================================================================================
3. MATRICI & UTILITY (3 plugin)
================================================================================

--- greg_ms_encoder ---
MAIN: Width (Large) · Input L/R trim (Medium) · Mono-maker freq (Medium) ·
      Correlation meter.
ADV:  Matrix precision · Channel Setup · Bypass · Polarity L/R.

--- greg_ms_decoder ---
MAIN: Width (Large) · Output L/R trim (Medium) · Correlation meter.
ADV:  Matrix precision · Channel Setup · Bypass · Polarity M/S.

--- greg_phase ---
MAIN: Delay/Phase (Large) · Polarity L/R (Medium) · Frequency (Medium) ·
      Correlation/goniometer.
ADV:  All-pass order · Channel Setup · Link mode · Bypass.

================================================================================
4. CONSOLE & ROUTING MODULARE (3 plugin)
================================================================================

--- greg_nl_ch (Console channel non lineare) ---
MAIN: Input Gain/Trim (Large) · EQ 3-band (High/Mid/Low, Medium) · Comp
      Threshold (Medium) · Pan (Medium) · Fader (Volume vertical) · HPF/LPF.
ADV:  Console model (8078/4000G/1608) · Transformer H2/H3 trim · SC · Channel
      Setup · Oversampling · Crosstalk · Bypass · Polarity.

--- greg_nl_mixer (Sommatore console 24ch + 8 bus) ---
MAIN: Per-channel Fader + Pan + Mute/Solo · Master Fader · Bus assign · GR/peak.
ADV:  Virtual Earth headroom · Crosstalk stereo · Impedance · Console model ·
      Channel Setup · Oversampling · Summing topology · Bypass.

--- greg_bay (Patchbay & sub-host CLAP) ---
MAIN: 4 slot DSP (drag/drop) · Topology select (6) · Slot bypass · Level.
ADV:  PDC automatico · Routing matrix · Channel Setup · Oversampling per slot ·
      Latency readout.

================================================================================
5. SPAZIALIZZAZIONE & NASTRO (2 plugin)
================================================================================

--- greg_space (Reverb 3D & FDN Studio Suite) ---
MAIN: Decay/Size (Large) · Mix (Large) · Pre-delay (Medium) · Tone/Damping
      (Medium) · Room Type (selector) · Position X/Y (pad 2D).
ADV:  FDN lines (8/16) · Hadamard matrix · Diffusion allpass · ITD/HRIR · 3D
      position · Early reflections · Channel Setup · Oversampling · Modulation ·
      Bypass · Polarity.

--- greg_tape (Master Tape 7.5/15/30 IPS NAB/CCIR) ---
MAIN: Input (Large) · Tape Speed (7.5/15/30, Medium) · Saturation/Iron (Large) ·
      Wow/Flutter (Medium) · EQ Curve (NAB/CCIR) · Output (Medium).
ADV:  Bias AC · Head Bump · Hysteresis (Jiles-Atherton) · HF loss · Crosstalk ·
      Oversampling · Channel Setup · Drift · Bypass · Polarity.

================================================================================
6. NOTA SU INVENTARIO ESTESO (plugin pianificati / altre suite)
================================================================================
I plugin pianificati (compressori API 525/527/529, EQ 1073/550/560, channel
strip, riverberi, restauro, synth creativi, ecc.) seguiranno la STESSA griglia
di partizione:
- Dinamica → MAIN: Threshold/Gain/Ratio/Attack/Release/Mix + Version selector.
  ADV: SC completo, Channel Mode, Channel Setup, Oversampling, curve knee, drift.
- EQ → MAIN: bande (Freq/Gain/Q/Type) in colonne verticali. ADV: Dynamic/M-S per
  banda, phase mode, Channel Setup, Oversampling.
- Saturatori/Nastro → MAIN: Drive/Input/Output/Tone/Speed. ADV: Bias, Hysteresis,
  Crosstalk, Oversampling, Channel Setup.
- Metering → MAIN: LUFS/True-Peak/Crest readout. ADV: target, LRA window, dither.
- Utility/Spazio → MAIN: Width/Mix/Decay/Position. ADV: matrix, ITD/HRIR, OS.

Nessun nome/ID/preset deve contenere marchi registrati: usare sigle greg_*.

================================================================================
7. CLASSIFICAZIONE QUALITY GATE
================================================================================
Stato attuale del documento: 🟢 VERDE (specifica UI, nessun codice eseguito).
Nessun bug [NERO]/[ROSSO]/[GIALLO] rilevato: è un task di PROGETTAZIONE.
Prossimo passo: tradurre in task atomici per Cline (doit.txt) plugin per plugin.