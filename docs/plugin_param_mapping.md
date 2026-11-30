# Plugin Parameter Mapping — MAIN vs ADVANCED

*Generated from `docs/` and `GUI_SPEC.md` (v3.1). All parameter IDs are original, no registered trademarks.*

---

## 1. Equalizzatori (EQ)

### `greg_passive_eq` (EQ passivo valvolare stile program)
- **MAIN**
  - `Input` — ingresso segnale (level)
  - `Output` — gain di uscita
  - `Low Freq` — frequenza crossover basso
  - `High Freq` — frequenza crossover alto
  - `Mode` — selezione modalità valvolare (On/Off)
- **ADVANCED**
  - `Valve Bias` — bias stadio valvolare interno
  - `Oversampling` — 1x/2x/4x/8x (oversampling fase lineare)
  - `Knee` — morbidezza curva di risposta
  - `Analog Drift` — drift temperatura valvolare (opzionale)

### `greg_console_eq` (EQ parametrico/proporzionale da banco discreto Classe A)
- **MAIN**
  - `Input` — livello ingresso
  - `Output` — makeup gain
  - `High Pass Freq` — frequenza HP
  - `Low Pass Freq` — frequenza LP
  - `Peak Type` — tipo banda (Bell/Notch)
- **ADVANCED**
  - `Q Factor` — fattore Q per banda
  - `Gain per banda` — ±24 dB per ciascuna banda
  - `Shelf Type` — tipo shelf (Low/High)
  - `Transformer Saturation` — saturazione trasformatore stadio valvolare

### `greg_surgical_eq` (EQ parametrico chirurgico multi‑banda a colonne verticali)
- **MAIN** (controlli per banda visibili al fonico)
  - `Enabled` — attiva/disattiva banda
  - `Type` — tipo filtro (Bell, Low‑Shelf, High‑Shelf, HP, LP, Notch, BP)
  - `Frequency` — frequenza centro (20‑20000 Hz)
  - `Gain` — guadagno banda (‑24/+24 dB)
  - `Q` — qualità banda (0.1‑18)
  - `Global Phase Mode` — Minimum Phase / Linear Phase
  - `Bypass` — bypass globale 5 ms crossfade
- **ADVANCED**
  - `Side‑M/S per banda` — modalità M/S per ciascuna banda
  - `Auto‑Gain` — gain compensation automatico
  - `Linear‑Phase FIR taps` — 257 tap FIR (blackman window)
  - `Oversampling` — 1x/2x/4x/8x (per evitare aliasing)
  - `Latency Mode` — 0 campioni (min‑phase) / 128 campioni (linear‑phase)

### `greg_air_eq` (EQ presenza e brillantezza a bande sub/aria)
- **MAIN**
  - `Input` — livello ingresso
  - `Output` — makeup gain
  - `Sub‑Boost` — boost sub‑bassa (+/- 12 dB)
  - `Air‑Gain` — brillantezza aria (+/- 12 dB)
- **ADVANCED**
  - `Oversampling` — 1x/2x/4x/8x
  - `Harmonic Drive` — livello armoniche pari/dispari
  - `Analog Saturation` — saturazione valvolare residua

### `greg_tilt_eq` (Bilanciamento tonale rapido su perno centrale selezionabile)
- **MAIN**
  - `Tilt` — pendenza tono (+/- 12 dB ottava)
  - `Output` — gain di uscita
- **ADVANCED**
  - `Transformer Iron` — modellazione nucleo ferromagnetico
  - `Oversampling` — 1x/2x/4x/8x
  - `Analog Drift` — drift parametri tempo reale

---

## 2. Compressori & Limiter

### `greg_fet_comp` (Compressore FET ultra‑veloce)
- **MAIN**
  - `Input` — livello ingresso
  - `Threshold` — soglia (auto‑mappabile)
  - `Attack` — attacco 0.02‑0.8 ms
  - `Release` — rilascio 50‑1100 ms
  - `Ratio` — 4:1 / 8:1 / 12:1 / 20:1
  - `Bypass` — crossfade 5 ms
  - `Oversampling` — 1x/2x/4x/8x
