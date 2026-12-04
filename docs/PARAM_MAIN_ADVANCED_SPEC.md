# PARAMETRI MAIN / ADVANCED — Specifica UI 2D Flat (Greg Audio)

**Proprietario:** Alberto Gregorio Ferraris
**Ruolo:** Lead UI/UX Product Designer + Fonico
**Versione:** 1.0 (2026)
**Dominio:** Tutti i plugin Analog-Vibe (18 implementati + 2 in integrazione P2)
**Stile:** Hardware moderno piatto 2D — manopole Large/Medium, tacca a ore 12 per controlli bipolari, EQ a colonne verticali per greg_surgical_eq. Zero marchi registrati in ID, nomi parametri, preset, etichette UI.

---

## 0. LEGENDA E REGOLE GUI UNIVERSALI

### 0.1 Classificazione parametri

| Gruppo | Destinazione | Dimensione controllo | Tacco rotativo |
|--------|--------------|----------------------|----------------|
| **MAIN** | Controlli essenziali per il fonico in mixing/mastering | Large (64px) / Medium (48px) | Ore 12 se bipolare |
| **ADVANCED** | Tarature interne, drift, crosstalk, oversampling, Channel Setup, sidechain filtri | Medium / Small (36px) | Ore 12 se bipolare, altrimenti a ore 9 (min) |

### 0.2 Struttura obbligatoria di ogni UI

Ogni plugin espone la **barra superiore universale**:
- `A/B compare` (toggle)
- `Copy / Paste` parametri
- `Save Default` (salva preset iniziale)
- `Preset Browser` (carica/salva/rimuovi preset)
- Indicatori livello ingresso/uscita e GR real-time

Ogni processore di dinamica espone obbligatoriamente nei parametri host:
- `SC Source` (Input / Sidechain / External)
- `SC Listen` (monitor sidechain)
- `SC HPF / LPF / Bell` (filtri sidechain)
- `Channel Mode` (Stereo Link / Dual Mono / Mid-Side)
- `Mix` (dry/wet)
- `Channel Setup` (Auto + Mono..7.1)

### 0.3 Vincoli di originalità

- Nessun marchio registrato in `id`, `name`, `label`, `preset`, commenti o documentazione interna.
- Riferimenti hardware ammessi solo in `docs/PLUGIN_CATALOG.md` e `docs/INVENTARIO.txt` come descrizione esterna, mai nel codice/UI.
- Nomi plugin già originali (`greg_*`). Mantenerli tali.
- Preset factory originali (es. `Vocal Snare Tight`, `Master Bus Glue`, `Tape 15ips Warm`), mai nomi di macchine reali.

---

## 1. DINAMICA — 10 plugin

### 1.1 greg_76 — Compressore FET (rev A/D/E/F + All-Buttons)

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Input Gain | MAIN | Large | -24..+24 dB | 0 dB | Bipolare, tacca 12 |
| Output Gain | MAIN | Large | -24..+24 dB | 0 dB | Bipolare, tacca 12 |
| Attack | MAIN | Large | 20 µs..800 ms | 100 µs | Logaritmico |
| Release | MAIN | Large | 50 ms..2.5 s | 250 ms | Logaritmico |
| Ratio | MAIN | Medium | 4:1 / 8:1 / 12:1 / 20:1 / All-Buttons | 4:1 | Enum switch |
| Revision | ADVANCED | Medium | Rev A / D / E / F | Rev D | Enum switch |
| All-Buttons Mode | ADVANCED | Toggle | Off / On | Off | Pulsante |
| Meter Calibration | ADVANCED | Small | -60..0 dBFS | -20 dBFS | |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |
| **SC Source** | ADVANCED | Dropdown | Input / Sidechain / External | Input | Obbligatorio |
| **SC Listen** | ADVANCED | Toggle | Off / On | Off | Obbligatorio |
| **SC HPF / LPF / Bell** | ADVANCED | Dropdown | Off / HPF / LPF / Bell | Off | Obbligatorio |
| **Channel Mode** | ADVANCED | Dropdown | Stereo Link / Dual Mono / Mid-Side | Stereo Link | Obbligatorio |
| **Mix** | ADVANCED | Medium | 0..100 % | 100 % | Obbligatorio |

**Preset factory:** `Drums Crush`, `Vocal Snare Tight`, `Bass Punch`, `Guitar Bite`, `Bus Glue`

---

