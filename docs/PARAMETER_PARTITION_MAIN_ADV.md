# Greg Audio — Partizione Parametri MAIN / ADVANCED (Consolidato v1.0)

**Proprietario:** Alberto Gregorio Ferraris — Greg Audio  
**Applicabilità:** Tutti i plugin della suite Analog-Vibe (CLAP + VST3)  
**Stile GUI:** flat 2D hardware, zero finto-3D, manopole con tacca a ore 12 (bipolari), EQ a colonne verticali, Large 64 px / Medium 48 px / Small 36 px (riservato).  
**Barra superiore universale (tutti i plugin):** `A/B` · `Copy` · `Paste` · `Save Default` · `Preset < >` · `+ ADV` · metering numerico (LUFS / True-Peak / GR).  
**Regola compressori:** ogni compressore espone `Threshold` (Large), automabile, sempre visibile nel Main Panel.  
**Regola EQ chirurgico:** `greg_surgical_eq` adotta colonne verticali per banda (Freq • Gain • Q • Type • Enable/Solo).

---

## Legenda dimensioni e tipi

| Tag | Uso tipico | Note |
|-----|-----------|------|
| **Large** (64 px) | Controlli hero / principali (Threshold, Output/Makeup, Gain principali, Decay, Drive, Saturation) | Bipolari con tacca ambra a ore 12 |
| **Medium** (48 px) | Secondari / dinamici (Input, Ratio, Attack, Release, Mix, Frequenze, Q, Bias, Damping, Width) | Unipolari o bipolari a seconda del parametro |
| **DropdownSelect** | Enum discreti (Oversampling, Tape Speed, Tube Mode, Filter Type, Console Model, Rev A/D/E/F…) | Cliccabile, icona `▾` |
| **ToggleSwitch / PillButton** | On/Off, Polarity, Stereo Link, Sidechain Listen, Enable/Solo, Bypass | LED dot verde/rosso/ambra |

---

## 1. Compressori & Limiter (10 plugin)

### greg_76 — FET ultra-veloce (Rev A/D/E/F + All-Buttons)
| MAIN | ADVANCED |
|------|----------|
| Threshold (Large) | SC Source · SC Listen · SC HPF/LPF/Bell |
| Output/Makeup (Large) | Detection Peak/RMS · Knee Soft/Hard |
| Input (Medium) | Auto-Release (Toggle) |
| Ratio (Medium, rotary drag) | Oversampling 1x/2x/4x/8x (Dropdown) |
| Attack (Medium) | Drift (varianza analogica 0–100 %) |
| Release (Medium) | Crosstalk L↔R % |
| Mix (Medium) | Channel Setup (Auto + Mono..7.1) |
| Mode Rev A/D/E/F + All-Buttons (Dropdown) | |
| Stereo Link (Toggle) | |

### greg_a2a — Ottico vintage stile Silverface (2 stadi)
| MAIN | ADVANCED |
|------|----------|
| Threshold (Large) | SC Source · SC Listen · SC HPF/LPF/Bell |
| Output/Makeup (Large) | Detection Peak/RMS · Knee |
| Input (Medium) | Oversampling 1x/2x/4x/8x |
| Attack (Medium) | Drift · Crosstalk % |
| Release (Medium) | Channel Setup |
| Mix (Medium) | |
| Warmth / Calore valvolare (Medium) | |
| Stereo Link (Toggle) | |

### greg_a3a — Livellatore ottico dual-stage (rilascio a due tempi)
| MAIN | ADVANCED |
|------|----------|
| Threshold (Large) | SC Source · SC Listen · SC HPF/LPF/Bell |
| Output/Makeup (Large) | Detection Peak/RMS · Knee |
| Input (Medium) | Oversampling 1x/2x/4x/8x |
| Peak / Release (Medium) | Drift · Crosstalk % |
| Mix (Medium) | Channel Setup |
| Tube Heat (Medium) | |
| Stereo Link (Toggle) | |

