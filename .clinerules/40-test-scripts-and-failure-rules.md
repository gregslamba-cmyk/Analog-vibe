---
paths:
  - "plugins/**"
  - "core-dsp/**"
  - "crates/**"
  - "suites/**"
---
# Script Obbligatori di Collaudo & Regole Generali Fallimento

## Script Canonici (Zero File Temporanei)
- Vietato creare cartelle o file esterni di test (`engines_test/`, `/tmp/*.rs`). Esegui esclusivamente:
  1. `cargo test --offline -j 3 -p <engine_crate>` *(se esiste crate engine)*
  2. `cargo build --release --offline -j 3 -p <plugin_crate>`
  3. `"$HOME/.local/bin/verify-plugin-cli" <plugin_id> target/release/lib<plugin_crate>.so`
  4. `cargo clippy --offline -j 3 -p <plugin_crate> --all-targets -- -D warnings` *(solo dopo `EXIT=0`)*

## Regole di Fallimento Trasversali (GUI, CLAP, DAW Host)
- **Se fallisce `gui-tester`:** leggi il log esatto e ispeziona `target/gui_preview_<plugin_id>.png` / report HTML. Correggi il `LayoutBlueprint` (`BasePanel >= 95%`, aspect ratio PNG `±10%`, clearance `>= 14 px`, OKLCH 60-30-10, `MAIN` solo hardware reale).
- **Se falliscono `clap-validator` o `pluginval`:** verifica sanitizzazione `NaN`/`Inf` -> `0.0`, silenzio `0.0 -> 0.0`, `reset()` deterministico, zero allocazioni heap in `process()` e latenza dichiarata coerente.