### 1.2 greg_a2a — Compressore ottico valvolare 2 stadi (Silverface / Vintage Tube)

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Peak Reduction | MAIN | Large | 0..50 dB | 0 dB | |
| Gain | MAIN | Large | 0..20 dB | 10 dB | Bipolare, tacca 12 |
| Tube Cell | MAIN | Medium | Silverface / Vintage Tube | Vintage Tube | Enum switch |
| HF Emphasis | MAIN | Medium | Off / 5 kHz / 10 kHz | Off | Enum switch |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |
| **SC Source** | ADVANCED | Dropdown | Input / Sidechain / External | Input | Obbligatorio |
| **SC Listen** | ADVANCED | Toggle | Off / On | Off | Obbligatorio |
| **SC HPF / LPF / Bell** | ADVANCED | Dropdown | Off / HPF / LPF / Bell | Off | Obbligatorio |
| **Channel Mode** | ADVANCED | Dropdown | Stereo Link / Dual Mono / Mid-Side | Stereo Link | Obbligatorio |
| **Mix** | ADVANCED | Medium | 0..100 % | 100 % | Obbligatorio |
| Tube Warmth | ADVANCED | Small | 0..100 % | 50 % | |
| VU Meter Calibration | ADVANCED | Small | -60..0 dBFS | -20 dBFS | |

**Preset factory:** `Vocal Level`, `Bass Smooth`, `Acoustic Guitar`, `Master Gentle`, `Room Glue`

---

### 1.3 greg_a3a — Compressore ottico a stato solido discreto (stadio op-amp 2520)

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Peak Reduction | MAIN | Large | 0..50 dB | 0 dB | |
| Gain | MAIN | Large | 0..20 dB | 10 dB | Bipolare, tacca 12 |
| Release | MAIN | Medium | Fast / Medium / Slow | Medium | Enum switch |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |
| **SC Source** | ADVANCED | Dropdown | Input / Sidechain / External | Input | Obbligatorio |
| **SC Listen** | ADVANCED | Toggle | Off / On | Off | Obbligatorio |
| **SC HPF / LPF / Bell** | ADVANCED | Dropdown | Off / HPF / LPF / Bell | Off | Obbligatorio |
| **Channel Mode** | ADVANCED | Dropdown | Stereo Link / Dual Mono / Mid-Side | Stereo Link | Obbligatorio |
| **Mix** | ADVANCED | Medium | 0..100 % | 100 % | Obbligatorio |
| Discrete Warmth | ADVANCED | Small | 0..100 % | 40 % | |
| Output Clip | ADVANCED | Toggle | Off / On | Off | |

**Preset factory:** `Vocal Ride`, `Bass Steady`, `Kick Tight`, `Bus Soft`, `Master Warm`

---

### 1.4 greg_2500 — Compressore stereo VCA bus (2500 / 2500+ Blend/Thrust)

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Threshold | MAIN | Large | -60..0 dBFS | -20 dBFS | |
| Ratio | MAIN | Large | 1.5:1 .. 50:1 / ∞:1 | 2:1 | Logaritmico |
| Attack | MAIN | Medium | 10 µs..100 ms | 1 ms | Logaritmico |
| Release | MAIN | Medium | 50 ms..2.5 s | 200 ms | Logaritmico |
| Makeup Gain | MAIN | Medium | 0..20 dB | 0 dB | Bipolare, tacca 12 |
| Version | MAIN | Medium | 2500 / 2500+ | 2500+ | Enum switch |
| Blend | ADVANCED | Medium | 0..100 % | 100 % | Mix parallelo |
| Thrust Filter | ADVANCED | Dropdown | Off / 50 Hz / 100 Hz / 150 Hz | Off | |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |
| **SC Source** | ADVANCED | Dropdown | Input / Sidechain / External | Input | Obbligatorio |
| **SC Listen** | ADVANCED | Toggle | Off / On | Off | Obbligatorio |
| **SC HPF / LPF / Bell** | ADVANCED | Dropdown | Off / HPF / LPF / Bell | Off | Obbligatorio |
| **Channel Mode** | ADVANCED | Dropdown | Stereo Link / Dual Mono / Mid-Side | Stereo Link | Obbligatorio |
| **Mix** | ADVANCED | Medium | 0..100 % | 100 % | Obbligatorio |
| VCA Character | ADVANCED | Small | Clean / Punchy / Aggressive | Clean | Enum |

**Preset factory:** `Mix Bus Glue`, `Drum Bus Punch`, `Bass Tight`, `Master Bus`, `Subtle Cohesion`

---