### greg_child — Vari-Mu a transconduttanza variabile (stile 670/660)
| MAIN | ADVANCED |
|------|----------|
| Threshold (Large) | SC Source · SC Listen · SC HPF/LPF/Bell |
| Output/Makeup (Large) | Detection Peak/RMS · Knee |
| Input (Medium) | Tube Bias / Drift |
| Release (Medium) | Oversampling 1x/2x/4x/8x |
| Mix (Medium) | Crosstalk % |
| Stereo Link (Toggle) | Channel Setup |
| Mode Standard/Mastering (Dropdown) | |

### greg_bus_comp — VCA da bus mix
| MAIN | ADVANCED |
|------|----------|
| Threshold (Large) | SC Source · SC Listen · SC HPF/LPF/Bell |
| Output/Makeup (Large) | Detection Peak/RMS · Knee |
| Input (Medium) | Auto-Release (Toggle) |
| Ratio (Medium, rotary drag) | Oversampling 1x/2x/4x/8x |
| Attack (Medium) | Drift · Crosstalk % |
| Release (Medium) | Channel Setup |
| Mix (Medium) | |
| Stereo Link (Toggle) | |

### greg_160 — VCA (160VU / 160X / 160A)
| MAIN | ADVANCED |
|------|----------|
| Threshold (Large) | SC Source · SC Listen · SC HPF/LPF/Bell |
| Output/Makeup (Large) | Detection Peak/RMS · Knee |
| Input (Medium) | Oversampling 1x/2x/4x/8x |
| Ratio (Medium, rotary drag) | Drift · Crosstalk % |
| Attack (Medium) | Channel Setup |
| Release (Medium) | |
| Mix (Medium) | |
| Mode VU / PeakStop (Dropdown) | |
| Stereo Link (Toggle) | |

### greg_165 — PeakStop (165 / 165A)
| MAIN | ADVANCED |
|------|----------|
| Threshold (Large) | SC Source · SC Listen · SC HPF/LPF/Bell |
| Output/Makeup (Large) | Detection Peak/RMS · Knee |
| Input (Medium) | Oversampling 1x/2x/4x/8x |
| Ratio (Medium, rotary drag) | Drift · Crosstalk % |
| Attack (Medium) | Channel Setup |
| Release (Medium) | |
| Mix (Medium) | |
| Stereo Link (Toggle) | |

### greg_2500 — VCA bus (2500 / 2500+)
| MAIN | ADVANCED |
|------|----------|
| Threshold (Large) | SC Source · SC Listen · SC HPF/LPF/Bell |
| Output/Makeup (Large) | Detection Peak/RMS · Knee |
| Input (Medium) | Auto-Release (Toggle) |
| Ratio (Medium, rotary drag) | Oversampling 1x/2x/4x/8x |
| Attack (Medium) | Drift · Crosstalk % |
| Release (Medium) | Channel Setup |
| Mix (Medium) | |
| Stereo Link (Toggle) | |

### greg_gate — Cancello dinamico
| MAIN | ADVANCED |
|------|----------|
| Threshold (Large) | SC Source · SC Listen · SC HPF/LPF/Bell |
| Range (Medium) | Hysteresis · Lookahead ms |
| Attack (Medium) | Oversampling 1x/2x/4x/8x |
| Release (Medium) | Drift · Crosstalk % |
| Hold (Medium) | Channel Setup |
| Mix (Medium) | |
| Stereo Link (Toggle) | |

### greg_limiter — Brickwall True-Peak lookahead
| MAIN | ADVANCED |
|------|----------|
| Threshold / Ceiling (Large) | Lookahead ms |
| Output Ceiling (Large) | Detection True-Peak 4x |
| Release (Medium) | Oversampling 2x/4x/8x |
| Mix (Medium) | Channel Setup |
| True-Peak (Toggle) | Drift (disattivato di default) |

---

## 2. Equalizzatori

