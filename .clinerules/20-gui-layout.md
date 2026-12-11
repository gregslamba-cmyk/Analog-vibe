---
paths:
  - "crates/greg_gui_core/**"
  - "crates/greg-ui-layout/**"
  - "crates/greg-asset-studio/**"
  - "assets/hardware_skins/**"
  - "plugins/**/src/editor*"
  - "plugins/**/src/gui*"
  - "plugins/**/gui_layout.json"
  - "suites/**/gui_layout.json"
---
# Regole GUI 2D Vizia & Layout Hardware

- **Unica Fonte di Verità (`LayoutBlueprint`):** Usa sempre `LayoutBlueprint` (`crates/greg-ui-layout`) verificato da `DesignCritiqueAuditor` / `gui-tester`: copertura `BasePanel >= 95%`, deformazione aspect ratio PNG `<= 10%`, zero collisioni testo/manopole, ago VU 100% interno al quadrante, clearance `>= 14 px`, contrasto OKLCH 60-30-10 e controlli primari `>= 64 px`.
- **Hardware Reale vs `+ ADV` (`MAIN-STRICT-HARDWARE-ONLY`):** Il pannello `MAIN` ospita esclusivamente i controlli fisici dell'unità hardware originale; parametri moderni (`Oversampling`, `Mix`, `Sidechain HPF/LPF`, `External SC`, `M/S`, `Link`, `Drift`, `Iron`, `Auto Make-Up`) vanno sempre nel pannello overlay `+ ADV`.
- **Toolbar & Footer:** Barra superiore sottile (`34..38 px`) con `A/B`, `Copy`, `Paste`, `Save`, `< Preset >`, `+ ADV`; footer (`28 px`) con letture numeriche in tempo reale e barra correlazione fase `-1.0 .. 0.0 .. +1.0` (simbolo `☯` solo sui plugin `Digital-Vibe`).
- **Anti-Crash GUI:** Proteggi sempre i callback UI/FFI con `std::panic::catch_unwind`, verifica `bounds.w > 1.0 && bounds.h > 1.0` prima di disegnare e non usare `.unwrap()` / `.expect()`.
- **Asset Studio & Skin Cataloger (SKIN-STUDIO-INTEGRATION-01):**
  - **Smart Background Removal**: Pure Rust flood-fill guided by gradient magnitudes, preserving 100% white reflections, 12 o'clock ticks, and VU meter quadrants.
  - **HSL Selective Color Editor**: Tolerance, Hue Shift (±180°), Saturation, Lightness, Contrast sliders with micro-granularity and shadow preservation.
  - **Quick Actions**: Ripristina Originale, Ruota 90°, Cerchio 256x256, Trim Bordi, Esporta Variante Colore.
  - **Canonical Catalogation**: Assets organized in `assets/hardware_skins/{panels,knobs,buttons,meters,switches,faders,reels}/` with `manifest.json` containing `type`, `style`, `width`, `height`, `mode` per asset.
  - **Integrity Verification**: `knob` must be square `RGBA`, `meter` must be horizontal (`width > height`).

- **Obbligo Lettura `GUI_DESIGN_SYSTEM.md`:** Prima di modificare qualsiasi file GUI, leggi **sempre** sia `GUI_SPEC.md` sia `GUI_DESIGN_SYSTEM.md` (in particolare la Sezione 7 — Mappa Codice Esatta). Usa **esclusivamente** `embedded_assets::get_asset_bytes()` + `embedded_assets::get_embedded_layout_json()` dentro `crates/greg_gui_core/src/json_skin_renderer.rs` collegato a `create_greg_editor_full_inner`; vietato usare le 10 vecchie costanti hardcodate di `texture_skin.rs`.
- **Abbinamento Storico Knob & Colori:** Nella scelta degli asset da `assets/hardware_skins/manifest.json`, il `GuiBuilderTeam` deve selezionare pannello, manopole (`knob`), meter e switch **coerenti con la famiglia storica del plugin** definita in `GUI_DESIGN_SYSTEM.md` Sezione 2 e `crates/greg-ui-layout/src/hardware_manifest.rs` (es. bakelite con indice Ore 12 per FET/Opto/Vari-Mu/Pultec; tornite nero/argento per VCA Bus/160/165; cappucci colore 1073 per serie 73; tratto a china *Wa* per `Digital-Vibe`), e il `GuiApproverTeam` deve bocciare qualsiasi mismatch cromatico o stilistico.
- **Direzione Artistica Pastello & Usura (`Analog-Vibe`):** Applica sempre la Sezione 8 di `GUI_DESIGN_SYSTEM.md` (toni pastello smaltati, mai neon, e patina d'usura hardware discreta `3%–7%` sui soli plugin `Analog-Vibe`).