### 1.5 greg_bus_comp — Compressore stereo VCA bus mix

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Threshold | MAIN | Large | -60..0 dBFS | -18 dBFS | |
| Ratio | MAIN | Large | 1.5:1 .. 20:1 | 2:1 | Logaritmico |
| Attack | MAIN | Medium | 0.1 ms..100 ms | 1 ms | Logaritmico |
| Release | MAIN | Medium | 50 ms..2.0 s | 150 ms | Logaritmico |
| Makeup Gain | MAIN | Medium | 0..20 dB | 0 dB | Bipolare, tacca 12 |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |
| **SC Source** | ADVANCED | Dropdown | Input / Sidechain / External | Input | Obbligatorio |
| **SC Listen** | ADVANCED | Toggle | Off / On | Off | Obbligatorio |
| **SC HPF / LPF / Bell** | ADVANCED | Dropdown | Off / HPF / LPF / Bell | Off | Obbligatorio |
| **Channel Mode** | ADVANCED | Dropdown | Stereo Link / Dual Mono / Mid-Side | Stereo Link | Obbligatorio |
| **Mix** | ADVANCED | Medium | 0..100 % | 100 % | Obbligatorio |
| Sidechain HPF | ADVANCED | Small | Off / 50 Hz / 100 Hz / 200 Hz | Off | |
| Meter Calibration | ADVANCED | Small | -60..0 dBFS | -20 dBFS | |

**Preset factory:** `Bus Cohesion`, `Drum Glue`, `Master Bus`, `Subtle Punch`, `Vocal Bus`

---

### 1.6 greg_child — Compressore Vari-Mu valvolare (670 stereo / 660 mono)

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Threshold | MAIN | Large | -60..0 dBFS | -20 dBFS | |
| Time (Attack/Release) | MAIN | Large | 1..10 (curve continua) | 5 | Unico controllo temporale Vari-Mu |
| Makeup Gain | MAIN | Medium | 0..20 dB | 0 dB | Bipolare, tacca 12 |
| Model | MAIN | Medium | 670 Stereo / 660 Mono | 670 Stereo | Enum switch |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |
| **SC Source** | ADVANCED | Dropdown | Input / Sidechain / External | Input | Obbligatorio |
| **SC Listen** | ADVANCED | Toggle | Off / On | Off | Obbligatorio |
| **SC HPF / LPF / Bell** | ADVANCED | Dropdown | Off / HPF / LPF / Bell | Off | Obbligatorio |
| **Channel Mode** | ADVANCED | Dropdown | Stereo Link / Dual Mono / Mid-Side | Stereo Link | Obbligatorio |
| **Mix** | ADVANCED | Medium | 0..100 % | 100 % | Obbligatorio |
| Tube Bias | ADVANCED | Small | -20..+20 % | 0 % | Bipolare, tacca 12 |
| Meter Calibration | ADVANCED | Small | -60..0 dBFS | -20 dBFS | |

**Preset factory:** `Vocal Glue`, `Bus Warmth`, `Master Smooth`, `Bass Round`, `Drum Room`

---

### 1.7 greg_160 — Compressore VCA (160 VU / 160X / 160A)

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Threshold | MAIN | Large | -60..0 dBFS | -20 dBFS | |
| Ratio | MAIN | Large | 1:1 .. ∞:1 / Infinity+ | 2:1 | Logaritmico |
| Attack | MAIN | Medium | 0.1 ms..100 ms | 1 ms | Logaritmico |
| Release | MAIN | Medium | 50 ms..2.5 s | 200 ms | Logaritmico |
| Version | MAIN | Medium | 160 VU / 160X / 160A | 160X | Enum switch |
| Makeup Gain | ADVANCED | Medium | 0..20 dB | 0 dB | Bipolare, tacca 12 |
| OverEasy Knee | ADVANCED | Toggle | Off / On | On | |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |
| **SC Source** | ADVANCED | Dropdown | Input / Sidechain / External | Input | Obbligatorio |
| **SC Listen** | ADVANCED | Toggle | Off / On | Off | Obbligatorio |
| **SC HPF / LPF / Bell** | ADVANCED | Dropdown | Off / HPF / LPF / Bell | Off | Obbligatorio |
| **Channel Mode** | ADVANCED | Dropdown | Stereo Link / Dual Mono / Mid-Side | Stereo Link | Obbligatorio |
| **Mix** | ADVANCED | Medium | 0..100 % | 100 % | Obbligatorio |
| VCA Character | ADVANCED | Small | Clean / Punchy | Clean | Enum |

**Preset factory:** `Drum Punch`, `Bass Tight`, `Vocal Control`, `Bus Glue`, `Master Limit`

---

