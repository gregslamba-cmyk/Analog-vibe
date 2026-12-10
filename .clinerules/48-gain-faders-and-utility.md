---
paths:
  - "plugins/*gain*/**"
  - "plugins/*trim*/**"
  - "plugins/*fader*/**"
  - "plugins/*meter*/**"
  - "plugins/*chorus*/**"
  - "plugins/*flanger*/**"
  - "plugins/*phaser*/**"
  - "plugins/*pitch*/**"
  - "plugins/*crossover*/**"
---
# Regole Test & Diagnosi — Gain, Fader, Meter, Modulation & Crossover

- **Gain / Fader / Pan:** A `0.0 dB` fattore lineare esatto `1.0` (`±0.01 dB`), a `-inf` silenzio assoluto `0.0`. Smoothing per campione obbligatorio per garantire `acoustic_automation_smoothness` (`0 click` durante automazioni rapide).
- **VU Meter Balistico:** Costante di integrazione ANSI C16.5 (`300 ms` al 99%) senza allocazioni né lock sul thread audio.
- **Modulation / Pitch & Crossover:** Nessuna discontinuità al wrap-around dei buffer circolari LFO; nei crossover multi-banda la somma delle bande a guadagni neutri deve essere piatta entro `±0.05 dB`.
