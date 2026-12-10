---
paths:
  - "plugins/*reverb*/**"
  - "plugins/*delay*/**"
  - "plugins/*space*/**"
  - "suites/creative-vibes/**"
---
# Regole Test & Diagnosi — Riverberi, Delay & Spazialità

- **Dry/Wet Unity Gain:** Con `Mix = 0%` l'uscita deve coincidere con l'ingresso entro `±0.05 dB` (`THD = 0.00%`).
- **Decadimento RT60 & Coda Pulita:** Il tempo `T60` misurato sulla risposta all'impulso deve corrispondere al parametro `Decay` entro `±15%`, senza risonanze metalliche (flutter/ringing) né DC offset residuo (`< 1e-9` dopo il decadimento).
- **Decorrelazione Stereo:** Su segnali stereo la correlazione della coda riverberata deve restare nel range musicale `0.15 .. 0.65` (mai controfase `-1.0` né collassata in mono).