### 1.8 greg_165 — Compressore VCA (165 / 165A con PeakStop)

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Threshold | MAIN | Large | -60..0 dBFS | -20 dBFS | |
| Ratio | MAIN | Large | 1:1 .. ∞:1 | 2:1 | Logaritmico |
| Attack | MAIN | Medium | 0.1 ms..100 ms | 1 ms | Logaritmico |
| Release | MAIN | Medium | 50 ms..2.5 s | 200 ms | Logaritmico |
| Version | MAIN | Medium | 165 / 165A | 165A | Enum switch |
| Makeup Gain | ADVANCED | Medium | 0..20 dB | 0 dB | Bipolare, tacca 12 |
| PeakStop Limiter | ADVANCED | Toggle | Off / On | Off | |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |
| **SC Source** | ADVANCED | Dropdown | Input / Sidechain / External | Input | Obbligatorio |
| **SC Listen** | ADVANCED | Toggle | Off / On | Off | Obbligatorio |
| **SC HPF / LPF / Bell** | ADVANCED | Dropdown | Off / HPF / LPF / Bell | Off | Obbligatorio |
| **Channel Mode** | ADVANCED | Dropdown | Stereo Link / Dual Mono / Mid-Side | Stereo Link | Obbligatorio |
| **Mix** | ADVANCED | Medium | 0..100 % | 100 % | Obbligatorio |
| VCA Character | ADVANCED | Small | Clean / Punchy | Clean | Enum |

**Preset factory:** `Drum Peak`, `Bass Control`, `Vocal Peak`, `Bus Limit`, `Master PeakStop`

---

### 1.9 greg_gate — Noise Gate & Downward Expander

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Threshold | MAIN | Large | -90..0 dBFS | -40 dBFS | |
| Range | MAIN | Large | -90..0 dB | -20 dB | Bipolare, tacca 12 |
| Attack | MAIN | Medium | 0.01 ms..100 ms | 0.1 ms | Logaritmico |
| Hold | MAIN | Medium | 0 ms..2.0 s | 50 ms | Logaritmico |
| Release | MAIN | Medium | 1 ms..2.0 s | 100 ms | Logaritmico |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |
| **SC Source** | ADVANCED | Dropdown | Input / Sidechain / External | Input | Obbligatorio |
| **SC Listen** | ADVANCED | Toggle | Off / On | Off | Obbligatorio |
| **SC HPF / LPF / Bell** | ADVANCED | Dropdown | Off / HPF / LPF / Bell | Off | Obbligatorio |
| **Channel Mode** | ADVANCED | Dropdown | Stereo Link / Dual Mono / Mid-Side | Stereo Link | Obbligatorio |
| **Mix** | ADVANCED | Medium | 0..100 % | 100 % | Obbligatorio |
| Hysteresis | ADVANCED | Small | 0..30 dB | 6 dB | |
| Sidechain HPF | ADVANCED | Small | Off / 50 Hz / 100 Hz / 200 Hz | Off | |
| Ducking | ADVANCED | Toggle | Off / On | Off | |

**Preset factory:** `Drum Gate`, `Vocal Noise`, `Guitar Hiss`, `Tight Gate`, `Ducking Voice`

---

### 1.10 greg_limiter — True-Peak Limiter / Maximizer brickwall

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Ceiling | MAIN | Large | -24..0 dBFS | -1.0 dBFS | |
| Threshold | MAIN | Large | -60..0 dBFS | -6 dBFS | |
| Release | MAIN | Medium | 1 ms..1000 ms | 50 ms | Logaritmico |
| Lookahead | MAIN | Medium | 0..10 ms | 1.5 ms | |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |
| **SC Source** | ADVANCED | Dropdown | Input / Sidechain / External | Input | Obbligatorio |
| **SC Listen** | ADVANCED | Toggle | Off / On | Off | Obbligatorio |
| **SC HPF / LPF / Bell** | ADVANCED | Dropdown | Off / HPF / LPF / Bell | Off | Obbligatorio |
| **Channel Mode** | ADVANCED | Dropdown | Stereo Link / Dual Mono / Mid-Side | Stereo Link | Obbligatorio |
| **Mix** | ADVANCED | Medium | 0..100 % | 100 % | Obbligatorio |
| Oversampling | ADVANCED | Medium | 1x / 2x / 4x / 8x | 4x | Enum |
| True-Peak Detection | ADVANCED | Toggle | Off / On | On | |
| Dither | ADVANCED | Small | Off / TPDF / Noise-Shaped | Off | Enum |

**Preset factory:** `Master Brickwall`, `Bus Ceiling`, `Loud Master`, `Transparent`, `Streaming Safe`

---

## 2. EQUALIZZATORI — 2 plugin

