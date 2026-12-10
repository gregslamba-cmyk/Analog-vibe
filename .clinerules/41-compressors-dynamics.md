---
paths:
  - "plugins/*comp*/**"
  - "plugins/*76*/**"
  - "plugins/*a2a*/**"
  - "plugins/*a3a*/**"
  - "plugins/*2500*/**"
  - "plugins/*child*/**"
  - "plugins/*160*/**"
  - "plugins/*165*/**"
  - "plugins/*limiter*/**"
  - "plugins/*gate*/**"
---
# Regole Test & Diagnosi — Compressori, Limiter & Gate

- **Script di verifica:** `"$HOME/.local/bin/verify-plugin-cli" <plugin_id> target/release/lib<plugin_crate>.so`
- **Se fallisce `acoustic_unity_gain_0vu`:** traccia il guadagno da ingresso a uscita a `0 VU` (`-18.00 dBFS`, `Input = 0 dB`, `Output = 0 dB`, `Ratio` hardware nominale es. `4:1`). Compensa attenuatori d'ingresso (`input_attenuation`) e perdite degli stadi FET/valvole/trasformatori affinché l'uscita sia `-18.00 dBFS ± 0.4 dB` senza mai mettere il plugin in bypass né forzare `Ratio = 1:1`.
- **Se fallisce `acoustic_drum_transient_delta` (`>= +4 dB`):** verifica che `alpha_atk` sia a singolo polo reale senza doppio filtraggio a cascata e che l'attacco lento lasci passare i primi `2 ms` del transiente.
- **Se fallisce `acoustic_deep_crush` (`>= +14 dB`):** verifica la pendenza ad alto ratio (`>= 10:1` / `All-Buttons`) assicurando che `auto_makeup` non annulli la riduzione di guadagno.
- **Se fallisce `acoustic_release_response` (`>= 2.5x`):** verifica la separazione temporale tra `release_min` e `release_max` e l'assenza di blocco dell'inviluppo.
- **Se fallisce `psycho_harshness_index` / `psycho_bark_tonal_balance`:** ricalibra la saturazione armonica (`H2/H4` vs `2.5–6 kHz`); vietato inserire filtri passa-basso finti.
