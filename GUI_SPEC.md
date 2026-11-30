# GREG AUDIO ECOSYSTEM — GUI DESIGN SPECIFICATION (v3)
**Proprietà:** Alberto Gregorio Ferraris. **Licenza:** Dual (GPLv3+ / Commerciale).
**Stile:** Hardware Moderno Piatto 2D Ibrido (Analog Vintage Pastello + Pulizia Digitale).

## 0. FILOSOFIA & CONTESTO
L'interfaccia deve avere un'anima **analogica vintage** (pannellli in pastello anni '70/80, manopole fisiche, meter a lancetta) ma con la **pulizia e precisione del digitale moderno** (preset browser, analyzer ad alta risoluzione, layout chirurgico). 
Nessun effetto finto 3D, bevel esagerati o wood-panel kitsch. Tutto è piatto, pulito, con ombre soft e colori pastello desaturi che richiamano l'hardware anni '70 (Moog, Roland, Oberheim, Neve, API, Telefunken). 
I plugin digitali ( EQ chirurgici, limiter, metering ) usano un approccio "Modern Clean" con pannellli scuri e accenti neon soft, mantenendo la coerenza con il sistema.

## 1. SISTEMA DI COLORI (VINTAGE PASTEL PALETTE)
Palette pastello desaturata che richiama l'hardware analogico vintage (Moog, Roland, Oberheim) ma con sfondo scuro per comfort visivo e contrasto.

### 1.1 Palette Base
- **Panel Base (hardware scuro):** `#1A1D23` (grigio antracite bluastro)
- **Panel Alto (racks):** `#20232A` (leggermente più chiaro)
- **Panel Vintage Color (accents sezioni):** 
  - **Crema:** `#E8DCC8` (pannellli valvolari)
  - **Salvia:** `#A8B5A0` (sezioni EQ)
  - **Pesca:** `#D4A373` (sezioni calde)
  - **Lavanda:** `#B8B0C8` (sezioni modulazione)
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
- **Knob Indicator:** `#E5A93B` (tacca ore 12)
- **Switch Metal:** `#8A8F98` (levetta)
- **Switch LED On:** `#6BCF7F` (verde)

### 1.3 Stati
- **Hover:** `rgba(229, 169, 59, 0.15)` (overlay ambra soft)
- **Disabled:** `rgba(138, 143, 152, 0.4)` (grigio traslucido)
- **Active/Pressed:** `rgba(229, 169, 59, 0.25)` (ambra più intenso)
- **Focus Ring:** `#3BC7E5` (ciano 2px)

## 2. SISTEMA DI WIDGET (VIZIA)

### 2.1 Manopole (Knobs)
- **Large Knob (64px):** per controlli principali (Input, Output, Mix, Threshold, Ratio)
  - **Base:** cerchio `#2A2E35` con bordo `#3A3E45`
  - **Indicatore:** tacca 3px `#E5A93B` centrata ore 12
  - **Track:** arco 270° (da -135° a +135°) con highlight `#E5A93B` per valore
  - **Stati:** hover overlay ambra, disabled grigio traslucido
  - **Bipolare:** tacca ore 12 = default, track da centro
- **Medium Knob (48px):** per EQ freq/Q/gain, filtri, drive
  - Stessa base Large, diametro ridotto
  - Track 270° con highlight
- **Small Knob (36px):** per parametri avanzati, Q, freq, pan
  - Base `#2A2E35`, indicatore 2px
  - Track 270° minimale

### 2.2 Slider (Fader)
- **Fader Scanalato (verticale, 120px):** 
  - **Slot:** `#141619` con scanalature `#2A2E35`
  - **Cap:** rettangolo 24x16px `#3A3E45` con tacca `#E5A93B`
  - **Track:** fill `#E5A93B` per valore
  - **Stati:** hover cap `#4A4E55`, disabled grigio

### 2.3 Switch (Levetta)
- **Toggle Levetta (orizzontale, 40x20px):**
  - **Base:** `#2A2E35` con bordo `#3A3E45`
  - **Levetta:** metallo `#8A8F98` con ombra soft
  - **LED On:** `#6BCF7F` (verde) a destra
  - **LED Off:** `#141619` (spento) a sinistra
  - **Stati:** hover base `#3A3E45`, disabled grigio

### 2.4 Bottoni (Pill Button)
- **Pill Button (80x28px):**
  - **Base:** `#2A2E35` con bordo `#3A3E45`, border-radius 14px
  - **Testo:** `#E5E1D8` 11px
  - **LED:** `#6BCF7F` (on) / `#141619` (off)
  - **Stati:** hover `#3A3E45`, pressed `#1A1D23`

### 2.5 Dropdown (Pillola)
- **Dropdown Select (100x28px):**
  - **Base:** `#2A2E35` con bordo `#3A3E45`, border-radius 14px
  - **Testo:** `#E5E1D8` 11px
  - **Freccia:** `#8A8F98` a destra
  - **Menu:** `#1A1D23` con items `#E5E1D8`, hover `#E5A93B`

### 2.6 Meter Analogici
- **Meter a Lancetta (diametro 80-120px):**
  - **Faccia:** `#141619` (nero)
  - **Scala:** archi concentrici `#5A5E65` con tick 0/-3/-6/-12/-20 dB
  - **Ago:** `#E5A93B` 2px, pivot `#3A3E45`
  - **LED Over:** `#E55353` (rosso) top
  - **Stati:** ago fluido, disabled静止

### 2.7 Meter Digitali (Barre)
- **Barra GR/LUFS (verticale, 200px):**
  - **Bg:** `#141619`
  - **Fill GR:** `#E55353` (rosso) da top
  - **Fill LUFS:** `#6BCF7F` (verde) da bottom
  - **Grid:** `#2A2E35` linee
  - **Peak Hold:** `#F0C75E` (giallo) 2px

## 3. LAYOUT GENERALE (UNIVERSALE)
Finestra 1200x800px (scalabile). 
- **Top Bar (60px):** 
  - SX: Logo "GREG AUDIO" (font sans-serif bold, `#E5E1D8`)
  - Centro: Preset Browser dropdown + A/B/C/D tabs + Copy/Paste/Save Default (pill buttons)
  - DX: Metering numerico LUFS/True-Peak/GR (font mono, `#3BC7E5`)
- **Main Area (620px):** 
  - Pannelllo principale `#1A1D23` con sezioni color pastello
  - Griglia 12 colonne, gap 10px, padding 20px
  - Knob Large/Medium allineati, meter a lancetta posti sopra sezioni
- **Advanced Panel (scomparso, 120px):** 
  - Toggle "+ADV" in top bar apre pannello bottom `#20232A`
  - Controlli: Oversampling, Drift, Crosstalk, Channel Setup, Knee, Bypass, Polarity
- **Status Bar (20px):** 
  - Sampling rate, buffer size, latency, CPU (font mono 9px `#8A8F98`)

## 4. LAYOUT PER PLUGIN (20 IMPLEMENTATI + PIANIFICATI)

### 4.1 Compressori (FET, Opto, VCA, Vari-Mu, Multiband, Brickwall)
- **Layout:** 3 sezioni orizzontali
  - **SX (Crema `#E8DCC8`):** Input/Output Large knob + Meter a lancetta GR/Riduzione
  - **Centro (Salvia `#A8B5A0`):** Threshold/Ratio/Attack/Release (Large/Medium knob) + Knee pill
  - **DX (Pesca `#D4A373`):** Mix/Preset/SC Source/Channel Mode (Medium knob + dropdown)
- **Advanced:** Oversampling, Drift, SC Listen, SC HPF/LPF/Bell, Polarity L/R, Bypass
- **Widget:** 4 Large knob, 2 Medium, 1 meter lancetta, 3 pill button, 2 dropdown

### 4.2 EQ (Surgical, Console, Passive, Air, Tilt)
- **Layout:** Colonne verticali per banda (Surgical EQ)
  - **Ogni colonna (100px):** Freq (Medium knob), Q (Small knob), Gain (Large knob), Type (dropdown), Solo/Bypass (pill)
  - **Top:** Analyzer spectrum (200px altezza) con curve interattive
  - **Bottom:** Output/Gain (Large knob) + M/S toggle + Dynamic EQ pill
- **Stati:** hover colonna `#E5A93B` overlay, disabled grigio
- **Widget:** 5 colonne x 4 knob, 5 dropdown, 10 pill, 1 analyzer

### 4.3 Saturazione & Console (Tube, Transformer, Tape, Console Channel/Mixer)
- **Layout:** 2 sezioni
  - **SX (Crema):** Drive/Input (Large knob) + Bias (Medium) + Meter a lancetta THD
  - **DX (Salvia):** Output/Comp (Large knob) + Mix (Medium) + Type dropdown (Triode/Pentodo/Iron)
- **Advanced:** Oversampling, Hysteresis %, Analog Drift, PSU Sag, Crosstalk
- **Widget:** 3 Large knob, 2 Medium, 1 meter, 2 dropdown, 4 pill

### 4.4 Spazio & Modulazione (Space, Chorus, Imager, Meter Suite)
- **Layout:** 3 sezioni
  - **SX (Lavanda `#B8B0C8`):** Decay/Size (Large knob) + Pre-Delay (Medium)
  - **Centro (Crema):** Modulation (Rate/Depth Medium knob) + Type dropdown
  - **DX (Salvia):** Mix/Width (Large knob) + Mono-Maker (Small knob) + Goniometro (meter)
- **Widget:** 4 Large knob, 4 Medium, 2 meter (lancetta + goniometro), 3 dropdown

### 4.5 Dinamica & Utility (Gate, Limiter, Stereo Imager)
- **Layout:** 2 sezioni
  - **SX:** Threshold/Ratio (Large knob) + Meter GR/LUFS (barra verticale)
  - **DX:** Attack/Release (Medium knob) + Mix/Channel Setup (dropdown)
- **Widget:** 3 Large knob, 2 Medium, 1 meter bar, 2 dropdown, 3 pill

## 5. REGOLE DI IMPLEMENTAZIONE
- **Griglia:** 12 colonne, gap 10px, padding 20px
- **Knob:** reattivi, drag verticale, shift per fine, tacca ore 12 default
- **Meter:** aggiornamento 30fps, smoothing 0.3s, peak hold 1s
- **Preset:** dropdown con search, A/B/C/D tabs, Copy/Paste, Save Default
- **Responsive:** scala 0.8x/1.0x/1.2x, layout fluido
- **Zero Marchi:** solo ID tecnici (es. `greg_fet_comp`), UI label allusive (es. "FET Drive", "Opto Level")
- **Reattività:** tutti i controlli bidirezionali con host, `begin_set_parameter`/`set_parameter_normalized`/`end_set_parameter`
- **Stati:** hover, pressed, disabled, focus ring ciano

## 6. PALETTE VINTAGE PER SEZIONE
- **Valvolare/Opto:** Crema `#E8DCC8` + ambra `#E5A93B`
- **EQ/Console:** Salvia `#A8B5A0` + ciano `#3BC7E5`
- **Saturazione/Drive:** Pesca `#D4A373` + mattone `#D96C4A`
- **Modulazione/Spazio:** Lavanda `#B8B0C8` + ciano `#3BC7E5`
- **Metering/Limiter:** Antracite `#1A1D23` + verde `#6BCF7F` + rosso `#E55353`

## 7. FIX P2-16 (TASK PER CLINE)
- [ ] **P2-16:** Implementare gesture `begin_set_parameter`/`set_parameter_normalized`/`end_set_parameter` in `EnumSwitch` e `DropdownSelect` (plugins `greg_space`, `greg_tape`, `greg_surgical_eq`, `greg_console_eq`, `greg_chorus_ensemble`).
- [ ] **P2-16:** Verificare scrittura `gain_reduction_db` in `process()` di tutti i compressori (es. `greg_fet_comp`, `greg_vca_bus_comp`, `greg_child`, `greg_a2a`, `greg_a3a`, `greg_bay`, `greg_nl_ch`).
- [ ] **P2-16:** Aggiungere `schedule_repaint()` dopo `set_gr_and_phase()`.