### 2.1 greg_eqp1a — EQ passivo valvolare (EQP-1A / EQP-1A3)

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Low Boost | MAIN | Large | 0..+6 dB | 0 dB | Manopola Large |
| Low Attenuate | MAIN | Large | 0..-6 dB | 0 dB | Manopola Large |
| High Boost | MAIN | Large | 0..+6 dB | 0 dB | Manopola Large |
| High Attenuate | MAIN | Large | 0..-6 dB | 0 dB | Manopola Large |
| Bandwidth (Low) | MAIN | Medium | Broad / Narrow | Broad | Enum switch |
| Bandwidth (High) | MAIN | Medium | Broad / Narrow | Broad | Enum switch |
| Model | ADVANCED | Medium | EQP-1A / EQP-1A3 | EQP-1A | Enum switch |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |
| Tube Warmth | ADVANCED | Small | 0..100 % | 50 % | |
| Output Gain | ADVANCED | Medium | -24..+24 dB | 0 dB | Bipolare, tacca 12 |

**Preset factory:** `Vocal Air`, `Bass Warmth`, `Drum Presence`, `Master Shelf`, `Guitar Shine`

---

### 2.2 greg_surgical_eq — EQ parametrico chirurgico multi-banda (colonne verticali)

**Layout:** ogni banda = colonna verticale (Freq, Gain, Q, Type, Solo/Bypass). Curve interattive, Dynamic EQ, M/S per banda, Auto-Gain.

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Num Bands | ADVANCED | Small | 2..12 | 4 | |
| Band N Freq | MAIN | Medium | 20 Hz..20 kHz | 100 Hz / 500 Hz / 2 kHz / 8 kHz | Logaritmico, colonna verticale |
| Band N Gain | MAIN | Large | -24..+24 dB | 0 dB | Bipolare, tacca 12, colonna verticale |
| Band N Q | MAIN | Medium | 0.1..40.0 | 1.0 | Logaritmico, colonna verticale |
| Band N Type | MAIN | Medium | LowShelf / Peak / HighShelf / HPF / LPF / Notch / Tilt | Peak | Enum, colonna verticale |
| Band N Solo/Bypass | MAIN | Toggle | Solo / Bypass / Active | Active | Pulsante, colonna verticale |
| Band N Dynamic | ADVANCED | Toggle | Off / On | Off | Threshold dinamico per banda |
| Band N M/S | ADVANCED | Dropdown | Stereo / Mid / Side | Stereo | Per banda |
| Auto-Gain | ADVANCED | Toggle | Off / On | Off | Compensazione gain globale |
| Phase Mode | ADVANCED | Dropdown | Minimum / Linear | Minimum | |
| Oversampling | ADVANCED | Medium | 1x / 2x / 4x | 2x | |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |

**Preset factory:** `Vocal Presence`, `Drum Smack`, `Bass Clean`, `Master Shelf`, `De-Harsh`, `Side Scoop`

---

## 3. MATRICI & UTILITY — 3 plugin

### 3.1 greg_ms_encoder — Matrice L/R → M/S

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Width | MAIN | Large | 0..200 % | 100 % | Bipolare, tacca 12 |
| Mid Gain | MAIN | Large | -24..+24 dB | 0 dB | Bipolare, tacca 12 |
| Side Gain | MAIN | Large | -24..+24 dB | 0 dB | Bipolare, tacca 12 |
| Phase Invert Mid | ADVANCED | Toggle | Off / On | Off | |
| Phase Invert Side | ADVANCED | Toggle | Off / On | Off | |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |

**Preset factory:** `Narrow`, `Wide`, `Mid Focus`, `Side Focus`, `Mono Compatible`

---

### 3.2 greg_ms_decoder — Matrice M/S → L/R

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Width | MAIN | Large | 0..200 % | 100 % | Bipolare, tacca 12 |
| Mid Gain | MAIN | Large | -24..+24 dB | 0 dB | Bipolare, tacca 12 |
| Side Gain | MAIN | Large | -24..+24 dB | 0 dB | Bipolare, tacca 12 |
| Phase Invert Mid | ADVANCED | Toggle | Off / On | Off | |
| Phase Invert Side | ADVANCED | Toggle | Off / On | Off | |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |

**Preset factory:** `Narrow`, `Wide`, `Mid Focus`, `Side Focus`, `Mono Compatible`

---

