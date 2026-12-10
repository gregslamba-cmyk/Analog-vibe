---
paths:
  - "plugins/*exciter*/**"
  - "plugins/*enhancer*/**"
  - "plugins/*sub*/**"
  - "plugins/*dolby*/**"
  - "plugins/*deesser*/**"
  - "plugins/*resonance*/**"
---
# Regole Test & Diagnosi — Exciter, Low Enhancer, Compander & De-Esser

- **Exciter (banda alta):** A `Drive/Mix = 0` risposta piatta (`±0.1 dB`). Con sintesi attiva genera armoniche sopra `2.5 kHz` senza modificare i bassi (`< 500 Hz` entro `±0.2 dB`) e mantenendo `psycho_harshness_index <= -20 dB`.
- **Low Enhancer / Sub-Harmonic:** Genera armoniche/sub-armoniche sotto `120 Hz` con filtro subsonico protettivo (`< 25 Hz`) e zero rigonfiamento fangoso nella banda `200..500 Hz`.
- **Compander Multi-Banda (stile Dolby A):** La catena `Encode -> Decode` deve ricostruire il segnale entro `±0.35 dB` su `20 Hz..20 kHz` a qualsiasi livello (`-40 dBFS .. 0 dBFS`).
- **De-Esser / Resonance Suppressor:** Attenua esclusivamente la banda sibilante/risonante lasciando invariata la fondamentale (`< 2 kHz` entro `±0.15 dB`).
