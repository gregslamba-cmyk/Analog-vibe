# GUI DESIGN SYSTEM — Greg Audio Ecosystem (v2.0 — Photorealistic PNG & Washi Ink)
**Proprietà:** Alberto Gregorio Ferraris — Licenza Dual GPLv3+ / Commerciale.
**Principio Fondamentale:** Zero disegno vettoriale finto per pannelli, manopole hardware o quadranti VU. Tutti gli elementi visivi principali sono **asset PNG fotorealistici o disegnati a china scontornati (`RGBA`)** incorporati nel binario tramite `include_bytes!` e renderizzati in `femtovg` (`crates/greg_gui_core/src/texture_skin.rs`).

---

## 1. REGOLA TECNICA `femtovg` (`Paint::image`)
- In `femtovg`, `Paint::image(id, x, y, w, h, angle, alpha)` usa **sempre l'angolo in alto a sinistra `(cx - w * 0.5, cy - h * 0.5)`** come origine del rettangolo immagine (mai il centro `(cx, cy)`).
- I contenitori Vizia (`VStack` / `HStack`) sovrapposti a `PanelBg` devono avere sfondo **trasparente** (`background_color(Color::transparent())`), altrimenti coprono il pannello PNG sottostante.
- Le texture vengono decodificate **una sola volta** per contesto (`OnceLock`) e mai per-frame.

---

## 2. CATALOGO ASSET PNG UFFICIALI (`assets/`)

### 2.1 Suite `Analog-Vibe` (`assets/hardware_skins/` & `assets/greg_fet_comp/`)

| Asset PNG | Risoluzione / Formato | Uso & Mappatura Hardware |
|---|---|---|
| `panel_graphite_rack.png` | `820x360` RGB | Pannello rack grafite spazzolata (`greg_fet_comp` 1176) |
| `panel_analog_rack.png` | `820x360` RGB | Pannello rack nero/noce (`greg_vca_bus_comp` 2500, `greg-bus-comp`, `greg_vca_comp_160/165`) |
| `panel_2a_cream.png` | `820x360` RGB | Pannello crema/alluminio anodizzato (`greg-a2a`, `greg-plugtec`) |
| `panel_1073_blue.png` | `820x360` RGB | Pannello blu-grigio console (`greg-73-strip`) |
| `panel_500_vertical_blue.png` | Verticale RGB | Pannello verticale Serie 500 (`greg-73-gain`, `greg-73-eq`, `greg-73-comp`, `greg_pre_610`) |
| `knob_bakelite_skirted.png` | `256x256` RGBA | Manopola bakelite/alluminio con indice bianco Ore 12 (`greg_fet_comp`, `greg-a2a`, `greg-child`, `greg-plugtec`) |
| `knob_gunmetal_fluted.png` | `256x256` RGBA | Manopola tornita nero/argento (`greg_vca_bus_comp` 2500, `greg-bus-comp`, `greg_vca_comp_160/165`) |
| `knob_1073_blue_cap.png` / `red_cap` / `yellow_cap` | `256x256` RGBA | Manopole console 1073 (`greg-73-*`) |
| `knob_550_concentric_blue.png` | `256x256` RGBA | Manopola concentrica bianco avorio / blu cobalto (EQ Serie 500) |
| `vu_meter_cream.png` | `256x160` RGBA | Quadrante VU meter retroilluminato crema/ambra `-20..+3 dB` (ago animato in `femtovg` dalla telemetria) |
| `bank_vertical_switches.png` | Verticale RGBA | Bancate pulsanti `4:1..ALL` e `GR..OFF` (`greg_fet_comp`) |
| `jewel_lamp_amber.png` | `64x64` RGBA | Spia pilota gioiello ambra/rossa |

### 2.2 Suite `Digital-Vibe` — Estetica Giapponese *Wa / Wabi-Sabi* (`assets/wa_skin/`)
- **Sfondi Carta:** `panel_sumi_dark.png` (carta carbone *Sumi-e* con bordo oro *Kintsugi*, default riposante) e `panel_washi_light.png` (carta avorio *Washi* con fibre di gelso e venatura oro *Kintsugi*), commutabili dal simbolo **Yin-Yang (`☯`)** nel footer.
- **Controlli a Tratto d'Inchiostro (`1–1.5 px`) & Accento Rosso Mattone (`#C8523B` / `#B8432E`):**
  - `knob_wa_ink.png` / `knob_wa_active_red.png` (oppure rendering vettoriale `ZenMinimalRing` coordinato): cerchio vuoto sottile + pallino pieno Rosso Mattone.
  - `fader_wa_ink.png`: linea guida `1 px` con tacca orizzontale `0 dB` + cursore a cerchio vuoto.
  - `toggle_wa_ink.png`: cerchio vuoto (`OFF`) / cerchio pieno Rosso Mattone (`ON`).
  - `peak_wa_ink.png` & `vu_wa_ink.png`: **delimitati esclusivamente dai due angoli contrapposti (`⌜` e `⌟`)** tracciati a filo d'inchiostro senza cornice chiusa.

