---
paths:
  - "crates/greg_gui_core/**"
  - "crates/greg-ui-layout/**"
  - "plugins/**/src/editor*"
  - "plugins/**/src/gui*"
---
# Regole GUI 2D Vizia & Layout Hardware

- **Unica Fonte di Verità (`LayoutBlueprint`):** Usa sempre `LayoutBlueprint` (`crates/greg-ui-layout`) verificato da `DesignCritiqueAuditor` / `gui-tester`: copertura `BasePanel >= 95%`, deformazione aspect ratio PNG `<= 10%`, zero collisioni testo/manopole, ago VU 100% interno al quadrante, clearance `>= 14 px`, contrasto OKLCH 60-30-10 e controlli primari `>= 64 px`.
- **Hardware Reale vs `+ ADV` (`MAIN-STRICT-HARDWARE-ONLY`):** Il pannello `MAIN` ospita esclusivamente i controlli fisici dell'unità hardware originale; parametri moderni (`Oversampling`, `Mix`, `Sidechain HPF/LPF`, `External SC`, `M/S`, `Link`, `Drift`, `Iron`, `Auto Make-Up`) vanno sempre nel pannello overlay `+ ADV`.
- **Toolbar & Footer:** Barra superiore sottile (`34..38 px`) con `A/B`, `Copy`, `Paste`, `Save`, `< Preset >`, `+ ADV`; footer (`28 px`) con letture numeriche in tempo reale e barra correlazione fase `-1.0 .. 0.0 .. +1.0` (simbolo `☯` solo sui plugin `Digital-Vibe`).
- **Anti-Crash GUI:** Proteggi sempre i callback UI/FFI con `std::panic::catch_unwind`, verifica `bounds.w > 1.0 && bounds.h > 1.0` prima di disegnare e non usare `.unwrap()` / `.expect()`.