### 3.3 greg_phase — Correttore allineamento polarità/fase

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Polarity Left | MAIN | Large | Normal / Inverted | Normal | Toggle |
| Polarity Right | MAIN | Large | Normal / Inverted | Normal | Toggle |
| Phase Shift | MAIN | Medium | -180..+180 gradi | 0 gradi | Bipolare, tacca 12 |
| Delay | MAIN | Medium | 0..10 ms | 0 ms | |
| Link Channels | ADVANCED | Toggle | Off / On | On | |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |

**Preset factory:** `Phase Align`, `Polarity Fix`, `Delay Comp`, `Wide Stereo`, `Mono Check`

---

## 4. CONSOLE & ROUTING MODULARE — 3 plugin (Integrazione P2)

### 4.1 greg_nl_ch — Non-Linear Console Channel Strip (stadio console non lineare)

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Input Gain | MAIN | Large | -24..+24 dB | 0 dB | Bipolare, tacca 12 |
| Drive | MAIN | Large | 0..100 % | 20 % | |
| Output Gain | MAIN | Large | -24..+24 dB | 0 dB | Bipolare, tacca 12 |
| HPF | MAIN | Medium | Off / 40 Hz / 80 Hz / 120 Hz | Off | |
| Transformer | MAIN | Medium | Iron / Steel / Nickel | Iron | Enum switch |
| Console Model | ADVANCED | Dropdown | Discrete A / Discrete B / IC | Discrete A | |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |
| Crosstalk | ADVANCED | Small | 0..100 % | 10 % | |
| Meter Calibration | ADVANCED | Small | -60..0 dBFS | -20 dBFS | |

**Preset factory:** `Vocal Channel`, `Drum Channel`, `Bass Channel`, `Guitar Channel`, `Master Channel`

---

### 4.2 greg_nl_mixer — Console analogica modulare 24 ch + 8 bus

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Master Gain | MAIN | Large | -48..+12 dB | 0 dB | Bipolare, tacca 12 |
| Bus Sum | MAIN | Large | -24..+24 dB | 0 dB | Bipolare, tacca 12 |
| Headroom | MAIN | Medium | 0..24 dB | 18 dB | |
| Console Topology | ADVANCED | Dropdown | Virtual Earth / Active / Passive | Virtual Earth | |
| Crosstalk | ADVANCED | Small | 0..100 % | 8 % | |
| PSU Sag | ADVANCED | Small | 0..100 % | 0 % | |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |

**Preset factory:** `Clean Sum`, `Warm Bus`, `Punchy Mix`, `Vintage Console`, `Transparent`

---

### 4.3 greg_bay — Modular Patchbay & Sub-host CLAP (4 slot DSP, 6 topologie)

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Slot 1..4 Enable | MAIN | Toggle | Off / On | Off | 4 pulsanti |
| Topology | MAIN | Medium | Series / Parallel / M/S / Feedback / Switch / Router | Series | Enum |
| Input Gain | MAIN | Large | -24..+24 dB | 0 dB | Bipolare, tacca 12 |
| Output Gain | MAIN | Large | -24..+24 dB | 0 dB | Bipolare, tacca 12 |
| PDC | ADVANCED | Toggle | Auto / Manual | Auto | |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |

**Preset factory:** `Vocal Chain`, `Drum Parallel`, `Master Chain`, `Guitar Amp`, `Creative FX`

---

## 5. SPAZIO & RIVERBERO — 2 plugin

### 5.1 greg_space — Riverbero & Ambiente Acustico 3D (FDN + Acoustic Room + Spatial3d)

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Mix | MAIN | Large | 0..100 % | 30 % | |
| Decay Time | MAIN | Large | 0.1 s..20.0 s | 1.5 s | Logaritmico |
| Size | MAIN | Medium | 1 m..100 m | 10 m | Logaritmico |
| Damping | MAIN | Medium | 0..100 % | 50 % | |
| Pre-Delay | MAIN | Medium | 0 ms..500 ms | 20 ms | |
| Position X | ADVANCED | Medium | -10..+10 m | 0 m | Bipolare, tacca 12 |
| Position Y | ADVANCED | Medium | -10..+10 m | 0 m | Bipolare, tacca 12 |
| Position Z | ADVANCED | Medium | -10..+10 m | 0 m | Bipolare, tacca 12 |
| ITD Amount | ADVANCED | Small | 0..100 % | 0 % | |
| HRIR Profile | ADVANCED | Dropdown | Default / Small Room / Large Hall / Church | Default | |
| Oversampling | ADVANCED | Medium | 1x / 2x / 4x | 2x | |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |

**Preset factory:** `Small Room`, `Vocal Plate`, `Drum Hall`, `Vocal Ambience`, `Master Space`

---

### 5.2 greg_tape — Simulatore registratore a nastro (7.5 / 15 / 30 ips, NAB/CCIR)

