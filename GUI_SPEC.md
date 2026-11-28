# GUI_SPEC.md — LINEE GUIDA DESIGN & ARCHITETTURA UI ANALOG-VIBE

## 1. Filosofia Estetica & Ergonomia Studio
- **Stile Hardware Autentico ma Leggibile:** Pannelli scuri antiriflesso (`#181A1F` / `#20232A`), accenti caldi ambra/ottone (`#E5A93B`), scale graduate nitide e feedback visivo immediato senza affaticamento in lunghe sessioni di mix.
- **Identità Visiva per Famiglia Hardware:**
  - *Vintage Tube / Opto (`greg-a2a`, `greg-child`, `greg-eq`):* manopole stile Bakelite / Chickenhead, tonalità calde e VU meter ambrati.
  - *British Console / FET (`greg_76`, `greg-bus-comp`):* selettori a scatti colorati e indicatori LED ad alto contrasto.
  - *Surgical / Modern (`greg-surgical-eq`, `greg-limiter`, `greg_bay`):* grafica tecnica pulita, curve vettoriali nitide e lettura numerica diretta.
- **Gerarchia a Due Livelli:**
  - **Main Panel (sempre visibile):** solo i controlli primari dell'unità hardware reale + meter `IN` / `OUT` / `GR`.
  - **Pannello Avanzato a Scomparsa (`+ ADV`):** parametri fisici nascosti del circuito (*Transformer Iron %*, *Analog Drift*, *PSU Sag*, *Oversampling*), per mantenere il pannello principale pulito e fedelissimo all'originale.

## 2. Regole Tecniche Vizia & Real-Time Safety (`crates/greg_gui_core`)
- **Zero-Crash UI Thread:** Registra sempre il `Model` Vizia (`EditorData.build(cx)`) nel `Context` prima di istanziare widget/slider e avvolgi la closure `cx` in `std::panic::catch_unwind` affinché `window_thread` non possa mai abortire la DAW.
- **Telemetria Lock-Free (60 FPS):** Scritture dal thread audio `process()` esclusivamente tramite `AtomicU32` / `AtomicBool` con `Ordering::Relaxed`; sanitizzazione obbligatoria `if v.is_finite() { v } else { 0.0 }` prima del disegno.
- **Layout JSON Esterno (`gui_layout.json`):** Supporto completo a coordinate assolute (`GuiLayoutSpec`) con fallback automatico alla griglia procedurale se il JSON manca o è invalido.

## 3. Specifiche Studio GUI Designer Standalone (`target/gui_designer.html`)
- **Separato dai Report di Test:** Nessun grafico Bode/THD nella vista Designer; area di lavoro focalizzata su **un singolo plugin alla volta**.
- **Libreria Widget a Sinistra:** Anteprima reale trascinabile di manopole rotative, fader, switch, meter (`IN`, `OUT`, `GR`) e spettro.
- **Smart Guides Magnetiche & Riferimenti Fissi:** Allineamento automatico alla stessa altezza (`Y`), stesso centro (`X`) e bordi/sezioni della finestra.
- **Menu Contestuale Tasto Destro (`Right-Click`):** Assegnazione diretta del parametro CLAP (`param_id`), cambio stile widget, duplicazione ed eliminazione, più selettore colori e tasto **Salva `gui_layout.json`**.

---

## Standard Layout & Interazione GUI 2D (`greg_gui_core` v2)
- **3 Dimensioni Manopola (`KnobSize`):**
  - `KnobSize::Large` (`64px`): Controlli primari / *hero* (es. `Threshold`, `Output / Makeup`, `Drive / Trim`, Gain EQ principali).
  - `KnobSize::Medium` (`48px`): Controlli secondari / dinamici (`Input`, `Ratio` continuo, `Attack`, `Release`, `Mix`, Frequenze).
  - `KnobSize::Small` (`36px`): Predisposto nel motore grafico per rifiniture future, **non utilizzato** nei layout base attuali.
- **Cella Controllo Non Sovrapposta (`VStack` a 3 fasce centrate):**
  1. Top (`18px`): Label parametro bianca centrata (`hoverable(false)`).
  2. Center (`48px–68px`): Controllo grafico (`RotaryKnob`, `DropdownSelect`, `ToggleSwitch`).
  3. Bottom (`18px`): Valore formattato ambra centrato (`hoverable(false)`).
