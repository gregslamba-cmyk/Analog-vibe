---
paths:
  - "core-dsp/**"
  - "plugin-support/**"
  - "plugins/**"
  - "suites/**"
---
# Regole DSP Real-Time & Calibrazione Fisica

- **Sicurezza Real-Time:** Elaborazione interna rigorosamente in `f64`, `#![forbid(unsafe_code)]`, zero `.unwrap()`, `.expect()` o indicizzazione `[]` non protetta in `process()`, zero allocazioni heap/mutex/I/O sul thread audio, sanitizzazione `NaN`/`Inf` -> `0.0`.
- **Silenzio & Riferimento Livelli:** `0.0 in -> 0.0 out` (residuo `< 1e-12`, ripple/rumore termico `0.0` di default). Calibrazione reale **`0 VU = -18.0 dBFS`** (`0.12589254` lineare) con guadagno unitario a parametri neutri (`±0.4 dB`), senza `HEADROOM_PAD` artificiali non compensati.
- **Multi-Canale (`1..=8ch`) & Crosstalk:** Supporto dinamico da Mono a 7.1 Surround (`Vec` allocato in `initialize()`/`reset()`, mai array fissi a 2 canali). Crosstalk solo tra canali fisicamente adiacenti della stessa `TrackSpec` (`LFE` indice 3 sempre isolato).
- **Anti-Cheat Matematico:** Mai allentare le soglie dei `#[test]` o gonfiare i segnali di prova (`<= 1.0` lineare = `0 dBFS`); in caso di mismatch, ricalibra i coefficienti fisici dello stadio DSP.
- **Modulo Unico Equipollenze (`core_dsp::level_units`):** Usa sempre `core_dsp::level_units` (`ZERO_VU_DBFS = -18.0`, `ZERO_VU_DBU = +4.0`, `ZERO_DBFS_DBU = +22.0`, `CREST_FACTOR_PROGRAM_DB = 13.5`, `FET_1176_NOMINAL_THRESHOLD_DBFS = -4.0`, `dbfs_to_linear`, `vu_to_dbfs`, `dbu_to_dbfs`) invece di ridefinire costanti sparse.
- **Motore Universale Conversioni Suono (`core_dsp::level_units`):** Usa sempre `LevelScale::convert(val, from, to)` e le funzioni continue (`pa_to_dbspl`, `phon_to_sone`, `hz_to_mel`, `hz_to_bark`, `hz_to_erb_rate`, `vrms_to_dbm_load`, `FET_1176_NOMINAL_THRESHOLD_DBFS = -4.0`) al posto di costanti o tabelle hardcodate.

- **Motore Universale Conversioni Suono (`core_dsp::level_units`):** Usa sempre `LevelScale::convert(val, from, to)` e le funzioni continue (`pa_to_dbspl`, `phon_to_sone`, `hz_to_mel`, `hz_to_bark`, `hz_to_erb_rate`, `vrms_to_dbm_load`, `FET_1176_NOMINAL_THRESHOLD_DBFS = -4.0`) al posto di costanti o tabelle hardcodate.