- **ADVANCED**
  - `Knee` — morbidezza/durezza curva knee
  - `All Buttons In` — modalità tutte le buttons attivate
  - `Invert Left Polarity` / `Invert Right Polarity`
  - `Output Gain` — trim uscita
  - `Sidechain HPF` — filtro high‑pass sidechain

### `greg_opto_comp` (Livellatore ottico a due stadi)
- **MAIN**
  - `Input` — livello ingresso
  - `Threshold` — soglia attiva
  - `Attack` — attacco (due tempi: iniziale rapido, coda lenta)
  - `Release` — rilascio (lento)
  - `Output` — makeup gain
  - `Bypass` — crossfade 5 ms
  - `Oversampling` — 1x/2x/4x/8x
- **ADVANCED**
  - `Valve Heat` — calore valvolare stadio uscita
  - `Knee` — morbidezza ratio
  - `Sidechain HPF` — filtro high‑pass sidechain
  - `Analog Drift` — drift temperatura ottica

### `greg_vca_bus_comp` (Compressore VCA stereo bus)
- **MAIN**
  - `Input` — livello ingresso
  - `Threshold` — soglia (selezionabile, automabile)
  - `Ratio` — 1.5:1 / 2:1 / 4:1 / 10:1 / ∞:1
  - `Attack` — attacco (soft‑knee 2 dB attorno soglia)
  - `Release` — rilascio (0/15/22/25 campioni latency a OS)
  - `Makeup` — makeup gain
  - `Stereo Link` — link stereo per detector condiviso
  - `Bypass` — crossfade 5 ms
  - `Oversampling` — 1x/2x/4x/8x
- **ADVANCED**
  - `VCA Drive` — guida stadio VCA
  - `Knee` — morbidezza curva
  - `Sidechain HPF` — filtro high‑pass sidechain
  - `Sidechain Listen` — uscita listen sidechain
  - `Crosstalk` — crosstalk stereo simulato

### `greg_vari_mu_comp` (Compressore valvolare a transconduttanza variabile)
- **MAIN**
  - `Input` — livello ingresso
  - `Threshold` — soglia attiva
  - `Output` — makeup gain
  - `Time Constant` — selezione VI‑VI (6 tempi: I‑VI)
  - `Stereo Link` — link stereo detector condiviso
  - `Bypass` — crossfade 5 ms
  - `Oversampling` — 1x/2x/4x/8x
- **ADVANCED**
  - `Output Drive` — drive stadio uscita
  - `Knee` — modalità knee progressivo
  - `Invert Left/Right Polarity`
  - `Sidechain HPF` — filtro high‑pass sidechain
  - `PSU Sag` — calo tensione alimentazione (emulazione)

### `greg_multiband_comp` (Compressore/expander dinamico multi‑banda crossover phase‑coherent)
- **MAIN**
  - `Enabled` — attiva/disattiva banda (3‑4 bande)
  - `Threshold` — soglia per banda
  - `Ratio` — rapporto per banda
  - `Attack` — attacco per banda
  - `Release` — rilascio per banda
  - `Makeup` — makeup gain globale
  - `Crossover Freq` — frequenze crossover (phase‑coherent)
  - `Bypass` — bypass per banda singola
- **ADVANCED**
  - `Knee per banda` — morbidezza/durezza curva
  - `Sidechain HPF/LPF` — filtri sidechain per banda
  - `Oversampling` — 1x/2x/4x/8x (per ogni banda)
  - `Phase Coherence` — allineamento fase tra bande
  - `Analog Drift` — drift parametri valvolare/FET per ogni banda

### `greg_brickwall_limiter` (Limitatore True‑Peak lookahead)
- **MAIN**
  - `Input` — livello ingresso
  - `Ceiling` — tetto picco (True‑Peak)
  - `Lookahead` — campioni lookahead (es. 64/128)
  - `Release` — rilascio post‑picco
  - `Bypass` — crossfade 5 ms
  - `Oversampling` — 1x/2x/4x/8x (soprattutto per inter/sample rate conversion)