- **Menu a Tendina (`DropdownSelect`) & Interazione Mouse:**
  - Tutti i parametri discreti / enum (`Oversampling`, `Model / Revision`, `Topology`, `Filter Type`, `Knee`) usano `DropdownSelect` cliccabile con menu a tendina.
  - I parametri continui (incluso `Ratio` sui compressori) usano `RotaryKnob` con drag verticale relativo fluido (`200.0 px` per tutta la corsa `0.0..1.0`, `0.1x` con `Shift`) e `cx.needs_redraw()` emesso **solo** al cambio effettivo del valore.
  - Il footer mostra il valore dinamico reale della Gain Reduction in dB (`format!("{:.1} dB", gr_db)`), mai placeholder statici, e l'altezza della finestra si adatta alle righe effettive della griglia.
- **4 Archetipi di Layout Standardizzati:**
  1. **Compressori & Dinamica (10 plugin):** `Threshold` + `Output/Makeup` (`Large`); `Input`, `Ratio` (rotativo), `Attack`, `Release`, `Mix` (`Medium`); selettori modalità in `DropdownSelect`; `Stereo Link` / `Sidechain` in `ToggleSwitch`.
  2. **Equalizzatori (2 plugin):** Gain principali (`Large`), Frequenze/Q/Attenuazione (`Medium`), curve/filtri/fase in `DropdownSelect`.
  3. **Canali & Console (3 plugin):** `Drive/Trim` + `Master/Output` (`Large`), `Crosstalk/Sat` (`Medium`), `Console Model` / `Topology` in `DropdownSelect`.
  4. **Matrici & Fase (3 plugin):** Controllo primario (`Gain` / `Phase Shift` in `Large`), secondario (`Width` / `Micro-Delay` in `Medium`), polarità in `ToggleSwitch`.
  5. **Saturatori & Nastro (`greg_tape`, `greg_tube_drive`, `greg_diode_sat`, ecc.):**
     - `KnobSize::Large` (`64px`): `Input Drive` / `Saturation` e `Output Trim` (controlli hero di calibrazione armonica).
     - `KnobSize::Medium` (`48px`): `Bias`, `Iron / Transformer %`, `Head Bump`, `HF Roll-off`, `Dry/Wet Mix`.
     - `DropdownSelect`: `Tape Speed (7.5 / 15 / 30 IPS)`, `EQ Curve (NAB / CCIR)`, `Tube Mode (Triode / Pentode / Dual)`, `Oversampling (1x/2x/4x/8x)`.
  6. **Riverberi & Spazio 3D (`greg_space`, `greg_ir_reverb`, ecc.):**
     - `KnobSize::Large` (`64px`): `Decay Time (s)` / `Room Size` e `Dry/Wet Mix` (controlli primari di spazio).
     - `KnobSize::Medium` (`48px`): `Pre-Delay (ms)`, `Damping`, `Early/Late Mix`, `Diffusion`, `Spatial Width / ITD`, `Modulation Depth`, `Low Cut`, `High Cut`.
     - `DropdownSelect` / `ToggleSwitch`: `Room Algorithm / Topology`, `Stereo / Binaural Mode`, `Channel Setup`.
  7. **Layout EQ a Colonne Verticali (`EqBandSpec` — `greg_surgical_eq`, `greg_resonance_killer_eq`, `greg_1073_1081_eq`, `greg_550_560_eq`):**
     - Ogni banda EQ è renderizzata come una **striscia verticale affiancata da sinistra (`Low`) a destra (`High`)** con `Gain` (`Large`/`Medium` con tacca bipolare a ore 12), `Frequency` (`Medium`), `Q` (`Medium`), selettore tipo filtro (`DropdownSelect`) e pulsanti `Band Enable` + `Band Solo / Resonance Hunt` (`ToggleSwitch`).

## 4. GUI 2D Redesign v3 — Studio Hardware Flat / FabFilter / TDR Style

- **Obiettivo:** zero sovrapposizioni testo, manopole 2D pro, dropdown reali, pillole LED, card pannelli, meter dB, fix `greg_gate` / `greg_dbx_160`.

### 4.1 Zero Text Overlap (VStack)
- Per ogni knob/slider usare un layout `VStack` a 3 fasce: label in alto, controllo centrato, valore formattato in basso (max 1–2 decimali, mai `1.0000001 ms`).
- Pulsanti/toggle mantengono il valore centrato nel riquadro.

### 4.2 Professional 2D Rotary Knobs
- Background arc 270°, active arc luminosa.
- Unipolar: arc da minimo verso massimo; bipolar: arc da centro (ore 12) verso destra/sinistra con tick a ore 12.
- Bordo sottile, pointer nitido.

