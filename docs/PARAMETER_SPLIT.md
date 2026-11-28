# Greg Audio — Division Parametri MAIN / ADVANCED per Plugin (Suite Analog-Vibe)

> **Regole vincolanti applicate:**
> - **Zero marchi registrati**: Nomi tecnici `Greg_` only; niente Neve, SSL, Pultec, API, Fairchild, Urei, 1176, LA-2A, ecc.
> - **Stile hardware flat 2D**: Pannelli `#181A1F`/`#20232A`, accento ambra `#E5A93B`, manopole con tacca a ore 12 sui controlli bipolari.
> - **Gerarchia a due livelli**: **Main Panel** (sempre visibile, controlli essenziali) + **Pannello Avanzato `+ ADV`** (tarature interne, drift, crosstalk, oversampling, Channel Setup).
> - **Dimensioni manopola**: `Large` 64 px (controlli *hero*), `Medium` 48 px (controlli secondari), `Small` 36 px (riservato).
> - **Layout celle**: `VStack` 3 fasce — Label (18 px) • Controllo (48–68 px) • Valore formattato ambra (18 px).
> - **Tutti i compressori** espongono `Threshold` selezionabile e automabile.

---

## Indice Plugin Implementati (20)

| # | Plugin ID | Categoria | Archetipo GUI |
|---|-----------|-----------|---------------|
| 1 | `greg_76` | FET Compressor | Compressori & Dinamica |
| 2 | `greg_a2a` | Opto Compressor (Silverface/Vintage) | Compressori & Dinamica |
| 3 | `greg_a3a` | Opto Compressor (API 2520 style) | Compressori & Dinamica |
| 4 | `greg_2500` | VCA Bus Compressor | Compressori & Dinamica |
| 5 | `greg_bus_comp` | VCA Bus Compressor (G-Series style) | Compressori & Dinamica |
| 6 | `greg_child` | Vari-Mu Compressor | Compressori & Dinamica |
| 7 | `greg_160` | VCA/RMS Compressor (160VU/X/A) | Compressori & Dinamica |
| 8 | `greg_165` | VCA/Peak Compressor (165/165A) | Compressori & Dinamica |
| 9 | `greg_gate` | Gate/Expander | Compressori & Dinamica |
|10 | `greg_limiter` | True-Peak Brickwall Limiter | Compressori & Dinamica |
|11 | `greg_eqp1a` | Passive Program EQ (Tube) | Equalizzatori (Vintage Tube/Opto) |
|12 | `greg_surgical_eq` | Multi-band Surgical EQ | EQ a Colonne Verticali |
|13 | `greg_ms_encoder` | Mid/Side Encoder | Matrici & Fase |
|14 | `greg_ms_decoder` | Mid/Side Decoder | Matrici & Fase |
|15 | `greg_phase` | Phase Alignment / Polarity | Matrici & Fase |
|16 | `greg_nl_ch` | Non-Linear Channel Strip | Canali & Console |
|17 | `greg_nl_mixer` | Non-Linear Console Mixer | Canali & Console |
|18 | `greg_bay` | Modular Routing Bay | Canali & Console |
|19 | `greg_space` | Hybrid Reverb / 3D Space | Riverberi & Spazio 3D |
|20 | `greg_tape` | Tape Machine Simulator | Saturatori & Nastro |

---

## 1. `greg_76` — FET Compressor (Ultra-Fast, All-Buttons)

### MAIN — Main Panel (Always Visible)
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `threshold` | Float | **Large** | 0 dB | -60 … 0 dB | **Obbligatorio** su tutti i compressori |
| `ratio` | Float | **Medium** | 4.0 | 1.0 … 20.0 (+ All-Buttons) | Rotativo continuo; All-Buttons = valore speciale |
| `attack` | Float | **Medium** | 0.3 ms | 0.02 … 50 ms | Log scale |
| `release` | Float | **Medium** | 100 ms | 10 … 1000 ms | Log scale |
| `output` / `makeup` | Float | **Large** | 0 dB | -24 … +24 dB | Gain di compensazione |
| `input` | Float | **Medium** | 0 dB | -24 … +24 dB | Trim ingresso |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | Dry/Wet parallelo fase-compensato |
| `stereo_link` | ToggleSwitch | — | On | Off / On | 100 % Linked = max key across ch |
| `sidechain_hpf` | DropdownSelect | — | Off | Off / 20 … 500 Hz | Filtro sidechain passa-alto |
| `meter_gr` | Meter | — | — | -30 … 0 dB | Gain Reduction reale (telemetria atomica) |

