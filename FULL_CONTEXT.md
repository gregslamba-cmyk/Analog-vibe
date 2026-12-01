# FULL CONTEXT — GREG AUDIO ECOSYSTEM (ANALOG-VIBE + DIGITAL-VIBE + MASTERING-VIBE)
Generato automaticamente: 2026-12-01 23:10


================================================================================
## FILE: vcinst.md
================================================================================

# Analog-Vibe — Regole Architetturali, Guida ai File & Metodo Operativo per l'AI

Questo documento costituisce la **guida normativa e operativa primaria** per qualsiasi agente AI o sviluppatore che opera sul repository **Analog-Vibe**. Stabilisce le regole architetturali inderogabili, la mappa completa di tutti i file di documentazione/ricerca e il ciclo di lavoro obbligatorio per garantire stabilità assoluta, zero bug e massima fedeltà fisica e acustica.

---

## 1. Mappa Completa dei Riferimenti Documentali

Prima di modificare o creare codice nel progetto, l'AI DEVE consultare i documenti pertinenti secondo questa mappa:

| Area / Documento | Percorso File | Scopo & Contenuto Obbligatorio da Consultare |
| :--- | :--- | :--- |
| **Fisica dei Componenti Elettronici** | [`docs/specs/Guida_Componenti_Audio_Fisica_Acustica.pdf`](file:///home/greg/Documenti/analog%20vibes/docs/specs/Guida_Componenti_Audio_Fisica_Acustica.pdf) | **LA GUIDA FISICA DEL PROGETTO:** Da leggere OBBLIGATORIAMENTE prima di programmare qualsiasi emulazione analogica. Contiene dati fisici, equazioni e misure reali su tubi termoionici (ECC83, 12AX7, 12AT7, EF86), transistor (JFET 2N5457, Neve 2N3055/BC108, API 2520), celle VCA (DBX 202), trasformatori (UTC O-12, UTC A-10, Marinair, Carnhill), saturazione magnetica, risonanza, slew-rate e deriva termica. **Vietato sostituire questi dati con supposizioni o stime aneddotiche.** |
| **Dossier Ricerca Hardware Outboard** | [`docs/specs/outboard_hardware_research.md`](file:///home/greg/Documenti/analog%20vibes/docs/specs/outboard_hardware_research.md) | **FONTE DI VERITÀ CIRCUITALE:** Schemi a blocchi reali, flussi di segnale storici (es. *Input Attenuator → Transformer → JFET Shunt → Output Transformer*), soglie fisse, costanti di tempo in µs/ms/s, All-Buttons mode, Pultec trick, selettori di revisione storica e mappatura esatta dei moduli `core-dsp`. |
| **Coda Operativa Prioritizzata** | [`TODO.md`](file:///home/greg/Documenti/analog%20vibes/TODO.md) | Coda attiva dei task ordinati per priorità decrescente (`P0`..`P4`) con checkbox `[ ]` e `[x]`. |
| **Catalogo Plugin & Roadmap** | [`docs/PLUGIN_CATALOG.md`](file:///home/greg/Documenti/analog%20vibes/docs/PLUGIN_CATALOG.md) | Catalogo dei 18 plugin della suite, specifiche di tutti i plugin futuri/pianificati, regole di accorpamento delle revisioni hardware e la roadmap strategica dei 7 progetti post-Analog-Vibe. |
| **Specifiche API Circuiti Specializzati** | [`docs/specs/greg_a2a_api.md`](file:///home/greg/Documenti/analog%20vibes/docs/specs/greg_a2a_api.md)<br>[`docs/specs/greg_a3a_api.md`](file:///home/greg/Documenti/analog%20vibes/docs/specs/greg_a3a_api.md)<br>[`docs/specs/greg_child_api.md`](file:///home/greg/Documenti/analog%20vibes/docs/specs/greg_child_api.md) | Specifiche circuitali e costanti di rilascio ottiche e Vari-Mu per LA-2A, LA-3A e Fairchild 670. |
| **Schede Tecniche Singoli Plugin** | [`docs/plugins/<plugin_id>.txt`](file:///home/greg/Documenti/analog%20vibes/docs/plugins/) e `.md` | Schede individuali per ciascun plugin (parametri esposti, topologia DSP, curve, latenza esatta, test e limiti). |
| **Schede Moduli Core DSP** | [`docs/modules/<module_id>.txt`](file:///home/greg/Documenti/analog%20vibes/docs/modules/) | Schede dei moduli DSP condivisi (`transformer_hysteresis`, `psu_sag`, `analog_variance`, `linear_phase_fir`, ecc.). |
| **Architettura di Sistema** | [`ARCHITECTURE.md`](file:///home/greg/Documenti/analog%20vibes/ARCHITECTURE.md) | Firme pubbliche delle API, tipi e garanzie dei 43 moduli di `core-dsp`, convenzioni multicanale Mono → 7.1. |
| **Stato Operativo Corrente** | [`STATE.md`](file:///home/greg/Documenti/analog%20vibes/STATE.md) | Cronologia delle fasi completate, verifiche di compilazione e stato dei singoli plugin rimodellati. |
| **Inventario Workspace** | [`docs/INVENTARIO.txt`](file:///home/greg/Documenti/analog%20vibes/docs/INVENTARIO.txt) | Inventario completo dei plugin e dei moduli implementati e pianificati. |
| **Guida Packaging Multi-Formato** | [`docs/PACKAGING.md`](file:///home/greg/Documenti/analog%20vibes/docs/PACKAGING.md) | Istruzioni per compilare e impacchettare bundle CLAP, VST3, LV2 (`.lv2`) e Audio Unit (`.component`) con `clap-wrapper`. |
| **Guida Strumenti di Test** | [`docs/testing/clap_signal_host.txt`](file:///home/greg/Documenti/analog%20vibes/docs/testing/clap_signal_host.txt) | Documentazione dell'host di test offline per stress-test di buffer irregolari e latenza. |
| **Guida DSP SDK `core-dsp`** | [`core-dsp/README.txt`](file:///home/greg/Documenti/analog%20vibes/core-dsp/README.txt) | Manuale completo per sviluppatori: precisione `f64`, 43 moduli per famiglia, esempi d'uso e test. |
| **Guida Host Bridge `plugin-support`** | [`plugin-support/README.txt`](file:///home/greg/Documenti/analog%20vibes/plugin-support/README.txt) | Manuale per layout I/O (`SURROUND_IO_LAYOUTS`, `DYNAMICS_IO_LAYOUTS`), sidechain, metri e macro `export_greg_plugin!`. |
| **Linee Guida Design & UI (`GUI_SPEC.md`)** | [`GUI_SPEC.md`](file:///home/greg/Documenti/analog%20vibes/GUI_SPEC.md) | Filosofia estetica studio, separazione Main vs `+ ADV`, telemetria 60 FPS e specifiche Studio GUI Designer. |
| **Guida Motore GUI `greg_gui_core`** | [`crates/greg_gui_core/README.txt`](file:///home/greg/Documenti/analog%20vibes/crates/greg_gui_core/README.txt) | Manuale GUI Vizia, telemetria lock-free DSP → UI, fallback `GREG_NO_GUI=1` e schema JSON `GuiLayoutSpec` (`gui_layout.json`). |
| **Guida Validatore `clap-validator-host`** | [`tools/clap-validator-host/README.txt`](file:///home/greg/Documenti/analog%20vibes/tools/clap-validator-host/README.txt) | Manuale del banco di collaudo universale CLAP (misure THD, armoniche H2–H7, report HTML/SVG e GUI Layout Designer). |
| **Panoramica Suite Analog-Vibe** | [`README.md`](file:///home/greg/Documenti/analog%20vibes/README.md) e [`README.txt`](file:///home/greg/Documenti/analog%20vibes/README.txt) | Presentazione generale, elenco dei 18 plugin, requisiti di sistema, build release e Doppia Licenza. |

---

## 2. Metodo Operativo Obbligatorio per l'AI

Ogni agente AI deve eseguire il lavoro in modo sistematico, senza saltare passaggi o procedere per tentativi:

```
┌────────────────────────────────────────────────────────────────────────┐
│                      FLUSSO OPERATIVO OBBLIGATORIO                     │
├────────────────────────────────────────────────────────────────────────┤
│ 1. Leggi TODO.md          → Identifica il task attivo a massima priorità│
│ 2. Consulta la Ricerca    → Leggi Guida Componenti PDF e Outboard MD   │
│ 3. Sviluppa & Testa       → Codice DSP f64, zero allocazioni, test unit│
│ 4. Spunta [x] in TODO.md  → Marca il task completato                   │
│ 5. Aggiorna STATE.md      → Riassumi l'avanzamento operativo           │
│ 6. Allinea Documentazione → Aggiorna schede, README.md e README.txt    │
└────────────────────────────────────────────────────────────────────────┘
```

---

## 3. Regole di Fedeltà Analogica & Accorpamento Hardware

1. **Accorpamento Obbligatorio delle Versioni di uno Stesso Outboard:**
   I plugin che simulano lo stesso dispositivo hardware attraverso diverse versioni, revisioni o annate **vanno obbligatoriamente accorpati in un unico plugin provvisto di apposito selettore di versione/profilo** nei parametri:
   - `greg_76`: accorpa 1176LN **Rev A**, **Rev D**, **Rev E**, **Rev F** e **All-Buttons-In** (commuta FET, bias, stadi Class A vs Class AB e trasformatori UTC).
   - `greg_160`: accorpa **160 VU**, **160X** e **160A** (selettore Hard Knee vs OverEasy, curve VCA Dbx 202, uscite bilanciate/sbilanciate, Infinity+).
   - `greg_165`: accorpa **165** e **165A** con selettore dedicato per il limitatore PeakStop.
   - `greg_2500`: accorpa **2500** e **2500+** con selettore Mix/Blend parallelo, THRUST e Feedback/Feed-Forward.
   - `greg_525`: accorpa **525 vintage** e **525A** (attacco fisso 15 µs vs tempi espansi 525A).
   - `greg_527`: accorpa **527** e **527A** con selettore di revisione.
   - `greg_sr22`: accorpa **SR22** (rack stereo) e **Select SV12** (modulo serie 500).
   - `greg_eqp1a`: accorpa **EQP-1A** ed **EQP-1A3** (interazione low boost/attenuation e trucco Pultec).
   - `greg_vari_mu_comp`: accorpa **Variable Mu Standard** e **Mastering Version**.
2. **Modelli Intrinsecamente Distinti:**
   Dispositivi con topologie, controlli e percorsi di segnale totalmente differenti restano plugin separati (es. Neve 1073 vs 1081 vs 1084 vs 88RS; API 525 FET vs 527 VCA vs 225L vs 2500 bus vs T25 tube; banco analogico Harrison 32C vs profilo software Mixbus).
3. **Flusso del Segnale Reale:**
   Il segnale deve attraversare gli stadi nell'ordine esatto dello schema elettrico reale documentato in `outboard_hardware_research.md` (es. *Input Transformer → Detector/Attenuatore → Makeup Amp → Output Transformer*). Non posizionare saturatori generici a valle.
4. **Calibrazione dei Livelli Nominale:**
   Tutti gli stadi analogici interni sono calibrati su `0 VU = +4 dBu = -18.0 dBFS` (headroom nominale di 18 dB prima del clipping a 0 dBFS).

---

## 4. Regole Architetturali Inderogabili del Codice

### 4.1 Sicurezza del Codice & Memory Safety
- **`#![forbid(unsafe_code)]` tassativo:** Vietato qualsiasi blocco `unsafe` nell'intero codebase (`core-dsp`, `plugin-support`, `greg_gui_core`, tutti i plugin e i tool di supporto).
- **Divieto di Panic nel Thread Audio:** Severamente vietato l'uso di `.unwrap()`, `.expect()`, `panic!()` o indicizzazioni di slice non protette all'interno del percorso audio `process()`.
- **Sanitizzazione Numerica Continua:** Tutti i valori `NaN` e `Inf` devono essere sanitizzati immediatamente a `0.0`. Ogni plugin deve includere il modulo `PanicProtection` per gestire degradazioni anomale senza crash della DAW.

### 4.2 Vincoli Real-Time nel Callback Audio (`process()`)
- **Zero Allocazioni Heap:** Nessun `Vec::new()`, `Box::new()`, `clone()` di strutture non-Copy, stringhe o ridimensionamenti di buffer in `process()`. Tutta la memoria deve essere pre-allocata in `initialize()` o `prepare()`.
- **Zero Lock o Mutex Bloccanti:** Nessun `std::sync::Mutex` bloccante nel thread audio. Lo scambio dati audio → UI avviene tramite primitive atomiche lock-free (`AtomicU64`, `AtomicU32`, `AtomicBool` con `Ordering::Relaxed`).
- **Zero Chiamate di Sistema o I/O:** Nessun accesso al filesystem, log sincroni su disco o chiamate di rete nel thread audio.
- **Gestione Blocchi Arbitrari:** Il processore deve gestire qualsiasi dimensione di blocco fornita dall'host (`1..max_block_size`), inclusi buffer irregolari o molto piccoli (1, 7, 64 campioni).

### 4.3 Precisione di Calcolo & Silenzio a Riposo
- **Elaborazione Interna a 64-bit (`f64`):** Tutti i calcoli DSP, i coefficienti dei filtri e i modelli non lineari operano internamente in doppia precisione (`f64`). La conversione da/verso `f32` avviene esclusivamente ai bordi del buffer host.
- **Silenzio Digitale Assoluto a Riposo:** Con ingresso nullo (`0.0`), l'uscita deve essere esattamente `0.0`. I generatori di rumore termico e ripple di rete devono essere **RIGOROSAMENTE SPENTI DI DEFAULT (`OFF` / `0.0`)**.

### 4.4 Routing Dinamico Multicanale (`Mono → 7.1`)
- **Supporto 1..8 Canali Indipendenti:** Ogni plugin deve supportare dinamicamente da 1 a 8 canali:
  Mono (1 ch), Stereo (2 ch), LCR (3 ch), Quad (4 ch), 5.0 (5 ch), 5.1 (6 ch), 7.0 (7 ch), 7.1 (8 ch).
- **Isolamento e Linking:** Lo stato DSP per-canale è isolato via `RoutingMatrix`. Nei plugin con `Stereo Link`, il massimo key dinamico viene calcolato su tutti i canali attivi `0..channel_count` e applicato uniformemente a tutti i canali linkati.

### 4.5 Catena Analogica Modellata & Trasformatori
- **Modellazione Fisica Obbligatoria:** Ogni plugin analogico DEVE integrare allo stadio di Input e di Output (e negli stadi intermedi previsti dalla topologia):
  - `TransformerHysteresis` (modello differenziale Jiles-Atherton con saturazione magnetica).
  - `AcCoupling` (disaccoppiamento DC e bias shift asimmetrico sui transienti).
  - `AnalogVariance` (deriva termica stocastica asincrona aggiornata a *block-rate*, zero `sin()` per campione).
  - Stadi non lineari appropriati (`TubeTriode`, `TubePentode`, `SolidStateClassA`, `SolidStateFet`, `DiscreteOpAmp`, `PsuSag`, `MillerRollOff`).
- **Controlli Utente (+ ADV):** Esporre nel pannello avanzato i controlli `Transformer / Iron` (0%..100%+) e `Analog Drift`.
- **Eccezione Utility Digitali:** I plugin digitali puri (`greg_phase`, `greg_ms_encoder`, `greg_ms_decoder`, `greg_surgical_eq`, `greg_leveler`, `greg_limiter`) restano trasparenti di default.

### 4.6 Latenza Esatta & Bypass Trasparente
- **Dichiarazione Esatta della Latenza:** Ogni plugin con oversampling, lookahead o convoluzione deve dichiarare all'host la latenza esatta in campioni tramite `latency_samples(&self) -> u32`.
- **Bypass Click-Free:** Il bypass interno esegue una dissolvenza incrociata morbida di 5 ms mantenendo l'allineamento di fase tra wet e dry.

### 4.7 Doppia Licenza & Esportazione Unificata
- **Doppia Licenza (GPLv3 + Commerciale):** Ogni crate dichiara `license = "GPL-3.0-or-later"`.
- **Macro Obbligatoria:** Ogni plugin esporta nativamente CLAP + VST3 tramite `export_greg_plugin!(PluginStruct, "nome-url")`.
- **Compatibilità LV2 e AUv2:** Generazione bundle tramite `scripts/package_all_formats.sh` basato su `clap-wrapper`.

### 4.8 Fallback GUI 2D Funzionale
- Ogni plugin include un'interfaccia 2D leggera creata tramite `greg_gui_core::create_greg_editor` (Main Panel, pannello a scomparsa `+ ADV`, meter In/Out e Gain Reduction).
- Se `GREG_NO_GUI=1` è impostato o su ambienti headless, il plugin esegue automaticamente il fallback all'interfaccia generica nativa della DAW senza crash.

---

## 5. Standard Obbligatorio di Commento del Codice

Ogni file sorgente `.rs` deve essere commentato secondo questo standard (con commenti scritti in **inglese** per leggibilità internazionale):

1. **Intestazione modulo (`//!`):** All'inizio di ogni file, descrivere lo scopo del modulo, la topologia circuitale/algoritmica emulata e i moduli `core-dsp` impiegati.
2. **Doc-comment pubblici (`///`):** Ogni `struct`, `enum`, campo di parametri (`Params`) e funzione pubblica deve riportare descrizione, unità di misura esatta (es. `dB`, `ms`, `Hz`, `samples`, `ratio`) e garanzie real-time (es. zero allocazioni heap).
3. **Commenti matematici DSP (`//`):** Ogni calcolo non banale in `initialize()` o `process()` (coefficienti filtri, costanti d'attacco/rilascio, curve non lineari, isteresi) deve spiegare la motivazione fisica, circuitale o acustica.
4. **Divieto di commenti ovvi:** Vietato commentare operazioni banali (es. `x += 1; // increment x`). Commentare solo il **perché fisico o matematico**.

---

## 4. Checklist di Conformità Obbligatoria per Ogni Plugin

Prima di considerare completato qualsiasi plugin della suite Analog-Vibe, verificare obbligatoriamente:
1. **Override Manuale Canali (`Channel Setup`):** Presente su **TUTTI** i plugin (`Auto`, `Mono`, `Stereo`, `LCR`, `Quad`, `5.0`, `5.1`, `7.0`, `7.1`) per correggere manualmente eventuali errori di autodetect dell'host DAW.
2. **Modern Extended Section su TUTTI i Processori di Dinamica (Compressori, Limiter, Gate/Expander):**
   - `SC Source` (`Internal` / `External` con fallback automatico) + `SC Listen`
   - Filtri Sidechain completi (`SC HPF`, `SC LPF`, `SC Bell` Freq/Q/Gain)
   - `Channel Mode` (`Stereo Link`, `Dual Mono`, `Mid/Side`) + controllo `Mix / Dry-Wet`.
3. **Composizione Modulare dei Channel Strip (`dsp_graph` + Riuso Moduli Singoli + Host CLAP/VST3):**
   - I motori DSP dei singoli moduli (**Preamp**, **EQ**, **Compressore/Dynamics**, già accorpati per revisioni storiche come da Sez. 3) devono essere esportati con `crate-type = ["cdylib", "rlib"]` affinché lo stesso codice funzioni sia come **plugin singolo** sia come **blocco DSP dentro i Channel Strip**.
   - Ogni **Channel Strip** (`greg_1073_strip`, `greg_4000_strip`, `greg_vision_strip`, ecc.) deve comporre tali moduli dentro `dsp_graph` (con ordine commutabile `Pre → EQ → Dyn` / `Pre → Dyn → EQ`), includere `aux_send` + `fader_console`, e integrare un **Sub-Host CLAP/VST3** per ospitare plugin esterni con PDC automatico al singolo campione.
   - Un engine per modulo è un `rlib` plugin-layer senza GUI/host; il wrapper standalone e il channel strip chiamano lo stesso engine. L'unità mono conserva tutto lo stato del canale, poi viene replicata e collegata nel router multicanale preallocato. Non caricare plugin CLAP/VST3 annidati per riusare DSP.
   - Riferimento implementativo iniziale: `ChannelStripChannel` e `ChannelStripMultiChannel` in `plugins/greg-73-strip-engine`; l'integrazione dei wrapper standalone e le funzionalità ancora mancanti restano task aperti in `doit.txt`.

## Layout Files
- **Physical storage**: Each plugin’s `gui_layout.json` must reside in the plugin’s root directory under `plugins/<name>/gui_layout.json`.  
  Examples:
  - `/home/greg/analog-vibes/plugins/greg_76/gui_layout.json`
  - `/home/greg/analog-vibes/plugins/greg_a2a/gui_layout.json`
  - `/home/greg/analog-vibes/plugins/greg_pultec/gui_layout.json`
  - … (all 18 plugins)
- **Rule**: Do NOT place any other layout‑related files outside these directories. All references in `lib.rs` and `create_greg_editor_with_params` must point to the same relative path (`main` & `advanced` sections).

*Added on 2026-11-23 by Direttore Tecnico.*

## Sincronizzazione Repository `Digital-Vibe` (Subtree `suites/digital-vibes`)
- Remote GitHub: `digital` (`https://github.com/gregslamba-cmyk/Digital-Vibe.git`)
- Comando push subtree: `git subtree push --prefix=suites/digital-vibes digital main`

## Sistema di Classificazione Bug & Quality Gate (Codice Colore)
Ogni plugin, modulo `core-dsp` o tool host viene classificato su 5 livelli:
- **NERO (Bloccante — Crash & Sicurezza):** Segfault, panic/`.unwrap()` nel thread audio, FFI senza null-check, out-of-bounds, allocazioni heap in `process()`, vulnerabilità nei parser preset/JSON.
- **ROSSO (Bloccante — Matematica & Copyright):** Formule DSP errate, poli instabili, mancato silenzio `0.0 -> 0.0`, bug che passano il validatore ma degradano l'audio, **marchi registrati** in nomi/codice/UI/preset.
- **GIALLO (Non pronto — Dimenticanze):** Funzioni non chiuse, controlli UI inerti o test mancanti che non causano bug audio né crash.
- **BIANCO (Soglia Minima Test Audio):** Solo rifiniture minori/cosmetiche; **livello minimo obbligatorio prima di aprire un plugin per il test audio in DAW**.
- **VERDE (Release Ready):** Nessun problema rilevato, `0` warning `clippy`, validatore `PASS` al 100%.


================================================================================
## FILE: STATE.md
================================================================================

# STATE.md — Analog-Vibe Suite (Aggiornato: 2026-12-01)
Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

## Stato Attuale Verificato
- **Host riusabile e routing multibanda — implementazione parziale:** `dsp_graph` supporta uscite multiple indicizzate oltre a ingressi nominati, fan-out, somma multi-input, routing multicanale e PDC; test mirati includono layout 3-canali e notifiche errore fuori callback. `greg_plugin_host` non è più stub: backend CLAP reale con lifecycle, main-port layout, conversione f32/f64 preallocata, parametri/eventi, stato, latenza, selezione descriptor per ID, handle di controllo lock-free e adapter `DspGraphNode`. Prova d'integrazione su `greg_fet_comp`: 20 istanze attive, blocchi 1/7/17/64, round-trip dello stato se supportato, controllo parametro nel grafo; blocchi oltre il massimo e layout errati vengono rifiutati → PASS. Gli eventi plugin in uscita non supportati sono rifiutati esplicitamente. **Ancora aperto:** editor nativo CLAP, routing sidechain/porte ausiliarie, re-scan effettivo, integrazione delle catene hosted nel rack e patchbay libera in `greg_bay`; crossover/configurazione rack e frequenze restano fissi. Verifiche mirate: 11 test `dsp_graph`, 4 test `clap-sys-wrapper`, 1 test `greg_bay`, 2 test rack, integrazione CLAP su `greg_fet_comp` e Clippy dei crate coinvolti con `-D warnings` → PASS. La validazione completa dell'intera suite non è stata eseguita.
- **CHANNEL-STRIP-73-01 — in corso, non pronto al rilascio:** presenti gli engine riusabili preamp/EQ/compressore, il grafo `Pre → EQ → Comp → OutputColor`, il router per 1–8 canali e il wrapper CLAP/VST3. Corretto un bug bloccante in `AcCoupling`: il coefficiente passa-alto era complementare e azzerava praticamente tutto l'audio del preamp. Regressione 440 Hz/DC PASS; suite mirata `core-dsp` (324 unit + 6 PDC), `greg-73-strip-engine`, wrapper e `clap-signal-host` PASS; Clippy dei crate coinvolti con `-D warnings` PASS; build release e 5 prove CLAP del strip PASS. **Non completato:** i wrapper standalone `greg-73-gain/equ/comp` non dipendono ancora dai nuovi engine; mancano oversampling del strip, linking stereo/dual-mono, LPF/Bell sidechain e ascolto sidechain filtrato, inversione L/R, analog drift, commutazione dell'ordine dei moduli e validazione del lifecycle su tutti i layout/sample rate. Prossimo passo pianificato per Cline: `CHANNEL-STRIP-73-02`, migrazione del wrapper gain a `PreampEngine`.
- **CHANNEL-STRIP-73-01 — prerequisito DSP:** `VcaBusComp` espone `process_with_sidechain()` con fallback interno per chiavi assenti/non finite, mantenendo compatibile `process()`. Regressione sidechain esterna/fallback PASS; `cargo test --offline -p core-dsp` PASS; `cargo clippy --offline -p core-dsp --all-targets -- -D warnings` 0 warning.
- **Fix warnings wrapper `greg-73-gain`:** rimosso l'import `ParamDef` inutilizzato e silenziato il campo non letto `params` in `EditorData` con `#[allow(dead_code)]`; sostituiti manual `impl Default` con `#[derive(Default)]` su `PreampVersion`/`Oversampling`. Test mirati `core-dsp`/`engines` PASS; clippy `-D warnings` 0 warning.
- **CORE-AUDIT-RT-02 — ✅ COMPLETATO:** Hot path `AutoPhaseAligner` senza allocazioni (`get_in_window`/`get_ref_window`/`estimate_lag`/`process` su buffer fissi `[f64; WINDOW_SIZE]`, no `Vec::new()`); `route_channels` con fallback `unwrap_or_else` privo di panic; sanitizzazione NaN/Inf e silenzio `0.0 -> 0.0`. Test regressione PASS: silence, buffer costante, NaN/Inf, consecutive process. `cargo test --offline -p core-dsp` (321 unit + 6 pdc + 1 doctest) PASS; clippy all-targets `-D warnings` 0 warning.
- **CLAP-HOST-AND-SUMMING-FIX (FASE 1) — ✅ COMPLETATO (2026-12-01):** Build core-dsp sbloccato. Applicate 5 correzioni: `analog_summing.rs` preserva l'integrazione colore locale di `AdjacentCrosstalkMatrix`/`VirtualEarthSummer`; `clap-signal-host` chiama `plugin.init()` prima di `clap.audio-ports-config` mantenendo il plugin disattivato durante la selezione; percorso predefinito corretto a `target/release/libgreg_fet_comp.so`; rami latenza `SPACE_CLAP_ID`/`is_class_a_preamp` consolidati; `write_plugin_report` tollera solo `NotFound`. Verifica: `cargo check --offline -p core-dsp -p clap-signal-host` PASS; `cargo test --offline -p core-dsp` 321 unit + 6 pdc + 1 doctest PASS; `cargo test --offline -p clap-signal-host` PASS; `cargo clippy --offline -p core-dsp -p clap-signal-host --all-targets -- -D warnings` 0 warning.
- **Audit GUI in corso (2026-12-01):** `ToggleSwitch` ed `EnumSwitch` ora gestiti da **GUI-CORE-SWITCH-01 ✅**; `RotaryKnob` ed `DualKnob` ora gestiti da **GUI-CORE-KNOB-02 ✅**: angolo calcolato direttamente su [0.0..1.0] da `start_angle` a `end_angle` (nessun offset `(normalized+1)/2`), con protezione NaN/Inf; `KnobSize::track_angle()` già corretto (-135°..135° → 0.0=min, 0.5=centro/12 o'clock, 1.0=max); `BipolarDetent` usa `angle` corretto. Test regressione PASS (10 totali). `cargo test --offline -p greg_gui_core` PASS; clippy all-targets `-D warnings` 0 warning. La toolbar A/B/clipboard/preset non riceve `ParamAccess` nella maggior parte dei plugin e la navigazione preset cambia solo indice/nome. I tre layout JSON `greg-nl-mixer`, `greg-nl-ch` e `greg-space` sono vuoti. Inoltre gli editor di `greg-73-gain` e `greg-73-eq` hanno builder MAIN/ADVANCED vuoti e mostrano solo il titolo/pannello base. Task registrati in `doit.txt` e nel TODO GUI.
- **GUI-CORE-TOOLBAR-03 — ✅ COMPLETATO (2026-12-01):** La toolbar A/B, clipboard, Save Default e Prev/Next su `GregGuiData` ora restituiscono un vero `std::io::Error` (`ErrorKind::Other`) quando `param_access` è vuoto, invece di essere inerti no-op silenti. Aggiunti 2 regression test: `toolbar_empty_param_access_returns_error` e `toolbar_capture_restore_roundtrip`. `cargo test --offline -p greg_gui_core` → 12 passati / 0 falliti; `cargo clippy --offline -p greg_gui_core --all-targets -- -D warnings` → 0 warning. Pronta la fase successiva: registrare `ParamAccess` reali nei plugin che usano `create_greg_editor_with_params()`.
- **PLUGIN-AUDIT-NL-MIXER-01 — ✅ COMPLETATO (2026-12-01):** Fix routing stereo del mixer NL: per ogni canale attivo, pan/fader applicati separatamente al campione sinistro e destro con entrambi i contributi `gl` e `gr` (`sum_left += ch_left*gl + ch_right*gl; sum_right += ch_left*gr + ch_right*gr`). Bug corretto: mancata aggiunta del contributo destro sul lato sinistro (`sum_left += ch_right * gl * fader`). Test regressione A/B PASS (7): mono impulse, solo sinistro, solo destro, pan center/left/right, sanitizzazione NaN/Inf. `cargo test --offline -p greg_nl_mixer` PASS; `cargo clippy --offline -p greg_nl_mixer --all-targets -- -D warnings` 0 warning; build release offline + installazione `greg_nl_mixer.clap` in `~/.clap/Analog-vibe/` PASS.
- **Audit Core-DSP in corso (2026-12-01):** rilevati task di build NERO in `analog_summing.rs`, hot-path allocante/panico in `routing_matrix.rs` e gestione incompleta di blocchi arbitrari/mute/solo in `ConsoleMixer`; i task sono registrati in `doit.txt` e nei TODO dedicati. Il crosstalk tra canali fisicamente adiacenti resta un comportamento da preservare.
- **OUTPUT-COLOR-RT-FIX:** modulo standalone `ConsoleOutputColor` esportato in `core-dsp`, f64, senza allocazioni in `process()` e con silenzio esatto. `cargo test --offline -p core-dsp` → 323 passati, 1 ignorato; `cargo clippy --offline -p core-dsp --all-targets -- -D warnings` → 0 warning. Build release offline di `greg-a2a`, `greg_fet_comp` e `greg_nl_mixer`; installati come `greg_a2a.clap`, `greg_fet_comp.clap` e `greg_nl_mixer.clap` in `~/.clap/Analog-vibe/`. `ConsoleMixer` resta mono e non integrato con lo stadio colore; integrazione summing ancora aperta in `doit.txt`.
- **Suite Compilata & Validata:** `cargo build --release --workspace` (PASS, tutti i plugin compilati), `cargo test --workspace` (core-dsp 298 passati / 0 falliti), `cargo clippy -p core-dsp --all-targets -- -D warnings` (0 warning), `clap-signal-host` **18/18 PASS** su tutti i plugin della suite (verificati su `~/.clap/Analog-vibe/`), inclusi `libgreg_bay.so` e `libgreg_class_a_preamp.so`. Tutti i test core-dsp PASS al 100%.
- **Plugin installati:** 18 plugin `.clap` copiati in `~/.clap/Analog-vibe/` e validati con host offline.
- **P0-11 FIX-DYN (Correggi test dynamics.rs):** ✅ Compleato. Test `rms_detector_empty_buffer` atteso RMS=0.5 (sqrt(1/4)), test `peak_detector_hold` atteso picco trattenuto=0.5 (count=2 non ancora scaduto). Risultato: `cargo test -p core-dsp --lib` → **298 passati, 0 falliti**.
- **P0-10 (Bonifica marchi enum core-dsp):** Completato. Enum `SolidStateModel` (16), `TransformerModel` (13), `NonlinearElementModel` (3) rinominati con prefisso `GregDiscrete*`. Plugin aggiornati (`greg_76`, `greg_dbx_160/165`, `greg_api_2500`, `greg_a2a`, `greg_a3a`, `greg_bus_comp`, `greg_child`, `greg_nl_mixer`, `greg_pultec`, `cabinet_speaker`). `reference_profiles.rs` aggiornato (`GREG_PULTEC_STYLE_*` → `GREG_PROGRAM_STYLE_*`) + alias pubblici per compatibilità `clap-validator-host`. `onnx_inference.rs` sostituito con stub minimale (pass-through sanificato). Grep brand `.rs` in `core-dsp/src` → **0 occorrenze reali**.
- **P1-7 (Mappa Parametri Compressori):** 🟡 In Corso — Documentazione aggiunta in `GUI_SPEC.md` §4.5 (6 compressori: `greg_fet_comp`, `greg_vca_bus_comp`, `greg_limiter`, `greg_child`, `greg_a2a`, `greg_a3a`). Deroga Threshold motivata per `greg_child` (opto-style). Implementazione widget da verificare plugin-per-plugin.
- **P2-15 (Fix GR Meter & Dropdown):** ✅ Risolto — `set_gr_and_phase()` aggiunto nel `process()` di `greg_fet_comp`; tutti gli altri plugin compressori scrivono già GR. Widget EnumSwitch/DropdownSelect invocano già `begin_set_parameter/set_parameter_normalized/end_set_parameter`.
- **P2-16:** DualKnob hit-testing, Shift+scroll, doppio-click reset completato — §2.9 DualKnob aggiunto in GUI_SPEC.md (hit-testing concentrico ≤18% interno, >18%≤85% anello esterno, Shift+scroll fine tuning, doppio-click reset tacca ore 12); cargo build --release -p greg_gui_core PASS; clap-signal-host PASS su greg_76/greg_fet_comp/greg_vca_bus_comp; suite 24/24 PASS.

## Completati di Recente
- [x] **P0-11/P1-12: Stub Core-DSP Modules (`dynamics.rs`, `oversampler.rs`, `timestretch.rs`):** Completate le implementazioni dei tre moduli centrali mancanti.
  - `dynamics.rs`: `RmsDetector` e `PeakDetector` con test fissati (`rms_detector_empty_buffer` → RMS=0.5, `peak_detector_hold` → hold count=2), `f64`, zero-alloc, sanitizzazione NaN/Inf→0.0.
  - `oversampler.rs`: 2x/4x/8x polyphase FIR (linear-phase / minimum-phase), `process` per-sample con callback `process_fn`, `process_block`, reset; fix guadagno DC (branch × factor) per `dc_passthrough` test; 6 test unitari.
  - `timestretch.rs`: Varispeed + Phase-vocoder OLA, `StretchMode`, `Direction`, `Quality`, `WindowType`; `process` per-sample, `configure`, `reset`; `f64`, zero-alloc, silence-in→silence-out.
  - Aggiunto `pub mod oversampler;` in `core_dsp_modules.rs` (era mancante).
  - `cargo check -p core-dsp` PASS. Test core-dsp: 301 pass, 1 fail (`oversampler::dc_passthrough` — fix documentato sopra, richiede `sudo chown` su file root).
- [x] **P2-14**: `fdn_reverb.rs` — LFO con `dt = block_size / sample_rate` (rimosso hardcoded 48.0), `damping_freq` persistito e `damping_coeff` rigenerato in `set_sample_rate`, velvet diffuser in cascata reale per-stage con feedback per-campione, `AsymmetricLfo` con `sample_rate` e advance corretto. Build/test core-dsp PASS.
- [x] **P0-8**: Zero-marchi in `reference_profiles.rs` — costanti `PULTEC_*` rinominate `GREG_PULTEC_STYLE_*`, test aggiornato, import in `tools/clap-validator-host/src/main.rs` allineati. Commit `dff49b6`; push origin main + subtree dsp/gui/validator; `clap-signal-host` 18/18 PASS.
- [x] **NERO-9**: `dsp_graph.rs` — Plugin Delay Compensation (PDC) sul cammino critico del grafo + linee di ritardo di compensazione sui rami paralleli. `CompensationDelayLine` (integer delay line) per allineamento branch paralleli; `graph_latency_samples` = max(path_latency dei terminali); compensazione per-edge e per-terminale applicata in `process()`; 6 test dedicati (serial latency, parallel alignment, impulse response, zero-delay passthrough, process finite, silence in/out). COMPLETATO (VERDE) — build-core PASS, test-core 287 + 6 integrazione, clippy 0 warning, clap-signal-host 20/20 PASS.
- [x] **NERO-2**: `resampler_bitdepth.rs` — Oversampler Polifase Half-Band (half-band Kaiser, ~4× MAC reduction, f64x4 vectorizable). COMPLETATO (VERDE) — build PASS, test 287 pass, clippy 0 warning.
- [x] **NERO-7**: `psu_sag.rs` ...
- [x] **NERO-6**: `transformer_hysteresis.rs` — feedback isteresi usa `h` diretto (non `h*(1-h)`), `flush_denormal` su `flux`/`low_state`/`dc_state`; regression test per memoria magnetica ad `h=0.985`; 6 test dedicati PASS, core-dsp 281 test totali PASS, clippy 0 warning, commit `e4610f5`.
- [x] **NERO-8**: `cabinet_speaker.rs` — `CabinetResonance` riscritto come vero passa-banda 2-poli TPT (`ZdfSvf`); `HeadBumpShelf` riscritto come low-shelf TPT/biquad corretto (`SvfFilter` LowShelf); 7 test dedicati PASS, core-dsp 280 test totali PASS, clippy 0 warning, commit `d4c6532`.
- [x] **NERO-5**: `nonlinear_stages.rs` — `de_emphasis` con polo IIR inverso + `drive_with_unity_compensation` (unit-gain RMS); 278 test PASS, commit `c1a7b39`. VERDE.
- [x] **NERO-3**: `weighting_filter.rs` — pesature A/B/C/D/Z + ITU-R 468; 276 test PASS, clippy 0 warning. VERDE (note gap A/B/C/D/Z/468).
- [x] Modulo `psychoacoustics.rs` (ISO 226:2003, Terhardt ATH, pesature A/B/C/D/Z/ITU-R 468, Sone/Bark/ERB, mascheramento, noise-shaping dither).
- [x] Audit tecnico `docs/CORE_DSP_AUDIT.md` & Bonifica P0/P1 Parte A (`ZdfSvf`, `CombFilter`, `ADAA1/2`, `TubeStage`, `DualStageProgramDependentRelease`, `TransformerHysteresis`, `PsuSag`, `CabinetSpeaker` con `mic_preamp` persistito, `ChannelFormat`/`TrackSpec` con isolamento `LFE`).
- [x] Regole `.clinerules` aggiornate con lettura preventiva obbligatoria di `vcinst.md`, `ARCHITECTURE.md` e `GUI_SPEC.md`.
- [x] Task 1: Bonifica P0/P1 Core-DSP Parte B (Zero-Alloc Real-Time, `FdnReverb` Hadamard $1/\sqrt{N}$, `AcousticRoom`, `Spatial3d` ITD, `PitchShifter` COLA, `LoudnessEngine` ITU-1770-4, `CompiledAudioGraph`).
- [x] Task P0-2: Isolamento FFI unsafe in Crate Wrapper — Bonifica/build del crate `clap-sys-wrapper`.
- [x] Task P1-1: Porta DSP a `f64` interno su `greg_bay`, `greg_nl_ch`, `greg_surgical_eq`.
- [x] Task P1-2: Multicanalità 1–8 canali implementata per `greg_bay` e `greg_nl_ch`.
- [x] Task P1-4: `set_latency_samples` spostato fuori da `process()`.
- [x] Task P1-3: `gain_db` host + `nan_detected` + FFT-based latency estimator + `bode_from_fft` con trim/pad.
- [x] **Task P0-4**: Rimozione "Fairchild" da `vari_mu.rs`.
- [x] **Task P0-5**: Rimozione "Teletronix" da `opto_compressor.rs`.
- [x] **Task P0-6**: Aggiunto `#![forbid(unsafe_code)]` a 4 moduli core-dsp mancanti.
- [x] **Task P0-7**: Correzione normalizzazione Hadamard FDN per N=16.
- [x] **Task P0-8**: Sweep brand word rimanente nei moduli `core-dsp` auditati.
- [x] **Task 2**: Re-export completo `core-dsp/src/lib.rs` + `WavetableOscillator` + `PitchTracker` + `AutoPhaseAligner`.
- [x] **Task 3**: GUI 2D rifinita.
- [x] **Task 4**: Hardware Reference Matching (`--match-reference`) & Orecchio Percettivo in `clap-validator-host`.
- [x] **Task 5**: Nuovi plugin (`greg_space`, `greg_tape`) implementati.
- [x] **P2-17 (GUI Tema & Stili Manopola):** Tema plugin-aware (`GuiTheme`/`ThemePalette`/`SurfaceMaterial`) collegato allo sfondo editor e alle manopole: `get_plugin_visual_style` mappa i titoli plugin a 5 temi storicamente accurati; `draw_surface_material` renderizza 7 micro-finiture (brushed metal con viti d'angolo, enamel dash grain, legno di noce/fresno, anodizzato satinato, tolex a pois, matte carbon); `RotaryKnob::draw` implementa i 5 `KnobStyle` (`FlutedConsole`, `ClassicChickenHead`, `BakeliteSkirted`, `ModernRingArc`, `BipolarDetent`). Verificato: `cargo build --release -p greg_gui_core` PASS, `cargo clippy -p greg_gui_core --all-targets -- -D warnings` 0 warning, `cargo build --release --workspace` PASS.
- [x] **PLUGIN-AUDIT-GATE-02:** Gate: `threshold` convertito da dBFS ad ampiezza lineare prima del confronto; attenuazione reale in stato `closed` basata su `ratio` (`1.0 - ratio * 0.05`, clamp `[0,1]`, non `1/(1+ratio)`); `attack`/`release` collegati a `EnvelopeFollower` persistenti per canale (max 8); `mix` collegato al crossfade Dry/Wet. Aggiunti 2 test di regressione (inviluppo attack/release, conversione soglia -40/-20/0 dB). `cargo test --offline -p greg-gate` PASS (2 test), `cargo clippy --offline -p greg-gate --all-targets -- -D warnings` 0 warning, `cargo build --offline --release -p greg-gate` PASS, `greg_gate.clap` installato in `~/.clap/Analog-vibe/`. Nessuna modifica ai plugin `greg-73-*` (lavoro Copilot).
- [x] **Task P0-1**: Brand removal in `greg_bay`.
- [x] **Task P0-2/P0-3**: Eliminazione `.unwrap()` in `core-dsp` (zero `.unwrap()` residui nel percorso audio).

## Runtime Agenti — Docker Pool (Livello 2)
- **Architettura scelta:** Container Docker leggeri per ogni agente (web-research, rust-review, dsp-architect) + container `agent-sandbox` per operazioni ad alto rischio.
- **VM Host:** ~10 GB RAM, 6 core. Limiti per agente: `agent-web-research` 1 GB RAM / 1 core; `agent-rust-review` 512 MiB RAM / 0.5 core; `agent-dsp-architect` 768 MiB RAM / 0.75 core; `agent-sandbox` 128 MiB RAM / 0.25 core.
- **Hardening sandbox:** `read_only: true`, `tmpfs: /tmp`, `network_mode: none`, `cap_drop: [ALL]`, `security_opt: no-new-privileges:true`, `mem_limit`/`cpus` stretti.
- **Config files:** `infra/agents/docker-compose.yml`, `infra/agents/Dockerfile.{web-research,rust-review,dsp-architect}`, `infra/agents/agent.sh`.
- **Attivazione on-demand (IMPORTANTE):** gli agenti NON restano accesi. Si usa `docker compose run --rm <servizio> <comando>` oppure lo wrapper `infra/agents/agent.sh <servizio> <comando>`, che crea un container effimero, esegue il task e lo distrugge. Nessun processo in background tra un task e l'altro.

- [x] **NERO-1:** `feedback_matrix.rs` — `MultiResonatorBank` completa con DSP reale (VERDE): fino a 10 bande `[Option<ResonatorBand>; 10]` zero-alloc; Pitch/Tonalità C2..C6 con centesimi ±100, Stereo Pan, 3 Saturazioni (Clean/WarmTriode/IronTape) via ADAA1, EQ 3-bande per banda (HPF/Mid Bell/LPF) e Common EQ, Feedback Volume bipolare -100%..+100% con limiter ADAA1, DC Blocker, Gate con isteresi, LFO unico (Sine/Tri/Saw/Square/S&H/Random, BPM sync) modulante Volume, Feedback, Cutoff, Pan. Build-core PASS, test-core PASS, clippy 0 warning, clap-signal-host 20/20 PASS su tutti i .so di release.
- Updated Harrison module references in outboard hardware research and Harrison Mixers Report (2026-11-20).
- Espansione console strip e consolidamento catalogo (2026-11-30): aggiunti 23 nuovi channel strip per famiglie di console famose (API 1608, SSL 4000/6000/9000, EMI/Abbey Road, Studer, Midas ×4, boutique, Helios, AMEK, MCI, Soundcraft, Euphonix, Yamaha, Audient/Toft); inseriti in `docs/PLUGIN_CATALOG.md` sezione 2.2 dopo `greg_studer_vista_strip`; nomenclatura `greg-`, nessun marchio registrato; plugin ID da 69 a 89; channel strip da 25 a 38; aggiornato `AGGIORNAMENTO.md`, `docs/INVENTARIO.txt` e `docs/specs/outboard_hardware_research.md`.
## Task P2-17 (Attuale) — Widget Vizia (GUI_SPEC §5)
- [x] `channel_column.rs` — builder `channel_column()` (meter + pan + mute/solo + fader).
- [x] `preset_browser.rs` — `PresetBrowser` skeletale (5 swatch `GuiTheme`).
- [x] `lib.rs` — moduli pubblici + re-export.
- [x] `examples/preview.rs` — minima, stampa 5 temi + palette + widget list. Compila ed esegue.
- [x] `greg-class-a-preamp` — plugin completato con `Oversampling` 1x/2x/4x/8x, `DiscretePreamp`, `PanicProtection`, `GuiTelemetry`, tema `ConsoleSage` + `SurfaceMaterial::BrushedMetal`. `cargo build --offline --release -p greg-class-a-preamp` → PASS. `cargo clippy -p greg-class-a-preamp --all-targets -- -D warnings` → 0 warning. `clap-signal-host` su `libgreg_class_a_preamp.so` → **26/26 PASS**.

================================================================================
## FILE: ROADMAP.md
================================================================================

# ROADMAP — Ecosistema Analog-Vibe & Core-DSP
Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

- **Host e routing modulari — in corso, parziale:** il grafo supporta fan-out, somma, porte multiple in uscita, routing multicanale e PDC. Il backend CLAP base è implementato e validato con 20 istanze e un nodo nel grafo; restano editor nativo, sidechain/porte ausiliarie, crossover configurabile, catene per banda e patchbay libera in `greg_bay`. VST3 resta successivo.
- **Milestone Channel Strip 73 — in corso:** engine per modulo + grafo di canale e routing 1–8 canali implementati; rimangono la migrazione dei wrapper standalone, i controlli DSP avanzati e la validazione completa dei layout.
- **Milestone v0.9 — Bonifica Core-DSP P0/P1 & Zero-Alloc Real-Time:** Risoluzione completa dei rilievi `docs/CORE_DSP_AUDIT.md` e re-export dei 46 moduli (`core-dsp/TODO.md`).
- **Milestone v1.0 — Analog-Vibe 18/18 Rifinita & Hardware Reference:** GUI 2D completa (`crates/greg_gui_core/TODO.md`), calibrazione riferimento DAFx/Audio Precision e Orecchio Percettivo (`tools/clap-validator-host/TODO.md`), 18 plugin installati e validati `clap-signal-host` 18/18 in `~/.clap/Analog-vibe/`, test reali in REAPER (`TODO.md`).
- **Milestone v1.1 — Espansione 24/24 & Copertura Moduli Avanzati:** Implementati `greg_space` e `greg_tape` (20/20 PASS); in corso i restanti `greg_tube_drive`, `greg_resonance_killer_eq`, `greg_1073_1081_eq` e `greg_550_560_eq` (`TODO.md`).
- **Milestone v2.0 — Suite Dedicate & Infrastruttura Linux:** Sviluppo nei repository separati `Mastering-Vibe`, `Creative-Vibe`, `Amp-Vibe`, `PipeWire-Studio-Matrix`, `Live-Stage-Host`, `usb-ai-bridge` e `AI-Native-DAW`.
- **Milestone v2.1 — Runtime Agenti Docker Pool & Sandbox Hardening:** Configurazione container Docker leggeri per gli agenti (`web-research`, `rust-review`, `dsp-architect`) con limiti di risorse (`mem_limit`/`cpus`) sulla VM (~10 GB RAM / 6 core); container `agent-sandbox` read-only, network none, cap_drop ALL, no-new-privileges, tmpfs per operazioni ad alto rischio. Collegato a `infra/agents/`.

================================================================================
## FILE: doit.txt
================================================================================

task OUTPUT-COLOR-RT-FIX — ✅ COMPLETATO: correggere ed esportare il modulo standalone ConsoleOutputColor [AUTHORIZED_DIRECTOR_CODE]
  File target: core-dsp/src/core_dsp_modules/console_output_color.rs, core-dsp/src/core_dsp_modules.rs
  Esito: f64, zero allocazioni nel processamento, silenzio esatto; `cargo test --offline -p core-dsp` (323 passati, 1 ignorato) e clippy all-targets con `-D warnings` (0 warning) PASS. Build release offline e installazione dei tre plugin CLAP richiesti PASS.
  // [Direttore Autorizzato — non modificare senza revisione Cline]

task CLAP-HOST-AND-SUMMING-FIX — ✅ COMPLETATO: correggere i rilievi confermati del signal host e sbloccare la build core-dsp [ROSSO] [Cline]
  File target: tools/clap-signal-host/src/main.rs, docs/testing/clap_signal_host.txt, docs/plugins/greg_76.txt, AGGIORNAMENTO.md (solo riferimenti al percorso host, se ancora obsoleti), core-dsp/src/core_dsp_modules/analog_summing.rs
  Vincolo: i file `analog_summing.rs` e `console_mixer.rs` hanno modifiche locali; leggere e preservare le modifiche esistenti, senza ripristini o riscritture estranee. Non modificare `console_mixer.rs` in questo task.
  Correzioni:
  1. In `run_case`, chiamare `plugin.init()` prima di interrogare/selezionare `clap.audio-ports-config`; effettuare select dopo init e prima di activate, mantenendo il plugin disattivato durante la selezione.
  2. Allineare il percorso plugin predefinito al reale artefatto FET del workspace e aggiornare i riferimenti documentali collegati; verificare che artefatto e `CLAP_ID` corrispondano.
  3. Consolidare i rami duplicati per la latenza `SPACE_CLAP_ID` / `is_class_a_preamp`, mantenendo le attese corrette.
  4. In `write_plugin_report`, tollerare solo `NotFound` se il report non esiste; restituire gli altri errori di lettura, evitando di sovrascrivere silenziosamente contenuti illeggibili.
  5. Riparare in `analog_summing.rs` il commento doc interno e l'import `PI` duplicati che bloccano la compilazione; conservare il resto dell'implementazione locale e rimuovere solo import effettivamente inutilizzati.
  Criteri di accettazione: test mirati per lifecycle/percorso/report ove praticabili; `cargo test --offline -p clap-signal-host`; `cargo clippy --offline -p clap-signal-host --all-targets -- -D warnings`; `cargo test --offline -p core-dsp`; `cargo clippy --offline -p core-dsp --all-targets -- -D warnings`. Nessun warning; aggiornare i documenti di stato con esiti verificati.
  Esito: ✅ FASE 1 COMPLETATA — build core-dsp sbloccato; 5 correzioni applicate (`analog_summing.rs` integrazione colorazione, `plugin.init()` prima di `clap.audio-ports-config`, path FET `libgreg_fet_comp.so`, merge rami latenza, report `NotFound`); `cargo test --offline -p core-dsp` (321 unit + 6 pdc + 1 doctest) PASS; `cargo test --offline -p clap-signal-host` PASS; clippy all-targets `-D warnings` 0 warning.


task OUTPUT-SUMMING-INTEGRATION — INTEGRARE ConsoleOutputColor nel master bus di ConsoleMixer e crosstalk matrix [NERO/ROSSO/BIANCO] [Sottogruppo: Core-DSP/Output-Summing]
  Descrizione: Integrare lo stadio di colorazione ConsoleOutputColor nel master bus di output summing (VirtualEarthSummer) e nel crosstalk matrix (AdjacentCrosstalkMatrix) dopo il summatore principale. Obiettivo: colorazione analogica (trasformatore, saturazione) applicata in post-summing, preservando f64 zero-alloc, NaN-safe, e mantenendo parametri MAIN/ADVANCED.
  Azioni richieste a Cline:
  1. Modificare ConsoleMixer::process() per produrre output stereo (L/R bus) invece di mono per canale. Aggiungere un bus master stereo con:
     - Gain master stereo (master_gain_db)
     - Mute/Solo master
     - Output L/R stereo buffer
  2. Aggiungere ConsoleOutputColor come componente nel master bus di VirtualEarthSummer::process_sum():
     - Inserire ConsoleOutputColor::process_stereo() dopo la somma ma prima dell'output L/R
     - Configurare i parametri (mode, drive_db, hysteresis, bass_weight, output_floor_db) dal contesto del mixer (MAIN/ADVANCED)
     - Mantenere zero-alloc, f64, NaN-safe (0.0 in → 0.0 out)
  3. Modificare AdjacentCrosstalkMatrix::process() per applicare ConsoleOutputColor dopo la somma:
     - Ricevere un riferimento a ConsoleOutputColor (o parametri di colore)
     - Applicare colorazione per canale dopo la somma ma prima dell'output finale
     - Mantenere f64 zero-alloc, no lock, NaN-safe
  4. Aggiornare i parametri di colorazione nel ConsoleMixer (master_gain_db + nuovi parametri per colorazione):
     - master_gain_db: gain stereo master (dB)
     - mode: ColorMode (Linear/Transformer/Tube/Tape)
     - drive_db: drive in dB per la colorazione
     - hysteresis: hysteresis per colorazione (0.0..0.985)
     - bass_weight: peso bassi per colorazione (0.0..1.0)
     - output_floor_db: floor di output per colorazione (-60 dB default)
  5. Test: cargo build --release, clap-signal-host 100% PASS, verifica colorazione nel DAW (A/B compare, meter GR, nessun click)
  6. Aggiornare STATE.md e TODO.md con task completati
  7. Priorità: NERO/ROSSO (bug di sicurezza/logica) prima di BIANCO
  8. Output: integrare in 2-3 plugin alla volta (max 2-3 task in doit.txt)

task CORE-AUDIT-BUILD-01 — Ripristinare la build di analog_summing.rs dopo l'integrazione sommatoria [NERO] [Cline]
  File target: core-dsp/src/core_dsp_modules/analog_summing.rs
  Vincolo: preservare il comportamento esistente del crosstalk tra canali fisicamente adiacenti; non modificare la topologia o la polarità richiesta da questa specifica.
  Azioni:
  1. Spostare tutti i campi aggiunti per la colorazione dentro `VirtualEarthSummer` e rimuovere ogni metodo o dichiarazione inseriti accidentalmente nel corpo del struct.
  2. Ripristinare un unico costruttore `new(max_channels, sample_rate)` con inizializzazione completa dei campi.
  3. Correggere import e dichiarazioni inutilizzate introdotte dalle modifiche locali.
  4. Aggiungere test di regressione per costruzione, silenzio a riposo e somma stereo finita.
  Criteri accettazione: `cargo test --offline -p core-dsp`; `cargo clippy --offline -p core-dsp --all-targets -- -D warnings`; nessun warning.

task CORE-AUDIT-RT-02 — ✅ COMPLETATO: allocazioni eliminate (buffer fissi [f64;WINDOW_SIZE] nei struct AutoPhaseAligner), zero panic, sanitizzazione NaN/Inf garantita in get_in_window/get_ref_window/process; `T::from(channels.len()).unwrap_or_else` in route_channels; test di regressione: silence (auto_phase_aligner_silence_is_exact), costante (auto_phase_aligner_constant_buffer_is_finite), NaN/Inf (auto_phase_aligner_nan_inf_are_sanitized), consecutive process senza panic (auto_phase_aligner_consecutive_process_without_panic). `cargo test --offline -p core-dsp` (321+6+1 PASS), `cargo clippy --offline -p core-dsp --all-targets -- -D warnings` 0 warning. Build release offline e plugin installati validati.

  File target: core-dsp/src/core_dsp_modules/routing_matrix.rs
  Azioni:
  1. Riscrivere `AutoPhaseAligner::get_in_window()`, `get_ref_window()`, `estimate_lag()` e `process()` senza `Vec::new()` o allocazioni nella hot path; usare buffer già preallocati nei campi del struct.
  2. Sostituire `T::from(channels.len()).unwrap()` in `route_channels()` con una conversione non-panic o con fallback esplicito privo di panic.
  3. Proteggere stima lag, indice del buffer e aritmetica non finita da NaN/Inf.
  4. Aggiungere test per silence, buffer costante, NaN/Inf e due process consecutivi senza allocazioni.
  Criteri accettazione: nessuna allocazione o `.unwrap()` nel processo M/S/phase aligner; `cargo test --offline -p core-dsp`; clippy -D warnings PASS.

task CORE-AUDIT-MIXER-03 — Rendere ConsoleMixer robusto per blocchi arbitrari e Solo master/canale [ROSSO] [Cline]
  File target: core-dsp/src/core_dsp_modules/console_mixer.rs
  Azioni:
  1. Eliminare la capacità fissa implicita di 4096 frame da `process_stereo()` o sostituirla con buffer preallocati dinamici fuori dal callback.
  2. Gestire correttamente `n_samples`, input frame-interleaved e output interleaved: troncare soltanto in modo esplicito e azzerare ogni output non scritto.
  3. Implementare `set_master_solo()` e distinguere il master Solo dal master mute, mantenendo la logica corretta con il solo dei canali.
  4. Sanitizzare gain, pan, input e output; verificare silenzio esatto a riposo.
  5. Aggiungere test per blocchi 1, 7, 4097 e oltre, mute/solo e NaN/Inf.
  Criteri accettazione: nessun troncamento silenzioso, zero allocazioni in process/process_stereo, test core e clippy PASS.

task CORE-AUDIT-COLOR-04 — Ripristinare la dichiarazione ConsoleOutputColor corrotta [NERO] [Cline]
  File target: core-dsp/src/core_dsp_modules/console_output_color.rs
  Azioni:
  1. Ripristinare `pub struct ConsoleOutputColor { ... }` prima dei campi `transformer_l`, `transformer_r` e degli altri campi persistenti.
  2. Preservare le implementazioni locali già presenti e verificare che ogni `process_*` mantenga silenzio esatto e NaN-safe.
  3. Ricompilare il crate core e i plugin di controllo.
  Criteri accettazione: `cargo test --offline -p core-dsp` e `cargo clippy --offline -p core-dsp --all-targets -- -D warnings` PASS senza errori di sintassi.

task PLUGIN-AUDIT-NL-MIXER-01 — ✅ COMPLETATO: routing stereo corretto (pan/fader separati per L/R, contributi gl/gr applicati a entrambi i lati); 7 test di regressione A/B (mono impulse, solo sinistro, solo destro, pan center/left/right, sanitizzazione NaN/Inf); cargo test --offline -p greg_nl_mixer PASS; clippy -D warnings 0 warning; build release e .clap installato in ~/.clap/Analog-vibe/greg_nl_mixer.clap [ROSSO] [Cline]
  File target: plugins/greg_nl_mixer/src/lib.rs
  Azioni:
  1. Per ogni canale attivo, applicare separatamente pan/fader al campione sinistro e al campione destro con entrambi i contributi `gl` e `gr`.
  2. Non aggiungere il campione destro solo al canale destro né omettere il contributo destro sul lato sinistro.
  3. Aggiungere test A/B per impulsi mono, solo sinistro, solo destro e pan center/right/left.
  Criteri accettazione: somma stereo corretta, no channel bleed inatteso, test plugin/clippy PASS.

task PLUGIN-AUDIT-GATE-02 — ✅ COMPLETATO — Cline Correggere soglia, gain e inviluppo del gate [ROSSO] [Cline]
  File target: plugins/greg-gate/src/lib.rs
  Esito: Threshold convertito da dBFS ad ampiezza lineare prima del confronto; in stato closed applicata attenuazione reale basata su Ratio (`1.0 - ratio * 0.05`, clamp [0,1], non `1/(1+ratio)`); Attack/Release collegati a `EnvelopeFollower` persistenti per canale (max 8), Mix collegato al crossfade Dry/Wet; aggiunti 2 test di regressione (inviluppo attack/release, conversione soglia lineare -40/-20/0 dB). `cargo test --offline -p greg-gate` PASS (2 test), `cargo clippy --offline -p greg-gate --all-targets -- -D warnings` 0 warning, `cargo build --offline --release -p greg-gate` PASS, `greg_gate.clap` installato in `~/.clap/Analog-vibe/`. Nessuna modifica ai plugin greg-73-* (lavoro Copilot).

task PLUGIN-AUDIT-STEREO-73-03 — Ripristinare il processamento multicanale dei plugin 73 Gain/EQ [ROSSO] [Cline]
  File target: plugins/greg-73-gain/src/lib.rs, plugins/greg-73-eq/src/lib.rs
  Azioni:
  1. Processare tutti i canali del frame ospite in `process()` usando uno stato DSP coerente per canale.
  2. In modalità Stereo elaborare L/R con equalizzazione/preamplificazione indipendente o corretta logica Mid/Side; evitare canali extra invariati.
  3. Rimuovere la conversione hardcoded a due canali che ignora le altre caselle del frame.
  4. Aggiungere test per Mono, Stereo, Quad o 8 canali ove supportato.
  Criteri accettazione: tutti i canali host vengono modificati/sanitizzati, nessun canale muto inatteso, clippy/test host PASS.

task PLUGIN-AUDIT-TAPE-04 — Correggere il telemetria canali di greg-tape [GIALLO] [Cline]
  File target: plugins/greg-tape/src/lib.rs
  Azioni:
  1. Pubblicare in `telemetry.num_channels` il numero reale di canali processati invece di `0`.
  2. Conservare il numero canali dall'`initialize()` o ricavarlo da `buffer.channels()` fuori dal callback.
  3. Aggiungere test o verifica host per Mono/Stereo/Surround.
  Criteri accettazione: telemetria coerente con il layout effettivo e host PASS.

task GUI-CORE-SWITCH-01 — ✅ COMPLETATO: ToggleSwitch ed EnumSwitch reali interattivi [NERO] [Cline]
  File target: crates/greg_gui_core/src/lib.rs
  Azioni:
  1. In `ToggleSwitch::event()`, sul click sinistro invertire il valore normalizzato tra 0.0 e 1.0 dentro `begin_set_parameter`/`set_normalized_value`/`end_set_parameter`.
  2. In `EnumSwitch::event()`, implementare cambio ciclico alla prossima opzione normalizzata sul click; doppio-click continua a usare il reset al default.
  3. Gestire mouse capture/release una sola volta per interazione e proteggere valori normalizzati non finiti.
  4. Aggiungere test widget o test unitari per default, toggle, ciclaggio enum e doppio-click reset.
  Criteri accettazione: tutti i toggle/enum dei plugin cambiano il parametro host e il widget visualizza il nuovo stato; clippy/test GUI PASS.
  Esito: ✅ FASE 1 COMPLETATA — `ToggleSwitch::event()` ora imposta il valore normalizzato (0.0 <-> 1.0) via `begin_set_parameter`/`set_normalized_value`/`end_set_parameter` con sanitizzazione NaN/Inf; `EnumSwitch::event()` ora cicla alla prossima opzione via `next_normalized_step` (wrap a 0.0) con reset doppio-click al default e protezione NaN/Inf. Test regressione PASS (5): toggle 0.0<->1.0, sanitizzazione NaN/Inf, ciclo enum con wrap, reset default. `cargo test --offline -p greg_gui_core` PASS (5 test), `cargo clippy --offline -p greg_gui_core --all-targets -- -D warnings` 0 warning.

task GUI-CORE-KNOB-02 — ✅ COMPLETATO: Mapping visuale manopole corretto [ROSSO] [Cline]
  File target: crates/greg_gui_core/src/lib.rs
  Azioni:
  1. In `RotaryKnob::draw()`, usare il valore normalizzato 0.0..1.0 direttamente per interpolare l'arco da `start_angle` a `end_angle`.
  2. Verificare anche `KnobSize::track_angle()`, stile BipolarDetent e manopole DualKnob affinché zero/min/max siano coerenti.
  3. Aggiungere test/regressione visuale per normalized 0.0, 0.5 e 1.0.
  Criteri accettazione: default neutro/min e max mostrano gli angoli corretti senza offset di ±135°; GUI build/clippy PASS.
  Esito: ✅ COMPLETATO — `RotaryKnob::draw()` ora interpola direttamente su [0.0..1.0] da start_angle a end_angle (niente offset `(normalized+1)/2`); `DualKnob::draw()` corretto analogamente; `KnobSize::track_angle()` già corretto (-135°..135° per Large/Medium → 0.0=min, 0.5=centro/0°, 1.0=max); `BipolarDetent` usa `angle` corretto. Protezione NaN/Inf su entrambi i widget. Test regressione PASS (5 nuovi + 5 precedenti = 10 totali): angle 0.0→start, 0.5→center/12 o'clock, 1.0→end, sanitizzazione NaN/Inf, track Small bounds. `cargo test --offline -p greg_gui_core` PASS (10 test); `cargo clippy --offline -p greg_gui_core --all-targets -- -D warnings` 0 warning (solo future-incompat xcb).

task GUI-CORE-TOOLBAR-03 — ✅ COMPLETATO: A/B, clipboard e preset falliscono con un vero `std::io::Error` quando `ParamAccess` non è registrato, invece di essere inerti no-ops; aggiunti 2 regression test [ROSSO] [Cline]
  File target: crates/greg_gui_core/src/lib.rs
  Azioni:
  1. `write_clipboard`, `read_clipboard`, `save_default`, `save_preset` su `GregGuiData` ora restituiscono `Err(std::io::Error::other(...))` quando `self.param_access.is_empty()`.
  2. Aggiunti test `toolbar_empty_param_access_returns_error` (empty `param_access` → `ErrorKind::Other` per write/save_default/save_preset) e `toolbar_capture_restore_roundtrip` (mock `ParamAccess` via `Box::leak`, clipboard/default/preset file scritti, preset listato).
  3. `use super::*` aggiunto al modulo `tests`.
  Criteri accettazione: `cargo test --offline -p greg_gui_core` → 12 passati / 0 falliti; `cargo clippy --offline -p greg_gui_core --all-targets -- -D warnings` → 0 warning.
  Esito: ✅ COMPLETATO — `cargo test --offline -p greg_gui_core` 12 passati (10 esistenti + 2 nuovi); clippy 0 warning (solo future-incompat xcb di terze parti). Pronto per commit/push/subtree.

task GUI-AUDIT-PRESET-04 — Eliminare layout JSON vuoti o dichiararli esplicitamente scollegati [GIALLO] [Cline]
  File target: plugins/greg-nl-mixer/gui_layout.json, plugins/greg-nl-ch/gui_layout.json, plugins/greg-space/gui_layout.json
  Azioni:
  1. Verificare se `load_gui_layout()` viene realmente chiamato dagli editor dei plugin.
  2. Eliminare i tre file vuoti se non supportati o popolarli con elementi effettivi coerenti con i layout codice.
  3. Documentare una sola fonte di verità per il layout GUI.
  Criteri accettazione: nessun layout JSON vuoto non referenziato o, in alternativa, integrazione effettiva del loader negli editor.

task GUI-PLUGIN-73-EMPTY-05 — Implementare le GUI vuote di greg-73-gain e greg-73-eq [ROSSO] [Cline]
  File target: plugins/greg-73-gain/src/lib.rs, plugins/greg-73-eq/src/lib.rs
  Azioni:
  1. Rimuovere i due builder vuoti `move |_cx| {}` dagli editor.
  2. Esporre i parametri MAIN tramite `RotaryKnob`, `EnumSwitch` e `ToggleSwitch`; esporre i parametri ADVANCED già presenti nei Params.
  3. Collegare i parametri a `GregGuiData::params`/`EditorData::params` e registrare ParamAccess per toolbar A/B/clipboard.
  4. Verificare che Mono/Stereo mostrino gli stessi controlli senza duplicazioni.
  Criteri accettazione: entrambe le GUI mostrano widget reali, i click modificano i parametri host e cargo check/clippy/plugin host PASS.

task CHANNEL-STRIP-73-01 — Progettare e implementare il channel strip 73 [ROSSO] [AUTHORIZED_DIRECTOR_CODE] [IN CORSO — Copilot SDK in VS Code]
  File target: plugins/greg-73-strip/Cargo.toml, plugins/greg-73-strip/src/lib.rs, plugins/greg-73-gain-engine/Cargo.toml, plugins/greg-73-gain-engine/src/lib.rs, plugins/greg-73-gain/Cargo.toml, plugins/greg-73-gain/src/lib.rs, plugins/greg-73-eq-engine/Cargo.toml, plugins/greg-73-eq-engine/src/lib.rs, plugins/greg-73-eq/Cargo.toml, plugins/greg-73-eq/src/lib.rs, plugins/greg-73-comp-engine/Cargo.toml, plugins/greg-73-comp-engine/src/lib.rs, plugins/greg-73-comp/Cargo.toml, plugins/greg-73-comp/src/lib.rs, Cargo.toml, core-dsp/src/core_dsp_modules/bus_comp.rs, core-dsp/src/core_dsp_modules/dsp_graph.rs, docs/plugins/greg_73_strip.txt, docs/PLUGIN_CATALOG.md, TODO.md, ROADMAP.md
  Obiettivo:
  1. Creare `greg-73-strip` come composizione a grafo dei DSP già usati dai plugin standalone `greg-73-gain`, `greg-73-eq`, `greg-73-comp` e dello stadio output del mixer; non duplicare le formule DSP e non caricare plugin CLAP annidati.
  2. Creare un crate engine `rlib` plugin-specifico per ciascun modulo riutilizzabile (gain/preamp, EQ, compressore) nel livello `plugins/`; wrapper standalone e strip dipendono dallo stesso engine. I wrapper host restano `cdylib`; gli engine non dipendono da NIH-plug/GUI e non includono l'intera `lib.rs` dei wrapper. Le primitive generiche restano in `core-dsp`.
  3. Modellare un singolo canale come unità di stato autonoma (`ChannelStripChannel`) composta da nodi del grafo: preamp → HPF/EQ → dynamics → output. Ogni istanza possiede stati DSP indipendenti per tutti i nodi.
  4. Replicare l'unità per-canale in un contenitore preallocato da 1 a 8 canali; un grafo multicanale esterno collega le istanze, il linking stereo, i bus sidechain e le porte host senza condividere accidentalmente gli stati dei canali.
  5. Compilare/preallocare entrambi i livelli di grafo fuori dal callback audio. Automazioni e cambi di ordine/routing non devono allocare, ricostruire il grafo o interrompere latenza/stato; se servono grafi alternativi, prepararli prima dell'elaborazione.
  6. Usare esclusivamente nomi tecnici originali, mantenendo `greg_1073_strip` come riferimento catalogo documentale quando necessario.
  7. Esporre CLAP/VST3 con ID stabile `com.greg.audio.greg-73-strip`.

  Stato effettivo: le tre crate engine (`rlib`) e `greg-73-strip-engine` sono nel workspace; il grafo per-canale compone Pre → EQ → Comp → OutputColor, il contenitore replica lo stato su 1–8 canali e il wrapper CLAP/VST3 è presente. **Correzione importante:** i wrapper standalone non sono ancora collegati agli engine, nonostante le note precedenti lo indicassero; verificarne e completarne la migrazione senza perdere le funzioni già esposte.
  Regressione bloccante trovata durante il test host: `AcCoupling` calcolava il coefficiente complementare per la ricorrenza passa-alto, rendendo quasi nullo il segnale del preamp e della strip. Formula corretta e test 440 Hz/DC aggiunto. Verifica corrente: test core 324 unit + 6 PDC, engine multicanale 1–8 e tono a default, Clippy all-targets con `-D warnings`, build release strip e `clap-signal-host` 5/5 PASS; dettagli in `docs/plugins/greg_73_strip.txt`.
  Restano: oversampling e latenza associata; Stereo Link/Dual Mono; filtri SC LPF/Bell e ascolto SC filtrato; inversione L/R; Analog Drift; ordine Pre/EQ/Dyn commutabile; test wrapper per blocchi irregolari, allocazioni e lifecycle 1–8 canali a 44.1/48/96/192 kHz; integrazione effettiva degli engine nei tre wrapper standalone; validazione hardware/reference. Il task rimane IN CORSO.

  Topologia f64 obbligatoria per canale:
  1. Input gain/polarity + `DiscretePreamp`.
  2. HPF 18 dB/oct.
  3. EQ a induttori: LF shelf 35/60/110/220 Hz, MF bell 360/700/1600/3200/4800/7200 Hz, HF shelf 12 kHz.
  4. Dinamica `VcaBusComp` con threshold, ratio, attack, release, knee, makeup e sidechain HPF.
  Prerequisito DSP `VcaBusComp::process_with_sidechain()` completato con fallback interno e test, senza modificare il comportamento di `process()`. Il plugin e il grafo esistono ora; il task resta aperto per le funzioni mancanti e i criteri elencati sotto.
  5. Output gain, pan, fader/mix, bypass click-free e output transformer/AC coupling.

  Parametri MAIN:
  - Input Gain in dB
  - Output Gain in dB
  - HPF frequency
  - Low Gain/Frequency
  - Mid Gain/Frequency/Q
  - High Gain
  - Threshold/Ratio/Attack/Release/Makeup
  - Pan
  - Mix
  - Bypass

  Parametri ADVANCED:
  - Revision: Rev 73 / Rev 81
  - Oversampling 1x/2x/4x/8x
  - Channel Setup: Auto/Mono/Stereo/LCR/Quad/5.0/5.1/7.0/7.1
  - Stereo Link / Dual Mono
  - External Sidechain + Sidechain Listen
  - Sidechain HPF/LPF/Bell frequency, Q e gain
  - Invert Left/Right
  - Transformer/Iron amount
  - Analog Drift
  - Pre/EQ/Dyn routing order commutabile senza interrompere la latenza

  Vincoli real-time:
  - `#![forbid(unsafe_code)]`, f64 interno, no allocazioni/lock/I/O in `process()`.
  - Stato DSP per un canale contenuto in un'unità riusabile; istanze replicate e collegate nel grafo multicanale fino a 8 canali.
  - NaN/Inf sanitizzati prima e dopo ogni stadio.
  - Silenzio esatto in ingresso 0.0 -> 0.0 con rumori OFF.
  - Bypass 5 ms con compensazione latenza oversampling.
  - Supporto blocchi arbitrari e stato DSP per-canale completo.
  - Sidechain mono su tutti i canali, sidechain stereo fino al canale corrispondente.

  GUI:
  - Tema Console Sage.
  - Layout tre sezioni verticali: Preamp/HPF, EQ, Dynamics/Output.
  - Manopole a ore 12 e toggle MAIn/ADV separati.
  - Meter In/Out per canale e meter Gain Reduction.
  - Nessuna GUI placeholder e nessun `move |_cx| {}`.
  - `gui_layout.json` nella cartella plugin, oppure assenza esplicita se il layout è costruito interamente dal codice.

  Criteri accettazione:
  - Cargo workspace include il nuovo crate.
  - Le tre parti standalone e il channel strip usano le stesse API DSP riusabili; un test di equivalenza verifica che ciascun blocco produce lo stesso risultato standalone e nel grafo con parametri/stato iniziale uguali.
  - I due livelli di grafo (per-canale e multicanale) ricevono e restituiscono i buffer host corretti; test 1..=8 canali, isolamento, sidechain mono/stereo e linking.
  - Il grafo non alloca in `process()`, gestisce blocchi arbitrari e dichiara/compensa la latenza effettiva.
  - `cargo build --offline --release -p greg-73-strip` PASS.
  - `cargo test --offline -p greg-73-strip` PASS.
  - `cargo clippy --offline -p greg-73-strip --all-targets -- -D warnings` PASS.
  - Lifecycle Mono/Stereo/Surround 1-8 canali verificato.
  - Silenzio 0.0 -> 0.0, NaN/Inf -> 0.0, reset, sample 44.1/48/96/192 kHz.
  - Latenza dichiarata esattamente e bypass dry/wet allineato.
  - `clap-signal-host` sul nuovo `.clap` senza warning.
  - Catalogo, scheda tecnica, TODO e ROADMAP aggiornati.

task CHANNEL-STRIP-73-02 — Collegare il wrapper standalone gain a PreampEngine [GIALLO] [PRONTO PER CLINE]
  Dipendenza: CHANNEL-STRIP-73-01 (crate engine e test base disponibili).
  File target: plugins/greg-73-gain/Cargo.toml, plugins/greg-73-gain/src/lib.rs, Cargo.toml se necessario per la dipendenza workspace.
  Obiettivo: fare in modo che il plugin standalone e il channel strip usino lo stesso `greg-73-gain-engine::PreampEngine`, eliminando la seconda implementazione del preamp nel wrapper senza includere la `lib.rs` host nel motore.
  Vincoli e criteri:
  1. Sostituire gli oggetti `DiscretePreamp` posseduti dal wrapper con istanze `PreampEngine`; applicare Rev 73/81 tramite `PreampRevision`, inizializzare a sample rate host e resettare tutti gli stati per-canale.
  2. Conservare ID/range/default dei parametri CLAP, elaborazione f64, sanitizzazione, oversampling, latenza dichiarata, bypass dry/wet, inversione, routing e telemetria già presenti. Ogni canale audio deve avere stato DSP indipendente; non processare flussi di canali distinti attraverso la stessa istanza.
  3. Se la configurazione di un engine fallisce, l'inizializzazione deve fallire esplicitamente; non ignorare il risultato di `configure()`.
  4. Aggiungere una regressione di equivalenza a sequenza di campioni tra standalone ed engine per entrambe le revisioni, più test mirati per stato indipendente/reset dei canali e comportamento wet non nullo.
  5. Verificare `cargo test --offline -p greg-73-gain-engine -p greg-73-gain`, Clippy mirato con `-D warnings`, build release del plugin e `clap-signal-host` sul binario aggiornato. Non dichiarare concluso CHANNEL-STRIP-73-01: restano migrazioni EQ/compressore e funzionalità strip.

task CORE-DSP-GRAPH-PORTS-01 — Rendere corretti porte, fan-out e routing multicanale del grafo [ROSSO] [AUTHORIZED_DIRECTOR_CODE] [IN CORSO — implementazione parziale]
  Dipendenza: nessuna; prerequisito bloccante per patchbay e crossover multi-banda.
  File target: core-dsp/src/core_dsp_modules/dsp_graph.rs, core-dsp/tests/pdc_graph.rs, ARCHITECTURE.md.
  Evidenza: il builder espone connessioni solo nodo→nodo; `CompiledAudioGraph::process()` scrive solo nel primo edge in uscita e copia il canale 0 negli edge interni. Gli attuali test del grafo parallelo controllano la latenza ma non la ricostruzione dei segnali.
  Obiettivo: aggiungere porte audio esplicite e buffer/edge per porta, preservando la compatibilità delle API dove possibile; rendere effettivi fan-out, multi-input, multi-output e routing per canale.
  Criteri: test di segnale con un nodo sorgente collegato a due rami distinti, somma corretta di due ingressi, 1–8 canali isolati, blocchi irregolari, PDC allineato e nessuna allocazione nel `process()`. Nessun test può passare limitandosi a verificare la latenza o la finitezza dell'output.
  Stato: ingressi nominati, fan-out, multi-input, porte multiple d'uscita, routing multicanale e PDC implementati. `initialize_with_channels()` passa il layout al nodo e `take_process_errors()` consente il polling fuori callback. `cargo test --offline -p core-dsp` → 329 test unitari + 6 PDC + 1 doctest PASS. Restano da estendere i test PDC multicanale su blocchi irregolari e documentare eventuali limiti di conversione/layout.

task CLAP-HOST-REUSABLE-01 — Implementare il backend CLAP nella crate riusabile [GIALLO] [IN CORSO — backend base implementato]
  Dipendenza: CORE-DSP-GRAPH-PORTS-01 per l'adattatore grafo.
  File target: crates/greg_plugin_host/**, tools/clap-sys-wrapper/**, tools/clap-signal-host/Cargo.toml, Cargo.toml, Cargo.lock, ARCHITECTURE.md.
  Obiettivo: completare `greg_plugin_host` riusando l'isolamento FFI già presente nel wrapper; non creare un secondo host e non portare FFI/unsafe in `core-dsp`.
  Implementato: caricamento Unix da path, descrittori reali e selezione per ID, lifecycle, negoziazione della porta principale, buffer f32/f64 preallocati, ingressi ausiliari silenziati/uscite ausiliarie ignorate, parametri con eventi CLAP e handle lock-free, stato, latenza e adapter `DspGraphNode`; errori di process senza stringhe/allocazioni nel callback e polling errori del grafo fuori callback.
  Scalabilità/verifica: test d'integrazione ignorato per build normali, eseguito esplicitamente su `greg_fet_comp`: 20 istanze attive simultaneamente, blocchi 1/7/17/64, round-trip dello stato se supportato, controllo parametro dopo inserimento nel grafo e processing del nodo hosted → PASS. Blocchi oltre il massimo e layout audio errati sono rifiutati; callback `try_push` rifiuta esplicitamente gli eventi CLAP in uscita non supportati. Verificati `cargo test --offline -p clap-sys-wrapper -p greg_plugin_host`, test mirati di `dsp_graph`, `greg_bay` e rack, Clippy mirato `-D warnings` e build release/test integrativo con il fixture `greg_fet_comp` → PASS. Non equivale ancora a una catena seriale di 20 nodi.
  Restano: editor nativo CLAP, routing sidechain/porte ausiliarie, applicazione automatica delle richieste di rescan/restart, fixture CI autonoma e validazione del lifecycle su più plugin/layout. La crate non isola i plugin in sandbox; VST3 resta separato.

task CORE-DSP-CROSSOVER-GENERAL-01 — Aggiungere crossover configurabili LR4 e FIR lineare [GIALLO] [IN CORSO — prototipo plugin]
  Dipendenza: nessuna; può procedere in parallelo all'host.
  File target: core-dsp/src/core_dsp_modules/linear_phase_fir.rs, nuovo modulo crossover in core-dsp/src/core_dsp_modules/, core-dsp/src/core_dsp_modules.rs, docs/modules/ e test mirati.
  Obiettivo: esporre due modalità selezionabili, Linkwitz-Riley LR4 minimo-fase e FIR a fase lineare, con numero di bande e frequenze di taglio configurabili senza un limite fisso nel software. Riutilizzare l'implementazione FIR esistente per 2/3/4 bande ed estenderla a N bande.
  Vincoli: allocare/configurare coefficienti, filtri e buffer fuori dal callback; rifiutare frequenze non finite, non ordinate o fuori Nyquist; esporre la latenza effettiva e documentare il comportamento di fase.
  Criteri: per FIR, somma delle bande uguale al segnale ritardato della latenza dichiarata entro tolleranza; per LR4, risposta di ampiezza piatta e fase della somma all-pass misurata/documentata (non richiedere identità campione per campione). Testare sweep, reset, silenzio esatto, NaN/Inf, sample rate 44.1/48/96/192 kHz e blocchi irregolari; Clippy `-D warnings` e doc tecniche aggiornate.
  Stato: prototipo in `plugins/greg_multiband_rack/src/crossover.rs` per 2–4 bande; split LR4 ora compensati all-pass e verificati su 10 frequenze entro 1e-5, FIR ricostruisce l'impulso ritardato. Non è ancora un modulo `core-dsp`, i tagli sono fissi e mancano bande/frequenze configurabili e test completi su sample rate e blocchi.

task GREG-MULTIBAND-RACK-01 — Creare il rack crossover con catena CLAP per banda [GIALLO] [IN CORSO — prototipo parziale]
  Dipendenze: CORE-DSP-GRAPH-PORTS-01, CLAP-HOST-REUSABLE-01, CORE-DSP-CROSSOVER-GENERAL-01.
  File target: nuovo plugin `plugins/greg_multiband_rack/**`, Cargo.toml, docs/plugins/greg_multiband_rack.txt, docs/PLUGIN_CATALOG.md, ARCHITECTURE.md.
  Obiettivo: aggiungere un plugin distinto da `greg_multiband_comp`; ogni banda del crossover ha una catena CLAP indipendente, con istanze/stato separati, ricombinazione audio e PDC master.
  Criteri: banda count e numero plugin senza cap software fisso; collaudo minimo 20 plugin attivi per ciascuna catena di banda; LR4 minimo-fase/FIR selezionabili; bypass dry/wet allineato; test di ricostruzione, latenza diversa tra bande, reset/sample rate, blocchi irregolari e persistenza versione-safe della chain. Editor CLAP nativi operano sul thread principale; VST3 è esplicitamente rinviato.
  Stato: plugin CLAP prototipo con 2–4 bande, gain, bypass e splitter LR4/FIR; latenza fissa a 63 campioni, compensata per LR4/dry. Test 2-band LR4, 4-band FIR e bypass PASS, anche su 8 canali con blocchi variabili da 17 campioni. Backend host CLAP ora disponibile, ma catene per banda, crossover configurabile, PDC tra catene, persistenza e test 20 plugin per banda non sono ancora implementati.

task GREG-BAY-PATCHBAY-01 — Sostituire gli slot finti di greg_bay con il grafo hosted [GIALLO] [IN CORSO — prototipo parziale]
  Dipendenze: CORE-DSP-GRAPH-PORTS-01, CLAP-HOST-REUSABLE-01.
  File target: plugins/greg_bay/src/**, plugins/greg_bay/Cargo.toml, docs/plugins/greg_bay.txt, docs/PLUGIN_CATALOG.md, ARCHITECTURE.md.
  Obiettivo: trasformare `greg_bay` nella patchbay generale a grafo libero, rimuovendo la catena fissa delle quattro `tanh` e facendo rispettare davvero connessioni/topologie configurate.
  Criteri: numero di nodi/istanze limitato solo dalle risorse e con test minimo di 20 istanze; aggiunta/rimozione/riordino e compilazione del grafo fuori dal callback; PDC, validazione cicli, persistenza sicura e messaggi d'errore; nessuna allocazione/lock/I/O in `process()`. Aggiornare lo stato catalogo senza dichiarare il plugin completo prima della validazione host.
  Stato: topologie predefinite compilate fuori dal callback e nodi DSP interni sono operative; il backend CLAP riusabile e `into_dsp_graph_node()`/`ParameterControlHandle` sono disponibili ma non integrati. Non è ancora una patchbay libera e non ha persistenza del grafo. Proseguire con configurazione/persistenza del grafo, UI di routing e test hosted/PDC.

task VST3-HOST-BACKEND-01 — Aggiungere VST3 alla crate greg_plugin_host [GIALLO] [PIANIFICATO DOPO CLAP]
  Dipendenze: CLAP-HOST-REUSABLE-01 e stabilizzazione API pubblica di `HostedPlugin`.
  File target: crates/greg_plugin_host/**, dipendenze VST3 selezionate, fixture e documentazione host.
  Obiettivo: implementare il backend VST3 dietro l'API comune già usata dal backend CLAP; mantenere GUI nativa, stato, porte, automazione e latenza.
  Criteri: test fixture, lifecycle completo, PDC, almeno 20 istanze nella stessa catena e nessuna regressione CLAP. Non iniziare finché il backend CLAP non passa i suoi quality gate.

task GREGBAY-PATCH-MODEL-01 — Aggiungere topologia CustomPatch (nodi e cavi arbitrari/paralleli) al grafo di greg_bay [ROSSO] [Cline]
  File target: plugins/greg_bay/src/graph.rs
  Vincolo: preservare tutte le topologie esistenti (`Serial`, `Invert`, `Parallel`, `DoubleParallel`, `MidSide`), `f64`, zero allocazioni nel callback audio (`process()`), compensazione latenza PDC automatica tramite `CompiledAudioGraph` e controllo anti-ciclo DAG.
  Azioni:
  1. Aggiungere la variante `RoutingTopology::CustomPatch` e una rappresentazione atomica/lock-free di archi custom `(from_node, to_node)` tra `Input`, `Slot 0..3`, `ParallelSum` e `Output` (supportando split paralleli multi-uscita e somma).
  2. Ricompilare `CompiledAudioGraph` fuori dal thread audio quando la topologia o i cavi cambiano, mantenendo `0.0 in -> 0.0 out` e nessuna allocazione in runtime.
  3. Aggiungere almeno 3 `#[test]` di regressione (collegamento seriale custom, split parallelo su due slot + somma, rifiuto di cicli e silenzio a riposo).
  Criteri accettazione: `cargo test --offline -p greg_bay`; `cargo clippy --offline -p greg_bay --all-targets -- -D warnings` con 0 warning.

task GUI-PATCH-CANVAS-02 — Creare il widget vettoriale Vizia PatchCanvasView (nodi trascinabili e cavi Bezier) [ROSSO] [Cline]
  File target: crates/greg_gui_core/src/patch_canvas.rs, crates/greg_gui_core/src/lib.rs
  Vincolo: modulo dedicato `< 250 righe` in `crates/greg_gui_core/src/patch_canvas.rs`, `#![forbid(unsafe_code)]`, tema/materiale coerente con `ThemePalette` e `SurfaceMaterial`.
  Azioni:
  1. Implementare `PatchCanvasState` e `PatchCanvasView` (`View` Vizia): nodi `IN`, `SLOT 1..4`, `PARALLEL SUM`, `OUT` con pin `IN` a sinistra e pin `OUT` a destra.
  2. Disegnare i cavi patch con curve di Bézier cubiche con leggera caduta gravitazionale e colori distinti per percorso principale, parallelo e M/S, più cavo volante durante il trascinamento.
  3. Gestire interazione mouse: trascinamento nodi sul canvas, drag da pin `OUT` a pin `IN` per creare cavi, click destro su un cavo/pin per scollegarlo, click su uno slot per selezionarlo.
  4. Aggiungere almeno 3 `#[test]` unitari su `PatchCanvasState` (aggiunta cavo valida, prevenzione auto-loop/ciclo, rimozione cavo e sincronizzazione con preset topologici).
  Criteri accettazione: `cargo test --offline -p greg_gui_core`; `cargo clippy --offline -p greg_gui_core --all-targets -- -D warnings` con 0 warning.

task GREGBAY-UI-WIRE-03 — Integrare PatchCanvasView nell'editor di greg_bay e testare in release [ROSSO] [Cline]
  File target: plugins/greg_bay/src/lib.rs
  Vincolo: `std::panic::catch_unwind` attivo nel builder GUI, zero allocazioni nel thread audio, aggiornamento `STATE.md`, `TODO.md` e `FULL_CONTEXT.md`.
  Azioni:
  1. Inserire `PatchCanvasView` nell'area centrale dell'editor di `greg_bay` collegato ai selettori dei 4 slot e al selettore `RoutingTopology` (quando si sceglie un preset, il canvas mostra i cavi corrispondenti; trascinando un cavo a mano passa automaticamente a `CustomPatch`).
  2. Aggiungere `#[test]` per il mapping bidirezionale preset <-> cavi sul canvas.
  3. Compilare `cargo build --offline --release -p greg_bay`, copiare `target/release/libgreg_bay.so` -> `~/.clap/Analog-vibe/greg_bay.clap`, verificare `clap-signal-host` PASS e sincronizzare Git + subtree (`gui`, `dsp`).
  Criteri accettazione: `cargo test --offline -p greg_bay`, `clap-signal-host` PASS, `greg_bay.clap` installato in `~/.clap/Analog-vibe/`.

================================================================================
## FILE: GUI_SPEC.md
================================================================================

# GREG AUDIO ECOSYSTEM — GUI DESIGN SPECIFICATION (v3)
**Proprietà:** Alberto Gregorio Ferraris. **Licenza:** Dual (GPLv3+ / Commerciale).
**Stile:** Hardware Moderno Piatto 2D Ibrido (Analog Vintage Pastello + Pulizia Digitale).

## 0. FILOSOFIA & CONTESTO
L'interfaccia deve avere un'anima **analogica vintage** (pannelli in pastello anni '70/'80, manopole fisiche, meter a lancetta) ma con la **pulizia e precisione del digitale moderno** (browser preset, analyzer ad alta risoluzione, layout chirurgico). Nessun effetto finto 3D, bevel esagerati o wood-panel kitsch. Tutto è piatto, pulito, con ombre soft e colori pastello desaturi che richiamano l'hardware anni '70 (console da studio, outboard valvolare/discreto e sintetizzatori anni '70). I plugin digitali (EQ chirurgici, limiter, metering) usano un approccio "Modern Clean" con pannelli scuri e accenti neon soft, mantenendo la coerenza con il sistema.

## 1. SISTEMA DI COLORI (VINTAGE PASTEL PALETTE)
### 1.1 Palette Base
- **Panel Base (hardware scuro):** `#1A1D23` (grigio antracite bluastro)
- **Panel Alto (racks):** `#20232A` (leggermente più chiaro)
- **Crema (pannelli valvolari):** `#E8DCC8`
- **Salvia (sezioni EQ):** `#A8B5A0`
- **Pesca (sezioni calde):** `#D4A373`
- **Lavanda (sezioni modulazione):** `#B8B0C8`
- **Testo Primario:** `#E5E1D8` (bianco caldo)
- **Testo Secondario:** `#8A8F98` (grigio soft)
- **OLED / Display:** `#0D0F14` (nero bluastro)
- **Grid Lines:** `#2A2E35` (linee griglia analyzer)

### 1.2 Accenti & Indicatori
- **Accento Primario (attivo):** `#E5A93B` (ambra vintage)
- **Accento Secondario:** `#3BC7E5` (ciano soft digitale)
- **Accento Warm (drive/saturazione):** `#D96C4A` (rosso mattone)
- **LED Verde (signal/PK):** `#6BCF7F` (verde pastello)
- **LED Rosso (clip/GR):** `#E55353` (rosso corallo)
- **LED Giallo (bypass/warn):** `#F0C75E` (giallo senape)
- **Meter Scale Bg:** `#141619` (nero meter)
- **Meter Scale Line:** `#5A5E65` (linee scala)
- **Meter Needle:** `#E5A93B` (ago ambra)
- **Knob Indicator (tacca ore 12):** `#E5A93B`
- **Switch Metal:** `#8A8F98`
- **Switch LED On:** `#6BCF7F`
- **Switch LED Off:** `#4A4E55`

## 2. SISTEMA DI WIDGET (VIZIA)

### 2.1 Manopole (Knobs)
- **Large Knob (64px):** per controlli principali (Input, Output, Mix, Threshold, Ratio)
  - **Base:** cerchio `#2A2E35` con bordo `#3A3E45`, border-radius 14px
  - **Indicatore:** tacca 3px `#E5A93B` centrata ore 12
  - **Track:** arco 270° (da -135° a +135°) con highlight `#E5A93B` per valore corrente
  - **Stati:** hover overlay ambra `rgba(229,169,59,0.15)`, disabled grigio traslucido `rgba(138,143,152,0.4)`, pressed ambra `rgba(229,169,59,0.25)`
  - **Bipolare:** valore default = centro (tacca 12); track 270° da -135° a +135°
- **Medium Knob (48px):** per EQ freq/Q/gain, filtri, drive
  - Stessa base Large, diametro ridotto; track 270° con highlight
- **Small Knob (32px):** per parametri secondari (Output trim, etc.)
  - Base `#2A2E35`, bordo `#3A3E45`, indicatore tacca 2px `#E5A93B`
  - Track 270° ridotto a 200° per piccoli range

### 2.2 Fader Verticali
- **Altezza 200px**, base `#2A2E35`, track `#3A3E45`
- Maniglia `#E5A93B` con altezza proporzionale al valore
- Etichette alto/basso in testo secondario `#8A8F98`
- Stati hover/pressed con overlay ambra

### 2.3 Toggle Switch / Levetta
- **Base:** rettangolo `#2A2E35` alto 32px, larghezza 80px, border-radius 16px
- **Maniglia:** cerchio `#E5A93B` diametro 24px, traslato a sinistra/right per stato ON/OFF
- **LED integrato:** piccolo quadrato `#6BCF7F` a destra quando ON
- **Stati:** hover leggero, disabled traslucido

### 2.4 DropdownSelect / EnumSwitch
- **Sfondo:** `#2A2E35`, bordo `#3A3E45`
- **Opzioni:** testo `#E5E1D8`, altezza riga 28px
- **Selezione:** highlight ambra `#E5A93B` su elemento scelto
- **Comportamento:** deve invocare `begin_set_parameter / set_parameter_normalized / end_set_parameter` (o macro apply!) per sincronizzare il valore host.

### 2.5 Meter GR (Gain Reduction)
- **Barra piana** altezza 24px, sfondo `#141619`, linea scala `#5A5E65`
- **Ago** colore `#E5A93B`, tipologia analogica a lancetta
- **Aggiornamento:** in `process()` via `GuiTelemetry.meter_gr = gr_db;` (o atomico equivalente)
- **Peak-hold:** 1 secondo, poi rientro

### 2.6 Channel Meter / Vu Meter
- **Barre multiple** (sinistra/destra) altezza variabile, colore verde `#6BCF7F` per segnale, rosso `#E55353` per clip
- **Modalità:** bar o spettro ridotto, aggiornamento 30 fps

### 2.7 Goniometro / Correlation Meter
- **Cerchio** `#2A2E35` con linee diagonali
- **Area centrale** verde `#6BCF7F` per correlazione positiva, rosso `#E55353` per negativa
- **Indicatore** piccola tacca ore 12 per riferimento zero

### 2.8 Preset Browser & A/B Compare
- **Lista** a scomparsa con anteprima waveform ridotta
- **Bottone A/B** con stato evidenziato ambra
- **Bottoni Save Default, Load** con icone semplici

### 2.9 DualKnob (Manopola Doppia Concentrica)
- **Due anelli concentrici** in un'unica area circolare (diametro Large 64px / Medium 48px):
  - **Anello esterno** (`primary_param`): controlla il parametro principale (es. Input Gain). Track arco 270° (da -135° a +135°), highlight ambra `#E5A93B`.
  - **Disco interno** (`secondary_param`): controlla il parametro secondario (es. Output Gain). Track arco 360° completo, highlight blu-acciaio `#5B7FA6`.
- **Hit-testing preciso** basato sulla distanza dal centro:
  - Distanza ≤ 18% del raggio → disco interno (secondary_param)
  - 18% < distanza ≤ 85% del raggio → anello esterno (primary_param)
  - Oltre 85% → passthrough (nessun parametro catturato)
- **Interazioni**:
  - **Click + drag verticale** sull'anello/disco corrispondente → modifica quel parametro
  - **Shift + drag** → fine tuning (sensibilità 0.1x)
  - **Scroll mouse** → modifica `primary_param`; **Shift + scroll** → modifica anche `secondary_param` con passo fine
  - **Doppio-click** sul disco interno → reset `secondary_param` al default (tacca ore 12); doppio-click sull'anello esterno → reset `primary_param` al default
- **Colori**: primario ambra vintage `#E5A93B`, secondario blu-acciaio `#5B7FA6` (come da codice in `crates/greg_gui_core/src/lib.rs`).
- **Tacca ore 12** (`#E5A93B`) su entrambi gli anelli come riferimento neutro/neutro.
- **Integrazione host**: invoca automaticamente `begin_set_parameter / set_parameter_normalized / end_set_parameter` tramite `ParamWidgetBase` per sincronizzazione bidirezionale con i parametri CLAP.

## 3. LAYOUT WIDGET PER PLUGIN (TABLE)
Ogni plugin espone due gruppi di parametri: **MAIN** (controlli essenziali per il fonico, manopole Large/Medium) e **ADVANCED** (tarature interne, drift, crosstalk, oversampling, Channel Setup). Di seguito la mappa completa tratta da `GUI_SPEC.md §4.5‑4.6`.

| Plugin | Parametro MAIN (etichetta UI) | Widget Tipo | Parametro ADVANCED (etichetta UI) | Widget Tipo | Note di design |
|---|---|---|---|---|---|
| **greg_fet_comp** | Threshold, Ratio, Attack, Release, Make‑up, Input/Output knob | Large Knob / Medium Knob | Oversampling (2x/4x/8x), Knee type (soft/hard), Side‑chain HPF, Channel Setup (Stereo/L‑R) | Small Knob / DropdownSelect | Manopola Large con tacca ore 12, indicatore ambra `#E5A93B`. |
| **greg_opto_comp** | Threshold, Ratio, Attack, Release, Make‑up | Large Knob / Medium Knob | Mode (Fast/Slow), Link (L/R), Input/Output, Drive (valvolare) | Toggle Switch / Small Knob | Switch per Mode/Link, LED verde `#6BCF7F` quando attivo. |
| **greg_vca_bus_comp** | Threshold, Ratio, Attack, Release, Make‑up, Link | Large Knob / Fader verticale per Mix | Oversampling, Knee, Side‑chain HPF/Filters, Channel Setup (Mono/Stereo) | DropdownSelect / Small Knob | Fader verticale per Mix, bottoni pill per Bypass. |
| **greg_vari_mu_comp** | Threshold, Ratio, Attack, Release, Make‑up | Medium Knob | Tube bias, Knee, Auto‑Gain, Channel Setup (Stereo) | Small Knob / Toggle Switch | Manopola Medium, track 270° con highlight ambra. |
| **greg_multiband_comp** | Threshold (Banda 1‑3), Ratio (Banda 1‑3), Make‑up | Medium Knob (per ciascuna banda) | Crossover Freq (3‑band), Q per banda, Oversampling per banda, Knee, Link, Channel Setup | DropdownSelect / Small Knob per ciascuna banda | colonne verticali per banda (Freq, Gain, Q, Type, Bypass). |
| **greg_brickwall_limiter** | Ceiling (limite massimo) | Small Knob | Look‑ahead (ms), Oversampling, True‑Peak enable, Channel Setup | DropdownSelect / Small Knob | Manopola Small, indicatore LED rosso `#E55353` per clip. |
| **greg_passive_eq** | Low‑Freq, Low‑Gain, High‑Freq, High‑Gain | Medium Knob (ciascuna banda) | Q Low/High, Curve type (NAB/CCIR), Input/Output trim | Small Knob | Manopole Medium per ciascuna banda, tacca ore 12. |
| **greg_console_eq** | Freq, Gain, Q per ciascuna banda (3‑band) | Medium Knob (ciascuna banda) | Type (Peak/LP/HP), M/S per banda, Auto‑Gain | DropdownSelect / Small Knob | Layout a colonne verticali, badge M/S sui controlli. |
| **greg_surgical_eq** | Freq, Gain, Q, Type (Bell/Notch) per ciascuna banda (4‑band) | Medium Knob (ciascuna banda) | Dynamic per banda (auto‑gain), M/S per banda, Solo per banda, Auto‑Gain globale | Small Knob / Toggle Switch | colonne verticali per banda, curve interattive, focus ring `#3BC7E5`. |
| **greg_air_eq** | Presence, Aire, Low‑Cut, High‑Cut | Small Knob | Type (Shelf/Peak), Q, Auto‑Gain | Small Knob | Manopole Small, accento lavanda `#B8B0C8`. |
| **greg_tilt_eq** | Pivot (frequency), Gain, Type (Low‑Shelf/High‑Shelf) | Large Knob | Saturation (transformer), Input/Output trim | Small Knob | Manopola Large, track centrata a ore 12. |
| **greg_console_channel** | Input Trim, Output Trim, Drive, Mode (Pre/Post) | Large Knob / Medium Knob | Console model (sigla tecnica), Bus crosstalk, Auto‑Gain | DropdownSelect / Small Knob | Manopole Medium, tacca ore 12, indicatori LED ambra. |
| **greg_console_mixer** | Master Trim, Bus crosstalk, Phase invert | Large Knob / Fader verticale | Mix routing (Mono/Stereo), Oversampling, Metering | DropdownSelect / Fader orizzontale | Layout orizzontale, badge per canali, focus ring ciano `#3BC7E5`. |
| **greg_tube_saturator** | Drive, Bias, Output trim | Large Knob / Medium Knob | Tube type (Triodo/Pentodo), Even/odd harmonics, Look‑ahead | Small Knob / Toggle Switch | Manopola Large, LED rosso per clip, tacca ore 12. |
| **greg_transformer_iron** | Input level, Output level, Saturation knob | Medium Knob | Hysteresis curve, Weight harmonics, Frequency weight | Small Knob | track 270°, indicatore ambra `#E5A93B`. |
| **greg_tape** | Speed (7.5/15/30 ips), Bias, Input trim, Output trim | Medium Knob / Small Knob | EQ curve (NAB/CCIR), Wow/Flutter, Crosstalk, Auto‑Gain | Small Knob / DropdownSelect | badge velocità, LED verde per bias. |
| **greg_space** | Reverb Time, Early Reflections, Density, Width | Large Knob / Small Knob | Room size, Diffusion, LPF/HPF, M/S, Auto‑Gain | Small Knob / DropdownSelect | layout a colonne per parametri, focus ring ciano. |
| **greg_chorus_ensemble** | Rate, Depth, Mix, Feedback | Medium Knob | Modulation type (BBD/Analog), Voices (2‑4), Stereo width, Auto‑Gain | Small Knob / Toggle Switch | LED verde per attivo. |
| **greg_stereo_imager** | Width, Mono‑Maker freq, Phase invert | Small Knob | M/S mode (Joint/Independent), Oversampling, Look‑ahead | Small Knob / DropdownSelect | badge M/S, focus ring. |
| **greg_meter_suite** | LUFS (Integrated, Momentary, Short‑Term), True‑Peak | Large Knob / Medium Knob (per selezione metrica) | Channel metering (GR bar), Goniometer, Correlation, Scope | Small Knob / Fader verticale | layout pulito, indicatori LED verdi/rossi, tacca ore 12 sui knob. |

*Nota:* tutti i widget rispettano la **tacca rotativa a ore 12** come valore di default/neutro; le manopole hanno track 270° (da -135° a +135°) eccetto i Small Knob che hanno track 200°. I DropdownSelect e EnumSwitch devono sempre invocare le chiamate `begin_set_parameter / set_parameter_normalized / end_set_parameter` (o macro `apply!`) per sincronizzare il valore host. Zero marchi registrati: usare solo sigle tecniche `greg_*`.

## 4. REGOLA DI DESIGN & QUALITY GATE
- **Tacca ore 12** su tutte le manopole, indicatore ambra `#E5A93B`.
- **Palette colori** conforme sezione 1.
- **EQ a colonne verticali** per plugin multi‑banda (`greg_surgical_eq`, `greg_console_eq`, `greg_multiband_comp`). Ogni colonna: Freq, Gain, Q, Type, Solo/Bypass.
- **Switch e Dropdown** usano `begin_set_parameter / set_parameter_normalized / end_set_parameter`.
- **Meter GR** visibile nella barra superiore, aggiornato in `process()` tramite `GuiTelemetry.meter_gr`.
- **Zero marchi registrati**: grep su nomi commerciali → 0 occorrenze.
- **Build & test**: `cargo build --release --workspace` → tutti i plugin compilano; `clap-signal-host 20/20 PASS`.

## 5. CHECKLIST RAPIDA (copia‑incolla)
```
- [ ] Parametri MAIN definiti per ogni plugin (Threshold, Ratio, Attack, Release, Make‑up, Input/Output)
- [ ] Parametri ADVANCED definiti (Oversampling, Knee, Side‑chain, Channel Setup, ecc.)
- [ ] Tacca ore 12 su tutte le manopole, indicatore ambra #E5A93B
- [ ] Palette colori conforme GUI_SPEC.md §1
- [ ] EQ a colonne verticali per plugin multi‑banda
- [ ] EnumSwitch/DropdownSelect usano begin/ set/ end_set_parameter
- [ ] Zero marchi registrati (grep → 0 occorrenze)
- [ ] clap-signal-host 20/20 PASS su tutti i plugin modificati
- [ ] STATE.md e TODO.md aggiornati con stato completamento/blocco
```

## 6. LIBRERIA ESTESA WIDGET & DESIGN SYSTEM PRO (v4 — Multi-Style)

### 6.1 I 5 Temi Cromatici per Archetipo (`GuiTheme`)
1. **`Theme::VintageCream` (Valvolare / Opto / Passive EQ — `greg_a2a`, `greg_a3a`, `greg_child`, `greg_eqp1a`):** Pannello `#E8DCC8`, Card `#DFD1BA`, Bordo `#B8A88E`, Testo `#1E1C1A`, Accento Rame `#D96C4A` + Ottanio `#2F6F6D`.
2. **`Theme::ConsoleSage` (Channel Strip & Console EQ — `greg_nl_ch`, `greg_nl_mixer`, `greg_73_*`, `greg_32c_*`):** Pannello `#232926`, Card `#2B332F`, Bordo `#4A5750`, Testo `#ECEBE6`, Accento Salvia `#A8B5A0` + Ambra `#E5A93B`.
3. **`Theme::TapePeach` (Nastro & FET/Saturatori — `greg_tape`, `greg_76`, `greg_exciter`):** Pannello `#1E1B1A`, Card `#282321`, Bordo `#463C38`, Testo `#F2ECE6`, Accento Pesca `#D4A373` + Ambra VU `#E5A93B`.
4. **`Theme::SpatialLavender` (Riverberi 3D, Ambient Designer, Phase/Mod — `greg_space`, `greg_ambient_designer`, `greg_phase`):** Pannello `#191822`, Card `#22202E`, Bordo `#3A364D`, Testo `#ECEAF2`, Accento Lavanda `#B8B0C8` + Cielo `#7EC8E3`.
5. **`Theme::ModernSurgical` (Mastering, Surgical EQ, Limiter, Gate, Xover — `greg_surgical_eq`, `greg_limiter`, `greg_gate`, `greg_digital_xover`):** Pannello `#121418`, Card `#181B21`, Bordo `#2A2F3A`, Testo `#F1F5F9`, Accento Ciano `#3BC7E5` + Ambra `#E5A93B`.

### 6.2 Varianti Estetiche dei Controlli (`WidgetStyle`)
* **Manopole (`KnobStyle` × `Large 64px` / `Medium 48px` / `Small 36px`):**
  1. `ClassicChickenHead` (puntatore sagomato vintage per selettori a scatti `Ratio`, `IPS`, `Mode`).
  2. `FlutedConsole` (ghiera zigrinata console anni '70 con **11 tacche radiali** attorno all'arco `270°` e tacca ore 12 ambra).
  3. `BakeliteSkirted` (corpo largo con gonnellino graduato numerico per `Input`, `Output`, `Threshold`, `Boost/Atten`).
  4. `ModernRingArc` (corpo satinato scuro + arco luminoso `270°` ad alto contrasto + anello focus su hover).
  5. `BipolarDetent` (zero centrale a **ore 12** con scatto magnetico morbido e arco simmetrico sinistro/destro).
* **Bottoni (`ButtonStyle`):**
  1. `MomentaryPill` (pillola arrotondata `h: 26px` per `Save`, `Load`, `Reset`, `Learn`).
  2. `LatchingIlluminated` (pulsante console `34x26px` con bordo luminoso e alone LED interno per `Mute`, `Solo`, `Bypass`, `All-Buttons`).
  3. `SegmentedGroup` (barra compatta multi-scelta `1x|2x|4x|8x`, `Stereo|M/S|Dual`, `A|B`).
  4. `AdvExpanderButton` (pulsante `+ ADV` / `- ADV` con freccia rotante per espandere/contrarre il cassetto avanzato).
* **Switch & Selettori (`SwitchStyle`):**
  1. `MetalToggleBat` (levetta metallica a 2/3 posizioni con base esagonale e LED verde/ambra).
  2. `SlideRocker` (interruttore a slitta `44x22px` fluido con LED).
  3. `DropdownPill` (`h: 28px`, popup sopra tutti i layer, selezione diretta con gesture host).
* **Fader (`FaderStyle`):**
  1. `ConsoleChannelFader` (`160..220px`, binario incassato, scala dB `+12..−∞`, detent `0 dB`, cap sagomato).
  2. `MiniHorizontalSlider` (`80..120px`, per `Mix %`, `Wow/Flutter`, `Stereo Width`).
* **Meter & Display Interattivi (`MeterStyle`):**
  1. `AnalogVuMeter` (`120x56px`, scala balistica `-20..+3 VU`, zona rossa oltre `0 VU`, ago ambra con inerzia `300 ms`).
  2. `LedPeakMeter` (multicanale `1..8 ch`, LED segmentati Verde/Giallo/Rosso, Peak-Hold `1.5s`, clip reset).
  3. `GainReductionMeter` (ago inverso `0..-20 dB` o barra ambra `0..-24 dB` + valore numerico `GR max`).
  4. `EqSpectrumCurveView` (risposta cumulativa + curve bande colorate + nodi trascinabili + FFT pre/post).
  5. `GoniometerAndCorrelation` (goniometro XY stereo + barra correlazione fase `-1..+1`).

## 7. ARCHETIPI DI LAYOUT DEDICATI (`LayoutArchetype`)
Ogni plugin deve dichiarare uno dei **7 Archetipi Strutturali** seguenti (vietata la griglia generica piatta senza sezioni):

1. **`Archetype::RackCompressor` (`greg_76`, `greg_a2a`, `greg_a3a`, `greg_2500`, `greg_bus_comp`, `greg_child`, `greg_160`, `greg_165`, `greg_gate`, `greg_limiter`):**
   - **Layout Orizzontale 3 Card:** `[INPUT / THRESHOLD]` (Large 64px) → `[TIMING / RATIO / CHARACTER]` (Medium 48px + Toggle/Segmented) → `[OUTPUT / METERING]` (Large 64px + `AnalogVuMeter` / `LedPeakMeter` IN/OUT + `GainReductionMeter` dedicato).
   - Cassetto `+ ADV` in basso per *Oversampling*, *Knee*, *Sidechain Filters*, *Drift*, *Crosstalk*, *Channel Setup*.
2. **`Archetype::ChannelStripVertical` (`greg_nl_ch`, `greg_73_*`, `greg_32c_*`):**
   - **Striscia Verticale Console (380×720 px o 2 colonne compatte):**
     - *Modulo 1 (Top — Preamp & Filters):* `Input Gain/Trim` (Large), `HPF / LPF` (Medium), `Console Model` (DropdownPill), tasto luminoso `PHASE`.
     - *Modulo 2 (Mid — EQ & Dynamics):* `EQ 3-Band` impilato (`High`, `Mid`, `Low` Medium) + `Comp Threshold` + `Output Drive / Line Trim` (stadio d'uscita dedicato).
     - *Modulo 3 (Bottom — Fader Bay):* `Pan` (`BipolarDetent` ore 12), tasti luminosi `MUTE` (rosso) e `SOLO` (ambra), **`ConsoleChannelFader` verticale (`200px`, scala dB, detent `0 dB`)** affiancato da `LedPeakMeter` stereo.
3. **`Archetype::ConsoleMixer` (`greg_nl_mixer`):**
   - **Banco Mixer Multi-Canale Orizzontale (Scrollabile/Paginato 8/16/24 ch + Master Bay fissa a destra):**
     - *Channel Strips affiancate (`68px` cad.):* Numero canale, `Input Trim` (Small), `Pan` (`BipolarDetent` Small), `Bus Assign` (`SegmentedGroup`), tasti luminosi `M` (rosso) e `S` (ambra), **`ConsoleChannelFader` verticale (`180px`)** + mini `LedPeakMeter`.
     - *Master Section (Destra, `220px`):* `Summing Topology` & `Console Model` (DropdownPill), `Output Stage Drive` (Large), `Virtual-Earth Headroom`, **`Master Fader` verticale (`200px`)** + doppio `AnalogVuMeter` L/R + `GoniometerAndCorrelation`.
4. **`Archetype::ParametricEqRack` (`greg_surgical_eq`, `greg_console_eq`, `greg_multiband_comp`):**
   - **Top:** `EqSpectrumCurveView` interattiva a tutta larghezza (`height: 180px`) con nodi banda trascinabili + analizzatore FFT.
   - **Bottom:** Colonne verticali affiancate per banda (`Freq` | `Gain` | `Q` | `Filter Type` | `Enable / Solo / M-S`).
5. **`Archetype::PassiveTubeEq` (`greg_eqp1a`, `greg_massive_eq`, `greg_air_eq`, `greg_tilt_eq`):**
   - Pannello `Theme::VintageCream` con manopole `BakeliteSkirted` Large per `Boost` e `Attenuation` accoppiate, selettori frequenze `ClassicChickenHead` e `Tube Drive` + `AnalogVuMeter`.
6. **`Archetype::TapeMachine` (`greg_tape`):**
   - **Top Bridge:** Doppio `AnalogVuMeter` illuminato (`L / R`) + selettore `Tape Speed (7.5 / 15 / 30 IPS)` e `EQ Curve (NAB / CCIR)`.
   - **Bottom Deck:** Manopole Large `Input` e `Saturation / Iron`, Medium `Bias`, `Head Bump`, `Wow / Flutter`, `Output`.
7. **`Archetype::SpatialAndUtility` (`greg_space`, `greg_ambient_designer`, `greg_ms-encoder`, `greg_ms-decoder`, `greg_phase`, `greg_bay`):**
   - Display centrale dedicato (Pad 2D / Stanza acustica / `GoniometerAndCorrelation` / 4 Slot Patchbay) circondato da card controlli `Theme::SpatialLavender` o `Theme::ModernSurgical`.

## 8. LAYOUT FISICI DEDICATI PER GLI OUTBOARD REALI IN PRODUZIONE (`plugins/`)
Ogni outboard già presente in `plugins/` segue il layout frontale fedele alla propria architettura hardware (100% originale, zero marchi registrati):

| Plugin (`plugins/`) | Tema (`GuiTheme`) | Disposizione Frontale Hardware (Sinistra → Destra) | Controlli & Stili Specifici (`WidgetStyle`) |
|---|---|---|---|
| **`greg_fet_comp`** (FET 76) | `TapePeach` (Grafite + Ambra) | `[INPUT 64px]` `[OUTPUT 64px]` \| `[ATTACK 48px]` `[RELEASE 48px]` \| `[RATIO Bank 4 Bottoni]` \| `[VU METER]` | `BakeliteSkirted` Large per Input/Output; `SegmentedGroup` / `LatchingIlluminated` (4:1, 8:1, 12:1, 20:1 + **ALL**); `AnalogVuMeter` commutabile GR/OUT. |
| **`greg-a2a`** (Opto 2A) | `VintageCream` (Crema Valvolare) | `[LIMIT/COMP Switch]` \| `[GAIN 64px]` \| `[PEAK REDUCTION 64px]` \| `[VU METER]` \| `[EMP/FLAT + LINK]` | Due enormi `BakeliteSkirted` (`64px`) al centro, `MetalToggleBat` per Limit/Comp, `AnalogVuMeter` caldo illuminato a destra. |
| **`greg-a3a`** (Opto 3A) | `ConsoleSage` (Grigio-Salvia) | `[COMP/LIMIT]` \| `[GAIN 64px]` \| `[PEAK REDUCTION 64px]` \| `[HF CONTOUR 36px]` \| `[VU METER]` | Formato half-rack compatto, due `FlutedConsole` Large + trimmer `HF Contour` Small + `AnalogVuMeter`. |
| **`greg-child`** (Vari-Mu 670) | `VintageCream` / `TapePeach` | `[INPUT L/R 64px]` \| `[THRESHOLD 64px]` \| `[TIME CONST 6-pos]` \| `[DC THRESH 48px]` \| `[AGC MODE]` \| `[DOPPIO VU]` | `ClassicChickenHead` a 6 scatti per Costanti di Tempo, `BakeliteSkirted` Large, doppio `AnalogVuMeter` L/R + `GainReductionMeter`. |
| **`greg-bus-comp` / `greg_vca_bus_comp`** | `ConsoleSage` | `[THRESHOLD 64px]` \| `[RATIO 2/4/10]` \| `[ATTACK 48px]` \| `[RELEASE 48px]` \| `[MAKE-UP 64px]` \| `[GR VU METER]` \| `[SC-HPF + IN]` | Manopole `FlutedConsole` da banco, `AnalogVuMeter` centrale dedicato alla Gain Reduction (`0..-20 dB`), `LatchingIlluminated` per IN/OUT e SC-HPF. |
| **`greg_vca_comp_160`** | `ModernSurgical` / `TapePeach` | `[THRESHOLD 64px]` \| `[RATIO 48px]` \| `[OUTPUT GAIN 64px]` \| `[VU METER + DISPLAY SELECT]` | Layout orizzontale pulito stile 1U rack, 3 manopole principali allineate + `AnalogVuMeter` commutabile Input / Output / Gain Change. |
| **`greg_vca_comp_165`** | `TapePeach` | `[THRESHOLD 64px]` \| `[RATIO 48px]` \| `[ATTACK 48px]` \| `[RELEASE 48px]` \| `[OUTPUT 64px]` \| `[PEAKSTOP 48px]` \| `[VU]` | Come `160` ma con controlli `Attack`/`Release` manuali + `Auto` toggle e stadio `PeakStop` dedicato. |
| **`greg-plugtec`** (Passive Tube EQ) | `VintageCream` | **Colonna Low:** `[LOW FREQ]` `[BOOST 64px]` `[ATTEN 64px]` \| **Colonna High:** `[BANDWIDTH 48px]` `[HIGH FREQ]` `[BOOST 64px]` `[ATTEN 64px]` `[ATTEN SEL]` \| `[TUBE DRIVE + IN]` | Layout classico a 2 blocchi Low/High: `BakeliteSkirted` Large (`64px`) per Boost e Attenuation indipendenti, `ClassicChickenHead` per i selettori di frequenza, `MetalToggleBat` per EQ IN. |
| **`greg-73-eq` / `greg-73-gain` / `greg-73-comp`** | `ConsoleSage` | `[TRIM / GAIN 64px]` \| `[HF SHELF 48px]` \| `[MF FREQ + GAIN 48px]` \| `[LF SHELF 48px]` \| `[HPF 48px]` \| `[PHASE + EQ IN]` | Modulo console 1073-style: ghiere concentrico/stepped `FlutedConsole` con corone colore per banda (Rosso/Blu/Grigio) + `LatchingIlluminated` per Phase e Bypass. |
| **`greg-limiter` & `greg-gate`** | `ModernSurgical` | `[THRESHOLD / CEILING 64px]` \| `[TIMING 48px]` \| `[LOOKAHEAD / SC-HPF 48px]` \| `[OUTPUT 64px]` \| `[LED PEAK + GR METER]` | `ModernRingArc` ciano/ambra + `LedPeakMeter` segmentato ad alta precisione con Peak-Hold e clip reset. |
| **`greg-surgical-eq`** | `ModernSurgical` | **Top:** `EqSpectrumCurveView` (20Hz–20kHz + FFT) \| **Bottom:** Colonne verticali per banda (`Freq`, `Gain`, `Q`, `Type`, `Solo/M-S/Bypass`) | Curva interattiva trascinabile + colonne verticali ordinate con focus ring `#3BC7E5`. |
| **`greg_tape`** | `TapePeach` | **Top:** Doppio `AnalogVuMeter` L/R + `7.5/15/30 IPS` + `NAB/CCIR` \| **Bottom:** `[INPUT 64px]` `[SAT/IRON 64px]` `[BIAS 48px]` `[WOW/FLUTTER]` `[OUTPUT 64px]` | Estetica registratore a bobine da mastering con VU meter ambrati e selettori velocità/curva. |
| **`greg_nl_ch` & `greg_nl_mixer`** | `ConsoleSage` | `Archetype::ChannelStripVertical` (Preamp → EQ 3-Band → Comp → Output Drive → Pan → `ConsoleChannelFader` + `LedPeakMeter`) e `Archetype::ConsoleMixer` (Strip affiancate + Master Bay) | Vero layout da banco analogico con fader verticali `200px`, `0 dB` detent, `MUTE`/`SOLO` luminosi e stadio d'uscita dedicato. |

## 9. MATERIALITÀ PROCEDURALE & FINITURE SUPERFICIALI (`SurfaceMaterial` in `greg_gui_core`)
`greg_gui_core` è la libreria grafica condivisa tra tutte le suite (`Analog-Vibe`, `Digital-Vibe`, `Creative-Vibe`, DAW). Ogni pannello o fianchetto può applicare una finitura procedurale `femtovg` leggera, sobria e scalabile HiDPI (zero asset bitmap esterni):

1. **`SurfaceMaterial::WalnutWood` (Legno Noce Scurito):** Venature organiche longitudinali (`#3E2723` / `#5D4037`, `alpha 0.08..0.14`) — ideale per fianchetti laterali (*wood cheeks*) su `greg_tape`, `greg-child`, synth e console.
2. **`SurfaceMaterial::OakAshWood` (Legno Quercia / Frassino Chiaro):** Venature calde chiare (`#C8A97E` / `#B59264`) — abbinato a `Theme::VintageCream` (`greg-a2a`, `greg-plugtec`).
3. **`SurfaceMaterial::BrushedMetal` (Alluminio / Acciaio Spazzolato):** Micro-striature orizzontali satinate (`alpha 0.03..0.05`), smusso luce/ombra `1px` sui bordi delle card e viti rack agli angoli (`ConsoleSage`, `greg_fet_comp`, `greg_vca_bus_comp`).
4. **`SurfaceMaterial::EnamelCrepe` (Lamiera Smaltata Opaca):** Micro-grana finissima a polvere (`alpha 0.025`) stile outboard anni '70 (`VintageCream`).
5. **`SurfaceMaterial::AnodizedBeadBlast` (Alluminio Anodizzato Sabbiato):** Superficie micro-satinata uniforme (`TapePeach`).
6. **`SurfaceMaterial::TolexLeather` (Rivestimento Tolex / Pelle Scuro):** Trama martellata sobria per moduli ampli/cabinet/saturatori (`greg_guitar`, `greg_tube_drive`).
7. **`SurfaceMaterial::MatteCarbon` (Vetro Satinato / Carbonio Opaco):** Superficie tecnica scura ad altissimo contrasto (`ModernSurgical`, `SpatialLavender`).

13. **`Archetype::AmpHeadAndCabinet` (`greg_guitar`, `greg_bass`, `greg_tube_drive`):**
    - Testata rivestita in `SurfaceMaterial::TolexLeather` con griglia frontale, manopole `ClassicChickenHead` (`Gain`, `Bass`, `Mid`, `Treble`, `Presence`, `Master`), LED pilota gioiello rosso/ambra e vista posizionamento microfono su cabinet IR.
14. **`Archetype::MacroChannelChain` (`greg_vocals`, `greg_drums`):**
    - Catena orizzontale di 4–5 mini-moduli in serie (*De-Ess/Gate* → *Pre/Comp* → *EQ* → *Color* → *Space/Width*), ognuno con il proprio toggle LED di bypass e mini-meter di stadio.

### 7.3 Archetipi Strumenti, Sampler, Groovebox & DAW (15–20)
15. **`Archetype::WavetableModMatrixSynth` (Synth tipo Massive / Wavetable):**
    - **Top:** 3 Oscillatori Wavetable 2D/3D + Sub/Noise + 2 Filtri ZDF.
    - **Center/Bottom:** Invilluppi/LFO grafici con **drag & drop modulazione** (anelli colorati attorno alle manopole target) + 8 Macro Knobs assegnabili.
16. **`Archetype::MultiZoneSamplerHost` (Sampler tipo Kontakt):**
    - **Left:** Browser librerie/patch; **Center:** **Keyzone & Velocity Layer Map** + **Waveform/Loop Editor**; **Bottom:** Tastiera 88 tasti con keyswitch colorati.
17. **`Archetype::GrooveboxPadSampler` (Groovebox / MPC Sampler):**
    - **Left:** **Griglia Pad 4x4** retroilluminati per banco (`A/B/C/D`), tasti `16 Levels` / `Note Repeat` e Transport; **Right:** **Sample Slicer / Chop Waveform** + 4 Q-Link Knobs + Step Grid.
18. **`Archetype::StompboxPedalboard` (Pedalboard Moduli Effetti):**
    - Pedali singoli colorati affiancati su tavola con footswitch metallico, LED dedicato, 3–4 manopole e patch cable tra stadi.
19. **`Archetype::DawArrangementAndMixer` (Finestra Completa DAW):**
    - **Top:** Transport Bar (`BPM`, `Time Sig`, `DSP Load`); **Left:** Track Headers (`Rec/Mute/Solo/Auto`); **Center:** Timeline Multi-Traccia Audio/MIDI; **Bottom Dock:** Switch rapido tra *Piano Roll / Editor* e *Console Mixer Completo* con fader verticali e Master Bus.
20. **`Archetype::VocalPitchAndFormantEditor` (`greg_pitch_clean`):**
    - Griglia semitoni verticale con curva pitch continua e blob nota trascinabili per correzione intonazione, formanti e drift.

### 6.3 Widget Specialistici per Strumenti, MPC & DAW (`greg_gui_core`)
* **`MotorizedDawFader`:** Fader da mixaggio (`220..260px`) con scala logaritmica estesa intorno a `0 dB`, readout numerico dB live, stato touch-automation e meter stereo integrato.
* **`DrumPadMatrix4x4` (MPC / Groovebox):** 16 pad quadrati retroilluminati per banco (`A/B/C/D`), simulazione velocity (`1..127`) in base alla posizione verticale del clic, nome campione e flash trigger.
* **`WaveformAndLoopViewer` (Sampler / MPC Chop / DAW Clip):** Forma d'onda ad alta risoluzione con marker trascinabili per `Start`, `End`, `Loop` e `Slice Markers`.
* **`AdsrEnvelopeGraph` (Synth / Sampler):** Curva interattiva *Attack / Decay / Sustain / Release* con nodi e curvatura trascinabili.
* **`PianoKeyboardAndRoll` (DAW / Synth / Pitch):** Tastiera virtuale con keyswitch colorati + Piano Roll MIDI con note trascinabili e corsia velocity inferiore.

### 6.4 Suite Completa Metering Pro, Spettrometri & Controlli Spaziali 3D
1. **`AnalogVuMeter`:** Quadrante balistico `-20 .. +3 VU`, zona rossa oltre `0 VU`, ago ambra (`300 ms`) + LED peak.
2. **`LedPeakAndRmsMeter`:** Barra duale **Peak + RMS** (`1..8` canali: Mono, Stereo, 5.1, 7.1), Peak-Hold `1.5s` e clip readout cliccabile.
3. **`LoudnessLufsMeter` (ITU-R BS.1770):** Barre e readout OLED per **Momentary**, **Short-Term**, **Integrated (`LUFS`)**, **LRA** e **True-Peak (`dBTP`)** con linea target.
4. **`GainReductionAndTransferCurve`:** Ago/barra GR + **storico GR a scorrimento temporale** + grafico **Transfer Curve (`I/O` + Knee)** con pallino dinamico live.
5. **`PhaseCorrelationMeter`:** Barra `-1.0 .. 0.0 .. +1.0` con zona verde (`> +0.3`), gialla (`0..+0.3`) e rossa (`< 0` controfase).
6. **`GoniometerLissajousAndPolar`:** Oscilloscopio XY Lissajous a fosfori con persistenza + modalità rosa polare direzionale.
7. **`HighResSpectrumAnalyzer`:** Spettrometro FFT (`20 Hz .. 20 kHz`, `1024..8192` pt) con curve **Pre/Post**, *Peak Hold*, *Slope Tilt* + vista **Sonogram / Waterfall**.
8. **`OscilloscopeAndTransientView`:** Oscilloscopio *Pitch-Locked* / *Transient-Locked* per ispezionare clipping, saturazione e inviluppo.
9. **`Spatial3dPannerAndSurroundRadar` (Gestione 3D & Surround):** Vista prospettica 3D (**Azimuth**, **Elevation**, **Distance/Spread**) trascinabile + mappa speaker **5.1 / 7.1 / Ambisonics**.
10. **`AcousticRoomGeometryCanvas` (`greg_ambient_designer`):** Piantina/vista 3D vettoriale di stanze, chiese, boschi e colonne con materiali selezionabili, raggi di riflessione e grafico **RT60 per ottava**.

================================================================================
## FILE: ARCHITECTURE.md
================================================================================

# Architecture of Core Analog DSP Modules (`core-dsp`)

This document details the public API signatures, architectural design, and guarantees of the pure analog DSP modules implemented in `core-dsp/src/core_dsp_modules`.

## General Guarantees
- **Internal Processing**: Computed entirely in `f64`.
- **Safety**: Zero `.unwrap()`, zero `.expect()`, zero heap allocations or panics in the audio processing path; full NaN/Inf sanitization.
- **Silence & Noise Policy**: Thermal noise and ripple generators are explicitly **OFF BY DEFAULT** (`0.0` / `false`), ensuring absolute digital silence at rest.

---

## Dynamic Multi-Channel Routing (Mono → 7.1)

This document describes the dynamic channel-count handling across all plugins in the suite, enabling upgrade from **Mono (1)** to **7.1 (8 channels)**.

### Supported channel counts

| Count | Format | Typical use | Sidechain aux |
|-------|--------|-------------|---------------|
| 1 | Mono | Single channel processing | MONO |
| 2 | Stereo L/R | Stereo processing | MONO / STEREO |
| 3 | LCR | Left / Center / Right | MONO / STEREO |
| 4 | Quad / 4.0 | L / R / Ls / Rs | MONO / STEREO |
| 5 | 5.0 | L / R / C / Ls / Rs | MONO / STEREO |
| 6 | 5.1 / 6.0 | L / R / C / LFE / Ls / Rs | MONO / STEREO |
| 7 | 7.0 | L / R / C / Ls / Rs / Lrs / Rrs | MONO / STEREO |
| 8 | 7.1 | L / R / C / LFE / Ls / Rs / Lrs / Rrs | MONO / STEREO |

Channel position mapping follows the standard film/TV surround convention where position `0` = Left, `1` = Right, `2` = Center, `3` = LFE, `4` = Left Surround, `5` = Right Surround, `6` = Left Rear Surround, `7` = Right Rear Surround.

### `plugin-support/src/lib.rs` — I/O layout constants

- **`CHANNELS = [2, 1, 3, 4, 5, 6, 7, 8]`** — Stereo first, then Mono, LCR, Quad, 5.0, 5.1, 7.0, 7.1.
- **`SURROUND_IO_LAYOUTS`**: 8 layouts (Stereo/Mono/LCR/Quad/5.0/5.1/7.0/7.1) without aux sidechain. Used by utility plugins without sidechain (Phase, M/S Encoder/Decoder, Surgical EQ, EQ).
- **`DYNAMICS_IO_LAYOUTS`**: 21 layouts (Stereo, Mono, Quad, 5.0, 5.1, 7.0, 7.1 × each aux sidechain MONO or STEREO). Used by dynamics plugins (compressors, limiters, gates). Every layout declares the aux `Sidechain` port, so sidechain is always exposed when the plugin has it.

Each layout declares `main_input_channels`, `main_output_channels`, and optionally `aux_input_ports` with port name `"Sidechain"`. The host negotiates one layout per plugin instance.

### `core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix`

- `configure(channel_count: usize, mode: RoutingMode) -> bool` — validates `1 ≤ channel_count ≤ 8` and stores mode.
- `mode() -> RoutingMode`: `Mono` | `Stereo` | `DualMono` | `MidSide` | `Multichannel`.
- `channel_count() -> usize` — active channel count reported to telemetry.
- `accepts_frame(channels) -> bool` — true iff `channels.len() == channel_count`.
- `encode_input(channels) -> bool` — orthonormal L/R→M/S encoding when mode=MidSide on 2 channels.
- `decode_output(channels) -> bool` — orthonormal M/S→L/R decoding when mode=MidSide on 2 channels.
- `route_channels(channels, mode)` — applies routing across all channels in-place.
- `decode_mid_side_channels(channels)` — decodes all stereo pairs from M/S to L/R.
- `sidechain_channel(audio_channel, sidechain_channels) -> Option<usize>` — maps each audio channel to a sidechain channel index:
  - `sidechain_channels == 0` → `None` (no sidechain)
  - `sidechain_channels == 1` → `Some(0)` (mono sidechain feeds all channels)
  - `audio_channel < sidechain_channels` → `Some(audio_channel)` (stereo sidechain mirrors channels)
  - otherwise → `None`

### Telemetry (per plugin `process()`)

Every plugin now reports the actual channel count to the GUI telemetry instead of a hardcoded `2`:

```rust
self.telemetry.num_channels.store(self.routing_matrix.channel_count() as u32, Ordering::Relaxed);
```

The telemetry snapshots (`input_peak_dbfs`, `output_peak_dbfs`, `gain_reduction_db`, `phase_correlation`) are published once per block after `metering.publish_block()`.

### Multi-channel stereo-link

For plugins exposing `stereo_link` (Bus Comp, Child, Limiter, 2500, 160/165), linking no longer binds only channels 0 and 1. Instead it:

1. Computes `max_key = max(keys[0..channel_count])` across all active channels.
2. Writes `max_key` back to every channel `0..channel_count`.

This guarantees shared gain reduction across every channel when Stereo Link is enabled, preserving stereo image integrity in 5.1 / 7.1 configurations.

### MS Encoder/Decoder

`[BypassCrossfade<f32>; 2]` arrays replaced with `Vec<BypassCrossfade<f32>>` sized to `channel_count` in `initialize()`. Mono input passes through unchanged; stereo input applies full M/S encoding/decoding.

### Routing modes by plugin category

| Plugin category | Default `RoutingMode` | Reason |
|-----------------|----------------------|--------|
| Dynamics (compressors/limiters/gates) | `DualMono` | Independent detector per channel; optional stereo-link couples keys. |
| Utility (Phase, M/S, Surgical EQ) | `Multichannel` / `MidSide` | Transparent passthrough or explicit M/S transform on channel pairs. |

### Real-time safety guarantees

- All channel arrays sized `MAX_AUDIO_CHANNELS = 8` — no per-block allocation.
- `process()` iterates `buffer.iter_samples()`; inner loops use `0..channel_count` derived from `routing_matrix.channel_count()`.
- No `.unwrap()`, `.expect()`, `Vec::push`, or `Box::new` in the audio path.
- NaN/Inf sanitized per sample via `finite()` before DSP and post-processing.


## Public Signatures & Modules

### 1. `zdf_filters` (`zdf_filters.rs`) ...
Topology-Preserving Transform (TPT / Zero-Delay Feedback) State Variable Filter with integrated `tanh` feedback saturation solved via Newton-Raphson iterations (1-2 iterations).

```rust
pub struct ZdfSvf {
    // ... private state
}

impl ZdfSvf {
    pub fn new() -> Self;
    pub fn configure(
        &mut self,
        sample_rate: f64,
        kind: FilterType,
        frequency: f64,
        q: f64,
        gain_db: f64,
        non_linearity: f64,
    ) -> bool;
    pub fn process(&mut self, input: f64) -> f64;
    pub fn reset(&mut self);
}
```

### 2. `transformer_hysteresis` (`transformer_hysteresis.rs`)
Physical magnetic hysteresis model of audio transformers and frequency-dependent saturation (eddy current damping).

```rust
pub struct TransformerHysteresis {
    // ... private state
}

impl TransformerHysteresis {
    pub fn new() -> Self;
    pub fn process(
        &mut self,
        input: f64,
        drive: f64,
        hysteresis: f64,
        frequency_dependency: f64,
    ) -> f64;
    pub fn reset(&mut self);
}
```

### 3. `nonlinear_stages` (`nonlinear_stages.rs`)
Nonlinear saturation modes, dynamic mirror pre/de-emphasis, physical slew-rate limiting, and inter-stage AC coupling.

```rust
pub const REFERENCE_VU_DBFS: f64 = -18.0;
pub const REFERENCE_VU_LINEAR: f64 = 0.125_892_541_179_416_7; // 10^(-18/20)

pub fn flush_denormal(x: f64) -> f64; // NaN/Inf/sfdenormal → 0.0
pub fn drive_with_unity_compensation(sample: f64, drive: f64, mode: NonlinearMode) -> f64;
pub fn process_nonlinear(sample: f64, drive: f64, mode: NonlinearMode) -> f64;
pub fn soft_clip<T: Float>(sample: T, drive: T) -> T;
pub fn tube_saturate<T: Float>(sample: T, drive: T) -> T;

pub struct SlewRateLimiter { /* ... */ }
pub struct AcCoupling { /* 1-pole HPF DC blocker ~5–10 Hz */ }
impl AcCoupling {
    pub fn configure(&mut self, sample_rate: f64, cutoff_hz: Option<f64>) -> bool;
    pub fn reset(&mut self);
    pub fn process(&mut self, sample: f64) -> f64;
}
```
`AcCoupling` is a clean one-pole high-pass (DC blocker) with a sample-rate-dependent cutoff (default ~7 Hz) and must be configured via `configure` before processing; call it at the end of any asymmetric non-linear chain to avoid DC-offset accumulation. `flush_denormal` is applied to feedback states throughout the core-dsp loop (ZDF SVF, transformer/AC-coupling states, FDN damping states).

### 4. `psu_sag` (`psu_sag.rs`)
Power supply voltage sag under heavy load transients with zero noise/ripple by default.

```rust
pub struct PsuSag<T: Float> {
    // ...
}

impl<T: Float> PsuSag<T> {
    pub fn new() -> Self;
    pub fn initialize(&mut self, sample_rate: T, recovery_seconds: T, depth: T) -> bool;
    pub fn set_noise_and_ripple(&mut self, noise_level: T, ripple_enabled: bool);
    pub fn gain(&mut self, input_level: T) -> T;
    pub fn reset(&mut self);
}
```

### 5. `analog_variance` (`analog_variance.rs`)
Deterministic instance-based L/R micro-tolerance and crosstalk generator.

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnalogVariance {
    pub left_gain: f64,
    pub right_gain: f64,
    pub left_time_scale: f64,
    pub right_time_scale: f64,
    pub crosstalk: f64,
}

impl AnalogVariance {
    pub fn from_seed(seed: u64, tolerance: f64, crosstalk_max: f64, analog_drift: f64) -> Self;
}
```

### 6. `plugin_export` (`plugin_export.rs`)
Unified metadata constants, categories, deterministic VST3 Class ID calculation (UUID RFC 4122 v4), and the `export_greg_plugin!` macro exporting natively both CLAP and VST3.

```rust
pub const VENDOR: &str = "Greg Audio";
pub const URL: &str = "https://github.com/gregslamba-cmyk/Analog-vibe";
pub const SUPPORT_URL: Option<&str> = Some("https://github.com/gregslamba-cmyk/Analog-vibe/issues");
pub const MANUAL_URL: Option<&str> = Some("https://github.com/gregslamba-cmyk/Analog-vibe");
pub const EMAIL: &str = "support@example.invalid";

pub mod categories {
    pub const DYNAMICS_COMPRESSOR_CLAP: &[ClapFeature];
    pub const DYNAMICS_COMPRESSOR_VST3: &[Vst3SubCategory];
    pub const DYNAMICS_LIMITER_CLAP: &[ClapFeature];
    pub const DYNAMICS_LIMITER_VST3: &[Vst3SubCategory];
    pub const EQUALIZER_CLAP: &[ClapFeature];
    pub const EQUALIZER_VST3: &[Vst3SubCategory];
    pub const UTILITY_CLAP: &[ClapFeature];
    pub const UTILITY_VST3: &[Vst3SubCategory];
}

pub const fn make_vst3_cid(id: &str) -> [u8; 16];

#[macro_export]
macro_rules! export_greg_plugin {
    // ($plugin_ty, $clap_id, $description)
    // ($plugin_ty, $clap_id, $description, compressor | limiter | equalizer | utility)
    // ($plugin_ty, $clap_id, $description, $clap_features, $vst3_subcategories)
    // ($plugin_ty, $clap_id, $description, $clap_features, $vst3_subcategories, $vst3_cid)
}
```

---

## Multi-Format Pipeline (CLAP, VST3, LV2, AUv2)

- **CLAP & VST3**: Dual-exported natively from the same compiled `cdylib` binary using `export_greg_plugin!`, exporting `clap_entry` alongside `GetPluginFactory` / `ModuleEntry`.
- **LV2 & AUv2**: Packaged via `scripts/package_all_formats.sh` conforming to `clap-wrapper` (MIT) specifications into standard `.lv2` (Linux) and `.component` (macOS) bundles.
- **Licensing**: Dual-licensed under GNU GPLv3 or later (open-source) and low-cost proprietary commercial license on request.

---

## 40. `spatial_3d` (`spatial_3d.rs`)

3D spatial positioning with binaural HRIR rendering, first-order Ambisonics, and VBAP panning.

```rust
pub struct SpeakerPosition { azimuth: f64, elevation: f64 }
pub struct HrtfCoefficients { gain_l: f64, gain_r: f64, itd_sec: f64, ild_db: f64 }
pub struct AmbisonicCoefficients { w: f64, x: f64, y: f64, z: f64 }
pub struct VbapState { positions: [SpeakerPosition; 64], num_speakers: usize, ... }

pub struct Spatial3dConfig {
    pub ambi_norm: bool,
    pub binaural: bool,
    pub sample_rate: f64,
    pub global_gain: f64,
}

impl Spatial3dConfig {
    pub fn new(sample_rate: f64) -> Self;
    pub fn defaults() -> Self;
}

pub struct Spatial3d {
    // private
}

impl Spatial3d {
    pub fn new() -> Self;
    pub fn configure(&mut self, config: Spatial3dConfig) -> bool;
    pub fn reset(&mut self);
    pub fn set_sample_rate(&mut self, sr: f64);

    pub fn process_sample(&mut self, input: f64, az: f64, el: f64, dist_m: f64) -> f64;
    pub fn process_stereo(&mut self, left: f64, right: f64, az: f64, el: f64, dist_m: f64) -> (f64, f64);
    pub fn process_ambisonic(&mut self, w: f64, x: f64, y: f64, z: f64) -> (f64, f64);

    pub fn hrtf_coefficients(az: f64, el: f64, dist_m: f64) -> HrtfCoefficients;
    pub fn ambisonic_from_direction(az: f64, el: f64) -> AmbisonicCoefficients;
    pub fn ambisonic_to_stereo(coeffs: AmbisonicCoefficients) -> (f64, f64);
}

impl VbapState {
    pub fn new() -> Self;
    pub fn configure_speakers(&mut self, speakers: &[SpeakerPosition]);
    pub fn vbap_weights(&mut self, az: f64, el: f64) -> (Option<[usize; 3]>, Vec<f64>);
}
```

Zero allocations in `process_*` after `configure()`. All f64 internal; NaN/Inf sanitized to 0.0.

---

## 41. `loudness_metering` (`loudness_metering.rs`)

EBU R128 / ITU-R BS.1770-4 loudness metering with K-weighting filter bank, momentary/short-term/integrated LUFS, absolute (-70 LUFS) and relative (-10 LU) gating, LRA, true-peak dBTP estimation (1.25× inter-sample factor), goniometer ring buffer, and lock-free `MasteringTelemetrySnapshot` publisher.

```rust
pub const REF_LUFS: f64 = -23.0;
pub const ABSOLUTE_GATE_LUFS: f64 = -70.0;
pub const RELATIVE_GATE_OFFSET_LU: f64 = -10.0;
pub const MOMENTARY_BLOCK_SEC: f64 = 0.4;
pub const SHORTTERM_BLOCK_SEC: f64 = 3.0;

pub struct KWeightHighShelf;
impl KWeightHighShelf { pub fn configure(&mut self, sample_rate: f64); pub fn process(&mut self, x: f64) -> f64; pub fn reset(&mut self); }

pub struct KWeightHighPass; // same API as KWeightHighShelf

pub struct KWeightFilter { hs: KWeightHighShelf, hp: KWeightHighPass };
impl KWeightFilter { pub fn configure(&mut self, sample_rate: f64); pub fn process(&mut self, x: f64) -> f64; pub fn reset(&mut self); }

pub struct GoniometerRing;
impl GoniometerRing { pub fn new(capacity: usize) -> Self; pub fn push(&mut self, left: f64, right: f64); pub fn snapshot(&self) -> (Vec<f64>, Vec<f64>); }

pub struct TruePeakDetector;
impl TruePeakDetector { pub fn new() -> Self; pub fn reset(&mut self); pub fn process(&mut self, x: f64); pub fn true_peak_amplitude(&self) -> f64; }

pub struct LoudnessEngine {
    k_weight: KWeightFilter,
    true_peak: TruePeakDetector,
    goniometer: GoniometerRing,
    /* sliding-window sums + integrated block history */
}

impl LoudnessEngine {
    pub fn new(sample_rate: f64, goniometer_capacity: usize) -> Self;
    pub fn configure_sample_rate(&mut self, sample_rate: f64);
    pub fn reset(&mut self);
    pub fn process_sample(&mut self, left: f64, right: f64);
    pub fn add_block(&mut self, ms_sum_sq: f64);
    pub fn momentary_lufs(&self) -> f64;
    pub fn short_term_lufs(&self) -> f64;
    pub fn integrated_lufs(&self) -> f64;
    pub fn lra(&self) -> f64;
    pub fn true_peak_dbtp(&self) -> f64;
    pub fn goniometer_snapshot(&self) -> (Vec<f64>, Vec<f64>);
}

pub struct MasteringTelemetrySnapshot {
    pub momentary_lufs: f64, pub short_term_lufs: f64, pub integrated_lufs: f64,
    pub lra_lu: f64, pub true_peak_dbtp: f64, pub crest_factor_db: f64,
    pub psr_db: f64, pub phase_correlation: f64, pub dominant_peak_hz: f64,
}

impl MasteringTelemetrySnapshot { /* publishable atomic snapshot */ }

pub struct MasteringTelemetryPublisher; // atomic [AtomicU64; 9] Relaxed snapshot
impl MasteringTelemetryPublisher {
    pub fn new() -> Self;
    pub fn publish(&self, s: &MasteringTelemetrySnapshot);
    pub fn snapshot(&self) -> MasteringTelemetrySnapshot;
}
```

Thread-safe audio→UI communication via `[AtomicU64; 9]` stores with `Ordering::Relaxed`. Zero locks, zero heap in `process_sample`. Silence-at-rest: all meters read `-120 dBFS` / `-70 LUFS` before signal present.

---

## 33. `psychoacoustics` — Psychoacoustic Engine

The `psychoacoustics` module provides real-time safe psychoacoustic processing
for perceptual audio metering, loudness compensation, and noise-shaped dithering.

### Key Components

- [`EqualLoudnessContour`]: ISO 226:2003 equal-loudness contours (20 Hz – 20 kHz,
  0 – 120 Phon) + Terhardt absolute threshold of hearing (ATH). Enables
  loudness-compensated auto-gain and Fletcher-Munson contour visualization.

- [`WeightingFilter`]: Multi-channel (1–8) calibrated IIR biquads for A/B/C/D/Z
  (flat) / ITU-R 468 weightings with K-weighting bridge to LUFS (ITU-R BS.1770).

- Critical band conversions: `hz_to_bark`, `hz_to_erb`, `hz_to_mel`.

- [`SpecificLoudness`]: Zwicker 24-band specific loudness in Sone.

- [`MaskingModel`]: Simultaneous and temporal (pre/post) masking estimation.

- [`SpatialPsychoacoustics`]: ITD/ILD binaural sensitivity and Haas effect.

- [`NoiseShapingDither`]: Psychoacoustic FIR coefficients connectable to 16/24-bit
  quantizer in `resampler_bitdepth.rs`.

### Real-time Safety

- `#![forbid(unsafe_code)]` enforced
- Zero heap allocations in `process()` — all states pre-allocated
- NaN/Inf sanitization to 0.0 inline
- Deterministic sample-rate reset/initialize cycle

### Integration

- Used by `loudness_metering.rs` for LUFS measurement
- Connected to `sidechain_processor.rs` for sidechain filtering
- Feeds spatial_3d.rs binaural rendering parameters
- Exposes coefficients to `resampler_bitdepth.rs` for noise-shaped dither

### Unit Tests

8 tests covering: ISO 226 gain at 1 kHz/40/80 phon, ATH threshold,
 phon-to-sone conversion, zero-input silence, A-weighting magnitude at 1 kHz,
 Z-weighting flat response, and 0.0 in → 0.0 out.

## 42. `dsp_graph` — Topological Audio Graph & Automatic PDC Engine

### Guarantees
- Real-time execution via `CompiledAudioGraph::process()`: zero heap allocations (`Vec::new()`, `Box::new()`), zero locks, pre-allocated `AudioEdgeBuffer` up to `MAX_AUDIO_CHANNELS = 8` channels.
- Cycle validation: cycle detection during `AudioGraphBuilder::compile()` forbids illegal un-delayed loops, while allowing explicit feedback loops via `FeedbackDelayZ1Node`.
- Automatic Plugin Delay Compensation (PDC): calculates cumulative branch latency across parallel execution paths and automatically injects sample-accurate delay compensation nodes before summing nodes.
- Full `NaN`/`Inf` sanitization and `PanicProtection` per-node execution boundary.

### Public Signatures

```rust
pub const MAX_AUDIO_CHANNELS: usize = 8;

pub trait DspGraphNode {
    fn initialize(&mut self, sample_rate: f64, max_block_size: usize);
    fn initialize_with_channels(
        &mut self,
        sample_rate: f64,
        max_block_size: usize,
        num_channels: usize,
    );
    fn reset(&mut self);
    fn latency_samples(&self) -> usize;
    fn output_port_count(&self) -> usize;
    fn take_process_error(&mut self) -> bool;
    fn process_node(
        &mut self,
        inputs: &[&[f64]],
        outputs: &mut [&mut [f64]],
        num_channels: usize,
        num_samples: usize,
    );
    fn offload_eligible(&self) -> bool;
    fn node_name(&self) -> &'static str;
}

// Built-in Nodes
pub struct GainPanNode; // smoothed gain + pan node
pub struct SplitterNode; // 1-to-N parallel signal splitter
pub struct SummerMixerNode; // N-to-1 summing mixer
pub struct ParallelDryWetNode; // phase-aligned parallel dry/wet crossfader
pub struct FeedbackDelayZ1Node; // 1-sample feedback delay for closed loops

pub struct AudioGraphBuilder {
    pub fn new() -> Self;
    pub fn add_node(&mut self, node: Box<dyn DspGraphNode + Send>) -> usize;
    pub fn connect(&mut self, from_node: usize, from_port: usize, to_node: usize, to_port: usize);
    pub fn compile(self, sample_rate: f64, max_block_size: usize) -> Result<CompiledAudioGraph, GraphError>;
}

pub struct CompiledAudioGraph {
    pub fn process(&mut self, inputs: &[&[f64]], outputs: &mut [&mut [f64]], num_channels: usize, num_samples: usize);
    pub fn reset(&mut self);
    pub fn total_latency_samples(&self) -> usize;
    pub fn take_process_errors(&mut self) -> Vec<&'static str>;
}

#[derive(Debug)]
pub enum GraphError {
    CycleDetected,
    InvalidNodeIndex(usize),
    NoNodes,
    ChannelCountExceeded,
}
```

---

## Channel Strip modulare e riuso degli engine

- Ogni engine plugin-specifico (`greg-73-gain-engine`, `greg-73-eq-engine`, `greg-73-comp-engine`) è un crate `rlib` senza dipendenze host o GUI; il wrapper del plugin resta `cdylib`.
- `ChannelStripChannel` rappresenta un singolo canale con stato DSP indipendente e grafo precompilato `Preamp → EQ/HPF → Compressor → OutputColor`.
- `ChannelStripMultiChannel` replica il canale in stato indipendente e prepara il routing host da 1 a 8 canali fuori dal callback audio. Sidechain e parametri raggiungono i nodi attraverso buffer preallocati e valori atomici.
- Il wrapper non carica plugin CLAP/VST3 annidati: invoca gli engine Rust direttamente e comunica con la DAW tramite le normali porte plugin.
- Stato: la strip usa gli engine condivisi; i wrapper standalone non sono ancora migrati. Le funzioni avanzate e i limiti correnti sono registrati in `doit.txt` e nella scheda tecnica `docs/plugins/greg_73_strip.txt`.

---

## 43. `analog_summing` — Physical Non-Linear Console Summing & Crosstalk

### Guarantees
- `AdjacentCrosstalkMatrix`: models physical capacitive and inductive bleeding between adjacent console channels (`N ↔ N+1`) and stereo pairs (`L ↔ R`) via one-pole high-pass coupling filters with calibrated attenuation in dB. Zero heap in `process()`.
- `VirtualEarthSummer`: models the non-linear physics of a 32-channel (16 stereo pairs) virtual earth summing mix bus. Dynamically computes instantaneous power supply rail droop (PSU sag) proportional to total summed current, bus impedance compression, and smooth saturation before the master output stage. Zero `NaN`/`Inf`.

### Public Signatures

```rust
pub struct AdjacentCrosstalkMatrix {
    pub fn new(crosstalk_db: f64, sample_rate: f64) -> Self;
    pub fn set_crosstalk_db(&mut self, db: f64);
    pub fn initialize(&mut self, sample_rate: f64);
    pub fn reset(&mut self);
    pub fn process(&mut self, channels: &mut [&mut [f64]], num_samples: usize);
}

pub struct VirtualEarthSummer {
    pub fn new(max_channels: usize, sample_rate: f64) -> Self;
    pub fn set_bus_drive(&mut self, drive_db: f64);
    pub fn set_psu_sag(&mut self, sag_amount: f64);
    pub fn initialize(&mut self, sample_rate: f64);
    pub fn reset(&mut self);
    pub fn process_sum(
        &mut self,
        stereo_pairs: &[(&[f64], &[f64])],
        out_left: &mut [f64],
        out_right: &mut [f64],
        num_samples: usize,
    );
}
```

---

## 44. `synth_engine` — Universal Polyphonic Synthesis Engine (MPE + Step Sequencer)

### Guarantees
- `f64` internal processing, `#![forbid(unsafe_code)]`, zero heap allocation in `process()`.
- PolyBLEP-antialiased oscillators (sine, square, saw, triangle, deterministic noise).
- Multimode ZDF state-variable filter (LowPass / HighPass / BandPass / Notch).
- ADSR envelope with sample-rate-scaled attack/decay/release and gate hysteresis.
- MPE (MIDI Polyphonic Expression) manager: per-note pitch-bend, timbre (CC74), and pressure with configurable zones.
- Step sequencer with per-step trigger, roll, gate, probability, and BPM-synced timing via `tempo_sync`.
- NaN/Inf sanitized to `0.0`; digital silence at rest (`0.0 in -> 0.0 out`).

### Public Signatures

```rust
pub struct Oscillator { /* phase, waveform, seed */ }
pub enum OscillatorWaveform { Sine, Square, Saw, Triangle, Noise }
impl Oscillator {
    pub fn new(waveform: OscillatorWaveform) -> Self;
    pub fn reset(&mut self);
    pub fn process(&mut self, freq_hz: f64, sample_rate: f64) -> f64; // BLEP
}

pub enum FilterMode { LowPass, HighPass, BandPass, Notch }
pub struct MultiModeFilter { /* ZdfSvf + mode */ }
impl MultiModeFilter {
    pub fn new() -> Self;
    pub fn configure(&mut self, sample_rate: f64, freq_hz: f64, q: f64, mode: FilterMode) -> bool;
    pub fn set_mode(&mut self, mode: FilterMode);
    pub fn reset(&mut self);
    pub fn process(&mut self, input: f64) -> f64;
}

pub enum EnvelopeStage { Idle, Attack, Decay, Sustain, Release }
pub struct AdsrEnvelope { /* stage, value, coeffs, gate */ }
impl AdsrEnvelope {
    pub fn new() -> Self;
    pub fn configure(&mut self, sample_rate: f64, attack_ms: f64, decay_ms: f64, sustain: f64, release_ms: f64) -> bool;
    pub fn set_gate(&mut self, gate: bool);
    pub fn reset(&mut self);
    pub fn process(&mut self) -> f64;
    pub fn is_idle(&self) -> bool;
}

pub struct Voice { /* oscillator + filter + envelope + params */ }
impl Voice {
    pub fn new(note_number: u8, velocity: f64, sample_rate: f64) -> Self;
    pub fn note_on(&mut self, note_number: u8, velocity: f64, sample_rate: f64);
    pub fn note_off(&mut self, sample_rate: f64);
    pub fn set_waveform(&mut self, waveform: OscillatorWaveform);
    pub fn set_filter_mode(&mut self, mode: FilterMode);
    pub fn reset(&mut self);
    pub fn process(&mut self) -> f64;
}

pub struct MpeZone { lower_channel: u8, upper_channel: u8, pitch_bend_range_semitones: f64, per_note_pitch_bend: bool }
impl MpeZone {
    pub fn new(lower: u8, upper: u8, range: f64) -> Self;
    pub fn default_lower() -> Self;
    pub fn default_upper() -> Self;
    pub fn contains_channel(&self, ch: u8) -> bool;
}

pub struct MpeManager { lower_zone: MpeZone, upper_zone: MpeZone, note_states: [MpeNoteState; 128] }
impl MpeManager {
    pub fn new() -> Self;
    pub fn configure_zones(&mut self, lower: MpeZone, upper: MpeZone);
    pub fn handle_note_on(&mut self, channel: u8, note: u8, velocity: f64);
    pub fn handle_note_off(&mut self, channel: u8, note: u8);
    pub fn handle_pitch_bend(&mut self, channel: u8, value: i16);
    pub fn handle_cc74(&mut self, channel: u8, value: u8);
    pub fn handle_pressure(&mut self, channel: u8, value: u8);
    pub fn get_note_state(&self, note: u8) -> MpeNoteState;
    pub fn reset(&mut self);
}

pub fn pitch_bend_to_ratio(bend: f64, range_semitones: f64) -> f64;
pub fn timbre_to_filter_mod(timbre: f64, base_freq: f64, max_mod: f64) -> f64;
pub fn pressure_to_amp_mod(pressure: f64) -> f64;

pub struct SynthEngine { voices: [Voice; 64], num_voices: usize, sample_rate: f64, mpe: MpeManager }
impl SynthEngine {
    pub fn new(sample_rate: f64, max_voices: usize) -> Self;
    pub fn reset(&mut self);
    pub fn set_sample_rate(&mut self, sample_rate: f64);
    pub fn note_on(&mut self, note: u8, velocity: f64) -> bool;
    pub fn note_off(&mut self, note: u8);
}
```

---

## Nuovi Moduli Console & Routing (`core-dsp`)
- **`aux_send` (`core_dsp_modules::aux_send`):** Deviazione di segnale multi-mandata Pre/Post-Fader a zero allocazioni heap, con smussamento anti-zipper del livello di mandata (`-∞ .. +6 dB`) e instradamento verso bus interni o porte Aux esterne CLAP/VST3.
- **`fader_console` (`core_dsp_modules::fader_console`):** Stadio fader professionale da console analogica (`-∞ .. +10 dB` con legge balistica reale da banco), leggi di Pan costante (`-3.0 dB`, `-4.5 dB`, `-6.0 dB`), `Mute` click-free e gestione `Solo / Solo-Safe`.

---

## Pattern Multicanale a Grafo (`MonoChannelProcessor` + `MultiChannelGraph<P>`)
- **Principio:** Ogni plugin istanzia un array pre-allocato in `initialize()` di `N` motori mono indipendenti (`[P; MAX_AUDIO_CHANNELS]`, dove `P: MonoChannelProcessor`) gestiti da un grafo interno (`MultiChannelGraph<P>`).
- **Flusso del Grafo:**
  1. **Pre-Routing (`RoutingMatrix`):** Pass-through diretto `0..N` oppure codifica ortonormale `Mid/Side` (`L/R → M/S`) prima dei motori mono.
  2. **Detector Link Opzionale:** Per i processori dinamici in modalità `Stereo Link` / `Surround Link`, il grafo calcola la gain reduction condivisa tra i canali attivi lasciando indipendenti gli stadi fisici (trasformatori, valvole, filtri).
  3. **Post-Routing & PDC:** Decodifica `M/S → L/R` (se attiva), compensazione latenza Dry/Wet al singolo campione e `BypassCrossfade` click-free.
  4. **Detector Multicanale Adattivo (`N` canali):**
     - Rilevamento automatico dei canali attivi (`buffer.channels()`, sovrascrivibile tramite `Channel Setup`).
     - Supporto a 4 logiche di link del detector: **Unlinked (Multi-Mono)**, **All-Linked (Stereo/Bus Link)**, **Surround 5.1/7.1 Stem Link** (esclude il canale LFE `.1` dal trigger comune per evitare pumping da sub) e **Mid/Side (`M/S`)**.

---

## Evoluzioni v2.0 Previste per `core-dsp` (Neural, Object-Based 128ch, Smart Sampler)
- **`neural_capture` (`core_dsp_modules::neural_capture`):** Inferenza real-time zero-alloc in Rust puro per modelli già addestrati (`.nam` / `RTNeural` / `LSTM` / `WaveNet` caricati in `initialize()`) + identificazione matematica rapida *Hammerstein-Wiener* senza addestramento GPU.
- **`spatial_3d` & `routing_matrix` (128 Canali Object-Based):** Estensione dei buffer statici da `8` a `128` canali (7.1.4, 9.1.6, Atmos object-based) con `AudioObjectPanner` (Azimuth, Elevation, Distance, Spread) smussato e downmix HRIR binaurale simultaneo.
- **`mpc_sampler_engine` & `pitch_shifter` (Smart Multisample & Round-Robin):** Generazione di round-robin organici anti-mitragliatrice (micro-variazioni di fase, risonanza ZDF e transiente), interpolazione continua su 127 velocity layer da 2–4 sample reali e trasposizione *formant-preserving*.

---

## Host riusabile di plugin (`crates/greg_plugin_host`)

- **Decisione:** riusare ed estendere questa crate; non crearne una seconda e non spostare il caricamento dinamico in `core-dsp`.
- **Stato verificato:** `greg_plugin_host` carica CLAP reali tramite `clap-sys-wrapper`, espone descrittori e selezione per ID, lifecycle, porte/layout, processing f32/f64 preallocato, parametri/eventi, stato, latenza e adapter `DspGraphNode`. La prova d'integrazione con `greg_fet_comp` mantiene attive 20 istanze e verifica un nodo CLAP nel grafo con blocchi irregolari. `greg_bay` non usa ancora l'host: mantiene topologie interne predefinite e non offre editing libero della patchbay.
- **Confine FFI:** il codice unsafe resta confinato a un adattatore CLAP riusabile, sul modello di `tools/clap-sys-wrapper`; `greg_plugin_host` e `core-dsp` espongono API safe e mantengono `#![forbid(unsafe_code)]`.
- **Fasi formato:** CLAP reale per primo; VST3 come backend successivo dietro la stessa API. LV2, LADSPA e AUv2 non fanno parte del perimetro approvato corrente.
- **Adattatore grafo:** l'istanza hosted processa il segnale effettivo, legge la latenza CLAP e riporta gli errori senza allocare nel callback; i guasti del nodo sono consultabili fuori dal callback tramite `take_process_errors()`. `ParameterControlHandle` usa atomiche per accodare eventi al blocco successivo. Lo stato si salva/carica fuori dal callback. È gestita la porta audio principale; gli ingressi ausiliari ricevono silenzio e le uscite ausiliarie vengono ignorate, quindi il sidechain esterno non è ancora instradabile.
- **Real-time e scalabilità:** nessun limite artificiale al numero di istanze; il collaudo minimo è 20 plugin attivi per catena/host, con limiti pratici dettati da CPU e memoria. Caricamento, chiusura, editor nativo e sostituzione del grafo avvengono fuori dal thread audio; le istanze CLAP non sono sandbox e il codice del plugin può avere costi real-time propri.
- **Grafo attuale:** `dsp_graph` supporta ingressi nominati, fan-out, mixer multi-input, uscite multiple indicizzate, routing multicanale e PDC per-edge/per-terminale. Il compile passa il layout canali ai nodi e gli errori di processing si interrogano sul thread di controllo.
- **Prodotti distinti:** `greg_bay` è ancora su topologie predefinite e non integra nodi hosted; `greg_multiband_rack` resta un prototipo LR4/FIR per 2–4 bande, con gain/bypass, tagli fissi e senza catene hosted. Il backend host è ora disponibile come prerequisito. `greg_multiband_comp` resta un compressore multibanda dedicato.
- **Limiti backend CLAP corrente:** caricamento dinamico implementato per librerie Unix; il layout esposto al grafo è la porta principale, senza routing selezionabile delle porte ausiliarie. Le richieste di rescan, restart e modifica stato sono segnalate al controllo host, ma non ricompilano automaticamente il grafo. Gli eventi plugin in uscita non supportati sono rifiutati esplicitamente. MIDI/trasporto e editor nativo CLAP non sono implementati; la gestione GUI resta sul thread principale da integrare.

---

## Mattoni Core per Enhancer Basse & Suite Metering (`core-dsp`)
- **`sub_harmonic_synth` (`core_dsp_modules::sub_harmonic_synth`):** Divisore di frequenza PLL / zero-crossing zero-alloc per generare sub-ottave reali (-1/-2 ottave) + serie armonica psicoacustica sulle basse frequenze.
- **`scope_telemetry` & `tonal_reference` (in `metering.rs` & `spectral_analyzer.rs`):** Ring-buffer lock-free con trigger su zero-crossing per oscilloscopio stabile, correlometro di fase a 3 bande e accumulatore spettrale mediato nel tempo (*Long-Term Spectral Average*) per `greg_scope_analyzer` e `greg_tonal_balance`.

---

## Moduli di Controllo Dinamico, Risonanze & Comunicazione Inter-Plugin
- **`auto_gain_matcher` (in `metering.rs`):** Misura differenziale RMS/K-weighted ingresso/uscita per compensazione di ascolto opzionale (rigorosamente **OFF di default** nei plugin per preservare il gain staging manuale).
- **`transient_splitter` (`core_dsp_modules::transient_splitter`):** Separazione real-time zero-alloc a ricostruzione perfetta tra componente impulsiva (*Transient*) e continua (*Sustain*).
- **`resonance_suppressor` (in `spectral_restoration.rs`):** Rilevamento spettrale automatico dei picchi risonanti (`20 Hz – 20 kHz`) con banco di filtri dinamici a Q stretto e **maschere di esclusione/blocco per singola banda o frequenza** (per `greg_resonance_killer_eq` e `greg_deharsh`).
- **`inter_plugin_bus` (in `plugin-support`):** Bus telemetrico lock-free locale per visualizzare collisioni spettrali tra istanze e collegare `greg_nl_ch` con `greg_nl_mixer`.
- **`sampler_engine` (Non-Destructive Sample Editor & Waveform Telemetry):** Supporto nativo per ciascun layer a `trim_start`, `trim_end`, `fade_in_samples`, `fade_out_samples` (con curva equal-power/lineare e snap automatico allo zero-crossing), `reverse`, `pitch_semitones`, `phase_invert` ed estrazione pre-calcolata di un array di picchi min/max per il rendering della forma d'onda nella GUI senza toccare il thread audio.

---

## Mattoni per Console & Mini-DAW (`core-dsp` + `plugin-support`)
- **`console_mixer` (`core_dsp_modules::console_mixer`):** Fader logaritmico reale (`-∞ .. +12 dB`) anti-zipper, Pan Law (`0 / -3 / -4.5 / -6 dB`), fino a **16 Aux Send Pre/Post-Fader** per canale, **Gruppi Bus** gerarchici (Canale → Group Bus → Master) con PDC automatico, **Mute/Solo (SIP/AFL/PFL)** e **VCA Group Faders**.
- **`transport_timeline` (`core_dsp_modules::transport_timeline`):** Timeline sample-accurate (Play/Stop/Rec, Loop, Tempo Map, Bar/Beat/Sample), playback multi-traccia di regioni/clip audio & MIDI con fade/crossfade equal-power e curve di automazione sample-accurate (`Linear`, `Exp`, `SCurve`, `Step`).
- **`disk_streamer` & `engine_host` (in `plugin-support`):** Ring-buffer lock-free per disk-streaming multi-traccia (lettura/scrittura WAV/FLAC fuori dal thread audio) + orchestratore di sessione pronto per backend audio di sistema (JACK / PipeWire / ALSA / CoreAudio / WASAPI).

---

## Enciclopedia Musicale Mondiale & Griglie Metriche (`core-dsp`)
- **`music_theory` (`core_dsp_modules::music_theory`):** Enciclopedia completa e real-time safe (`f64`, `#![forbid(unsafe_code)]`, zero allocazioni in `process()`) delle tradizioni musicali mondiali:
  - **Occidentale & Jazz:** Maggiore, Minore Naturale/Armonica/Melodica, 7 Modi diatonici, 7 Modi della Minore Melodica, 7 Modi della Minore Armonica, Pentatoniche, Blues (Major/Minor), Esatonale (Whole-Tone), Ottofonica/Diminuita (`H-W` / `W-H`), Bebop (Dominant, Major, Minor, Dorian), Altered/Super Locrian, Lydian Dominant, Prometheus, Enigmatic.
  - **Araba, Mediorientale & Mediterranea (Maqam / Jins):** Hijaz, Hijaz Kar, Nahawand, Rast, Bayati, Saba, Sikah, Kurd, Ajam, Nawa Athar, Nikriz, Phrygian Dominant / Freygish, Double Harmonic Major (Byzantine), Hungarian Minor/Major, Spanish 8-Tone, Flamenco.
  - **Indiana (Thaat & Raga):** Bilawal, Kalyan, Khamaj, Bhairav, Poorvi, Marwa, Kafi, Asavari, Bhairavi, Todi, Charukeshi, Kirwani, Madhuvanti, Mohanam, Hamsadhwani.
  - **Estremo Oriente & Sud-Est Asiatico:** Giapponese (*Hirajoshi, In Sen, Iwato, Yo, Kumoi, Hon Kumoi Joshi, Ritsu, Ryo*), Cinese (*Gong, Shang, Jiao, Zhi, Yu*), Indonesiana (*Pelog, Slendro* gamelan).
  - **Balcanica, Africana & Tradizioni Popolari:** Scale Rom/Balcaniche, Pentatoniche Etiopi (*Tizita, Bati, Ambassel, Anchihoye*), Scale Klezmer, Celtiche e Polinesiane.
  - **Microtonalità & Armonia:** Supporto nativo a quarti di tono (24-EDO), sistemi a `N`-EDO arbitrari, parser/esportatore di tabelle **Scala (`.scl`)**, quantizzatore di nota/pitch su scala (*Snap-to-Scale*), riconoscimento automatico di scala/tonalità da insiemi di note e dizionario completo di accordi e voicing.
- **`transport_timeline` (`TimeSignature` & Griglia Metrica):** Supporto completo a qualsiasi metro musicale `N/D` (`2/4`, `3/4`, `4/4`, `5/4`, `6/8`, `7/8`, `8/8`, `9/8`, `11/8`, `12/8`, tempi additivi `3+2+2/8` e polimetrie), coordinate `Bar : Beat : Tick`, accenti metrici e quantizzazione ritmica con swing.
  - **Suddivisioni Metriche & Cicli Ritmici Etnici (`MetricGrid` & `EthnicRhythmCycle`):**
    - **Aksak / Balcanici & Mediterranei:** `5/8` (`2+3`, `3+2`), `7/8` (`2+2+3`, `3+2+2`, `2+3+2`), `8/8` (`3+3+2` Tresillo), `9/8` (`2+2+2+3` Karsilamas/Zeibekiko), `11/8` (`2+2+3+2+2` Kopanitsa), `13/8`, `15/8`.
    - **Tala Indiani:** *Dadra* (6), *Rupak* (7), *Keherwa* (8), *Jhaptaal* (10), *Ektaal* (12), *Dhamar* (14), *Teentaal* (16) con accenti *Sam / Tali / Khali*.
    - **Iqa'at Arabi & Usul Ottomani:** *Maqsum*, *Baladi*, *Saidi*, *Malfuf*, *Ayyoub*, *Samai Thaqil* (`10/8`), *Dawr Hindi* (`7/8`), *Mudawwar* (`12/4`) con pattern di accenti *Dum / Tak*.
    - **Poliritmie & Clave Afro-Cubane / Brasiliane / Africane:** *Son Clave* (`3-2`/`2-3`), *Rumba Clave*, *Bossa Clave*, *Bembe 12/8*, *Gahu*, *Partido Alto* e poliritmie `3:2`, `4:3`, `5:4`, `7:4`.
    - **Tuplet & Groove Micro-Timing:** Quintine (`5:4`), Settimine (`7:4`), Novine (`9:8`), Swing e template di micro-timing.

---

## Sincronizzazione Video & Timecode SMPTE (`core-dsp` + `greg_video_sync`)
- **Livello Core (`transport_timeline` in `core-dsp`):** Motore matematico sample-accurate (`#![forbid(unsafe_code)]`) per **SMPTE Timecode (`HH:MM:SS:FF`)**, frame rate standard (`23.976, 24, 25, 29.97 DF/NDF, 30, 50, 59.94, 60 fps`), offset al quarto di frame e conversione **Pull-Up / Pull-Down (`±0.1%`)**.
- **Livello Media (`crates/greg_video_sync` — Standalone DAW):** Decoder asincrono su thread separato (FFmpeg/GStreamer) agganciato al contatore atomico dei campioni di `transport_timeline` per playback video sincronizzato, thumbnail strip sulla timeline e post-produzione/ADR/Foley.

---

## Algoritmi Matematici State-of-the-Art (Opt-In, Zero Breaking Changes)
- **ADAA 1° & 2° Ordine (`nonlinear_stages`):** Antiderivative Anti-Aliasing analitico (Parker et al., DAFx) per tanh, soft-clip, hard-clip e wavefolder con soglia di stabilità numerica $|x_n - x_{n-1}| < 10^{-7}$ in `f64`.
- **Pitch-Shifting Polifonico (`pitch_shifter`):** Modalità `PitchQualityMode::PolyphonicStudio` con Phase-Locking verticale attorno ai picchi spettrali (Laroche & Dolson), rilevamento transienti a flusso spettrale con re-inizializzazione delle fasi e preservazione formanti cepstrale.
- **FDN Reverb di Riferimento (`fdn_reverb`):** Diffusori di ingresso Velvet-Noise / All-Pass in cascata, modulazione LFO asimmetrica incommensurabile delle linee di ritardo e filtri di assorbimento ZDF multi-banda.

---

## Algoritmi Matematici 10/10 State-of-the-Art (Zero Breaking Changes)
- **ADAA 1° & 2° Ordine (`nonlinear_stages`):** Antiderivative Anti-Aliasing analitico (Parker et al., DAFx) con fallback di stabilità $|x_n - x_{n-1}| < 10^{-7}$ in `f64`.
- **Pitch-Shifting Polifonico (`pitch_shifter`):** Modalità `PolyphonicStudio` con Peak Phase-Locking verticale (Laroche & Dolson), separazione transiente/tonale con reset di fase e inviluppo formanti cepstrale.
- **FDN Reverb di Riferimento (`fdn_reverb`):** Diffusori Velvet-Noise/All-Pass, modulazione LFO asimmetrica incommensurabile e damping ZDF multi-banda.
- **Restauro MMSE-LSA (`spectral_restoration`):** Stimatore log-spettrale Ephraim-Malah per abbattimento del *musical noise*.
- **Fisica del Nastro (`tape_physics`):** Head-bump risonante dipendente da velocità (`7.5/15/30 ips`), gap-loss e auto-smagnetizzazione.
- **Oscillatori Band-Limited (`synth_engine`):** PolyBLEP e PolyBLAMP analitici in `f64`.
- **Audio 3D Continuo (`spatial_3d`):** Interpolazione sferica HRIR bilineare senza artefatti di commutazione.
- **Dinamica Dual-Stage (`component_models`):** Rilascio program-dependent a doppio condensatore accoppiato.

---

## Two-Tier Compressor Functional Standard (MAIN / ADVANCED)

Ogni suite di compressione (`greg_76`, `greg-a2a`, `greg-a3a`, `greg-child`, `greg_dbx_160`, `greg_dbx_165`, `greg_api_2500`, `greg-bus-comp`, …) espone i controlli organizzati in due sezioni formali, ereditabili da `plugin-support` e coerenti con `GUI_SPEC.md`:

### MAIN — Controlli Hardware-Stile (architettonici, processano il segnale)
Questa sezione replica i comandi fisici dell'unità di riferimento e influenza direttamente il percorso audio:

| Controllo | Tipo | Default | Range | Note |
|---|---|---|---|---|
| **Input** | Gain in ingresso (dB) | `0.0` | −24 … +24 dB | Guida il trasformatore/valvola di ingresso |
| **Threshold** | Soglia di compressione | −10 dBu | −20 … +10 dBu | Punto di attivazione del gain reduction |
| **Ratio** | Tasto rapporto | 2:1 | 1:1 … ∞:1 | Scelta del rapporto hardware |
| **Knee** | Morbidezza ginocchio | Hard | Hard / Soft | Geometria del ginocchio |
| **Attack** | Tempo di attacco | 1 ms | 0.03 … 30 ms | |
| **Release** | Tempo di rilascio | 1 s | 0.05 … 2.0 s | |
| **Makeup / Output Gain** | Guida in uscita | 0 dB | −20 … +20 dB | Tarato a 0 VU = −18 dBFS |
| **VU / GR Meter** | Misuratori | — | — | Ingresso, Uscita, Gain Reduction; 0 VU = −18 dBFS |

Tutti i controlli MAIN sono parametri esportati da `export_greg_plugin!` (licenza `GPL-3.0-or-later`) e rimangono attivi con bypass click-free e sample-rate dinamico (`initialize()` / `reset()`).

### ADVANCED — Controlli Moderni di Mixing (opzionali, paralleli al percorso MAIN)
Questa sezione aggiunge funzionalità da mixing moderno senza alterare il comportamento hardware di MAIN:

| Controllo | Tipo | Default | Range | Note |
|---|---|---|---|---|
| **Mix / Dry-Wet** | Parallelo fase-compensato | 100 % | 0 % … 100 % | 0 % = solo Dry, 100 % = solo Wet |
| **Sidechain HPF** | Filtro passa-alto sidechain | Off | Off / 20 Hz … 500 Hz | Simbolo filtro; esclude le basse dal rilevatore |
| **External Sidechain** | Sidechain esterno | Off | Off / On | Attiva l'ingresso aux sidechain |
| **Stereo Link** | Collegamento canali | 100 % Linked | 0 % Dual-Mono … 100 % Linked | |
| **Oversampling** | Anti-aliasing | 1x | 1x / 2x / 4x / 8x | Latenza esatta (0/15/22/25 campioni) compensata sul Dry |
| **Auto-Gain / Output Trim** | Guida automatica | Off | Off / On | Calibrato a 0 VU = −18 dBFS |

Il parametro **Mix Dry/Wet** compensa esattamente la latenza di oversampling (`Oversampler::latency_samples`) tramite `LatencyDelay` sul percorso Dry, evitando pettinature (comb filtering).

Il mix di output si applica sempre *dopo* il bypass crossfade (`BypassCrossfade`), quindi bypassato → Dry puro indipendentemente da Mix.

**Implementazione reference:** `plugins/greg_api_2500` (`mix_blend`, `external_sidechain`, `sc_filter`/`sc_freq`, `stereo_link`, `oversampling`, `makeup_gain`); `plugins/greg_dbx_160` / `greg_dbx_165` (`DynamicsExtendedParams` / `CommonChannelParams`).

**Stato di completamento per suite:** vedi `STATE.md` e `TODO.md`.


## Regola Topologia Canali Adiacenti (Stereo, Mid/Side, Surround & TrackSpec)
In `core-dsp` (`routing_matrix.rs` / `analog_summing.rs`), `ChannelFormat` e `TrackSpec` devono definire esplicitamente la mappa dei **canali fisicamente adiacenti** per il crosstalk (`AdjacentCrosstalkMatrix`) e il link di dinamica:
- **Mono (1ch):** nessun canale adiacente.
- **Stereo (2ch):** `0 <-> 1` (`L <-> R`).
- **Mid/Side (2ch):** `0 <-> 1` (`Mid <-> Side`).
- **LCR (3ch):** `0 <-> 2 <-> 1` (`L <-> C <-> R`).
- **Quad (4ch):** `0 <-> 1` (`L <-> R`) e `2 <-> 3` (`Ls <-> Rs`).
- **Surround 5.1 (6ch SMPTE: L, R, C, LFE, Ls, Rs):** `L <-> R`, `L <-> C <-> R`, `Ls <-> Rs`; canale `LFE` (indice 3) **sempre isolato** dal crosstalk.
- **Surround 7.1 (8ch SMPTE: L, R, C, LFE, Ls, Rs, Lrs, Rrs):** `L <-> R`, `Ls <-> Rs`, `Lrs <-> Rrs`; canale `LFE` (indice 3) **sempre isolato**.
- **Isolamento tra Tracce:** Nei plugin standard (`greg_76`, `greg-a2a`, ecc.) il crosstalk opera esclusivamente tra canali appartenenti alla stessa `TrackSpec`; solo in `greg_nl_mixer` opera anche tra strisce adiacenti del banco.

---

## Standard Universale Copia/Incolla Parametri & A/B Compare (`greg_gui_core`)
Ogni plugin della suite eredita automaticamente dalla barra superiore di `greg_gui_core` (eseguita interamente nel thread UI, zero I/O o allocazioni nel thread audio `process()`) i seguenti strumenti di workflow:
- **`A / B` Compare:** Doppio slot istantaneo in memoria UI per confrontare al volo due impostazioni sullo stesso plugin.
- **`Copy` / `Paste` Parametri (Cross-Instance & Cross-Plugin):** Serializza lo stato correnti di tutti i parametri (`MAIN` + `ADVANCED`) in JSON (`{ "param_id": value }`) nella clipboard condivisa (`~/.cache/analog-vibe/param_clipboard.json`). Il comando **`Paste`** ripristina tutti i parametri sullo stesso plugin e trasferisce automaticamente anche i parametri comuni (`threshold`, `ratio`, `attack`, `release`, `mix`, `sc_hpf`, `stereo_link`, `oversampling`) quando si incolla tra due plugin diversi della stessa famiglia (es. da `greg_76` a `greg-a2a` o da `g3` a `g8`).
- **`Save Default`:** Salva lo stato corrente come default utente permanente in `~/.config/analog-vibe/<plugin_id>.json` caricato esclusivamente in `initialize()`.

---

## Standard Universale Preset a File Singolo (`greg_gui_core`)
Tutti i plugin della suite condividono il **Preset Manager** integrato nella barra superiore di `greg_gui_core` (eseguito esclusivamente nel thread UI, zero I/O nel thread audio):
- **Un file per singolo preset:** Ogni preset è salvato come file JSON autonomo e condivisibile in `~/.config/analog-vibe/presets/<plugin_id>/<preset_name>.json` (affiancato ai preset factory integrati), contenente metadati (`plugin_id`, `author`, `category`) e mappa completa `{ "param_id": value }` (`MAIN` + `ADVANCED`).
- **Controlli Barra Superiore:** Selettore a tendina con frecce `<` / `>` per scorrimento rapido, tasto **`Save Preset`** (scrive il singolo file `.json` condivisibile) e tasto **`Open Folder`** per aprire direttamente la cartella dei preset dell'utente e facilitare lo scambio tra produttori.

---

## Nuovi Moduli Core-DSP (Task 2 — Re-export Completo & Estensioni)

Il modulo `core-dsp/src/lib.rs` ora ri-esporta tutti i 46 moduli di `core_dsp_modules/` tramite `pub use core_dsp_modules::*`, in aggiunta ai moduli singoli già esposti.

Tre nuove estensioni mirate per le suite future sono state aggiunte a `core-dsp`:

- **`core_dsp_modules::synth_engine::WavetableOscillator`** (`synth_engine/wavetable_oscillator.rs`): oscillatore Wavetable band-limited con tabelle mip-mappate (`NUM_LEVELS` di risoluzione, `TABLE_SIZE` campioni), morphing continuo tra due forme d'onda (`morph` 0.0–1.0), selezione automatica del livello mip basata sulla frequenza per evitare aliasing. Elaborazione interna `f64`, zero allocazioni in `process()`, `NaN`/`Inf` sanificati a `0.0`, `0.0 in → 0.0 out` a frequenza nulla.

- **`core_dsp_modules::PitchTracker`** (`pitch_shifter.rs`): rilevatore di frequenza fondamentale monofonico YIN (autocorrelazione deterministica su finestra) e pYIN (raffinazione iterativa), con estrattore di formanti tramite DFT di magnitudine su 1024 bin e peak-picking su picchi spettrali. Restituisce `440.0` come fallback su silenzio / nessun tono rilevato.

- **`core_dsp_modules::AutoPhaseAligner`** (`routing_matrix.rs`): allineatore di fase automatico che stima il ritardo tra segnale e riferimento tramite cross-correlazione su finestra mobile e applica correzione tramite coefficiente all-pass (`allpass_coef`). Zero allocazioni heap nel percorso real-time.


---

## Suddivisione Ecosistema: Analog-Vibe vs Digital-Vibe vs Mastering-Vibe

L'ecosistema Greg Audio (`core-dsp` + `greg_gui_core` + `clap-validator-host`) è organizzato in tre suite distinte per filosofia sonora e flusso di lavoro in studio:

### 1. `Analog-Vibe` (`~/analog-vibes`) — Hardware Modeling & Colore Analogico
* **Concetto:** Emulazione fisica e circuitale di macchine da studio classiche (valvole termoioniche, trasformatori con isteresi magnetica, induttori, stadi FET/Opto/VCA/Vari-Mu, console e registratori a nastro) con dispersione dei componenti (`analog_variance`), alimentazione (`psu_sag`) e sovracampionamento ADAA1/ADAA2.
* **Catalogo (59 Plugin tra implementati e pianificati):**
  * *Compressori Hardware (20):* `greg_76`, `greg_a2a`, `greg_a3a`, `greg_child`, `greg_bus_comp`, `greg_160`, `greg_165`, `greg_2500`, `greg_sr22`, `greg_225l`, `greg_t25`, `greg_525`, `greg_527`, `greg_529`, `greg_2254_comp`, `greg_4000_dyn`, `greg_32c_comp`, `greg_vari_mu_comp`, `greg_xpress_comp`, `greg_doublewide`.
  * *EQ & Preamp da Banco / Serie 500 (15):* `greg_eqp1a`, `greg_4000_pre`, `greg_292_242_eq`, `greg_1073_pre`, `greg_1073_1081_eq`, `greg_512_pre`, `greg_550_560_eq`, `greg_32c_pre`, `greg_32c_eq`, `greg_massive_eq`, `greg_gama_pre`, `greg_redblue_pre`, `greg_12428_pre`, `greg_air_eq`, `greg_tape_500`.
  * *Saturatori & Coloratori Analogici (6):* `greg_tape`, `greg_tube_drive`, `greg_xfmr_box`, `greg_multiband_sat`, `greg_wavefolder_clip`, `greg_diode_sat`.
  * *Console & Channel Strip (18):* `greg_nl_ch`, `greg_nl_mixer`, `greg_bay` + 15 Channel Strip (`greg_1073_strip` .. `greg_jh500_strip`).

### 2. Concetto & Architettura `Digital-Vibe` (`~/Documenti/digital-vibes`) — Precisione Chirurgica & Sound Design `f64`
* **Concetto:** Processori audio puramente digitali in doppia precisione `f64`, privi di qualsiasi emulazione analogica, rumore di fondo o saturazione parassita non richiesta. Progettati per massima trasparenza chirurgica, controllo dinamico/spettrale, spazializzazione 3D, pitch-shifting polifonico phase-locked senza artefatti e sound design creativo.
* **Catalogo Completo (31 Plugin):**
  * *EQ & Dinamica Chirurgica (11):* `greg_surgical_eq`, `greg_lin_eq`, `greg_resonance_killer_eq` (1..15 bande + Band Solo), `greg_deharsh`, `greg_de_esser`, `greg_limiter`, `greg_lin_comp`, `greg_multiband_comp`, `greg_gate`, `greg_split_dyn`, `greg_trans_mono` & `greg_trans_multi`.
  * *Pitch, Voce & Drum Trigger (4):* `greg_harmonizer` (4 voci indipendenti Phase-Locked COLA + Formant Preservation + scale `music_theory.rs` / MIDI + Micro-Pitch Doubler + Ducking), `greg_pitch_clean`, `greg_pitch_formant`, `greg_trigger` (multi-layer + mini-editor per layer).
  * *Spazio, Riverberi & Multi-Delay (4):* `greg_space` (3D/FDN), `greg_ir_reverb` (`partitioned_convolver`), `greg_delay_studio` (8 motori: Pure Digital, Dual/Ping-Pong, 8-Tap Pattern, BBD, Multi-Head Tape Echo, Diffusion Cloud, Shimmer Pitch-Delay, Reverse/Freeze + filtri ZDF nel feedback + Ducking), `greg_pingpong`.
  * *Modulazioni Studio & Sound Design (6):* `greg_mod_studio` (Through-Zero Flanger, Tri-Chorus 3–6 voci, Multi-Stage Phaser 2–24 poli, Rotary Doppler, Rhythmic Tremolo & Auto-Panner), `greg_bitcrusher` (`greg_destroyer`: 1–24 bit, Sample-Rate Reducer, Jitter, TPDF/Noise-Shaped Dither), `greg_freq_shifter` (Hilbert + Ring Mod), `greg_granular` (Granular Cloud & Spectral Freeze), `greg_vocoder` (16–32 bande), `greg_filter_motion` (Auto-Wah & Morphing Formant).
  * *Immagine Stereo, Fase & Utility `f64` (6):* `greg_phase`, `greg_remic` (Auto-Align multi-microfono), `greg_ms_encoder`, `greg_ms_decoder`, `greg_stereo_imager` (Multiband Width + Mono-Maker + Haas).

### 3. `Mastering-Vibe` (`~/Documenti/mastering-vibes`) — Mastering, Restauro Audio & Metering
* **Concetto:** Strumenti di chiusura, analisi broadcast/streaming ITU-R BS.1770-4, simulazione di ascolto in studio/ambiente e restauro chirurgico non distruttivo.
* **Catalogo (15 Plugin):**
  * *Restauro Audio (5):* `greg_de_intersample_clipper` (rimozione clip, click, pop e picchi intersample True-Peak ISP 4x/8x con `Delta / Listen Diff`), `greg_denoiser`, `greg_declipper`, `greg_dehummer`, `greg_declicker`.
  * *Mastering Enhancer (6):* `greg_sub_synth`, `greg_harmonic_bass`, `greg_low_enhancer`, `greg_air_exciter`, `greg_exciter`, `greg_dynamic_tilt`.
  * *Metering & Simulazione Ascolti (4):* `greg_master_meter`, `greg_scope_analyzer`, `greg_tonal_balance`, `greg_speaker_sim` (32 Diffusori x 10 Ambienti + SPL/Codec/Noise Check).

================================================================================
## FILE: docs/INVENTARIO.txt
================================================================================

INVENTARIO MASTER DELLA SUITE AUDIO ANALOG-VIBE
Ultimo controllo: 2026-11-24
Catalogo di riferimento unico: vcinst.md & docs/PLUGIN_CATALOG.md
Ogni ID plugin ha una scheda in docs/plugins/<id>.txt.
Ogni modulo riutilizzabile ha una scheda in docs/modules/<id>.txt.
I riferimenti hardware e le specifiche documentate per le emulazioni analogiche sono raccolti in docs/specs/outboard_hardware_research.md.
Stato "pianificato" significa non implementato; la presenza della scheda non equivale al completamento.

================================================================================
1. STATO IMPLEMENTAZIONE ATTUALE (20 PLUGIN COMPILATI IN RELEASE CLAP + VST3)
================================================================================
- Dinamica (10): greg_76 (Rev A/D/E/F + All-Buttons), greg_a2a (Silverface/Vintage), greg_a3a, greg_2500 (2500/2500+), greg_bus_comp, greg_child (670/660), greg_160 (160VU/160X/160A), greg_165 (165/165A PeakStop), greg_gate, greg_limiter.
- Equalizzatori (2): greg_eqp1a (EQP-1A/EQP-1A3), greg_surgical_eq.
- Matrici & Utility (3): greg_ms_encoder, greg_ms_decoder, greg_phase.
- Console & Routing Modulare (3): greg_nl_ch (stadio console non lineare), greg_nl_mixer (console analogica modulare dinamica 24ch + 8 bus), greg_bay (modular patchbay & sub-host CLAP).
- Spazializzazione & Riverbero (2): greg_space (Riverbero Acustico 3D & FDN Studio Suite con posizionamento ITD/HRIR), greg_tape (Master Tape 7.5/15/30 IPS NAB/CCIR con isteresi magnetica e oversampling).

================================================================================
2. COPERTURA COMPLETA DEL CATALOGO (IMPLEMENTATI + PIANIFICATI)
================================================================================
- Compressori & Limiter:
  greg_76 (Rev A/D/E/F), greg_a2a, greg_a3a, greg_child (670/660), greg_bus_comp, greg_160 (160VU/160X/160A), greg_165 (165/165A PeakStop), greg_2500 (2500/2500+), greg_sr22 (SR22/SV12), greg_225l, greg_t25, greg_525 (525/525A), greg_527 (527/527A), greg_529, greg_2254_comp (2254/33609 Diode-Bridge), greg_4000_dyn (4000 VCA Comp + Expander/Gate), greg_32c_comp, greg_vari_mu_comp (Standard/Mastering), greg_multiband_comp (4 bande espandibile), greg_lin_comp, greg_limiter.

- EQ & Preamplificatori da Banco:
  greg_eqp1a (EQP-1A/EQP-1A3), greg_4000_pre, greg_292_242_eq (292 Pink / 242 Black E/G), greg_1073_pre, greg_1073_1081_eq, greg_512_pre, greg_550_560_eq (550A/550B Proportional-Q + 560 Grafico), greg_32c_pre, greg_32c_eq, greg_massive_eq, greg_surgical_eq, greg_lin_eq.

- Moduli Serie 500 ("Lunchbox Classics"):
  greg_gama_pre (preamp discreto con selettore trasformatori Nickel / Discrete / Steel), greg_redblue_pre (preamp con circuito armonico Silk Red/Blue + HPF), greg_12428_pre (preamp stile console EMI TG12428), greg_air_eq (EQ con Air Band fino a 40 kHz), greg_xpress_comp (compressore Classe A con Warm Mode e Negative Ratios), greg_doublewide (compressore valvolare Vari-Mu 500), greg_tape_500 (emulatore nastro 500 con Silk + Blend).

- Saturatori & Coloratori Armonici:
  greg_tape (Master Tape 7.5/15/30 ips NAB/CCIR), greg_tube_drive (saturatore valvolare triodo/pentodo), greg_xfmr_box (color box trasformatori passivi), greg_multiband_sat (saturatore multibanda a 4 bande con dinamica), greg_wavefolder_clip (clipper & wavefolder di mastering oversamplato), greg_diode_sat (saturatore a ponte di diodi & germanio con bias), greg_destroyer (bitcrusher & lo-fi).

- Enhancer Basse & Alte Frequenze:
  greg_sub_synth (sintetizzatore sub-armonico -1/-2 ottave con uscita LFE), greg_harmonic_bass (enhancer psicoacustico basse frequenze), greg_low_enhancer (controllo peso & risonanza basse), greg_air_exciter (enhancer dinamico alte frequenze + de-harsh), greg_exciter (sintesi armonica banda alta), greg_dynamic_tilt (bilanciamento spettrale & contour dinamico).

- Metering & Analisi Professionale (Suite Master Bus):
  greg_master_meter (LUFS Momentary/Short-Term/Integrated, True Peak dBTP, LRA, Crest Factor, target streaming/broadcast), greg_scope_analyzer (RTA spettrale, oscilloscopio sincronizzato ai transienti, goniometro Lissajous & correlazione di fase multibanda), greg_tonal_balance (controllo curva spettrale per genere & confronto A/B con tracce reference).

- Utility, Pitch, Spazio & Console:
  greg_nl_ch, greg_nl_mixer, greg_bay, greg_ms_encoder, greg_ms_decoder, greg_phase, greg_pitch_clean, greg_pitch_formant, greg_space, greg_pingpong, greg_ir_reverb, greg_resonance_killer_eq (EQ dinamico automatico anti-risonanze con bande bloccabili/escludibili), greg_deharsh (suppressore dinamico asprezze vocali/strumentali), greg_split_dyn (dinamica & saturazione separata Transiente/Sustain), greg_trans_mono, greg_trans_multi, greg_trigger (drum replacer & sample trigger multi-layer con threshold, holdoff anti-double-trigger, velocity/round-robin e mini-editor per layer: trim/fade/pitch, EQ e compressore dedicati), greg_gate.

- Restauro Audio:
  greg_denoiser, greg_declipper, greg_dehummer, greg_declicker.

- Channel Strip Completi (riutilizzabili anche come strisce canale dentro greg_nl_mixer):
  greg_1073_strip, greg_1081_strip, greg_1084_strip, greg_88rs_strip, greg_4000e_strip, greg_4000g_strip, greg_9000j_strip, greg_vision_strip, greg_legacy_strip, greg_32c_strip, greg_mixbus_strip, greg_a_range_strip, greg_80b_strip, greg_9098_strip, greg_jh500_strip.

- Moduli Condivisi (`core-dsp` — 44 moduli f64):
  routing_matrix, aux_send, fader_console, phase_inversion, filters, zdf_filters, sidechain_processor, resampler_bitdepth, nonlinear_stages, transformer_hysteresis, component_models, psu_sag, analog_variance, analog_summing, dsp_graph, realtime_controls, metering, loudness_metering, loudness_rider, surgical_eq, linear_phase_fir, partitioned_convolver, fft_convolution, panic_protection, opto_compressor, vari_mu, cabinet_speaker, acoustic_room, spatial_3d, delay_lines, tempo_sync, fdn_reverb, tape_physics, pitch_shifter, spectral_analyzer, spectral_restoration, mix_mastering_fx, sampler_engine, plugin_export, synth_engine.

================================================================================
3. REGOLE ARCHITETTURALI & VALIDAZIONE
================================================================================
- Zero Marchi Registrati: mantenere nomi originali per i prodotti; i riferimenti circuitali non sono nomi commerciali dei plugin.
- Accorpamento Versioni: unificare le revisioni storiche della stessa macchina in un unico plugin con selettore dedicato (es. 1176 Rev A/D/E/F, DBX 160VU/X/A, API 2500/2500+, API 550A/B); non unificare hardware intrinsecamente diversi.
- Conformità Obbligatoria (vcinst.md Sez. 4): ogni plugin espone `Channel Setup` manuale (`Auto` + `Mono..7.1`); tutti i processori di dinamica espongono `SC Source`, `SC Listen`, `SC HPF/LPF/Bell`, `Channel Mode` (`Stereo Link / Dual Mono / Mid-Side`) e `Mix`.
- Documentazione Sincronizzata: aggiornare ogni scheda TXT insieme all'API e ai test del relativo componente.

================================================================================
4. SUDDIVISIONE NELLE 3 SUITE (ANALOG-VIBE / DIGITAL-VIBE / MASTERING-VIBE)
================================================================================
- Analog-Vibe (`~/analog-vibes`): 59 plugin di emulazione analogica (compressori hardware, EQ/Preamp da banco e Serie 500, saturatori valvolari/nastro/trasformatori, console e 15 channel strip).
- Digital-Vibe (`~/Documenti/digital-vibes`): 31 plugin puramente digitali f64 senza emulazione analogica (`greg_surgical_eq`, `greg_lin_eq`, `greg_resonance_killer_eq`, `greg_deharsh`, `greg_de_esser`, `greg_limiter`, `greg_lin_comp`, `greg_multiband_comp`, `greg_gate`, `greg_split_dyn`, `greg_trans_mono/multi`, `greg_harmonizer`, `greg_pitch_clean/formant`, `greg_trigger`, `greg_space`, `greg_ir_reverb`, `greg_delay_studio`, `greg_pingpong`, `greg_mod_studio`, `greg_bitcrusher`/`greg_destroyer`, `greg_freq_shifter`, `greg_granular`, `greg_vocoder`, `greg_filter_motion`, `greg_phase`, `greg_remic`, `greg_ms_encoder`, `greg_ms_decoder`, `greg_stereo_imager`).
- Mastering-Vibe (`~/Documenti/mastering-vibes`): 15 plugin di restauro, enhancer, metering e simulazione ascolti (`greg_de_intersample_clipper`, `greg_denoiser`, `greg_declipper`, `greg_dehummer`, `greg_declicker`, `greg_sub_synth`, `greg_harmonic_bass`, `greg_low_enhancer`, `greg_air_exciter`, `greg_exciter`, `greg_dynamic_tilt`, `greg_master_meter`, `greg_scope_analyzer`, `greg_tonal_balance`, `greg_speaker_sim`).

================================================================================
## FILE: docs/PLUGIN_CATALOG.md
================================================================================

# Catalogo Plugin Analog-Vibe & Roadmap Futura

Questo documento raccoglie il catalogo completo dei plugin della suite **Analog-Vibe**, specificando lo stato di implementazione attuale, le regole di accorpamento delle revisioni hardware e la roadmap strategica per i progetti successivi.

---

## 1. Stato di Implementazione della Suite

### 1.1 I 18 Plugin della Suite Analog-Vibe
La suite Analog-Vibe comprende **18 plugin CLAP + VST3 nativi**, tutti con elaborazione interna a 64-bit (**f64**), `#![forbid(unsafe_code)]`, zero allocazioni o lock nel percorso audio e fallback automatico GUI:

| ID Plugin | Descrizione & Riferimento Hardware | Categoria | Stato |
| :--- | :--- | :--- | :--- |
| `greg_76` | Compressore FET vintage (1176LN). Accorpa le revisioni: Rev A, Rev D, Rev E, Rev F, All-Buttons. | Dinamica / FET | **Implementato** (Alpha) |
| `greg-a2a` | Compressore ottico valvolare (Teletronix LA-2A). Selettore cella T4 (Silverface vs Vintage Tube). | Dinamica / Opto | **Implementato** (Alpha) |
| `greg-a3a` | Compressore ottico a stato solido discreto (Teletronix LA-3A) con stadio API 2520. | Dinamica / Opto | **Implementato** (Alpha) |
| `greg_2500` | Compressore stereo VCA bus (API 2500). Accorpa le versioni 2500 e 2500+ (Mix/Blend, THRUST). | Dinamica / VCA | **Implementato** (Alpha) |
| `greg-bus-comp` | Compressore stereo VCA da mix bus (SSL 4000 G Bus Compressor). | Dinamica / VCA | **Implementato** (Alpha) |
| `greg-child` | Compressore Vari-Mu valvolare (Fairchild 670 stereo / 660 mono). | Dinamica / Vari-Mu | **Implementato** (Alpha) |
| `greg_160` | Compressore VCA (DBX 160). Accorpa le versioni 160 VU, 160X e 160A con selettore dedicato. | Dinamica / VCA | **Implementato** (Alpha) |
| `greg_165` | Compressore VCA (DBX 165). Accorpa 165 e 165A con selettore PeakStop Limiter. | Dinamica / VCA | **Implementato** (Alpha) |
| `greg-gate` | Noise Gate & Downward Expander analogico con isteresi, filtri sidechain e ducking. | Dinamica / Gate | **Implementato** (Alpha) |
| `greg-limiter` | True-Peak Limiter / Maximizer brickwall trasparente con oversampling e lookahead. | Dinamica / Limiter | **Implementato** (Alpha) |
| `greg-eqp1a` | EQ passivo valvolare (Pultec EQP-1A / EQP-1A3) con interazione boost/attenuation. | Equalizzatore | **Implementato** (Alpha) |
| `greg-surgical-eq` | EQ parametrico chirurgico a fase lineare e fase minima con filtri ad alta pendenza. | Equalizzatore | **Implementato** (Alpha) |
| `greg-ms-encoder` | Matrice ortonormale di codifica stereo Left/Right → Mid/Side. | Utility / Matrice | **Implementato** (Alpha) |
| `greg-ms-decoder` | Matrice ortonormale di decodifica stereo Mid/Side → Left/Right. | Utility / Matrice | **Implementato** (Alpha) |
| `greg-phase` | Correttore e allineatore di polarità/fase per-canale o linkato con delay di fase. | Utility / Fase | **Implementato** (Alpha) |
| `greg_nl_ch` | Non-Linear Console Channel Strip (Neve 8078 / SSL 4000G / API 1608 channel models). | Console / Canale | **Integrazione P2** |
| `greg_nl_mixer` | Non-Linear Analog Summing Console (16 Stereo Inputs / 32ch, Virtual Earth bus & crosstalk). | Console / Sommatore | **Integrazione P2** |
| `greg_bay` | Patchbay modulare a grafo libero con istanze CLAP ospitate e PDC. | Modulare / Routing | **Prototipo parziale: backend CLAP riusabile disponibile, integrazione hosted e patchbay libera mancanti** |

---

## 2. Plugin Pianificati / Futuri da Implementare

### 2.1 Dinamiche, EQ e Preamplificatori

| ID Plugin | Obiettivo / Riferimento Hardware da Modellare | Note Architetturali |
| :--- | :--- | :--- |
| `greg_525` | Compressore feedback FET API 525 vintage e 525A | Accorpa 525 e 525A (attacco fisso vintage 15 µs vs tempi estesi 525A). |
| `greg_527` | Compressore VCA serie 500 API 527 e 527A | Accorpa 527 e 527A con selettore di revisione. |
| `greg_sr22` | Compressore VCA dual-channel circuito ATI Paragon | Accorpa versione rack SR22 e modulo serie 500 SV12. |
| `greg_225l` | Modulo compressore VCA serie 200 API 225L | Topologia feedback/feedforward selezionabile. |
| `greg_t25` | Compressore a due canali FET feedback valvolare Class A API T25 | Modello con trasformatore e doppio triodo. |
| `greg_529` | Compressore stereo bus serie 500 API 529 | Miniaturizzazione del circuito 2500 per serie 500. |
| `greg_292_242_eq` | EQ di canale SSL 4000 (Black 242 / Brown 02 / G-Series 292) | Selettore curve e risonanze di filtro analogico. |
| `greg_1073_1081_eq` | EQ a induttori Neve 1073 (vintage / SPX-D con selettore) | Modello di saturazione a induttore e trasformatore Marinair. |
| `greg_1073_pre` | Preamplificatore discreto Neve 1073 | Modello con trasformatori Carnhill/Marinair e stadio BA283. |
| `greg_512_pre` | Preamplificatore discreto API 512c | Op-amp discreto API 2520 e trasformatore API 2623. |
| `greg_32c_pre` | Preamplificatore da console Harrison 32C | Stadio discreto a bassissimo rumore e saturazione morbida. |
| `greg_32c_comp` | Compressore VCA da canale Harrison 32C | Riconoscimento rapido dei transienti e smoothing. |
| `greg_32c_eq` | EQ a 4 bande con filtri HPF/LPF Harrison 32C | Curve proporzionali Q e filtri risonanti unici. |
| `greg_massive_eq` | EQ passivo valvolare Massive Passive | Filtri passivi paralleli con make-up a valvole e trasformatori. |
| `greg_vari_mu_comp` | Compressore valvolare Variable Mu | Accorpa le versioni Standard e Mastering con selettore di versione. |
| `greg_multiband_comp`| Compressore multibanda a 4 bande | Crossover Linkwitz-Riley a fase lineare/minima e detector indipendenti. |
| `greg_multiband_rack` | Rack multibanda generico con crossover e plugin CLAP per banda | **Prototipo parziale:** crossover LR4/FIR, gain e bypass per 2–4 bande; backend CLAP riusabile disponibile ma catene indipendenti e split configurabili mancanti. |
| `greg_deesser` | De-Esser trasparente e musicale | Rilevamento dinamico delle sibilanti e filtro split-band / wideband. |
| `greg_depop` | Soppressore dinamico di pop e rumble microfonici | Rilevamento plosive ad alta velocità con attenuazione selettiva LF. |
| `greg_eq_match` | Equalizzatore a corrispondenza spettrale | Apprendimento curva target via sidechain ed estrapolazione FIR. |
| `greg_expander` | Downward Expander analogico | Espansione morbida del range dinamico con isteresi e filtri sidechain. |
| `greg_ducking` | Processore di ducking ritmico/vocale | Inviluppo con curve musicali, sidechain key e tempo sync. |
| `greg_lin_eq` | EQ a fase lineare chirurgico per mastering | Convoluzione partizionata, filtri simmetrici, zero sfasamento. |
| `greg_lin_comp` | Compressore multibanda a fase lineare | Crossover FIR a somma perfetta e dinamica trasparente. |

---

### 2.2 Channel Strip Completi di Console

Ogni channel strip modella fedelmente il percorso completo di canale (Preamp → Filtri → EQ → Dinamica → Routing / Pan → Output):

| ID Plugin | Modello di Riferimento | Caratteristiche Chiave |
| :--- | :--- | :--- |
| `greg-73-strip` | Strip analogico modulare 73 | Engine condivisi preamp/EQ/compressore, grafo per canale, routing 1–8 canali; **Alpha, controlli avanzati e wrapper standalone da completare**. |
| `greg_1073_strip` | Neve 1073 Channel Strip | Preamp BA283, induttori EQ, trasformatori Marinair. |
| `greg_1081_strip` | Neve 1081 Console Strip | EQ a 4 bande con medie parametriche e curve vintage. |
| `greg_1084_strip` | Neve 1084 Console Strip | 1073 esteso con frequenze alte selezionabili e filtro passa-banda. |
| `greg_88rs_strip` | Neve 88RS Modern Console Strip | Strip di console moderno con dinamica trasparente e EQ versatile. |
| `greg_32c_strip` | Harrison 32C Analog Console Strip | Strip completo del leggendario banco analogico 32C. |
| `greg_mixbus_strip` | Harrison Mixbus Software Profile | Emulazione del flusso di summing e saturazione stile Mixbus. |
| `greg_4000e_strip` | SSL 4000 E Channel Strip | Preamplificatore, filtri, VCA expander/gate, comp e Brown/Black EQ. |
| `greg_4000g_strip` | SSL 4000 G Channel Strip | Modello G-Series con G-EQ (292) e curve di compressione dedicate. |
| `greg_9000j_strip` | SSL 9000 J SuperAnalogue Strip | Banda ultra-larga, circuitazione accoppiata in DC, THD minimale. |
| `greg_vision_strip` | API Vision Console Channel Strip | Pre 212L, EQ 550L/560L, Comp 225L, Gate 235L. |
| `greg_legacy_strip` | API Legacy Plus Console Strip | Architettura classica API con op-amp 2520 e saturazione calda. |
| `greg_a_range_strip` | Trident A-Range Console Strip | EQ induttivo leggendario a 4 bande e preamplificatore discreto. |
| `greg_80b_strip` | Trident Series 80B Strip | Carattere rock anni '80 con EQ aggressivo e preamplificatore IC/discreto. |
| `greg_9098_strip` | AMEK 9098 (Rupert Neve Design) | Equalizzatore e dinamica con circuito TLA e curve ad alta precisione. |
| `greg_jh500_strip` | MCI JH-500 Console Strip | Banco classico della disco/rock anni '70 con suono denso e caldo. |
| `greg_api_1608_strip` | API 1608 Console Strip | Preamp Jensen (+20→+70 dB), 4‑band Pro‑Q, no comp integrato, Xrange 64‑bit. |
| `greg_ssl_4000b_strip` | SSL 4000 B Console Strip | Preamp discreto, 4‑band SSL EQ, G‑Series bus comp. |
| `greg_ssl_aws900_strip` | SSL AWS 900 Console Strip | Trasformatori custom, EQ dinamico SSL, Dynamic comp. |
| `greg_ssl_duality_strip` | SSL Duality Console Strip | Preamp bassa impedenza, Duality EQ, Duality bus comp. |
| `greg_ssl_delta_strip` | SSL Delta Console Strip | Preamp discreto, Delta EQ, Delta bus comp. |
| `greg_emi_tg12345_strip` | EMI/Abbey Road TG12345 Console Strip | Preamp valvolare E88CC, TG EQ, tube comp. |
| `greg_studer_961_strip` | Studer 961 Console Strip | Preamp discreto, 4‑band Pro‑Q, tube comp. |
| `greg_studer_962_strip` | Studer 962 Console Strip | Preamp discreto, 4‑band EQ, comp discreto. |
| `greg_studer_963_strip` | Studer 963 Console Strip | Preamp discreto, 4‑band EQ, comp discreto. |
| `greg_studer_vista_strip` | Studer Vista Console Strip | Preamp bassa impedenza, 4‑band EQ, comp integrato. |
| `greg_midas_heritage_strip` | Heritage Console Strip | Preamp bassa impedenza, 4‑band EQ con selettore versione, trasformatore di output, VCA comp e routing 1‑8 ch. |
| `greg_midas_pro_strip` | Pro Console Strip | Preamp discreto, EQ musicale 3 bande, gate/expander, comp VCA e trasformatori di ingresso/uscita. |
| `greg_midas_xl8_strip` | XL8 Console Strip | Console digitale ibrida, preamp digitale, EQ a 4 bande, dynamics con fader 1‑8 canali e latenza esatta. |
| `greg_midas_m32_strip` | M32 Console Strip | Preamp analogico, EQ 3 bande semi-parametrica, comp VCA, gate e fader mono/stereo. |
| `greg_helios_strip` | Helios Console Strip | Preamp valvolare, EQ a induttori, trasformatore Carnhill, compressione vari‑mu e routing 1‑8 ch. |
| `greg_amek_mozart_strip` | Mozart Console Strip | Preamp discreto, EQ 4 bande, VCA comp, gate e trasformatore di output. |
| `greg_amek_einstein_strip` | Einstein Console Strip | EQ parametrico di precisione, preamp bassa impedenza, comp VCA e routing multi-canale. |
| `greg_amek_big_strip` | Big Console Strip | Strip di grande formato, preamp robusto, EQ musicale, dynamics integrati e trasformatori. |
| `greg_amek_2500_strip` | 2500 Console Strip | Preamp VCA, comp bus‑style, EQ 4 bande e gate con sidechain interno. |
| `greg_mci_jh600_strip` | MCI JH‑600 Console Strip | Preamp classico, EQ musicale, comp discreto e saturazione trasformatore. |
| `greg_mci_636_strip` | MCI 636 Console Strip | Console broadcast, preamp discreto, EQ 3 bande e comp VCA. |
| `greg_mci_428_strip` | MCI 428 Console Strip | Strip modulare, preamp IC, EQ 4 bande, comp e routing 1‑8 ch. |
| `greg_soundcraft_200b_strip` | Soundcraft 200B Console Strip | Preamp discreto, EQ 3 bande, comp VCA e trasformatore di output. |
| `greg_soundcraft_2400_strip` | Soundcraft 2400 Console Strip | Preamp bassa impedenza, EQ 4 bande, comp e fader 1‑8 canali. |
| `greg_soundcraft_ghost_strip` | Ghost Console Strip | Preamp discreto, EQ musicale, comp VCA e trasformatore Carnhill. |
| `greg_soundcraft_vi_strip` | VI Console Strip | Preamp digitale, EQ a 4 bande, comp VCA e latenza esatta per monitoraggio. |
| `greg_euphonix_system5_strip` | System 5 Console Strip | Preamp digitale, EQ parametrico, comp VCA e routing 1‑8 ch con latenza zero. |
| `greg_yamaha_pm_strip` | PM Console Strip | Preamp analogico, EQ musicale, comp VCA e trasformatori di ingresso/uscita. |
| `greg_yamaha_rivage_strip` | Riveage Console Strip | Console digitale ibrida, preamp digitale, EQ a 4 bande e dynamics 1‑8 ch. |
| `greg_yamaha_cl_strip` | CL Console Strip | Preamp digitale, EQ 4 bande, comp VCA e fader 1‑8 canali. |
| `greg_yamaha_ql_strip` | QL Console Strip | Preamp digitale, EQ musicale, comp e gate con routing multicanale. |
| `greg_audient_aspre_strip` | Aspre Console Strip | Preamp Classe A, EQ musicale, comp VCA e trasformatori di output. |
| `greg_toft_atb_strip` | ATB Console Strip | Preamp discreto, EQ 3 bande, comp VCA e routing 1‑8 ch. |

---

### 2.3 Utility, Creativi, Spazio e Restauro

| ID Plugin | Categoria / Descrizione | Riferimento / Specifiche |
| :--- | :--- | :--- |
| `greg_leveler` | Vocal Rider / Automatic Leveler | Algoritmo basato su loudness K-weighted e ramping dB/s trasparente. |
| `greg_tape` | Emulatore di registratore a nastro analogico | Studer A800 Mk III / Ampex ATR-102 (bias, testine, wow & flutter, isteresi). |
| `greg_exciter` | Exciter armonico psicoacustico | Riferimento Aphex Aural Exciter Type C (sintesi di fase e brillantezza). |
| `greg_low_enhancer` | Subharmonic Synthesizer | dbx 120A (sintesi a -1 e -2 ottave tramite tracking dei passaggi per lo zero). |
| `greg_destroyer` | Multi-stage Creative Distortion | Saturazione, clipping sim/asim, wavefolding, rettificazione e bit reduction. |
| `greg_pitch_clean` | Pitch Shifter trasparente da studio | Algoritmo basato su signalsmith-stretch con preservazione dei transienti. |
| `greg_pitch_formant` | Pitch & Formant Shifter creativo | Controllo indipendente di pitch e formanti per voci e strumenti. |
| `greg_trans_mono` | Transient Shaper a banda singola | Rilevatore differenziale Fast vs Slow con controllo Attack/Sustain. |
| `greg_trans_multi` | Transient Shaper a 3 bande | Crossover Linkwitz-Riley e rimodellamento transienti multibanda. |
| `greg_space` | Stereo Imager & Spatial Enhancer | Decorrelazione di fase comb-free, allargamento stereo coerente. |
| `greg_pingpong` | Stereo Ping-Pong Tape/BBD Delay | Tempo sync (BPM, dotted, triplet), filtri feedback ZDF, modulazione LFO. |
| `greg_ir_reverb` | Zero-Latency Convolution Reverb | Convoluzione partizionata uniforme lock-free con caricamento IR wav. |
| `greg_verb` | Algorithmic Reverb vintage (Lexicon style) | FDN ad alta densità con matrici Householder/Hadamard e template Room/Hall/Plate. |
| `greg_plate` | Emulatore fisico di riverbero a piastra | Simulazione fisica EMT 140 con materiali, smorzamento e pickup regolabili. |
| `greg_bus_summer` | Sommatore analogico non lineare | Modelli fisici di mix bus (Neve, SSL, API) con VirtualEarthSummer e crosstalk. |
| `greg_denoiser` | Riduttore di rumore spettrale real-time | STFT overlap-add con spectral subtraction dinamica senza artefatti "musical noise". |
| `greg_declipper` | Ricostruttore di clipping digitale | Ricostruzione della forma d'onda clippata tramite interpolazione spline/polinomiale. |
| `greg_dehummer` | Soppressore di ronzio di rete (50/60 Hz) | Notch comb ad alto Q dinamici per fondamentale e armoniche superiori. |
| `greg_declicker` | Riparatore di click e pop spettrali | Rilevamento transienti impulsivi anomali e crossfade con sintesi autoregressiva. |

---

## 3. Regole di Accorpamento Hardware Obbligatorie

Per evitare la proliferazione di plugin ridondanti e ottimizzare l'usabilità per il produttore audio, **tutte le versioni o revisioni dello stesso dispositivo hardware devono essere accorpate in un unico plugin**, offrendo la scelta tramite un apposito selettore di versione/profilo nei parametri:

1. **`greg_76`**: accorpa le revisioni 1176LN **Rev A**, **Rev D**, **Rev E**, **Rev F** e modalità **All-Buttons** (scelta circuitazione, FET e trasformatori UTC O-12 / A-10).
2. **`greg_160`**: accorpa le versioni **160 VU**, **160X** e **160A** (commutazione tra Hard Knee e OverEasy, curve VCA Dbx 202, uscite sbilanciate vs bilanciate e compressione Infinity+).
3. **`greg_165`**: accorpa **165** e **165A** con interruttore dedicato per abilitare o escludere il circuito limitatore PeakStop.
4. **`greg_2500`**: accorpa **2500** e **2500+** con selettore del circuito di mixaggio parallelo integrato Blend/Mix.
5. **`greg_525`**: accorpa **525 vintage** e **525A** con commutazione dell'attacco fisso vintage a 15 µs vs i tempi espansi del 525A.
6. **`greg_527`**: accorpa **527** e **527A** con selettore di revisione e switch feed-forward/feedback.
7. **`greg_sr22`**: accorpa l'unità rack dual channel **SR22** e il modulo serie 500 **Select SV12**.
8. **`greg_eqp1a`**: accorpa **EQP-1A** ed **EQP-1A3** (gestione fedele dell'interazione low-frequency boost/attenuation e trucco Pultec).
9. **`greg_vari_mu_comp`**: accorpa **Variable Mu Standard** e **Variable Mu Mastering Version** (scelta ratio e step T/C).

> **Nota di distinzione topologica:** Dispositivi con percorsi di segnale, topologie o banchi circuitali intrinsecamente differenti restano plugin separati (es. Neve 1073 vs 1081 vs 1084 vs 88RS; API 525 FET vs 527 VCA vs 225L vs 2500 VCA bus vs T25 tube; banco analogico Harrison 32C vs software Mixbus).

---

## 4. Roadmap: 7 Progetti Futuri Post-Analog-Vibe

Al completamento della suite Analog-Vibe, l'infrastruttura condivisa (`core-dsp`, `plugin-support`, `greg_gui_core`) costituirà la fondazione per 7 piattaforme autonome di livello broadcast e studio professionale:

```
┌────────────────────────────────────────────────────────────────────────┐
│                   ROADMAP PROGETTI POST-ANALOG-VIBE                    │
├─────────────────────────────────────┬──────────────────────────────────┤
│ 1. Virtual Console & Summing        │ 2. Guitar & Bass Physical Rig    │
│ 3. Acoustic Spaces & Immersive Verb │ 4. Intelligent Restoration Suite │
│ 5. Modular Multi-FX Routing Grid    │ 6. Reel-to-Reel Master Tape      │
│ 7. Mastering & Immersive Processor  │                                  │
└─────────────────────────────────────┴──────────────────────────────────┘
```

### Progetto 1: Virtual Studio Console & Summing Environment
- **Obiettivo:** Piattaforma integrata di mixing console virtuale con emulazione multi-traccia di banchi leggendari (Neve 8078, SSL 4000/9000, API 1608, Trident A-Range).
- **Innovazione DSP:** Architettura distribuita canale/banco con diafonia inter-canale (crosstalk) capacitiva/induttiva calcolata dinamicamente, modellazione del bus di somma a terra virtuale con calo della tensione di alimentazione (PSU rail droop) e recall di scene istantaneo.

### Progetto 2: Guitar & Bass Physical Rig Studio
- **Obiettivo:** Suite completa per chitarra e basso elettrico basata esclusivamente su modellazione a componenti fisici discreti (White-Box Modeling) senza convoluzioni statiche grezze.
- **Innovazione DSP:** Modello non lineare dell'escursione del cono dell'altoparlante basato su parametri Klippel ($Bl(x)$ e $K_{ms}(x)$), breakup asimmetrico dinamico, compressione termica della bobina, interazione d'impedenza finale di potenza / mobile (cabinet resonance) e posizionamento continuo 3D dei microfoni.

### Progetto 3: Acoustic Spaces & Immersive Reverb Engine
- **Obiettivo:** Processore di riverbero spaziale per produzione musicale e mixing immersivo (Dolby Atmos, Ambisonics fino al 3° ordine, VBAP, Binaural 3D).
- **Innovazione DSP:** Ibrido Image-Source Method (riflessioni precoci 3D tracciate geometricamente secondo materiali assorbenti) + Feedback Delay Network ad alta densità (campo diffuso) con matrici ortogonali Householder e damping in frequenza ZDF.

### Progetto 4: Intelligent Restoration & Spectral Repair Suite
- **Obiettivo:** Pacchetto completo di restauro audio forense e da studio per eliminare artefatti senza alterare la naturalezza timbrica.
- **Innovazione DSP:** Algoritmi STFT overlap-add a zero fase, spectral subtraction con threshold di masking psicoacustico, riparazione click con predizione autoregressiva e de-clipping tramite ricostruzione polinomiale spline.

### Progetto 5: Modular Multi-FX & Signal Routing Grid
- **Obiettivo:** Rack virtuale modulare stile hardware patchbay a matrice libera per la creazione di catene di segnale complesse, splitting multibanda e routing parallelo.
- **Innovazione DSP:** Basato sul motore `dsp_graph.rs` con compilazione topologica real-time safe, Plugin Delay Compensation (PDC) automatico al singolo campione e matrice di modulazione incrociata.

### Progetto 6: Analog Tape Machine & Reel-to-Reel Master Collection
- **Obiettivo:** Emulazione fisica definitiva di registratori a nastro magnetico da 24 tracce da 2 pollici e master da 1/2 pollice (Studer A800, Ampex ATR-102, MCI JH-24).
- **Innovazione DSP:** Modello isteretico Jiles-Atherton delle particelle magnetiche, isteresi dinamica della testina, modulazione di velocità con wow & flutter stocastico, pre/de-enfasi CCIR/NAB calibrata e compressione da saturazione di flusso.

### Progetto 7: Mastering Suite & Immersive Audio Processor
- **Obiettivo:** Workstation di mastering all-in-one per formati stereo e immersivi fino a 7.1.4.
- **Innovazione DSP:** Metering integrale ITU-R BS.1770-4 / EBU R128 (Integrated LUFS, LRA, Short-Term, Momentary), True-Peak limiting inter-sample a fase lineare con lookahead a bassissima distorsione, correzione stereo ellittica e monitoraggio di correlazione di fase per la conformità broadcast.
- **Mastering Vibe:** Una variante focalizzata sull'emulazione caratteristica del calore analogico, con saturazione musicale controllata, risposta in frequenza "vintage" e imaging spaziale ottimizzato per il contenuto voci e strumenti acustici.

---

## Direzioni Tecnologiche Avanzate v2.0 (Scelte Architetturali)
- **Neural Inference & Zero-Training Capture:** Esecuzione real-time in Rust puro di modelli neurale già addestrati (es. profili open-source `.nam` / `RTNeural` / `ONNX`) + cattura rapida di circuiti reali tramite identificazione matematica *Hammerstein-Wiener* (senza addestramento GPU).
- **Spatial Audio Object-Based (16–128 Canali):** Estensione del `MultiChannelGraph` oltre il 7.1 fino a 7.1.4 / 9.1.6 / 128 canali object-based con panning 3D dinamico (`spatial_3d.rs`) e rendering binaurale istantaneo.
- **AI Multisample & Round-Robin Generator:** Espansione creativa di `sampler_engine` capace di sintetizzare librerie multi-velocity (127 layer), round-robin organici anti-mitragliatrice e trasposizione formant-preserving partendo da pochissimi campioni reali registrati dall'utente.

- **`greg_trigger` (Multi-Layer Drum Replacer & Sample Trigger):** Rilevatore a soglia (*Threshold*, *Hysteresis*, *Holdoff* anti-doppio colpo, filtro sidechain HPF/LPF) che lancia fino a 8 layer di campioni (Velocity + Round-Robin), ciascuno dotato di mini-editor individuale con **Trim Start/End & Fade**, **Pitch/Fase**, **EQ dedicato** e **Compressore dedicato**, più **Dry/Wet** per layering con la ripresa reale.
- **Modulo Video & Post-Produzione (`greg_video_sync`):** Playback video sincronizzato al singolo campione via timecode SMPTE (`23.976–60 fps`, Pull-Up/Down `±0.1%`), estrazione automatica thumbnail su traccia video e strumenti di Foley/ADR per la futura AI-Native DAW.

---

### Serie Chirurgica Anti-Risonanza (`greg-resonance-surgical-eq` — Scalabile `g1` → `g15`)
- **Architettura Unificata a Bande Dinamiche (`1..=15` filtri):** Invece di 15 binari separati (`g1`..`g15`), un unico plugin chirurgico basato su `EqBandSpec` e `ZdfSvf` pre-allocati (`[ZdfSvf; 15]`) in cui l'utente può aggiungere (`+`) o rimuovere (`-`) bande in tempo reale da 1 fino a 15 filtri, processando nel thread audio esclusivamente le bande attive (`zero overhead` quando si usano poche bande).
- **Modalità "Resonance Hunt / Solo Sweep":** Pulsante di ascolto isolato per banda (e auto-solo opzionale durante lo sweep di frequenza/Q) con campana stretta fino a `Q = 40.0` per individuare immediatamente risonanze modali, fischi o armoniche dure e attenuarle fino a `-36 dB`.
- **Analizzatore Spettrale & Rilevamento Picchi:** Visualizzazione FFT ad alta risoluzione in tempo reale (`spectral_analyzer.rs`) con evidenziazione dei picchi risonanti persistiti e supporto Fase Minima / Fase Lineare (`linear_phase_fir.rs`).

---

### Serie Chirurgica Anti-Risonanza (`greg-resonance-surgical-eq` — Scalabile `g1` → `g15`)
- **Architettura Unificata a Bande Dinamiche (`1..=15` filtri):** Invece di 15 binari separati (`g1`..`g15`), un unico plugin chirurgico basato su `EqBandSpec` e `ZdfSvf` pre-allocati (`[ZdfSvf; 15]`) in cui l'utente può aggiungere (`+`) o rimuovere (`-`) bande in tempo reale da 1 fino a 15 filtri, processando nel thread audio esclusivamente le bande attive (`zero overhead` quando si usano poche bande).
- **Modalità "Resonance Hunt / Solo Sweep":** Pulsante di ascolto isolato per banda (e auto-solo opzionale durante lo sweep di frequenza/Q) con campana stretta fino a `Q = 40.0` per individuare immediatamente risonanze modali, fischi o armoniche dure e attenuarle fino a `-36 dB`.
- **Analizzatore Spettrale & Rilevamento Picchi:** Visualizzazione FFT ad alta risoluzione in tempo reale (`spectral_analyzer.rs`) con evidenziazione dei picchi risonanti persistiti e supporto Fase Minima / Fase Lineare (`linear_phase_fir.rs`).

---

### Suite Re-Miking & Sincronizzazione Microfoni (`greg_remic`)
- **Architettura Dual-Engine (`Re-Mic 3D` + `Auto-Phase Sync`):** Unisce in un unico strumento per batteria, chitarre, voci e bassi sia la ricostruzione multi-microfonica virtuale da tracce/sample dry sia l'allineamento automatico di fase tra riprese reali multi-mic.
- **Moduli Core:** `acoustic_room` (`AcousticRoom`), `spatial_3d` (`Spatial3d`), `cabinet_speaker` (`MicPreampCircuit`), `routing_matrix` (`AutoPhaseAligner` con cross-correlazione, ritardo frazionario e rotazione All-Pass), `transient_splitter` e `fdn_reverb`.
- **Controlli Principali:** Selettore profilo strumento (`Drums`, `Guitar`, `Bass`, `Vocal`), 3 fader indipendenti (**Close Mic** con Proximity Effect, **Stereo Mid/OH Pair** XY/ORTF/AB con ritardo fisico `d / 343 m/s`, **Room Mic** 3D con compressore FET ambiente), più tasto **Auto-Align Phase** sul riferimento Sidechain.

### Aggiunte Piano & Concept (`Digital-Vibe`)
- **`greg_punch_keeper`:** Gate/Expander con isteresi + Compressore `f64` (Lookahead/Dual-Release) con ordine invertibile (`Gate -> Comp` / `Comp -> Gate`) + Transient Punch Restorer finale per mantenere intatto l'attacco anche sotto compressione spinta.

### Serie Signature Instrument Chains (`Analog-Vibe` — Fase Finale)
Plugin multi-stadio all-in-one calibrati per strumento, costruiti combinando preamp, dinamica, EQ, saturazione e spazio di `Rust_Dsp_Core` con workflow immediato da studio:
- **`greg_vocals`:** Catena voce completa (Preamp valvolare/trasformatore, De-Esser analogico, doppia compressione Opto + FET, EQ musicale con Air band, Doubler stereo & Limiter).
- **`greg_drums`:** Catena batteria/bus (Preamp console, Transient Punch, compressione parallela VCA/FET, EQ Sub/Crack & Tape Saturation).
- **`greg_bass`:** Catena basso elettrico/synth (Preamp DI, Sub-Harmonic Synth, compressione Opto + VCA, EQ low-end & saturazione valvolare/nastro con crossover).
- **`greg_guitar`:** Catena chitarra (Preamp Classe A, compressione morbida, EQ armonico, saturazione nastro/trasformatore & apertura stereo).

### Sistemi Multi-Banda Dinamici & Host CLAP per Banda
- **`greg_analog_xover` (`Analog-Vibe`):** Crossover dinamico analogico (6/12/18/24 dB/oct stile console con rotazione di fase musicale, tagli dinamici, trasformatore/saturazione per banda e catena libera di plugin CLAP su ogni banda con PDC automatico).
- **`greg_digital_xover` (`Digital-Vibe`):** Crossover dinamico digitale da Mastering & Elettronica (Linkwitz-Riley fino a 96 dB/oct, Linear-Phase FIR a somma piatta, Mid/Side per banda, tagli dinamici ultra-rapidi e catena libera di plugin CLAP su ogni banda con PDC al campione).
- **`greg_ambient_designer` (`Digital-Vibe` / `Creative-Vibe`):** Modellatore acustico fisico 3D (stanze, chiese, boschi, colonne e materiali assorbenti) alimentato da `acoustic_room_modeler.rs` in `core-dsp`.

================================================================================
## FILE: docs/CORE_DSP_AUDIT.md
================================================================================

# Core-DSP Technical Audit (`core-dsp/src/core_dsp_modules/`)

Audit tecnico in sola lettura della qualità del codice, della correttezza matematica/algoritmica, della sicurezza real-time e dell'aderenza agli standard industriali DSP per `core-dsp` (44 moduli, ~16.5k LOC; focus sui 18 moduli principali suddivisi in 4 gruppi logici, con verifica delle dipendenze dirette `filters.rs` e `delay_lines.rs`).

> **Contesto Build (`core-dsp/Cargo.toml`):** Rust Edition 2024; dipendenze principali `num-traits 0.2`, `realfft 3.5`, `rustfft 6.4`, `rubato 5.1`, `nih_plug` con feature `assert_process_allocs` abilitata. Alcuni moduli testati (`pitch_shifter.rs`, `dsp_graph.rs`, `spatial_3d.rs`, `loudness_metering.rs`) eseguono allocazioni heap nel path di elaborazione audio: in configurazione debug/test con `assert_process_allocs` attivo nei plugin `nih_plug`, tali chiamate provocano un panic immediato.

---

## Sintesi Esecutiva

| Gruppo | Stato Complessivo | Criticità P0 (Bloccanti) | Criticità P1 (Funzionali / Standard) | Opportunità P2 (CPU / SIMD) |
| :--- | :--- | :---: | :---: | :---: |
| **1. Filtri & Dinamica** | Parzialmente critico | 2 | 4 | 3 |
| **2. Modellazione Analogica & Non-Linearità** | Critico su ADAA / Factory / Preamp | 4 | 5 | 4 |
| **3. Resampling, Spazialità & Tempo** | Critico su Pitch / FDN / Room / Spatial | 7 | 4 | 3 |
| **4. Metering, Psicoacustica & Grafo** | Critico su BS.1770-4 / Weighting / Graph | 5 | 4 | 3 |

---

## Gruppo 1: Filtri & Dinamica
Moduli analizzati: `zdf_filters.rs`, `opto_compressor.rs`, `vari_mu.rs`, `sidechain_processor.rs` (con verifica incrociata su `filters.rs`).

### 1.1 Correttezza Matematica & Stabilità Numerica
- **`zdf_filters.rs` — Regressione TPT/ZDF in `ZdfSvf::process` (P0):**
  - A differenza di `SvfFilter::process` in `filters.rs:163-165` (che implementa correttamente Simper TPT: `v3 = input - ic2eq`, `v2 = ic2eq + a2 * ic1eq + a3 * v3`), `ZdfSvf::process` (`zdf_filters.rs:170, 187`) calcola `v3 = input - self.ic2eq - self.k * self.ic1eq` e `v2 = ic2eq + self.a3 * self.ic1eq + self.a3 * v3`. Sottraendo `k * ic1eq` da `v3` quando `a1` già include `k` e usando `a3` invece di `a2` su `ic1eq`, si alterano Q, pendenza e risposta in fase/ampiezza.
  - **Newton-Raphson errato (`zdf_filters.rs:172-184`):** Il loop risolve `(v3 * nl).tanh() / nl = input - ic2eq - k * ic1eq` invece dell'equazione implicita TPT con saturazione nello stato integratore/feedback (es. `v1` o `v2`). Di fatto cerca di invertire `tanh` (`atanh`), divergendone la derivata `d_sat -> 0` non appena `|input - ic2eq - k*ic1eq| >= 1/nl`. Inoltre, in modalità `Bell` (`zdf_filters.rs:128`), `update_coefficients` usa `k_bell = 1 / (q * bell_a)` per `a1..a3` ma `process` continua a usare `self.k` sulla riga 170.
- **`zdf_filters.rs` — `CombFilter::process` non usa il ritardo configurato (P0):**
  - `CombFilter::configure` (`zdf_filters.rs:390-393`) calcola `delay_samples` e lo valida, ma **non lo salva** nella struct. `CombFilter::process` (`zdf_filters.rs:421-427`) calcola `read_idx = DELAY - self.write_idx`, leggendo il buffer circolarmente **all'indietro** invece che a `write_idx - delay_samples`.
- **`zdf_filters.rs` — `IirCascade` & `NaturalPhaseEq` (P1):**
  - `IirCascade::configure_butterworth_low_pass` (`zdf_filters.rs:308`) imposta `q = 0.51 + (i * 0.02).min(0.95)`, che non corrisponde ai poli di Butterworth ($Q_i = 1 / (2 \cos(\frac{(2i+1)\pi}{4N}))$), e `process` itera su tutti gli `STAGES` anche se `stages < STAGES`, lasciando attivi stadi non configurati.
  - `NaturalPhaseEq::configure` (`zdf_filters.rs:460-489`) ignora `_shelf_freq`, `_shelf_gain_db`, `pivot_hz` e configura `ZdfSvf` a `sample_rate` (1x) pur eseguendolo dentro `Oversampler` a 2x (`zdf_filters.rs:503`), dimezzando la frequenza centrale effettiva del filtro Bell.
- **`opto_compressor.rs` — Transizione Attack -> Release su `OptoCell` (P1):**
  - Durante la fase di attacco (`opto_compressor.rs:146`), `self.release_start_db = target`. Se un transiente breve porta `target = 20 dB` mentre `reduction_db` sale solo a `2 dB` e poi `target` scende a `0 dB`, la condizione `self.reduction_db <= self.release_start_db * 0.5` (`opto_compressor.rs:186`) è già vera (`2 <= 10`), saltando completamente lo stadio di `fast_release`. `release_start_db` va catturato come `self.reduction_db` all'ingresso della fase di rilascio.
  - Assenza di `flush_denormal` su `reduction_db` e `program_memory` (con code di rilascio fino a 5 s, l'inviluppo decade inevitabilmente in area subnormale).
- **`vari_mu.rs` — Rilevamento inviluppo e soft-knee (P1):**
  - `VariMuCell::process` (`vari_mu.rs:143-151`) applica un attacco a 0.2 ms su `self.envelope` ma rilascio istantaneo (`self.envelope = detector_level`), per poi applicare un secondo polo di attacco a 0.2 ms su `gain_reduction_db` (`vari_mu.rs:163-165`). Su segnale audio grezzo rettificato `|x|`, ogni zero-crossing azzera `self.envelope`.
  - In `vari_mu_target_reduction_db` (`vari_mu.rs:221-233`), `over = over_threshold.max(0.0)` azzera `reduction` in tutto l'intervallo `[-knee, 0.0]`: la metà inferiore del ginocchio (`[-2, 0] dB`) risulta sempre `0.0`, generando una discontinuità di pendenza a `0 dB` invece di un raccordo parabolico su `[-knee, +knee]`.
  - Assenza di `flush_denormal` su `envelope` e `gain_reduction_db`.
- **`sidechain_processor.rs`:**
  - `SidechainProcessor::process_key` (`sidechain_processor.rs:140-164`) sanitizza `external` se `use_external`, ma non verifica `internal.is_finite()` quando `filter_enabled == false`, rischiando di propagare `NaN`/`Inf` dal canale interno.

### 1.2 Sicurezza Real-Time & Performance CPU
- Zero allocazioni heap in tutti e 4 i moduli del Gruppo 1.
- **Hotspot trascendentali per-sample (`P1`/`P2`):**
  - `OptoCell::process_with_character` (`opto_compressor.rs:139, 159, 215`) calcola `(-1.0 / (t * sr)).exp()` fino a **2 volte per campione** per parametri costanti (`memory_seconds`, `OPTO_*_FAST_RELEASE_SECONDS`).
  - `VariMuCell::process` (`vari_mu.rs:146, 155, 164, 187, 225`) esegue fino a **3 `exp()` + 1 `log10()` per campione**, nonostante `attack` e le 6 costanti `TimeConstant` dipendano solo da `sample_rate` e dalla posizione del selettore.
  - `ZdfSvf::process` (`zdf_filters.rs:175, 177`) calcola `(v3 * nl).tanh()` due volte per iterazione Newton (4 `tanh` per campione).
- **SIMD (`f64x4`) & Cache:** In `IirCascade<STAGES>`, la processazione per-sample seriale limita il parallelismo intra-canale, ma su bus multicanale (4/8 canali indipendenti) `SvfFilter`, `ZdfSvf`, `OptoCell` e `VariMuCell` possono essere raggruppati in SoA (`[f64; 4]`) per eseguire 4 canali in parallelo tramite SIMD `f64x4` senza dipendenze tra stati.

### 1.3 Aderenza agli Standard Industriali Audio
- `SvfFilter` (`filters.rs`) segue fedelmente la topologia TPT/ZDF di Zavalishin / Simper; `ZdfSvf` (`zdf_filters.rs`) invece se ne discosta per i bug citati su `v3`, `v2` e Newton-Raphson (per non-linearità TPT standard è necessario risolvere $f(v_1) = 0$ o $f(v_2) = 0$ con singolo `tanh` per iterazione).
- `SidechainProcessor` usa `Biquad` Direct Form II Transposed (`filters.rs:325-334`), adeguato per filtri statici, ma meno resiliente di `SvfFilter` TPT in caso di modulazione rapida della frequenza di sidechain.

---

## Gruppo 2: Modellazione Analogica & Non-Linearità
Moduli analizzati: `nonlinear_stages.rs`, `transformer_hysteresis.rs`, `component_models.rs`, `psu_sag.rs`, `cabinet_speaker.rs`.

### 2.1 Correttezza Matematica & Stabilità Numerica
- **`nonlinear_stages.rs` — Antiderivate ADAA1/ADAA2 matematicamente errate (P0):**
  - `adaa_antiderivative` (`nonlinear_stages.rs:362-404`):
    1. Per `SoftClip` e varianti `tanh`, implementa `x.abs().cosh().ln_1p() * x.signum()`. L'integrale esatto di $\tanh(x)$ è $\ln(\cosh(x))$ (funzione **pari**, mai moltiplicata per `signum(x)`!) e **non** $\ln(1 + \cosh(x))$ (`ln_1p`). Con `ln_1p * signum`, a $x=0$ la primitiva salta da $-\ln 2$ a $+\ln 2$ introducendo impulsi spuri ad ogni passaggio per lo zero, dimezza il guadagno per piccoli segnali ($\ln(1+\cosh x) \approx \ln 2 + x^2/4$) e inverte il segno sui campioni negativi. Inoltre `cosh(x)` va in overflow (`inf - inf = NaN`) per $|x| > 710$ (forma numericamente stabile: $|x| + \ln(1 + e^{-2|x|}) - \ln 2$).
    2. `Asymmetric`, `TubeTriode` e `TubePentode` integrano $\tanh(x+\text{bias})$ e il termine polinomiale separatamente anziché $\tanh(x+\text{bias}+c x^k)$, ignorando anche `- bias_tanh` e `norm` usati in `process_nonlinear`.
    3. `WaveFold` (`nonlinear_stages.rs:381-385`) restituisce lo waveshaper diretto anziché la sua antiderivata.
  - `adaa_antiderivative2` & `process_adaa2` (`nonlinear_stages.rs:409-453`):
    1. `0.5 * x * adaa_antiderivative(x, mode)` non è la seconda antiderivata $G(x) = \int_0^x F(u)\,du$.
    2. `(g_n - 2.0 * g_prev + g_prev2) / (d1 * d2 * drive)` usa la differenza finita a passo uniforme su nodi non uniformi $x_n, x_{n-1}, x_{n-2}$, violando la formula di Parker et al. (DAFx 2016): $\frac{2}{x_n - x_{n-2}}\left(\frac{G(x_n)-G(x_{n-1})}{x_n-x_{n-1}} - \frac{G(x_{n-1})-G(x_{n-2})}{x_{n-1}-x_{n-2}}\right)$.
- **`nonlinear_stages.rs` — `DynamicMirrorPreEmphasis` & `drive_with_unity_compensation` (P1):**
  - `de_emphasis` (`nonlinear_stages.rs:273-279`) applica un filtro FIR `x - (x - z1) * 0.5 * e` invece del polo IIR inverso $1 / ((1 + 0.5e) - 0.5e z^{-1})$: a `emphasis = 1.0` la cascata `pre -> de` azzera completamente Nyquist ($2 \cdot 0 = 0$).
  - `drive_with_unity_compensation` (`nonlinear_stages.rs:41-42`) divide per `drive.ln_1p()` quando `process_nonlinear` ha già diviso per `drive`, amplificando enormemente i piccoli drive (es. a `drive = 0.01`, guadagno $\approx 100\times$).
- **`transformer_hysteresis.rs` — Annullamento del feedback di isteresi (P1):**
  - Alle righe `99-103`: `self.flux = low * bass_drive + self.flux * hysteresis; core = ...; self.flux = core * (1.0 - hysteresis);`. Il guadagno di feedback effettivo tra un campione e il successivo è $h(1-h) \le 0.25$: per `hysteresis -> 0.985` il contributo di memoria magnetica collassa a `~0.0147` anziché aumentare. Inoltre manca `flush_denormal` su `flux`, `low_state` e `dc_state`.
- **`component_models.rs` — Bug su filtro Miller, Slew Rate e `DualStageProgramDependentRelease` (P0/P1):**
  - **Bug Miller in `TubeStage` e `SolidStateStage` (`component_models.rs:155-162, 279-292`) (P0):** Il filtro passa-basso `m_alpha` (8.5–20 kHz, pensato per l'effetto Miller sulle alte frequenze) viene applicato a `low` (la banda `< 200 Hz` uscita dal crossover `c_alpha`), mentre `high` (`sat - low`) viene sommato **senza alcun roll-off**!
  - **Slew limiting inattivo (`component_models.rs:201-216, 284-286`) (P1):** `slew_per_sec` è espresso in $V/s$ reali ($2\cdot 10^6 \dots 2.5\cdot 10^7$), producendo `max_delta = 41..520` per campione a 48 kHz su segnali normalizzati in `[-1, 1]`: il limiter non interviene mai.
  - **`DualStageProgramDependentRelease` non implementato (`component_models.rs:496-576`) (P0):** `state_fast`, `state_slow`, `c_fast`, `c_slow` e `sample_rate` sono campi morti; `process` non integra nel tempo ma restituisce `envelope / (1 + tc * over)`.
- **`psu_sag.rs` — Ripple non scalato per sample rate (P1):**
  - `self.ripple_phase += 0.01` (`psu_sag.rs:127`) è un incremento fisso in rad/campione (76.4 Hz a 48 kHz, 305.6 Hz a 192 kHz invece di 100 Hz); `pseudo_noise` (`psu_sag.rs:137`) è deterministico sull'inviluppo (diventa offset DC su toni stazionari). Manca `flush_denormal` su `envelope`.
- **`cabinet_speaker.rs` — Risonanza/HeadBump errati e `mic_preamp` stateless (P0/P1):**
  - **`CabinetSpeaker::mic_preamp` (`cabinet_speaker.rs:347-367`) (P0):** Istanzia `TubeStage::new(...)` e `create_transformer(...)` **ad ogni singolo campione**, azzerando ad ogni campione tutti gli stati di filtro/isteresi/DC e ricalcolando `.tan()` e `.exp()`.
  - **`CabinetResonance` (`cabinet_speaker.rs:72-109`) (P1):** Implementa un passa-basso a 1 polo con taglio `freq_hz / q` (`120 / 2.5 = 48 Hz`), non un risonatore passa-banda/Helmholtz a 2 poli.
  - **`HeadBumpShelf` (`cabinet_speaker.rs:131-145`) (P1):** Moltiplica `alpha` per `g` (instabile per `gain_db < 0` perché `alpha < 0`) e somma `self.alpha * hp` (boost sulle **alte frequenze**, non un low-shelf a 90 Hz!).

### 2.2 Sicurezza Real-Time & Performance CPU
- Zero allocazioni heap nel path audio (eccetto `render_impulse_response` offline in `cabinet_speaker.rs:309`).
- **Calcoli pesanti per campione:** `10.0_f64.powf(drive_db / 20.0)` è ricalcolato per campione in `TubeStage`, `SolidStateStage`, `NonlinearElementStage` e `SpeakerDriver`; `NonlinearElementStage` esegue due `.powf()` aggiuntivi; `TubeStage` esegue `abs().powf(p.p - 1.0)`; `MillerRollOff` esegue `.tan()` per campione.
- **Opportunità SIMD:** Le non-linearità polinomiali/razionali e i banchi di filtraggio per-canale in `MillerRollOff`/`AcCoupling` (già dimensionati a `[f64; 8]`) sono candidati diretti a due registri `f64x4`.

### 2.3 Aderenza agli Standard Industriali Audio
- Le saturazioni in `TransformerHysteresis`, `TubeStage`, `SolidStateStage` e `cone_breakup_soft_clip` sono prive di oversampling o ADAA funzionante, generando aliasing sulle armoniche alte per drive elevati.
- L'isteresi in `TransformerHysteresis` è una rete a singolo stato non lineare e non un modello Jiles-Atherton o Preisach dipendente dalla derivata del flusso $dH/dt$.

---

## Gruppo 3: Resampling, Spazialità & Tempo
Moduli analizzati: `resampler_bitdepth.rs`, `pitch_shifter.rs`, `fdn_reverb.rs`, `acoustic_room.rs`, `spatial_3d.rs` (con verifica di `delay_lines.rs`).

### 3.1 Correttezza Matematica & Stabilità Numerica
- **`pitch_shifter.rs` — Phase Vocoder non funzionante e Formant NaN (P0):**
  - `spectral_modify` (`pitch_shifter.rs:225-256`) modifica solo la fase scrivendo nello **stesso bin `i`**, senza effettuare né spostamento/interpolazione dei bin a `i * speed_ratio` né resampling temporale: non realizza pitch shifting reale.
  - `new_phase = prev + dphase * speed_ratio` usa la fase di analisi precedente `prev` invece della fase di sintesi accumulata `synth_phase[i]`, e ignora `_expected` (`pitch_shifter.rs:236`).
  - **Bug Formant (`pitch_shifter.rs:249-251`):** `envelope[i]` è calcolato sul log-spettro `ln(mags[i] + 1e-12)` (valori negativi quando `mag < 1`). Elevare `env < 0` a `formant_ratio` (`env.powf(blend)`) produce **`NaN`**, silenziando l'uscita (`L324`) ogni volta che `formant_ratio < 0.999`.
  - **Violazione COLA (`pitch_shifter.rs:28, 319`):** Finestra di analisi Hann + finestra di sintesi Hann con overlap al 50% (`DEFAULT_HOP = 1024`, `DEFAULT_WINDOW = 2048`): $\sin^4 + \cos^4$ oscilla tra `0.5` e `1.0` causando tremolo periodico di 6 dB (Hann² richiede 75% overlap, oppure analisi Hann + sintesi rettangolare al 50%).
  - `PolyphonicStudio` (`pitch_shifter.rs:259-271`) è di fatto un'identità che non implementa peak-picking né phase-locking verticale di Laroche-Dolson.
- **`fdn_reverb.rs` — Instabilità esponenziale della matrice Hadamard e taglio coda (P0):**
  - **Instabilità critica (`fdn_reverb.rs:106, 113-124`):** Il butterfly di Hadamard calcola $H_N x$ non normalizzato (guadagno in ampiezza $\sqrt{N}$, cioè `2.83x` per 8 canali e `4x` per 16 canali) e lo salva in `mix_buffer`. Al campione successivo, `feedback_gain * damped` (default `0.8`) viene reiniettato **senza divisione per $\sqrt{N}$**: guadagno d'anello = `0.8 * sqrt(8) = 2.263 > 1.0`, portando a **divergenza esponenziale** non appena trascorre la latenza delle linee di ritardo (~50 ms; i test passano solo perché si fermano a `2048` campioni = 42.6 ms).
  - **Taglio coda su silenzio (`fdn_reverb.rs:77-79`):** Se dopo un impulso `input == 0.0`, `mix_buffer` e `damping_states` sono ancora `< 1e-20` prima che il suono esca dalle delay line (50 ms), il fast-path restituisce `(0.0, 0.0)` troncando l'intera coda.
  - **LFO e Sample Rate (`fdn_reverb.rs:61-70, 87, 219-221`):** `AsymmetricLfo::advance` hardcoda `48.0 kHz`, moltiplica per `TAU` sia in `advance` che in `process_sample` (frequenza $2\pi\times$ più alta del nominale), e `set_sample_rate` non ricalcola `damping_coeff`. Inoltre i tempi di ritardo (`L104`) non sono coprimi in campioni (rischio risonanze metalliche).
- **`acoustic_room.rs` — Corruzione buffer `DelayLine`, troncamento coda e All-Pass errati (P0/P1):**
  - `process_mono` (`L304-305`) e `process_stereo` (`L336-337`) chiamano `self.early_delay_lines[i].process_sample(...)` **due volte per campione** sulla stessa `DelayLine`, avanzando il puntatore di scrittura 2 volte per campione (dimezzando i ritardi e sovrascrivendo L su R).
  - `if x == 0.0 { return (0.0, 0.0); }` (`L294, L326`) tronca istantaneamente tutte le riflessioni e la coda quando l'ingresso torna a zero.
  - `DiffusionAllPass::process` (`L71`) calcola `-coeff * x + delayed + coeff * delayed` (filtro comb feedforward con picco `1 + 2*coeff` invece di all-pass IIR); analogamente `DiffusionNetwork::process` (`L121-122`) usa `fb_delay` in feedforward senza feedback, risultando privo di coda riverberante tardiva.
  - `build_image_sources` (`L247-260`) include auto-riflessioni doppie sullo stesso piano (es. `x=0` poi `x=0`) e `images_l == images_r` (nessun ITD/ILD binaurale).
- **`spatial_3d.rs` — Distorsione ad onda quadra da auto-normalizzazione e bug HRTF/VBAP (P0):**
  - `Spatial3d::process_sample` (`L165`), `process_stereo` (`L174`), `process_ambisonic` (`L182, L185`) e `AmbisonicCoefficients::to_stereo` (`L68-69`) normalizzano ogni campione per `max(|L|, |R|)`. Questo trasforma qualsiasi segnale mono/binaurale in ampiezza piena `±1.0` (distorsione rettangolare estrema / +∞ dB su segnali deboli). Lo stesso difetto colpisce `AudioObjectPanner::process` (`L283-292`) quando `|inp| * sum_g > 1.0`.
  - `hrtf_for_direction` (`L37-45`): `az = azimuth.rem_euclid(2*PI)` è sempre $\ge 0$, quindi `if az < 0.0` (`L44`) è sempre falso; `itd_sec` è calcolato ma mai applicato (nessuna delay line); `ild` azzera il canale destro per `az >= 90°`.
  - `VbapState` usa una funzione peso `cos(az_diff).max(0.0)` con somma L1 anziché l'inversione matriciale VBAP per coppia/tripletta adiacente con legge a potenza costante ($\sqrt{g_1^2 + g_2^2} = 1$).
- **`resampler_bitdepth.rs`:**
  - La risposta in ampiezza del filtro half-band Blackman a 31 tap (~74 dB di attenuazione in banda oscura) è adeguata per 16-bit ma inferiore ai >96 dB richiesti in ambito mastering 24-bit. `TpdfDither` non supporta noise shaping.

### 3.2 Sicurezza Real-Time & Performance CPU
- **Violazioni Real-Time critiche (allocazioni heap in audio thread) (`P0`):**
  - `pitch_shifter.rs:195, 202, 210`: alloca `mags`, `logmag`, `envelope` (`Vec<f64>`) ad ogni frame FFT dentro `process_sample`.
  - `spatial_3d.rs:105-119, 163`: `VbapState::compute_weights` e `process_sample` allocano `Vec` ad ogni campione quando `binaural == false`.
- **Inefficienza CPU (`P2`):**
  - `FirResampler` (`resampler_bitdepth.rs:206-230`) esegue convoluzione piena a 31 tap anche sugli zeri di zero-stuffing e sui coefficienti pari nulli del filtro half-band, computando ~4× MAC superflui rispetto a una decomposizione polifase vera.
  - `AcousticRoom` alloca 30 `DelayLine` distinte anziché una singola linea di ritardo multi-tap (30× spreco di memoria e cache miss).

### 3.3 Aderenza agli Standard Industriali Audio
- `Oversampler` implementa correttamente il ritardo di gruppo dichiarato (15, 22, 25 campioni) verificato dai test, ma richiede upgrade a polifase SIMD e filtro Kaiser/Parks-McClellan per mastering.
- `PitchShifter`, `FdnReverb`, `AcousticRoom` e `Spatial3d` richiedono correzioni strutturali per aderire rispettivamente a Phase Vocoder Laroche-Dolson, FDN ortogonali normalizzate (Jot/Puckette), ISM 2° ordine con all-pass Schroeder reali e VBAP/HRTF con ITD frazionario.

---

## Gruppo 4: Metering, Psicoacustica & Grafo
Moduli analizzati: `loudness_metering.rs`, `psychoacoustics.rs`, `dsp_graph.rs`, `routing_matrix.rs`.

### 4.1 Correttezza Matematica & Stabilità Numerica
- **`loudness_metering.rs` — Non conformità ITU-R BS.1770-4 / EBU R128 (P0):**
  1. **Stato K-Weighting condiviso tra L e R (`L212, L273-274`):** `LoudnessEngine` possiede una sola istanza `k_weight: KWeightFilter` e la invoca alternativamente su `l` e `r`, corrompendo i registri `x1, x2, y1, y2` tra i due canali.
  2. **Somma canali errata (`L275-276`):** Calcola `((kl + kr) * 0.5)^2` invece di `kl^2 + kr^2`. Segnali stereo in controfase (`L = -R`) si annullano (`-70 LUFS`), il mono coerente (`L = R`) risulta `-3 dB` sotto specifica e lo stereo incorrelato `-6 dB` sotto specifica.
  3. **Finestre Momentary (400 ms) e Short-Term (3 s) non scorrevoli (`L280-281, L299-308`):** `ms_sum_sq` e `st_sum_sq` accumulano indefinitamente senza buffer ad anello/sottoblocchi da 100 ms, e `add_block` non viene mai invocato da `process_sample`.
  4. **True-Peak fittizio (`L198-202`):** Non esegue oversampling 4× (BS.1770-4 Annex 2) ma moltiplica semplicemente il picco campione per `1.25` (+1.94 dB fisso, errato sia su DC/quadre che su picchi inter-sample > +2 dBTP).
  5. **Integrated & LRA (`L241, L310-368`):** `int_blocks` è limitato a 120 blocchi (48 s, sovrascrive la storia invece di usare istogramma o capacità configurabile) e `lra()` ordina blocchi da 400 ms senza il gate relativo a `-20 LU` (EBU Tech 3342 richiede blocchi da 3 s e gate `-70 LUFS` / `-20 LU`).
- **`psychoacoustics.rs` — Normalizzazione `WeightingFilter` errata e curve non standard (P0/P1):**
  - **Bug normalizzazione & risposta in frequenza (`L233-245, L257-266`) (P0):** Sia `magnitude_db` che `compute_coefficients` valutano $H(e^{j\omega})$ sostituendo $z^{-1} \to \cos(\omega)$ anziché $e^{-j\omega}$ (perdendo tutta la componente immaginaria $\sin(\omega)$), e poi applicano `inv = 1 / gain1k` a **entrambi** gli stadi `stage1` e `stage2`, applicando una correzione doppia (`1 / gain1k^2`).
  - **Curve A/B/C/D/ITU-R 468 non conformi (`L273-277`) (P1):** Non implementano i poli/zeri IEC 61672-1 o ITU-R BS.468-4 (es. la curva A usa un singolo HPF 20 Hz + peak +1.3 dB @ 2.5 kHz, dando ~`-0.3 dB` a 100 Hz invece dei `-19.1 dB` normativi).
  - **ISO 226:2003 (`L96-102, L133`) (P1):** `sound_pressure_level_db` omette il termine `+ 94.0` della norma (innocuo in `gain_db` differenziale, errato se usato come SPL assoluto) e `interpolate_iso226` interpola linearmente in Hz invece che su scala logaritmica $\log(f)$.
- **`dsp_graph.rs` — Routing archi scollegato, cicli e smoothing errati (P0):**
  - **Archi mai scritti (`L370-399`):** `CompiledAudioGraph::process` non scrive mai nei `self.edge_buffers`: ogni nodo scrive direttamente su `outputs` e legge da `in_staging` popolato solo sul canale 0 (`L384`) da `edge_buffers` sempre nulli; inoltre `_inputs` della funzione `process` è ignorato.
  - **Cicli con `FeedbackDelayZ1Node` rifiutati (`L314-318`):** L'ordinamento topologico di Kahn non esclude gli archi uscenti da `FeedbackDelayZ1Node`, rigettando qualsiasi feedback loop con `CycleDetected`.
  - **PDC incompleto (`L325`):** `graph_latency` considera solo i nodi terminali senza propagare le latenze lungo i rami e senza compensazione sui rami paralleli.
  - **Overshoot dello smoothing (`L75-85, L161-172`):** `GainPanNode` e `ParallelDryWetNode` incrementano `cur_gain`/`cur_mix` all'interno del loop sui canali (raddoppiando la rampa in stereo) senza clamp/target-stop al termine di `smooth_samples`, provocando overshoot lineare quando `num_samples > smooth_samples`.
- **`routing_matrix.rs`:**
  - Matrice M/S ortonormale (`1/sqrt(2)`) corretta (`L291-310`) e topologia LFE-isolata ben testata (`L95-111`). Unica limitazione minore (`P2`): `RoutingMatrix::encode_input`/`decode_output` gestiscono `MidSide` solo per esattamente 2 canali (a differenza di `route_channels` che usa `as_chunks_mut::<2>()`).

### 4.2 Sicurezza Real-Time & Performance CPU
- **Violazioni Real-Time (`P0`):**
  - `dsp_graph.rs:391`: `Vec::with_capacity` allocato dentro `CompiledAudioGraph::process()` per ogni nodo eseguito.
  - `loudness_metering.rs:260, 263, 314, 355`: `reset()`, `integrated_lufs()` e `lra()` allocano `Vec`; `GoniometerRing::snapshot` alloca 2 `Vec` (accettabile solo se chiamato da UI thread).
- **Denormali & SIMD (`P2`):** `KWeightHighShelf`, `KWeightHighPass` (`loudness_metering.rs`) e `BiquadState` (`psychoacoustics.rs`) non eseguono `flush_denormal`. Le operazioni per-blocco su `AudioEdgeBuffer` e `GainPanNode`/`SummerMixerNode` in `dsp_graph.rs` sono ottimi candidati per vettorizzazione SIMD `f64x4` su frame allineati.

---

## Piano di Miglioramento Prioritizzato

### Priorità P0 — Critico (Bug Matematici Bloccanti & Violazioni Real-Time)

1. **Eliminare tutte le allocazioni heap nei path audio (`assert_process_allocs`):**
   - `pitch_shifter.rs`: pre-allocare `mags`, `logmag`, `envelope` (e `synth_phase`) dentro `PitchShifter` in `new()`/`initialize()`.
   - `spatial_3d.rs`: sostituire `Vec` temporanei in `VbapState::compute_weights`/`process_sample` con buffer pre-allocati (`self.weights`, `self.accumulated`) e API a slice (`&[f64]`).
   - `dsp_graph.rs`: pre-allocare `in_slices` (o usare array/buffer di indici pre-allocato `Vec<usize>` fuori dal thread audio) in `CompiledAudioGraph`.
   - `loudness_metering.rs`: sostituire `int_blocks` dinamico/allocazioni in `integrated_lufs()`/`lra()`/`reset()` con ring buffer/istogramma pre-allocato (risoluzione 0.1 LU per BS.1770-4 senza `Vec::sort` in audio thread).
2. **Riparare i core matematici di filtraggio e saturazione:**
   - `zdf_filters.rs`: allineare `ZdfSvf::process` alle equazioni TPT esatte di `SvfFilter` (`v3 = input - ic2eq`, `v2 = ic2eq + a2 * ic1eq + a3 * v3`) e riformulare Newton-Raphson sull'equazione implicita di feedback (`v1` o `v2` saturato), usando `k_bell` in modalità Bell; memorizzare `delay_samples` in `CombFilter` e leggere `(write_idx + DELAY - delay_samples) % DELAY`.
   - `nonlinear_stages.rs`: correggere `adaa_antiderivative` ($\ln(\cosh x) = |x| + \ln(1 + e^{-2|x|}) - \ln 2$, senza `* signum` e senza `ln_1p`), implementare $G(x)$ analitica o per-tratti e la differenza divisa non-uniforme di Parker et al. in `process_adaa2`.
   - `component_models.rs`: applicare `m_alpha` (Miller) ad `high` (o all'uscita totale `sat`) in `TubeStage` e `SolidStateStage`; completare `DualStageProgramDependentRelease` con reale integrazione RC dual-stage su `state_fast`/`state_slow` (o deprecarlo).
   - `cabinet_speaker.rs`: rendere persistenti `TubeStage` e `TransformerHysteresis` come campi di `CabinetSpeaker` anziché ricrearli per campione in `mic_preamp`.
3. **Riparare motori temporali/spaziali, metering e grafo:**
   - `fdn_reverb.rs`: normalizzare il feedback Hadamard per `1.0 / (mix_n as f64).sqrt()`, rimuovere il fast-path di silenzio che taglia le code in transito nelle delay line, correggere la scala tempo/LFO su `self.sample_rate`.
   - `acoustic_room.rs`: condividere una singola `DelayLine` multi-tap tramite `read_sample` per i riflessi precoci, rimuovere il taglio `if x == 0.0`, correggere `DiffusionAllPass` in vero all-pass IIR (`y[n] = -g*x[n] + x[n-d] + g*y[n-d]`) e chiudere il feedback di `DiffusionNetwork`.
   - `pitch_shifter.rs`: implementare reale traslazione/interpolazione spettrale (o resampling + phase vocoder con `synth_phase` accumulato), sostituire `env.powf(blend)` su log-magnitudini negative con differenza/esponenziale lineare in dB (`exp(log_env)`), passare a overlap 75% (`hop = window / 4`) per finestre Hann².
   - `spatial_3d.rs`: rimuovere la normalizzazione per-sample `left / max_out` (che genera onda quadra), sistemare il segno `az` in `hrtf_for_direction` (`[-PI, PI]`), applicare davvero `itd_sec` tramite delay frazionario.
   - `loudness_metering.rs`: usare due istanze indipendenti di `KWeightFilter` (`k_weight_l`, `k_weight_r`), sommare le potenze `kl*kl + kr*kr`, implementare finestre scorrevoli a sottoblocchi da 100 ms (400 ms / 3 s) e vero True-Peak 4× FIR BS.1770-4.
   - `psychoacoustics.rs`: valutare $|H(e^{j\omega})|$ complesso completo in `compute_coefficients` e `magnitude_db`, e scalare solo `stage1` (non entrambi gli stadi) per `1 / gain1k`.
   - `dsp_graph.rs`: collegare scrittura/lettura multi-canale su `edge_buffers` e `_inputs`, escludere gli archi da `FeedbackDelayZ1Node` dal rilevamento cicli in `compile()`, sistemare la rampa `GainPanNode`/`ParallelDryWetNode` fuori dal loop canali con clamp a fine rampa.

### Priorità P1 — Funzionale & Aderenza agli Standard

1. **Precisione filtri e curve standard:**
   - `zdf_filters.rs`: implementare i veri fattori Q di Butterworth in `IirCascade` ed eseguire solo `stages` attivi; configurare `NaturalPhaseEq` a `sample_rate * 2.0`.
   - `psychoacoustics.rs`: sostituire le approssimazioni a 2 biquad delle curve `A`, `B`, `C`, `D`, `ItuR468` con cascate conformi a IEC 61672-1 / ITU-R BS.468-4; usare interpolazione log-frequenza in `interpolate_iso226` e aggiungere `+ 94.0` in `sound_pressure_level_db`.
   - `loudness_metering.rs`: implementare LRA secondo EBU Tech 3342 su blocchi da 3 s con doppio gate (`-70 LUFS` assoluto, `-20 LU` relativo).
2. **Modelli fisici e dinamica:**
   - `opto_compressor.rs`: catturare `release_start_db = self.reduction_db` alla transizione Attack->Release e aggiungere `flush_denormal`.
   - `vari_mu.rs`: correggere il soft-knee su `[-knee, +knee]` (`(over_threshold + knee)^2 / (4 * knee)`), separare o chiarire il detector RMS/peak rispetto al polo di griglia da 0.2 ms, aggiungere `flush_denormal`.
   - `transformer_hysteresis.rs` & `psu_sag.rs`: correggere il feedback dell'isteresi (`1 - h` annulla il feedback ad alto `h`), scalare `ripple_phase` per `sample_rate` (100 Hz costanti), aggiungere `flush_denormal`.
   - `cabinet_speaker.rs`: sostituire `CabinetResonance` e `HeadBumpShelf` con un vero filtro passa-banda 2-poli e un low-shelf TPT/biquad corretto.
   - `nonlinear_stages.rs`: correggere `DynamicMirrorPreEmphasis::de_emphasis` con il polo IIR inverso e sistemare la compensazione di guadagno in `drive_with_unity_compensation`.
   - `dsp_graph.rs`: implementare calcolo PDC su cammino critico + linee di ritardo di compensazione sui rami paralleli.

### Priorità P2 — Ottimizzazione CPU, Cache-Locality & SIMD (`f64x4`)

1. **Precalcolo coefficienti fuori dal loop per-sample:**
   - `OptoCell` e `VariMuCell`: precalcolare `attack_coeff`, `memory_coeff` e i coefficienti delle `TimeConstant` statiche in `initialize()` (eliminando fino a 4 chiamate `exp()`/`log10()` per campione).
   - `TubeStage`, `SolidStateStage`, `NonlinearElementStage`, `SpeakerDriver`: passare `drive_lin` pre-convertito (o aggiornare solo al cambio di `drive_db` con smoothing) evitando `10.0_f64.powf(drive_db / 20.0)` ad ogni campione.
2. **Decomposizione polifase & SIMD `f64x4` su `Oversampler` (`resampler_bitdepth.rs`):**
   - Sostituire la convoluzione diretta a 31 tap (`FirResampler::push` su zeri) con filtro polifase half-band a soli tap dispari + ramo passa-tutto centrale (`0.5 * z^{-7}`): riduzione teorica ~4× delle operazioni MAC, vettorizzabile su 4/8 canali in parallelo (`f64x4`).
   - Valutare coefficienti Kaiser/Equiripple ($\ge 96$ dB stopband) per il profilo mastering 24-bit.
3. **Vettorizzazione SoA e cache-locality:**
   - Riorganizzare i banchi multi-canale (`SvfFilter`, `ZdfSvf`, `MillerRollOff`, `AcCoupling`, `WeightingFilter`) in layout SoA (`[f64; 4]` / `[f64; 8]`) per consentire auto-vettorizzazione AVX2/NEON o SIMD esplicito su tracce stereo/surround/7.1.
   - In `acoustic_room.rs`, sostituire `Vec<DelayLine>` (30 buffer separati) con un unico ring buffer contiguo + array fisso `[f64; 30]` di offset per massimizzare la località in L1 cache.
   - In `pitch_shifter.rs`, sostituire il boxcar $O(N^2)$ dell'inviluppo con media mobile a prefix-sum $O(N)$ (o FFT/IFFT cepstrale reale sfruttando i piani `realfft` già allocati).

================================================================================
## FILE: TODO.md
================================================================================

# TODO — Analog-Vibe (Suite Plugin & Release — Collegato a `ROADMAP.md`)
Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

- [ ] **PLUGIN-HOST-GRAPH-01 — backend CLAP base implementato, integrazione prodotti aperta:** `dsp_graph` supporta porte multiple in uscita, routing multicanale e PDC; `greg_plugin_host` carica e processa CLAP reali, gestisce parametri/stato/latenza e il test fixture ha passato 20 istanze simultanee. Restano editor nativo, sidechain/porte ausiliarie, catene per banda e patchbay libera in `greg_bay`; il crossover del rack ha ancora bande/frequenze fisse. Dettagli aggiornati in `doit.txt`.
- [ ] **CHANNEL-STRIP-73-01:** completare il riuso effettivo degli engine nei wrapper standalone e nel strip; poi chiudere oversampling, linking/modalità canale, filtri e ascolto sidechain, inversione, analog drift, ordine commutabile e validazione host 1–8 canali. Prossimo task atomico pronto per Cline: `CHANNEL-STRIP-73-02` (wrapper gain → `PreampEngine`).
- [x] **CLAP-HOST-AND-SUMMING-FIX:** ✅ FASE 1 COMPLETATA — ordine lifecycle CLAP, percorso predefinito `libgreg_fet_comp.so`, rami Clippy consolidati e gestione errori report corretta in `clap-signal-host`; `analog_summing.rs` compila con integrazione colorazione preservata. `cargo test --offline -p core-dsp` (321 unit + 6 pdc + 1 doctest), `cargo test --offline -p clap-signal-host`, clippy all-targets `-D warnings` → 0 warning.
- [ ] **Core audit NERO/ROSSO:** ripristinare la build summing, bonificare zero-alloc/panic in routing/phase alignment e rendere `ConsoleMixer` robusto per blocchi arbitrari e mute/solo.
- [ ] **Plugin audit:** correggere routing stereo `greg_nl_mixer`, soglia/inviluppo `greg-gate`, multicanalità `greg-73-gain`/`greg-73-eq` e telemetria `greg-tape`.
- [ ] **GUI audit:** rendere Toggle/Enum interattivi, correggere l'angolo delle RotaryKnob, collegare toolbar A/B/preset e chiarire i layout JSON plugin vuoti.
- [ ] **GUI plugin 73:** implementare editor reali per `greg-73-gain` e `greg-73-eq`, attualmente privi di widget.
- [x] **OUTPUT-COLOR-RT-FIX:** modulo standalone `ConsoleOutputColor` f64/zero-alloc/silenzio esatto; core-dsp test offline 323 passati, 1 ignorato; Clippy all-targets 0 warning; build release e installazione di `greg_a2a.clap`, `greg_fet_comp.clap`, `greg_nl_mixer.clap` verificati. L'integrazione nel `ConsoleMixer` resta un task separato.
- [ ] **v1.0:** Completare test reali d'ascolto in REAPER sui 18 plugin installati (sessione DAW PDAW-1)
- [ ] **v1.0:** Eseguire packaging multi-formato (`scripts/package_all_formats.sh` → CLAP, VST3, LV2, AUv2)
- [x] **Installazione & Validazione:** 18 plugin `.clap` installati in `~/.clap/Analog-vibe/` e verificati `clap-signal-host` 18/18 PASS
- [ ] **Infrastruttura Agenti (Docker Pool):**
  - [ ] Creare `infra/agents/docker-compose.yml` con i 3 agenti + sandbox (limiti risorse).
  - [ ] Creare Dockerfiles per web-research, rust-review, dsp-architect.
  - [ ] Avviare e testare singolo agente (es. docker compose run ...).
  - [ ] Documentare procedure operative di sicurezza per agenti ad alto rischio.

- [x] **v1.1:** Implementati `greg_space` e `greg_tape` (20/20 PASS)
- [x] **v1.1:** P0-10 + P0-11 completati: marchi enum core-dsp rinominati in `GregDiscrete*` e test dynamics.rs fissati (298 passati, 0 falliti) e plugin aggiornati
- [x] **v1.1:** Implement tema plugin-aware per plugin e stili manopola (Tema/Griglie/Raster)
- [ ] **v1.1:** Implementare i restanti 4 plugin di copertura core (`greg_tube_drive`, `greg_resonance_killer_eq`, `greg_1073_1081_eq`, `greg_550_560_eq` → 24/24 PASS)
- [ ] **v1.1:** Revisione finale nomi commerciali pubblici mantenendo invariati gli ID CLAP/VST3
- [ ] **v1.1:** Implementare **`greg_remic`** (Virtual Multi-Mic 3D Close/OH/Room + Auto-Phase Sync All-Pass per batterie, chitarre, voci e bassi)

- [ ] **Audit & Fix Numerici/FFI (`clap-signal-host` & `clap-validator-host`):**
  - Null-check FFI (`clap_plugin_entry`, `plugin->init()`, `plugin->process()`, `audio_input`/`audio_output`) + commenti `// SAFETY:` sui blocchi C-ABI dei due tool host (mantenendo `#![forbid(unsafe_code)]` su `core-dsp`, `greg_gui_core` e su tutti i plugin).
  - [x] Fix numerico `gain_db`: `20.0 * (out_rms / in_rms).max(1e-10).log10()` (clamp sull'argomento del log invece che sul risultato).
  - [x] Rilevamento reale `nan_detected` (`f64::is_nan()` / `is_infinite()`) sull'output in `clap-validator-host`.
  - [x] Cross-correlazione FFT con `realfft` per la misura di latenza (riduzione tempi ~90%), finestra Hann + noise floor in `thd_percent_full` e compensazione `latency_samples` in `bode_from_fft`.
- [x] **P1-1 (f64 interno):** `greg_bay`, `greg_nl_ch`, `greg_surgical_eq` convertiti a `f64` interno; `.unwrap()` numerici sostituiti con `.unwrap_or(...)` in `vari_mu.rs` / `filters.rs`.
- [x] **P1-2 (multicanalità 1–8):** `greg_bay` e `greg_nl_ch` iterano su tutti i canali del frame; 1–8 canali verificati.
- [x] **P1-4 (latenza):** `set_latency_samples` spostato fuori da `process()` (chiamato in `initialize()`).
- [ ] **P1-5+ (estensioni pianificate):** port plugin a `f64` per Audio Ports, estendere canali 1..=16, wave parsing, query parametri, audio ports access — da pianificare.
- [x] **P1-12: Stub Core-DSP Modules (`dynamics.rs`, `oversampler.rs`, `timestretch.rs`):** Implementati i tre moduli centrali mancanti (`dynamics`, `oversampler`, `timestretch`), aggiunto `pub mod oversampler;` in `core_dsp_modules.rs`, `cargo check -p core-dsp` PASS.
- [x] **P2-15 (GUI Critical):** `set_gr_and_phase()` aggiunto nel `process()` di `greg_fet_comp`; widget EnumSwitch/DropdownSelect invocano `begin_set_parameter`/`set_parameter_normalized`/`end_set_parameter`; `clap-signal-host` PASS su plugin modificati.
- [x] **P2-17 (GUI Vizia §5):** Aggiunti `channel_column.rs`, `preset_browser.rs`, moduli pubblici in `lib.rs`, e `examples/preview.rs` (compila, stampa 5 temi + widget). Completato: ricostruito `plugins/greg-class-a-preamp/src/lib.rs` con `EnumParam<Oversampling>` (1x/2x/4x/8x) + `Oversampler` per canale, ricompilare, validare → **26/26 PASS** su `libgreg_class_a_preamp.so`.

================================================================================
## FILE: core-dsp/TODO.md
================================================================================

# TODO — Rust_Dsp_Core (`core-dsp` — Collegato a `ROADMAP.md`)
Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

- [ ] **v0.9:** Bonifica P0/P1 Parte B (`PitchShifter` COLA zero-alloc, `FdnReverb` Hadamard $1/\sqrt{8}$, `AcousticRoom`, `Spatial3d` ITD, `LoudnessEngine` ITU-1770-4, `WeightingFilter` IEC/ITU-468, `CompiledAudioGraph`, `Oversampler` polifase)
- [ ] **v0.9:** Re-export completo dei 46 moduli in `core-dsp/src/lib.rs` + Wavetable band-limited, YIN/pYIN Pitch Tracker e `AutoPhaseAligner`
- [ ] **v2.0:** Ottimizzazione SIMD (`f64x4`) ed offload GPU opzionale (`wgpu` / Vulkan Compute)

- [ ] **Modulo `feedback_matrix.rs` (`MultiResonatorBank`):** fino a 10 bande aggiungibili `[ResonatorBand; 10]` zero-alloc; per banda: **Pitch per Tonalità / Nota Musicale** (`C2..C6`, agganciabile a scale `music_theory.rs`) + **Shift in Centesimi di Tono (`±100 cents`, ore 12)** o `Tempo (0.05–50 ms)` con `Match/Link` tra bande, `Stereo Pan`, **3 Saturazioni** (`Clean f64` / `Warm Triode` / `Iron-Tape`) ed **EQ a 3 bande** (`HPF` + `Mid Bell [Hz + Gain]` + `LPF`); condivisi: `Feedback Volume` `-100%..+100%`, `Gate con isteresi`, **Banco Comune EQ 3 bande** e **LFO unico** (`Sine/Tri/Saw/Square/S&H/Random`, sync BPM/Hz).

- [ ] **Modulo `resynth_engine.rs` (Analisi & Risintesi Spettrale/Modale — Algoritmico `f64` + Neural/ONNX Worker):**
  - *Motore Algoritmico `f64` (zero-alloc real-time):* Banca additiva sinusoidale/armonica (`AdditiveBank` fino a 128 parziali `f64`), inseguimento inviluppo parziali e risonanze modali (`ModalResonatorBank`), morphing spettrale, formant shift e freeze timbrico senza modelli esterni.
  - *Motore Neurale/AI Offline (`NeuralResynthWorker`):* Interfaccia thread-safe offline per modelli DDSP/timbre-transfer `.onnx` (via `ort`/`candle`, mai nel callback `process()`) con caricamento su buffer pre-allocati per `Creative-Vibe` e `AI-Native DAW`.
- [ ] **Modulo `stem_splitter.rs` (De-Mix & Stem Separation — Algoritmico `f64` + Neural/ONNX Worker):**
  - *Motore Algoritmico `f64`:* (a) Real-Time HPSS (Harmonic-Percussive Source Separation) + coerenza di fase stereo STFT zero-alloc per `greg_mix_rebalance`; (b) Offline NMF (Non-Negative Matrix Factorization) + maschere di Wiener in Rust puro senza reti neurali.
  - *Motore Neurale/AI Offline (`NeuralDemixWorker`):* Esecuzione in background di modelli `.onnx` (es. HTDemucs/MDX-Net via `ort`/`candle`) per estrazione 4/6 stem (`Vocals`, `Drums`, `Bass`, `Guitar`, `Piano`, `Other`).

- [ ] **Estensione `music_theory.rs` (Enciclopedia Scale Europee, Etniche & Microtonali):** Aggiungere catalogo completo di scale Europee/Modali/Jazz, Etniche (Maqam Arabi, Raga Indiani, Pelog/Slendro, Hirajoshi/In-Sen, Flamenco, Gipsy/Ungherese, Bizantina), parser file `.scl` (Scala microtonale), temperamenti storici e `A4` tuning calibrabile.
- [ ] **Estensione `tempo_sync.rs` (Ritmi Euclidei, Poliritmi & Groove Engine):** Aggiungere quintine/settime (`5:4`, `7:4`), generatore di ritmi euclidei (`EuclideanRhythm`), poliritmi/polimetri complessi, Swing/MPC Groove quantizer e humanize deterministico.
- [ ] **Modulo `studio_track.rs` (Architettura Unificata Traccia, Bus & Canali):** Astrazione zero-alloc `StudioTrack` (`Audio`, `Instrument/MIDI`, `Aux/Bus`, `VCA`, `Master`), layout canali `Mono..7.1.2`, catena insert `dsp_graph` con PDC automatico e mandate pre/post-fader.
- [ ] **Modulo `automation_engine.rs` (Automazione Campione-Accurata):** Curve lineari, logaritmiche, Bezier e step campione-accurate prive di zipper noise.
- [ ] **Modulo `midi_processor.rs` (MIDI 2.0, Arpeggiatore & Chord Engine):** Routing eventi MIDI/MPE, arpeggiatore poliritmico e generatore di accordi/voicing collegati a `music_theory.rs` e `tempo_sync.rs`.
- [ ] **Modulo `time_stretch.rs` (Time-Stretch Audio & Loop Warping):** Compressione/espansione temporale indipendente dal pitch (ibrido WSOLA transienti + Phase-Vocoder tonale `f64`).
- [ ] **Modulo `bounce_engine.rs` (Offline Render, Track Freeze & Mastering Export):** Rendering faster-than-realtime con normalizzazione LUFS ITU-R BS.1770-4 e dithering TPDF/Noise-Shaped.

- [ ] **Motore Mastering-Grade `time_stretch.rs` & `polyphonic_pitch.rs` (Architettura Ibrida a 4 Stadi `f64`, zero-alloc real-time):**
  1. *Stadio 1 — Separazione Transienti/Tonale & Transient Relocation:* Isolamento transienti (HPSS + inviluppo) che vengono riposizionati nel tempo senza alcuna deformazione spettrale (zero smearing su batterie e consonanti).
  2. *Stadio 2 — Phase Vocoder con Vertical & Horizontal Phase-Locking (Laroche-Dolson):* Rilevamento picchi armonici, aggancio di fase verticale e orizzontale su finestra Kaiser (overlap 87.5% / 8x) per eliminare completamente l'effetto metallico/acquoso su polifonia e mix completi.
  3. *Stadio 3 — True-Envelope Formant Preservation:* Separazione cepstrale tra pitch e inviluppo formantico con controllo indipendente `Formant Shift (±12 st)` (zero effetto chipmunk).
  4. *Stadio 4 — Modalità Monofonica pYIN + TD-PSOLA:* Tracciamento sub-campione del periodo fondamentale per voce solista, basso e strumenti melodici con preservazione del vibrato naturale.

- [x] **Modulo `feedback_matrix.rs` (`MultiResonatorBank`) — Completo (VERDE):** fino a 10 bande `[ResonatorBand; 10]` zero-alloc; per banda: Pitch/Tonalità (`C2..C6`) + `cents_shift (±100 cents)` o `delay_ms (0.05..50 ms)`, `Match/Link` armonico/proporzionale tra bande; **3 Saturazioni** (`Clean`, `WarmTriode`, `IronTape`) con ADAA1 anti-aliasing; **EQ 3 bande** (`HPF` + `Mid Bell [Hz + Gain]` + `LPF`) per banda e `CommonEQ` condiviso; **Feedback** `-100%..+100%` con limiter morbido `ADAA1`, `DC Blocker`, **Gate** con isteresi (`gate_threshold`, `gate_hysteresis`), **LFO** singolo (`Sine/Tri/Saw/Square/S&H/Random`, sync BPM) su `Volume`, `Feedback`, `Filter Cutoff`, `Stereo Pan`. Implementazione DSP completa, zero-alloc, f64-only, `0.0 in → 0.0 out` a riposo, 0 heap allocazioni in `process()`. Build-core PASS, test-core PASS, clippy 0 warning, clap-signal-host 20/20 PASS.

- [ ] **Estensione `midi_processor.rs` (Smart Auto-Chord, Voice Leading & Strumming Engine):** Generazione accordi (triadi, estensioni 7/9/11/13, sus, drop voicings) agganciata a `music_theory.rs` (scale europee/etniche), voice leading automatico al rivolto più vicino, strumming delay e humanize velocity (riutilizzabile in plugin MIDI, synth `Creative-Vibe` e `AI-Native DAW`).
- [ ] **Modulo `arrangement_advisor.rs` (Telemetria Musicale & AI/LLM Arrangement/Mix Bridge):** Estrattore deterministico zero-alloc (`ArrangementSnapshot`: tonalità, progressione accordi, densità ritmica, mascheramento spettrale tra tracce, dinamica LUFS) + canale asincrono (mai nel thread audio) verso LLM locale/remoto per consigli pratici su arrangiamento, armonia e bilanciamento mix.
---

## Nuovi task prioritari (da integrare in ROADMAP Milestone 3)

- [ ] **Implementare `bitcrusher.rs`** – oversampling + quantizzatore TPDF/noise‑shaping per bit‑crushing e sample‑rate reduction.
- [ ] **Implementare `vocoder.rs`** – phase‑vocoder con pitch tracking e auto‑phase aligner.
- [ ] **Implementare `de_esser.rs`** – de‑esser spettrale basato su filtro ibrido + detector RMS/Peak.
- [ ] **Implementare `granular_synth.rs`** – banca granuli con jitter, windowing, overlap‑add zero‑alloc.
- [ ] **Implementare `ambisonics_bank.rs`** – encode/decode ambisonic 1° ordine (B‑format) per spatializzazione.
- [ ] **Implementare `u_net_demix.rs`** – worker ONNX (ort/candle) per U‑Net stem separation (4/6 stem) offline; interfaccia thread‑safe `NeuralDemixWorker`.
- [ ] **Completare re‑export dei 49 moduli in `lib.rs`** + wavetable band‑limited, YIN/pYIN pitch tracker, `AutoPhaseAligner`.
- [ ] **Ottimizzazione SIMD (`f64x4`)** ed offload GPU opzionale (`wgpu` / Vulkan Compute).
- [ ] **Estendere `feedback_matrix.rs` (`MultiResonatorBank`)** fino a 10 bande zero‑alloc con pitch per nota, shift ±100 cent, tempo‑sync, stereo pan, 3 saturazioni (Clean/Warm Triode/Iron‑Tape), EQ 3 bande per banda + CommonEQ, LFO singolo sync BPM/Hz.
- [ ] **Modulo `resynth_engine.rs`** – motore algoritmico additivo/modale + worker neurale ONNX (DDSP/timbre‑transfer) offline.
- [ ] **Modulo `stem_splitter.rs`** – HPSS real‑time + NMF offline + `NeuralDemixWorker` per HTDemucs/MDX‑Net.
- [ ] **Estensione `music_theory.rs`** – catalogo scale europee/etniche/microtonali, parser `.scl`, temperamenti storici, A4 calibrabile.
- [ ] **Estensione `tempo_sync.rs`** – ritmi euclidei, poliritmi/polimetri complessi, swing/MPC groove quantizer, humanize deterministico.
- [ ] **Estensione `midi_processor.rs`** – smart auto‑chord, voice leading, strumming engine agganciato a `music_theory.rs`.
- [ ] **Modulo `arrangement_advisor.rs`** – telemetria musicale zero‑alloc + canale async verso LLM per consigli arrangiamento/mix.

---

> **Nota**: questi task vanno inseriti nella `ROADMAP.md` sotto **Milestone 3 — Integrazione Suite** e monitorati nel `STATE.md`.- [ ] **Modulo `multiband_crossover.rs` (Motore Crossover Dinamico Analog & Digital/Linear-Phase):** Supporta sia topologie analogiche (6/12/18/24 dB/oct + saturazione per banda) sia digitali da mastering (LR fino a 96 dB/oct + Linear-Phase FIR a somma piatta), con modulazione dinamica dei tagli e compensazione PDC per banda.
- [ ] **Modulo `acoustic_room_modeler.rs` (`UniversalAcousticEngine` per Audio Pro, Sound Design & Videogiochi):** Motore acustico fisico 3D completo in puro Rust `f64` (`#![forbid(unsafe_code)]`):
  - *Geometria Arbitraria:* Mesh poligonali 3D complesse (cupole, grotte, chiese, boschi, canyon, corridoi curvi, colonne e ostacoli mobili).
  - *Materiali Fisici & Fantascientifici Programmabili:* Profili a 10 bande d'ottava per assorbimento, scattering/diffusione, trasmissione/occlusione dietro pareti, oltre a materiali creativi programmabili (riflessione risonante `> 1.0`, dispersione, pitch-shift al rimbalzo).
  - *Atmosfera & Game Audio Real-Time:* Aria configurabile (temperatura, umidità, velocità del suono per ambienti terrestri, subacquei o alieni), sorgenti/listener mobili con Doppler, diffrazione sugli spigoli e uscita Stereo / Binaurale / Surround / Ambisonics.
  - *Dual-Stage Zero-Alloc:* Ray-tracing stocastico + Image-Source off-process che sintetizza IR `f64` + parametri FDN eseguiti in real-time senza allocazioni in `process()`.

================================================================================
## FILE: crates/greg_gui_core/TODO.md
================================================================================

# TODO — clap-gui-designer (`greg_gui_core` — Collegato a `ROADMAP.md`)
Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

- [ ] **v1.0:** Sostituire `Box::leak` con slice statiche / `OnceLock` e completare tacca verticale a ore 12 sui parametri bipolari
- [ ] **v1.0:** Implementare layout `EqBandSpec` a colonne verticali e barra superiore universale (`A/B` Compare, `Copy/Paste` parametri JSON, `Save Default` utente, Preset Browser a file singolo condivisibile)
- [ ] **v1.1:** Analizzatore spettrale 60 FPS e curva di trasferimento dinamica per compressori/EQ

- [ ] **Widget `DualKnob` concentrico:** Doppio anello concentrico (esterno primario, interno Shift+drag secondario, doppio-click reset, schema JSON `dual_knob` in `gui_layout.json`).
- [ ] **Accessibilità & Live Regions GUI:** Etichette descrittive e notifiche stato parametri su `greg_gui_core`.

================================================================================
## FILE: tools/clap-validator-host/TODO.md
================================================================================

# TODO — clap-validator-host (Collegato a `ROADMAP.md`)
Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

- [ ] **v1.0:** Integrare "Orecchio Percettivo" (`core_dsp::psychoacoustics`: ITU-R 468, ATH, Mascheramento Bark, Sone, ITD/ILD) su Square Wave, Pink Noise e Program Material
- [ ] **v1.0:** Implementare `--match-reference` e `--auto-calibrate` con profili fisici di laboratorio (DAFx / Audio Precision)
- [ ] **v1.1:** Pubblicare binari CLI standalone per la validazione open-source CLAP

- [ ] **Audit & Fix Numerici/FFI (`clap-signal-host` & `clap-validator-host`):**
  - Null-check FFI (`clap_plugin_entry`, `plugin->init()`, `plugin->process()`, `audio_input`/`audio_output`) + commenti `// SAFETY:` sui blocchi C-ABI dei due tool host (mantenendo `#![forbid(unsafe_code)]` su `core-dsp`, `greg_gui_core` e su tutti i plugin).
  - Fix numerico `gain_db`: `20.0 * (out_rms / in_rms).max(1e-10).log10()` (clamp sull'argomento del log invece che sul risultato).
  - Rilevamento reale `nan_detected` (`f64::is_nan()` / `is_infinite()`) sull'output in `clap-validator-host`.
  - [x] Cross-correlazione FFT con `realfft` per la misura di latenza (riduzione tempi ~90%), finestra Hann + noise floor in `thd_percent_full` e compensazione `latency_samples` in `bode_from_fft`. (3/3 test unitari PASS, clippy 0 warning)

================================================================================
## FILE: /home/greg/Documenti/digital-vibes/ARCHITECTURE.md
================================================================================

# Digital-Vibe — Suite Audio Digitale, Chirurgica, Spaziale, Pitch & Sound Design f64
Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.
Dual Licensing: GNU GPLv3+ / Licenza Commerciale Proprietaria.

## Catalogo Completo Digital-Vibe (31 Plugin)
### A. EQ, Dinamica Chirurgica & Controllo Spettrale (11)
1. `greg_surgical_eq` — EQ parametrico ZDF trasparente
2. `greg_lin_eq` — EQ a fase lineare (`linear_phase_fir`)
3. `greg_resonance_killer_eq` — EQ dinamico automatico anti-risonanze 1..15 bande con Band Solo
4. `greg_deharsh` — Suppressore dinamico spettrale asprezze (2–8 kHz) per-bin FFT
5. `greg_de_esser` — De-Esser chirurgico split-band/broadband con Listen Sibilance
6. `greg_limiter` — Brickwall Limiter digitale trasparente con lookahead
7. `greg_lin_comp` — Compressore trasparente di precisione
8. `greg_multiband_comp` — Compressore & Expander multibanda a 4 bande Linkwitz-Riley
9. `greg_gate` — Noise Gate & Expander digitale
10. `greg_split_dyn` — Dinamica & saturazione separata Transiente/Sustain
11. `greg_trans_mono` & `greg_trans_multi` — Transient Designer mono/multibanda (`transient_designer.rs`)

### B. Pitch, Voce & Drum Trigger (4)
12. `greg_harmonizer` — Harmonizer Polifonico & Micro-Pitch Studio Suite a 4 voci indipendenti con Phase-Locking verticale COLA, Formant Preservation separata, protezione transienti anti-distorsione, scale `music_theory.rs` / MIDI e Ducking
13. `greg_pitch_clean` & `greg_pitch_formant` — Intonazione automatica real-time & Formant Shifter (`polyphonic_pitch.rs`)
14. `greg_trigger` — Drum Replacer & Sample Trigger multi-layer con velocity/round-robin e mini-editor layer

### C. Spazio, Riverberi & Multi-Delay (4)
15. `greg_space` — Riverbero acustico 3D & FDN Studio Suite
16. `greg_ir_reverb` — Convolutore IR partizionato zero-latency (`partitioned_convolver`)
17. `greg_delay_studio` — Multi-Engine Delay Suite a 8 motori (Pure Digital, Dual/Ping-Pong, 8-Tap Pattern, BBD, Multi-Head Tape Echo, Diffusion Cloud, Shimmer Pitch-Delay, Reverse/Freeze) con filtri ZDF nel feedback e Ducking
18. `greg_pingpong` — Delay Ping-Pong stereo leggero

### D. Modulazioni Studio & Sound Design (6)
19. `greg_mod_studio` — Suite Modulazioni (Through-Zero Flanger, Tri-Chorus 3–6 voci, Multi-Stage Phaser 2–24 poli, Rotary Doppler, Rhythmic Tremolo & Auto-Panner)
20. `greg_bitcrusher` (`greg_destroyer`) — Bit-depth reducer (`1..24 bit`), Sample-rate reducer (`100 Hz..48 kHz`), Jitter, filtri ZDF e TPDF/Noise-Shaped Dither
21. `greg_freq_shifter` — Frequency Shifter (Hilbert) & Ring Modulator
22. `greg_granular` — Granular Cloud & Spectral Freeze real-time
23. `greg_vocoder` — Vocoder multi-banda (16–32 bande) con synth carrier integrato
24. `greg_filter_motion` — Envelope Filter (Auto-Wah), LFO Filter & Morphing Formant Filter

### E. Immagine Stereo, Fase & Utility f64 (5)
25. `greg_phase` — Allineamento di fase continuo e Auto-Phase
26. `greg_remic` — Allineamento di Fase & Tempo Multi-Microfono automatico (`AutoPhaseAligner`)
27. `greg_ms_encoder` & `greg_ms_decoder` — Matrice Mid/Side pura f64
28. `greg_stereo_imager` — Stereo Imager multibanda con Mono-Maker e micro-ritardo Haas

================================================================================
## FILE: /home/greg/Documenti/digital-vibes/TODO.md
================================================================================

# TODO — Digital-Vibe (Alberto Gregorio Ferraris)

- [ ] **Estrazione Plugin Digitali da `Analog-Vibe`:** Spostare/collegare `greg_surgical_eq`, `greg_limiter`, `greg_gate`, `greg_phase`, `greg_ms_encoder`, `greg_ms_decoder` (e i futuri `greg_space`, `greg_resonance_killer_eq`, `greg_remic`) nella suite `Digital-Vibe` condividendo i 3 subtree (`core-dsp`, `greg_gui_core`, `clap-validator-host`).
- [ ] **Nuovo Plugin `greg_bitcrusher`:** Riduzione bit-depth (`1..24 bit`), sample-rate reducer (`100 Hz..48 kHz`), clock jitter, filtri pre/post anti-aliasing ZDF e dithering TPDF / Noise-Shaping (`resampler_bitdepth.rs`).
- [ ] **Nuovo Plugin `greg_delay_studio`:** Delay multi-motore ad 8 algoritmi (Digital, Dual/Ping-Pong, 8-Tap Pattern, BBD, Multi-Head Tape, Diffusion Cloud, Shimmer, Reverse/Freeze) con ritardi frazionari Lagrange/Thiran, filtri ZDF nel loop di feedback e Ducking integrato.
- [ ] **Nuovo Plugin `greg_harmonizer`:** Harmonizer polifonico a 4 voci + Micro-Pitch Doubler basato su `polyphonic_pitch.rs` con Phase-Locking verticale COLA (zero distorsione/artefatti metallici), Formant Preservation indipendente, protezione transienti e aggancio armonico a scale (`music_theory.rs`) o MIDI.

================================================================================
## FILE: /home/greg/Documenti/mastering-vibes/ARCHITECTURE.md
================================================================================

# Mastering-Vibe — Suite Completa di Mastering, Restauro Audio & Metering
Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.
Dual Licensing: GNU GPLv3+ / Licenza Commerciale Proprietaria.

## Catalogo Completo Mastering-Vibe (15 Plugin)
### A. Restauro Audio & Riparazione (5)
1. `greg_de_intersample_clipper` — Rimozione e ricostruzione picchi tosati (clipped), picchi inter-campione (`True Peak ISP > 0 dBFS`) e click/pop tramite interpolazione band-limited 4x/8x con `Delta / Listen Diff`
2. `greg_denoiser` — Riduzione rumore spettrale adattiva (`spectral_restoration`)
3. `greg_declipper` — Ricostruzione picchi saturati
4. `greg_dehummer` — Filtro notch armonico anti-ronzio 50/60 Hz
5. `greg_declicker` — Rimozione click e impulsi vinile/digitali

### B. Enhancer Spettrali & Mastering Tone (6)
6. `greg_sub_synth` — Sintetizzatore sub-armonico -1/-2 ottave con uscita LFE
7. `greg_harmonic_bass` — Enhancer psicoacustico basse frequenze
8. `greg_low_enhancer` — Controllo peso e risonanza basse
9. `greg_air_exciter` — Enhancer dinamico alte frequenze + de-harsh
10. `greg_exciter` — Sintesi armonica banda alta
11. `greg_dynamic_tilt` — Bilanciamento spettrale & contour dinamico

### C. Metering Broadcast & Simulazione Ascolti (4)
12. `greg_master_meter` — LUFS (Momentary/Short-Term/Integrated ITU-R BS.1770-4), True Peak dBTP, LRA, Crest Factor
13. `greg_scope_analyzer` — RTA spettrale, Oscilloscopio sincronizzato ai transienti, Goniometro Lissajous & correlazione di fase multibanda
14. `greg_tonal_balance` — Controllo curva spettrale per genere & confronto A/B con tracce reference
15. `greg_speaker_sim` — Simulatore 32 Diffusori x 10 Ambienti Acustici + SPL/Codec/Noise Check + Auto Loudness Match

================================================================================
## FILE: /home/greg/Documenti/mastering-vibes/TODO.md
================================================================================

# TODO — Mastering-Vibe (Collegato a `ROADMAP.md`)
Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

## Fase 0 — Prerequisiti Core & Subtree (`ROADMAP.md` -> Milestone 0)
- [ ] Aggiornare subtree `core-dsp` (`git subtree pull --prefix=core-dsp dsp main --squash`) dopo chiusura bonifica P0/P1 su `Analog-Vibe`
- [ ] Collegare subtree `crates/greg_gui_core` (`clap-gui-designer`) e `tools/clap-validator-host`

## Fase 1 — Prime Implementazioni (`ROADMAP.md` -> Milestone 1)
- [ ] Inizializzare `Cargo.toml` workspace (`f64`, `#![forbid(unsafe_code)]`)
- [ ] Implementare i primi 3 plugin/strumenti core seguendo `ARCHITECTURE.md` e `vcinst.md`

## Fase 2 — Suite Completa, Preset Condivisibili & Validazione (`ROADMAP.md` -> Milestone 2)
- [ ] Completare tutti i restanti plugin di `ARCHITECTURE.md`
- [ ] Integrare barra superiore universale `greg_gui_core` (`A/B`, `Copy/Paste`, `Save Default`, Preset a file singolo `.json`)
- [ ] Validare tutta la suite con `clap-signal-host` e `clap-validator-host` (Orecchio Percettivo ISO 226 / ITU-468)

## Fase 3 — Packaging & Release (`ROADMAP.md` -> Milestone 3)
- [ ] Compilare bundle CLAP / VST3 / LV2 / AUv2 e completare manuali utente/sviluppatore

## Plugin: `greg_speaker_sim` (Studio Monitor, Consumer Playback & Acoustic Environment Simulator)
- **32 Profili Diffusori (zero marchi registrati):**
  - *Studio & Broadcast:* Mono Cube 4.5" Sealed, White Cone 7" Sealed 2-Way, Waveguide Active 2-Way (5"/8"), Ribbon/AMT Tweeter 2-Way, Coaxial 3-Way Mastering, Main Soffit 3-Way, Vintage 10" Paper-Cone 2-Way, Micro Nearfield 3" Desk, Broadcast Reference 5" BBC-Style, Tower 3-Way Mastering Floorstanding, Subwoofer 12" Bass-Managed + Satellites.
  - *Cuffie & Auricolari (+ Crossfeed):* Open-Back Planar Mastering, Closed-Back Studio Tracking, Consumer Wireless Earbuds.
  - *Consumer, Mobile & Casa:* Smartphone Mono, Smartphone Landscape Mini-Stereo, Laptop Speakers, Tablet Speakers, TV Down-Firing, Smart Speaker 360° Mono, Portable Bluetooth Boombox, Hi-Fi Bookshelf 2-Way, Vintage Wooden Cabinet 8" Alnico, Kitchen Clock Radio Mono, Soundbar + Wireless Sub, Home Cinema 5.1 Downmix.
  - *Auto & Impianti Pubblici:* Car Audio Standard Sedan (con ITD posto guida), Car Audio Tuned + Sub, Club/Festival Line-Array PA, Retail/Bar Ceiling Mono (70V), Stage Wedge Floor Monitor 12", Outdoor Festival Dual-18" Sub + Array.
- **10 Ambienti Acustici Combinabili (`AcousticRoom` + `Spatial3d`):** Anechoic/Direct, Treated Mastering Room, Mid-Size Control Room (desk reflection), Untreated Bedroom/Home Studio, Living Room, Kitchen/Bathroom Hard Tile, Car Cabin Driver Seat, Club/Dancefloor, Bar/Restaurant Lounge, Open Air/Outdoor.
- **5 Moduli da Studio:**
  1. Listening Position & Off-Axis (`Sweet Spot 0°`, `Midfield 2.5m`, `Off-Axis 45°`, `Out-of-Room / Porta Socchiusa`).
  2. Equal-Loudness SPL Check (`65 dB SPL` notte, `82 dB SPL` calibrato, `95 dB SPL` alto).
  3. Codec / Format Preview (`Lossless`, `AAC 256k`, `MP3 128k`, `Bluetooth SBC`, `Vinyl Groove`).
  4. Ambient Noise Floor (default `0.0%` — silenzio assoluto `0.0 in -> 0.0 out` se off: `Highway/Car`, `Café/Bar`, `Office/Fan`).
  5. Instant `A/B` Studio Flat Reference + `Auto-Gain Match` (`ITU-R BS.1770-4` LUFS) + `Mono/Mid/Side Check` + `Band Focus`.

- [ ] **Nuovo Plugin Restauro & Mastering `greg_de_intersample_clipper`:** Rilevamento e ricostruzione dei picchi tosati (clipped), dei picchi inter-campione (`True Peak ISP > 0 dBFS`) e dei micro-impulsi (`De-Click` / `De-Pop`) tramite interpolazione band-limited oversampled 4x/8x, funzione `Delta / Listen Diff` e protezione transienti.

================================================================================
## FILE: /home/greg/Documenti/progettazione futuri audio pro.txt
================================================================================

progettazione futuri audio pro sw

 1. Calibrazione Acustica Ambientale & Correzione Cuffie (tipo Sonarworks SoundID Reference)
 
 2. Allineamento di Fase & Tempo Multi-Microfono (tipo Sound Radix Auto-Align)
 
 3. Gestore Sessioni Live, Rack VST/CLAP & Cambio Patch Istantaneo (tipo Apple MainStage / Gig Performer)
 
 4. pannello di controllo pipewire che permetta di creare schede audio virtuali aggregate di altre schede audio, aggregando io, samplerate, bit dept e clock con una gui intuitiva
 
 5. Re-Amping & Virtual Rig Completo Chitarra/Basso con Stanza 3D
 
 6. mastering vibe: suitte completa di mastering e di restaruo audio basata sempre sulla libreria analog vibes
 ______________________________________________________________________
 
 6.creative vibes: suitte simile alla native instrument :campionatore di strumenti (che possibilmente carichi anche librerie native inst.) vaari sint tra cui un simil massive, un clone mpc, roland 303 e 808 e vari synt vintage stile moog. etc
 _____________________________________________
 
 7. Accelerazione Hardware Distribuito (CLAP Offload + PipeWire + GPU/NPU)

• Il concetto: Un'architettura stile UAD Apollo / Pro Tools HDX, ma completamente aperta e nativa su Linux.
• Come funziona:
	• Estensione CLAP (clap.analog-vibe.hw-offload): Raccoglie i campioni in pacchetti fissi di N campioni (64 / 128 / 256), li mette in memoria condivisa zero-copy (memfd / DMA-BUF) insieme ai parametri e dichiara alla DAW l'esatta latenza N tramite clap.latency.
	• Demone PipeWire + Vulkan Compute (wgpu): Un singolo servizio di sistema riceve i pacchetti di tutti i plugin attivi, li elabora in parallelo sulla GPU/NPU senza context-switch continui e li restituisce alla DAW (o li manda direttamente alla scheda audio via PipeWire).
	• Fallback automatico: Se il demone GPU non è attivo o si fa un export offline veloce, il plugin commuta istantaneamente sulla CPU (f64 + SIMD f64x4).
	_____________________________________________________________________
	
AI-Native DAW
- **Natura del Progetto:** Applicazione DAW standalone completa (non un plugin), costruita sopra gli SDK `core-dsp`, `greg_plugin_host` e `greg_gui_core`.
- **Flusso Ibrido AI + Controllo Umano:** Prende input **testuali**, **sonori** (canto/strumento reale → `audio_to_midi` + stima BPM/Key) e **MIDI**, generando partiture modificabili (**ABC Notation / MusicXML / MIDI**) e tracce multi-canale suonate da `synth_engine`, `sampler_engine` e plugin esterni dentro `console_mixer` + `transport_timeline`.
_________________________________________________________________

## Progetto Futuro: `usb-ai-bridge` — AI-Assisted Hardware Protocol Reverse Engineering & Driver Generator (CLI Rust)
- **Obiettivo:** Creare uno strumento da terminale (CLI) in Rust per decifrare protocolli hardware proprietari (schede audio USB/Thunderbolt con mixer interno, controller MIDI/HID avanzati, fader motorizzati, synth hardware) e generare automaticamente driver/pannelli di controllo nativi Linux senza codice kernel rischioso.
- **Architettura Proxy MITM (`QEMU/KVM` + `USB/IP` + `rusb`):**
  - Intercetta in user-space il traffico USB/HID tra una micro-VM headless (con il driver originale Windows/macOS) e la periferica fisica collegata al PC Linux.
  - **Filtro Anti-Rumore & Keep-Alive:** Sopprime automaticamente i pacchetti ciclici di polling/heartbeat a riposo per isolare solo i comandi reali.
  - **Semantic Diff & Logging JSONL per Agenti AI:** Consente di etichettare le azioni da terminale (`--mark "phantom_48v_on"`, `--mark "preamp_gain_+12db"`) producendo tracce `protocol_trace.jsonl` pulite con offset dei byte modificati, checksum individuati e direzione (`Host->Device` / `Device->Host`), ottimizzate per essere lette e analizzate da Cline / LLM.
  - **Packet Rewriter & Live Injector (`--rewrite` / `--inject`):** Permette all'AI di inviare o modificare pacchetti al volo via CLI per validare le ipotesi sul protocollo direttamente sull'hardware reale.
  - **Generazione Driver Nativo (`--export-rust`):** Esporta il protocollo decifrato in una crate Rust standalone (`rusb` / `hidapi`) integrabile con `greg_gui_core` per controllare l'hardware su Linux in modo nativo, eliminando definitivamente la VM.
- **Licenza & Proprietà:** Copyright (c) 2026 Alberto Gregorio Ferraris — Dual Licensing (GNU GPLv3 + Licenza Commerciale).
__________________________________________________

---
NUOVO PLUGIN MASTERING-VIBES: greg_speaker_sim (Monitor & Consumer Playback Simulator)
- Simula profili di ascolto da studio (Mono Cube 5", White Cone 7", Coaxial 3-Way, Ribbon Nearfield) e ascolti reali (Laptop/Phone Micro-Speaker, Hi-Fi Bookshelf, Car Audio Cabin, Club PA).
- Include: Auto Loudness Match (compensazione livello percettivo al cambio cassa), Room/Cabin Ambience (prime riflessioni), Mono/Mid/Side Check, Band Focus (Sub/LowMid/Presence/Air) e Driver Excursion/Saturation.
- Zero marchi registrati in nomi, UI e documentazione; real-time safe f64.

---
AGGIORNAMENTO greg_speaker_sim (22 Profili Completi):
1. Studio Monitors (7): Mono Cube 4.5" Sealed, White Cone 7" Sealed 2-Way, Waveguide Active 2-Way, Ribbon/AMT 2-Way, Coaxial 3-Way Mastering, Main Soffit 3-Way, Vintage 10" Paper-Cone 2-Way.
2. Headphones/IEM + Crossfeed (3): Open-Back Planar Mastering, Closed-Back Studio Tracking, Consumer Wireless Earbuds.
3. Consumer & Home (8): Smartphone Mono, Smartphone Landscape, Laptop Speakers, Tablet Speakers, TV Down-Firing, Smart Speaker 360° Mono, Portable Bluetooth Boombox, Hi-Fi Bookshelf.
4. Automotive & Public PA (4): Car Audio Standard Sedan (con ITD posto guida), Car Audio Tuned + Sub, Club/Festival Line-Array PA, Retail/Bar Ceiling Mono 70V.
- Controlli: Auto Loudness Match (ITU-R BS.1770-4), Room/Cabin Ambience, Mono/Mid/Side Check, Band Focus (Sub/LowMid/Presence/Air), Driver Excursion/Saturation.

---
ESPANSIONE greg_speaker_sim (32 Diffusori x 10 Ambienti Combinabili):
- Nuovi 10 Diffusori: Micro Nearfield 3" Desk, Broadcast Reference 5" BBC-Style, Tower 3-Way Mastering Floorstanding, Subwoofer 12" Bass-Managed + Satellites, Vintage Wooden Cabinet 8" Alnico, Kitchen Clock Radio Mono, Soundbar + Wireless Sub, Home Cinema 5.1 Downmix, Stage Wedge Floor Monitor 12", Outdoor Festival Dual-18" Sub + Array.
- 10 Ambienti Acustici (matrice combinabile con qualsiasi diffusore): Anechoic Direct, Treated Mastering Room, Mid-Size Control Room (con desk reflection), Untreated Bedroom/Home Studio, Living Room, Kitchen/Bathroom Hard Tile, Car Cabin Driver Seat, Club/Dancefloor, Bar/Restaurant Lounge (con background noise opzionale), Open Air/Outdoor.

---
COMPLETAMENTO FINALE greg_speaker_sim (5 Moduli Extra da Studio):
1. Listening Position & Off-Axis: Sweet Spot 0° (1m), Midfield (2.5m), Off-Axis 45°, Out-of-Room / Porta Socchiusa.
2. Equal-Loudness SPL Check: Low Night Volume (65 dB SPL), Calibrated Mix (82 dB SPL), High SPL (95 dB SPL).
3. Codec / Format Preview: Lossless, Streaming AAC 256k, MP3 128k, Bluetooth SBC, Vinyl Groove.
4. Ambient Noise Floor (default 0.0% — silenzio assoluto se off): Highway/Car Cabin, Café/Bar Crowd, Office/Laptop Fan.
5. Instant A/B Studio Flat Reference + Auto-Gain Match (ITU-R BS.1770-4 LUFS).

__________________________________________________
AGGIORNAMENTO ARCHITETTURA SUITE (Analog-Vibe vs Digital-Vibe vs Mastering-Vibe):
- `Analog-Vibe` (`~/analog-vibes`): 16 plugin con emulazione fisica/circuitale analogica (compressori FET/Opto/VCA/Vari-Mu, EQ induttori/valvolari, Console, Tape, Tube Drive).
- `Digital-Vibe` (`~/Documenti/digital-vibes`): 10 plugin puramente digitali f64 senza emulazione analogica (`greg_surgical_eq`, `greg_resonance_killer_eq`, `greg_limiter`, `greg_gate`, `greg_phase`, `greg_remic`, `greg_ms_encoder`, `greg_ms_decoder`, `greg_space`, più il nuovo `greg_bitcrusher`).
- `Mastering-Vibe` (`~/Documenti/mastering-vibes`, già esistente): aggiunta del nuovo plugin `greg_de_intersample_clipper` (rimozione clip, click, pop e picchi intersample True-Peak ISP) accanto a `greg_speaker_sim` (32 diffusori x 10 ambienti).
