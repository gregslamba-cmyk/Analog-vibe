:::artifact{identifier="param-classification-ma-adv" type="text/markdown" title="Classificazione Parametri MAIN vs ADVANCED"}
````
# Classificazione Parametri: MAIN vs ADVANCED

**Root:** `/home/greg/Documenti/analog vibes`  
**Proprietario:** Alberto Gregorio Ferraris

## Stile GUI

- Hardware moderno piatto 2D (niente 3D finto).
- Controlli bipolari con tacca a ore 12.
- EQ a colonne verticali per multi‑band (greg_surgical_eq, greg_console_eq, greg_multiband_comp).
- Palette e widget definiti in `GUI_SPEC.md` e `crates/greg_gui_core/src/gui_tokens.rs`.

## Regole di divisione

- **MAIN**: controlli essenziali per il fonaco (input gain, output gain, threshold, ratio, attack, release, makeup, drive, mix se rilevante). Dimensioni Large `64px` / Medium `48px`.
- **ADVANCED**: tarature interne, drift, crosstalk, oversampling, Channel Setup, sidechain filtri (SC Source, SC Listen, SC HPF/LPF/Bell), Channel Mode. Dimensioni Small `32px` o dropdown.
- **Parametri host obbligatori** (tutti i processori dinamici): `SC Source`, `SC Listen`, `SC HPF/LPF/Bell`, `Channel Mode`, `Mix`, `Channel Setup` (Auto + Mono..7.1).

## Dettaglio per plugin

La divisione completa per ogni plugin (nome, ID, preset e check di originalità) è in:
- `docs/PARAM_MAIN_ADVANCED_SPEC.md`
- `docs/main_advanced_mapping.md`

Stato qualità: ✅ tutti i plugin PRONTO per implementazione.
````
:::