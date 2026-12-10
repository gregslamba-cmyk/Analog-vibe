# Indice Normativo & Smistatore Operativo (Analog-Vibe / Digital-Vibe)

## 1. Regole Universali Obbligatorie
- **Lingua & Proprietà:** Rispondi sempre in **italiano** (identificatori Rust, comandi e path in inglese). Copyright: **Alberto Gregorio Ferraris** (Dual License GPLv3+ / Commerciale). **Zero marchi registrati** nei metadati, parametri o UI.
- **Sicurezza & Build (`-j 3`):** `#![forbid(unsafe_code)]`, zero `.unwrap()`/`.expect()` nel percorso audio, zero allocazioni heap in `process()`, moduli `< 250` righe. Compila/testa per singolo crate con `--offline -j 3`.
- **Zero Bypass:** Severamente vietato superare i test forzando `Ratio = 1:1`, bypass di default o modificando `tools/` e binari sigillati (`chmod 555`) in `$HOME/.local/bin/`.

## 2. Mappa Documenti Reali del Progetto (Consulta Solo Ciò Che Serve)

| Ambito | File Canonici da Leggere |
| :--- | :--- |
| **Norme & Agenti** | `vcinst.md` (guida primaria), `AGENTS.md`, `ARCHITECTURE.md`, `ROADMAP.md` |
| **Coda & Stato** | `doit.txt`, `TODO.md`, `STATE.md`, `CHANGELOG.md`, `docs/DONE_ARCHIVE.md` |
| **GUI & Controlli** | `GUI_SPEC.md`, `GUI_DESIGN_SYSTEM.md`, `docs/REFERENCE_GUI.md`, `docs/DUAL_KNOB_SPEC.md`, `docs/PARAM_MAIN_ADVANCED_SPEC.md` |
| **Catalogo & Schede** | `docs/PLUGIN_CATALOG.md`, `docs/plugins/<plugin>.md` / `.txt`, `docs/modules/<modulo>.txt` |
| **DSP, Fisica & Test** | `docs/MonoEngine_Specifications.md`, `docs/CORE_DSP_AUDIT.md`, `docs/specs/outboard_hardware_research.md`, `docs/specs/Guida_Componenti_Audio_Fisica_Acustica.pdf`, `docs/testing/clap_signal_host.txt` |

## 3. Smistamento Regole On-Demand (`.clinerules/10..48` — caricate via `paths:`)
- **DSP & Motore Audio:** `.clinerules/10-dsp-audio.md`
- **GUI, Asset Studio & Layout JSON:** `.clinerules/20-gui-layout.md`
- **Quality Gate (`verify-plugin-cli`) & Failure Rules:** `.clinerules/30-quality-gates.md`, `.clinerules/40-test-scripts-and-failure-rules.md`
- **Famiglie Plugin:** Compressori (`41`), EQ (`42`), Matrici M/S (`43`), Console/Patchbay (`44`), Reverberi/Spaziali (`45`), Enhancer/Compander (`46`), Saturatori/Preamp (`47`), Gain/Utility (`48`).

## 4. Ciclo di Chiusura Task (Max 5 Iterazioni)
1. `cargo test --offline -j 3 -p <crate>` -> PASS;
2. `cargo clippy --offline -j 3 -p <crate> --all-targets -- -D warnings` -> 0 warning;
3. Se plugin: `verify-plugin-cli` -> `EXIT=0`, copia `.so` in `~/.clap/Analog-vibe/`;
4. Aggiorna `doit.txt` e `STATE.md`, poi `git commit` e `git push origin main` (+ `git subtree push` se toccati subtree).