### 4.3 True Dropdown & Pill Buttons
- `DropdownSelect` cliccabile con icona `▾` e popup lista.
- `PillButton`: rounded rect con LED dot per toggles/top-bar (`A/B`, `Copy/Paste`, `Save Default`, `Preset < >`, `+ ADV`).

### 4.4 Card Panels, dB Meters & Telemetry
- Pannelli card con bordi arrotondati.
- Meter IN/OUT con tick dB (`0, -6, -12, -24, -48`).
- GR meter con valore reale (`GR -3.2 dB`).
- Correggere layout `greg_gate` e `greg_dbx_160` con `gui_layout.json` e `build_custom_layout`.

---

### 4.5 Micro-finiture Hardware (Dettagli Gradevoli — Zero Costo Runtime)
Tutte le micro-finiture devono essere centralizzate in `gui_tokens.rs` + componenti condivisi `PanelChrome`, `RotaryKnob`, `PillButton`, `DropdownSelect`; i 20 plugin **chiamano solo** `build_custom_layout(spec)` col proprio `gui_layout.json` (nessuna replica a mano).

| Dettaglio | Specifica Tecnica | Colore / Valore |
|-----------|-------------------|-----------------|
| Viti angoli pannello | 4 px, croce, 4 angoli card | `#3A3D42` |
| Smusso interno catch-light | 1 px bordo interno card/knob | `rgba(255,255,255,0.06)` |
| Texture pannello | rumore 1% opacity, 1 texture GPU riutilizzata | overlay `rgba(0,0,0,0.01)` |
| Knurling manopole | 12 righe radiali sottili incise | `rgba(0,0,0,0.30)` su bakelite |
| Riflesso ghiera | arco 10° a ore 10, 1 px | `#FFFFFF1A` |
| Tacca ore 12 allungata | +2 px rispetto ai tick standard | Ambra `#E5A93B` (solo parametri bipolari) |
| Pointer manopola | cuneo nitido, base 2 px | `#FFFFFFAA` |
| LED pill | dot 3 px + glow radiale 4 px | Verde `#00D94A` / Rosso `#FF3B3B` / Ambra `#E5A93B` |
| Serigrafia parametro | label + unità, `IBM Plex Mono` 10 pt | label `#E0E0E0`, valore ambra |
| Footer branding | "GREG AUDIO" + seriale, 6 pt, basso dx | `#555555` |

### 4.6 Estetica "Hybrid Bench" (Analogico + Digitale — Forma Gradevole)
**Telaio analogico + superfici digitali pulite.** Regole ferree per coerenza di famiglia.

1. **Pannello / Telaio:** alluminio spazzolato `#1A1D23`, texture sottile, bordi arrotondati 8 px, viti agli angoli (4 px `#3A3D42`) — solo percettive, zero asset esterni.
2. **Superfici digitali (display/readout):** OLED dark `#0D0F14`, font mono tech (`IBM Plex Mono`) per i readout numerici, accento ambra `#E5A93B`.
3. **Manopole:** bakelite nero opaco `#141414` + anello metallico spazzolato `#2A2D32`, tacca ore 12 ambra `#E5A93B`, pointer nitido, LED sotto-manopola per stato attivo/automazione.
4. **Interruttori:** levetta metallica discreta ON/OFF per i toggle hardware, `PillButton` LED con glow per top-bar e modalità.
5. **Fader:** guida scanalata alluminio `#2A2D32`, impugnatura gommata nera `#141414`, cursore ambra.
6. **Meter:** VU analogico (anello + ago) sovrapposto a digitale (tick dB `0/-6/-12/-24/-48`, clip LED rosso, GR reale `GR -X.Y dB`).
7. **Top Bar universale:** `A/B` · `Copy` · `Paste` · `Save Default` · `Preset < >` · `+ ADV` · metering numerico (LUFS / True-Peak / GR).
8. **Zero gradienti, neon o glassmorphism pesante. Zero asset esterni a runtime** (tutto Vizia 2D / FemtoVG vettoriale).
9. **Coerenza:** colori, raggi, spessori e font definiti una sola volta in `gui_tokens.rs`; componenti `PanelChrome`, `RotaryKnob`, `PillButton`, `DropdownSelect`, `OledReadout`, `VuMeter` condivisi da tutta la famiglia.
10. **Escluso di proposito** (costo/beneficio non giustificato): fisica meccanica vera (rotazione viti), texture animate, ingranaggi o animazioni cinematiche.