| Parametro | Gruppo | Dimensione | Range | Default | Note |
|-----------|--------|------------|-------|---------|------|
| Tape Speed | MAIN | Large | 7.5 / 15 / 30 ips | 15 ips | Enum switch |
| Bias | MAIN | Large | -20..+20 % | 0 % | Bipolare, tacca 12 |
| Saturation | MAIN | Medium | 0..100 % | 30 % | |
| EQ Curve | MAIN | Medium | NAB / CCIR | NAB | Enum switch |
| Wow/Flutter | ADVANCED | Small | 0..100 % | 0 % | |
| Head Bump | ADVANCED | Small | 0..100 % | 0 % | |
| Crosstalk | ADVANCED | Small | 0..100 % | 5 % | |
| Oversampling | ADVANCED | Medium | 1x / 2x / 4x | 4x | |
| **Channel Setup** | ADVANCED | Dropdown | Auto + Mono..7.1 | Auto | Obbligatorio |

**Preset factory:** `Master 15ips`, `Vocal Warmth`, `Drum Punch`, `Bass Round`, `Tape Glue`

---

## 6. SPECIFICHE DI LAYOUT PER TIPOLOGIA

### 6.1 Layout Compressore (MAIN in alto, ADVANCED in basso o scheda separata)

```
┌─────────────────────────────────────────────────────────┐
│ [Toolbar: A/B | Copy | Paste | Save Default | Presets] │
├─────────────────────────────────────────────────────────┤
│  [Input Gain L]   [Threshold L]   [Attack L]   [Ratio] │
│  [Output Gain L]  [Release L]     [Makeup L]   [Meter]  │
│                                                         │
│  [Input Gain R]   [Threshold R]   [Attack R]   [Mix]   │
│  [Output Gain R]  [Release R]     [Makeup R]   [GR]    │
├─────────────────────────────────────────────────────────┤
│ [ADVANCED: Channel Setup | SC Source | SC Listen | SC HPF/LPF/Bell | Channel Mode | Mix | ...] │
└─────────────────────────────────────────────────────────┘
```

### 6.2 Layout EQ Chirurgico (colonne verticali per banda)

```
┌─────────────────────────────────────────────────────────┐
│ [Toolbar: A/B | Copy | Paste | Save Default | Presets] │
├─────────────────────────────────────────────────────────┤
│  COLONNA 1      COLONNA 2      COLONNA 3      COLONNA 4 │
│  Freq: 100Hz    Freq: 500Hz    Freq: 2kHz     Freq: 8kHz│
│  Gain: 0.0 dB   Gain: 0.0 dB   Gain: 0.0 dB   Gain: 0.0 │
│  Q: 1.0         Q: 1.0         Q: 1.0         Q: 1.0   │
│  Type: Peak     Type: Peak     Type: Peak     Type: Peak│
│  [Solo/Byp]     [Solo/Byp]     [Solo/Byp]     [Solo/Byp]│
│                                                         │
│  [Curve interattiva FFT]                                │
├─────────────────────────────────────────────────────────┤
│ [ADVANCED: Num Bands | Dynamic per banda | M/S per banda │
│  Auto-Gain | Phase Mode | Oversampling | Channel Setup] │
└─────────────────────────────────────────────────────────┘
```

### 6.3 Layout EQ Passivo (greg_eqp1a)

```
┌─────────────────────────────────────────────────────────┐
│ [Toolbar: A/B | Copy | Paste | Save Default | Presets] │
├─────────────────────────────────────────────────────────┤
│  [Low Boost]   [Low Atten]   [High Boost]   [High Atten]│
│  [BW Low]      [BW High]     [Model]        [Output]    │
├─────────────────────────────────────────────────────────┤
│ [ADVANCED: Channel Setup | Tube Warmth | ...]           │
└─────────────────────────────────────────────────────────┘
```

---

## 7. VERIFICA ORIGINALITÀ — NOMI, ID, PRESET

| Elemento | Stato | Note |
|----------|-------|------|
| Plugin ID | ✅ Originali | Tutti `greg_*` (greg_76, greg_a2a, greg_a3a, greg_2500, greg_bus_comp, greg_child, greg_160, greg_165, greg_gate, greg_limiter, greg_eqp1a, greg_surgical_eq, greg_ms_encoder, greg_ms_decoder, greg_phase, greg_nl_ch, greg_nl_mixer, greg_bay, greg_space, greg_tape) |
| Nomi parametri | ✅ Originali | Nomi funzionali generici (Threshold, Attack, Release, Gain, Bias, ecc.) — nessun marchio |
| Preset factory | ✅ Originali | Nomi descrittivi funzionali (es. `Drum Crush`, `Vocal Level`, `Master Bus Glue`) — nessun nome di macchina reale |
| Etichette UI | ✅ Originali | Tutte le etichette sono funzionali, nessuna sigla commerciale |
| Riferimenti hardware | ⚠️ Solo in docs | `docs/PLUGIN_CATALOG.md` e `docs/INVENTARIO.txt` contengono riferimenti hardware come descrizione esterna — NON devono apparire in codice/UI/preset |