---

## 3. REGOLE OBBLIGATORIE LAYOUT & TELEMETRIA
1. **TopBar Sottile (`36 px`):** Nome plugin inciso a sinistra, controlli `A/B`, `Copy`, `Paste`, `Save Def`, `< Presets >` e `+ ADV` a destra.
2. **Niente Barra `OUT` Duplicata:** Nei plugin che espongono un VU Meter hardware (`vu_meter_cream.png`), la barra laterale `OUT` viene nascosta automaticamente.
3. **Readout Formattati Puliti:** Massimo 2 decimali (`0.10 ms`, `-6.2 dB`, `4:1`), mai float grezzi (`0.099999994 ms`).
4. **Full-Panel `+ ADV` Overlay:** Cliccando `+ ADV`, il pannello avanzato copre tutta l'area `MAIN` fino al footer mantenendo fissa la dimensione della finestra DAW.
5. **Footer Fisso:** Valori numerici live + barra correlazione di fase `-1.0 .. 0.0 .. +1.0` + simbolo `☯` (solo `Digital-Vibe`).
6. **Zero Marchi Registrati & Real-Time Safety:** `#![forbid(unsafe_code)]`, zero `.unwrap()`/`.expect()`, `GUI-ANTICRASH-SHIELD`, zero alloc/lock in `process()`.

## 4. ELEMENTI DINAMICI A 60 FPS (VETTORIALE `femtovg` SOPRA PNG)
- **Lancette VU Meter (`TexturedVuMeter` / `AnalogVuMeter`):** disegnate in `femtovg` sopra il quadrante PNG (`vu_meter_cream.png`, `vu_round_670.png`, `vu_oval_wide.png`) con ombra morbida sfalsata di `2 px` sul quadrante, perno metallico centrale e balistica fluida a 60 FPS.
- **Linee Analizzatori di Spettro & Curve EQ:** sempre vettoriali `femtovg` ad alta precisione con scala `20 Hz .. 20 kHz` / `-60 .. 0 dB` e hover readout (`Hz`, Nota musicale, `dB`):
  - *Analog-Vibe / Mastering-Vibe:* curve nitide `1.5 px` con riempimento traslucido (`INPUT` Ciano `#3BC7E5`, `OUTPUT` Ambra `#E5A93B`).
  - *Digital-Vibe (Wa / Wabi-Sabi):* tratto a filo di china (`1.2 px`) senza riempimenti pesanti, curva attiva in Rosso Mattone (`#C8523B` / `#B8432E`) e nodi a cerchio vuoto.

## 5. METER & SPETTROMETRO *WA / WABI-SABI* A CHINA (`Digital-Vibe`)
- **Meter *Wa* (`meter_wa_ink.png` / `ZenMinimalPeakMeter`):** delimitato esclusivamente dai **due angoli contrapposti (`⌜` superiore sinistro e `⌟` inferiore destro)** tracciati a filo di china, con **tacche di scala a trattini di china** (`0, -6, -12, -24, -48 dB`) senza alcuna cornice chiusa.
- **Analizzatore di Spettro *Wa* (`spectrum_wa_axes.png`):** delimitato esclusivamente da **due linee a china a squadra** (**asse orizzontale in basso** `20 Hz..20 kHz` + **asse verticale a destra** `0..-60 dB` con tacche minimali), su cui `femtovg` traccia le curve a filo di china e i nodi EQ in Rosso Mattone (`#C8523B` / `#B8432E`).