### greg_eqp1a — EQ passivo program (boost/attenuazione simultanea Low/High + stadio valvolare)
| MAIN | ADVANCED |
|------|----------|
| Low Boost/Atten (Large, bipolare) | EQ Curve (Dropdown) |
| High Boost/Atten (Large, bipolare) | Transformer Saturation % |
| Low Frequency select (Medium/Dropdown) | Oversampling 1x/2x/4x/8x |
| High Frequency select (Medium/Dropdown) | Drift · Crosstalk % |
| Tube Drive (Medium) | Channel Setup |
| Output Trim (Medium) | |

### greg_surgical_eq — EQ parametrico chirurgico multibanda (colonne verticali)
**Layout:** strisce verticali affiancate da sinistra (Low) a destra (High).  
**MAIN — Bande 1–8 visibili come colonne:** ogni colonna contiene Freq (Medium) • Gain (Large, bipolare, tacca ore 12) • Q (Medium) • Type (Dropdown: Peak / Low Shelf / High Shelf / HP / LP / Notch / Band Pass) • Enable + Solo / Resonance Hunt (Toggle).  
In più: Master Output Gain (Large, bipolare) e Global Bypass (Toggle).  
| ADVANCED |
|----------|
| Bande 9–10 come colonne verticali |
| Dynamic EQ per banda (Threshold + Ratio) |
| M/S per banda (Toggle Mid / Side) |
| Auto-Gain (Toggle) |
| Fase Minima / Lineare (Dropdown) |
| Oversampling 1x/2x/4x/8x |
| Channel Setup (Auto + Mono..7.1) |

### greg_console_eq — EQ parametrico/proporzionale banco discreto Classe A con HP/LP
| MAIN | ADVANCED |
|------|----------|
| Low Shelf Gain (Large, bipolare) | Oversampling 1x/2x/4x/8x |
| Low Frequency (Medium) | Transformer Saturation % |
| Mid Gain (Large, bipolare) | Drift · Crosstalk % |
| Mid Frequency (Medium) | Channel Setup |
| Mid Q (Medium) | |
| High Shelf Gain (Large, bipolare) | |
| High Frequency (Medium) | |
| HPF (Toggle) | |
| LPF (Toggle) | |
| Output Trim (Medium) | |

### greg_air_eq — EQ presenza e brillantezza (bande Sub / Air + armoniche morbide)
| MAIN | ADVANCED |
|------|----------|
| Sub Gain (Large, bipolare) | Air Frequency select (Dropdown) |
| Presence Gain (Large, bipolare) | Soft Harmonic amount |
| Air Gain (Large, bipolare) | Oversampling 1x/2x/4x/8x |
| Drive (Medium) | Channel Setup |
| Output Trim (Medium) | |

### greg_tilt_eq — Bilanciamento tonale rapido su perno centrale selezionabile + saturazione trasformatore
| MAIN | ADVANCED |
|------|----------|
| Tilt Amount (Large, bipolare) | Oversampling 1x/2x/4x/8x |
| Pivot Frequency (Medium) | Transformer Saturation % |
| Output Trim (Medium) | Drift · Crosstalk % |
| Transformer Drive (Medium) | Channel Setup |

### greg_lin_eq — EQ lineare-fase puro digitale (chirurgico)
| MAIN | ADVANCED |
|------|----------|
| Colonne verticali banda 1–6: Freq (Medium) • Gain (Large bipolare) • Q (Medium) • Type (Dropdown) | Linear-Phase latenza (lettura) |
| Master Output Gain (Large, bipolare) | Oversampling 1x/2x/4x/8x |
| Global Bypass (Toggle) | Channel Setup |

---

## 3. Canali & Console (plugin inclusi channel strip)

### greg_console_channel — Singolo canale console (preamp, trasformatore in/out, armoniche H2/H3)
| MAIN | ADVANCED |
|------|----------|
| Drive/Trim (Large) | Input Impedance |
| Master/Output (Large) | Transformer % |
| Crosstalk/Sat (Medium) | Tube / Discrete mode (Dropdown) |
| Console Model (Dropdown) | Oversampling 1x/2x/4x/8x |
| Polarity (Toggle) | Drift · Crosstalk % |
| | Channel Setup |