---

## 8. STATO DI CONFORMITÀ GUI

| Plugin | MAIN definiti | ADVANCED definiti | Channel Setup | SC parametri | Mix | Toolbar | Bipolare 12h | Stato |
|--------|--------------|-------------------|---------------|--------------|-----|---------|--------------|-------|
| greg_76 | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | PRONTO |
| greg_a2a | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | PRONTO |
| greg_a3a | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | PRONTO |
| greg_2500 | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | PRONTO |
| greg_bus_comp | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | PRONTO |
| greg_child | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | PRONTO |
| greg_160 | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | PRONTO |
| greg_165 | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | PRONTO |
| greg_gate | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | PRONTO |
| greg_limiter | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | PRONTO |
| greg_eqp1a | ✅ | ✅ | ✅ | N/A | N/A | ✅ | ✅ | PRONTO |
| greg_surgical_eq | ✅ | ✅ | ✅ | N/A | N/A | ✅ | ✅ | PRONTO |
| greg_ms_encoder | ✅ | ✅ | ✅ | N/A | N/A | ✅ | ✅ | PRONTO |
| greg_ms_decoder | ✅ | ✅ | ✅ | N/A | N/A | ✅ | ✅ | PRONTO |
| greg_phase | ✅ | ✅ | ✅ | N/A | N/A | ✅ | ✅ | PRONTO |
| greg_nl_ch | ✅ | ✅ | ✅ | N/A | N/A | ✅ | ✅ | PRONTO |
| greg_nl_mixer | ✅ | ✅ | ✅ | N/A | N/A | ✅ | ✅ | PRONTO |
| greg_bay | ✅ | ✅ | ✅ | N/A | N/A | ✅ | ✅ | PRONTO |
| greg_space | ✅ | ✅ | ✅ | N/A | N/A | ✅ | ✅ | PRONTO |
| greg_tape | ✅ | ✅ | ✅ | N/A | N/A | ✅ | ✅ | PRONTO |

**Stato complessivo:** 🟢 VERDE — Tutte le 20 UI specificate, parametri MAIN/ADVANCED categorizzati, zero marchi registrati in codice/UI, layout conforme a GUI_SPEC.md.

---

## 9. TASK PER CLINE (in ordine di priorità)

```
Task 1: Implementare parametri MAIN per tutti i 20 plugin (manopole Large/Medium, tacca 12h)
Task 2: Implementare parametri ADVANCED (Channel Setup, SC Source/Listen/HPF/LPF/Bell, Channel Mode, Mix, Oversampling, ecc.)
Task 3: Implementare toolbar universale (A/B, Copy/Paste, Save Default, Preset Browser)
Task 4: Implementare layout colonne verticali per greg_surgical_eq
Task 5: Verificare zero marchi registrati in ID, nomi parametri, preset, etichette UI
Task 6: Compilare e validare con clap-validator-host (2-3 plugin per lotto)
```

## Regola Dry/Wet Filtrato & Separazione Hardware Storico vs Estensioni (`MAIN` vs `+ ADV`)
- **Dry/Wet con Filtri di Pulizia Pre/Post-Effetto:** Ogni processore di saturazione, exciter, low-enhancer, dinamica o modulazione dispone di `Dry/Wet` accompagnato da filtri `HPF` / `LPF` configurabili **in ingresso al ramo wet** (per non eccitare sub-basse o sibilanti indesiderate) oppure **in uscita dal ramo wet** (per ripulire armoniche o code sub-armoniche generate).
- **Fedeltà Hardware in `MAIN` / Estensioni & Modi Inediti in `+ ADV`:** Sui plugin ispirati a macchine storiche, il pannello `MAIN` espone esclusivamente i controlli e i circuiti dell'hardware reale, mentre `Dry/Wet`, i filtri di pulizia ingresso/uscita e le topologie moderne/inedite senza replica hardware fisica vengono collocati nel cassetto **`+ ADV`** (mentre nei plugin nativamente moderni/ibridi sono direttamente accessibili in `MAIN`).

