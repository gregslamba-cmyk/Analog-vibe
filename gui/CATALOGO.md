# Catalog — GUI Components

| Component | Type | Size | Description |
|-----------|------|------|-------------|
| Threshold, Output/Makeup | Large (64px) | Hero main controls |
| Input, Ratio, Attack, Release, Mix | Medium (48px) | Secondary dynamic controls |
| ToggleSwitch (A/B, Copy/Paste, Save Default, Preset <>, + ADV) | N/A | Top-bar actions |
| DropdownSelect | N/A | Discrete enum parameters (Oversampling, Model, Topology, Filter Type, Knee) |
| PillButton | N/A | Buttons (Copy/Paste, Save Default, Preset, + ADV) |

## Plugin Categories
1. **Compressors & Dynamics** (10): Threshold, Output/Makeup, Input, Ratio, Attack, Release, Mix, Stereo Link, Sidechain.
2. **Equalizers** (2): Gain principal (Large), Frequencies/Q/Attenuazione (Medium).
3. **Canali & Console** (3): Drive/Trim + Master/Output (Large), Crosstalk/Sat (Medium), Console Model/Topology (DropdownSelect).
4. **Matrici & Phase** (3): Primary Gain/Phase Shift (Large), secondary Width/Micro-Delay (Medium), polarity (ToggleSwitch).
5. **Saturatori & Tape** (4): KnobSize Large (64px) Input Drive/Saturation/Output Trim; Medium Bias/Iron/Head Bump/Dry/Wet Mix; DropdownSpeed, EQ Curve, Tube Mode, Oversampling.
6. **Reverberi & Spazio 3D**: Decay Time/Room Size (Large); Pre-Delay/Damping/Early/Late Mix/Diffusion/Spatial Width/Modulation Depth/Low Cut/High Cut (Medium); Room Algorithm/Topology/Stereo/Binaural Channel Setup (Dropdown/ToggleSwitch).
7. **EQ a Colonne Verticali**: Greg_surgical_eq, Resonance Hunt, Passive EQ, Active EQ (vertical band strips).

All controls follow Vizia 2D rules: center-aligned at 12 o'clock default, hoverable false for labels.