### greg_console_mixer — Sommatore console multi-canale (crosstalk stereo, headroom bus, impedenza)
| MAIN | ADVANCED |
|------|----------|
| Bus Headroom (Medium) | Setup matrice 24 ch / 8 bus |
| Master Output (Large) | Summing law (Dropdown) |
| Global Crosstalk (Medium) | Oversampling 1x/2x/4x/8x |
| Console Model (Dropdown) | Drift · Crosstalk % |
| | Channel Setup |

### greg_nl_ch — Stadio console non lineare (riutilizzabile dentro greg_nl_mixer)
| MAIN | ADVANCED |
|------|----------|
| Drive/Trim (Large) | Oversampling 1x/2x/4x/8x |
| Output (Medium) | Drift · Crosstalk % |
| Nonlinear amount (Medium) | Channel Setup |
| Model (Dropdown) | |

### greg_nl_mixer — Console analogica modulare dinamica 24 ch + 8 bus
| MAIN | ADVANCED |
|------|----------|
| Master Output (Large) | Setup canali/bus |
| Bus Headroom (Medium) | Summing law |
| Global Saturation (Medium) | Oversampling 1x/2x/4x/8x |
| Model (Dropdown) | Drift · Crosstalk % |
| | Channel Setup |

### greg_bay — Patchbay modulare & sub-host CLAP
| MAIN | ADVANCED |
|------|----------|
| (vista routing — nessun controllo audio fisso) | Channel Setup (Auto + Mono..7.1) |
| | Oversampling 1x/2x/4x/8x |
| | Latenza dichiarata · Budget memoria |
| | Drift (disattivato) |

---

## 4. Saturatori & Nastro

### greg_tape — Master Tape 7.5 / 15 / 30 IPS, NAB/CCIR, isteresi magnetica
| MAIN | ADVANCED |
|------|----------|
| Tape Speed 7.5/15/30 IPS (Dropdown) | Head Bump |
| Bias (Medium) | EQ Curve NAB/CCIR (Dropdown) |
| Saturation / Iron (Large) | Wow / Flutter |
| Output Trim (Medium) | HF Roll-off |
| Dry/Wet Mix (Medium) | Crosstalk % |
| | Oversampling 1x/2x/4x/8x |
| | Drift · Channel Setup |

### greg_tube_drive — Saturatore valvolare multi-stadio (Triodo / Pentodo / Dual)
| MAIN | ADVANCED |
|------|----------|
| Input Drive (Large) | Oversampling 1x/2x/4x/8x |
| Saturation (Large) | Drift · Crosstalk % |
| Output Trim (Medium) | Channel Setup |
| Bias (Medium) | |
| Tube Mode Triode/Pentode/Dual (Dropdown) | |

### greg_transformer_iron / greg_xfmr_box — Color box trasformatori (isteresi, saturazione LF, peso armonico)
| MAIN | ADVANCED |
|------|----------|
| Drive (Large) | Hysteresis amount |
| Iron / Saturation % (Medium) | LF saturation weight |
| Output Trim (Medium) | Oversampling 1x/2x/4x/8x |
| | Drift · Crosstalk % |
| | Channel Setup |

### greg_multiband_sat — Saturatore multibanda 4 bande con dinamica
| MAIN | ADVANCED |
|------|----------|
| Drive per banda 1–4 (Medium, 4 colonne) | Crossover frequencies |
| Output Trim (Large) | Oversampling 1x/2x/4x/8x |
| Mix (Medium) | Drift · Crosstalk % |
| | Channel Setup |

### greg_wavefolder_clip — Clipper & wavefolder mastering oversamplato
| MAIN | ADVANCED |
|------|----------|
| Drive (Large) | Oversampling 2x/4x/8x |
| Fold / Clip amount (Medium) | Dither TPDF / noise-shaping |
| Output Trim (Medium) | Channel Setup |
| Mix (Medium) | |

