---
paths:
  - "plugins/*nl_ch*/**"
  - "plugins/*nl_mixer*/**"
  - "plugins/*bay*/**"
---
# Regole Test & Diagnosi — Console Strip, Summing Mixer & Patchbay

- **Script di verifica:** `"$HOME/.local/bin/verify-plugin-cli" <plugin_id> target/release/lib<plugin_crate>.so`
- **Se fallisce `acoustic_unity_gain_0vu`:** verifica che con `Drive = 0` / fader a `0.0 dB` il sommatore `VirtualEarthSummer` o lo strip mantengano `0 VU = -18.00 dBFS ± 0.4 dB`.
- **Se fallisce `acoustic_mono_and_surround_channels`:** verifica che il crosstalk (`AdjacentCrosstalkMatrix`) operi solo tra canali adiacenti della stessa traccia e lasci il canale `LFE` (indice 3) completamente isolato.
- **Se fallisce `greg_bay` su latenza / fase:** verifica che `dsp_graph` calcoli e dichiari il PDC automatico al campione su tutte e 6 le topologie di routing (Seriale, Split Parallelo, Mid/Side, Crossover 2 bande, Doppio Parallelo, Invertito).
