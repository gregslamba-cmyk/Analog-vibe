---
paths:
  - "plugins/*sat*/**"
  - "plugins/*tape*/**"
  - "plugins/*tube*/**"
  - "plugins/*preamp*/**"
  - "plugins/*transient*/**"
---
# Regole Test & Diagnosi — Saturatori, Tape & Transient Designer

- **Saturatori / Tape / Preamp:** A `Drive = 0` (`0 VU = -18.00 dBFS`) uscita unitaria (`±0.4 dB`). Al crescere del `Drive`, la curva di trasferimento deve essere strettamente monotona (zero foldback/hard-clipping) con oversampling attivo sopra `10 kHz` per contenere l'aliasing.
- **Transient Designer (level-independent):** Detector differenziale inviluppo veloce vs inviluppo lento senza soglia fissa. Con `Attack = 0, Sustain = 0` uscita identica all'ingresso (`±0.05 dB`); con `Attack > 0` incremento misurabile del picco nei primi `2..10 ms` (`>= +4 dB`).