- **ADVANCED**
  - `True‑Peak Meter` — lettura True‑Peak output
  - `Inter‑Sample Overshoot` — soglia overshoot inter‑campione
  - `Stereo Link` — link stereo per ceilings sincronizzati
  - `Analog Emulation` — modello valvolare/resistivo residuo
  - `Lookahead Filter` — tipo filtro lookahead (FIR/IIR)

---

## 3. Saturazione, Console & Nastro

### `greg_console_channel` (Emulazione singolo canale console analogica)
- **MAIN**
  - `Input` — livello ingresso
  - `Output` — gain uscita
  - `Drive` — drive stadio preamp
  - `Tone` — controllo tono (bass/treble)
  - `Bypass` — crossfade 5 ms
- **ADVANCED**
  - `Transformer Iron` — modellazione nucleo ferromagnetico ingresso/uscita
  - `Harmonic Drive` — livello armoniche H2/H3
  - `Oversampling` — 1x/2x/4x/8x
  - `Analog Drift` — drift temperatura circuito

### `greg_console_mixer` (Sommatore console multi‑canale)
- **MAIN**
  - `Input per canale` — livello ingresso stereo
  - `Output` — uscita master
  - `Stereo Link` — link stereo crosstalk
  - `Bypass` — crossfade 5 ms
- **ADVANCED**
  - `Crosstalk` — crosstalk stereo simulato (percentuale)
  - `Headroom Bus` — headroom emulazione bus
  - `Oversampling` — 1x/2x/4x/8x
  - `PSU Sag` — calo tensione alimentazione

### `greg_tube_saturator` (Stadio saturazione valvolare multi‑stadio)
- **MAIN**
  - `Input` — livello ingresso
  - `Drive` — drive valvolare
  - `Output` — gain uscita
  - `Bypass` — crossfade 5 ms
  - `Tube Mode` — triodo / pentodo selezione
- **ADVANCED**
  - `Bias` — bias stadio valvolare
  - `Harmonic Balance` — bilanciamento armoniche H2/H3
  - `Oversampling` — 1x/2x/4x/8x
  - `Transformer Iron` — modellazione nucleo ferromagnetico residuo

### `greg_transformer_iron` (Modellazione pura nucleo ferromagnetico)
- **MAIN**
  - `Input` — livello ingresso
  - `Output` — gain uscita
  - `Saturation Level` — livello saturazione ( basse frequenze)
  - `Bypass` — crossfade 5 ms
- **ADVANCED**
  - `Hysteresis` — isteresi ferromagnetica Jiles‑Atherton
  - `Weight Harmonics` — peso armonico (H2‑H5)
  - `Oversampling` — 1x/2x/4x/8x
  - `Analog Drift` — drift temperatura nucleo

### `greg_tape` (Simulatore registratore a nastro completo)
- **MAIN**
  - `Input` — livello ingresso
  - `Tape Speed` — velocità (7.5 / 15 / 30 ips)
  - `Output` — makeup gain
  - `Bias` — livello bias
  - `Bypass` — crossfade 5 ms
  - `Tape Type` — selezione curva (NAB / IEC / CCIR)
- **ADVANCED**
  - `Head Bump` — risposta in frequenza head bump
  - `Wow/Flutter` — velocità variazioni meccaniche
  - `Oversampling` — 1x/2x/4x/8x (elimina aliasing saturazione)
  - `Crosstalk` — crosstalk tra tracce
  - `Analog Drift` — drift temperatura testina

---

## 4. Spazio, Modulazione & Utility

### `greg_space` (Processore spaziatura audio e riverbero ibrido FDN + stanza acustica)
- **MAIN**
  - `Input` — livello ingresso
  - `Size` — dimensione stanza (small/medium/large)
  - `Decay` — tempo decadimento riverbero
  - `Width` — larghezza stereo (freq‑dependent)
  - `Pan/Depth` — posizionamento spaziale
  - `Bypass` — crossfade 5 ms
- **ADVANCED**
  - `FDN Lines` — numero linee FDN (8 / 16)
  - `Hadamard Matrix` — matrice ortogonale normalizzata
  - `Allpass Diffusion` — diffusione allpass
  - `Room Mode` — selezione ambiente (Anechoic / Control Room / Living Room …)
  - `Oversampling` — 1x/2x/4x/8x
  - `Early Reflections` — controllo prime riflessioni

