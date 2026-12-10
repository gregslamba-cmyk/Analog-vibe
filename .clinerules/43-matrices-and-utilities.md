---
paths:
  - "plugins/*ms*/**"
  - "plugins/*phase*/**"
---
# Regole Test & Diagnosi — Matrici M/S & Utility di Fase

- **Script di verifica:** `"$HOME/.local/bin/verify-plugin-cli" <plugin_id> target/release/lib<plugin_crate>.so`
- **Se fallisce `acoustic_unity_gain_0vu` o `acoustic_harmonics_and_stereo`:** verifica che la matrice di codifica/decodifica M/S sia ortonormale (`0.7071067811865476` = `1/sqrt(2)` in entrambe le direzioni, oppure guadagno compensato) senza distorsione armonica (`THD < 0.01%`) né alterazione del tilt spettrale (`±0.05 dB`).
- **Se fallisce `acoustic_mono_and_surround_channels`:** verifica che su layout `> 2ch` le coppie stereo vengano processate simmetricamente senza silenziare i canali surround.
