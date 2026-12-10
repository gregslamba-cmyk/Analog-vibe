---
paths:
  - "plugins/**"
  - "tools/**"
---
# Gate Obbligatorio a 4 Giudici (`verify-plugin-cli`)

- Prima di chiudere qualsiasi task su un plugin, compila `cargo build --release --offline -j 3 -p <plugin_crate>` ed esegui:
  `"$HOME/.local/bin/verify-plugin-cli" <plugin_id> target/release/lib<plugin_crate>.so`
- I 4 giudici devono uscire tutti con **`EXIT=0`** prima del deploy in `$HOME/.clap/Analog-vibe/`:
  1. `plugin-tester <so> --report` (misure DSP reali, Unity Gain `0 VU`, Punch/EQ/Gain/Saturation, psicoacustica)
  2. `gui-tester <plugin_id>` (scienza del colore OKLCH, 60-30-10, Squint check, Legge di Miller, clearance `>= 14 px`, HiDPI)
  3. `clap-validator validate <so>` (conformità protocollo CLAP)
  4. `pluginval --strictness-level 8 --validate <so>` (stress test DAW host)
- Nella risposta finale riporta sempre i risultati numerici dei 4 giudici, il percorso del report HTML e quello dello screenshot PNG.