## 6. TIPOGRAFIA *WA / WABI-SABI* (SIL OFL — EMBEDDED VIA `include_bytes!`)
- **Titoli & Etichette *Wa* (`Shippori Mincho` / `Zen Old Mincho`, licenza SIL OFL):** carattere serif giapponese sobrio dal tratto calligrafico tradizionale, leggibile anche a `11–13 px` sopra carta *Washi* e *Sumi-e*.
- **Valori Numerici (`JetBrains Mono` / `IBM Plex Mono`, licenza SIL OFL):** cifre tabulari fisse per `Hz`, `dB`, `ms` e `LUFS` (zero tremolio orizzontale durante l'automazione o il drag delle manopole).

---

## 7. MAPPA CODICE ESATTA (SINGLE SOURCE OF TRUTH — NON CERCARE ALTROVE)
1. **Asset & JSON Embeddati (`crates/greg_gui_core/src/embedded_assets.rs`, generato da `build.rs`):**
   - `embedded_assets::get_asset_bytes(name: &str) -> Option<&'static [u8]>` (risolve tutti gli 891 PNG di `assets/`).
   - `embedded_assets::get_embedded_layout_json(id_or_title: &str) -> Option<&'static str>` (risolve tutti i `plugins/*/gui_layout.json`).
2. **Renderer PNG Unico (`crates/greg_gui_core/src/json_skin_renderer.rs`):**
   - Usa `embedded_assets::get_asset_bytes()` + `femtovg` (`Paint::image` con origine angolo alto-sinistra e cache `OnceLock`) per disegnare `panel_asset` e ogni `GuiElementPlacement` alle coordinate `(x, y, width, height)` collegato a `ParamAccess` / `GuiTelemetry`.
   - **NON** usare le 10 vecchie costanti hardcodate di `texture_skin.rs` (`PANEL_PNG`, `KNOB_INPUT_PNG`, ecc.).
3. **Punto di Ingresso Unico (`crates/greg_gui_core/src/lib.rs` → `create_greg_editor_full_inner`):**
   - Quando `custom_layout` è `Some(spec)` (caricato automaticamente da `get_embedded_layout_json(title)`), chiama **esclusivamente** `json_skin_renderer::build_json_skin_view(...)` al posto del vecchio builder procedurale `main_fn(cx)`.

---

## 8. DIREZIONE ARTISTICA: TONI PASTELLO VINTAGE & SEGNI D'USURA (`Analog-Vibe`)
- **Controllo Brillantezza & Pastello:** Vietati colori neon o troppo accesi. Su `Analog-Vibe` cappucci, serigrafie e pannelli usano **toni pastello smaltati / opacizzati** (croma OKLCH `<= 0.14`, niente bianco puro `#FFFFFF`, preferire avorio caldo `#EAE3D2` / `#DDD5C3`). Se un asset PNG è troppo brillante, attenuare saturazione e luminanza tramite `greg-asset-studio` prima dell'approvazione.
- **Patina Hardware Vissuto (`json_skin_renderer.rs`):** Sui soli plugin `Analog-Vibe` (escluso `Digital-Vibe`), disegnare in `femtovg` sopra il pannello e **sotto** i controlli un layer deterministico discreto (opacità `3%–7%`) con:
  1. Vignettatura calda perimetrale e ombreggiatura attorno alle orecchie rack;
  2. Micro-graffi sottili direzionali sull'alluminio/vernice spazzolata;
  3. Leggera patina d'uso circolare intorno alle manopole principali (`Input`, `Output`, `Threshold`) e alle viti rack.

---

## 9. PRIMITIVE GEOMETRICHE UNIFICATE (`crates/greg_gui_core/src/ui_geometry.rs`)
Tutte le forme geometriche del core GUI usano un unico modulo matematico puro (`ui_geometry.rs`, zero dipendenze esterne, zero allocazioni per frame):
1. **`ArcPivot` (Triangolo d'Arco):** Dati gli estremi dell'arco $(x_1, y_1)$, $(x_2, y_2)$ e il colmo $y_{\text{top}}$ di un quadrante VU, ricava il fulcro nel vertice del triangolo isoscele $(x_0, y_0)$, il raggio $R = (c^2 + d^2) / (2d)$ e gli angoli $\theta_{\min}..\theta_{\max}$ della lancetta.
2. **`PolarDial` (Coordinate Polari & Tacche):** Mappa `0.0..1.0` sull'escursione angolare (`-135° .. +135°`) e restituisce coordinate $(x, y)$ esatte su circonferenza per pallini *Wa*, indicatori e scale graduate.
3. **`ConcentricRings` (Anelli Concentrici / `DualKnob`):** Calcola raggi interno/esterno e corone circolari di hit-test (`dist <= r_int` vs `r_int < dist <= r_ext`) per manopole coassiali (`550`, `1073`, `Pultec`).
4. **`CornerBrackets` (Angoli Contrapposti `⌜` / `⌟` & Assi *Wa*):** Calcola segmenti degli angoli contrapposti `⌜`/`⌟`, assi a squadra (`L`) e tacche logaritmiche (`20 Hz..20 kHz`) / dB (`0..-60 dB`) per `Digital-Vibe`.
5. **`SlotGrid` (Allineamento & Clearance):** Distribuisce controlli su assi o griglie garantendo simmetria e distanza minima `>= 14 px`.