### greg_diode_sat — Saturatore ponte di diodi / germanio con bias
| MAIN | ADVANCED |
|------|----------|
| Drive (Large) | Oversampling 1x/2x/4x/8x |
| Bias (Medium) | Germanium amount |
| Output Trim (Medium) | Channel Setup |
| Mix (Medium) | |

### greg_destroyer — Bitcrusher & lo-fi
| MAIN | ADVANCED |
|------|----------|
| Bitdepth (Medium) | Oversampling 1x/2x/4x/8x |
| Sample Rate (Medium) | Dither TPDF / noise-shaping |
| Drive (Medium) | Channel Setup |
| Mix (Medium) | |

---

## 5. Spazio, Modulazione & Utility

### greg_space — Riverbero & ambiente acustico ibrido (FDN + AcousticRoom + Spatial3d)
| MAIN | ADVANCED |
|------|----------|
| Decay Time (s) (Large) | Room Algorithm / Topology (Dropdown) |
| Room Size (Large) | Stereo / Binaural Mode (Dropdown) |
| Dry/Wet Mix (Large) | Modulation Depth |
| Pre-Delay (ms) (Medium) | Low Cut · High Cut |
| Damping (Medium) | Oversampling 1x/2x/4x/8x |
| Early/Late Mix (Medium) | Channel Setup |
| Diffusion (Medium) | |
| Spatial Width / ITD (Medium) | |

### greg_ir_reverb — Convoluzione IR (pianificato, scheda docs/plugins/greg_ir_reverb.txt)
| MAIN | ADVANCED |
|------|----------|
| Decay Time (Large) | IR Load / Swap (lock-free) |
| Room Size (Large) | Latenza dichiarata · Budget memoria |
| Dry/Wet Mix (Large) | Oversampling 1x/2x/4x/8x |
| Pre-Delay (ms) (Medium) | Channel Setup |
| Damping (Medium) | |

### greg_chorus_ensemble — Modulazione BBD stereo / ensemble multi-voce analoga
| MAIN | ADVANCED |
|------|----------|
| Rate (Medium) | BBD model (Dropdown) |
| Depth (Medium) | Oversampling 1x/2x/4x/8x |
| Mix (Medium) | Channel Setup |
| Voices (Dropdown) | |
| Feedback (Medium) | |

### greg_stereo_imager — Controllo ampiezza M/S, mono-maker sotto frequenza selezionabile, correlazione
| MAIN | ADVANCED |
|------|----------|
| Width (Large, bipolare) | M/S matrix |
| Mono Below Frequency (Medium) | Phase rotate |
| Correlation meter (readout) | Oversampling 1x/2x/4x/8x |
| | Channel Setup |

### greg_ms_encoder — Codifica M/S
| MAIN | ADVANCED |
|------|----------|
| Width (Medium) | Oversampling 1x/2x/4x/8x |
| Gain (Medium) | Channel Setup |
| Phase (Toggle) | |

### greg_ms_decoder — Decodifica M/S
| MAIN | ADVANCED |
|------|----------|
| Width (Medium) | Oversampling 1x/2x/4x/8x |
| Gain (Medium) | Channel Setup |
| Phase (Toggle) | |

### greg_phase — Rotazione fase e micro-delay
| MAIN | ADVANCED |
|------|----------|
| Phase Shift (Large, bipolare, tacca ore 12) | Oversampling 1x/2x/4x/8x |
| Micro-Delay (Medium) | Channel Setup |
| Polarity (Toggle) | |

### greg_pingpong / greg_delay_studio (se incluse nella build)
| MAIN | ADVANCED |
|------|----------|
| Delay Time (Medium) | Oversampling 1x/2x/4x/8x |
| Feedback (Medium) | Channel Setup |
| Mix (Medium) | |
| Damping (Medium) | |

### greg_mod_studio — Modulazioni creative
| MAIN | ADVANCED |
|------|----------|
| Rate (Medium) | Waveform (Dropdown) |
| Depth (Medium) | Oversampling 1x/2x/4x/8x |
| Mix (Medium) | Channel Setup |

---