### ADVANCED — Pannello `+ ADV` (Hidden)
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `transformer_iron` | Float | 0 % | 0 … 100 % | Saturazione trasformatore in/out (isteresi) |
| `psu_sag` | Float | 0 % | 0 … 100 % | Calo alimentazione sotto carico transitorio |
| `analog_drift` | Float | 0 % | 0 … 100 % | Micro-tolleranze L/R deterministiche (seed per istanza) |
| `crosstalk` | Float | -80 dB | -120 … -40 dB | Crosstalk adiacente canali (L↔R) |
| `oversampling` | DropdownSelect | 1x | 1x / 2x / 4x / 8x | ADAA2; latenza compensata su Dry |
| `channel_setup` | DropdownSelect | Stereo | Mono / Stereo / LCR / Quad / 5.0 / 5.1 / 7.0 / 7.1 | Layout I/O negoziato col host |
| `external_sidechain` | ToggleSwitch | Off | Off / On | Attiva porta Aux Sidechain |
| `auto_gain` | ToggleSwitch | Off | Off / On | Calibrato 0 VU = −18 dBFS |

---

## 2. `greg_a2a` — Opto Compressor (Silverface / Vintage Tube)

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `threshold` | Float | **Large** | 0 dB | -60 … 0 dB | |
| `ratio` | Float | **Medium** | 3.0 | 1.5 … 10.0 | Program-dependent |
| `attack` | Float | **Medium** | 10 ms | 1 … 100 ms | Due stadi di rilascio interni |
| `release` | Float | **Medium** | 500 ms | 50 … 3000 ms | Program-dependent dual-stage |
| `output` | Float | **Large** | 0 dB | -24 … +24 dB | |
| `input` | Float | **Medium** | 0 dB | -24 … +24 dB | |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | |
| `stereo_link` | ToggleSwitch | On | Off / On | |
| `sidechain_hpf` | DropdownSelect | Off | Off / 20 … 500 Hz | |
| `meter_gr` | Meter | — | — | -30 … 0 dB | |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `transformer_iron` | Float | 15 % | 0 … 100 % | Trasformatore ingresso/uscita |
| `tube_bias` | Float | 50 % | 0 … 100 % | Bias stadio valvolare makeup |
| `psu_sag` | Float | 10 % | 0 … 100 % | |
| `analog_drift` | Float | 5 % | 0 … 100 % | Tolleranze cella opto L/R |
| `crosstalk` | Float | -85 dB | -120 … -40 dB | |
| `oversampling` | DropdownSelect | 2x | 1x / 2x / 4x / 8x | |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |
| `external_sidechain` | ToggleSwitch | Off | Off / On | |
| `auto_gain` | ToggleSwitch | Off | Off / On | |

---

## 3. `greg_a3a` — Opto Compressor (Discrete Class-A / 2520 Style)

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `threshold` | Float | **Large** | 0 dB | -60 … 0 dB | |
| `ratio` | Float | **Medium** | 3.0 | 1.5 … 10.0 | |
| `attack` | Float | **Medium** | 10 ms | 1 … 100 ms | |
| `release` | Float | **Medium** | 500 ms | 50 … 3000 ms | Dual-stage program-dependent |
| `output` | Float | **Large** | 0 dB | -24 … +24 dB | |
| `input` | Float | **Medium** | 0 dB | -24 … +24 dB | |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | |
| `stereo_link` | ToggleSwitch | On | Off / On | |
| `sidechain_hpf` | DropdownSelect | Off | Off / 20 … 500 Hz | |
| `meter_gr` | Meter | — | — | -30 … 0 dB | |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `transformer_iron` | Float | 10 % | 0 … 100 % | Solo trasformatore uscita |
| `psu_sag` | Float | 5 % | 0 … 100 % | |
| `analog_drift` | Float | 3 % | 0 … 100 % | |
| `crosstalk` | Float | -90 dB | -120 … -40 dB | |
| `oversampling` | DropdownSelect | 2x | 1x / 2x / 4x / 8x | |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |
| `external_sidechain` | ToggleSwitch | Off | Off / On | |
| `auto_gain` | ToggleSwitch | Off | Off / On | |

---

## 4. `greg_2500` — VCA Bus Compressor (Feed-Forward)

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `threshold` | Float | **Large** | 0 dB | -60 … 0 dB | |
| `ratio` | Float | **Medium** | 4.0 | 1.5 … 10.0 | |
| `attack` | Float | **Medium** | 30 ms | 0.1 … 100 ms | |
| `release` | Float | **Medium** | 200 ms | 50 … 2000 ms | Auto/Manual |
| `output` | Float | **Large** | 0 dB | -24 … +24 dB | |
| `input` | Float | **Medium** | 0 dB | -24 … +24 dB | |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | |
| `stereo_link` | ToggleSwitch | On | Off / On | |
| `sidechain_hpf` | DropdownSelect | 60 Hz | Off / 20 … 500 Hz | |
| `meter_gr` | Meter | — | — | -30 … 0 dB | |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `transformer_iron` | Float | 5 % | 0 … 100 % | Bus transformer |
| `psu_sag` | Float | 10 % | 0 … 100 % | |
| `analog_drift` | Float | 2 % | 0 … 100 % | |
| `crosstalk` | Float | -95 dB | -120 … -40 dB | |
| `oversampling` | DropdownSelect | 4x | 1x / 2x / 4x / 8x | |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |
| `external_sidechain` | ToggleSwitch | Off | Off / On | |
| `auto_gain` | ToggleSwitch | Off | Off / On | |

