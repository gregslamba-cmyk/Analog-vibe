# Workflow Operativo, Lingua & Sicurezza Execution

## Lingua & Proprietà Intellettuale
- **Lingua Italiana Obbligatoria:** Rispondi sempre ed esclusivamente in italiano in ogni messaggio, ragionamento, riepilogo e aggiornamento di `STATE.md` / `doit.txt`. Mantieni in inglese solo gli identificatori del codice Rust, i comandi da terminale e i percorsi file.
- **Proprietà & Licenza:** Ogni file è di proprietà di **Alberto Gregorio Ferraris** (`Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.`) sotto Dual Licensing (**GNU GPLv3 or later** + Licenza Commerciale Proprietaria). Zero marchi registrati nei metadati o nei parametri (solo sigle modelli).

## Esecuzione Rapida & Directory Canonica
- Lavora sempre in `$HOME/Documenti/analog-vibes`.
- Compila e testa in modo chirurgico per singolo crate con `--offline -j 3` (evita `--workspace` completo per velocità e spazio disco).
- Dividi moduli complessi in file piccoli e coesi (`< 250` righe per file).

## Protocollo Autonomo Test-and-Correct (Max 5 Iterazioni)
Quando validi o ripari un plugin (`plugins/*`), esegui autonomamente il ciclo **Build -> `verify-plugin-cli` -> Root-Cause Fix** fino a **`EXIT=0`**:
1. **Massimo 5 iterazioni:** se dopo 5 cicli completi `verify-plugin-cli` non esce con `EXIT=0`, fermati e riporta i log esatti.
2. **Diagnosi prima del codice:** leggi sempre il messaggio diagnostico esatto del giudice fallito e risali alla causa fisica/matematica nel sorgente.
3. **Zero trucchi / zero bypass:** severamente vietato passare i test forzando `Ratio = 1:1`, bypass di default, filtri artificiali o modificando `tools/` e i binari sigillati (`chmod 555`) in `$HOME/.local/bin/`.
4. **Chiusura pulita:** solo dopo `EXIT=0`, esegui `cargo clippy --offline -j 3 -p <plugin_crate> --all-targets -- -D warnings`, aggiorna `STATE.md`, fai `git commit` e `git push origin main` (+ `git subtree push` per `core-dsp`, `crates/greg_gui_core`, `tools/clap-validator-host` e `suites/digital-vibes` se modificati).