## 6. Metering & Analisi (pass-through / solo lettura)

| Plugin | MAIN | ADVANCED |
|--------|------|----------|
| greg_meter_suite | Nessun controllo audio (view) | Metering standard · Channel Setup |
| greg_master_meter | Nessun controllo audio (view) | ITU-R BS.1770-4 · True-Peak 4x · Channel Setup |
| greg_scope_analyzer | Nessun controllo audio (view) | RTA / oscilloscopio · Channel Setup |
| greg_tonal_balance | Nessun controllo audio (view) | Curve spettrali · Reference A/B · Channel Setup |

> Nota: i meter non alterano l’audio (`0.0 in → 0.0 out` rispettato come pass-through). I controlli di visualizzazione risiedono nel pannello Advanced.

---

## 7. Blocchi comuni ADVANCED (riferimento per ogni plugin)

Quando applicabile, il pannello `+ ADV` contiene sempre:

- **Channel Setup:** `Auto` + `Mono .. 7.1` (selettore manuale obbligatorio per ogni plugin).
- **Oversampling:** `1x / 2x / 4x / 8x` (DropdownSelect).
- **Drift:** varianza analogica 0–100 % (Medium, disattivato di default per garantire silenzio digitale).
- **Crosstalk:** % L↔R (Medium, 0 % di default).
- **Sidechain (solo dinamica):** `SC Source`, `SC Listen`, `SC HPF / LPF / Bell`, `Channel Mode` (`Stereo Link / Dual Mono / Mid-Side`), `Mix`.
- **Detection:** `Peak / RMS / True-Peak`; `Knee` `Soft / Hard`; `Auto-Release`.
- **Lookahead:** ms (solo limiter).
- **Tape / Tube:** `Tape Speed`, `EQ Curve NAB/CCIR`, `Tube Mode`, `Bias`, `Head Bump`, `Wow/Flutter`, `HF Roll-off`.
- **IR (convoluzione):** `IR Load / Swap`, latenza e memoria dichiarate.

---

## 8. Note di riconciliazione ID e trademark

### Riconciliazione ID
- Lo standard di riferimento unico è **`docs/INVENTARIO.txt`**.  
- Alias da ritirare / uniformare: `greg_fet_comp` → `greg_76`; `greg_pultec` → `greg_eqp1a`; `greg_dbx_160` → `greg_160`; `greg_eqp1a` resta invariato (nome tecnico corto, senza marchio di azienda).
- I layout custom `gui_layout.json` / `build_custom_layout` vanno aggiornati per `greg_gate` e per il vecchio alias `greg_dbx_160` (ora `greg_160`).

### Audit marchi registrati ([ROSSO])
- `docs/PLUGIN_CATALOG.md` contiene stringe coperte da marchio nella colonna descrizione (es. `1176LN`, `LA-2A`, `API 2500`, `SSL 4000 G`, `Fairchild 670/660`, `DBX 160/165`, `Pultec EQP-1A/EQP-1A3`, `Neve 8078` ecc.).  
- **Azione obbligatoria:** sostituire con nomenclatura tecnica allusiva `Greg_` / descrittiva (es. “FET Rev A/D/E/F”, “Ottico dual-stage”, “VCA bus”, “Passivo program EQ”) in nomi file, struct, enum, parametri, preset, etichette UI, commenti e documentazione.  
- Gli ID a corto nome (`greg_76`, `greg_eqp1a`, `greg_160`, ecc.) sono tecnicamente allusivi e non contengono nomi di azienda; vanno mantenuti così come da INVENTARIO, ma le relative descrizioni e preset devono essere libere da riferimenti commerciali.

---

## Stato Qualità Gate

Questo documento di partizione è di livello **BIANCO** (specifica di design, nessuna modifica al codice).  
Il plugin non è abilitato al test audio in DAW finché non raggiunge almeno BIANCO (zero NERO, zero ROSSO, zero GIALLO).  
Il blocco [ROSSO] attuale è l’audit trademark su `PLUGIN_CATALOG.md`: va risolto prima del release.