---

## 5. `greg_bus_comp` — VCA Bus Compressor (G-Series Style)

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `threshold` | Float | **Large** | 0 dB | -60 … 0 dB | |
| `ratio` | Float | **Medium** | 4.0 | 1.5 … 10.0 | |
| `attack` | Float | **Medium** | 30 ms | 0.1 … 100 ms | |
| `release` | Float | **Medium** | 200 ms | 50 … 2000 ms | Auto/Manual |
| `output` | Float | **Large** | 0 dB | -24 … +24 dB | |
| `input` | Float | **Medium** | 0 dB | -24 … +24 dB | |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | |
| `stereo_link` | ToggleSwitch | On | Off / On | |
| `sidechain_hpf` | DropdownSelect | 60 Hz | Off / 20 … 500 Hz | |
| `meter_gr` | Meter | — | — | -30 … 0 dB | |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `transformer_iron` | Float | 5 % | 0 … 100 % | Bus transformer |
| `psu_sag` | Float | 10 % | 0 … 100 % | |
| `analog_drift` | Float | 2 % | 0 … 100 % | |
| `crosstalk` | Float | -95 dB | -120 … -40 dB | |
| `oversampling` | DropdownSelect | 4x | 1x / 2x / 4x / 8x | |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |
| `external_sidechain` | ToggleSwitch | Off | Off / On | |
| `auto_gain` | ToggleSwitch | Off | Off / On | |

---

## 6. `greg_child` — Vari-Mu Compressor (670/660 Style)

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `threshold` | Float | **Large** | 0 dB | -60 … 0 dB | |
| `ratio` | Float | **Medium** | 4.0 | 1.5 … 20.0 | Vari-Mu curva continua |
| `attack` | Float | **Medium** | 30 ms | 0.5 … 50 ms | |
| `release` | Float | **Medium** | 300 ms | 50 … 3000 ms | 6 posizioni time-constant |
| `output` | Float | **Large** | 0 dB | -24 … +24 dB | |
| `input` | Float | **Medium** | 0 dB | -24 … +24 dB | |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | |
| `time_constants` | DropdownSelect | Pos 3 | Pos 1 … Pos 6 | Attack/Release paired |
| `stereo_link` | ToggleSwitch | On | Off / On | Inter-channel coupling |
| `sidechain_hpf` | DropdownSelect | Off | Off / 20 … 500 Hz | |
| `meter_gr` | Meter | — | — | -30 … 0 dB | |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `transformer_iron` | Float | 20 % | 0 … 100 % | Trasformatori ingresso/uscita/balun |
| `tube_bias` | Float | 50 % | 0 … 100 % | Bias valvole controllo guadagno |
| `psu_sag` | Float | 25 % | 0 … 100 % | |
| `analog_drift` | Float | 8 % | 0 … 100 % | Tolleranze L/R valvole paired |
| `crosstalk` | Float | -75 dB | -120 … -40 dB | |
| `oversampling` | DropdownSelect | 4x | 1x / 2x / 4x / 8x | |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |
| `external_sidechain` | ToggleSwitch | Off | Off / On | |
| `auto_gain` | ToggleSwitch | Off | Off / On | |

---

## 7. `greg_160` — VCA/RMS Compressor (160VU/X/A Unified)

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `threshold` | Float | **Large** | 0 dB | -60 … 0 dB | |
| `ratio` | Float | **Medium** | 4.0 | 1.5 … ∞ (Limiting) | ∞ = Limiter mode |
| `attack` | Float | **Medium** | 1 ms | 0.1 … 10 ms | Ultra-fast VCA |
| `release` | Float | **Medium** | 100 ms | 50 … 3000 ms | Program-dependent |
| `output` | Float | **Large** | 0 dB | -24 … +24 dB | |
| `input` | Float | **Medium** | 0 dB | -24 … +24 dB | |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | |
| `detector` | DropdownSelect | RMS | Peak / RMS | Tipo rilevatore |
| `stereo_link` | ToggleSwitch | On | Off / On | |
| `sidechain_hpf` | DropdownSelect | Off | Off / 20 … 500 Hz | |
| `meter_gr` | Meter | — | — | -30 … 0 dB | |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `transformer_iron` | Float | 0 % | 0 … 100 % | Solo modello X/A |
| `psu_sag` | Float | 5 % | 0 … 100 % | |
| `analog_drift` | Float | 2 % | 0 … 100 % | |
| `crosstalk` | Float | -95 dB | -120 … -40 dB | |
| `oversampling` | DropdownSelect | 2x | 1x / 2x / 4x / 8x | |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |
| `external_sidechain` | ToggleSwitch | Off | Off / On | |
| `auto_gain` | ToggleSwitch | Off | Off / On | |