### `greg_chorus_ensemble` (Modulazione BBD stereo/ensemble multi‑voce analoga)
- **MAIN**
  - `Input` — livello ingresso
  - `Rate` — velocità modulazione (Hz)
  - `Depth` — profondità modulazione (%)
  - `Mix` — mix secco/umido
  - `Bypass` — crossfade 5 ms
- **ADVANCED**
  - `Number of Voices` — quante voci modulate (2‑8)
  - `BBD Size` — dimensione bucket‑brigade (es. 512 / 1024 samples)
  - `Wow/Flutter` — modulazione meccanica lenta
  - `Oversampling` — 1x/2x/4x/8x

### `greg_stereo_imager` (Controllo ampiezza M/S, mono‑maker, correlazione fase)
- **MAIN**
  - `Width` — larghezza stereo (0.0‑2.0)
  - `Mono Maker` — frequenza sotto la quale forzare mono
  - `Phase Correlation` — visualizzazione correlazione fase
  - `Bypass` — crossfade 5 ms
- **ADVANCED**
  - `Side‑M/S Mode` — modalità processing M/S interno
  - `Oversampling` — 1x/2x/4x/8x
  - `Phase Rotate` — rotazione fase regolabile (gradi)

### `greg_meter_suite` (Analizzatore spettro, goniometro, correlazione LUFS/True‑Peak ITU‑R BS.1770‑4)
- **MAIN**
  - `Input` — selezione sorgente ingresso per meter
  - `LUFS Mode` — Integrated / Momentary / Short‑Term
  - `True‑Peak` — lettura True‑Peak attiva
  - `Correlation` — visualizzazione correlazione fase L/R
  - `Spectrum` — attivazione analizzatore spettro
- **ADVANCED**
  - `Channel Setup` — configurazione canali (L/R, M/S, custom)
  - `Oversampling` — 1x/2x/4x/8x (per misure LUFS)
  - `Dither` — tipo dither (TPDF / noise‑shaping)
  - `Noise Floor` — livello rumore di fondo visualizzato
  - `Meter Update Rate` — fps aggiornamento visual (30 fps default)

---

## 5. Utility di routing e side‑chain (cross‑plugin)

| Plugin | Parametro | Categoria |
|---|---|---|
| **Tutti i compressori** | `Sidechain HPF` | ADVANCED |
| **Tutti i plugin stereo** | `Invert Left Polarity` / `Invert Right Polarity` | ADVANCED |
| **M/S Encoder/Decoder** | `Mid Trim`, `Side Trim`, `Balance` | MAIN (per ingegneria M/S) |
| **Phase** | `Invert Both (Link)` | MAIN |
| **Meter Suite** | `Channel Setup` | ADVANCED |
| **Console Mixer** | `Crosstalk` | ADVANCED |
| **Tape** | `Wow/Flutter` | ADVANCED |
| **EQ Surgical** | `Linear‑Phase FIR taps` | ADVANCED |
| **All plugins** | `Oversampling` (1x/2x/4x/8x) | ADVANCED (può essere MAIN visibile ma tecnologia interna) |
| **All plugins** | `Analog Drift` / `Thermal Drift` | ADVANCED (simulazione drift hardware) |

---

### Note operative per il Lead UI/UX
- **MAIN** raggruppa i controlli che il fonico regola di frequente durante una sessione (manopole Large/Medium, etichette chiare, reach‑able in una pagina).
- **ADVANCED** contiene tarature interne, drift, oversampling, crosstalk, channel‑setup: visibili ma raggruppati in un pannello “Advanced” o collassabili, per non sovraccaricare l’interfaccia primaria.
- Tutte le manopole riportano la **tacca a ore 12** (valore di default/neutro) secondo `GUI_SPEC.md §2.1`.
- Nessun nome di marchio registrato compare in IDs, etichette UI o preset; usare solo nomenclature tecniche (es. `Threshold`, `Oversampling`, `Knee`).
- Il test `clap-signal-host` deve riportare 20/20 PASS dopo l’integrazione di ogni plugin.

---
*File generato il {data corrente} per il progetto Greg Audio Ecosystem.*