# GREG AUDIO ECOSYSTEM — GUI DESIGN SPECIFICATION (v3)
**Proprietà:** Alberto Gregorio Ferraris. **Licenza:** Dual (GPLv3+ / Commerciale).
**Stile:** Hardware Moderno Piatto 2D Ibrido (Analog Vintage Pastello + Pulizia Digitale).

## 0. FILOSOFIA & CONTESTO
L'interfaccia deve avere un'anima **analogica vintage** (pannelli in pastello anni '70/'80, manopole fisiche, meter a lancetta) ma con la **pulizia e precisione del digitale moderno** (browser preset, analyzer ad alta risoluzione, layout chirurgico). Nessun effetto finto 3D, bevel esagerati o wood-panel kitsch. Tutto è piatto, pulito, con ombre soft e colori pastello desaturi che richiamano l'hardware anni '70 (console da studio, outboard valvolare/discreto e sintetizzatori anni '70).cccon anche simulazione visiva di valvole che emanan luce con l'andamento della saturazione (se valvorare) o altri richiami all'analogico. I plugin digitali (EQ chirurgici, limiter, metering) usano un approccio "Modern Clean" con pannelli scuri e accenti neon soft, mantenendo la coerenza con il sistema.

## 1. SISTEMA DI COLORI (VINTAGE PASTEL PALETTE)
### 1.1 Palette Base
- **Panel Base (hardware scuro):** `#1A1D23` (grigio antracite bluastro)
- **Panel Alto (racks):** `#20232A` (leggermente più chiaro)
- **Crema (pannelli valvolari):** `#E8DCC8`
- **Salvia (sezioni EQ):** `#A8B5A0`
- **Pesca (sezioni calde):** `#D4A373`
- **Lavanda (sezioni modulazione):** `#B8B0C8`
- **Testo Primario:** `#E5E1D8` (bianco caldo)
- **Testo Secondario:** `#8A8F98` (grigio soft)
- **OLED / Display:** `#0D0F14` (nero bluastro)
- **Grid Lines:** `#2A2E35` (linee griglia analyzer)

### 1.2 Accenti & Indicatori
- **Accento Primario (attivo):** `#E5A93B` (ambra vintage)
- **Accento Secondario:** `#3BC7E5` (ciano soft digitale)
- **Accento Warm (drive/saturazione):** `#D96C4A` (rosso mattone)
- **LED Verde (signal/PK):** `#6BCF7F` (verde pastello)
- **LED Rosso (clip/GR):** `#E55353` (rosso corallo)
- **LED Giallo (bypass/warn):** `#F0C75E` (giallo senape)
- **Meter Scale Bg:** `#141619` (nero meter)
- **Meter Scale Line:** `#5A5E65` (linee scala)
- **Meter Needle:** `#E5A93B` (ago ambra)
- **Knob Indicator (tacca ore 12):** `#E5A93B`
- **Switch Metal:** `#8A8F98`
- **Switch LED On:** `#6BCF7F`
- **Switch LED Off:** `#4A4E55`

## 2. SISTEMA DI WIDGET (VIZIA)

### 2.1 Manopole (Knobs)
- **Large Knob (64px):** per controlli principali (Input, Output, Mix, Threshold, Ratio)
  - **Base:** cerchio `#2A2E35` con bordo `#3A3E45`, border-radius 14px
  - **Indicatore:** tacca 3px `#E5A93B` centrata ore 12
  - **Track:** arco 270° (da -135° a +135°) con highlight `#E5A93B` per valore corrente
  - **Stati:** hover overlay ambra `rgba(229,169,59,0.15)`, disabled grigio traslucido `rgba(138,143,152,0.4)`, pressed ambra `rgba(229,169,59,0.25)`
  - **Bipolare:** valore default = centro (tacca 12); track 270° da -135° a +135°
- **Medium Knob (48px):** per EQ freq/Q/gain, filtri, drive
  - Stessa base Large, diametro ridotto; track 270° con highlight
- **Small Knob (32px):** per parametri secondari (Output trim, etc.)
  - Base `#2A2E35`, bordo `#3A3E45`, indicatore tacca 2px `#E5A93B`
  - Track 270° ridotto a 200° per piccoli range

### 2.2 Fader Verticali
- **Altezza 200px**, base `#2A2E35`, track `#3A3E45`
- Maniglia `#E5A93B` con altezza proporzionale al valore
- Etichette alto/basso in testo secondario `#8A8F98`
- Stati hover/pressed con overlay ambra

### 2.3 Toggle Switch / Levetta
- **Base:** rettangolo `#2A2E35` alto 32px, larghezza 80px, border-radius 16px
- **Maniglia:** cerchio `#E5A93B` diametro 24px, traslato a sinistra/right per stato ON/OFF
- **LED integrato:** piccolo quadrato `#6BCF7F` a destra quando ON
- **Stati:** hover leggero, disabled traslucido

### 2.4 DropdownSelect / EnumSwitch
- **Sfondo:** `#2A2E35`, bordo `#3A3E45`
- **Opzioni:** testo `#E5E1D8`, altezza riga 28px
- **Selezione:** highlight ambra `#E5A93B` su elemento scelto
- **Comportamento:** deve invocare `begin_set_parameter / set_parameter_normalized / end_set_parameter` (o macro apply!) per sincronizzare il valore host.

### 2.5 Meter GR (Gain Reduction)
- **Barra piana** altezza 24px, sfondo `#141619`, linea scala `#5A5E65`
- **Ago** colore `#E5A93B`, tipologia analogica a lancetta
- **Aggiornamento:** in `process()` via `GuiTelemetry.meter_gr = gr_db;` (o atomico equivalente)
- **Peak-hold:** 1 secondo, poi rientro

### 2.6 Channel Meter / Vu Meter
- **Barre multiple** (sinistra/destra) altezza variabile, colore verde `#6BCF7F` per segnale, rosso `#E55353` per clip
- **Modalità:** bar o spettro ridotto, aggiornamento 30 fps

### 2.7 Goniometro / Correlation Meter
- **Cerchio** `#2A2E35` con linee diagonali
- **Area centrale** verde `#6BCF7F` per correlazione positiva, rosso `#E55353` per negativa
- **Indicatore** piccola tacca ore 12 per riferimento zero

### 2.8 Preset Browser & A/B Compare
- **Lista** a scomparsa con anteprima waveform ridotta
- **Bottone A/B** con stato evidenziato ambra
- **Bottoni Save Default, Load** con icone semplici

### 2.9 DualKnob (Manopola Doppia Concentrica)
- **Due anelli concentrici** in un'unica area circolare (diametro Large 64px / Medium 48px):
  - **Anello esterno** (`primary_param`): controlla il parametro principale (es. Input Gain). Track arco 270° (da -135° a +135°), highlight ambra `#E5A93B`.
  - **Disco interno** (`secondary_param`): controlla il parametro secondario (es. Output Gain). Track arco 360° completo, highlight blu-acciaio `#5B7FA6`.
- **Hit-testing preciso** basato sulla distanza dal centro:
  - Distanza ≤ 18% del raggio → disco interno (secondary_param)
  - 18% < distanza ≤ 85% del raggio → anello esterno (primary_param)
  - Oltre 85% → passthrough (nessun parametro catturato)
- **Interazioni**:
  - **Click + drag verticale** sull'anello/disco corrispondente → modifica quel parametro
  - **Shift + drag** → fine tuning (sensibilità 0.1x)
  - **Scroll mouse** → modifica `primary_param`; **Shift + scroll** → modifica anche `secondary_param` con passo fine
  - **Doppio-click** sul disco interno → reset `secondary_param` al default (tacca ore 12); doppio-click sull'anello esterno → reset `primary_param` al default
- **Colori**: primario ambra vintage `#E5A93B`, secondario blu-acciaio `#5B7FA6` (come da codice in `crates/greg_gui_core/src/lib.rs`).
- **Tacca ore 12** (`#E5A93B`) su entrambi gli anelli come riferimento neutro/neutro.
- **Integrazione host**: invoca automaticamente `begin_set_parameter / set_parameter_normalized / end_set_parameter` tramite `ParamWidgetBase` per sincronizzazione bidirezionale con i parametri CLAP.

## 3. LAYOUT WIDGET PER PLUGIN (TABLE)
Ogni plugin espone due gruppi di parametri: **MAIN** (controlli essenziali per il fonico, manopole Large/Medium) e **ADVANCED** (tarature interne, drift, crosstalk, oversampling, Channel Setup). Di seguito la mappa completa tratta da `GUI_SPEC.md §4.5‑4.6`.

| Plugin | Parametro MAIN (etichetta UI) | Widget Tipo | Parametro ADVANCED (etichetta UI) | Widget Tipo | Note di design |
|---|---|---|---|---|---|
| **greg_fet_comp** | Threshold, Ratio, Attack, Release, Make‑up, Input/Output knob | Large Knob / Medium Knob | Oversampling (2x/4x/8x), Knee type (soft/hard), Side‑chain HPF, Channel Setup (Stereo/L‑R) | Small Knob / DropdownSelect | Manopola Large con tacca ore 12, indicatore ambra `#E5A93B`. |
| **greg_opto_comp** | Threshold, Ratio, Attack, Release, Make‑up | Large Knob / Medium Knob | Mode (Fast/Slow), Link (L/R), Input/Output, Drive (valvolare) | Toggle Switch / Small Knob | Switch per Mode/Link, LED verde `#6BCF7F` quando attivo. |
| **greg_vca_bus_comp** | Threshold, Ratio, Attack, Release, Make‑up, Link | Large Knob / Fader verticale per Mix | Oversampling, Knee, Side‑chain HPF/Filters, Channel Setup (Mono/Stereo) | DropdownSelect / Small Knob | Fader verticale per Mix, bottoni pill per Bypass. |
| **greg_vari_mu_comp** | Threshold, Ratio, Attack, Release, Make‑up | Medium Knob | Tube bias, Knee, Auto‑Gain, Channel Setup (Stereo) | Small Knob / Toggle Switch | Manopola Medium, track 270° con highlight ambra. |
| **greg_multiband_comp** | Threshold (Banda 1‑3), Ratio (Banda 1‑3), Make‑up | Medium Knob (per ciascuna banda) | Crossover Freq (3‑band), Q per banda, Oversampling per banda, Knee, Link, Channel Setup | DropdownSelect / Small Knob per ciascuna banda | colonne verticali per banda (Freq, Gain, Q, Type, Bypass). |
| **greg_brickwall_limiter** | Ceiling (limite massimo) | Small Knob | Look‑ahead (ms), Oversampling, True‑Peak enable, Channel Setup | DropdownSelect / Small Knob | Manopola Small, indicatore LED rosso `#E55353` per clip. |
| **greg_passive_eq** | Low‑Freq, Low‑Gain, High‑Freq, High‑Gain | Medium Knob (ciascuna banda) | Q Low/High, Curve type (NAB/CCIR), Input/Output trim | Small Knob | Manopole Medium per ciascuna banda, tacca ore 12. |
| **greg_console_eq** | Freq, Gain, Q per ciascuna banda (3‑band) | Medium Knob (ciascuna banda) | Type (Peak/LP/HP), M/S per banda, Auto‑Gain | DropdownSelect / Small Knob | Layout a colonne verticali, badge M/S sui controlli. |
| **greg_surgical_eq** | Freq, Gain, Q, Type (Bell/Notch) per ciascuna banda (4‑band) | Medium Knob (ciascuna banda) | Dynamic per banda (auto‑gain), M/S per banda, Solo per banda, Auto‑Gain globale | Small Knob / Toggle Switch | colonne verticali per banda, curve interattive, focus ring `#3BC7E5`. |
| **greg_air_eq** | Presence, Aire, Low‑Cut, High‑Cut | Small Knob | Type (Shelf/Peak), Q, Auto‑Gain | Small Knob | Manopole Small, accento lavanda `#B8B0C8`. |
| **greg_tilt_eq** | Pivot (frequency), Gain, Type (Low‑Shelf/High‑Shelf) | Large Knob | Saturation (transformer), Input/Output trim | Small Knob | Manopola Large, track centrata a ore 12. |
| **greg_console_channel** | Input Trim, Output Trim, Drive, Mode (Pre/Post) | Large Knob / Medium Knob | Console model (sigla tecnica), Bus crosstalk, Auto‑Gain | DropdownSelect / Small Knob | Manopole Medium, tacca ore 12, indicatori LED ambra. |
| **greg_console_mixer** | Master Trim, Bus crosstalk, Phase invert | Large Knob / Fader verticale | Mix routing (Mono/Stereo), Oversampling, Metering | DropdownSelect / Fader orizzontale | Layout orizzontale, badge per canali, focus ring ciano `#3BC7E5`. |
| **greg_tube_saturator** | Drive, Bias, Output trim | Large Knob / Medium Knob | Tube type (Triodo/Pentodo), Even/odd harmonics, Look‑ahead | Small Knob / Toggle Switch | Manopola Large, LED rosso per clip, tacca ore 12. |
| **greg_transformer_iron** | Input level, Output level, Saturation knob | Medium Knob | Hysteresis curve, Weight harmonics, Frequency weight | Small Knob | track 270°, indicatore ambra `#E5A93B`. |
| **greg_tape** | Speed (7.5/15/30 ips), Bias, Input trim, Output trim | Medium Knob / Small Knob | EQ curve (NAB/CCIR), Wow/Flutter, Crosstalk, Auto‑Gain | Small Knob / DropdownSelect | badge velocità, LED verde per bias. |
| **greg_space** | Reverb Time, Early Reflections, Density, Width | Large Knob / Small Knob | Room size, Diffusion, LPF/HPF, M/S, Auto‑Gain | Small Knob / DropdownSelect | layout a colonne per parametri, focus ring ciano. |
| **greg_chorus_ensemble** | Rate, Depth, Mix, Feedback | Medium Knob | Modulation type (BBD/Analog), Voices (2‑4), Stereo width, Auto‑Gain | Small Knob / Toggle Switch | LED verde per attivo. |
| **greg_stereo_imager** | Width, Mono‑Maker freq, Phase invert | Small Knob | M/S mode (Joint/Independent), Oversampling, Look‑ahead | Small Knob / DropdownSelect | badge M/S, focus ring. |
| **greg_meter_suite** | LUFS (Integrated, Momentary, Short‑Term), True‑Peak | Large Knob / Medium Knob (per selezione metrica) | Channel metering (GR bar), Goniometer, Correlation, Scope | Small Knob / Fader verticale | layout pulito, indicatori LED verdi/rossi, tacca ore 12 sui knob. |

*Nota:* tutti i widget rispettano la **tacca rotativa a ore 12** come valore di default/neutro; le manopole hanno track 270° (da -135° a +135°) eccetto i Small Knob che hanno track 200°. I DropdownSelect e EnumSwitch devono sempre invocare le chiamate `begin_set_parameter / set_parameter_normalized / end_set_parameter` (o macro `apply!`) per sincronizzare il valore host. Zero marchi registrati: usare solo sigle tecniche `greg_*`.

## 4. REGOLA DI DESIGN & QUALITY GATE
- **Tacca ore 12** su tutte le manopole, indicatore ambra `#E5A93B`.
- **Palette colori** conforme sezione 1.
- **EQ a colonne verticali** per plugin multi‑banda (`greg_surgical_eq`, `greg_console_eq`, `greg_multiband_comp`). Ogni colonna: Freq, Gain, Q, Type, Solo/Bypass.
- **Switch e Dropdown** usano `begin_set_parameter / set_parameter_normalized / end_set_parameter`.
- **Meter GR** visibile nella barra superiore, aggiornato in `process()` tramite `GuiTelemetry.meter_gr`.
- **Zero marchi registrati**: grep su nomi commerciali → 0 occorrenze.
- **Build & test**: `cargo build --release --workspace` → tutti i plugin compilano; `clap-signal-host 20/20 PASS`.

## 5. CHECKLIST RAPIDA (copia‑incolla)
```
- [ ] Parametri MAIN definiti per ogni plugin (Threshold, Ratio, Attack, Release, Make‑up, Input/Output)
- [ ] Parametri ADVANCED definiti (Oversampling, Knee, Side‑chain, Channel Setup, ecc.)
- [ ] Tacca ore 12 su tutte le manopole, indicatore ambra #E5A93B
- [ ] Palette colori conforme GUI_SPEC.md §1
- [ ] EQ a colonne verticali per plugin multi‑banda
- [ ] EnumSwitch/DropdownSelect usano begin/ set/ end_set_parameter
- [ ] Zero marchi registrati (grep → 0 occorrenze)
- [ ] clap-signal-host 20/20 PASS su tutti i plugin modificati
- [ ] STATE.md e TODO.md aggiornati con stato completamento/blocco
```

## 6. LIBRERIA ESTESA WIDGET & DESIGN SYSTEM PRO (v4 — Multi-Style)

### 6.1 I 5 Temi Cromatici per Archetipo (`GuiTheme`)
1. **`Theme::VintageCream` (Valvolare / Opto / Passive EQ — `greg_a2a`, `greg_a3a`, `greg_child`, `greg_eqp1a`):** Pannello `#E8DCC8`, Card `#DFD1BA`, Bordo `#B8A88E`, Testo `#1E1C1A`, Accento Rame `#D96C4A` + Ottanio `#2F6F6D`.
2. **`Theme::ConsoleSage` (Channel Strip & Console EQ — `greg_nl_ch`, `greg_nl_mixer`, `greg_73_*`, `greg_32c_*`):** Pannello `#232926`, Card `#2B332F`, Bordo `#4A5750`, Testo `#ECEBE6`, Accento Salvia `#A8B5A0` + Ambra `#E5A93B`.
3. **`Theme::TapePeach` (Nastro & FET/Saturatori — `greg_tape`, `greg_76`, `greg_exciter`):** Pannello `#1E1B1A`, Card `#282321`, Bordo `#463C38`, Testo `#F2ECE6`, Accento Pesca `#D4A373` + Ambra VU `#E5A93B`.
4. **`Theme::SpatialLavender` (Riverberi 3D, Ambient Designer, Phase/Mod — `greg_space`, `greg_ambient_designer`, `greg_phase`):** Pannello `#191822`, Card `#22202E`, Bordo `#3A364D`, Testo `#ECEAF2`, Accento Lavanda `#B8B0C8` + Cielo `#7EC8E3`.
6. **`Theme::CobaltBlue` (Opto Valvolare Blu — `greg_cl1b`):** Pannello `#182B42` (Blu Cobalto anodizzato), Card `#1F3654`, Bordo `#35567D`, Testo `#F2F4F8`, Accento Ambra `#F2A93B` + VU Meter crema retroilluminato.
7. **`Theme::RoyalViolet` (EQ & Vari-Mu Boutique Viola — `greg_massive_eq`, `greg_vari_mu_comp`):** Pannello `#22192E` (Viola Ametista profondo), Card `#2C213B`, Bordo `#4C3B66`, Testo `#F3EFF7`, Accento Oro `#E5B84B` + Rame `#D96C4A`.
5. **`Theme::ModernSurgical` (Mastering, Surgical EQ, Limiter, Gate, Xover — `greg_surgical_eq`, `greg_limiter`, `greg_gate`, `greg_digital_xover`):** Pannello `#121418`, Card `#181B21`, Bordo `#2A2F3A`, Testo `#F1F5F9`, Accento Ciano `#3BC7E5` + Ambra `#E5A93B`.

### 6.2 Varianti Estetiche dei Controlli (`WidgetStyle`)
* **Manopole (`KnobStyle` × `Large 64px` / `Medium 48px` / `Small 36px`):**
  1. `ClassicChickenHead` (puntatore sagomato vintage per selettori a scatti `Ratio`, `IPS`, `Mode`).
  2. `FlutedConsole` (ghiera zigrinata console anni '70 con **11 tacche radiali** attorno all'arco `270°` e tacca ore 12 ambra).
  3. `BakeliteSkirted` (corpo largo con gonnellino graduato numerico per `Input`, `Output`, `Threshold`, `Boost/Atten`).
  4. `ModernRingArc` (corpo satinato scuro + arco luminoso `270°` ad alto contrasto + anello focus su hover).
  5. `BipolarDetent` (zero centrale a **ore 12** con scatto magnetico morbido e arco simmetrico sinistro/destro).
* **Bottoni (`ButtonStyle`):**
  1. `MomentaryPill` (pillola arrotondata `h: 26px` per `Save`, `Load`, `Reset`, `Learn`).
  2. `LatchingIlluminated` (pulsante console `34x26px` con bordo luminoso e alone LED interno per `Mute`, `Solo`, `Bypass`, `All-Buttons`).
  3. `SegmentedGroup` (barra compatta multi-scelta `1x|2x|4x|8x`, `Stereo|M/S|Dual`, `A|B`).
  4. `AdvExpanderButton` (pulsante `+ ADV` / `- ADV` con freccia rotante per espandere/contrarre il cassetto avanzato).
* **Switch & Selettori (`SwitchStyle`):**
  1. `MetalToggleBat` (levetta metallica a 2/3 posizioni con base esagonale e LED verde/ambra).
  2. `SlideRocker` (interruttore a slitta `44x22px` fluido con LED).
  3. `DropdownPill` (`h: 28px`, popup sopra tutti i layer, selezione diretta con gesture host).
* **Fader (`FaderStyle`):**
  1. `ConsoleChannelFader` (`160..220px`, binario incassato, scala dB `+12..−∞`, detent `0 dB`, cap sagomato).
  2. `MiniHorizontalSlider` (`80..120px`, per `Mix %`, `Wow/Flutter`, `Stereo Width`).
* **Meter & Display Interattivi (`MeterStyle`):**
  1. `AnalogVuMeter` (`120x56px`, scala balistica `-20..+3 VU`, zona rossa oltre `0 VU`, ago ambra con inerzia `300 ms`).
  2. `LedPeakMeter` (multicanale `1..8 ch`, LED segmentati Verde/Giallo/Rosso, Peak-Hold `1.5s`, clip reset).
  3. `GainReductionMeter` (ago inverso `0..-20 dB` o barra ambra `0..-24 dB` + valore numerico `GR max`).
  4. `EqSpectrumCurveView` (risposta cumulativa + curve bande colorate + nodi trascinabili + FFT pre/post).
  5. `GoniometerAndCorrelation` (goniometro XY stereo + barra correlazione fase `-1..+1`).

## 7. ARCHETIPI DI LAYOUT DEDICATI (`LayoutArchetype`)
Ogni plugin deve dichiarare uno dei **7 Archetipi Strutturali** seguenti (vietata la griglia generica piatta senza sezioni):

1. **`Archetype::RackCompressor` (`greg_76`, `greg_a2a`, `greg_a3a`, `greg_2500`, `greg_bus_comp`, `greg_child`, `greg_160`, `greg_165`, `greg_gate`, `greg_limiter`):**
   - **Layout Orizzontale 3 Card:** `[INPUT / THRESHOLD]` (Large 64px) → `[TIMING / RATIO / CHARACTER]` (Medium 48px + Toggle/Segmented) → `[OUTPUT / METERING]` (Large 64px + `AnalogVuMeter` / `LedPeakMeter` IN/OUT + `GainReductionMeter` dedicato).
   - Cassetto `+ ADV` in basso per *Oversampling*, *Knee*, *Sidechain Filters*, *Drift*, *Crosstalk*, *Channel Setup*.
2. **`Archetype::ChannelStripVertical` (`greg_nl_ch`, `greg_73_*`, `greg_32c_*`):**
   - **Striscia Verticale Console (380×720 px o 2 colonne compatte):**
     - *Modulo 1 (Top — Preamp & Filters):* `Input Gain/Trim` (Large), `HPF / LPF` (Medium), `Console Model` (DropdownPill), tasto luminoso `PHASE`.
     - *Modulo 2 (Mid — EQ & Dynamics):* `EQ 3-Band` impilato (`High`, `Mid`, `Low` Medium) + `Comp Threshold` + `Output Drive / Line Trim` (stadio d'uscita dedicato).
     - *Modulo 3 (Bottom — Fader Bay):* `Pan` (`BipolarDetent` ore 12), tasti luminosi `MUTE` (rosso) e `SOLO` (ambra), **`ConsoleChannelFader` verticale (`200px`, scala dB, detent `0 dB`)** affiancato da `LedPeakMeter` stereo.
3. **`Archetype::ConsoleMixer` (`greg_nl_mixer`):**
   - **Banco Mixer Multi-Canale Orizzontale (Scrollabile/Paginato 8/16/24 ch + Master Bay fissa a destra):**
     - *Channel Strips affiancate (`68px` cad.):* Numero canale, `Input Trim` (Small), `Pan` (`BipolarDetent` Small), `Bus Assign` (`SegmentedGroup`), tasti luminosi `M` (rosso) e `S` (ambra), **`ConsoleChannelFader` verticale (`180px`)** + mini `LedPeakMeter`.
     - *Master Section (Destra, `220px`):* `Summing Topology` & `Console Model` (DropdownPill), `Output Stage Drive` (Large), `Virtual-Earth Headroom`, **`Master Fader` verticale (`200px`)** + doppio `AnalogVuMeter` L/R + `GoniometerAndCorrelation`.
4. **`Archetype::ParametricEqRack` (`greg_surgical_eq`, `greg_console_eq`, `greg_multiband_comp`):**
   - **Top:** `EqSpectrumCurveView` interattiva a tutta larghezza (`height: 180px`) con nodi banda trascinabili + analizzatore FFT.
   - **Bottom:** Colonne verticali affiancate per banda (`Freq` | `Gain` | `Q` | `Filter Type` | `Enable / Solo / M-S`).
5. **`Archetype::PassiveTubeEq` (`greg_eqp1a`, `greg_massive_eq`, `greg_air_eq`, `greg_tilt_eq`):**
   - Pannello `Theme::VintageCream` con manopole `BakeliteSkirted` Large per `Boost` e `Attenuation` accoppiate, selettori frequenze `ClassicChickenHead` e `Tube Drive` + `AnalogVuMeter`.
6. **`Archetype::TapeMachine` (`greg_tape`):**
   - **Top Bridge:** Doppio `AnalogVuMeter` illuminato (`L / R`) + selettore `Tape Speed (7.5 / 15 / 30 IPS)` e `EQ Curve (NAB / CCIR)`.
   - **Bottom Deck:** Manopole Large `Input` e `Saturation / Iron`, Medium `Bias`, `Head Bump`, `Wow / Flutter`, `Output`.
7. **`Archetype::SpatialAndUtility` (`greg_space`, `greg_ambient_designer`, `greg_ms-encoder`, `greg_ms-decoder`, `greg_phase`, `greg_bay`):**
   - Display centrale dedicato (Pad 2D / Stanza acustica / `GoniometerAndCorrelation` / 4 Slot Patchbay) circondato da card controlli `Theme::SpatialLavender` o `Theme::ModernSurgical`.

## 8. LAYOUT FISICI DEDICATI PER GLI OUTBOARD REALI IN PRODUZIONE (`plugins/`)
Ogni outboard già presente in `plugins/` segue il layout frontale fedele alla propria architettura hardware (100% originale, zero marchi registrati):

| Plugin (`plugins/`) | Tema (`GuiTheme`) | Disposizione Frontale Hardware (Sinistra → Destra) | Controlli & Stili Specifici (`WidgetStyle`) |
|---|---|---|---|
| **`greg_fet_comp`** (FET 76) | `TapePeach` (Grafite + Ambra) | `[INPUT 64px]` `[OUTPUT 64px]` \| `[ATTACK 48px]` `[RELEASE 48px]` \| `[RATIO Bank 4 Bottoni]` \| `[VU METER]` | `BakeliteSkirted` Large per Input/Output; `SegmentedGroup` / `LatchingIlluminated` (4:1, 8:1, 12:1, 20:1 + **ALL**); `AnalogVuMeter` commutabile GR/OUT. |
| **`greg-a2a`** (Opto 2A) | `VintageCream` (Crema Valvolare) | `[LIMIT/COMP Switch]` \| `[GAIN 64px]` \| `[PEAK REDUCTION 64px]` \| `[VU METER]` \| `[EMP/FLAT + LINK]` | Due enormi `BakeliteSkirted` (`64px`) al centro, `MetalToggleBat` per Limit/Comp, `AnalogVuMeter` caldo illuminato a destra. |
| **`greg-a3a`** (Opto 3A) | `ConsoleSage` (Grigio-Salvia) | `[COMP/LIMIT]` \| `[GAIN 64px]` \| `[PEAK REDUCTION 64px]` \| `[HF CONTOUR 36px]` \| `[VU METER]` | Formato half-rack compatto, due `FlutedConsole` Large + trimmer `HF Contour` Small + `AnalogVuMeter`. |
| **`greg-child`** (Vari-Mu 670) | `VintageCream` / `TapePeach` | `[INPUT L/R 64px]` \| `[THRESHOLD 64px]` \| `[TIME CONST 6-pos]` \| `[DC THRESH 48px]` \| `[AGC MODE]` \| `[DOPPIO VU]` | `ClassicChickenHead` a 6 scatti per Costanti di Tempo, `BakeliteSkirted` Large, doppio `AnalogVuMeter` L/R + `GainReductionMeter`. |
| **`greg-bus-comp` / `greg_vca_bus_comp`** | `ConsoleSage` | `[THRESHOLD 64px]` \| `[RATIO 2/4/10]` \| `[ATTACK 48px]` \| `[RELEASE 48px]` \| `[MAKE-UP 64px]` \| `[GR VU METER]` \| `[SC-HPF + IN]` | Manopole `FlutedConsole` da banco, `AnalogVuMeter` centrale dedicato alla Gain Reduction (`0..-20 dB`), `LatchingIlluminated` per IN/OUT e SC-HPF. |
| **`greg_vca_comp_160`** | `ModernSurgical` / `TapePeach` | `[THRESHOLD 64px]` \| `[RATIO 48px]` \| `[OUTPUT GAIN 64px]` \| `[VU METER + DISPLAY SELECT]` | Layout orizzontale pulito stile 1U rack, 3 manopole principali allineate + `AnalogVuMeter` commutabile Input / Output / Gain Change. |
| **`greg_vca_comp_165`** | `TapePeach` | `[THRESHOLD 64px]` \| `[RATIO 48px]` \| `[ATTACK 48px]` \| `[RELEASE 48px]` \| `[OUTPUT 64px]` \| `[PEAKSTOP 48px]` \| `[VU]` | Come `160` ma con controlli `Attack`/`Release` manuali + `Auto` toggle e stadio `PeakStop` dedicato. |
| **`greg-plugtec`** (Passive Tube EQ) | `VintageCream` | **Colonna Low:** `[LOW FREQ]` `[BOOST 64px]` `[ATTEN 64px]` \| **Colonna High:** `[BANDWIDTH 48px]` `[HIGH FREQ]` `[BOOST 64px]` `[ATTEN 64px]` `[ATTEN SEL]` \| `[TUBE DRIVE + IN]` | Layout classico a 2 blocchi Low/High: `BakeliteSkirted` Large (`64px`) per Boost e Attenuation indipendenti, `ClassicChickenHead` per i selettori di frequenza, `MetalToggleBat` per EQ IN. |
| **`greg-73-eq` / `greg-73-gain` / `greg-73-comp`** | `ConsoleSage` | `[TRIM / GAIN 64px]` \| `[HF SHELF 48px]` \| `[MF FREQ + GAIN 48px]` \| `[LF SHELF 48px]` \| `[HPF 48px]` \| `[PHASE + EQ IN]` | Modulo console 1073-style: ghiere concentrico/stepped `FlutedConsole` con corone colore per banda (Rosso/Blu/Grigio) + `LatchingIlluminated` per Phase e Bypass. |
| **`greg-limiter` & `greg-gate`** | `ModernSurgical` | `[THRESHOLD / CEILING 64px]` \| `[TIMING 48px]` \| `[LOOKAHEAD / SC-HPF 48px]` \| `[OUTPUT 64px]` \| `[LED PEAK + GR METER]` | `ModernRingArc` ciano/ambra + `LedPeakMeter` segmentato ad alta precisione con Peak-Hold e clip reset. |
| **`greg-surgical-eq`** | `ModernSurgical` | **Top:** `EqSpectrumCurveView` (20Hz–20kHz + FFT) \| **Bottom:** Colonne verticali per banda (`Freq`, `Gain`, `Q`, `Type`, `Solo/M-S/Bypass`) | Curva interattiva trascinabile + colonne verticali ordinate con focus ring `#3BC7E5`. |
| **`greg_tape`** | `TapePeach` | **Top:** Doppio `AnalogVuMeter` L/R + `7.5/15/30 IPS` + `NAB/CCIR` \| **Bottom:** `[INPUT 64px]` `[SAT/IRON 64px]` `[BIAS 48px]` `[WOW/FLUTTER]` `[OUTPUT 64px]` | Estetica registratore a bobine da mastering con VU meter ambrati e selettori velocità/curva. |
| **`greg_nl_ch` & `greg_nl_mixer`** | `ConsoleSage` | `Archetype::ChannelStripVertical` (Preamp → EQ 3-Band → Comp → Output Drive → Pan → `ConsoleChannelFader` + `LedPeakMeter`) e `Archetype::ConsoleMixer` (Strip affiancate + Master Bay) | Vero layout da banco analogico con fader verticali `200px`, `0 dB` detent, `MUTE`/`SOLO` luminosi e stadio d'uscita dedicato. |

## 9. MATERIALITÀ PROCEDURALE & FINITURE SUPERFICIALI (`SurfaceMaterial` in `greg_gui_core`)
`greg_gui_core` è la libreria grafica condivisa tra tutte le suite (`Analog-Vibe`, `Digital-Vibe`, `Creative-Vibe`, DAW). Ogni pannello o fianchetto può applicare una finitura procedurale `femtovg` leggera, sobria e scalabile HiDPI (zero asset bitmap esterni):

1. **`SurfaceMaterial::WalnutWood` (Legno Noce Scurito):** Venature organiche longitudinali (`#3E2723` / `#5D4037`, `alpha 0.08..0.14`) — ideale per fianchetti laterali (*wood cheeks*) su `greg_tape`, `greg-child`, synth e console.
2. **`SurfaceMaterial::OakAshWood` (Legno Quercia / Frassino Chiaro):** Venature calde chiare (`#C8A97E` / `#B59264`) — abbinato a `Theme::VintageCream` (`greg-a2a`, `greg-plugtec`).
3. **`SurfaceMaterial::BrushedMetal` (Alluminio / Acciaio Spazzolato):** Micro-striature orizzontali satinate (`alpha 0.03..0.05`), smusso luce/ombra `1px` sui bordi delle card e viti rack agli angoli (`ConsoleSage`, `greg_fet_comp`, `greg_vca_bus_comp`).
4. **`SurfaceMaterial::EnamelCrepe` (Lamiera Smaltata Opaca):** Micro-grana finissima a polvere (`alpha 0.025`) stile outboard anni '70 (`VintageCream`).
5. **`SurfaceMaterial::AnodizedBeadBlast` (Alluminio Anodizzato Sabbiato):** Superficie micro-satinata uniforme (`TapePeach`).
6. **`SurfaceMaterial::TolexLeather` (Rivestimento Tolex / Pelle Scuro):** Trama martellata sobria per moduli ampli/cabinet/saturatori (`greg_guitar`, `greg_tube_drive`).
7. **`SurfaceMaterial::MatteCarbon` (Vetro Satinato / Carbonio Opaco):** Superficie tecnica scura ad altissimo contrasto (`ModernSurgical`, `SpatialLavender`).

13. **`Archetype::AmpHeadAndCabinet` (`greg_guitar`, `greg_bass`, `greg_tube_drive`):**
    - Testata rivestita in `SurfaceMaterial::TolexLeather` con griglia frontale, manopole `ClassicChickenHead` (`Gain`, `Bass`, `Mid`, `Treble`, `Presence`, `Master`), LED pilota gioiello rosso/ambra e vista posizionamento microfono su cabinet IR.
14. **`Archetype::MacroChannelChain` (`greg_vocals`, `greg_drums`):**
    - Catena orizzontale di 4–5 mini-moduli in serie (*De-Ess/Gate* → *Pre/Comp* → *EQ* → *Color* → *Space/Width*), ognuno con il proprio toggle LED di bypass e mini-meter di stadio.

### 7.3 Archetipi Strumenti, Sampler, Groovebox & DAW (15–20)
15. **`Archetype::WavetableModMatrixSynth` (Synth tipo Massive / Wavetable):**
    - **Top:** 3 Oscillatori Wavetable 2D/3D + Sub/Noise + 2 Filtri ZDF.
    - **Center/Bottom:** Invilluppi/LFO grafici con **drag & drop modulazione** (anelli colorati attorno alle manopole target) + 8 Macro Knobs assegnabili.
16. **`Archetype::MultiZoneSamplerHost` (Sampler tipo Kontakt):**
    - **Left:** Browser librerie/patch; **Center:** **Keyzone & Velocity Layer Map** + **Waveform/Loop Editor**; **Bottom:** Tastiera 88 tasti con keyswitch colorati.
17. **`Archetype::GrooveboxPadSampler` (Groovebox / MPC Sampler):**
    - **Left:** **Griglia Pad 4x4** retroilluminati per banco (`A/B/C/D`), tasti `16 Levels` / `Note Repeat` e Transport; **Right:** **Sample Slicer / Chop Waveform** + 4 Q-Link Knobs + Step Grid.
18. **`Archetype::StompboxPedalboard` (Pedalboard Moduli Effetti):**
    - Pedali singoli colorati affiancati su tavola con footswitch metallico, LED dedicato, 3–4 manopole e patch cable tra stadi.
19. **`Archetype::DawArrangementAndMixer` (Finestra Completa DAW):**
    - **Top:** Transport Bar (`BPM`, `Time Sig`, `DSP Load`); **Left:** Track Headers (`Rec/Mute/Solo/Auto`); **Center:** Timeline Multi-Traccia Audio/MIDI; **Bottom Dock:** Switch rapido tra *Piano Roll / Editor* e *Console Mixer Completo* con fader verticali e Master Bus.
20. **`Archetype::VocalPitchAndFormantEditor` (`greg_pitch_clean`):**
    - Griglia semitoni verticale con curva pitch continua e blob nota trascinabili per correzione intonazione, formanti e drift.

### 6.3 Widget Specialistici per Strumenti, MPC & DAW (`greg_gui_core`)
* **`MotorizedDawFader`:** Fader da mixaggio (`220..260px`) con scala logaritmica estesa intorno a `0 dB`, readout numerico dB live, stato touch-automation e meter stereo integrato.
* **`DrumPadMatrix4x4` (MPC / Groovebox):** 16 pad quadrati retroilluminati per banco (`A/B/C/D`), simulazione velocity (`1..127`) in base alla posizione verticale del clic, nome campione e flash trigger.
* **`WaveformAndLoopViewer` (Sampler / MPC Chop / DAW Clip):** Forma d'onda ad alta risoluzione con marker trascinabili per `Start`, `End`, `Loop` e `Slice Markers`.
* **`AdsrEnvelopeGraph` (Synth / Sampler):** Curva interattiva *Attack / Decay / Sustain / Release* con nodi e curvatura trascinabili.
* **`PianoKeyboardAndRoll` (DAW / Synth / Pitch):** Tastiera virtuale con keyswitch colorati + Piano Roll MIDI con note trascinabili e corsia velocity inferiore.

### 6.4 Suite Completa Metering Pro, Spettrometri & Controlli Spaziali 3D
1. **`AnalogVuMeter`:** Quadrante balistico `-20 .. +3 VU`, zona rossa oltre `0 VU`, ago ambra (`300 ms`) + LED peak.
2. **`LedPeakAndRmsMeter`:** Barra duale **Peak + RMS** (`1..8` canali: Mono, Stereo, 5.1, 7.1), Peak-Hold `1.5s` e clip readout cliccabile.
3. **`LoudnessLufsMeter` (ITU-R BS.1770):** Barre e readout OLED per **Momentary**, **Short-Term**, **Integrated (`LUFS`)**, **LRA** e **True-Peak (`dBTP`)** con linea target.
4. **`GainReductionAndTransferCurve`:** Ago/barra GR + **storico GR a scorrimento temporale** + grafico **Transfer Curve (`I/O` + Knee)** con pallino dinamico live.
5. **`PhaseCorrelationMeter`:** Barra `-1.0 .. 0.0 .. +1.0` con zona verde (`> +0.3`), gialla (`0..+0.3`) e rossa (`< 0` controfase).
6. **`GoniometerLissajousAndPolar`:** Oscilloscopio XY Lissajous a fosfori con persistenza + modalità rosa polare direzionale.
7. **`HighResSpectrumAnalyzer`:** Spettrometro FFT (`20 Hz .. 20 kHz`, `1024..8192` pt) con curve **Pre/Post**, *Peak Hold*, *Slope Tilt* + vista **Sonogram / Waterfall**.
8. **`OscilloscopeAndTransientView`:** Oscilloscopio *Pitch-Locked* / *Transient-Locked* per ispezionare clipping, saturazione e inviluppo.
9. **`Spatial3dPannerAndSurroundRadar` (Gestione 3D & Surround):** Vista prospettica 3D (**Azimuth**, **Elevation**, **Distance/Spread**) trascinabile + mappa speaker **5.1 / 7.1 / Ambisonics**.
10. **`AcousticRoomGeometryCanvas` (`greg_ambient_designer`):** Piantina/vista 3D vettoriale di stanze, chiese, boschi e colonne con materiali selezionabili, raggi di riflessione e grafico **RT60 per ottava**.
- **Gain Staging Visivo (Channel Strip vs Console Mixer):** Nei Channel Strip standalone (`greg_nl_ch`, `greg-73-strip`, `greg_32c_strip`), lo stadio di pilotaggio della non-linearità di uscita (`Output Drive` pre-trasformatore + trim compensato) è esposto come **Knob rotativo** (`FlutedConsole` / `BakeliteSkirted`) per compattezza ed ergonomia; nel banco completo (`greg_nl_mixer`) e nella console DAW, lo stesso pilotaggio diventa un **Fader verticale (`ConsoleChannelFader` 100 mm)** con detent `0 dB`.

## 11. ESTETICA GIAPPONESE *WA* & *WABI-SABI* (`SumiDark` Default & `WashiLight` Toggle)
- **Triade Cromatica Unica (Bianco Washi + Nero Sumi + Rosso Mattone):** Tutti i plugin non storici / chirurgici / utility (`greg-surgical-eq`, `greg-limiter`, `greg-ms-encoder`, `greg-ms-decoder`, `greg-phase`, `greg_space`, `greg_bay`, `greg_multiband_rack`, `greg_sat_eq`, `greg_meter_suite`) condividono la stessa identità grafica minimalista con commutazione istantanea `◐` in toolbar tra modalità scura (default riposante per lunghe sessioni) e modalità chiara:
  - **`Theme::SumiDark` (Default riposante — Nero Carbone / Bianco Washi / Rosso Mattone):** sfondo nero-carbone morbido *Sumi* (`#1A1B1D`, mai `#000000`), cerchi vuoti e testo in Bianco Avorio *Washi* (`#E5E2DA`), griglie secondarie `#4A4D52`, punti attivi e curve selezionate in **Rosso Mattone / Terracotta *Bizen* (`#C8523B`)**.
  - **`Theme::WashiLight` (Variante chiara — Bianco Carta / Nero Inchiostro / Rosso Mattone):** sfondo Bianco Carta *Washi* caldo (`#F4F2EC`), cerchi vuoti e testo in Nero Inchiostro (`#1A1B1E`), accenti e punti attivi in **Rosso Mattone *Urushi* (`#B8432E`)**.
- **Grammatica Geometrica *ZenMinimal*:**
  - **`KnobStyle::ZenMinimalRing`:** cerchio vuoto a tratto sottile (`1.5px`) con interno trasparente e un **piccolo cerchio pieno in Rosso Mattone** vicino al bordo interno come indicatore di posizione.
  - **`FaderStyle::ZenMinimalLine`:** singola linea guida sottile (`1px`) con **linea/tacca perpendicolare di Unity Gain (`0 dB`)** e cursore a cerchio vuoto scorrevole.
  - **Switch, Meter & EQ:** toggle/switch a **cerchio vuoto (`1.5px`) che si riempie in Rosso Mattone quando attivo**; pulsanti/selettori a contorno sottile (`1px`); meter a barra sottile (`2–3px`) senza cornici; spettrometro e nodi EQ a cerchio vuoto coordinati ai knob.

## 12. IDENTITÀ VISIVE DEDICATE PER `MASTERING-VIBE` & `CREATIVE-VIBE`
- **`Mastering-Vibe` (`Theme::MasteringHybrid` — Alta Precisione Analogico + Digitale):**
  - Telaio in titanio antracite (`#1D2024`) con incisioni laser a passo fine (niente ruggine o usura).
  - **Sezione Analogica Calibrata:** doppi **VU meter balistici** retroilluminati ad alta precisione + manopole **stepped a scatti** in ottone/alluminio tornito.
  - **Sezione Digitale di Misura:** display ad alto contrasto per **LUFS (Integrated / Short-Term), LRA, True-Peak, Correlazione di Fase, Goniometro** e curve Linear-Phase/Limiter.
- **`Creative-Vibe` (`Theme::BauhausGrid` — Minimalismo Industriale Occidentale / Dieter Rams):**
  - Design geometrico razionalista occidentale (distinto dal *Wabi-Sabi* giapponese di `Digital-Vibe`): griglie modulari nette per gli slot componibili ("plugin del plugin"), superfici opache Grigio Calce (`#242629`) o Gesso Tecnico (`#E9E9E6`).
  - Manopole cilindriche piatte con tacca radiale netta, switch meccanici a barretta e accenti cromatici funzionali sobrî (**Arancio Segnale `#E85D2A`**, **Blu Tecnico `#2D6CDF`**, **Verde Oscilloscopio `#36A873`**).

## 13. COERENZA STILISTICA TRASVERSALE & METER VIEW IN `+ ADV`
- **Coerenza Stilistica (Zero Liste Rigide di Widget):** Qualsiasi suite può integrare qualsiasi tipologia di meter o controllo (VU meter, Peak/True-Peak, GR, LUFS, Spettrometro), declinandolo però nella grammatica visiva della propria suite:
  - *Analog-Vibe:* materico e vissuto (vetro, scala retroilluminata, ombre, patina).
  - *Digital-Vibe (Wa / Wabi-Sabi):* minimale quasi disegnato a tratto di penna/pennello: VU meter con arco sottile `1px` + lancetta lineare + punto Rosso Mattone; Peak meter delimitato esclusivamente da **due angoli contrapposti (`⌜` e `⌟`)** tracciati a filo d'inchiostro senza cornice chiusa, con barra sottile e segnapicco Rosso Mattone.
  - *Mastering-Vibe:* alta precisione calibrata (VU incisi al laser affiancati a Peak/True-Peak/LUFS ad alta densità).
  - *Creative-Vibe (Bauhaus / Rams):* geometrico razionalista occidentale con accenti funzionali primari.
- **Opzione `Meter View` nel Pannello `+ ADV` (`Single` vs `Per-Channel`):** Ogni GUI espone nel cassetto `+ ADV` il selettore **`Meter View: Single | Per-Channel`** (alimentato via atomici lock-free da `GuiTelemetry`): di default mostra il meter compatto unico/stereo, mentre in modalità `Per-Channel` mostra i singoli meter per ciascun canale attivo (`1..=8ch`).

## 14. FONT EMBEDDED OFL (`include_bytes!` — ZERO DIPENDENZA DAI FONT DI SISTEMA)
- **Regola Obbligatoria:** Mai fare affidamento sui font di sistema dell'OS (rischiano di mancare su Linux/Windows/macOS impedendo il rendering del testo in `femtovg`). Tutti i font devono essere incorporati nel binario tramite `include_bytes!` in `crates/greg_gui_core/assets/fonts/` con licenza **SIL OFL** e registrati via `cx.add_font_mem(...)`.
- **Set Font Ufficiale (3 famiglie OFL):**
  - **UI Sans (`Inter`):** etichette minimaliste *Wa / Wabi-Sabi* (`Digital-Vibe`) e *Bauhaus / Rams* (`Creative-Vibe`).
  - **Numerica & Strumentazione (`JetBrains Mono` / `IBM Plex Mono` tabular):** valori dB, Hz, LUFS, fase e scale calibrati di `Mastering-Vibe` (zero jitter orizzontale durante l'aggiornamento valori).
  - **Serigrafia Pannelli (`Archivo` / `Space Grotesk`):** targhette e diciture incise per i telai storici di `Analog-Vibe`.

## 15. FORMATO RACK CHANNEL STRIP (OUTPUT A KNOB) VS MIXER VERTICALE CAMALEONTICO (`GREG_NL_MIXER` / DAW)
- **Channel Strip & Singoli Moduli (Formato Rack Orizzontale 19" con `Output` a `Knob`):**
  - Ogni Channel Strip (`greg-73-strip`, `greg_nl_ch` standalone e tutti i futuri `greg-*-strip`) e i singoli moduli che lo compongono hanno un **design rack orizzontale dedicato** fedele all'hardware (`Preamp` -> `EQ` -> `Dinamica` -> `Output`), usando esclusivamente **manopole rotative (`Knob`)** anche per l'Output (nessun fader verticale nei plugin standalone).
- **Mixer Multi-Canale (`greg_nl_mixer` & Mixer DAW — Strisce Verticali con `ConsoleChannelFader` + Skin Dinamica per Canale):**
  - Nel mixer ogni canale è reso come striscia verticale (`ChannelColumn`) con **`ConsoleChannelFader` 100 mm** in basso.
  - **Adattamento Visivo Dinamico per Canale:** cambiando la tipologia/modello di banco su una singola striscia del mixer (es. *ClassATransformer8078*, *VcaConsole4000*, *DiscreteOpAmp2520*, *VintageTubeDeskTG*, *SuperAnalogue9000*), **la singola striscia cambia automaticamente palette, finitura pannello e stile manopole** per riflettere il carattere analogico selezionato su quel canale.


## Regole Permanenti Calibrazione Analogica, Layout Hardware & Divisione Suite (2026-12-05)
- **Zero `HEADROOM_PAD` Artificiali & Calibrazione Reale `0 VU = -18 dBFS`:** Vietato attenuare il segnale prima degli stadi analogici (`HEADROOM_PAD = 0.25` vietato). Tutto lavora al livello reale di input (`1.0x`), calibrato su **`0 VU = -18.0 dBFS`** (`0.12589254` lineare) affinché già al solo inserimento (`0 dB GR` / EQ flat) si percepisca il carico naturale di trasformatori, valvole e stadi discreti, verificato tramite **misure FFT reali di THD (`H2..H5`)** contro l'hardware originario (mantenendo `0.0 -> 0.0` a riposo).
- **Suite `Digital-Vibe` (*Wa / Wabi-Sabi*):** Dedicata alla chirurgia digitale pura (`f64`, zero saturazione parassita, fase lineare/minima commutabile: `Surgical EQ`, `Linear-Phase HPF/LPF`, `De-Esser`, `Clean Comp`, `Resonance Suppressor`, `Spectral Ducker`, `SubSample AutoAlign`, `Dynamic Multiband Spectral Rider` con sidechain per banda, `Sat-EQ`) + FX digitali creativi (`Space 3D`, `Pitch FX`, `Shimmer/Delay`).
- **Footer Fisso & Simbolo Yin-Yang (`☯`):** Tutti i plugin mostrano **valori numerici in tempo reale accanto a ogni meter** e una **barra orizzontale di correlazione di fase fissa con zero centrale (`-1.0 .. 0.0 .. +1.0`)** nel footer. Il toggle tema giapponese (*Sumi Dark* ↔ *Washi Light*) NON va nella barra superiore: va renderizzato come **piccolo simbolo vettoriale Yin-Yang (`☯`) nell'angolo in basso a destra del footer esclusivamente sui plugin `Digital-Vibe`**.
- **Impilamento & Orientamento Hardware Reale:**
  - **Channel Strip standalone (`greg-73-strip` e futuri strip):** formato **Rack 2U Orizzontale (`~1040x340 px`)** da sinistra a destra (`Preamp` → `EQ` → `Dinamica` → `Output a Knob + VU/GR Meter`), mai griglie generiche o slider verticali.
  - **Canali & Mixer Console (`greg_nl_ch` & `greg_nl_mixer`):** formato **Striscia Verticale da Banco (`ChannelColumn`)** dall'alto in basso con **`ConsoleChannelFader` verticale 100 mm** e skin camaleontica per modello banco.
  - **Outboard singoli (`1176`, `LA-2A`, `Pultec`, `DBX`, `Bus Comp`, `Fairchild`, `Tape`):** disposizione frontale fedele all'hardware originale.
- **Divisione Fisica Cartelle Suite & Compilazione `-j 1`:** I crate vengono organizzati fisicamente sotto `suites/analog-vibes/`, `suites/digital-vibes/`, `suites/mastering-vibes/` e `suites/creative-vibes/` preservando intact i `git subtree` (`core-dsp`, `crates/greg_gui_core`, `tools/clap-validator-host`). Usare sempre **`-j 1`** nei comandi `cargo` nella VM per evitare file lock e swap.


## Specifiche Condivise Analizzatori di Spettro & Curve EQ (2026-12-05)
- **Scale & Campanature Filtri:** Tutti gli analizzatori di spettro e viste EQ mostrano scale pulite in `Hz` (`20 Hz .. 20 kHz`) e `dB` (`-60 .. 0 dB` / `±18 dB`) e disegnano le **singole campanature di ciascun filtro** oltre alla curva cumulativa (con la banda attiva evidenziata in Rosso Mattone).
- **Cursor Frequency/dB Readout (Universal Hover):** Passando il mouse sopra qualsiasi analizzatore di spettro viene mostrato un mirino sottile e, sotto il cursore, il valore esatto di **Frequenza (`Hz`/`kHz`), Nota musicale e Livello (`dB`)** in font monospace tabulare.
- **Vista Canali Separati (`Sum | L/R | M/S`):** Tutti gli analizzatori condividono la possibilità di visualizzare **entrambi i canali separatamente** (`Left` vs `Right` e `Mid` vs `Side` con due tracciati distinti oltre alla somma).


## Barra Superiore Sottile & Pannello + ADV a Copertura Totale (2026-12-05)
- **Barra Superiore Sottile ed Elegante (`34..38 px`):** Niente barre spesse o grezze. Nome plugin inciso a sinistra, controlli workflow compatti (`A/B`, `Copy`, `Paste`, `Save`, `< Preset >`) al centro-destra e pulsante **`+ ADV`** all'estrema destra.
- **Pannello `+ ADV` a Copertura Totale (`Full-Panel Overlay`):** Cliccando **`+ ADV`** (sotto la toolbar superiore), la vista avanzata **copre l'intera area `MAIN` fino al footer** (mantenendo invariata la dimensione esterna della finestra nella DAW), organizzando con ampio respiro tutte le tarature interne (`Transformer/Iron`, `Analog Drift`, `PSU Sag`, `Oversampling`, `Sidechain`, `Stereo Link`, `Channel Setup`, `Meter View: Single | Per-Channel`) e richiudendosi istantaneamente al secondo clic su **`- ADV`**.