---

## 8. `greg_165` — VCA/Peak Compressor (165/165A PeakStop)

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `threshold` | Float | **Large** | 0 dB | -60 … 0 dB | |
| `ratio` | Float | **Medium** | 4.0 | 1.5 … ∞ (PeakStop) | |
| `attack` | Float | **Medium** | 0.05 ms | 0.01 … 5 ms | Peak detector |
| `release` | Float | **Medium** | 50 ms | 10 … 1000 ms | |
| `output` | Float | **Large** | 0 dB | -24 … +24 dB | |
| `input` | Float | **Medium** | 0 dB | -24 … +24 dB | |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | |
| `overshoot` | Float | **Medium** | 20 % | 0 … 100 % | Headroom pre-limiting |
| `stereo_link` | ToggleSwitch | On | Off / On | |
| `sidechain_hpf` | DropdownSelect | Off | Off / 20 … 500 Hz | |
| `meter_gr` | Meter | — | — | -30 … 0 dB | |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `transformer_iron` | Float | 0 % | 0 … 100 % | |
| `psu_sag` | Float | 5 % | 0 … 100 % | |
| `analog_drift` | Float | 1 % | 0 … 100 % | |
| `crosstalk` | Float | -100 dB | -120 … -40 dB | |
| `oversampling` | DropdownSelect | 4x | 1x / 2x / 4x / 8x | |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |
| `external_sidechain` | ToggleSwitch | Off | Off / On | |

---

## 9. `greg_gate` — Gate / Expander

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `threshold` | Float | **Large** | -40 dB | -80 … 0 dB | **Obbligatorio** |
| `ratio` | Float | **Medium** | 10.0 | 1.0 … 100.0 (∞ = Gate) | |
| `attack` | Float | **Medium** | 0.1 ms | 0.01 … 10 ms | |
| `hold` | Float | **Medium** | 10 ms | 0 … 500 ms | Hold time |
| `release` | Float | **Medium** | 100 ms | 10 … 2000 ms | |
| `range` | Float | **Medium** | -80 dB | -120 … 0 dB | Depth (floor) |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | |
| `detector` | DropdownSelect | Peak | Peak / RMS | |
| `sidechain_hpf` | DropdownSelect | Off | Off / 20 … 500 Hz | |
| `look_ahead` | Float | **Small** | 1 ms | 0 … 5 ms | Anticipo apertura |
| `meter_gr` | Meter | — | — | -120 … 0 dB | Gain Reduction (chiusura) |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `hysteresis` | Float | 3 dB | 0 … 12 dB | Isteresi apertura/chiusura |
| `psu_sag` | Float | 0 % | 0 … 100 % | |
| `analog_drift` | Float | 1 % | 0 … 100 % | |
| `crosstalk` | Float | -100 dB | -120 … -40 dB | |
| `oversampling` | DropdownSelect | 2x | 1x / 2x / 4x / 8x | |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |
| `external_sidechain` | ToggleSwitch | Off | Off / On | |

---

## 10. `greg_limiter` — True-Peak Brickwall Limiter (ITU-R BS.1770-4)

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `ceiling` / `threshold` | Float | **Large** | -1 dBTP | -20 … 0 dBTP | True-Peak ceiling |
| `release` | Float | **Medium** | 50 ms | 1 … 1000 ms | Auto/Manual |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | |
| `mode` | DropdownSelect | Transparent | Transparent / Punch / Warm | Carattere limiting |
| `oversampling` | DropdownSelect | 4x | 2x / 4x / 8x | **Sempre ≥ 2x** per TP |
| `dither` | DropdownSelect | None | None / TPDF / Noise-Shaped | Solo su render offline |
| `meter_tp` | Meter | — | — | -20 … +3 dBTP | True-Peak 4x |
| `meter_lufs` | Meter | — | — | -60 … 0 LUFS | Integrated / Short-Term / Momentary |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `isp_removal` | ToggleSwitch | On | Off / On | Rimozione inter-sample peaks |
| `delta_listen` | ToggleSwitch | Off | Off / On | Ascolta solo la differenza |
| `link_channels` | ToggleSwitch | On | Off / On | True-Peak linked across ch |
| `transformer_iron` | Float | 0 % | 0 … 100 % | Color opzionale |
| `psu_sag` | Float | 0 % | 0 … 100 % | |
| `analog_drift` | Float | 0 % | 0 … 100 % | |
| `crosstalk` | Float | -120 dB | -120 … -40 dB | |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |

---

## 11. `greg_eqp1a` — Passive Program EQ (Tube Makeup Stage)

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `low_freq` | Float | **Medium** | 60 Hz | 20 … 200 Hz | Low boost/cut freq |
| `low_gain` | Float | **Large** | 0 dB | -16 … +16 dB | **Tacca ore 12 = 0 dB** |
| `high_freq` | Float | **Medium** | 8 kHz | 2 … 20 kHz | High boost/cut freq |
| `high_gain` | Float | **Large** | 0 dB | -16 … +16 dB | **Tacca ore 12 = 0 dB** |
| `output` | Float | **Large** | 0 dB | -24 … +24 dB | |
| `input` | Float | **Medium** | 0 dB | -24 … +24 dB | Trim |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | Dry/Wet |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `transformer_iron` | Float | 15 % | 0 … 100 % | Trasformatore ingresso/uscita |
| `tube_bias` | Float | 50 % | 0 … 100 % | Bias stadio valvolare makeup |
| `psu_sag` | Float | 10 % | 0 … 100 % | |
| `analog_drift` | Float | 5 % | 0 … 100 % | |
| `crosstalk` | Float | -85 dB | -120 … -40 dB | |
| `oversampling` | DropdownSelect | 2x | 1x / 2x / 4x / 8x | |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |
| `external_sidechain` | ToggleSwitch | Off | Off / On | |
| `auto_gain` | ToggleSwitch | Off | Off / On | |

---

## 12. `greg_surgical_eq` — Multi-band Surgical EQ (Vertical Columns)

### MAIN — Main Panel (Always Visible)
Each band column shows: Freq, Gain, Q, Type, Solo, Bypass. Dynamic params appear when Dynamic mode active.

| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `b1_freq` | Float | **Medium** | 100 Hz | 20 … 20 kHz | Banda 1 Freq |
| `b1_gain` | Float | **Large** | 0 dB | -24 … +24 dB | Banda 1 Gain (12 o'clock = 0) |
| `b1_q` | Float | **Medium** | 1.0 | 0.1 … 30.0 | Banda 1 Q |
| `b1_type` | DropdownSelect | — | Bell | Bell / LowShelf / HighShelf / Notch | Tipo banda 1 |
| `b1_solo` | ToggleSwitch | — | Off | Off / On | Solo banda 1 |
| `b1_bypass` | ToggleSwitch | — | Off | Off / On | Bypass banda 1 |
| `b2_freq` | Float | **Medium** | 500 Hz | 20 … 20 kHz | Banda 2 Freq |
| `b2_gain` | Float | **Large** | 0 dB | -24 … +24 dB | Banda 2 Gain |
| `b2_q` | Float | **Medium** | 1.0 | 0.1 … 30.0 | Banda 2 Q |
| `b2_type` | DropdownSelect | — | Bell | Bell / LowShelf / HighShelf / Notch | Tipo banda 2 |
| `b2_solo` | ToggleSwitch | — | Off | Off / On | Solo banda 2 |
| `b2_bypass` | ToggleSwitch | — | Off | Off / On | Bypass banda 2 |
| `b3_freq` | Float | **Medium** | 2 kHz | 20 … 20 kHz | Banda 3 Freq |
| `b3_gain` | Float | **Large** | 0 dB | -24 … +24 dB | Banda 3 Gain |
| `b3_q` | Float | **Medium** | 1.0 | 0.1 … 30.0 | Banda 3 Q |
| `b3_type` | DropdownSelect | — | Bell | Bell / LowShelf / HighShelf / Notch | Tipo banda 3 |
| `b3_solo` | ToggleSwitch | — | Off | Off / On | Solo banda 3 |
| `b3_bypass` | ToggleSwitch | — | Off | Off / On | Bypass banda 3 |
| `b4_freq` | Float | **Medium** | 8 kHz | 20 … 20 kHz | Banda 4 Freq |
| `b4_gain` | Float | **Large** | 0 dB | -24 … +24 dB | Banda 4 Gain |
| `b4_q` | Float | **Medium** | 1.0 | 0.1 … 30.0 | Banda 4 Q |
| `b4_type` | DropdownSelect | — | Bell | Bell / LowShelf / HighShelf / Notch | Tipo banda 4 |
| `b4_solo` | ToggleSwitch | — | Off | Off / On | Solo banda 4 |
| `b4_bypass` | ToggleSwitch | — | Off | Off / On | Bypass banda 4 |
| `output` | Float | **Large** | 0 dB | -24 … +24 dB | Master Output |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | Dry/Wet |

### ADVANCED — Pannello `+ ADV`
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `b5_freq` | Float | 3.15 kHz | 20 … 20 kHz | Banda 5 Freq |
| `b5_gain` | Float | 0 dB | -24 … +24 dB | Banda 5 Gain |
| `b5_q` | Float | 1.0 | 0.1 … 30.0 | Banda 5 Q |
| `b5_type` | DropdownSelect | Bell | Bell / LowShelf / HighShelf / Notch | Tipo banda 5 |
| `b6_freq` | Float | 12 kHz | 20 … 20 kHz | Banda 6 Freq |
| `b6_gain` | Float | 0 dB | -24 … +24 dB | Banda 6 Gain |
| `b6_q` | Float | 1.0 | 0.1 … 30.0 | Banda 6 Q |
| `b6_type` | DropdownSelect | Bell | Bell / LowShelf / HighShelf / Notch | Tipo banda 6 |
| `oversampling` | DropdownSelect | 4x | 1x / 2x / 4x / 8x | ADAA2 per non-linearità banda |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | Layout I/O negoziato |
| `mid_side_mode` | DropdownSelect | Normal | Normal / M/S | Modalità side-chain per ogni banda |
| `dynamic_mode` | ToggleSwitch | Off | Off / On | Dynamic EQ per banda singola |
| `auto_gain` | ToggleSwitch | Off | Off / On | Auto-gain compensazione uscita |
| `crosstalk` | Float | -90 dB | -120 … -40 dB | Crosstalk canali L/R |
| `analog_drift` | Float | 2 % | 0 … 100 % | Tolleranze L/R deterministiche |

---

## 13. `greg_ms_encoder` — Mid/Side Encoder

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `mode` | DropdownSelect | M/S | M/S / L/R | Modalità operativa |
| `sum_gain` | Float | **Large** | 0 dB | -24 … +24 dB | Gain somma L+M/S |
| `diff_gain` | Float | **Large** | 0 dB | -24 … +24 dB | Gain differenze L-M/S |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | Dry/Wet |
| `stereo_width` | Float | **Medium** | 100 % | 0 … 200 % | Larghezza stereo forzata |
| `output` | Float | **Large** | 0 dB | -24 … +24 dB | Master output |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `highpass_side` | Float | 20 Hz | 20 … 10 kHz | HPF laterale (Side) |
| `lowpass_mid` | Float | 20 kHz | 20 … 20 kHz | LPF centrale (Mid) |
| `phase_alignment` | ToggleSwitch | On | Off / On | Allineamento fase M/S |
| `oversampling` | DropdownSelect | 2x | 1x / 2x / 4x / 8x | |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |

---

## 14. `greg_ms_decoder` — Mid/Side Decoder

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `mode` | DropdownSelect | M/S | M/S / L/R | Modalità operativa |
| `mid_gain` | Float | **Large** | 0 dB | -24 … +24 dB | Gain canale Mid |
| `side_gain` | Float | **Large** | 0 dB | -24 … +24 dB | Gain canale Side |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | Dry/Wet |
| `output` | Float | **Large** | 0 dB | -24 … +24 dB | Master output |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `highpass_side` | Float | 20 Hz | 20 … 10 kHz | HPF laterale |
| `lowpass_mid` | Float | 20 kHz | 20 … 20 kHz | LPF centrale |
| `phase_alignment` | ToggleSwitch | On | Off / On | Allineamento fase |
| `oversampling` | DropdownSelect | 2x | 1x / 2x / 4x / 8x | |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |

---

## 15. `greg_phase` — Phase Alignment / Polarity

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `polarity` | ToggleSwitch | Normal | Normal / Inverted | Invert canale sinistro/destro |
| `phase_shift` | Float | **Medium** | 0° | -180 … +180° | Shift fase continuo |
| `frequency` | Float | **Medium** | 1 kHz | 20 Hz … 20 kHz | Frequenza pivot |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | Dry/Wet |
| `output` | Float | **Large** | 0 dB | -24 … +24 dB | |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `ms_matrix` | ToggleSwitch | On | Off / On | Matrix M/S interna |
| `crosstalk` | Float | -90 dB | -120 … -40 dB | |
| `oversampling` | DropdownSelect | 2x | 1x / 2x / 4x / 8x | |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |

---

## 16. `greg_nl_ch` — Non-Linear Channel Strip

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `drive` | Float | **Large** | 0 dB | -24 … +24 dB | Distorsione ingresso |
| `trim` | Float | **Medium** | 0 dB | -24 … +24 dB | Trim ingresso |
| `tone` | Float | **Medium** | 0 dB | -16 … +16 dB | Contorno tono (H2/H3) |
| `output` | Float | **Large** | 0 dB | -24 … +24 dB | |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | Dry/Wet |
| `stereo_link` | ToggleSwitch | On | Off / On | |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `transformer_iron` | Float | 10 % | 0 … 100 % | Saturazione trasformatore |
| `psu_sag` | Float | 5 % | 0 … 100 % | |
| `analog_drift` | Float | 2 % | 0 … 100 % | |
| `crosstalk` | Float | -95 dB | -120 … -40 dB | |
| `oversampling` | DropdownSelect | 4x | 1x / 2x / 4x / 8x | |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |
| `external_sidechain` | ToggleSwitch | Off | Off / On | |

---

## 17. `greg_nl_mixer` — Non-Linear Console Mixer

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `gain` | Float | **Large** | 0 dB | -24 … +24 dB | Canale gain |
| `pan` | Float | **Medium** | 0 % | -100 % … +100 % | Panorama (tacca 12 = centro) |
| `mute` | ToggleSwitch | Off | Off / On | |
| `solo` | ToggleSwitch | Off | Off / On | |
| `fader` | Float | **Medium** | 0 dB | -∞ … +12 dB | Fader virtuale |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | Dry/Wet |
| `stereo_link` | ToggleSwitch | On | Off / On | Link stereo canali |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `transformer_iron` | Float | 5 % | 0 … 100 % | Emulazione console |
| `psu_sag` | Float | 2 % | 0 … 100 % | |
| `analog_drift` | Float | 1 % | 0 … 100 % | |
| `crosstalk` | Float | -80 dB | -120 … -40 dB | Crosstalk tra canali console |
| `oversampling` | DropdownSelect | 4x | 1x / 2x / 4x / 8x | |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |

---

## 18. `greg_bay` — Modular Routing Bay

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `routing` | DropdownSelect | Serial | Serial / Parallel / M/S / Series‑Parallel | Schema routing |
| `input_gain` | Float | **Medium** | 0 dB | -24 … +24 dB | Gain ingresso |
| `output_level` | Float | **Medium** | 0 dB | -24 … +24 dB | Livello uscita |
| `bypass_all` | ToggleSwitch | Off | Off / On | Bypass totale |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | Dry/Wet |
| `output` | Float | **Large** | 0 dB | -24 … +24 dB | Master output |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `transformer_iron` | Float | 0 % | 0 … 100 % | Modello trasformatore opzionale |
| `psu_sag` | Float | 0 % | 0 … 100 % | |
| `analog_drift` | Float | 0 % | 0 … 100 % | |
| `crosstalk` | Float | -90 dB | -120 … -40 dB | |
| `oversampling` | DropdownSelect | 4x | 1x / 2x / 4x / 8x | |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |

---

## 19. `greg_space` — Hybrid Reverb / 3D Space

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `room_size` | Float | **Large** | 0.5 | 0.01 … 1.0 | Dimensione stanza |
| `decay_time` | Float | **Large** | 1.5 s | 0.1 … 10 s | Tempo di decadimento |
| `pre_delay` | Float | **Medium** | 20 ms | 0 … 200 ms | Pre-delay |
| `mix` | Float | **Medium** | 30 % | 0 … 100 % | Dry/Wet |
| `output` | Float | **Large** | 0 dB | -24 … +24 dB | |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `fdn_order` | Integer | 8 | 4 / 8 / 16 | Ordine rete feedback |
| `allpass_count` | Integer | 4 | 2 / 4 / 6 / 8 | Numero allpass |
| `diffusion` | Float | 0.5 | 0.0 … 1.0 | Diffusione |
| `late_reflections` | Float | 0.5 | 0.0 … 1.0 | Riflessioni tarde |
| `early_reflections` | Float | 0.3 | 0.0 … 1.0 | Riflessioni precoci |
| `mix_mod` | Float | 1.0 | 0.0 … 2.0 | Modulazione mix |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |
| `oversampling` | DropdownSelect | 4x | 1x / 2x / 4x / 8x | |

---

## 20. `greg_tape` — Tape Machine Simulator

### MAIN
| Parametro | Tipo | Knob | Default | Range | Note |
|---|---|---|---|---|---|
| `speed` | DropdownSelect | 15 ips | 7.5 / 15 / 30 ips | Velocità nastro |
| `density` | Float | **Medium** | 1.5 | 0.5 … 3.0 | Densità registrazione |
| `bias` | Float | **Medium** | 50 % | 0 … 100 % | Bias corrente |
| `output` | Float | **Large** | 0 dB | -24 … +24 dB | |
| `mix` | Float | **Medium** | 100 % | 0 … 100 % | Dry/Wet |
| `nr_switch` | ToggleSwitch | Off | Off / On | Noise Reduction |

### ADVANCED
| Parametro | Tipo | Default | Range | Note |
|---|---|---|---|---|
| `head_bump` | Float | 0 dB | -6 … +6 dB | EQ testa presenza |
| `tape_eq` | DropdownSelect | NAB | NAB / CCIR / IEC | Curva equalizzazione |
| `wow_flutter` | Float | 0.0 % | 0.0 … 5.0 % | Wow & Flutter |
| `crosstalk` | Float | -60 dB | -120 … -40 dB | Crosstalk teste |
| `transformer_iron` | Float | 5 % | 0 … 100 % | Modellazione nucleo ferromagnetico |
| `psu_sag` | Float | 5 % | 0 … 100 % | Calo alimentazione |
| `analog_drift` | Float | 2 % | 0 … 100 % | Tolleranze meccaniche |
| `oversampling` | DropdownSelect | 2x | 1x / 2x / 4x / 8x | ADAA2 |
| `channel_setup` | DropdownSelect | Stereo | Mono … 7.1 | |

---

## Prossimo Step — Task per `doit.txt` (Ordine NERO → ROSSO → GIALLO)

> I task sotto sono pronti per essere copiati in `doit.txt` per Cline. Ordinati per gravità Quality Gate.

### [NERO] — Bloccanti Assoluti (Crash, RT Safety, Sicurezza)
1. **Audit `process()` zero-alloc** — Verificare **tutti** i 20 plugin: zero `Vec::push`, `Box::new`, `String`, `format!`, lock, I/O in `process()`. Sanitize NaN/Inf → 0.0. Crossfade bypass click-free.
2. **`clap-validator-host --match-reference` PASS** — Eseguire su ogni plugin contro profili `reference_profiles.rs` (THD H2–H5 ±0.35 dB, attack/release, crosstalk).
3. **Trademark scrub** — Grep ricorsivo su `src/`, `docs/`, `presets/` per stringhe vietate (Neve, SSL, Pultec, API, Fairchild, Urei, 1176, LA-2A, Genelec, NS10, Avantone, Adam, Marshall, Fender, Moog, Lexicon, Studer, Dolby, ecc.). Sostituire con `Greg_` nomenclature.

### [ROSSO] — Bloccanti Logica/Matematica/Copyright
4. **`greg_surgical_eq` vertical columns GUI** — Implementare in `clap-gui-designer`/Vizia: griglia 8 colonne × bande, ogni colonna = VStack(Freq, Gain, Q, Type, Solo, Bypass, Dynamic params, M/S). Curve interattive sincronizzate bidirezionalmente.
5. **Tutti i compressori: `threshold` automabile + Large knob** — Verificare parametro CLAP `CLAP_PARAM_IS_AUTOMATABLE | CLAP_PARAM_IS_MODULATABLE` su `threshold` per tutti i 10 compressori + gate + limiter.
6. **Bipolar detent 12 o'clock** — Verificare `param.default_value == 0.0` e `param.flags` includa centro tacca per tutti i gain/pan/balance/width.
7. **`greg_limiter` True-Peak 4x ITU-R BS.1770-4** — Validare misuratore TP 4x oversampled, ISP removal, delta listen, linked channels.
8. **`greg_tape` noise_floor default 0 % (silenzio)** — Verificare che `noise_floor` default produca `-inf` dB (nessun hiss) a meno che utente non alzi.
9. **Oversampling latency compensation** — Dry path compensato su tutti i plugin con `oversampling > 1x` (ADV).

### [GIALLO] — Dimenticanze Strutturali
10. **Preset browser popolato** — Almeno 8 preset factory per plugin (Init, Gentle, Aggressive, Mastering, Creative, Vintage, Clean, Bypass) con nomi `Greg_` only.
11. **A/B Compare + Copy/Paste + Save Default** — Barra universale superiore implementata in `clap-gui-designer` base component.
12. **Meter GR/TP/LUFS telemetria atomica** — Verificare che tutti i meter usino canali atomici lock-free dal DSP thread.
13. **Channel Setup negoziato** — Verificare `clap_audio_port_info` channel_count / port_type matching host negotiation per tutti i layout Mono→7.1.
14. **Tooltip / Help text** — Ogni parametro MAIN ha tooltip tecnico (non marketing) in inglese.
15. **Test unitari `core-dsp` coverage ≥ 90 %** — Aggiungere test per biquad_zdf, dynamics, nonlinear, tape_physics, oversampler, fdn_reverb, acoustic_room, spatial_3d, loudness_metering.

---

*Documento generato automaticamente — Lead UI/UX Product Designer Greg Audio*