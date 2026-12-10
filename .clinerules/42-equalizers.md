---
paths:
  - "plugins/*pultec*/**"
  - "plugins/*eq*/**"
  - "suites/digital-vibes/**"
---
# Regole Test & Diagnosi — Equalizzatori (Analogici & Digitali)

- **Script di verifica:** `"$HOME/.local/bin/verify-plugin-cli" <plugin_id> target/release/lib<plugin_crate>.so`
- **Se fallisce `acoustic_unity_gain_0vu` o `acoustic_white_noise_spectrum` a controlli neutri:** verifica che con tutti i Gain a `0.0 dB` (incluso `Boost = 0` e `Atten = 0` su Pultec) la risposta sia piatta entro `±0.25 dB` su `20 Hz..20 kHz` e l'uscita a `0 VU` sia `-18.00 dBFS ± 0.4 dB`.
- **Se fallisce `acoustic_samplerate_invariance` (`44.1 / 48 / 96 / 192 kHz`):** verifica il warping delle frequenze nei filtri SVF/ZDF/biquad vicino a Nyquist (`>= 16 kHz`) e aggiorna i coefficienti in `configure(sample_rate)`.
- **Se fallisce la latenza / fase in `clap-validator` / `pluginval`:** nei filtri a Fase Lineare dichiara esattamente la latenza del kernel FIR/FFT e aggiorna il buffer di compensazione in `reset()`.
