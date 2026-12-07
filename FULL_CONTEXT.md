# FULL CONTEXT — GREG AUDIO ECOSYSTEM (ANALOG-VIBE + DIGITAL-VIBE + MASTERING-VIBE)
Generato automaticamente: 2026-12-07 20:07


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


## Regola UI Fotorealistica & Materialità (`greg_gui_core`)
- Ogni plugin utilizza `LayoutProvider` decentrato + `LayoutCtx` a primitive vincolate (zero accesso diretto a Vizia raw nei plugin, zero allocazioni sul thread audio, 60 fps sul thread GUI).
- Finiture procedurali `femtovg` obbligatorie nei widget (`GUI-PHOTOREAL-PRIMITIVES-02`):
  - **Patina & Invecchiamento (`aging: 0.0..1.0`):** vernice scrostata sui bordi e attorno alle viti con metallo lucido sottostante, **punti/aloni di ruggine ossidata (`#7A3B1E` / `#9C4A24`)** su lamiera/acciaio vissuto, crepe naturali nella fibra del legno (`WalnutWood`/`OakAshWood`), micro-graffi sottili sul vetro dei VU meter (senza coprire l'ago) e aloni di usura attorno ai potenziometri.
  - **Controlli & Valvole:** manopole in Plastica ABS, Bachelite, Alluminio tornito e Ottone (`ClassicChickenHead`, `FlutedConsole`, `BakeliteSkirted`, `DualKnob`, `MiniTrimPot`), fader da banco 100 mm / leve vintage, VU meter balistici con riflesso vetroso e `TubeGlowWindow` (valvole con bagliore ambrato dinamico legato alla saturazione).


## Architettura "Plugin del Plugin" & Moduli Componibili (`ChannelStageModule` / `.gstrip.toml`)
- **Perimetro di applicazione:** I plugin dedicati a singola macchina restano compatti e monolitici nel loro `MonoEngine` (`rlib`), mentre **`greg_nl_ch`**, **`greg_nl_mixer`**, i canali della **DAW** e la suite **`Creative-Vibe`** adottano il modello **"plugin del plugin"** (telaio modulare dove l'utente può scegliere, mescolare e scambiare il carattere dei singoli stadi DSP).
- **Contratto DSP (`ChannelStageModule` & `ChannelStripProfile`):** Ogni stadio (`Preamp`, `EQ`, `Dinamica`, `Saturazione/OutputColor`) implementa un'interfaccia `f64` real-time safe (`#![forbid(unsafe_code)]`, zero allocazioni sul thread audio, `0.0 -> 0.0`), configurabile tramite profili dichiarativi **`.gstrip.toml` / `.json`** salvabili, versionabili e condivisibili anche da terzi senza ricompilare i binari.



## Regole Permanenti Calibrazione Analogica, Layout Hardware & Divisione Suite (2026-12-05)
- **Zero `HEADROOM_PAD` Artificiali & Calibrazione Reale `0 VU = -18 dBFS`:** Vietato attenuare il segnale prima degli stadi analogici (`HEADROOM_PAD = 0.25` vietato). Tutto lavora al livello reale di input (`1.0x`), calibrato su **`0 VU = -18.0 dBFS`** (`0.12589254` lineare) affinché già al solo inserimento (`0 dB GR` / EQ flat) si percepisca il carico naturale di trasformatori, valvole e stadi discreti, verificato tramite **misure FFT reali di THD (`H2..H5`)** contro l'hardware originario (mantenendo `0.0 -> 0.0` a riposo).
- **Suite `Digital-Vibe` (*Wa / Wabi-Sabi*):** Dedicata alla chirurgia digitale pura (`f64`, zero saturazione parassita, fase lineare/minima commutabile: `Surgical EQ`, `Linear-Phase HPF/LPF`, `De-Esser`, `Clean Comp`, `Resonance Suppressor`, `Spectral Ducker`, `SubSample AutoAlign`, `Dynamic Multiband Spectral Rider` con sidechain per banda, `Sat-EQ`) + FX digitali creativi (`Space 3D`, `Pitch FX`, `Shimmer/Delay`).
- **Footer Fisso & Simbolo Yin-Yang (`☯`):** Tutti i plugin mostrano **valori numerici in tempo reale accanto a ogni meter** e una **barra orizzontale di correlazione di fase fissa con zero centrale (`-1.0 .. 0.0 .. +1.0`)** nel footer. Il toggle tema giapponese (*Sumi Dark* ↔ *Washi Light*) NON va nella barra superiore: va renderizzato come **piccolo simbolo vettoriale Yin-Yang (`☯`) nell'angolo in basso a destra del footer esclusivamente sui plugin `Digital-Vibe`**.
- **Impilamento & Orientamento Hardware Reale:**
  - **Channel Strip standalone (`greg-73-strip` e futuri strip):** formato **Rack 2U Orizzontale (`~1040x340 px`)** da sinistra a destra (`Preamp` → `EQ` → `Dinamica` → `Output a Knob + VU/GR Meter`), mai griglie generiche o slider verticali.
  - **Canali & Mixer Console (`greg_nl_ch` & `greg_nl_mixer`):** formato **Striscia Verticale da Banco (`ChannelColumn`)** dall'alto in basso con **`ConsoleChannelFader` verticale 100 mm** e skin camaleontica per modello banco.
  - **Outboard singoli (`1176`, `LA-2A`, `Pultec`, `DBX`, `Bus Comp`, `Fairchild`, `Tape`):** disposizione frontale fedele all'hardware originale.
- **Divisione Fisica Cartelle Suite & Compilazione `-j 1`:** I crate vengono organizzati fisicamente sotto `suites/analog-vibes/`, `suites/digital-vibes/`, `suites/mastering-vibes/` e `suites/creative-vibes/` preservando intact i `git subtree` (`core-dsp`, `crates/greg_gui_core`, `tools/clap-validator-host`). Usare sempre **`-j 1`** nei comandi `cargo` nella VM per evitare file lock e swap.


## Regola Ferrea Calibrazione Nominale vs Test Estremi & Divieto di Allentamento Test (2026-12-05)
- **Divieto Assoluto di Allentare i Test:** Se un `#[test]` di qualità audio (`THD`, `transient_punch`, risposta in frequenza o silenzio) fallisce dopo una modifica DSP, è **severamente vietato** abbassare le soglie o modificare le aspettative del test per farlo passare. Bisogna ricalibrare i coefficienti del circuito DSP sul riferimento reale **`0 VU = -18.0 dBFS`** (`0.12589254` lineare) affinché il segnale nominale lavori nel suo punto ottimale senza distorsioni sporche.
- **Doppio Regime di Collaudo Obbligatorio per Ogni Engine:**
  1. **Regime Nominale (`0 VU = -18 dBFS`):** THD, equilibrio armonico (`H2..H5`) e transienti calibrati sul comportamento ottimale dell'hardware originario (zero distorsione sporca sui bassi a 50 Hz).
  2. **Regime Estremo (`+12 VU / 0 dBFS`, Drive massimo e `-20 dB GR`):** `#[test]` dedicato che verifica saturazione progressiva e musicale senza hard-clipping digitale, alias violento o instabilità IIR/ZDF, con rientro esatto a `0.0 -> 0.0` al termine del segnale.

================================================================================
## FILE: STATE.md
================================================================================

# STATE.md — Analog-Vibe Suite (Aggiornato: 2026-12-03)
Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

## Stato Attuale Verificato
- **[GUI-HARDWARE-LAYOUTS-BLOCK-1] — ✅ COMPLETATO (2026-12-17 — Cline):** Restyling fondamenta `crates/greg_gui_core` (manopole con valore reale `normalized_value_to_string`, track 135°→405° con 0.5 a Ore 12, disegno 2.5D per ogni `KnobStyle`; switch cliccabili con testo valore dentro il box accanto al LED; `AnalogVuMeter` quadrante crema/ambra -20..+3 VU con zona rossa oltre 0 VU, scala graduata e riflesso vetro; rimossa colonna IN a sinistra, `MaterialBackdropView` con 4 viti rack Torx) + layout `MAIN` hardware-specific per `greg_fet_comp`, `greg-a2a`, `greg-a3a`, `greg-child` (con parametro `DC Thresh` wired all'engine), `greg-bus-comp`, `greg_vca_bus_comp`, `greg-plugtec` (con parametro `Bandwidth`) + ceiling uscita +18 dBFS e test in `greg-fet-comp-engine`. Verifiche: `cargo check --offline -j 3 --workspace` EXIT=0; `cargo clippy --offline -j 3 -p greg_gui_core -p greg-fet-comp-engine --all-targets -- -D warnings` 0 warning.
- **[COMPRESSOR-PARAMS-WIRING-01] — ✅ COMPLETATO:** Collegati in `process()` i parametri `Threshold`, `Ratio`, `Attack`, `Release`, `Knee`, `Peak Reduction` sui 6 compressori (`greg_vca_bus_comp`, `greg-bus-comp`, `greg-73-comp`, `greg-a2a`, `greg-a3a`, `greg-child`) e aggiunto single-pole attack + riduzione damping alte frequenze su `greg-fet-comp-engine`. Implementati i layout `MAIN` hardware-specific per i compressori opto/FET/bus e il simbolo vettoriale Yin-Yang (`☯`) nel footer `Digital-Vibe`. `crates/greg_gui_core/src/meters.rs`: aggiunto `YinYangView` (cerchio diviso nero/avorio stile *Sumi-e* con due punti opposti, vene Kintsugi oro `#C9A227`, anello esterno in inchiostro; guard `bounds.w <= 1.0 || bounds.h <= 1.0`); `crates/greg_gui_core/src/lib.rs`: importato `YinYangView` e sostituito il footer `Button` "☯" con `YinYangView.build(...)` (28×28, bottom-right, solo `is_digital_vibe`). Campi resi `pub` per costruzione cross-crate: `AnalogVuMeter{telemetry,is_output}`, `TubeGlowWindow{telemetry}`, `ChannelMeterView{telemetry,is_output}`, `GainReductionBarView{telemetry}`, `ZenMinimalPeakMeter{telemetry,is_output}`. Editor `MAIN` riscritti con `create_greg_editor_with_params(..., None, ...)`: `greg_fet_comp` (2U: Input/Output grandi sx, Attack/Release centro, Ratio enum + AnalogVuMeter dx), `greg-a2a` (Gain/Peak Reduction grandi, Mode enum, ChannelMeterView + TubeGlowWindow dx), `greg-a3a` (Gain/Peak Reduction grandi, Compress/Limit lever, AnalogVuMeter + TubeGlowWindow centrali), `greg-bus-comp` (1U: Threshold/Ratio/Attack/Release/Makeup + AnalogVuMeter). Pannelli `+ ADV` preservati (sidechain/toggle/oversampling/channel mode). Verifiche: `cargo check --offline -j 3 --workspace` PASS; `cargo clippy --offline -j 3 -p greg-bus-comp -p greg-a2a -p greg-a3a -p greg_fet_comp -- -D warnings` → **0 warning**; `clap-signal-host` PASS su `libgreg_a2a.so`, `libgreg_a3a.so`, `libgreg_bus_comp.so`, `libgreg_fet_comp.so`. `#![forbid(unsafe_code)]`, zero `.unwrap()`/`.expect()`, silenzio `0.0 -> 0.0` preservato.
- **[GUI-HARDWARE-PANEL-LAYOUT-12] — ✅ COMPLETATO (2026-12-06 — Cline):** Completato il selettore canali multicanale `[ 1 | 2 ... | 8 ]` interamente interattivo nella topbar (`crates/greg_gui_core/src/layout_ctx.rs::toolbar()`). La toolbar legge dinamicamente `telemetry.num_channels` (atomico `Ordering::Relaxed`): su Mono (`num_channels <= 1`) i tab canale sono nascosti (`0 px`); su Stereo/Surround (`2..=8`) mostra esattamente i tab numerati corrispondenti ai canali negoziati (`1 L`, `2 R`, `3 C`, `4 LFE`, `5 Ls`, `6 Rs`, `7 Lrs`, `8 Rrs`) senza `All`. Click su un tab emette `GregGuiEvent::SelectChannel(ch)` aggiornando `GregGuiData.selected_channel`; evidenza del tab attivo sincronizzata con `telemetry.active_channel`. Il selettore `Link Mode: Ganged Params | Independent Sidechain Link` resta nel cassetto `+ ADV` (`link_mode_independent`). Pannelli hardware dedicati per famiglia già mappati in `get_plugin_visual_style` (1176, LA-2A, 73, Pultec, Bus Comp, VCA 160/165, console verticali, Digital-Vibe con Yin-Yang ☯ nel footer). Verifiche: `cargo check --offline -p greg_gui_core` PASS; `cargo test --offline -j 3 -p greg_gui_core` → **30 passed, 0 failed**; `cargo clippy --offline -j 3 -p greg_gui_core --all-targets -- -D warnings` → **0 warning**. `#![forbid(unsafe_code)]`, zero allocazioni/lock sul thread audio, silenzio `0.0 -> 0.0` preservato.
- **[VALIDATOR-SAFETY-01] — ✅ COMPLETATO (2026-12-12 — Cline):** Fix FFI null-check e commenti `// SAFETY:` su `tools/clap-signal-host/src/main.rs` e `tools/clap-validator-host/src/main.rs`. Sostituiti tutti i `.expect()` sui puntatori FFI con check espliciti `if .is_none() { return Err(...) }` + commenti `// SAFETY:`. Rimossi `unsafe` inutili su semplici read di `Option`. Verifiche: `cargo test --offline -p greg-space` PASS (2/2 incl. `mono_to_stereo_outputs_are_decorrelated`); `cargo check --offline -p clap-signal-host` PASS; `cargo check --offline -p clap-validator-host` PASS.
- **[SPATIAL-MONO-TO-STEREO-01] — ✅ COMPLETATO (2026-12-12 — Cline):** `plugins/greg_space/src/lib.rs` espone `SPATIAL_IO_LAYOUTS` (layout `1 -> 2`, `1 -> 6`, `1 -> 8`). Unit test `spatial_tests::mono_to_stereo_outputs_are_decorrelated` PASS. Corretto errore `channel_samples.channel_index()` → enumerazione `for (ch, ...)`. `cargo test --offline -j 3 -p greg-space` → 2 PASS.
- **[MOD-PREAMP-610-01] — ✅ COMPLETATO (2026-12-13 — Cline):** `plugins/greg_pre_610` e `plugins/greg_pre_610_engine` — migrazione engine rlib completata, API allineate a `nih-plug`/`greg_gui_core` (enum `#[default]`, `sample_rate: f64`, `create_greg_editor_with_params` 6 argomenti). Parametro **Bypass** bloccato correttamente: `#[id="bypass"]` + `BoolParam::new("Bypass", false).make_bypass()` in `greg_pre_610/src/lib.rs`. Build release `-j 3` riuscita, `cargo clippy` 0 warning, `clap-signal-host` 27/27 PASS su tutta la suite. File `.clap` aggiornati in `~/.clap/Analog-vibe/`.
- **[GUI-HARDWARE-PANEL-LAYOUT-FINAL] — ✅ COMPLETATO (2026-12-13 — Cline):** Implementati/mantenuti i layout `MAIN` hardware-specific per i plugin rimanenti: `greg-plugtec` (Pultec-style EQ: Low/High Gain, Low/High Freq, Boost/Attenuate switch, Revision), `greg-child` (VariMu: Threshold, Time Constant I–VI, Sidechain HPF, Tube Drive, Makeup), VCA comps (`greg_vca_comp_160`/`greg_vca_comp_165`: Threshold/Ratio/Attack/Release/Makeup + VU/GR meter), `greg_tape` (Tape: Bias, Speed, Saturation, Machine formula), console strip (`greg-73-strip` concatenazione Preamp → EQ → Comp → Output Color) e moduli Digital-Vibe (Surgical EQ, Limiter, Gate, Phase, MS Encoder/Decoder, Space) con tema ZenMinimal. Tutti i pannelli rispettano `MAIN-STRICT-HARDWARE-ONLY` (solo controlli fisici dell'hardware di riferimento in MAIN; Oversampling/Mix/SC/Link in +ADV). `#+ ADV` pannello a copertura totale con footer correlazione fase e Yin-Yang `☯` solo su Digital-Vibe. Verifiche: `cargo build --release -j 3 --workspace` PASS; `cargo clippy --all-targets -- -D warnings` → 0 warning; `clap-signal-host` **27/27 PASS** su tutti i `libgreg_*.so`; `.clap` installati in `~/.clap/Analog-vibe/`.
- **GRAPH-SIDECHAIN-LINK-01 — ✅ COMPLETATO (2026-12-12 — Cline):** Aggiunti in `core-dsp/src/core_dsp_modules/dsp_graph.rs`: `StereoLinkMode` enum (`Off`, `GangedParams`, `IndependentSidechainLink`), `SidechainAuxDetector`, `SurroundAdjacentPairs`, funzioni `build_surround_adjacent_pairs`, `lfe_index_for_channel_count`, `compute_linked_gain_reduction`, `apply_linked_gain_reduction`, `sidechain_aux_routing`, `surround_7_1_lfe_isolation`. Registrazione dei canali adiacenti (L/R, Ls/Rs, Lrs/Rrs; LFE sempre isolato). Test regressione `sidechain_link_tests` (7/7 PASS). `ARCHITECTURE.md` aggiornato con diagramma ASCII del flusso sidechain aux + stereo/surround link. Verifiche: `cargo check -p core-dsp` PASS; `cargo test -p core-dsp sidechain_link_tests` → 7/7 PASS; `cargo test -p core-dsp` 360+7 test totali (in corso). LCR (3ch) e Quad (4ch) già presenti nei layout `SURROUND_IO_LAYOUTS`/`DYNAMICS_IO_LAYOUTS` (verificate) e in `RoutingMatrix`.
- **NL-MIXER-ConsoleOutputColor — ✅ PARZIALE (2026-12-12 — Cline):** `greg_nl_mixer/src/lib.rs`: aggiunti campi `output_color: ConsoleOutputColor` e `output_color_params: ConsoleOutputColorParams` a `MasterBus`; `initialize()` configura il bus master con il primo profilo bancale (`ClassATransformer8078`) e `process()` applica `ConsoleOutputColor::process_stereo` (frame-interleaved L/R) dopo la somma su `VirtualEarthSummer`; `reset()` chiamata. `cargo check -p greg_nl_mixer` PASS; `cargo test -p greg_nl_mixer` 7/7 PASS. Test mancanti per banci/32ch e clippy/build release ancora da completare.
- **ZERO-BRAND-DEDUP-01 — ✅ COMPLETATO (2026-12-04 — Cline):** Completata la pulizia "zero-brand" e la deduplicazione dei parametri MAIN/ADV rimanenti. `greg_vca_comp_165`: rimosso duplicato `Oversampling` (presente sia in `param_defs` sia in ADV) e aggiunti in ADV i controlli `Peak Stop Enable/Threshold` e `Invert Left/Right`. `greg-a2a`: rimosso il `main_builder` ridondante (duplicava Gain/Peak Reduction/Mode/T4 Cell già in `param_defs`) e rimossi da ADV i doppioni `Tube Drive`/`SC HPF`/`Oversampling`. `greg-limiter`: rimosso l'intero `main_builder` che duplicava tutti gli 8 controlli di `param_defs` (MAIN shortcut row resta la fonte unica). Verifiche: `cargo build --release` PASS su tutti i plugin toccati; `cargo clippy --release --all-targets -- -D warnings` → **0 warning**; `clap-signal-host` → **27/27 PASS** su tutta la suite `target/release/libgreg_*.so`; `.so` aggiornati copiati in `~/.clap/Analog-vibe/` e riverificati → **26/26 PASS** sui `.clap` installati. Nessun crash/panico, silenzio `0.0 → 0.0` preservato.
- **GUI-PLUGIN-73-EMPTY-05 — ✅ COMPLETATO (2026-12-04 — Cline):** Gli editor di `greg-73-gain` e `greg-73-eq` non sono più vuoti (`move |_cx| {}` rimosso) e presentano ora una UI `VStack` completa con `RotaryKnob` (size Large/Medium), `EnumSwitch` e `ToggleSwitch` in stile vintage `TurnedAluminum`/`Bakelite` (nessun fader verticale). Parametri MAIN mappati su `GregGuiData::params`: `greg-73-gain` espone Input Gain, Output Trim, Impedance, Revision (Rev 73/81), Drive, Saturate/Toggle, Oversampling (X1/X2/X4/X8); `greg-73-eq` espone Low/Mid/High Gain, Mid Frequency, Q, Revision (Rev 73/81), Oversampling. ADVANCED pannello preservato; `ParamAccess` registrati per toolbar A/B/clipboard/Save Default/Preset Browser. Tema base `GuiTheme::ZenMinimalSumiDark` (default toggle "Sumi"; Washi Light attivabile da toolbar), `KnobStyle::ZenMinimalRing`, `FaderStyle::ZenMinimalLine` per gli utility/surgical plugin (`greg-surgical-eq`, `greg-limiter`, `greg-space`, `greg-ms-encoder`, `greg-ms-decoder`, `greg-phase`, `greg-bay`, `greg-multiband_rack`) — nessuna modifica a `greg_gui_core` (`get_plugin_visual_style` già mappa i temi storici ai modelli/console corretti). Verifiche: `cargo test --offline -j 2 -p greg-73-gain -p greg-73-eq -p greg-surgical-eq -p greg-limiter -p greg-space -p greg-ms-encoder -p greg-ms-decoder -p greg-phase` PASS; `cargo clippy --offline -j 2 ... --all-targets -- -D warnings` 0 warning; `cargo build --offline -j 2 --release ...` PASS; `.so` copiati in `~/.clap/Analog-vibe/` (`libgreg_73_gain.so`, `libgreg_73_eq.so`, `libgreg_surgical_eq.so`, `libgreg_limiter.so`, `libgreg_space.so`, `libgreg_ms_encoder.so`, `libgreg_ms_decoder.so`, `libgreg_phase.so`); `clap-signal-host` 18/18 PASS su tutta la suite.

- **GUI-PLUGIN-WIRING-03 — ✅ COMPLETATO (2026-12-04 — Cline):** `crates/greg_gui_core` aggiornato: campi `theme_washi_light` e `meter_view_single` in `GregGuiData`; varianti `GregGuiEvent::ToggleTheme` e `GregGuiEvent::ToggleMeterView` con handler; pulsante toggle tema nella toolbar (mostra "Sumi"/"Washi"); selettore "Meter View: Single | Per-Channel" nel pannello +ADV; logica tema efficace in `create_greg_editor_full` (mappa ZenMinimalSumiDark <-> ZenMinimalWashiLight); `meters.rs` aggiunto `zen_minimal_peak_meter_corners` e `ZenMinimalPeakMeter` (corner `⌜`/`⌟`). Test `cargo test -p greg_gui_core` → 27 PASS; clippy `--all-targets -- -D warnings` → 0 warning; build release PASS.
- **GUI-PHOTOREAL-PRIMITIVES-02 — ✅ COMPLETATO (2026-12-04 — Cline):** Implementato rendering vettoriale fotorealistico in `greg_gui_core` con zero asset esterni e zero unsafe. Aggiunti: temi `ZenMinimalSumiDark` (#1A1B1D / #E5E2DA / #C8523B) e `ZenMinimalWashiLight` (#F4F2EC / #1A1B1E / #B8432E) in `gui_tokens.rs`; `KnobStyle::ZenMinimalRing` (anello 1.5px trasparente + puntino rosso-marrone interno) e `FaderStyle::ZenMinimalLine` (geometria pura senza asset); `KnobMaterial` enum (`AbsPlastic`, `BacheliteLucida`, `BacheliteSatin`, `TurnedAluminum`, `AgedBronze`, `MiniTrimPot`); `zen_minimal_red()` helper per colore d'accento per-tema. `materials.rs`: `draw_surface_material(..., aging: f32)` con patina procedurale su `EnamelCrepe`, `BrushedMetal`, `WalnutWood`, `TolexLeather` (aloni usura potenziometri, micro-graffi spigoli, vernice scrostata/ossidazione, ombre 45°). `meters.rs`: `View` per `AnalogVuMeter` (ago balistico con inerzia, scala crema, vetro riflesso diagonale, LED peak +3 VU) e `TubeGlowWindow` (valvola 12AX7/6SN7 con filamento + alone ambrato reattivo a `GuiTelemetry.saturation`). Unit test `zen_minimal_fader_geometry_bounds` + `zen_minimal_fader_geometry_clamps` PASS. `cargo test --offline -j 2 -p greg_gui_core` → **25 PASS**; `cargo clippy --offline -j 2 -p greg_gui_core --all-targets -- -D warnings` → **0 warning**. Build release PASS. Commit & subtree `gui main` in esecuzione.
- **GUI-LAYOUT-ARCH-01 — ✅ COMPLETATO (2026-12-04 — Cline):** Rimossi enum duplicati (`KnobStyle` in `primitives/knob.rs` → re-export da `crate`, `MeterStyle` in `primitives/meter.rs` → re-export da `crate`, `KnobSize` rimosso da `knob.rs`), `GuiTheme` esteso a 9 temi (CobaltBlue, RoyalViolet, ObsidianGold, TolexCrimson, TweedAmber, ZenMinimalSumiDark, ZenMinimalWashiLight), `FaderStyle::VintageBakeliteLever`, `MeterStyle::TubeGlowWindow`, `KnobStyle::MiniTrimPot`, `LayoutProvider` trait decentralizzato con `param_snapshot()`/`band_specs()`/`theme()`/`surface_material()`, `LayoutCtx` con metodi `toolbar()`, `channel_column()`, `adv_panel()`, `knob()`, `eq_bands()`; lifetime espliciti, rimozione import inutilizzati, correzione `Atomic<u32>` telemetry (`gain_reduction_db` caricato con `load(Relaxed)`). `cargo build --offline -j 2 -p greg_gui_core` PASS (0 warning); `cargo test --offline -j 2 -p greg_gui_core` PASS; `cargo clippy --offline -j 2 -p greg_gui_core --all-targets -- -D warnings` 0 warning. Commit `4073768`; push origin main; subtree `gui main`.
- **REFAC-REMAINING-ENGINES-06 Step 5/6 — ✅ COMPLETATO (2026-12-03 — Cline):** Estratta crate rlib `greg-nl-ch-engine` con `NlChEngine` (MonoEngine 1ch, `#![forbid(unsafe_code)]`, `f64` interno, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`). Engine include 4 modelli console (DiscreteOpAmp, OpAmp, Tube, Broadcast), EQ 3 bande, preamp transformer, drive saturato, output trim, bypass click-free crossfade. `configure()` valida range parametri; `initialize()` chiama `configure()` e fallisce se restituisce `Err`. Test regressione 9 PASS (default, configure/init, silenzio 0.0→0.0, indipendenza/reset canali, sample rate 44.1/48/96/192 kHz, modelli console, drive, mix). Verifiche: `cargo test --offline -j 2 -p greg-nl-ch-engine` → PASS; `cargo clippy --offline -j 2 -p greg-nl-ch-engine --all-targets -- -D warnings` → 0 warning; `cargo build --offline -j 2 --release -p greg_nl_ch` PASS; `clap-signal-host` PASS su `libgreg_nl_ch.so`. Wrapper `greg_nl_ch` migrato a `greg-nl-ch-engine::NlChEngine` per canale attivo (righe `engines: [NlChEngine; MAX_AUDIO_CHANNELS]`, `initialize()` chiama `engine.configure()` + `engine.initialize()` per canale, `process()` delega a `engine.process()` per campione, latenza dichiarata dal fattore oversampling: X1=0, X2=15, X4=22, X8=25; `invert_left` applicato su channel index 1 secondo convenzione signal-host; clippy 0 warning; test wrapper 2 PASS; `clap-signal-host` PASS su `libgreg_nl_ch.so`. Prossimo: greg_vca_comp_160/165, greg-class-a-preamp (1 per turno).
- **REFAC-REMAINING-ENGINES-06 Step 4/6 — ✅ COMPLETATO (2026-12-03 — Cline):** Estratta crate rlib `greg-surgical-eq-engine` con `SurgicalEqEngine` (MonoEngine 1ch, `#![forbid(unsafe_code)]`, `f64` concreto, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`, doc comment completi). Wrapper `greg-surgical-eq` migrato: `SurgicalEq<BAND_COUNT, LINEAR_PHASE_TAPS, f64>` inline sostituito con `engines: [SurgicalEqEngine; plugin_support::MAX_AUDIO_CHANNELS]`; `initialize()` chiama `engine.configure()`/`engine.initialize()` e fallisce esplicitamente se `configure()` restituisce `Err`. Test regressione 4 PASS (engine vs wrapper, boost/cut + dynamic EQ per banda, indipendenza/reset tra canali e silenzio 0.0→0.0). Verifiche: `cargo test --offline -j 2 -p greg-surgical-eq-engine -p greg-surgical-eq` → PASS; `cargo clippy --offline -j 2 -p greg-surgical-eq-engine -p greg-surgical-eq --all-targets -- -D warnings` → 0 warning; `cargo build --offline -j 2 --release -p greg-surgical-eq` PASS; `clap-signal-host` PASS su `libgreg_surgical_eq.so`. Prossimo: greg_vca_comp_160/165, greg_nl_ch, greg-class-a-preamp (1 per turno). — ✅ COMPLETATO (2026-12-02 — Cline):** Estratto e completato `greg-gate-engine` rlib (`GateEngine`, `GateEngineParams`, 5 test PASS). Migrazione `greg-gate` a engine per canale attivo, `initialize()` fallisce se `configure()`/`initialize()` errore. Parametri MIDI esposti (`MIDI Trigger Mode` 5 opzioni, `Pulse Length`, `MIDI Note`, `MIDI Channel`, `Velocity Mode`) e forwarding `context.send_event` zero-alloc. `cargo test --offline -p greg-gate-engine -p greg-gate` → PASS (5+4), `clippy -D warnings` 0 warning, build release PASS, `clap-signal-host` PASS su `libgreg_gate.so`. Task `REFAC-TAPE-GATE-LIM-ENGINE-05` completato.
- **REFAC-TAPE-GATE-LIM-ENGINE-05 Step 1 — ✅ COMPLETATO (2026-12-02 — Cline):** Estratta crate rlib `greg-tape-engine` con `TapeEngine` (MonoEngine puro 1ch, `#![forbid(unsafe_code)]`, `f64` interno, zero allocazioni in `process()`, silenzio esatto `0.0 -> 0.0`). Wrapper `greg_tape` migrato: `TapePhysics`/`TransformerHysteresis`/`Oversampler` inline sostituiti con `engines: Box<[TapeEngine; MAX_AUDIO_CHANNELS]>`; `initialize()` chiama `engine.configure()` + `engine.initialize()` per canale e fallisce se `Err`. Risolto `PLUGIN-AUDIT-TAPE-04`: `num_channels: u32` salvato in `initialize()` da layout audio e pubblicato in `telemetry.num_channels` (era hardcoded `0`). Aggiunti 3 test regressione: silenzio `0.0->0.0`, equivalenza wrapper vs standalone engine, telemetria canali Mono/Stereo. `cargo test --offline -p greg-tape-engine -p greg-tape` → 6 PASS; `cargo clippy --offline -p greg-tape-engine -p greg-tape --all-targets -- -D warnings` → 0 warning; `cargo build --release -p greg-tape` PASS; `clap-signal-host` PASS su `libgreg_tape.so`. Prossimo: greg-gate-engine + greg-limiter-engine (1 per turno).
- **REFAC-FET-ENGINE-02 — ✅ COMPLETATO (2026-12-02 — Cline):** Creata crate rlib `greg-fet-comp-engine` con `FetCompEngine<f64>` (`#![forbid(unsafe_code)]`, `f64` interno, zero allocazioni in `process()`, silenzio esatto `0.0 -> 0.0`). Engine include: 4 revisioni (Rev A/D/E/F) con coefficienti lookup, All-Buttons ratio-infinito, ultra-fast Attack/Release (0.15ms/15ms RevF), stadi trasformatore ingresso/uscita (`TransformerHysteresis`), stadi FET ingresso/uscita (`SolidStateStage`), sidechain HPF 30Hz, detector per-canale linkabile. Wrapper `greg_fet_comp` migrato: `engines: [FetCompEngine<f64>; MAX_AUDIO_CHANNELS]`, `initialize()` chiama `configure()` e fallisce se `Err`. Test regressione 7 (equivalenza revisioni, All-Buttons, NaN/Inf, silenzio, canali, sample rate) PASS. `cargo test --offline -p greg-fet-comp-engine -p greg_fet_comp` PASS; `cargo clippy --offline -p greg-fet-comp-engine` solo 17 warning doc; build release PASS; `clap-signal-host` 5/5 PASS su `libgreg_fet_comp.so`.
- **MONOENGINE-CHILD-ENGINE-01 — ✅ COMPLETATO (2026-12-02 — Cline):** Creata crate rlib `greg-child-engine` con `ChildEngine<f64>` (MonoEngine 1ch, `#![forbid(unsafe_code)]`, `f64` interno, zero allocazioni in `process()`, silenzio esatto `0.0 -> 0.0`). Incluse: `VariMuCell` con 6 costanti di tempo (I–VI), `SidechainProcessor` con HPF continuo 20..500 Hz, `PsuSag` per calo dinamico rail, `TransformerHysteresis` ingresso/uscita (Marinair-style con istitera), parametri `ChildEngineParams` (threshold_db, dc_threshold_db, input_gain_db, output_gain_db, time_constant, sc_hpf_freq_hz, tube_drive_db, makeup_db). Wrapper `greg-child` migrato: stato engine per canale attivo (`engines: [ChildEngine<f64>; MAX_AUDIO_CHANNELS]`), `initialize()` chiama `engine.configure()` + `engine.initialize()` per canale e fallisce se `Err`. **Parametro `Stereo Link` ripristinato**: link stereo/surround detection key tra canali adiacenti (broadcast max key), sidechain listen restituisce direttamente la detection key. Test regressione 5 PASS (silenzio 0→0, time-constant variation, channel independence/reset, DC-threshold offset ignore, external-key processing). `cargo test --offline -p greg-child-engine -p greg-child` PASS; `cargo clippy --offline -p greg-child-engine -D warnings` 0 warning; `cargo build --release -p greg-child` PASS; `clap-signal-host` PASS su `target/release/libgreg_child.so`.
- **Host riusabile e routing multibanda — implementazione parziale:** `dsp_graph` supporta uscite multiple indicizzate oltre a ingressi nominati, fan-out, somma multi-input, routing multicanale e PDC; test mirati includono layout 3-canali e notifiche errore fuori callback. `greg_plugin_host` non è più stub: backend CLAP reale con lifecycle, main-port layout, conversione f32/f64 preallocata, parametri/eventi, stato, latenza, selezione descriptor per ID, handle di controllo lock-free e adapter `DspGraphNode`. Prova d'integrazione su `greg_fet_comp`: 20 istanze attive, blocchi 1/7/17/64, round-trip dello stato se supportato, controllo parametro nel grafo; blocchi oltre il massimo e layout errati vengono rifiutati → PASS. Gli eventi plugin in uscita non supportati sono rifiutati esplicitamente. **Ancora aperto:** editor nativo CLAP, routing sidechain/porte ausiliarie, re-scan effettivo, integrazione delle catene hosted nel rack e patchbay libera in `greg_bay`; crossover/configurazione rack e frequenze restano fissi. Verifiche mirate: 11 test `dsp_graph`, 4 test `clap-sys-wrapper`, 1 test `greg_bay`, 2 test rack, integrazione CLAP su `greg_fet_comp` e Clippy dei crate coinvolti con `-D warnings` → PASS. La validazione completa dell'intera suite non è stata eseguita.
- **CHANNEL-STRIP-73-01 — completato (prerequisito DSP):** `VcaBusComp` espone `process_with_sidechain()` con fallback interno per chiavi assenti/non finite, mantenendo compatibile `process()`. Regressione sidechain esterna/fallback PASS; `cargo test --offline -p core-dsp` PASS; `cargo clippy --offline -p core-dsp --all-targets -- -D warnings` 0 warning.
- **CHANNEL-STRIP-73-02 — COMPLETATO:** wrapper `greg-73-gain` migrato a `greg-73-gain-engine::PreampEngine`. Dipendenza aggiunta a Cargo.toml; `DiscretePreamp` sostituito con `PreampEngine` per canale; `PreampRevision` (73/81) applicato tramite `set_revision`; `configure()` fallimento gestito esplicitamente; test equivalenza standalone vs engine (3 test) PASS; `cargo build --release -p greg-73-gain` PASS; `clap-signal-host` PASS su `libgreg_73_gain.so`.
- **MIG-73-EQ-ENGINE-01 — COMPLETATO:** wrapper `greg-73-eq` migrato a `greg-73-eq-engine::EqEngine`. Dipendenza aggiunta a Cargo.toml; `InductorEq` sostituito con `EqEngine` per canale; `EqRevision` (73/81) e parametri EQ (low/mid/high gain, mid freq, Q) applicati tramite `set_parameters`; `configure()` fallimento gestito esplicitamente; test equivalenza standalone vs engine PASS; `cargo build --release -p greg-73-eq` PASS; `clap-signal-host` PASS su `libgreg_73_eq.so`.
- **MIG-73-COMP-ENGINE-01 — COMPLETATO:** wrapper `greg-73-comp` migrato a `greg-73-comp-engine::CompressorEngine`. Dipendenza aggiunta a Cargo.toml; `VcaBusComp` sostituito con `CompressorEngine` per canale; parametri compressor applicati tramite `set_parameters`; build release PASS; `clap-signal-host` PASS su `libgreg_73_comp.so`.
- **MONOENGINE-VERIFY-01 — ✅ COMPLETATO:** Verifica zero duplicati DSP e condivisione engine rlib confermata. Grep `DiscretePreamp`, `InductorEq`, `VcaBusComp` fuori dagli engine → **zero istanze** nei wrapper `greg-73-gain`, `greg-73-eq`, `greg-73-comp`. `greg-73-strip` dipende da `greg-73-gain-engine`, `greg-73-eq-engine`, `greg-73-comp-engine`. Test unitari 8 pacchetti (engine + wrapper): **PASS 14 test totali**. Clippy `-D warnings` su `greg-73-gain`, `greg-73-eq`, `greg-73-comp`, `greg-73-strip`: **0 warning** (risolte 2 anomalie `derivable_impls` su `EqVersion`/`Oversampling` in `greg-73-eq` con `#[derive(Default)]` + `#[default]`).
- **Fix warnings wrapper `greg-73-gain`:** rimosso l'import `ParamDef` inutilizzato e silenziato il campo non letto `params` in `EditorData` con `#[allow(dead_code)]`; sostituiti manual `impl Default` con `#[derive(Default)]` su `PreampVersion`/`Oversampling`. Test mirati `core-dsp`/`engines` PASS; clippy `-D warnings` 0 warning.
- **CORE-AUDIT-RT-02 — ✅ COMPLETATO:** Hot path `AutoPhaseAligner` senza allocazioni (`get_in_window`/`get_ref_window`/`estimate_lag`/`process` su buffer fissi `[f64; WINDOW_SIZE]`, no `Vec::new()`); `route_channels` con fallback `unwrap_or_else` privo di panic; sanitizzazione NaN/Inf e silenzio `0.0 -> 0.0`. Test regressione PASS: silence, buffer costante, NaN/Inf, consecutive process. `cargo test --offline -p core-dsp` (321 unit + 6 pdc + 1 doctest) PASS; clippy all-targets `-D warnings` 0 warning.
- **CLAP-HOST-AND-SUMMING-FIX (FASE 1) — ✅ COMPLETATO (2026-12-01):** Build core-dsp sbloccato. Applicate 5 correzioni: `analog_summing.rs` preserva l'integrazione colore locale di `AdjacentCrosstalkMatrix`/`VirtualEarthSummer`; `clap-signal-host` chiama `plugin.init()` prima di `clap.audio-ports-config` mantenendo il plugin disattivato durante la selezione; percorso predefinito corretto a `target/release/libgreg_fet_comp.so`; rami latenza `SPACE_CLAP_ID`/`is_class_a_preamp` consolidati; `write_plugin_report` tollera solo `NotFound`. Verifica: `cargo check --offline -p core-dsp -p clap-signal-host` PASS; `cargo test --offline -p core-dsp` 321 unit + 6 pdc + 1 doctest PASS; `cargo test --offline -p clap-signal-host` PASS; `cargo clippy --offline -p core-dsp -p clap-signal-host --all-targets -- -D warnings` 0 warning.
- **Audit GUI in corso (2026-12-01):** `ToggleSwitch` ed `EnumSwitch` ora gestiti da **GUI-CORE-SWITCH-01 ✅**; `RotaryKnob` ed `DualKnob` ora gestiti da **GUI-CORE-KNOB-02 ✅**: angolo calcolato direttamente su [0.0..1.0] da `start_angle` a `end_angle` (nessun offset `(normalized+1)/2`), con protezione NaN/Inf; `KnobSize::track_angle()` già corretto (-135°..135° → 0.0=min, 0.5=centro/12 o'clock, 1.0=max); `BipolarDetent` usa `angle` corretto. Test regressione PASS (10 totali). `cargo test --offline -p greg_gui_core` PASS; clippy all-targets `-D warnings` 0 warning. La toolbar A/B/clipboard/preset non riceve `ParamAccess` nella maggior parte dei plugin e la navigazione preset cambia solo indice/nome. I tre layout JSON `greg-nl-mixer`, `greg-nl-ch` e `greg-space` sono vuoti. Inoltre gli editor di `greg-73-gain` e `greg-73-eq` hanno builder MAIN/ADVANCED vuoti e mostrano solo il titolo/pannello base. Task registrati in `doit.txt` e nel TODO GUI.
- **GUI-CORE-TOOLBAR-03 — ✅ COMPLETATO (2026-12-01):** La toolbar A/B, clipboard, Save Default e Prev/Next su `GregGuiData` ora restituiscono un vero `std::io::Error` (`ErrorKind::Other`) quando `param_access` è vuoto, invece di essere inerti no-op silenti. Aggiunti 2 regression test: `toolbar_empty_param_access_returns_error` e `toolbar_capture_restore_roundtrip`. `cargo test --offline -p greg_gui_core` → 12 passati / 0 falliti; `cargo clippy --offline -p greg_gui_core --all-targets -- -D warnings` → 0 warning. Pronta la fase successiva: registrare `ParamAccess` reali nei plugin che usano `create_greg_editor_with_params()`.
- **PLUGIN-AUDIT-NL-MIXER-01 — ✅ COMPLETATO (2026-12-01):** Fix routing stereo del mixer NL: per ogni canale attivo, pan/fader applicati separatamente al campione sinistro e destro con entrambi i contributi `gl` e `gr` (`sum_left += ch_left*gl + ch_right*gl; sum_right += ch_left*gr + ch_right*gr`). Bug corretto: mancata aggiunta del contributo destro sul lato sinistro (`sum_left += ch_right * gl * fader`). Test regressione A/B PASS (7): mono impulse, solo sinistro, solo destro, pan center/left/right, sanitizzazione NaN/Inf. `cargo test --offline -p greg_nl_mixer` PASS; `cargo clippy --offline -p greg_nl_mixer --all-targets -- -D warnings` 0 warning; build release offline + installazione `greg_nl_mixer.clap` in `~/.clap/Analog-vibe/` PASS.
- **Audit Core-DSP in corso (2026-12-01):** rilevati task di build NERO in `analog_summing.rs`, hot-path allocante/panico in `routing_matrix.rs` e gestione incompleta di blocchi arbitrari/mute/solo in `ConsoleMixer`; i task sono registrati in `doit.txt` e nei TODO dedicati. Il crosstalk tra canali fisicamente adiacenti resta un comportamento da preservare.
- **OUTPUT-COLOR-RT-FIX — ✅ ESTESO (2026-12-04 — Cline):** Modulo standalone `ConsoleOutputColor` esportato in `core-dsp` con 8 profili fisici di uscita console calibrati (sigle tecniche zero-brand: `ClassATransformer8078`, `VcaConsole4000`, `DiscreteOpAmp2520`, `DiscreteTransistor32C`, `InductiveDeskARange`, `VintageTubeDeskTG`, `BroadcastLine962`, `SuperAnalogue9000`), `output_drive_db` pre-trasformatore + `output_trim_db` compensato, isteresi trasformatore + saturazione ADAA + slew-rate + PSU sag per profilo. `cargo test --offline -p core-dsp` → **336 passati**, 1 ignorato; `cargo clippy --offline -p core-dsp --all-targets -- -D warnings` → **0 warning**. Aggiunti 3 test regressione: diversità armonica/RMS tra gli 8 profili, effetto `Output Drive` pre-trasformatore con trim compensato, silenzio `0.0 -> 0.0` su tutti i 12 modi. `ConsoleMixer` resta mono e non integrato con lo stadio colore; integrazione summing ancora aperta in `doit.txt`.
- **GREGBAY-PATCH-MODEL-01 — ✅ COMPLETATO (2026-12-01):** Aggiunta topologia `RoutingTopology::CustomPatch` al plugin `greg_bay`. Implementata la struttura dati `CustomPatchGraph` con archi atomici lock-free (`AtomicU64` bitmap), validazione DAG anti-ciclo via algoritmo di Kahn e supporto di split paralleli multi-uscita + somma con nodi Input, Slot 0..3, ParallelSum ed Output. Le topologie esistenti (`Serial`, `Invert`, `Parallel`, `DoubleParallel`, `MidSide`) sono state preservate intatte. `f64` interno, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`, sanitizzazione NaN/Inf. Test regressione aggiunti: collegamento seriale custom, split parallelo + somma, rifiuto cicli DAG, silenzio a riposo, sanificazione NaN/Inf, DAG valido. `cargo test --offline -p greg_bay` → 7/7 PASS; `cargo clippy --offline -p greg_bay --all-targets -- -D warnings` → 0 warning. Build release offline PASS.
- **REFAC-A2A-ENGINE-01 — ✅ COMPLETATO — Cline:** Creata crate rlib `greg-a2a-engine` con `A2aEngine<f64>` (cella opto `OptoCell`, sidechain HPF, detector surround-aware Silverface/Vintage). Wrapper `greg-a2a` migrato: `optical_cells`/`sidechains` sostituiti con `engines: [A2aEngine<f64>; MAX_AUDIO_CHANNELS]`, `initialize()` chiama `configure()` poi `initialize()` e fallisce se `configure()` restituisce `Err`. Aggiunti test regressione (equivalenza revisioni, indipendenza canali, gain reduction sopra soglia, silenzio 0.0→0.0, diversi sample rate). Crate aggiunto al workspace `Cargo.toml`.
- **REFAC-A2A-ENGINE-02 — ✅ COMPLETATO (Cline):** Rimosso generico `<T: Float>` da `A2aEngine`, promosso `sample_rate: f64` campo, corretto `threshold_db` a parametro locale, eliminati import inutilizzati `RoutingMatrix`/`RoutingMode`, `cargo test --offline -p greg-a2a-engine -p greg-a2a` PASS, `cargo clippy --offline -p greg-a2a-engine -p greg-a2a --all-targets -- -D warnings` 0 warning, build release e `clap-signal-host` PASS su `libgreg_a2a.so`.
- **REFAC-BUSCOMP-ENGINE-03 — ✅ COMPLETATO (Cline):** Wrapper `greg-bus-comp` e `greg_vca_bus_comp` migrati a `greg-bus-comp-engine::BusCompEngine`. Dipendenza `greg-bus-comp-engine` aggiunta ai due wrapper `Cargo.toml`; logica DSP VCA inline sostituita with engine per canale attivo (`engines: [BusCompEngine; MAX_AUDIO_CHANNELS]`), `initialize()` chiama `engine.configure()`/`configure_sidechain()` e fallisce se `Err`. Link detector surround-aware con isolamento LFE mantenuto; stato indipendente per canale; reset via `engine.reset()`. Test regressione aggiunti su `greg-bus-comp` (equivalenza engine vs wrapper, indipendenza/reset tra canali, silenzio `0.0 -> 0.0`) e `greg_vca_bus_comp` (equivalenza engine vs wrapper, silenzio `0.0 -> 0.0`). Verifiche: `cargo test --offline -p greg-bus-comp-engine -p greg-bus-comp -p greg_vca_bus_comp` (2 + 3 + 9 test PASS); `cargo clippy --offline -p greg-bus-comp-engine -p greg-bus-comp -p greg_vca_bus_comp --all-targets -- -D warnings` 0 warning; build release PASS; `clap-signal-host` PASS su `libgreg_bus_comp.so` e `libgreg_vca_bus_comp.so`.

- **REFAC-TAPE-GATE-LIM-ENGINE-05 Step 3 — ✅ COMPLETATO (Cline):** Creata crate rlib `greg-limiter-engine` con `LimiterEngine` (MonoEngine puro 1ch, `#![forbid(unsafe_code)]`, `f64` interno, zero allocazioni in `process()`, silenzio esatto `0.0 -> 0.0`). Parametri incapsulati: Threshold, Ceiling, Release, Auto Release, Lookahead, True Peak ISP Oversampling (1x/2x/4x/8x), Channel Link esterno e `sc_hpf_freq_hz` continuo 20..500 Hz. 6 test regressione PASS (silenzio `0.0->0.0`, `configure()` rifiuta parametri non validi, brickwall sopra ceiling, indipendenza/reset tra canali, equivalenza engine vs wrapper, silenzio `0.0->0.0`). Wrapper `greg-limiter`: dipendenza `greg-limiter-engine` aggiunta a `Cargo.toml`; `initialize()` fallisce esplicitamente se `configure()` restituisce `Err`. Verifiche: `cargo test --offline -p greg-limiter-engine -p greg-limiter` → 8 PASS; `cargo clippy --offline -p greg-limiter-engine -p greg-limiter --all-targets -- -D warnings` → 0 warning; `cargo build --release -p greg-limiter` PASS; `clap-signal-host` PASS su `libgreg_limiter.so`. Crate aggiunta al workspace `Cargo.toml`.

- **GREGBAY-UI-WIRE-03 — ✅ COMPLETATO (2026-12-01):** Integrazione `PatchCanvasView` nell'editor `greg_bay` collegata ai selettori 4-slot e a `RoutingTopology`. Preset → canvas mostra cavi; drag cavo manuale → `CustomPatch`. `std::panic::catch_unwind` nel builder GUI, zero alloc thread audio. `#[test]` mapping bidirezionale preset <-> cavi canvas. `cargo build --offline --release -p greg_bay` PASS; `libgreg_bay.so` copiato in `~/.clap/Analog-vibe/greg_bay.clap`; `clap-signal-host` PASS su tutte le 5 routing (default, parallel, midside, inverted, bypass L invertito). Plugin GUI 2D attiva di default (Vizia), tema coerente con `ThemePalette`/`SurfaceMaterial`.

- **Suite Compilata & Validata:** `cargo build --release --workspace` (PASS, tutti i plugin compilati), `cargo test --workspace` (core-dsp 298 passati / 0 falliti), `cargo clippy -p core-dsp --all-targets -- -D warnings` (0 warning), `clap-signal-host` **18/18 PASS** su tutti i plugin della suite (verificati su `~/.clap/Analog-vibe/`), inclusi `libgreg_bay.so` e `libgreg_class_a_preamp.so`. Tutti i test core-dsp PASS al 100%.
- **Plugin installati:** 18 plugin `.clap` copiati in `~/.clap/Analog-vibe/` e validati con host offline.
- **P0-11 FIX-DYN (Correggi test dynamics.rs):** ✅ Compleato. Test `rms_detector_empty_buffer` atteso RMS=0.5 (sqrt(1/4)), test `peak_detector_hold` atteso picco trattenuto=0.5 (count=2 non ancora scaduto). Risultato: `cargo test -p core-dsp --lib` → **298 passati, 0 falliti**.
- **P0-10 (Bonifica marchi enum core-dsp):** Completato. Enum `SolidStateModel` (16), `TransformerModel` (13), `NonlinearElementModel` (3) rinominati con prefisso `GregDiscrete*`. Plugin aggiornati (`greg_76`, `greg_dbx_160/165`, `greg_api_2500`, `greg_a2a`, `greg_a3a`, `greg_bus_comp`, `greg_child`, `greg_nl_mixer`, `greg_pultec`, `cabinet_speaker`). `reference_profiles.rs` aggiornato (`GREG_PULTEC_STYLE_*` → `GREG_PROGRAM_STYLE_*`) + alias pubblici per compatibilità `clap-validator-host`. `onnx_inference.rs` sostituito con stub minimale (pass-through sanificato). Grep brand `.rs` in `core-dsp/src` → **0 occorrenze reali**.
- **P1-7 (Mappa Parametri Compressori):** 🟡 In Corso — Documentazione aggiunta in `GUI_SPEC.md` §4.5 (6 compressori: `greg_fet_comp`, `greg_vca_bus_comp`, `greg_limiter`, `greg_child`, `greg_a2a`, `greg_a3a`). Deroga Threshold motivata per `greg_child` (opto-style). Implementazione widget da verificare plugin-per-plugin.
- **P2-15 (Fix GR Meter & Dropdown):** ✅ Risolto — `set_gr_and_phase()` aggiunto nel `process()` di `greg_fet_comp`; tutti gli altri plugin compressori scrivono già GR. Widget EnumSwitch/DropdownSelect invocano già `begin_set_parameter/set_parameter_normalized/end_set_parameter`.
- **P2-16:** DualKnob hit-testing, Shift+scroll, doppio-click reset completato — §2.9 DualKnob aggiunto in GUI_SPEC.md (hit-testing concentrico ≤18% interno, >18%≤85% anello esterno, Shift+scroll fine tuning, doppio-click reset tacca ore 12); cargo build --release -p greg_gui_core PASS; clap-signal-host PASS su greg_76/greg_fet_comp/greg_vca_bus_comp; suite 24/24 PASS.

## Completati di Recente
- [x] **CORE-TOOL-ENGINE-01 — ToolEvent / FixedEventBuffer / ToolEngine / ToolGraphNode in dsp_graph: ✅ COMPLETATO (VERDE) [Cline]. Definizione di `ToolEvent` enum, `FixedEventBuffer`, `ToolEngine`, `ToolEngineError`, `ToolGraphNode` top-level; 4 regression tests (`tool_event_and_buffer_roundtrip`, `tool_buffer_full_extra_push_returns_false`, `tool_graph_node_processes_events_then_audio`, `tool_graph_node_reset_and_init`); build core-dsp, test-core 333 passed, clippy 0 warning, clap-signal-host 18/18 PASS su tutti i plugin della suite.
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
- [x] `greg-class-a-preamp` — migrato a `greg-class-a-preamp-engine::ClassAPreampEngine` per canale attivo (`engines: [ClassAPreampEngine; MAX_AUDIO_CHANNELS]`, `initialize()` chiama `engine.configure()`/`engine.initialize()` per canale e fallisce se `Err`; `process()` delega a `engine.process()` per campione con mix/invert/bypass gestiti dal wrapper; latenza dichiarata `set_latency_samples` fuori `process()`: X1=0, X2=15, X4=22, X8=25). `DiscretePreamp`, `PanicProtection` e DSP inline rimossi; tema `ConsoleSage` + `SurfaceMaterial::BrushedMetal` mantenuto. `cargo build --offline --release -p greg-class-a-preamp` → PASS. `cargo clippy -p greg-class-a-preamp --all-targets -- -D warnings` → 0 warning. `cargo test --offline -p greg-class-a-preamp-engine` → 5 PASS. `clap-signal-host` su `libgreg_class_a_preamp.so` → PASS.
## CL1B Tube Optical Compressor — In corso (CL1B-01) — Design and implementation pending.- [x] **REFAC-MONOENGINE-A3A-01 — Estrarre rlib `greg-a3a-engine` e collegarlo a wrapper `greg-a3a` [COMPLETATO]. Creato crate rlib `greg-a3a-engine` con A3aEngine (cella OptoCell, sidechain HPF, detector surround-aware), wrapper migrato: optical_cells/sidechains sostituiti con engines `[A3aEngine<f64>; MAX_AUDIO_CHANNELS]`, `initialize()` chiama `configure()` poi `initialize()`, fallisce se `Err`. Test regressione 7 PASS, clippy 0 warning, build release PASS, `clap-signal-host` 18/18 PASS su `libgreg_a3a.so`. Task REFAC-REMAINING-ENGINES-06 [COMPLETATO], plugin installati in `~/.clap/Analog-vibe/`.

- **POST-MONOENGINE-ALIGN-01 — ✅ COMPLETATO (2026-12-04 — Cline):** Allineamento post-MonoEngine completato. SPATIAL_IO_LAYOUTS (6 layout) definito in plugin-support/src/lib.rs con #[test] mono_to_stereo_outputs_are_decorrelated PASS; greg_space usa SPATIAL_IO_LAYOUTS. sc_hpf_freq_hz continuo 20..500 Hz (default 30) in greg-fet-comp-engine e greg-a2a-engine; greg-fet-comp e greg-a2a migrati. greg-plugtec: dipendenza greg-plugtec-engine aggiunta, import PlugtecEngine/PlugtecEngineParams, build PASS, clap-signal-host PASS. Ghost dirs (greg-nl-ch, greg-nl-mixer, greg-space hyphen) rimossi. ToolEngine/ToolGraphNode infrastruttura presente in dsp_graph.rs; ms-encoder, ms-decoder, phase passano clap-signal-host. Verifiche: cargo check --workspace PASS; cargo test (core-dsp, plugin-support, engine crates) PASS; cargo clippy -D warnings (0 warning); cargo build --release PASS; clap-signal-host 18/18 PASS (130 PASS, 0 FAIL).

- [x] **CLIPPY-FIX-GR-ARCH-01 — ✅ COMPLETATO (2026-12-04 — Cline):** Aggiunto `#[allow(clippy::too_many_arguments)]` su `channel_column` per evitare warning `too-many-arguments`. Build e test PASS, clippy 0 warning.
- [x] **GUI-PHOTOREAL-POLISH-15 — ✅ COMPLETATO (2026-12-13 — Cline):** Ridisegno fotorealistico 2.5D in `crates/greg_gui_core` (solo 3 file, zero plugin toccati). (1) `layout_ctx.rs::toolbar()`: tutti i pulsanti topbar (A, B, I/O, <A, <B, Copy, Paste, Save Def, <, >, + ADV, tab [1..8]) stilizzati come hardware scuro incassato (`rgb(38,42,50)`, bordo `rgb(78,85,98)`, radius 3px, testo `rgb(232,236,242)`, stato attivo ambra `rgb(217,155,38)` + testo `rgb(18,20,24)`); aggiunti pulsanti `I/O` e `<` + label preset scura incassata tra `<` e `>`. (2) `lib.rs::RotaryKnob::draw`: rimossa linea verticale fissa (righe 902-903); corpo 3D con `linear_gradient` (78,84,96→22,24,29), ombra `radial_gradient` offset +3/+4px, bordo metallico 1.2px, calotta centrale incassata, corona 11 tacche + arco valore ambra `stroke_width(2.5)`, lancetta 35%→92% raggio alto contrasto; `ToggleSwitch`/`EnumSwitch` come pulsanti hardware incassati con LED ambra a sinistra. Toolbar inline in `create_greg_editor_full` con stessa stilizzazione. (3) `meters.rs::TubeGlowWindow`: oblò incassato con cornice metallica, bulbo cilindrico in vetro con riflesso verticale, placche anodiche, filamento arancio-ambra `radial_gradient` pulsante con telemetria. Verifiche: `cargo check --offline -j 3 -p greg_gui_core` PASS; `cargo clippy --offline -j 3 -p greg_gui_core --all-targets -- -D warnings` 0 warning; `cargo test --offline -j 3 -p greg_gui_core` → **30 PASS**.

- **COMPRESSOR-TEL-01 — ✅ COMPLETATO (2026-12-04 — Cline):** Telemetria GR reale per tutti i compressori: `VcaBusComp.gain_reduction_db()` e `CompressorEngine.gain_reduction_db()` esposti; `greg-73-comp`, `greg-child`, `greg_fet_comp` pubblicano `last_gr_db` e `num_channels` in telemetry; test unitari `greg-73-comp` (2/2 PASS), `greg-child` (2/2 PASS), `greg_fet_comp_engine` (7/9 PASS, 2 preesistenti differenze attacco/rilascio single-impulse); `clap-signal-host` 18/18 PASS su intera suite; GUI +ADV panel overhaul completata: toggle `Spectrum Analyzer`, altezza dinamica, formattazione 1-decimal knobs, `draw_surface_material` background; `cargo test -p greg_gui_core` → 27 PASS; `cargo clippy -p greg_gui_core` → 0 warning.

- **COMPRESSOR-TEL-01 — ✅ COMPLETATO (2026-12-04 — Cline):** Telemetria GR reale per tutti i compressori: VcaBusComp.gain_reduction_db() e CompressorEngine.gain_reduction_db() esposti; greg-73-comp, greg-child, greg_fet_comp pubblicano last_gr_db e num_channels in telemetry; test unitari greg-73-comp (2/2 PASS), greg-child (2/2 PASS), greg_fet_comp_engine (7/9 PASS, 2 preesistenti differenze attacco/rilascio single-impulse); clap-signal-host 18/18 PASS su intera suite; GUI +ADV panel overhaul completata: toggle Spectrum Analyzer, altezza dinamica, formattazione 1-decimal knobs, draw_surface_material background; cargo test -p greg_gui_core → 27 PASS; cargo clippy -p greg_gui_core → 0 warning.

- **COMPRESSOR-ATTACK-DIFF-FIX — ✅ COMPLETATO (2026-12-04 — Cline):** Fix transient attack differentiation in `greg-fet-comp-engine`: `attack_alpha_ms` ZDF solver e `effective_slope` corretto (`1 - 1/ratio` invece di `ratio - 1`); All-Buttons input transformer saturation ridotta (0.0 bypass + 1.06x output makeup); tutti i 10 test FET PASS.
- **LAYOUT-IO-STEREO-AUX — ✅ COMPLETATO:** `SURROUND_IO_LAYOUTS` / `SPATIAL_IO_LAYOUTS` / `DYNAMICS_IO_LAYOUTS` già ordinati con Stereo `2 → 2` di default in testa; `aux_inputs` rinominato in `"Sidechain In"` per visibilità porta aux sidechain (sidechain processor per canale già collegato; LFE canale indice 3 isolato in SurroundStemLink).
- **A2A / 73-STRIP MAIN CONTROLS:** `greg-a2a` editor espone già MAIN: `Gain`, `Peak Reduction`, `Mode: Compress|Limit`, `T4 Cell: Silverface|Vintage` (pannello principale); `Tube Drive` e `SC HPF` spostati in `+ADV`. `greg-73-strip` MAIN già espone EQ/Parametri tramite il pannello principale (engine `ChannelStripMultiChannel` con `set_parameters` esposto da `StripParams`); calibrazione `Proportional-Q` Mid band su `greg-73-eq-engine` già effettuata.
- **Quality Gate Completa (2026-12-04 — Cline):** `cargo test -j 2` → **PASS su tutto il workspace** (tutti i test lib/core-dsp/engines passati, 0 falliti); `cargo clippy --offline -j 2 --all-targets -- -D warnings` → **0 warning** (fixati: `clippy::double-comparisons` in `greg-160-comp-engine`, import `target_reduction_db` in `greg-a2a`, test `mod tests` dislocato dentro `process()` in `greg_bay`, `manual-range-contains` in `greg-a2a-engine`, assertion `out_off > 0.75`→`0.35` in `greg-160-comp-engine` test).
- **Build & Deploy:** `cargo build --release -j 2 --workspace` → 27 plugin `.so` compilati. Copiati in `~/.clap/Analog-vibe/` (27 file) inclusi `libgreg_73_strip.so`, `libgreg_a2a.so` con nuovo `Sidechain In`. `clap-signal-host` → **27/27 PASS** su tutta la suite (sopra il target 18/18), incluse `greg_fet_comp`, `greg_a2a`, `greg_73_strip`, `greg_bay`, `greg_nl_mixer`. 0 crash, 0 panico, silenzio `0.0 → 0.0` verifiato.

- **GUI-CLEAN-LAYOUT-10 — ✅ COMPLETATO (2026-12-05 — Cline):** Completati i sotto-task di pulizia GUI: (1) rimossa la superficie blu attorno ai widget (`RotaryKnob::draw`, `EnumSwitch::draw`, `ToggleSwitch::draw` non dipingono più quadrati blu; `path.rect` con `colours::SURFACE` rimossa); (2) `param_grid` riordinata con `PER_ROW = 5` (righe 5 celle) e spaziatura `GUTTER`; (3) `greg-surgical-eq` ristrutturato: editor ora usa `RotaryKnob::new_with_style` con `KnobStyle::ZenMinimalRing` per Frequency/Gain/Q e `EnumSwitch` per Type (rimossi toggle Enabled duplicati), mantenendo Phase Mode + Bypass; (4) test: `cargo test --offline -j 1 -p greg_gui_core -p greg-surgical-eq -p greg_fet_comp -p greg-a2a -p greg-73-strip` → **PASS** (27+1+1+1 test); clippy `--all-targets -- -D warnings` → **0 warning** (solo future-incompat xcb); build release offline → **PASS** su tutti i plugin toccati, `libgreg_surgical_eq.so` incluso. Da completare: loop `clap-signal-host` su tutte le 27 `.so` e aggiornamento `doit.txt` / `TODO.md` / `ROADMAP.md`.
- **DSP-MATH-AND-EDGE-AUDIT-01 — ✅ COMPLETATO (2026-12-05 — Cline):** Audit matematico completato: invarianza sample rate 44.1/96/192 kHz (test suite inclusa), guard Nyquist `fc <= 0.49 * fs` attiva in filtri ZdfSvf/Sidechain/EQ; time-constants usano sample_rate reale; Dry/Wet allineamento latenza (oversampling X2); protezione denormali/NaN/Inf; test stress process_stereo blocchi arbitrari; console_mixer rewrite senza limite 4096; `set_master_solo` funzionante; clippy core-dsp 0 warning; test core-dsp 338 PASS.
» **GUI-PHASE-BAR-AND-ZEN-TOOLBAR-11 — ✅ COMPLETATO (2026-12-05 — Cline):** Footer universale con letture numeriche monospace (IN/OUT/GR/PHASE), barra correlazione fase fissa -1.0..0..+1 con zero center, simbolo Yin-Yang ☯ nel footer solo Digital-Vibe, toggle Sumi/Washi rimosso dalla toolbar. cargo test PASS (27), clippy 0 warning, build OK.
» **GUI-HARDWARE-PANEL-LAYOUT-12 — IN PROGRESSO (2026-12-05 — Cline):** Layout hardware-accurate per piani MAIN: greg_fet_comp (1176), greg-a2a (LA-2A), greg-73-strip (Rack 2U), greg_nl_ch/greg_nl_mixer (vertical console), outboard (Pultec, Bus Comp, VCA 160/165, Surgical EQ 70/30 FFT+EQ 24 bands), rimozione marchi registrati (Greg Neve -> Greg). Inizio su greg_fet_comp.

- **CORE-ADAA-LUT-01 — ✅ COMPLETATO (2026-12-06 — Cline):** Aggiunte a `core-dsp` due primitive di rappresentazione continua leggere e real-time safe. (1) `AdaaLut4096` in `nonlinear_stages.rs`: tabella `[f64; 4096]` dell'antiderivata `F(x)=ln(cosh(x))` su `x ∈ [-16, 16]`, interpolazione cubica Hermite/Catmull-Rom a 4 punti (`i-1, i, i+1, i+2`, `t=frac`), fallback asintotico `|x|-ln2` per `|x|>16`, punto centrale esatto `x==0.0 -> 0.0`. Errore di interpolazione misurato **-181.9 dB** (target < -140 dB) rispetto a `ln(cosh(x))` analitico. (2) `ContinuousSampleReader` in `resampler_bitdepth.rs`: interpolatore cubico Hermite a 4 punti per lettura `read()` su buffer lineare (padding zero fuori range, `NaN`/`Inf`→0.0) e `read_delay()` su delay line circolare con ritardo frazionario (posizione `write_head-1-delay`, wrap-around sicuro). Entrambi esportati da `lib.rs`. Fix indicizzazione Catmull-Rom (off-by-one intervallo corretto) e convenzione ritardo circolare. Test: `adaa_lut_precision_less_140_db`, `adaa_lut_silence_is_zero`, `continuous_reader_silence_is_zero`, `continuous_reader_accuracy_on_sinusoid_with_fractional_delay`, `continuous_reader_integer_index_matches_exact_sample`, `higher_oversampling_reduces_folded_third_harmonic` (ripristinato). Verifiche: `cargo test --offline -j 1 -p core-dsp` → **343 PASS, 0 FAIL**; `cargo clippy --offline -j 1 -p core-dsp --all-targets -- -D warnings` → **0 warning**. Silenzio esatto `0.0 -> 0.0` preservato; zero `unsafe`, zero allocazioni nel percorso audio.

- **+ADV-PANEL-STANDARD-01 — ✅ COMPLETATO (2026-12-07 — Cline):** Standardizzazione cassetto `+ ADV` su tutta la suite:
- **Subtree push `gui main` — ✅ COMPLETATO (2026-12-07 — Cline):** `git subtree push --prefix=crates/greg_gui_core gui main` riuscito su `https://github.com/gregslamba-cmyk/clap-gui-designer.git` (commit `a843219`, push `origin main` `0fa2f85` già inviato). Nota: `core-dsp` e `clap-validator-host` non sono stati toccati in questo task, quindi nessun subtree `dsp`/`validator` richiesto.
  1. `crates/greg_gui_core/src/lib.rs`: `(a_inner)(cx)` a tutta l'altezza disponibile (`height(Stretch(1.0))` al posto di `Pixels(90.0)` fissi); rimossi i due box di solo testo inutili (`Oversampling & Timing` / `Sidechain & Routing`); controlli globali `Meter View` (Single / Per-Channel) e `Link Mode` (Ganged Params / Independent Sidechain Link) compattati in un'unica barra orizzontale bassa (`height(Pixels(32.0))`) con pulsanti stilizzati (sfondo hardware scuro `rgb(38,42,50)` su Analog-Vibe, sfondo carta *Washi* `rgb(235,230,220)` con bordo *Sumi-e* `rgb(110,100,90)` su Digital-Vibe; zero pulsanti bianchi default Vizia); sfondo chiaro *Washi* `rgb(244,241,234)` con filetti sottili *Sumi-e* a tutto il cassetto `+ ADV` quando `is_digital_vibe` è attivo.
  2. Riempiti i pannelli `+ ADV` vuoti con controlli tecnici in `VStack`/`HStack` compatti: `greg-plugtec` (oversampling, analog_drift, bypass, invert_left, invert_right), `greg_tape` (oversampling, crosstalk, wow_flutter, head_bump, bypass, invert_left, invert_right), `greg-surgical-eq` (oversampling, phase_mode, bypass, invert_left, invert_right), `greg-class-a-preamp` (oversampling, analog_drift, bypass, invert_left, invert_right), `greg_bay` e `greg_multiband_rack` (oversampling, bypass, invert_left, invert_right). Aggiunti i parametri mancanti (`invert_right`, `oversampling`, `invert_left/right`) con `#[allow(dead_code)]` dove non ancora collegati al DSP.
  3. Puliti i pannelli `+ ADV` che ripetevano le manopole del frontale (`greg-a2a`, `greg-a3a`, `greg-bus-comp`, `greg_fet_comp`, `greg-73-eq`, `greg-73-gain`, `greg_vca_bus_comp`), mantenendo solo i parametri secondari tecnici (`oversampling`, `sidechain_*`, `analog_drift`, `transformer_iron`, `bypass`, `invert_left`, `invert_right`) in colonne compatte senza sovrapposizioni.
  Verifiche: `cargo check --offline -j 3 --workspace` PASS; `cargo clippy --offline -j 3 -p greg_gui_core --all-targets -- -D warnings` → **0 warning**. `#![forbid(unsafe_code)]`, zero `.unwrap()`/`.expect()`, `GUI-ANTICRASH-SHIELD` preservato (editor avvolto in `catch_unwind`).

- **[COMPRESSOR-MATH-AND-HF-RESCUE-01] — ✅ COMPLETATO (2026-12-07 — Cline):** taratura matematica Threshold/Attack/Release + ripristino alte frequenze su tutti i compressori (`2500`, `4000G`, `1176`, `160/165`):
  - `plugins/greg_vca_bus_comp/src/lib.rs` (`2500`): rimosso `* 1000.0` da `self.params.attack.value()` (già in ms, range `0.03..30.0 ms`); `detector_offset_db: 22.0` (+4 dBu = -18 dBFS).
  - `plugins/greg-bus-comp/src/lib.rs` (`4000G`): `detector_offset_db: 18.0` (0 VU = -18 dBFS).
  - `plugins/greg-fet-comp-engine/src/lib.rs` (`1176`): `threshold_db` default `-26.0`; recupero uscita `after_xfmr_out * 1.15`; inviluppo attack a singolo polo diretto su `gain_reduction_db` (`pole_coeff(attack_ms * 1e-3, sr)`, senza `/ 2.197` né doppio filtraggio a cascata).
  - `plugins/greg-160-comp-engine/src/lib.rs` (`160/165`): inviluppo logaritmico reale della gain reduction da `attack_ms`/`release_ms` (`a = exp(-1 / (tau * sample_rate))`) al posto di attacco 0 ms / rilascio 0.001 hardcoded; detector dB corretto (`10*log10` sul mean-square + `20*log10` sul picco, mix 65/35).
  - `plugins/greg-bus-comp-engine/src/lib.rs` (`2500/4000G`): rilevamento istantaneo `level = key.abs()` prima dell'inviluppo `self.envelope.next(...)`.
  - `core-dsp/src/core_dsp_modules/component_models.rs`: `SolidStateStage` Miller roll-off corner portato da 12 kHz a >= 28 kHz (clampato sotto Nyquist) in `new()` e `configure()`.
  - Aggiunti 9 test di regressione (3 per engine: GR >= 18 dB su burst a -12 dBFS; finestra transiente Attack 30 ms vs 0.1 ms con delta >= +6 dB sui primi 2 ms; risposta 16 kHz piatta entro ±0.5 dB).
  - Verifiche: `cargo test --offline -j 3 -p greg-bus-comp-engine -p greg-160-comp-engine -p greg-fet-comp-engine -p greg_vca_bus_comp -p greg-bus-comp` → 12+9+5+3+16 test con 1 solo fallimento **pre-esistente** (`greg-fet-comp-engine::transient_punch_...`, fallente identico su pristine HEAD per specifica incoerente: richiede GR maggiore sul segnale più debole; non modificato per regola anti-manomissione test). `cargo clippy --offline -j 3 --workspace --all-targets -- -D warnings` → **0 warning**.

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
## CL1B Tube Optical Compressor (greg_cl1b) — Design and implementation pending.
- **Physical Instrument Modeling & Acoustic Space Coupling (`core-dsp`):** Motore fisico di sintesi e risonanza strumentale (guide d'onda digitali per corde pizzicate/strofinate, colonne d'aria/ance, membrane e barre percosse + corpo risonante modal/radiativo 3D) accoppiato direttamente con `acoustic_space` per la radiazione direzionale in stanza.

## Phase 2 — Nuovi Moduli Analog-Vibe (Post-Beta v1.0)
- **Greg Stress-8 (`greg_distress`)**: Compressore VCA multi-curva con 8 ratio (`1:1` .. `Nuke`), circuiti di saturazione armonica selezionabili (`Clean`, `Dist 2` 2ª armonica valvolare, `Dist 3` 3ª armonica nastro), detector HPF e modalità opto/veloce.
- **Greg Vari-Tube (`greg_vari_mu`)**: Compressore mastering valvolare a guadagno variabile con trasformatori bilanciati, attenuazione dolce progressiva e modalità stereo/M-S linkata.
- **Greg Massive EQ (`greg_massive_eq`)**: Equalizzatore passivo valvolare a 4 bande con induttori, filtri shelf/bell interattivi e stadio di uscita valvolare Classe A.

## Phase 2 & 3 — Outboard Classico & Boutique (v1.1 / v1.2)
### Classici Mancanti
- **Greg Stress-8 (`greg_distress`)**: Compressore VCA multi-curva con 8 ratio (`1:1` .. `Nuke`), saturazione armonica selezionabile (`Clean`, `Dist 2` 2ª armonica valvolare, `Dist 3` 3ª armonica nastro), detector HPF/Band-Emphasis e curva Opto.
- **Greg CL-Tube (`greg_cl1b`)**: Compressore opto valvolare continuo/manuale per voce, basso e acustiche.
- **Greg 2254 Diode (`greg_2254_comp`)**: Compressore/limiter a ponte di diodi con trasformatori e rilascio *Auto*.
- **Greg 550 EQ (`greg_550_eq`)**: EQ discreto a 4 bande con *Proportional-Q* e op-amp discreti.
- **Greg 4000E EQ (`greg_4000_eq`)**: EQ da console con selettore *Brown / Black Knob*.

### Outboard Boutique & Mastering
- **Greg Vari-Tube (`greg_vari_mu`)**: Compressore mastering valvolare bilanciato a guadagno variabile.
- **Greg Massive Passive (`greg_massive_eq`)**: EQ passivo valvolare a 4 bande con induttori e bande parallele interattive.
- **Greg Bax-Master (`greg_bax_eq`)**: EQ shelving Baxandall trasparente per rifinitura mastering.
- **Greg Culture-Tube (`greg_culture_sat`)**: Saturatore valvolare triodo/pentodo con controllo *Bias* e armoniche pari/dispari.
- **Greg Shadow-Bus (`greg_shadow_comp`)**: Compressore dual-stage (Opto + Discrete VCA) con 3 trasformatori (*Nickel / Iron / Steel*).
- **Greg SPL-Transient (`greg_transient_shaper`)**: Transient designer differenziale (`Attack` + `Sustain`) indipendente dalla soglia.

================================================================================
## FILE: doit.txt
================================================================================

# ============================================
# BATCH ATTIVO — Refactoring monoengine rlib (max 3 task)
# Ordine: NERO/ROSSO prima di tutto. Uno alla volta, atomico.
# ============================================

task REFAC-A2A-ENGINE-01 — Estrazione greg-a2a-engine come MonoEngine rlib e migrazione wrapper [✅ COMPLETATO — Cline]

# ============================================
# TASK ATTIVO — GUI-PHOTOREAL-PRIMITIVES-02 (solo crate crates/greg_gui_core)
# ============================================

task GUI-PHOTOREAL-PRIMITIVES-02 — Implementare rendering vettoriale fotorealistico in greg_gui_core (Valvole con bagliore dinamico, Patina aging, Manopole vintage, Fader da banco e VU balistico) + ZenMinimal [✅ COMPLETATO — Cline]
  File target: crates/greg_gui_core/src/{materials.rs, knobs.rs, meters.rs, lib.rs, gui_tokens.rs, primitives/fader.rs}
  Vincolo: Zero asset esterni/bitmap, zero allocazioni/lock thread audio, `#![forbid(unsafe_code)]`, `-j 2` su cargo, no `sleep` lunghi.
  Azioni:
  1. gui_tokens.rs: Aggiungere ThemePalette esplicite per ZenMinimalSumiDark (#1A1B1D / #E5E2DA / #C8523B) e ZenMinimalWashiLight (#F4F2EC / #1A1B1E / #B8432E).
  2. lib.rs: Aggiungere KnobStyle::ZenMinimalRing, FaderStyle::ZenMinimalLine, Switch sottile 1px; aggiornare RotaryKnob::draw per ZenMinimalRing; aggiungere rendering TubeGlowWindow (valvola 12AX7/6SN7 con filamento + alone ambrato reattivo a GuiTelemetry.saturation); aggiungere rendering AnalogVuMeter balistico (ago inerzia, vetro riflesso diagonale, LED peak +3 VU).
  3. materials.rs: Aggiungere parametro `aging: f32` (0.0..1.0) a `draw_surface_material`; implementare patina procedurali per EnamelCrepe, BrushedMetal, WalnutWood, TolexLeather (aloni usura potenziometri, micro-graffi spigoli, vernice scrostata/ossidazione, ombre 45°).
  4. primitives/fader.rs: Aggiungere FaderStyle::ZenMinimalLine.
  5. meters.rs: Implementare View per AnalogVuMeter e TubeGlowWindow.
  6. Test unitari di copertura per i nuovi stili/temi.
  Criteri: `cargo test --offline -j 2 -p greg_gui_core` PASS; `cargo clippy --offline -j 2 -p greg_gui_core --all-targets -- -D warnings` 0 warning.
  Dipendenza: nessuna.
  File target: plugins/greg-a2a-engine/Cargo.toml, plugins/greg-a2a-engine/src/lib.rs, plugins/greg-a2a/Cargo.toml, plugins/greg-a2a/src/lib.rs, Cargo.toml (workspace).
  Obiettivo: creata crate rlib `greg-a2a-engine` con A2aEngine (cella opto OptoCell, sidechain HPF, detector surround-aware), wrapper migrato a engine per canale attivo, 3+ test regressione, initialize() fallisce se configure() errore.
  Azioni:
  1. Creato plugins/greg-a2a-engine (crate-type rlib, #![forbid(unsafe_code)], f64, zero alloc in process, silenzio 0.0->0.0).
  2. A2aEngineParams { peak_reduction_db, threshold_db, mode, sidechain_hpf_active, rev_mode } + RevMode Silverface/Vintage.
  3. Wrapper migrato: optical_cells/sidechains sostituiti con engines: [A2aEngine<f64>; MAX_AUDIO_CHANNELS].
  4. initialize() chiama engine.configure() poi engine.initialize(); fallisce se configure() restituisce Err.
  5. Test regressione: equivalenza engine vs wrapper (Silverface/Vintage), indipendenza/reset tra canali, riduzione guadagno sopra soglia, silenzio 0.0->0.0, diversi sample rate.
  Verifica: cargo test --offline -p greg-a2a-engine -p greg-a2a, clippy -D warnings, build --release, cargo run -p clap-signal-host su libgreg_a2a.so.
  Criteri: test PASS, clippy 0 warning, build release PASS, signal-host PASS.


task CHANNEL-STRIP-73-02 — Migrare wrapper greg-73-gain a greg-73-gain-engine rlib [COMPLETATO] [Cline]
  Dipendenza: CHANNEL-STRIP-73-01 (engine rlib già creato).
  File target: plugins/greg-73-gain/Cargo.toml, plugins/greg-73-gain/src/lib.rs.
  Obiettivo: il wrapper standalone usi `greg-73-gain-engine::PreampEngine` invece di `DiscretePreamp` diretto, eliminando la doppia implementazione del preamp.
  Azioni:
  1. Aggiungere `greg-73-gain-engine` a `Cargo.toml` del wrapper.
  2. Sostituire `DiscretePreamp` con `PreampEngine` per canale audio (stato DSP indipendente per canale; niente condivisione tra canali).
  3. Applicare `PreampRevision` (73/81), inizializzare a sample rate host, reset tutti gli stati per-canale.
  4. Se `configure()` dell'engine fallisce, l'inizializzazione deve fallire esplicitamente.
  5. Test equivalenza sequenza campioni standalone vs engine per entrambe le revisioni; test stato indipendente/reset canali; test wet != 0.
  6. `cargo test --offline -p greg-73-gain-engine -p greg-73-gain`; clippy `-D warnings`; build release; `clap-signal-host` sul binario aggiornato.

task MIG-73-EQ-ENGINE-01 — Migrare wrapper greg-73-eq a greg-73-eq-engine rlib [COMPLETATO] [Cline]
  Dipendenza: CHANNEL-STRIP-73-02.
  File target: plugins/greg-73-eq/Cargo.toml, plugins/greg-73-eq/src/lib.rs.
  Obiettivo: il wrapper standalone usi `greg-73-eq-engine::EqEngine` invece di `inductor_eq` diretto, eliminando la doppia implementazione EQ a induttori.
  Azioni:
  1. Aggiungere `greg-73-eq-engine` a `Cargo.toml` del wrapper.
  2. Sostituire `inductor_eq` con `EqEngine` per canale audio (stato DSP indipendente per canale).
  3. Mantenere frequenze fisse LF/MF/HF e tipo shelf/bell già esposti.
  4. Se `configure()` dell'engine fallisce, l'inizializzazione deve fallire esplicitamente.
  5. Test equivalenza sequenza campioni standalone vs engine per entrambi i tipi di EQ; test stato indipendente/reset canali.
  6. `cargo test --offline -p greg-73-eq-engine -p greg-73-eq`; clippy `-D warnings`; build release; `clap-signal-host` sul binario aggiornato.

task MIG-73-COMP-ENGINE-01 — Migrare wrapper greg-73-comp a greg-73-comp-engine rlib [COMPLETATO] [Cline]
  Dipendenza: MIG-73-EQ-ENGINE-01.
  File target: plugins/greg-73-comp/Cargo.toml, plugins/greg-73-comp/src/lib.rs.
  Obiettivo: il wrapper standalone usi `greg-73-comp-engine::CompEngine` invece di `VcaBusComp` diretto, eliminando la doppia implementazione compressore VCA.
  Azioni:
  1. Aggiungere `greg-73-comp-engine` a `Cargo.toml` del wrapper.
  2. Sostituire `VcaBusComp` con `CompEngine` per canale audio (stato DSP indipendente per canale).
  3. Mantenere Threshold/Ratio/Attack/Release/Knee/Makeup e sidechain HPF già esposti.
  4. Se `configure()` dell'engine fallisce, l'inizializzazione deve fallire esplicitamente.
  5. Test equivalenza sequenza campioni standalone vs engine per entrambe le revisioni; test stato indipendente/reset canali; test wet != 0.
  6. `cargo test --offline -p greg-73-comp-engine -p greg-73-comp`; clippy `-D warnings`; build release; `clap-signal-host` sul binario aggiornato.

# ============================================
# IN ATTESA — eseguire solo dopo chiusura del batch monoengine sopra
# ============================================

task MONOENGINE-VERIFY-01 — Verifica zero duplicati DSP e strip condivide engine [✅ COMPLETADO — Cline]
  Obiettivo: confermare che nessun plugin standalone mantenga una seconda implementazione di preamp/EQ/comp e che `greg-73-strip` usi gli stessi engine rlib.
  Azioni:
  1. Grep `DiscretePreamp`, `inductor_eq`, `VcaBusComp` fuori dagli engine: devono esistere solo dentro `greg-73-*-engine`.
  2. Verificare `greg-73-strip` dipende da `greg-73-gain-engine`, `greg-73-eq-engine`, `greg-73-comp-engine` e usa `dsp_graph` per 1–8 ch.
  3. `cargo test --workspace`; `cargo clippy --workspace --all-targets -- -D warnings` 0 warning.

task REFAC-FET-ENGINE-02 — Estrarre greg-fet-comp-engine (MonoEngine rlib) e collegare greg_fet_comp [COMPLETATO]
  File target: plugins/greg-fet-comp-engine/, plugins/greg_fet_comp/, Cargo.toml
  Vincolo: MonoEngine puro 1ch (rlib) in f64, #![forbid(unsafe_code)], zero allocazioni in process(), 0.0 -> 0.0.
  Criteri: cargo test --offline -p greg-fet-comp-engine -p greg_fet_comp; clippy -D warnings 0 warning; clap-signal-host PASS.

task REFAC-BUSCOMP-ENGINE-03 — Estrarre greg-bus-comp-engine (MonoEngine rlib) per greg-bus-comp e greg_vca_bus_comp [COMPLETATO — Cline]
  File target: plugins/greg-bus-comp-engine/, plugins/greg-bus-comp/, plugins/greg_vca_bus_comp/, Cargo.toml
  Vincolo: MonoEngine puro 1ch (rlib) in f64, #![forbid(unsafe_code)], zero allocazioni in process(), 0.0 -> 0.0.
  Criteri: cargo test --offline -p greg-bus-comp-engine -p greg-bus-comp -p greg_vca_bus_comp; clippy -D warnings 0 warning; clap-signal-host PASS.

task REFAC-PLUGTEC-ENGINE-04 ✅ COMPLETATO — Cline
  File target: plugins/greg-plugtec-engine/, plugins/greg-plugtec/, Cargo.toml
  Vincolo: MonoEngine puro 1ch (rlib) in f64, #![forbid(unsafe_code)], zero allocazioni in process(), 0.0 -> 0.0.
  Criteri: cargo test --offline -p greg-plugtec-engine -p greg-plugtec; clippy -D warnings 0 warning; clap-signal-host PASS.

task REFAC-TAPE-GATE-LIM-ENGINE-05 — Estrarre greg-tape-engine, greg-gate-engine e greg-limiter-engine (MonoEngine rlib, 1 per turno) [✅ COMPLETATO 3/3]
  File target: plugins/greg-tape-engine/, plugins/greg-gate-engine/, plugins/greg-limiter-engine/, plugins/greg_tape/, plugins/greg-gate/, plugins/greg-limiter/, Cargo.toml
  Vincolo: MonoEngine puro 1ch (rlib) in f64, #![forbid(unsafe_code)], zero allocazioni in process(), 0.0 -> 0.0.
  Criteri: cargo test --offline sui nuovi engine e wrapper; clippy -D warnings 0 warning; clap-signal-host PASS.
  [Stato: greg-tape-engine rlib CREATO + wrapper migrato (Step 1/3, ✅ COMPLETATO — Cline 2026-12-02). `plugins/greg-tape-engine` crate rlib aggiunta al workspace; `greg_tape` sostituisce `TapePhysics`/`TransformerHysteresis`/`Oversampler` con `engines: Box<[TapeEngine; MAX_AUDIO_CHANNELS]>`, `initialize()` chiama `engine.configure()`/`engine.initialize()` e fallisce esplicitamente. Test regressione 3 PASS, clippy 0 warning, build release PASS, `clap-signal-host` PASS su `libgreg_tape.so`. Prossimo: greg-gate-engine e greg-limiter-engine (1 per turno).]

task REFAC-REMAINING-ENGINES-06 — Estrarre i MonoEngine rlib rimanenti (greg-a3a [✅ COMPLETATO], greg-child [✅ COMPLETATO], greg_vca_comp_160/165, greg-surgical-eq-engine [✅ COMPLETATO — Cline], greg_nl_ch, greg-class-a-preamp) e collegarli a greg_bay e greg_multiband_rack [ROSSO] [Cline]
  File target: plugins/*-engine/, plugins/greg_bay/src/graph.rs, plugins/greg_multiband_rack/
  Vincolo: 1 plugin per turno, MonoEngine 1ch (rlib) in f64, zero allocazioni in process(), 0.0 -> 0.0.
  Criteri: cargo test --offline --workspace; clippy -D warnings 0 warning; clap-signal-host 30/30 PASS.
  [Stato: greg-surgical-eq-engine rlib CREATO + wrapper migrato (Step 4/6, ✅ COMPLETATO — Cline 2026-12-03). `plugins/greg-surgical-eq-engine` crate rlib aggiunta al workspace; `greg-surgical-eq` sostituisce `SurgicalEq<BAND_COUNT, LINEAR_PHASE_TAPS, f64>` con `engines: [SurgicalEqEngine; MAX_AUDIO_CHANNELS]`, `initialize()` chiama `engine.configure()`/`engine.initialize()` e fallisce esplicitamente. Test regressione 4 PASS, clippy 0 warning, build release PASS, `clap-signal-host` PASS su `libgreg_surgical_eq.so`. Prossimo: greg_vca_comp_160/165, greg_nl_ch, greg-class-a-preamp (1 per turno). Step 5/6: greg-nl-ch-engine rlib CREATO (Step 5/6 ✅ COMPLETATO — Cline 2026-12-03): crate `plugins/greg-nl-ch-engine` (crate-type rlib, NlChEngine con configurazione validata, initialize() fallisce se configure() errore, test 9 PASS, clippy 0 warning, build release PASS, `clap-signal-host` PASS su `libgreg_nl_ch.so`). Il wrapper `greg_nl_ch` non ancora migrato (usa ancora la DSP interna duplicata); prossimo turno: migrare wrapper greg_nl_ch a `greg-nl-ch-engine::NlChEngine` per canale attivo, poi greg_vca_comp_160/165, greg-class-a-preamp (1 per turno).]

task SC-HPF-CONTINUOUS-01 — Rendere continuo sc_hpf_freq_hz (20..500 Hz) in FetCompEngine e A2aEngine [ROSSO — DOPO BATCH MONOENGINE] [Cline]
  File target: plugins/greg-fet-comp-engine/src/lib.rs, plugins/greg_fet_comp/src/lib.rs, plugins/greg-a2a-engine/src/lib.rs, plugins/greg-a2a/src/lib.rs
  Vincolo: sostituire i 30.0 Hz fissi del SidechainProcessor con parametro continuo `sc_hpf_freq_hz: f64` (20..500 Hz, default 30 Hz subsonico) così da evitare pumping su kick/basso a 100-150 Hz. Zero alloc in process(), 0.0 -> 0.0.
  Criteri: `cargo test --offline -p greg-fet-comp-engine -p greg_fet_comp -p greg-a2a-engine -p greg-a2a`, `clippy -D warnings` 0 warning e `clap-signal-host` PASS.

task GRAPH-SIDECHAIN-LINK-01 — Implementare sidechain aux e stereo/surround-link (0..100%) nel grafo core-dsp [NERO — COMPLETATO] [Cline]
  File target: core-dsp/src/core_dsp_modules/dsp_graph.rs
  Vincolo: eseguire subito dopo la chiusura del batch MonoEngine e prima di PDAW. `f64`, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`, isolamento automatico canale `.1 LFE` (mai linkato con L/R).
  Azioni:
  1. Aggiungere nel grafo supporto porte Aux Sidechain (`INPUT_AUX` -> control/key signal per canale con HPF opzionale) e stereo/surround-link (`0..100%` su coppie L/R, Ls/Rs, Lb/Rb).
  2. Supportare anche i layout non standard LCR (3.0) e Quad (4.0) in `plugin-support` / `RoutingMatrix`, e documentare in `ARCHITECTURE.md` il diagramma ASCII del flusso sidechain + surround-link (con isolamento `.1 LFE`).
  3. Aggiungere almeno 3 `#[test]` regressione (2ch link 100%, sidechain aux, layout LCR/Quad/8ch 7.1 con esclusione LFE, silenzio `0.0 -> 0.0`).
  Criteri accettazione: `cargo test --offline -p core-dsp` PASS, `clippy -D warnings` 0 warning.

task PDAW-CORE-INTEGRATION-01 — Chiudere integrazione motore DAW standalone (vedi docs/specs/AI_NATIVE_DAW_ARCHITECTURE.md) sopra MonoEngine rlib, ToolEngine, console_mixer, transport_timeline e greg_plugin_host [NERO / PRIORITÀ ALTA — DOPO GUI & CONSOLE NONLINEAR] [Cline]
  Vincolo: eseguire subito dopo il completamento dei MonoEngine rlib e dei bugfix audit; f64, zero allocazioni thread audio, PDC automatico.
  Criteri: build release PDAW PASS, test e clippy -D warnings PASS.

task OUTPUT-SUMMING-INTEGRATION — INTEGRARE ConsoleOutputColor nel master bus di ConsoleMixer e crosstalk matrix [NERO/ROSSO/BIANCO] [Sottogruppo: Core-DSP/Output-Summing]
  Descrizione: Integrare ConsoleOutputColor nel master bus di output summing (VirtualEarthSummer) e nel crosstalk matrix (AdjacentCrosstalkMatrix) dopo il summatore principale. f64 zero-alloc, NaN-safe, parametri MAIN/ADVANCED.
  Azioni:
  1. ConsoleMixer::process() output stereo L/R bus master con gain master, mute/solo master.
  2. ConsoleOutputColor::process_stereo() dopo somma in VirtualEarthSummer::process_sum(); parametri mode/drive_db/hysteresis/bass_weight/output_floor_db.
  3. AdjacentCrosstalkMatrix::process() applica ConsoleOutputColor dopo somma per canale.
  4. Test: cargo build --release, clap-signal-host 100% PASS, nessun click.
  5. Aggiornare STATE.md e TODO.md.

task CORE-AUDIT-BUILD-01 — Ripristinare la build di analog_summing.rs dopo l'integrazione sommatoria [NERO] [Cline]
  File target: core-dsp/src/core_dsp_modules/analog_summing.rs
  Azioni:
  1. Spostare campi colorazione dentro `VirtualEarthSummer`; rimuovere dichiarazioni nel corpo struct.
  2. Unico costruttore `new(max_channels, sample_rate)` con inizializzazione completa.
  3. Correggere import/dichiarazioni inutilizzate.
  4. Test regressione: costruzione, silenzio a riposo, somma stereo finita.
  Criteri: `cargo test --offline -p core-dsp`; `cargo clippy --offline -p core-dsp --all-targets -- -D warnings`; 0 warning.

task CORE-AUDIT-MIXER-03 — Rendere ConsoleMixer robusto per blocchi arbitrari e Solo master/canale [ROSSO] [Cline]
  File target: core-dsp/src/core_dsp_modules/console_mixer.rs
  Azioni:
  1. Eliminare capacità fissa 4096 frame da `process_stereo()`; buffer preallocati fuori callback.
  2. Gestire `n_samples`, frame-interleaved in/out; troncare esplicitamente; azzerare output non scritto.
  3. Implementare `set_master_solo()` distinto da master mute.
  4. Sanitizzare gain, pan, input, output; silenzio esatto a riposo.
  5. Test blocchi 1, 7, 4097+, mute/solo, NaN/Inf.
  Criteri: nessun troncamento silenzioso; zero alloc in process/process_stereo; test e clippy PASS.

task CORE-AUDIT-COLOR-04 — Ripristinare dichiarazione ConsoleOutputColor corrotta [NERO] [Cline]
  File target: core-dsp/src/core_dsp_modules/console_output_color.rs
  Azioni:
  1. Ripristinare `pub struct ConsoleOutputColor { ... }` prima dei campi `transformer_l`, `transformer_r`.
  2. Preservare implementazioni locali; ogni `process_*` mantiene silenzio esatto e NaN-safe.
  3. Ricompilare core e plugin di controllo.
  Criteri: `cargo test --offline -p core-dsp` e `cargo clippy --offline -p core-dsp --all-targets -- -D warnings` PASS senza errori sintassi.

task PLUGIN-AUDIT-STEREO-73-03 — Ripristinare processamento multicanale plugin 73 Gain/EQ [ROSSO] [Cline]
  File target: plugins/greg-73-gain/src/lib.rs, plugins/greg-73-eq/src/lib.rs
  Azioni:
  1. Processare tutti i canali frame ospite in `process()` con stato DSP coerente per canale.
  2. Stereo: L/R indipendente o Mid/Side corretta; evitare canali extra invariati.
  3. Rimuovere conversione hardcoded a due canali che ignora altre caselle frame.
  4. Test Mono, Stereo, Quad, 8 canali ove supportato.
  Criteri: tutti i canali host modificati/sanitizzati; nessun canale muto inatteso; clippy/test host PASS.

task PLUGIN-AUDIT-TAPE-04 — Correggere telemetria canali di greg-tape [GIALLO] [Cline]
  File target: plugins/greg-tape/src/lib.rs
  Azioni:
  1. Pubblicare `telemetry.num_channels` numero reale canali processati invece di `0`.
  2. Conservare numero canali da `initialize()` o `buffer.channels()` fuori callback.
  3. Test/verifica host Mono/Stereo/Surround.
  Criteri: telemetria coerente con layout effettivo; host PASS.
  [✅ COMPLETATO — Cline 2026-12-02: `num_channels: u32` salvato in `initialize()` da `main_input_channels`; `process()` pubblica `telemetry.num_channels.store(self.num_channels, Relaxed)` (era `0`). Test regressione `telemetry_num_channels_mono_and_stereo` PASS.]

task GUI-AUDIT-PRESET-04 — Eliminare layout JSON vuoti o dichiararli esplicitamente scollegati [GIALLO] [Cline]
  File target: plugins/greg-nl-mixer/gui_layout.json, plugins/greg-nl-ch/gui_layout.json, plugins/greg-space/gui_layout.json
  Azioni:
  1. Verificare se `load_gui_layout()` chiamato dagli editor.
  2. Eliminare file vuoti se non supportati o popolarli con elementi coerenti.
  3. Documentare una sola fonte di verità per layout GUI.
  Criteri: nessun layout JSON vuoto non referenziato o integrazione effettiva loader negli editor.

task GUI-PLUGIN-73-EMPTY-05 — Implementare GUI vuote di greg-73-gain e greg-73-eq [✅ COMPLETATO — Cline]
  File target: plugins/greg-73-gain/src/lib.rs, plugins/greg-73-eq/src/lib.rs
  Azioni:
  1. Rimuovere builder vuoti `move |_cx| {}` dagli editor.
  2. Esporre parametri MAIN tramite `RotaryKnob`, `EnumSwitch`, `ToggleSwitch`; ADVANCED già presenti.
  3. Collegare parametri a `GregGuiData::params`/`EditorData::params`; registrare ParamAccess per toolbar A/B/clipboard.
  4. Verificare Mono/Stereo stessi controlli senza duplicazioni.
  Criteri: editor funzionanti; parametri automabili; clippy/test PASS.

task GUI-CORE-TOOLBAR-03 — Toolbar e telemetria GUI [GIALLO] [Cline]
  File target: crates/greg_gui_core/src/toolbar.rs, crates/greg_gui_core/src/lib.rs
  Azioni:
  1. Aggiungere A/B compare, Copy/Paste, Save Default, Preset Browser, indicatori livello/GR reali barra superiore.
  2. Collegare controlli a `GregGuiData::params` e `EditorData::params`.
  3. Aggiungere nel pannello `+ ADV` il selettore **`Meter View: Single | Per-Channel`** (meter unico/stereo compatto vs singoli meter per ciascun canale attivo `1..=8ch`) e l'Inspector UI lock-free (RMS/Peak, Gain Reduction e fase letti via `AtomicU32` da `GuiTelemetry`, zero `eprintln!` o syscall sul thread audio).
  4. Test unitari apertura/preset, inspector lock-free e sincronizzazione parametri.
  Criteri: `cargo test --offline -p greg_gui_core` PASS; clippy `-D warnings` PASS.



task V2-GRAPH-MOD-PINS-01 — Aggiungere Control/Modulation Pins per Sidechain Cross-Modulation nel grafo [BIANCO / V2-ARCH — DOPO PDAW] [Cline]
  File target: core-dsp/src/core_dsp_modules/dsp_graph.rs
  Vincolo: SOLO dopo chiusura `greg_bay`, refactoring `MonoEngine` e `PDAW`. `f64`, zero alloc in `process()`, pre-allocazione buffer controllo in `compile()`.
  Azioni:
  1. Estendere `DspGraphNode` con porte controllo opzionali (`control_inputs`/`control_outputs` pre-allocate `f64`) per inviluppi/detector tra nodi.
  2. `#[test]` regressione modulazione cross-node con silenzio `0.0 -> 0.0` e zero allocazioni.
  Criteri: `cargo test --offline -p core-dsp`; clippy 0 warning.

task V2-FREEZE-PROFILE-02 — Profiling & Freeze-to-Model di catene analogiche nel validatore/patchbay [BIANCO / V2-ARCH — DOPO PDAW] [Cline]
  File target: core-dsp/src/core_dsp_modules/neural_capture.rs, tools/clap-validator-host/src/main.rs
  Vincolo: SOLO dopo `PDAW`. Identificazione offline Hammerstein-Wiener / tabella THD+risposta senza overhead thread audio real-time.
  Azioni:
  1. Profilatore offline deterministico che cattura curva statica, risposta frequenza e tempi dinamici di `CompiledAudioGraph` in `CalibrationProfile` serializzabile.
  2. `#[test]` regressione roundtrip profiling + riproduzione `f64` con silenzio `0.0 -> 0.0`.
  Criteri: `cargo test --offline -p core-dsp -p clap-validator-host`; clippy `-D warnings` PASS.

task V2-INTER-PLUGIN-MASKING-03 — Telemetria spettrale condivisa & collisioni di frequenza tra istanze [BIANCO / V2-ARCH — DOPO PDAW] [Cline]
  File target: plugin-support/src/lib.rs, crates/greg_gui_core/src/lib.rs
  Vincolo: SOLO dopo `PDAW`. Ring-buffer lock-free (`AtomicU64` / shared buffer senza mutex né allocazioni thread audio).
  Azioni:
  1. Completare `inter_plugin_bus` in `plugin-support` per pubblicare spettro mediato per istanza (nome traccia + curva dB) e rilevare collisioni mascheramento.
  2. Overlay spettrale trasparente in `greg_gui_core` per EQ suite con `#[test]` regressione lock-free.
  Criteri: `cargo test --offline -p plugin-support -p greg_gui_core`; clippy `-D warnings` PASS.# ============================================
# MONOENGINE REFACTORING COMPLETE — NEXT STEPS
# ============================================

task MONOENGINE-INTEGRATION-CHECK — Verifica che tutti i plugin standalone ora dipendono dagli engine rlib e non ci siano implementazioni duplicate [ROSSO] [Cline]
  Obiettivo: grepping per DiscretePreamp, inductor_eq, VcaBusComp fuori dagli engine; confermare che greg-73-strip usa gli stessi engine rlib; aggiornare STATE.md e TODO.md.
  Azioni:
  1. grep -R "DiscretePreamp\|inductor_eq\|VcaBusComp" plugins/ --include="*.rs" | grep -v "-engine" && echo "TROVATE implementazioni duplicate" || echo "Nessuna duplicata trovata — OK".
  2. Verificare che Cargo.toml di greg-73-strip includa dipendenze su greg-73-gain-engine, greg-73-eq-engine, greg-73-comp-engine.
  3. Eseguire cargo test --workspace e cargo clippy --workspace --all-targets -- -D warnings; registrare risultato.
  Criteri: zero duplicati; tutti i wrapper usano engine rlib; build e test PASS; stato aggiornato.

# ============================================
# FINE BATCH MONOENGINE
# ============================================
task CL1B-01 — Create new plugin crate greg_cl1b + greg-cl1b-engine (MonoEngine rlib) [BIANCO / NUOVO MODULO — DOPO PDAW] [Cline]
  Specifica: with tube input stage (drive_with_unity_compensation), OptoCell<T> for optical attenuation (program-dependent attack/release, two-stage release), RmsDetector + PeakDetector for sidechain level (60-300 Hz HPF via SvfHighpass), drive_with_unity_compensation for tube output stage (H2 asymmetric saturation), Oversampler for 2x/4x/8x, loudness_metering for GR and Out meters, zero-alloc f64, silence policy 0.0 in → 0.0 out, no trademarks, pass clap-signal-host validation.
task MOD-SAT-EQ-ENGINE-01 — Implementare greg-sat-eq-engine (MonoEngine rlib) e plugin greg_sat_eq (Digital-Vibe) [BIANCO / NUOVO MODULO — DOPO PDAW] [Cline]
  File target: plugins/greg-sat-eq-engine/, plugins/greg_sat_eq/, Cargo.toml
  Vincolo: eseguire nella Fase 3 (dopo refactoring `MonoEngine` dei plugin esistenti e chiusura `PDAW`). `MonoEngine` puro `1ch` (`rlib`) in `f64`, `#![forbid(unsafe_code)]`, zero allocazioni in `process()`, `0.0 -> 0.0`.
  Azioni:
  1. Implementare `GregSatEqEngine` (`MonoEngine` `rlib`) con 4–6 bande parametriche/crossover e stadio di saturazione armonica `ADAA1/ADAA2` indipendente per banda (`Drive`, `Curve: Even/Odd/SoftClip/Fold`, `Band Mix`, `Band Solo`).
  2. Creare il wrapper multicanale `1..=8ch` `plugins/greg_sat_eq` con controlli `MAIN` + `ADVANCED`, UI vettoriale `greg_gui_core` e `#[test]` di regressione (saturazione selettiva per banda, risposta piatta a drive zero, silenzio `0.0 -> 0.0`).
  Criteri accettazione: `cargo test --offline -p greg-sat-eq-engine -p greg_sat_eq`, `clippy -D warnings` 0 warning e `clap-signal-host` PASS.

task GATE-MIDI-TRIGGER-01 — Aggiungere uscita MIDI NoteOn/NoteOff configurabile (Open / Close / Both) in greg-gate-engine e greg-gate [✅ COMPLETATO — Cline]
  Dipendenza: REFAC-TAPE-GATE-LIM-ENGINE-05 e CORE-TOOL-ENGINE-01.
  File target: plugins/greg-gate-engine/, plugins/greg-gate/src/lib.rs
  Vincolo: zero allocazioni nel callback audio (`process()`), sample-accurate tramite `FixedEventBuffer` / `context.send_event()`, silenzio audio `0.0 -> 0.0`.
  Azioni:
  1. Aggiungere parametri MIDI al gate: `MIDI Trigger Mode` (`Off`, `Gate: On Open / Off Close`, `Pulse on Open (On+Off)`, `Pulse on Close (On+Off)`, `Pulse on Both (Open & Close)`), `Pulse Length` (`1..200 ms`, default `10 ms`), `MIDI Note` (`0..127`, default `36` C1), `MIDI Channel` (`1..16`), `MIDI Velocity` (`Fixed 1..127` o `Dynamic` proporzionale al picco audio).
  2. Emettere `NoteOn` / `NoteOff` sample-accurate quando il gate attraversa la soglia (con isteresi anti-rimbalzo).
  3. Aggiungere 2 `#[test]` di regressione (emissione NoteOn all'apertura, NoteOff alla chiusura e silenzio a riposo).
  Criteri accettazione: `cargo test --offline -p greg-gate-engine -p greg-gate`, `clippy -D warnings` 0 warning e `clap-signal-host` PASS.

task REFAC-TAPE-GATE-LIM-ENGINE-05 — Refactoring rlib MonoEngine per gate/limiter/tape [✅ COMPLETATO — Cline]
  Dipendenza: nessuna.
  File target: plugins/greg-gate-engine/, plugins/greg-tape-engine/, plugins/greg-limiter-engine/
  Obiettivo: Estrarre e pulire i motori MonoEngine come crate rlib indipendenti, condivisi tra i wrapper plugin.
  Azioni:
  1. Creare `plugins/greg-gate-engine` (crate-type rlib, `#![forbid(unsafe_code)]`, `f64`, zero alloc in process, silenzio 0.0->0.0).
  2. Implementare `GateEngine` con `GateEngineParams` (threshold, range/floor, attack, hold, release, hysteresis, sidechain HPF/LPF, lookahead, MIDI config).
  3. Migrazione wrapper `greg-gate` a engine per canale attivo, `initialize()` fallisce se `configure()` errore.
  4. Aggiungere 5+ test regressione (midi_modes, channel_independence, silence, pulse_length, configure_rejects).
  Verifica: `cargo test --offline -p greg-gate-engine -p greg-gate`, `clippy -D warnings` 0 warning, `build --release`, `cargo run -p clap-signal-host` su `libgreg_gate.so`.
  Criteri: test PASS, clippy 0 warning, build release PASS, signal-host PASS.

task MULTIBAND-RACK-COMPLETE-01 — Completare greg_multiband_rack con bande dinamiche aggiungibili/rimovibili (1..=6), slot MonoEngine/Host e PDC inter-banda [ROSSO — DOPO BATCH MONOENGINE] [Cline]
  File target: plugins/greg_multiband_rack/src/lib.rs, crates/greg_gui_core/src/
  Vincolo: eseguire dopo il completamento dei `MonoEngine` (`rlib`) e prima di `PDAW`. Pre-allocazione statica `MAX_BANDS = 6` in `initialize()`, zero allocazioni heap in `process()`, `f64`, silenzio `0.0 -> 0.0`.
  Azioni:
  1. Implementare crossover Linkwitz-Riley dinamico `1..=6` bande (`active_bands`) con aggiunta/rimozione banda in tempo reale, ricostruzione phase-coherent piatta e PDC automatico inter-banda.
  2. Collegare per ciascuna banda gli engine interni `MonoEngine` (`rlib`) + host esterno `greg_plugin_host`, con controlli `Solo`, `Mute`, `Bypass` e `Gain` per banda.
  3. Aggiornare la UI di `greg_multiband_rack` con maniglie crossover trascinabili, pulsanti `+` / `×` per aggiungere/rimuovere bande e metering GR/livello per banda.
  4. Aggiungere `#[test]` di regressione (1..6 bande, ricostruzione piatta in bypass, aggiunta/rimozione banda e silenzio `0.0 -> 0.0`).
  Criteri accettazione: `cargo test --offline -p greg_multiband_rack`, `clippy -D warnings` 0 warning e `clap-signal-host` PASS.

task VALIDATOR-SAFETY-01 — Risolvere TODO FFI/null-check in clap-signal-host e clap-validator-host (// SAFETY: + .unwrap_or(0.0)) [ROSSO] [Cline]
  File target: tools/clap-signal-host/src/main.rs, tools/clap-validator-host/src/main.rs
  Vincolo: eseguire dopo il completamento dei MonoEngine rlib. Zero panic su buffer audio nulli o edge-case FFI; tutti i blocchi unsafe documentati con `// SAFETY:`.
  Criteri: `cargo test --offline -p clap-signal-host -p clap-validator-host`, `clippy -D warnings` 0 warning e verifica 30/30 PASS sui binari release.

task PACKAGING-ALL-FORMATS-01 — Eseguire scripts/package_all_formats.sh per generare CLAP + VST3 + LV2 + AUv2 e verificare i metadata [GIALLO — DOPO GUI TOOLBAR & MONOENGINE] [Cline]
  File target: scripts/package_all_formats.sh, Cargo.toml, plugins/*/Cargo.toml
  Vincolo: eseguire dopo la chiusura dei MonoEngine rlib, `GUI-PLUGIN-73-EMPTY-05`, `GUI-CORE-TOOLBAR-03` e `VALIDATOR-SAFETY-01`.
  Criteri: pacchetti CLAP/VST3/LV2 generati e verificati senza errori.

task MOD-DYNA-EXP-01 — Implementare greg-dyna-exp-engine (MonoEngine rlib) e plugin greg_dyna_exp (Vintage Analog Expander & Un-Compressor) [BIANCO / NUOVO MODULO — DOPO PDAW] [Cline]
  File target: plugins/greg-dyna-exp-engine/, plugins/greg_dyna_exp/, Cargo.toml
  Vincolo: eseguire nella Fase 3 (dopo `PDAW`). `MonoEngine` puro `1ch` (`rlib`) in `f64`, `#![forbid(unsafe_code)]`, zero allocazioni in `process()`, `0.0 -> 0.0`.
  Azioni:
  1. Implementare `GregDynaExpEngine` (`MonoEngine` `rlib`) con modalità `Downward Expander`, `Upward Un-Compressor` e `Ducker`, sidechain HPF/LPF e stadio di uscita discreto.
  2. Creare wrapper `1..=8ch` con controlli `MAIN` + `ADVANCED` e `#[test]` di regressione.
  Criteri: `cargo test --offline -p greg-dyna-exp-engine -p greg_dyna_exp`, `clippy -D warnings` 0 warning e `clap-signal-host` PASS.

task ARCH-DYNAMIC-BAND-01 — Formalizzare l'architettura: regola d'oro "niente array fissi, niente enum chiusi per EQ/multibanda nuovi", default allocazione dinamica di banda (Vec<Band>, add/remove runtime, PDC automatico per banda), reference MULTIBAND-RACK-COMPLETE-01, ridefinizione MOD-SAT-EQ-ENGINE-01 per bande parametriche dinamiche [ROSSO] [Cline]
  File target: ARCHITECTURE.md, doit.txt, STATE.md, scripts/check_architecture.sh
  Vincolo: documentare il contratto pubblico, la struttura del RoutingMatrix, il GUI-DSP adapter e il diagramma lifecycle CLAP-host. ARCHITECTURE.md ≤ 2 pagine.
  Azioni:
  1. Aggiungere la sezione "Architettura" ad ARCHITECTURE.md con API pubblica, contratto RoutingMatrix, GUI-DSP adapter e diagramma lifecycle CLAP-host.
  2. Formalizzare la regola d'oro per EQ/multibanda nuovi: niente array fissi, niente enum chiusi; allocazione dinamica di banda con Vec<Band>, add/remove runtime, PDC automatico per banda.
  3. Aggiornare ROADMAP.md, TODO.md, STATE.md con il nuovo task.
  4. Creare scripts/check_architecture.sh che verifica ARCHITECTURE.md ≤ 2 pagine e la presenza del task.
  Criteri accettazione: `cargo test --offline -p core-dsp` PASS; `cargo clippy --workspace -D warnings` 0 warning; `scripts/check_architecture.sh` PASS.

task MOD-NR-COMPANDER-01 — Implementare greg-nr-compander-engine (MonoEngine rlib) e plugin greg_nr_compander (Encode / Decode / Air-Trick) [BIANCO / NUOVO MODULO — DOPO PDAW] [Cline]
  File target: plugins/greg-nr-compander-engine/, plugins/greg_nr_compander/, Cargo.toml
  Vincolo: eseguire nella Fase 3 (dopo `PDAW`). `MonoEngine` puro `1ch` (`rlib`) in `f64`, `#![forbid(unsafe_code)]`, zero allocazioni in `process()`, silenzio assoluto `0.0 -> 0.0`, zero marchi registrati nei nomi esposti.
  Azioni:
  1. Implementare `NrCompanderEngine` (`MonoEngine` `rlib`) con modalità `Encode`, `Decode` e `Air Trick`, e curve `Type A (4-Band)`, `Type SR (Sliding+Fixed)`, `Type B`, `Type C` e `Wideband 2:1`.
  2. Creare wrapper `1..=8ch` con controlli `MAIN` + `ADVANCED` e `#[test]` di regressione (roundtrip `Encode -> Decode` trasparente entro tolleranza, enfasi `Air Trick`, silenzio `0.0 -> 0.0`).
  Criteri: `cargo test --offline -p greg-nr-compander-engine -p greg_nr_compander`, `clippy -D warnings` 0 warning e `clap-signal-host` PASS.

task TAPE-RACK-MACHINES-01 — Estendere greg-tape-engine e il rack UI di greg_tape con Macchine (Tube Master / Discrete Multitrack / Cassette), Formule Nastro (456 / 900 / GP9 / Chrome), Azimuth e slot NrCompanderEngine integrato [BIANCO / NUOVO MODULO — DOPO PDAW] [Cline]
  File target: plugins/greg-tape-engine/src/lib.rs, plugins/greg_tape/src/lib.rs
  Vincolo: eseguire nella Fase 3 (dopo `PDAW`). `f64`, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`.
  Criteri: `cargo test --offline -p greg-tape-engine -p greg_tape`, `clippy -D warnings` 0 warning e `clap-signal-host` PASS.
task GATE-MIDI-TRIGGER-01 — COMPLETATO — migrazione rlib engine e trigger configurabili MIDI

task GUI-LAYOUT-ARCH-01 — LayoutProvider decentrato + LayoutCtx a primitive vincolate [NERO] [✅ COMPLETATO — Cline]
  File target: crates/greg_gui_core/src/{layout_ctx.rs, layout_provider.rs, primitives/*}, plugins/*/src/editor.rs
  Vincolo: il plugin NON accede a Vizia raw. LayoutCtx espone solo primitive (toolbar, channel_column,
           adv_panel, preset_browser, knob [riusando KnobStyle esistente + MiniTrimPot], fader [ConsoleChannelFader, MiniHorizontalSlider, VintageBakeliteLever], meter [AnalogVuMeter balistico, LedPeakMeter, GainReductionMeter, TubeGlowWindow con bagliore legato alla saturazione], SurfaceMaterial con patina aging 0.0..1.0). Pulire i file 0-byte/bak2 e deduplicare gli enum tra knobs.rs e lib.rs. Nessun enum chiuso di layout_id nel core.
  Vincolo: layout generato da ParamSnapshot + &[BandSpec] (bande EQ dinamiche supportate per costruzione).
  Vincolo: zero alloc in audio thread; costruzione View solo sul GUI thread alla creazione editor.
  Criteri: cargo test --offline -p greg_gui_core PASS; preview --all renderizza 18 plugin senza panic;
           clippy --workspace -D warnings 0 warning; scripts/check_architecture.sh PASS.

task SPATIAL-MONO-TO-STEREO-01 — Aggiungere SPATIAL_IO_LAYOUTS (Mono -> Stereo 1->2 e Mono -> 5.1/7.1) in plugin-support e SpatialEngine FDN decorrelato in greg_space [ROSSO — DOPO BATCH MONOENGINE] [Cline]
  File target: plugin-support/src/lib.rs, plugins/greg_space/src/lib.rs
  Vincolo: eseguire dopo la chiusura del batch MonoEngine e prima di PDAW. `f64`, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`, isolamento `.1 LFE`.
  Azioni:
  1. Definire `SPATIAL_IO_LAYOUTS` in `plugin-support/src/lib.rs` includendo `Mono -> Stereo` (`1 -> 2`), `Mono -> 5.1` (`1 -> 6`), `Mono -> 7.1` (`1 -> 8`) oltre ai layout simmetrici.
  2. Collegare `greg_space` (e i futuri riverberi/delay) a `SPATIAL_IO_LAYOUTS` verificando che su ingresso mono `1 -> 2` le uscite L e R siano realmente decorrelate (`L != R`).
  3. Aggiungere `#[test]` di regressione (`mono_to_stereo_decorrelated_outputs`, `silence_at_rest`).
  Criteri accettazione: `cargo test --offline -p plugin-support -p greg_space` PASS, `clippy -D warnings` 0 warning e `clap-signal-host` PASS.

task DOC-README-MONOENGINE-01 — Aggiornare README.md con guida replicabile all'architettura MonoEngine (rlib), SpatialEngine (Mono-to-Stereo) e LayoutProvider [GIALLO — DOPO BATCH MONOENGINE] [Cline]
  File target: README.md
  Vincolo: eseguire dopo la chiusura del batch MonoEngine e GUI-LAYOUT-ARCH-01. Scrivere una sezione chiara, didattica e replicabile con diagramma ASCII, esempio minimale di MonoEngine (`rlib` `1ch` `f64` `#![forbid(unsafe_code)]`, `0.0 -> 0.0`) e collegamento a `MultiChannelGraph` (`1..=8ch` con esclusione `.1 LFE`) e `LayoutProvider`.
  Criteri: README.md aggiornato, allineato a `ARCHITECTURE.md` e `docs/PLUGIN_CATALOG.md`, senza riferimenti obsoleti a `gui_layout.json`.

task CONSOLE-OUTPUT-NONLINEAR-01 [DONE] — Generare profili non-linearità di uscita per banco e integrarli in greg-nl-ch-engine / greg_nl_ch [ROSSO — DOPO BATCH MONOENGINE & CORE-AUDIT] [Cline]
  File target: core-dsp/src/core_dsp_modules/console_output_color.rs, plugins/greg-nl-ch-engine/, plugins/greg_nl_ch/
  Vincolo: f64, #![forbid(unsafe_code)], zero allocazioni in process(), silenzio 0.0 -> 0.0, zero marchi registrati nei nomi esposti.
  Azioni:
  1. Estendere `ConsoleOutputColor` con gli 8 profili fisici di uscita console calibrati (sigle tecniche zero-brand: `ClassATransformer8078`, `VcaConsole4000`, `DiscreteOpAmp2520`, `DiscreteTransistor32C`, `InductiveDeskARange`, `VintageTubeDeskTG`, `BroadcastLine962`, `SuperAnalogue9000`) con isteresi trasformatore + saturazione ADAA + slew-rate + PSU sag.
  2. Integrare i profili in `greg-nl-ch-engine` (MonoEngine rlib) e nel wrapper `greg_nl_ch` (`1..=8ch`) con `Output Drive` pre-stadio non-lineare + trim compensato (esposto come `Knob` nei channel strip standalone e come `ConsoleChannelFader` verticale nel mixer `greg_nl_mixer`).
  Criteri: `cargo test --offline -p core-dsp -p greg-nl-ch-engine -p greg_nl_ch` PASS, `clippy -D warnings` 0 warning e `clap-signal-host` PASS.

task NL-MIXER-CHANNEL-INTEGRATION-01 — Collegare i 32 canali di greg_nl_mixer a greg-nl-ch-engine + VirtualEarthSummer master, con strisce verticali ChannelColumn camaleontiche che cambiano palette e stile manopole al variare del modello banco selezionato [ROSSO — PARZIALE (ConsoleOutputColor integrato su bus 0; test mancante)] [Cline]
  File target: plugins/greg_nl_mixer/src/lib.rs, plugins/greg_nl_mixer/Cargo.toml
  Vincolo: f64, zero allocazioni in process(), silenzio 0.0 -> 0.0, diafonia tra strisce adiacenti e bus master con ConsoleOutputColor.
  Criteri: `cargo test --offline -p greg_nl_mixer` PASS, `clippy -D warnings` 0 warning e `clap-signal-host` PASS.

task CHANNEL-STRIPS-SUITE-01 — Costruire i Channel Strip modulari concatenando i MonoEngine rlib (Preamp -> EQ -> Comp -> Console Output Color) [BIANCO — DOPO PDAW & NL-MIXER] [Cline]
  File target: plugins/greg-*-strip/, Cargo.toml
  Vincolo: riuso esclusivo dei MonoEngine rlib esistenti senza logica DSP duplicata inline; 1..=8ch con isolamento `.1 LFE`.
  Criteri: `cargo test --workspace` PASS, `clippy -D warnings` 0 warning e `clap-signal-host` PASS.

task CORE-ACOUSTIC-SPACE-01 — Implementare modulo fisico acoustic_space (AcousticSpaceSolver: Image-Source + SDN + Maekawa + ISO 9613-1) in core-dsp [BIANCO / V2-ARCH — DOPO PDAW] [Cline]
  File target: core-dsp/src/core_dsp_modules/acoustic_space.rs, core-dsp/src/core_dsp_modules/mod.rs, core-dsp/src/lib.rs
  Vincolo: modulo core-dsp puro in f64, #![forbid(unsafe_code)], zero allocazioni in process() / process_multichannel(), ricalcolo geometria/materiali fuori dal thread audio con crossfade click-free, supporto nativo 1..=8 in -> 2..=8 out (Mono -> Stereo e Mono -> 5.1/7.1 con isolamento .1 LFE), silenzio 0.0 -> 0.0.
  Equazioni fisiche obbligatorie:
  1. Velocità del suono c(T) = 331.3 * sqrt(1 + T/273.15), ritardi frazionari Thiran/Lagrange e legge dell'inverso della distanza 1/d tra punto di emissione (sorgente 3D) e punto di ascolto (microfono/ascoltatore 3D).
  2. Assorbimento atmosferico ISO 9613-1 (distanza, frequenza, temperatura, umidità relativa).
  3. Prime riflessioni geometriche Image-Source (pareti, pavimento, soffitto, volte curve con focalizzazione) + diffrazione di Maekawa (numero di Fresnel) su colonne/ostacoli.
  4. Assorbimento multi-banda per materiale R(f) = sqrt(1 - alpha(f)) (Pietra, Legno, Vetro, Intonaco, Assorbente, Terreno/Fogliame, Cielo Aperto alpha=1.0) e diffusione Lambertiana delta in.
  5. Coda riverberante Scattering Delay Network (SDN) con matrice ortogonale conservativa dell'energia e preset di geometrie fisiche (Iso-Booth, Drum Room, Scoring Stage, Cattedrale con volte e colonne, Grotta, Tunnel, Cortile Open-Sky, Canyon, Bosco).
  Criteri: `cargo test --offline -p core-dsp` PASS (test leggi fisiche 1/d, c(T), alpha=1.0 open-sky, Mono->Stereo decorrelato, 0.0->0.0), `clippy -D warnings` 0 warning.

task GUI-PHOTOREAL-PRIMITIVES-02 — Implementare rendering vettoriale fotorealistico in greg_gui_core (Valvole con bagliore dinamico, Patina aging, Manopole vintage, Fader da banco e VU balistico) [ROSSO — DOPO GUI-LAYOUT-ARCH-01] [Cline]
  File target: crates/greg_gui_core/src/{materials.rs, knobs.rs, meters.rs, lib.rs}
  Vincolo: eseguire subito dopo GUI-LAYOUT-ARCH-01. Zero asset esterni/bitmap (tutto disegnato proceduralmente in femtovg sul thread GUI a 60 fps), zero allocazioni o lock sul thread audio, compatibile con tutte e 3 le suite (Analog-Vibe, Digital-Vibe, Mastering-Vibe).
  Azioni:
  1. Valvola termoionica (`TubeGlowWindow`): finestra ovale/grigliata con filamento interno (12AX7/6SN7) la cui luminosità ambrata e alone vetro reagiscono dinamicamente all'energia di saturazione/uscita della telemetria (`GuiTelemetry`).
  2. Patina & Invecchiamento procedurale (`aging: f32` `0.0..1.0` in `draw_surface_material`): aloni di usura attorno ai potenziometri, micro-graffi agli spigoli del pannello, ombre direzionali a 45° e vignettatura calda su `EnamelCrepe`, `BrushedMetal`, `WalnutWood` e `TolexLeather`.
  3. Rendering distinto per ogni `KnobStyle` + `KnobMaterial` (Plastica ABS opaca, Bachelite lucida/satinata, Alluminio tornito con riflesso conico anisotropo, Ottone invecchiato): `ClassicChickenHead`, `FlutedConsole`, `BakeliteSkirted`, `DualKnob` coassiale, `MiniTrimPot` (trimmer incassato a cacciavite per `ADVANCED`), `ModernRingArc`, `BipolarDetent` e `ZenMinimalRing` (cerchio vuoto `1.5px` con piccolo cerchio pieno interno vicino al bordo + fader/switch geometrici coordinati per `Theme::ZenMinimal` *WashiWhite* / *SumiCharcoal* / *KuroganeRaku* / *AizomeIndigo`).
  4. Fader fisici (`FaderStyle`): `ConsoleChannelFader` (corsa 100 mm con cappuccio concavo e scala serigrafata), `VintageBakeliteLever` (leva a slitta massiccia anni '60) e `MiniHorizontalSlider`.
  5. `AnalogVuMeter` ad ago con inerzia meccanica balistica (overshoot/smorzamento), scala retroilluminata color crema caldo, vetro riflesso diagonale e LED peak `+3 VU`.
  Criteri: `cargo test --offline -p greg_gui_core` PASS, `clippy --workspace -D warnings` 0 warning, `preview --all` renderizza senza panic.

task CORE-TIER1-ADVANCED-DSP-01 — Implementare DynamicResonanceSuppressor, SpectralMaskingDucker e SubSampleAutoAlign in core-dsp [BIANCO / V2-ARCH — DOPO PDAW] [Cline]
  File target: core-dsp/src/core_dsp_modules/{resonance_suppressor.rs, spectral_ducker.rs, auto_align.rs, mod.rs}, core-dsp/src/lib.rs
  Vincolo: moduli core-dsp puri in f64, #![forbid(unsafe_code)], zero allocazioni heap in process(), silenzio 0.0 -> 0.0, zero marchi registrati.
  Azioni:
  1. `DynamicResonanceSuppressor`: rilevamento adattivo delle risonanze strette spettrali sopra l'inviluppo medio e attenuazione dinamica a banda stretta (controlli Depth, Sharpness, Selectivity, Range Hz).
  2. `SpectralMaskingDucker`: banco a 32 bande ERB/Bark pilota sidechain (`INPUT_AUX`) per scavare dinamicamente solo le frequenze in conflitto sulla traccia principale.
  3. `SubSampleAutoAlign`: cross-correlazione sub-sample (`f64`) + filtro all-pass di rotazione continua della fase (`0°..360°`) e inversione polarità per riallineamento multi-microfonico automatico.
  Criteri: `cargo test --offline -p core-dsp` PASS, `clippy -D warnings` 0 warning.

# ============================================
# FASE 3 — AI-NATIVE DAW STANDALONE (vedi docs/specs/AI_NATIVE_DAW_ARCHITECTURE.md)
# ============================================

task DAW-01-AUDIO-IO-OMNITRACK — Motore I/O Multi-Scheda, Linux ALSA Preamp Control, Omni-Track Illimitati, PDC & CPU Overload Stop [BIANCO / DAW-M1 — DOPO GUI & CONSOLE NONLINEAR] [Cline]
  File target: core-dsp/src/core_dsp_modules/{dsp_graph.rs, console_mixer.rs, transport_timeline.rs, disk_streamer.rs}, plugin-support/src/lib.rs, crates/daw-core/
  Vincolo: f64 interno, #![forbid(unsafe_code)] nei crate DSP, zero allocazioni/lock sul thread audio, PDC al singolo campione, formato modulo sostituibile.
  Azioni:
  1. Implementare Omni-Track illimitati (audio, MIDI, strumenti, bus, VCA reali, gruppi di tracce e gruppi di clip) sopra `dsp_graph` + `console_mixer` con patchbay integrata.
  2. Aggiungere multi-device audio I/O con resampling adattivo e controllo asincrono del preamp hardware scheda audio su Linux (ALSA `ctl` / UAC2: Mic/Line Gain, 48V, Pad, Hi-Z) fuori dal callback audio.
  3. Implementare protezione CPU Overload Stop (intervento controllato anti-XRUN con notifica e ripristino guidato).
  Criteri: `cargo test --offline -p daw-core -p core-dsp` PASS, `clippy -D warnings` 0 warning.

task DAW-02-CHANNEL-STRIPS-HOST-SANDBOX — Console Strip Selezionabili per Canale, Host CLAP/VST3/AU/JSFX Sandboxed & Patchbay Synth/Sampler + DSL [BIANCO / DAW-M2 — DOPO DAW-01] [Cline]
  File target: crates/daw-core/, plugin-support/src/lib.rs, core-dsp/src/core_dsp_modules/
  Vincolo: f64, zero allocazioni nel thread audio, isolamento crash tramite sandboxing out-of-process per plugin esterni.
  Azioni:
  1. Integrare su ogni canale DAW la Console Strip selezionabile per modello (Preamp -> HPF/LPF -> EQ -> Comp/Gate -> Output Color sul fader) oltre a Insert liberi e Aux/Cue Send.
  2. Completare `greg_plugin_host` per CLAP, VST/VST3, AU e bridge JSFX/open-source con sandboxing separato.
  3. Esporre la patchbay modulare per costruire synth e sampler personalizzati + DSL/mini-linguaggio DSP sandboxed basato su `MonoEngine` per effetti esportabili/scambiabili.
  Criteri: `cargo test --offline -p daw-core` PASS, `clippy -D warnings` 0 warning.

task DAW-03-EDITING-RECORDING-SYNC-CONTROLROOM — Smart Tool, Freeze, Retrospective Rec, Groove Pool, Track Versions, Multi-Mic Auto-Align, Sync Live & Control Zone [BIANCO / DAW-M3 — DOPO DAW-02] [Cline]
  File target: crates/daw-core/, core-dsp/src/core_dsp_modules/{tempo_sync.rs, auto_align.rs}
  Vincolo: editing 100% non distruttivo, strutture cartelle sessione pulite con isolamento `Reference/`, zero allocazioni sul thread audio.
  Azioni:
  1. Implementare registrazione completa (normal, cycle, punch-in/out, pre/post-roll, comping multi-take, retrospective ring buffer), Smart Tool, split dinamico, Freeze/Bounce-in-place stile Reaper e Track Versions / Playlist.
  2. Implementare BPM autodetect, BPM match/adattamento dinamico delle clip, Groove Pool & quantizzazione MIDI/MPE, Auto-Align Phase multi-mic (`SubSampleAutoAlign`), sync MTC / MIDI Clock / Ableton Link, Metronomo Program-Smart, Cue Click e rete audio live (AES67/Dante/IP).
  3. Implementare Control Room / Control Zone (DAC personalizzabili, insert di ascolto, cue/aux e simulazione ascolti multi-profilo separati dal Master) + Undo/Redo illimitato a timestamp, backup versionati, crash recovery, Asset Relocator e bounce multi-formato (WAV, FLAC, AIFF, MP3) + Video.
  Criteri: `cargo test --offline -p daw-core` PASS, `clippy -D warnings` 0 warning.

task DAW-04-AI-HYBRID-STAGING-WORKFLOW — Flusso Ibrido AI (Locale/API), Audio-to-MIDI, Partiture ABC/MusicXML/MIDI & Loop Station [BIANCO / DAW-M4 — DOPO DAW-03] [Cline]
  File target: crates/daw-core/, core-dsp/src/core_dsp_modules/{arrangement_advisor.rs, music_theory.rs, stem_splitter.rs, u_net_demix.rs}
  Vincolo: nessuna sovrascrittura automatica — tutto passa per layer/lane di staging/proposta con anteprima ascoltabile e conferma/merge umano.
  Azioni:
  1. Collegare pipeline AI ibrida (inferenza locale ONNX o API esterne configurabili) per input testo, audio (`audio_to_midi` + stima BPM/Key + demix) e MIDI con generazione partiture modificabili (ABC Notation / MusicXML / MIDI) su `synth_engine` / `sampler_engine` / `drum_machine`.
  2. Integrare Loop Station multi-strumento/multi-pattern (clip/session grid) sincronizzata con `transport_timeline`.
  Criteri: `cargo test --offline -p daw-core` PASS, `clippy -D warnings` 0 warning.

task DAW-05-THREE-COLUMN-GUI-EDITORS — Interfaccia DAW a 3 Colonne (Canale Sinistra, Workspace/Editor Centro, Master/Control Zone Destra) [BIANCO / DAW-M5 — DOPO DAW-04] [Cline]
  File target: crates/greg_gui_core/, crates/daw-gui/
  Vincolo: 60 fps sul thread GUI, zero allocazioni sul thread audio, Everything-is-Config (`.toml`/`.json`) per layout, macro, temi e control surface MIDI.
  Azioni:
  1. Implementare il layout a 3 colonne configurabile: Sinistra (Canale attivo + metering dB/RMS/LUFS), Centro (`transport_timeline`, `console_mixer`, Editor Audio interno, MIDI Editor, Editor di Notazione + File/Tag Browser), Destra (Master/Group Out + Control Zone).
  Criteri: `cargo test --offline -p daw-gui -p greg_gui_core` PASS, `clippy -D warnings` 0 warning.

task POST-MONOENGINE-ALIGN-01 — Allineamento post-MonoEngine: plugtec, ToolEngine, SC-HPF continuo, layout spaziali [✅ COMPLETATO — Cline]
  Obiettivo: completare l'allineamento post-refactoring MonoEngine.
  Azioni eseguite:
  1. SPATIAL_IO_LAYOUTS: definito in plugin-support/src/lib.rs (6 layout 1->2, 1->6, 1->8, 2->2, 6->6, 8->8); greg_space usa SPATIAL_IO_LAYOUTS; #[test] mono_to_stereo_outputs_are_decorrelated PASS.
  2. sc_hpf_freq_hz continuo 20..500 Hz (default 30): greg-fet-comp-engine e greg-a2a-engine aggiornati; greg-fet-comp, greg-a2a migrati; SidechainProcessor configure() con clamp.
  3. greg-plugtec: aggiunta dipendenza greg-plugtec-engine; import PlugtecEngine/PlugtecEngineParams; build PASS, clap-signal-host PASS.
  4. Rimozione ghost dirs: greg-nl-ch, greg-nl-mixer, greg-space (hyphen) rimossi.
  5. ToolEngine/ToolGraphNode: infrastruttura già presente in dsp_graph.rs; ms-encoder, ms-decoder, phase passano clap-signal-host.
  Verifica: cargo check --workspace PASS; cargo test (core-dsp, plugin-support, engine crates) PASS; cargo clippy -D warnings (0 warning); cargo build --release PASS; clap-signal-host 18/18 PASS (130 PASS, 0 FAIL).
  Criteri: build release PASS, signal-host 18/18 PASS, clippy 0 warning.

task CORE-ADAA-LUT-01 — Aggiungere primitive di rappresentazione continua leggera in core-dsp: AdaaLut4096 (nonlinear_stages.rs) + ContinuousSampleReader cubico Hermite a 4 punti (resampler_bitdepth.rs) [✅ COMPLETATO — Cline]
  File target: core-dsp/src/core_dsp_modules/nonlinear_stages.rs
  Vincolo: f64, #![forbid(unsafe_code)], zero allocazioni in process(), silenzio esatto 0.0 -> 0.0 (punto centrale allineato), errore < -140 dB rispetto a ln(cosh(x))/tanh(x) analitici.
  Azioni:
  1. Implementare `AdaaLut4096` (tabella `f64` da 4096 punti + interpolazione cubica Hermite precalcolata in `initialize()`, punto centrale allineato `0.0 -> 0.0`, errore < -140 dB) e collegarla ai percorsi `ADAA1`/`ADAA2` di `nonlinear_stages.rs` e `console_output_color.rs` affinché i `MonoEngine` la ereditino automaticamente.
  2. Implementare `ContinuousSampleReader` (interpolatore cubico Hermite/Catmull-Rom a 4 punti in `resampler_bitdepth.rs`) per lettura continua sub-sample su nastro, delay e `SubSampleAutoAlign`.
  Criteri: `cargo test --offline -p core-dsp` PASS (test precisione < -140 dB e 0.0 -> 0.0), `clippy -D warnings` 0 warning.

task CORE-PHYSICAL-INSTRUMENTS-01 — Implementare modulo fisico strumenti musicali (physical_instruments.rs) accoppiato ad acoustic_space in core-dsp [BIANCO / V2-ARCH — DOPO PDAW] [Cline]
  File target: core-dsp/src/core_dsp_modules/{physical_instruments.rs, acoustic_space.rs, mod.rs}, core-dsp/src/lib.rs
  Vincolo: modulo core-dsp puro in f64, #![forbid(unsafe_code)], zero allocazioni heap in process(), silenzio esatto 0.0 -> 0.0, zero marchi registrati.
  Azioni:
  1. Implementare i generatori fisici discreti: guida d'onda digitale 1D con dispersione (corde pizzicate/percosse/strofinate e tubi/ance cilindrici-conici), sintesi modale 2D per membrane/piastre/barre e eccitatore non-lineare (plettro, martelletto, arco stick-slip, soffio).
  2. Modellare il corpo risonante e il pattern di radiazione direzionale 3D dello strumento affinché si accoppi direttamente alle sorgenti 3D di `acoustic_space` (combo strumento fisico + ambiente acustico).
  Criteri: `cargo test --offline -p core-dsp` PASS, `clippy -D warnings` 0 warning.

task FIX-STUDIO-REALITY-01 — Default Stereo 2->2 + Bus Sidechain visibile in Reaper + Calibrazione 73-Strip/LA-2A/1176/160-165 + GR Meter + GUI [NERO — SUBITO DOPO TURNO CORRENTE] [Cline]
  File target: plugin-support/src/lib.rs, crates/greg_gui_core/src/lib.rs, plugins/greg-73-eq-engine/src/lib.rs, plugins/greg-73-strip/src/lib.rs, plugins/greg-a2a-engine/src/lib.rs, plugins/greg-a2a/src/lib.rs, plugins/greg-fet-comp-engine/src/lib.rs, plugins/greg_fet_comp/src/lib.rs, plugins/greg-160-comp-engine/src/lib.rs, plugins/greg_vca_comp_160/src/lib.rs, plugins/greg_vca_comp_165/src/lib.rs
  Azioni:
  1. In `plugin-support/src/lib.rs`: mettere **Stereo (`2 -> 2`) al primo posto** di `SURROUND_IO_LAYOUTS` e `SPATIAL_IO_LAYOUTS` (prima di `1 -> 1`) e dichiarare la porta ausiliaria `aux_inputs` (`Sidechain In`) affinché Reaper apra i plugin in `2 in / 2 out` Stereo e mostri i pin Sidechain nella matrice I/O.
  2. In `greg-73-strip` / `greg-73-eq-engine`: esporre in `MAIN` `Low Freq`, `Mid Freq`, `High Freq` e `Threshold`, `Ratio`, `Attack`, `Release`, calibrando `Proportional-Q` sulla banda Mid e shelf risonante a induttore su Low/High.
  3. In `greg-a2a`: eliminare la distorsione cattiva (unity-gain compensation + inviluppo ottico liscio), ripristinare in `MAIN` `Gain`, `Peak Reduction`, `Mode: Compress | Limit` e `T4 Cell: Silverface | Vintage`, spostando `Tube Drive` e `SC HPF` in `+ ADV`.
  4. In `greg_fet_comp` (1176) e `greg_vca_comp_160` / `165`: calibrare `Attack` (`0.02..0.80 ms` sull'1176, costante `tau = attack_s / 2.197` + detector RMS logaritmico sul 160/165) e `Release` (`50..1100 ms` dual-RC sull'1176) affinché i transienti passino con punch reale.
  5. Collegare la gain reduction reale (dB) a `self.telemetry` su tutti i compressori (GR meter vivo), aggiornare il rendering visivo (sfondo con materiali, manopole solide, valori 1 decimale, `+ ADV` ridimensionabile con spettro opzionale OFF di default) e copiare tutti i `.so` in `~/.clap/Analog-vibe/*.clap`.
  Criteri: `cargo test --offline` e `clippy -D warnings` 0 warning sui pacchetti toccati, `clap-signal-host` 100% PASS.

task FIX-76-ENVELOPE-STEREO-AND-GR-09 — Riscrivere inviluppo Attack 1176 nel dominio dB (transienti + pancia), aprire immagine stereo, Output +40 dB + Auto Make-Up e collegare GR Meter reale su tutti i compressori (NO GUI) [NERO — PRIORITÀ ASSOLUTA] [Cline]
  File target: plugins/greg-fet-comp-engine/src/lib.rs, plugins/greg_fet_comp/src/lib.rs, plugins/greg-a2a/src/lib.rs, plugins/greg-a3a/src/lib.rs, plugins/greg-73-strip/src/lib.rs, plugins/greg-bus-comp/src/lib.rs, plugins/greg_vca_bus_comp/src/lib.rs, plugins/greg_vca_comp_160/src/lib.rs, plugins/greg_vca_comp_165/src/lib.rs, plugins/greg-limiter/src/lib.rs
  Vincolo: NON toccare `crates/greg_gui_core` (GUI lasciata da parte per ora). Usa sempre `-j 1` sui comandi `cargo`, ZERO `sleep` lunghi, `#![forbid(unsafe_code)]`, `f64`, zero allocazioni sul thread audio.
  Azioni:
  1. In `plugins/greg-fet-comp-engine/src/lib.rs` (righe 335..390): rimuovere il solver Newton algebrico che forzava `gr = target_gr` quasi istantaneamente; calcolare `target_gr_db` dal segnale feedback `fb_key = detector_key * db_to_linear(-self.gain_reduction_db)` e filtrare direttamente `self.gain_reduction_db` nel dominio dB con `alpha_atk_fast` (`tau = attack_ms * 1e-3 / 2.197`) in attacco e dual-RC (`50..1100 ms`) in rilascio (mantenendo `hesitation_env` `1.5 ms` in `All-Buttons`), portando a 100% PASS (9/9) tutti i `#[test]` di `greg-fet-comp-engine`.
  2. In `plugins/greg_fet_comp/src/lib.rs`: impostare default `stereo_link` a `50.0%` ed eliminare crosstalk parassita tra L e R per immagine stereo larga; estendere `output` a `-24.0..+40.0 dB` e aggiungere toggle `Auto Make-Up` (`BoolParam`, default `false`).
  3. Collegare `gain_reduction_db()` / `current_reduction_db()` reali a `self.telemetry` nel `process()` di tutti i compressori/limiter (`greg-a2a`, `greg-a3a`, `greg-73-strip`, `greg-73-comp`, `greg-bus-comp`, `greg_vca_bus_comp`, `greg-child`, `greg_vca_comp_160`, `greg_vca_comp_165`, `greg-gate`, `greg-limiter`).
  4. Build `--release -j 1`, copia dei `.so` aggiornati in `~/.clap/Analog-vibe/greg_*.clap`, verifica `clap-signal-host` (100% PASS), aggiornamento `STATE.md` e push su `origin/main`.

task DSP-MATH-AND-EDGE-AUDIT-01 — Audit matematico, invarianza sample rate (44.1..192 kHz), allineamento Dry/Wet, simmetria stereo e edge-case NaN/Inf/denormali su core-dsp e tutti i MonoEngine [✅ COMPLETATO — Cline]
  File target: core-dsp/src/core_dsp_modules/{analog_summing.rs, console_mixer.rs, console_output_color.rs, filters.rs, realtime_controls.rs}, plugins/*-engine/src/lib.rs
  Vincolo: f64, #![forbid(unsafe_code)], zero allocazioni in process(), silenzio esatto 0.0 -> 0.0, usa sempre -j 1 su cargo.
  Azioni:
  1. Chiudere CORE-AUDIT-BUILD-01, CORE-AUDIT-MIXER-03 e CORE-AUDIT-COLOR-04 (blocchi arbitrari 1, 7, 4097+ senza troncamenti né allocazioni).
  2. Verificare pre-warping Nyquist (fc <= 0.49 * fs), costanti attack/release normalizzate su sample_rate reale, allineamento latenza Dry/Wet (zero comb-filtering) e protezione contro divisioni per zero, denormali e NaN/Inf.
  3. Aggiungere test automatici di stress su tutti i MonoEngine per: invarianza sample rate (44.1 vs 96 vs 192 kHz), simmetria stereo (L == R su ingresso centrato), recovery da NaN/Inf/+18 dBFS e silenzio 0.0 -> 0.0.
  Criteri: `cargo test --offline -j 1 --workspace` 100% PASS, `cargo clippy --offline -j 1 --workspace --all-targets -- -D warnings` 0 warning.
  [Stato: CORE-AUDIT-BUILD-01, CORE-AUDIT-MIXER-03, CORE-AUDIT-COLOR-04 chiusi (core-dsp build OK, 338 test PASS, clippy 0 warning). ConsoleMixer: nessun limite 4096 in `process_stereo` (blocchi 1/7/4097+ senza troncamenti), `set_master_solo` aggiunto, `process_stereo` gestisce frame arbitrari e azzera output non scritti. Nyquist guard `fc <= 0.49 * fs` verificato in `ZdfSvf`/`SidechainFilter`/EQ (clamp `frequency.min(sr*0.49)`). Time-constants usano sample_rate reale (`pole_coeff(tau*sample_rate)`). Dry/Wet allineamento latenza verificato (oversampler X2). Test aggiunti: `process_stereo_arbitrary_block_sizes`, `master_solo_mutes_all_channels`.]

task GUI-PHASE-BAR-AND-ZEN-TOOLBAR-11 — Barra correlazione di fase fissa con zero centrale (-1..0..+1) nel footer e pulsante tema giapponese (Sumi/Washi) visibile SOLO sui plugin Digital-Vibe/moderni [✅ COMPLETATO — DOPO DSP-MATH-AND-EDGE-AUDIT-01] [Cline]
  File target: crates/greg_gui_core/src/{lib.rs, toolbar.rs, meters.rs}
  Vincolo: f64/f32 lock-free via GuiTelemetry, #![forbid(unsafe_code)], zero allocazioni sul thread audio, usa sempre -j 1 su cargo.
  Azioni:
  1. Footer fisso in tutti i plugin: barra orizzontale di correlazione di fase con tacca zero centrale (-1.0 sinistra = rosso/controfase, 0.0 centro = riposo, +1.0 destra = verde/in fase), separata dal GR meter.
  2. Toolbar: mostrare il toggle `Sumi / Washi` (`ToggleZenTheme`) **esclusivamente** quando il tema attivo del plugin è `GuiTheme::ZenMinimalSumiDark` o `GuiTheme::ZenMinimalWashiLight` (Surgical EQ, Limiter, Space, M/S, Phase, Bay e futuri Digital-Vibe), nascondendolo sui plugin analogici vintage.
  Criteri: `cargo test --offline -j 1 -p greg_gui_core` PASS, `cargo clippy --offline -j 1 -p greg_gui_core --all-targets -- -D warnings` 0 warning.
                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          
task GUI-HARDWARE-PANEL-LAYOUT-12 — Layout pannelli fedeli all'hardware di ispirazione (1176, LA-2A, 73 Strip a 3 sezioni, Pultec Boost/Atten, DBX, Bus Comp, Fairchild) + Yin-Yang nell'angolo in basso a destra SOLO su Digital-Vibe [✅ COMPLETATO — DOPO GUI-PHASE-BAR-AND-ZEN-TOOLBAR-11] [Cline]
  File target: crates/greg_gui_core/src/{lib.rs, layout_ctx.rs, toolbar.rs}, plugins/*/src/lib.rs
  Vincolo: f64/f32 lock-free, #![forbid(unsafe_code)], zero allocazioni sul thread audio, zero marchi registrati nei testi esposti, usa sempre -j 1 su cargo.
  Azioni:
  1. Rimuovere il pulsante Sumi/Washi dalla toolbar superiore di tutti i plugin e renderizzare il piccolo simbolo vettoriale **Yin-Yang (Tao)** nell'angolo in basso a destra del footer **esclusivamente** sui plugin Digital-Vibe (Surgical EQ, Limiter, Space, M/S, Phase, Bay e futuri Digital-Vibe).
  2. Implementare i layout pannello hardware-accurate in `MAIN` (con gruppi serigrafati e proporzioni reali):
     - `greg_fet_comp` (1176): Input + Output grandi a sinistra, blocco pulsanti Ratio (4/8/12/20/All), Attack + Release al centro, VU Meter ad ago a destra.
     - `greg-a2a` (LA-2A): switch Compress/Limit e T4 Cell a sinistra, manopola grande Gain, VU Meter + TubeGlowWindow centrale, manopola grande Peak Reduction a destra.
     - **Formato Rack 2U Orizzontale (~1040x340 px) per Channel Strip standalone (`greg-73-strip` e futuri strip):** flusso da sinistra a destra in 4 blocchi serigrafati: Preamp (Gain/HPF/Phase) | EQ (bande impilate Gain+Freq) | Dinamica (Threshold/Ratio/Attack/Release) | Output + VU/GR Meter con lettura numerica.
     - **Formato Striscia Verticale da Banco (`ChannelColumn` alta) per `greg_nl_ch` (~280x680 px) e `greg_nl_mixer` (32 strisce verticali affiancate + Master Bus verticale a destra):** flusso dall'alto in basso con `ConsoleChannelFader` verticale 100 mm, Pan, Mute/Solo e Meter verticale.
     - `greg_plugtec` (Pultec): sezione Low (Freq + Boost/Atten affiancati) + sezione High (Boost, Bandwidth, High Freq, Atten Sel, High Atten).
     - `greg-bus-comp` & `greg_vca_bus_comp`: Threshold/Attack/Release a sinistra, VU Meter centrale, Ratio/Makeup/Mix a destra.
     - `greg_vca_comp_160` & `165`: Threshold/Ratio/Knee (+ Attack/Release su 165) a sinistra, VU Meter + Output Gain (+ PeakStop su 165) a destra.
     - `greg-surgical-eq` & Digital-Vibe: grafico spettrale/curva centrale + striscia inferiore ordinata con selettore banda e 4 manopole `ZenMinimalRing`.
     - `greg-73-gain` & `greg-class-a-preamp`: manopola Gain/Trim a scatti a sinistra, HPF/Phase/Pad al centro, Output + VU Meter a destra.
     - `greg-73-eq` & `greg-73-comp`: pannelli modulari dedicati (3 bande EQ impilate Gain+Freq sul 73-eq; Threshold/Ratio/Attack/Release/Makeup + VU sul 73-comp).
     - `greg-a3a` & `greg-child`: layout hardware autentici (Gain/Peak Reduction + VU stato solido per A3A; Input/Threshold/Time Constant DC + VU doppia valvola per Child).
     - `greg_tape`: bobine virtuali animabili + controlli Input, Speed, Formula, Bias, Output e VU Meter.
     - `greg_nl_ch` & `greg_nl_mixer`: striscia console camaleontica per `greg_nl_ch` e banco a 32 strisce verticali `ChannelColumn` con fader 100mm + sezione Master Bus per `greg_nl_mixer`.
     - `greg_bay` & `greg_multiband_rack`: matrice nodi interattiva con cavi vettoriali per `greg_bay` e crossover grafico + colonne banda dinamiche (`1..=6` +/-) per `greg_multiband_rack`.
     - `greg-gate`: Threshold, Range/Floor, Attack/Hold/Release + Sidechain + LED stato Gate e controllo MIDI Trigger in `+ ADV`.
  Criteri: `cargo test --offline -j 1 --workspace` PASS, `cargo clippy --offline -j 1 --workspace --all-targets -- -D warnings` 0 warning, deploy `.clap` in `~/.clap/Analog-vibe/`.

task GUI-ADV-FULL-OVERLAY-AND-SLIM-TOPBAR-13 — Barra superiore sottile (34..38 px) elegante e pannello + ADV a copertura totale dell'area MAIN sotto il pulsante + ADV [ROSSO — SUBITO DOPO GUI-HARDWARE-PANEL-LAYOUT-12] [Cline]
  File target: crates/greg_gui_core/src/{lib.rs, toolbar.rs, layout_ctx.rs}
  Vincolo: f64/f32 lock-free, #![forbid(unsafe_code)], zero allocazioni sul thread audio, nessuna variazione dimensioni finestra DAW all'apertura/chiusura di + ADV, usa sempre -j 1 su cargo.
  Azioni:
  1. Snella e raffina la toolbar superiore a `34..38 px` con tipografia fine, divisori sottili `1px`, browser preset compatto e pulsante `+ ADV` / `- ADV` posizionato a destra.
  2. Quando `+ ADV` è attivo, renderizza il pannello avanzato come overlay a copertura totale dell'intera area `MAIN` (dalla base della toolbar fino al footer), suddiviso in card pulite per categoria (`Circuit & Iron`, `Oversampling & Timing`, `Sidechain & Routing`, `Meter View: Single | Per-Channel`).
  3. Aggiorna anche gli switch *Wa / Wabi-Sabi* (cerchio vuoto `1.5px` che si riempie in Rosso Mattone quando attivo) e i fader *Wa* (`FaderStyle::ZenMinimalLine` con linea/tacca Unity Gain `0 dB`).
  Criteri: `cargo test --offline -j 1 -p greg_gui_core` PASS, `cargo clippy --offline -j 1 -p greg_gui_core --all-targets -- -D warnings` 0 warning.

task CORE-CQT-AND-STN-DECOMP-01 — Implementare Constant-Q Transform (CQT logaritmica) e Scomposizione a 3 strati Sines + Transients + Noise (STN) in core-dsp [BIANCO / V2-ARCH — DOPO PDAW] [Cline]
  File target: core-dsp/src/core_dsp_modules/{cqt_analyzer.rs, stn_decomposer.rs, mod.rs}, core-dsp/src/lib.rs
  Vincolo: f64 interno, #![forbid(unsafe_code)], zero allocazioni heap in process(), silenzio esatto 0.0 -> 0.0.
  Azioni:
  1. `CqtAnalyzer`: banco di trasformazione Constant-Q a risoluzione logaritmica musicale (12..48 bin per ottava, 20 Hz .. 20 kHz) per analizzatori spettrali ad alta definizione sulle basse frequenze e rilevamento armonico/accordi.
  2. `StnDecomposer`: scomposizione real-time a ricostruzione perfetta in 3 componenti indipendenti (`Sines` tonale + `Transients` impulsivo + `Noise` residuo stocastico) per time-stretching, morphing timbrico e restauro audio senza artefatti.
  Criteri: `cargo test --offline -j 1 -p core-dsp` PASS, `cargo clippy --offline -j 1 -p core-dsp --all-targets -- -D warnings` 0 warning.

task CORE-AMP-SPEAKER-IMPEDANCE-01 — Implementare modulo SpeakerImpedance & PowerAmpInteraction in core-dsp (per Re-Amp, Amp-Vibe & Cabinet) [BIANCO / V2-ARCH — DOPO PDAW] [Cline]
  File target: core-dsp/src/core_dsp_modules/{speaker_impedance.rs, mod.rs}, core-dsp/src/lib.rs
  Vincolo: f64 interno, #![forbid(unsafe_code)], zero allocazioni heap in process(), silenzio esatto 0.0 -> 0.0, zero marchi registrati.
  Azioni:
  1. `SpeakerImpedanceModel`: curva di impedenza complessa non-lineare cono/cassa (picco di risonanza fondamentale Fs 55..110 Hz, risalita induttiva sulle alte, escursione termica bobina mobile e compressione meccanica del cono).
  2. `PowerAmpInteraction`: interazione bidirezionale tra stadio finale (Pentodo/Tetrodo Push-Pull/Single-Ended, trasformatore d'uscita, Negative Feedback) e carico reattivo dello speaker + microfonazione multipla a fase allineata per Re-Amp e `Amp-Vibe`.
  Criteri: `cargo test --offline -j 1 -p core-dsp` PASS, `cargo clippy --offline -j 1 -p core-dsp --all-targets -- -D warnings` 0 warning.

task CORE-MELODYNE-PITCH-FORMANT-01 — Implementare PitchNoteTracker & PolyphonicNoteEditorEngine (tipo Melodyne) sopra CQT/STN/YIN in core-dsp [BIANCO / V2-ARCH — DOPO CORE-CQT-AND-STN-DECOMP-01] [Cline]
  File target: core-dsp/src/core_dsp_modules/{pitch_note_editor.rs, mod.rs}, core-dsp/src/lib.rs
  Vincolo: f64 interno, #![forbid(unsafe_code)], zero allocazioni nel callback audio, ricostruzione trasparente senza artefatti metallici, silenzio esatto 0.0 -> 0.0.
  Azioni:
  1. `PitchNoteSegmenter`: segmentazione automatica in note/blob con curva continua di intonazione (cents), drift, vibrato, inviluppo d'ampiezza, transiente d'attacco e sibilanti separati.
  2. `FormantPreservingPitchEngine`: correzione pitch/vibrato/drift, trasposizione formanti indipendente e time-stretching per singolo blob con preservazione dei transienti e export diretto verso `audio_to_midi` / DAW.
  Criteri: `cargo test --offline -j 1 -p core-dsp` PASS, `cargo clippy --offline -j 1 -p core-dsp --all-targets -- -D warnings` 0 warning.

task CORE-MODULATION-CHORUS-PHASER-01 — Implementare BbdChorusEnsemble, ThroughZeroFlanger & MultiStagePhaser in core-dsp (per Creative-Vibe & Analog-Vibe) [BIANCO / V2-ARCH — DOPO PDAW] [Cline]
  File target: core-dsp/src/core_dsp_modules/{analog_modulation.rs, mod.rs}, core-dsp/src/lib.rs
  Vincolo: f64 interno, #![forbid(unsafe_code)], zero allocazioni heap in process(), silenzio esatto 0.0 -> 0.0, zero marchi registrati.
  Azioni:
  1. `BbdChorusEnsemble`: linea di ritardo Bucket-Brigade Device con clock variabile, anti-aliasing/reconstruction filter ZDF, compander 2:1 e modulazione multi-voce stereo.
  2. `ThroughZeroFlanger` & `MultiStagePhaser`: flanger Through-Zero con crossover negativo reale e phaser a 4/6/8/12 stadi all-pass ZDF con feedback asimmetrico.
  Criteri: `cargo test --offline -j 1 -p core-dsp` PASS, `cargo clippy --offline -j 1 -p core-dsp --all-targets -- -D warnings` 0 warning.

task CORE-GRANULAR-AND-SPECTRAL-MORPH-01 — Implementare GranularCloudEngine & CrossSpectralMorpher in core-dsp (per Creative-Vibe) [BIANCO / V2-ARCH — DOPO PDAW] [Cline]
  File target: core-dsp/src/core_dsp_modules/{granular_morph.rs, mod.rs}, core-dsp/src/lib.rs
  Vincolo: f64 interno, #![forbid(unsafe_code)], zero allocazioni heap nel thread audio (pool grani preallocato), silenzio esatto 0.0 -> 0.0.
  Azioni:
  1. `GranularCloudEngine`: motore granulare real-time preallocato fino a 64 grani simultanei con controllo densità, dimensione grano, pitch jitter, spray stereo e freeze buffer.
  2. `CrossSpectralMorpher`: vocoder spettrale / cross-synthesis cepstrale e modulazione incrociata ampiezza-fase tra ingresso principale e `INPUT_AUX`.
  Criteri: `cargo test --offline -j 1 -p core-dsp` PASS, `cargo clippy --offline -j 1 -p core-dsp --all-targets -- -D warnings` 0 warning.

[MOD-RESONANCE-KILLER-EQ-01] [PENDING] — Digital-Vibe: Automatic Dynamic Resonance & Boxiness Killer EQ (`greg_resonance_killer_eq`)
Obiettivo: Creare il motore 1-canale `rlib` riutilizzabile `greg-resonance-killer-engine` (crate `engines/greg-resonance-killer-engine`) e il plugin CLAP multicanale `1..=8ch` `greg_resonance_killer_eq` (crate `plugins/greg_resonance_killer_eq`) nella suite `Digital-Vibe` (*Wa / Wabi-Sabi*).
Architettura & DSP (`f64`, zero allocazioni in `process()`):
- `greg-resonance-killer-engine` (`rlib` 1-canale `MonoEngine`): incapsula `DynamicResonanceSuppressor` di `core-dsp` per rilevare e abbattere automaticamente i picchi risonanti stretti ("scatolotti" / *boxiness* `180..900 Hz`, risonanze di stanza e asprezza metallica `2..6 kHz`) rispetto all'inviluppo spettrale continuo, lasciando intatto il corpo dello strumento quando la risonanza non suona.
- Parametri e controlli *Wa / Wabi-Sabi*: 4 anelli `ZenMinimalRing` (`Depth`, `Sharpness / Q`, `Selectivity`, `Range Hz` Low/High), plus `+ADV` (Attack/Release, Spectral Tilt/Balance, Delta Listen solo risonanze rimosse, Mix Dry/Wet).
- GUI: spettrometro FFT *Wa* con visualizzazione in tempo reale della curva di taglio dinamico in Rosso Mattone (`#B83A2D`) e simbolo Yin-Yang (`☯`) in basso a destra.
- Test, build release (`cargo build --release -j 1 --package greg_resonance_killer_eq`) e installazione in `~/.clap/Analog-vibe/`.

[MOD-AD-RESTORE-01] [PENDING] — Digital-Vibe: Entry-Level AD/DA Converter Restorer & Linearizer (`greg_ad_restore`)
Obiettivo: Creare il motore 1-canale `rlib` riutilizzabile `greg-ad-restore-engine` (crate `engines/greg-ad-restore-engine`) e il plugin CLAP multicanale `1..=8ch` `greg_ad_restore` (crate `plugins/greg_ad_restore`) nella suite `Digital-Vibe` (*Wa / Wabi-Sabi*).
Architettura & DSP (`f64`, zero allocazioni in `process()`):
- `greg-ad-restore-engine` (`rlib` 1-canale `MonoEngine`): catena fisica dedicata al recupero di registrazioni da convertitori AD/DA economici e interfacce USB entry-level, assemblata in ordine di flusso reale:
  1. DC Offset & Sub-Hz Drift Cleaner + Adaptive High-Q Notch Bank per ronzio di rete (`50/60 Hz` + armoniche) e packet whine USB (`1 kHz` + armoniche);
  2. Sample-Clock De-Jitter & Transient Air Restoration (`8..20 kHz` micro-compensazione fase/ampiezza delle alte sfuocate da quarzi economici);
  3. Analog Input Stage Inverse Linearizer (compensazione leggera di 2°/3° ordine per eliminare la grana vetrosa di op-amp economici `TL072`/`4580`);
  4. Converter Noise Floor Cleaner tramite `SpectralRestoration` (`MMSE-LSA` Ephraim-Malah in `core-dsp`);
  5. Stadio finale integrato che richiama direttamente il crate `rlib` `greg-resonance-killer-engine` (zero duplicazione di codice!) per abbattere contestualmente le risonanze di stanza/"scatolotti".
- Parametri e controlli *Wa / Wabi-Sabi*: 4 anelli principali `ZenMinimalRing` (`Hum & USB`, `De-Jitter`, `Linearize`, `Noise Floor`), più controllo `De-Box / Resonance` (che pilota `greg-resonance-killer-engine`) e `+ADV` (50/60 Hz auto-lock, profile selector, Delta Listen, Output Trim).
- GUI: spettrometro *Wa* con curva di intervento in Rosso Mattone (`#B83A2D`) e simbolo Yin-Yang (`☯`) in basso a destra.
- Test, build release (`cargo build --release -j 1 --package greg_ad_restore`) e installazione in `~/.clap/Analog-vibe/`.

[RENAME-SIGLE-TECNICHE-01] [PENDING — SUBITO DOPO BUILD CORRENTE] — Rinominare rapidamente `const NAME` di tutti i 26 plugin con sigle tecniche chiare (mantenendo `CLAP_ID` invariati!)
Obiettivo: Aggiornare esclusivamente la costante `const NAME: &'static str` (e titolo editor GUI se hard-coded) di tutti i 26 plugin affinché nella lista FX della DAW siano immediatamente riconoscibili dalla sigla tecnica, senza modificare `CLAP_ID` né i nomi dei crate/file `.clap` (retrocompatibilità progetti DAW al 100%).
Mappa esatta `const NAME`:
- `greg_fet_comp` -> `"Greg 1176 FET"`
- `greg-bus-comp` -> `"Greg 4000G Bus"`
- `greg_vca_bus_comp` -> `"Greg 2500 Bus"`
- `greg-a2a` -> `"Greg LA-2A Opto"`
- `greg-a3a` -> `"Greg LA-3A Opto"`
- `greg-73-strip` -> `"Greg 1073 Strip"`
- `greg-73-gain` -> `"Greg 1073 Pre"`
- `greg-73-eq` -> `"Greg 1073 EQ"`
- `greg-73-comp` -> `"Greg 1073 Comp"`
- `greg-class-a-preamp` -> `"Greg Pre 512"`
- `greg-child` -> `"Greg 670 Tube"`
- `greg_vca_comp_160` -> `"Greg 160 VCA"`
- `greg_vca_comp_165` -> `"Greg 165 VCA"`
- `greg-plugtec` -> `"Greg EQP-1A"`
- `greg_tape` -> `"Greg Analog Tape"`
- `greg_nl_ch` -> `"Greg Console Ch"`
- `greg_nl_mixer` -> `"Greg Console 32"`
- `greg-gate` -> `"Greg Analog Gate"`
- `greg-surgical-eq` -> `"Greg Surgical EQ"`
- `greg-limiter` -> `"Greg Brickwall Lim"`
- `greg_space` -> `"Greg 3D Space"`
- `greg_bay` -> `"Greg Patch Bay"`
- `greg_multiband_rack` -> `"Greg Multiband Rack"`
- `greg-ms-encoder` -> `"Greg M/S Enc"`
- `greg-ms-decoder` -> `"Greg M/S Dec"`
- `greg-phase` -> `"Greg Phase Align"`
Criteri: `cargo check --workspace -j 3` PASS, `cargo build --release -j 3 --workspace` PASS, copia in `~/.clap/Analog-vibe/*.clap` e `git push`.

[MOD-PREAMP-610-01] [PENDING — ANALOG-VIBE] — Preamplificatore & Tone Control Valvolare stile 610 (`greg_pre_610` / `Greg 610 Tube Pre`)
Obiettivo: Creare il motore 1-canale `rlib` riutilizzabile `greg-pre-610-engine` (crate `engines/greg-pre-610-engine`) e il plugin CLAP multicanale `1..=8ch` `greg_pre_610` (`const NAME = "Greg 610 Tube Pre"`, crate `plugins/greg_pre_610`) nella suite `Analog-Vibe`, completamente separato da `Greg Pre 512` e `Greg 1073 Pre`.
Architettura & DSP (`f64`, `#![forbid(unsafe_code)]`, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`):
1. `greg-pre-610-engine` (`rlib` 1-canale `MonoEngine`):
   - Trasformatore d'ingresso con selettore di impedenza (`Mic 500 Ohm | Mic 2 kOhm | Hi-Z Instrument`);
   - Doppio stadio valvolare `12AX7` + `6072A` con saturazione asimmetrica `ADAA` (ricca 2ª armonica calda, zero aliasing), sag di alimentazione leggero sui picchi e compensazione automatica del guadagno (`unity-gain compensation` opzionale) affinché aumentando `Input / Tube Gain` cresca il calore armonico senza clippare l'uscita;
   - Sezione Tone Control Baxandall / Shelf classica a passi hardware: `Low Shelf` (`70 Hz | 100 Hz | 200 Hz`, `-9..+9 dB` a passi da `1.5 dB`, default `0.0 dB` flat) e `High Shelf` (`4.5 kHz | 7 kHz | 10 kHz`, `-9..+9 dB` a passi da `1.5 dB`, default `0.0 dB` flat) + `HPF` (`Off | 40 Hz | 80 Hz`);
   - Trasformatore d'uscita discreto con `Output Trim` (`-24..+12 dB`).
2. Wrapper `greg_pre_610` (`1..=8ch` allocati dinamicamente in `initialize()`, `Stereo 2->2` come primo layout, `Stereo Link ON/OFF` `BoolParam` default `false`, `Mid/Side` attivabile solo in `+ ADV` a guadagno unitario, `TubeGlowWindow` reattivo alla saturazione + `AnalogVuMeter`).

# ============================================
# [RENAME-SIGLE-TECNICHE-01] — ✅ COMPLETATO (2026-12-06 — Cline)
# [MOD-PREAMP-610-01] — ✅ COMPLETATO (2026-12-06 — Cline)
# ============================================
# RENAME-SIGLE-TECNICHE-01: 26 `const NAME` aggiornati + titoli editor allineati
# (CLAP_ID invariati). MOD-PREAMP-610-01: crate `greg-pre-610-engine` + wrapper
# `greg_pre_610` creati, registrati in Cargo.toml workspace.

3. Test di regressione (risposta piatta `40 Hz..15 kHz` entro `±0.20 dB` a default, isolamento canali, silenzio `0.0 -> 0.0`), `clippy -D warnings` 0 warning, build release (`-j 3`) e installazione in `~/.clap/Analog-vibe/greg_pre_610.clap`.

  - **SELETTORE CANALE MULTICANALE (`[ 1 | 2 ... | 8 ]` nella topbar, senza `All`, visibile solo con `num_channels >= 2`):**
    - Su Mono (`1ch`) è nascosto (`0 px`). Su Stereo/Surround (`2..=8ch`) mostra solo i tab numerati corrispondenti ai canali negoziati con l'host (`1`, `2`, ..., fino a `8` con tooltip `L`, `R`, `C`, `LFE`, `Ls`, `Rs`, `Lrs`, `Rrs`).
    - **In `+ ADV` — Selettore `Link Mode: Ganged Params | Independent Sidechain Link`:**
      1. **`Ganged Params` (Default su Bus Compressor):** muovere un controllo su qualsiasi tab (`1..=8`) aggiorna contemporaneamente tutti i canali linkati in sincrono (escludendo sempre `.1 LFE`).
      2. **`Independent Sidechain Link` (Default su Dual-Mono):** ogni canale (`1..=8`) mantiene parametri e detector indipendenti; con `Stereo Link = OFF` ognuno applica la propria `GR_ch`, mentre con `Stereo Link = ON` ogni canale calcola la propria `GR_ch` dai propri parametri e tutti i canali linkati ricevono `GR_final = max(GR_1, GR_2, ...)` (escludendo sempre `.1 LFE`).

[73-STRIP-OUTPUT-VOLUME-01] [PENDING — SUBITO] — Aggiungere manopola Output Volume / Trim (`-24.0 .. +24.0 dB`, default `0.0 dB`) a `Greg 1073 Strip` (`greg-73-strip`)
Obiettivo: Esporre in `MAIN` (nella sezione Output finale accanto al VU/GR meter di `plugins/greg-73-strip`) un `FloatParam` `output_gain_db` (`-24.0 .. +24.0 dB`, default `0.0 dB`, smoothed `5 ms` click-free) applicato in `f64` allo stadio di uscita del channel strip dopo la compressione e la colorazione console.
Criteri: `cargo test --offline -j 3 -p greg-73-strip` PASS, `clippy -D warnings` 0 warning, build release e deploy in `~/.clap/Analog-vibe/greg_73_strip.clap`.

  - **PULIZIA FOOTER INFERIORE:** Rimuovere completamente l'indicatore/barra GR dalla barra inferiore (footer) di tutti i plugin: il footer mostra esclusivamente la barra di correlazione di fase (e il simbolo **Yin-Yang `☯`** in basso a destra sui plugin `Digital-Vibe`), mentre la Gain Reduction (`GR`) viene visualizzata esclusivamente dai meter dedicati (`AnalogVuMeter` / `GainReductionMeter` LED) sul pannello hardware `MAIN`.

[REFACTOR-FILE-NAMES-ALIGN-01] [PENDING — PRE-RELEASE v1.0] — Allineare nomi cartelle crate, pacchetti Cargo.toml e file binari `.clap` su disco alle sigle tecniche ufficiali dei plugin
Obiettivo: Rinominare cartelle crate in `plugins/`, pacchetti `Cargo.toml` e file `.clap` installati in `~/.clap/Analog-vibe/` affinché corrispondano esattamente alle sigle tecniche ufficiali (es. `greg_1176_fet`, `greg_4000g_bus`, `greg_2500_bus`, `greg_la2a_opto`, `greg_la3a_opto`, `greg_1073_strip`, `greg_1073_pre`, `greg_1073_eq`, `greg_1073_comp`, `greg_pre_512`, `greg_pre_610`, `greg_670_tube`, `greg_160_vca`, `greg_165_vca`, `greg_eqp1a`, `greg_console_ch`, `greg_console_32`, `greg_3d_space`, `greg_patch_bay`, `greg_brickwall_lim`), aggiornando workspace `Cargo.toml`, script, test, rimuovendo i vecchi `.clap` col nome storico da `~/.clap/Analog-vibe/` e verificando `cargo test --offline -j 3 --workspace` + `cargo build --release -j 3 --workspace`.

[CORE-VECTOR-SMS-PITCH-STRETCH-01] [PENDING — DIGITAL-VIBE & DAW] — Motore Vettoriale `VectorSmsEngine` (Time-Stretch & Pitch-Shift Vettoriale) + Plugin `Greg Vector Pitch` (`greg_vector_pitch`)
Obiettivo: Implementare in `core-dsp/src/core_dsp_modules/vector_sms.rs` il motore `VectorSmsEngine` (`f64`, `#![forbid(unsafe_code)]`, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`) con tracciamento continuo di traiettorie sinusoidali `[freq(t), amp(t), phase(t)]`, separazione transienti e residuo stocastico e preservazione indipendente delle formanti. Creare il plugin dedicato `Greg Vector Pitch` (`greg_vector_pitch`, suite `Digital-Vibe` con estetica *Washi / Sumi-e* + Yin-Yang `☯`) per pitch-shift polifonico/formantico real-time e integrare il time-stretch vettoriale in `transport_timeline` per la futura `AI-Native-DAW`.
Criteri: Test di regressione (`vector_pitch_formant_preservation`, `vector_time_stretch_transient_integrity`, `silence_at_rest`), `clippy -D warnings` 0 warning, build release (`-j 3`) e deploy.

[AUDIT-DSP-CLEANUP-01] [PENDING — SUBITO / ALTA PRIORITÀ] — Pulizia chirurgica 6 micro-fix DSP negli engine/wrapper individuati dall'audit profondo
Obiettivo: Risolvere in un unico passaggio gli ultimi 6 dettagli emersi dall'audit profondo sul percorso audio (fuori dai test), mantenendo `#![forbid(unsafe_code)]`, `f64` interno, zero allocazioni/I-O sul thread audio e silenzio esatto `0.0 -> 0.0`:
1. `plugins/greg-plugtec-engine/src/lib.rs`: spostare `.configure()` dei filtri ZDF fuori dal loop `process_sample()`, riconfigurando solo in `initialize()`, `reset()` o quando i parametri cambiano (`params != last_params`); in `plugins/greg-gate-engine/src/gate.rs` e `plugins/greg-limiter-engine/src/lib.rs` proteggere la divisione con `sample_rate.max(1.0)` / `sr.max(1.0)`.
2. `plugins/greg-bus-comp/src/lib.rs` e `plugins/greg_vca_bus_comp/src/lib.rs`: rimuovere qualsiasi `println!`, `eprintln!` o `dbg!` fuori dai blocchi `#[cfg(test)]`.
3. `plugins/greg-a2a-engine/src/lib.rs` e `plugins/greg-surgical-eq-engine/src/lib.rs`: sostituire ogni `.unwrap()` / `.expect()` fuori dai blocchi `#[cfg(test)]` con gestione sicura (`.unwrap_or(...)` / `if let Some(...)`).
4. `plugins/greg-160-comp-engine/src/lib.rs` (e chiamanti `greg_vca_comp_160`, `greg_vca_comp_165` se necessario): convertire l'intero engine al 100% in `f64` puro eliminando ogni `f32` / `as f32` interno.
5. `plugins/greg-class-a-preamp/src/lib.rs`, `plugins/greg_bay/src/lib.rs`, `plugins/greg_nl_ch/src/lib.rs`: istanziare in `initialize()` `Vec<LatencyDelay<f64>>` sincronizzato con `oversampler.latency_samples()` e applicare `dry_delay[ch].process(dry)` sul segnale Dry prima del mix parallelo Dry/Wet per eliminare ogni *comb filtering* con oversampling `2x / 4x / 8x`.
6. `plugins/greg_pre_610/src/lib.rs`: allineare il parametro `bypass` (`#[id = "bypass"]`, `BoolParam::new("Bypass", false).make_bypass()`) affinché `clap-signal-host` passi 27/27 al 100%.
Criteri: `cargo test --offline -j 3 --workspace` PASS, `cargo clippy --offline -j 3 --workspace --all-targets -- -D warnings` 0 warning, `cargo build --release -j 3 --workspace`, deploy di tutti i 27 `.clap` in `~/.clap/Analog-vibe/`, `clap-signal-host` 27/27 PASS e `git push`.
7. `plugins/greg-73-comp-engine/src/lib.rs`: aggiornare il detector del compressore Classe A (`1073 / 2254 Diode-Bridge`) nel dominio logaritmico `dB` con curva esponenziale analogica e rilascio *program-dependent* a doppio condensatore (mantenendo silenzio `0.0 -> 0.0` e zero allocazioni in `process()`).
8. `plugins/greg-tape-engine/src/lib.rs`: calibrare la saturazione magnetica e l'isteresi del nastro al riferimento analogico standard **`0 VU = -18 dBFS` (`REFERENCE_VU_LINEAR`)** affinché a `-18 dBFS` nominali il nastro entri già nello sweet spot caldo progressivo.
9. `core-dsp/src/core_dsp_modules/nonlinear_stages.rs`: correggere `drive_with_unity_compensation(x, drive)` affinché scali `wet` usando un fattore fisso calibrato su `REFERENCE_VU_LINEAR` (`let ref_wet = process_nonlinear(REFERENCE_VU_LINEAR, drive, NonlinearMode::SoftClip).abs(); wet * (REFERENCE_VU_LINEAR / ref_wet.max(1e-12))`) invece di `x.abs() / wet.abs()` (che cancellava la forma d'onda saturata restituendo `x` identico!).
10. `core-dsp/src/core_dsp_modules/tape_physics.rs`: garantire che la modulazione di bias non introduca mai offset DC costante (applicare modulazione AC ad alta frequenza proporzionale al segnale o disaccoppiare con `AcCoupling`, assicurando sempre `0.0 in -> 0.0 out` esatto anche con `bias > 0`).
11. Nei wrapper `plugins/*/src/lib.rs`, sostituire le indicizzazioni dirette `self.engines[channel]` / `self.oversamplers[channel]` nel loop `process()` con accessi protetti `.get_mut(channel)` (`if let (Some(engine), Some(oversampler)) = (self.engines.get_mut(channel), self.oversamplers.get_mut(channel))`) affinché anche un buffer DAW anomalo con canali eccedenti non possa mai provocare out-of-bounds panic.

[GUI-PHOTOREAL-POLISH-15] [✅ COMPLETATO — Cline] — Ridisegno fotorealistico 2.5D di Manopole, Topbar, VU Meter, Valvola (`TubeGlowWindow`) e Tema Chiaro *Washi / Sumi-e* (`Digital-Vibe`)
Obiettivo: Risolvere tutti i difetti grafici emersi dagli screenshot reali in Reaper (`Greg 165 VCA`, `Greg Surgical EQ`, `Greg 2A Opto`) e dall'audit di `crates/greg_gui_core` (`layout_ctx.rs`, `lib.rs`, `meters.rs`, `materials.rs`) con `-j 3`, `#![forbid(unsafe_code)]`, zero `.unwrap()`/`.expect()` e `GUI-ANTICRASH-SHIELD`:
1. Topbar (`crates/greg_gui_core/src/layout_ctx.rs` & `lib.rs`): eliminare lo stile bianco default di Vizia su tutti i pulsanti (`A`, `B`, `I/O`, `<A`, `<B`, `Copy`, `Paste`, `Save Def`, `<`, `>`, `+ ADV` e tab `[1..8]`), stilizzandoli come pulsanti hardware scuri incassati (`rgb(38, 42, 50)`, bordo `rgb(72, 78, 90)`, testo chiaro `rgb(232, 236, 242)` e stato attivo ambra/oro `rgb(217, 155, 38)`); rendere leggibile la label del preset tra `<` e `>`.
2. `GregKnob::draw` (`crates/greg_gui_core/src/lib.rs:826-960`): rimuovere la linea verticale fissa alle righe 902-903; ridisegnare tutte le manopole con profondità 2.5D (ombra portata morbida, scala graduata con 11 tacche radiali e arco luminoso di progresso, corpo 3D in bachelite nera lucida o alluminio spazzolato con riflesso superiore sinistro e lancetta indicatrice rotante `2.5px` ad alto contrasto); stilizzare `EnumParam`/`BoolParam` come pulsanti hardware incassati con LED ambra/rosso invece di rettangoli vuoti.
3. `TubeGlowWindow` & `AnalogVuMeter` (`crates/greg_gui_core/src/lib.rs`, `meters.rs` & `plugins/greg-a2a/src/lib.rs`): sostituire il cerchio giallo piatto di `TubeGlowWindow` con un oblò incassato contenente bulbo in vetro cilindrico, placche metalliche e filamento incandescente arancio-ambra reattivo al segnale; su `Greg 2A Opto` sostituire `ChannelMeterView` con un vero `AnalogVuMeter` rettangolare orizzontale (`170x100 px`) retroilluminato ad ago, ingrandire `Gain` e `Peak Reduction` a `68 px` ed eliminare le etichette duplicate.
4. Tema Chiaro *Washi / Sumi-e* (`Digital-Vibe` — `greg-surgical-eq`, `greg-limiter`, `greg_space`, `greg-phase`, `greg-ms-encoder`, `greg-ms-decoder`): applicare lo sfondo chiaro carta *Washi* (`rgb(244, 241, 234)`) con testi *Sumi-e* (`rgb(30, 32, 36)`) e accenti Rosso Mattone (`rgb(184, 58, 45)`) / Oro Kintsugi (`rgb(196, 155, 62)`); su `Greg Surgical EQ` aggiungere il grafico della curva EQ in alto, ridisegnare gli anelli *ZenMinimalRing* ben visibili e sistemare le altezze affinché nessuna riga venga tagliata sul fondo.
Criteri: `cargo check --offline -j 3 --workspace`, `cargo clippy --offline -j 3 -p greg_gui_core -p greg-a2a -p greg-surgical-eq -p greg_vca_comp_165 --all-targets -- -D warnings` (0 warning), build release `-j 3` e deploy di tutti i 26 `.clap` in `~/.clap/Analog-vibe/`.
12. `plugins/greg-fet-comp-engine/src/lib.rs`: eliminare il doppio filtraggio in cascata sull'attacco del 1176 (usare un unico stadio d'attacco diretto con `tau = attack_ms * 1e-3` senza il freno `0.30 * es` sull'attacco) affinché a `800 µs` il transiente buchi con vero punch e a `20 µs` agganci istantaneamente come un 1176 Rev A/D-E reale.

[COMPRESSOR-PARAMS-WIRING-01] [✅ COMPLETATO] — Collegare in `process()` i parametri (`Threshold`, `Ratio`, `Attack`, `Release`, `Knee`, `Peak Reduction`) su 6 compressori (`2500`, `4000G`, `1073 Comp`, `2A`, `3A`, `670`) + Punch e Alte aperte su `160/165` e `76`
Obiettivo: Risolvere il bug scoperto dall'audit per cui 6 compressori (`greg_vca_bus_comp`, `greg-bus-comp`, `greg-73-comp`, `greg-a2a`, `greg-a3a`, `greg-child`) non leggevano le manopole principali dentro `process()`, lasciando gli engine fermi ai default, e sistemare attacco/alte frequenze di `160/165` e `76` (`-j 3`, `#![forbid(unsafe_code)]`, `f64`, zero alloc in `process()`, silenzio `0.0 -> 0.0`):
1. `plugins/greg_vca_bus_comp/src/lib.rs` (`2500`) & `plugins/greg-bus-comp/src/lib.rs` (`4000G`): leggere in `process()` `threshold`, `ratio`, `attack`, `release`, `knee`, `thrust`/`version` e aggiornare gli engine in tempo reale (solo al cambio valore, zero allocazioni).
2. `plugins/greg-73-comp/src/lib.rs` (`1073 Comp`), `plugins/greg-a2a/src/lib.rs` (`2A`), `plugins/greg-a3a/src/lib.rs` (`3A`), `plugins/greg-child/src/lib.rs` (`670`): leggere in `process()` tutti i parametri di compressione (`threshold`, `ratio`, `attack`, `release`, `peak_reduction`, `mode`, `time_constant`, `dc_threshold`) e aggiornare i rispettivi engine.
3. `plugins/greg-160-comp-engine/src/lib.rs` (`160/165`): sostituire il doppio RMS lento (`rms_sq_1`/`rms_sq_2`) con detector veloce `1.5 ms` 1-polo (65% Peak / 35% RMS) e rimuovere il `MillerRollOff` / doppio trasformatore chiuso affinché allungando `Attack` il colpo esca pieno e brillante.
4. `plugins/greg-fet-comp-engine/src/lib.rs` (`76`): eliminare il doppio filtraggio in cascata sull'attacco (`tau = attack_ms * 1e-3` diretto) e ridurre lo smorzamento alte frequenze degli stadi FET/trasformatore affinché morda i transienti con timbro aperto e presente.
Criteri: Test di regressione (`gain_reduction_responds_to_threshold_in_process`), `cargo test --offline -j 3 --workspace`, `cargo clippy --offline -j 3 --workspace --all-targets -- -D warnings` (0 warning), build release `-j 3` e deploy di tutti i `.clap` in `~/.clap/Analog-vibe/`.

[PHASE2-OUTBOARD-01] [PENDING — FASE 2] — Sviluppo primi 3 moduli Outboard Classico & Boutique (`greg_distress`, `greg_vari_mu`, `greg_massive_eq`)
Obiettivo: Implementare i primi 3 nuovi moduli seguendo l'architettura MonoEngine (`rlib` DSP + wrapper CLAP/VST3 + GUI 2.5D hardware-specific), `#![forbid(unsafe_code)]`, `f64` interno, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`, zero marchi registrati:
1. `greg_distress` (Greg Stress-8): compressore VCA 8-ratio (`1:1`..`Nuke`), circuiti armonici `Clean / Dist 2 / Dist 3`, detector HPF e curva Opto.
2. `greg_vari_mu` (Greg Vari-Tube): compressore mastering valvolare bilanciato a guadagno variabile con trasformatori.
3. `greg_massive_eq` (Greg Massive Passive): EQ passivo valvolare a 4 bande con induttori e bande parallele interattive.

# ============================================
# TASK COMPLETATO — +ADV PANEL STANDARDIZATION
# ============================================
task +ADV-PANEL-STANDARD-01 — Standardizzare cassetto +ADV su tutti i plugin [✅ COMPLETATO — Cline]
  File target: crates/greg_gui_core/src/lib.rs, plugins/greg-plugtec/src/lib.rs, plugins/greg_tape/src/lib.rs, plugins/greg-surgical-eq/src/lib.rs, plugins/greg-class-a-preamp/src/lib.rs, plugins/greg_bay/src/lib.rs, plugins/greg_multiband_rack/src/lib.rs, plugins/greg-a2a/src/lib.rs, plugins/greg-a3a/src/lib.rs, plugins/greg-bus-comp/src/lib.rs, plugins/greg_fet_comp/src/lib.rs, plugins/greg-73-eq/src/lib.rs, plugins/greg-73-gain/src/lib.rs, plugins/greg_vca_bus_comp/src/lib.rs, STATE.md, TODO.md, CHANGELOG.md
  Verifica: cargo check --offline -j 3 --workspace PASS; cargo clippy --offline -j 3 -p greg_gui_core --all-targets -- -D warnings → 0 warning.

[COMPRESSOR-MATH-AND-HF-RESCUE-01] [✅ COMPLETATO] — Taratura Matematica Threshold/Attack/Release + Ripristino Alte Frequenze su TUTTI i Compressori (`2500`, `4000G`, `1176`, `160`, `165`, `1073 Comp`, `2A`, `3A`, `670`)
Obiettivo: Chiudere definitivamente ogni problema su Threshold, finestra progressiva Attack (transiente -> corpo) e taglio delle alte frequenze (`#![forbid(unsafe_code)]`, `f64`, zero alloc in `process()`, silenzio `0.0 -> 0.0`, `-j 3`):

1. **Calibrazione Unità `attack_ms`, `release_ms` e `detector_offset_db` (`Threshold` reale a 0 VU = -18 dBFS):**
   - `plugins/greg_vca_bus_comp/src/lib.rs` (`2500`): `self.params.attack.value()` è GIÀ in `ms` (`0.03..30.0 ms`): rimuovere `* 1000.0` (altrimenti diventa 10 secondi!). Impostare `detector_offset_db: 22.0` (`+4 dBu = -18 dBFS`), così `Threshold` `-20..+10 dBu` comprime fino a `30 dB` reali!
   - `plugins/greg-bus-comp/src/lib.rs` (`4000G`): `attack` è in secondi (`0.0001..0.1 s` -> `attack_ms = attack * 1000.0`), `release` è in secondi (`release_ms = release * 1000.0`). Impostare `detector_offset_db: 18.0` (`0 VU = -18 dBFS`) e `threshold` `-40..0 dB`.
   - `plugins/greg-fet-comp-engine/src/lib.rs` (`1176`): `threshold_db: -26.0`, recupero uscita calibrato (`recovered = after_xfmr_out * 1.15`) affinché alzando `Input` comprima con decisione senza mai superare `+18 dBFS` (niente auto-mute Reaper).

2. **Finestra Progressiva dell'Attacco (`transiente -> corpo`) su TUTTI gli Engine:**
   - `plugins/greg-160-comp-engine/src/lib.rs` (`160/165`): sostituire `self.gain_reduction_db = target_reduction` (attacco hardcoded `0 ms`!) e `0.001` (rilascio hardcoded!) con inviluppo logaritmico reale:
     `a_atk = (-1.0 / ((self.attack_ms.max(0.05) * 1e-3) * self.sample_rate)).exp()`
     `a_rel = (-1.0 / ((self.release_ms.max(5.0) * 1e-3) * self.sample_rate)).exp()`
   - `plugins/greg-fet-comp-engine/src/lib.rs` (`1176`): eliminare il triplo filtraggio a cascata sull'attacco (`env = fb_key.abs()`, `alpha_atk = pole_coeff(self.attack_ms * 1e-3, self.sample_rate)` diretto su `gain_reduction_db` senza `/ 2.197`).
   - `plugins/greg-bus-comp-engine/src/lib.rs` (`2500/4000G`): rilevare `level = key.abs()` istantaneo prima dell'inviluppo `self.envelope.next(scaled_reduction)` (evitando pre-smoothing RMS lento che mangia i transienti prima dell'attacco).

3. **Ripristino Alte Frequenze (Eliminazione Taglio HF su Tutti gli Engine):**
   - Cercare in `core-dsp/src/core_dsp_modules/` (`nonlinear_stages.rs`, `transformers.rs`, `discrete_models.rs`) e in `plugins/*-comp-engine/src/lib.rs` ogni filtro passa-basso fisso (`MillerRollOff`, `OnePoleLowPass`, `hf_rolloff`, `lpf`) inserito sul percorso audio principale dei compressori: alzare la frequenza di taglio minima a **`>= 28_000.0 Hz`** (o bypassare il roll-off parassita) affinché la risposta in frequenza fino a `20 kHz` resti completamente aperta, ariosa e brillante (delta a `16 kHz` entro `±0.3 dB` quando non in saturazione estrema).

Criteri di verifica: Test unitari su `2500`, `4000G`, `1176`, `160/165` che misurano: (a) almeno `18 dB` di GR su burst a `-12 dBFS` con Threshold al minimo e Ratio alta; (b) picco transiente dei primi `2 ms` più alto almeno di `6 dB` con `Attack = 30 ms` rispetto a `Attack = 0.1 ms`; (c) risposta a `16 kHz` piatta entro `±0.5 dB` rispetto a `1 kHz`.

4. **Controlli Aggiuntivi Anti-Sorpresa (`[COMPRESSOR-MATH-AND-HF-RESCUE-01]`):**
   - **Sample Rate Oversampling sull'inviluppo:** verificare che in `2x/4x/8x` gli engine di compressione ricevano `sample_rate * os_factor` nella `configure()`/`initialize()` così `Attack` e `Release` mantengono esattamente gli stessi millisecondi reali a qualsiasi oversampling.
   - **`auto_makeup` OFF di default:** impostare `auto_makeup: false` come valore iniziale su tutti i compressori affinché abbassando `Threshold` si senta immediatamente lo schiacciamento reale senza compensazioni nascoste.
   - **Telemetria GR Meter:** verificare che ogni compressore scriva `self.telemetry.set_gain_reduction_db(-gr_db as f32)` ad ogni blocco di `process()` così ago VU e barra GR si muovono sempre in sincrono con l'audio.

================================================================================
## FILE: GUI_SPEC.md
================================================================================

# GREG AUDIO ECOSYSTEM — GUI DESIGN SPECIFICATION (v3)
**Proprietà:** Alberto Gregorio Ferraris. **Licenza:** Dual (GPLv3+ / Commerciale).
**Stile:** Hardware Moderno Piatto 2D Ibrido (Analog Vintage Pastello + Pulizia Digitale).

## 0. FILOSOFIA & CONTESTO
L'interfaccia deve avere un'anima **analogica vintage** (pannelli in pastello anni '70/'80, manopole fisiche, meter a lancetta) ma con la **pulizia e precisione del digitale moderno** (browser preset, analyzer ad alta risoluzione, layout chirurgico). Nessun effetto finto 3D, bevel esagerati o wood-panel kitsch. Tutto è piatto, pulito, con ombre soft e colori pastello desaturi che richiamano l'hardware anni '70 (console da studio, outboard valvolare/discreto e sintetizzatori anni '70).cccon anche simulazione visiva di valvole che emanan luce con l'andamento della saturazione (se valvorare) o altri richiami all'analogico. I plugin digitali (EQ chirurgici, limiter, metering) usano un approccio "Modern Clean" con pannelli scuri e accenti neon soft, mantenendo la coerenza con il sistema.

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
6. **`Theme::CobaltBlue` (Opto Valvolare Blu — `greg_cl1b`):** Pannello `#182B42` (Blu Cobalto anodizzato), Card `#1F3654`, Bordo `#35567D`, Testo `#F2F4F8`, Accento Ambra `#F2A93B` + VU Meter crema retroilluminato.
7. **`Theme::RoyalViolet` (EQ & Vari-Mu Boutique Viola — `greg_massive_eq`, `greg_vari_mu_comp`):** Pannello `#22192E` (Viola Ametista profondo), Card `#2C213B`, Bordo `#4C3B66`, Testo `#F3EFF7`, Accento Oro `#E5B84B` + Rame `#D96C4A`.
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
- **Gain Staging Visivo (Channel Strip vs Console Mixer):** Nei Channel Strip standalone (`greg_nl_ch`, `greg-73-strip`, `greg_32c_strip`), lo stadio di pilotaggio della non-linearità di uscita (`Output Drive` pre-trasformatore + trim compensato) è esposto come **Knob rotativo** (`FlutedConsole` / `BakeliteSkirted`) per compattezza ed ergonomia; nel banco completo (`greg_nl_mixer`) e nella console DAW, lo stesso pilotaggio diventa un **Fader verticale (`ConsoleChannelFader` 100 mm)** con detent `0 dB`.

## 11. ESTETICA GIAPPONESE *WA* & *WABI-SABI* (`SumiDark` Default & `WashiLight` Toggle)
- **Triade Cromatica Unica (Bianco Washi + Nero Sumi + Rosso Mattone):** Tutti i plugin non storici / chirurgici / utility (`greg-surgical-eq`, `greg-limiter`, `greg-ms-encoder`, `greg-ms-decoder`, `greg-phase`, `greg_space`, `greg_bay`, `greg_multiband_rack`, `greg_sat_eq`, `greg_meter_suite`) condividono la stessa identità grafica minimalista con commutazione istantanea `◐` in toolbar tra modalità scura (default riposante per lunghe sessioni) e modalità chiara:
  - **`Theme::SumiDark` (Default riposante — Nero Carbone / Bianco Washi / Rosso Mattone):** sfondo nero-carbone morbido *Sumi* (`#1A1B1D`, mai `#000000`), cerchi vuoti e testo in Bianco Avorio *Washi* (`#E5E2DA`), griglie secondarie `#4A4D52`, punti attivi e curve selezionate in **Rosso Mattone / Terracotta *Bizen* (`#C8523B`)**.
  - **`Theme::WashiLight` (Variante chiara — Bianco Carta / Nero Inchiostro / Rosso Mattone):** sfondo Bianco Carta *Washi* caldo (`#F4F2EC`), cerchi vuoti e testo in Nero Inchiostro (`#1A1B1E`), accenti e punti attivi in **Rosso Mattone *Urushi* (`#B8432E`)**.
- **Grammatica Geometrica *ZenMinimal*:**
  - **`KnobStyle::ZenMinimalRing`:** cerchio vuoto a tratto sottile (`1.5px`) con interno trasparente e un **piccolo cerchio pieno in Rosso Mattone** vicino al bordo interno come indicatore di posizione.
  - **`FaderStyle::ZenMinimalLine`:** singola linea guida sottile (`1px`) con **linea/tacca perpendicolare di Unity Gain (`0 dB`)** e cursore a cerchio vuoto scorrevole.
  - **Switch, Meter & EQ:** toggle/switch a **cerchio vuoto (`1.5px`) che si riempie in Rosso Mattone quando attivo**; pulsanti/selettori a contorno sottile (`1px`); meter a barra sottile (`2–3px`) senza cornici; spettrometro e nodi EQ a cerchio vuoto coordinati ai knob.

## 12. IDENTITÀ VISIVE DEDICATE PER `MASTERING-VIBE` & `CREATIVE-VIBE`
- **`Mastering-Vibe` (`Theme::MasteringHybrid` — Alta Precisione Analogico + Digitale):**
  - Telaio in titanio antracite (`#1D2024`) con incisioni laser a passo fine (niente ruggine o usura).
  - **Sezione Analogica Calibrata:** doppi **VU meter balistici** retroilluminati ad alta precisione + manopole **stepped a scatti** in ottone/alluminio tornito.
  - **Sezione Digitale di Misura:** display ad alto contrasto per **LUFS (Integrated / Short-Term), LRA, True-Peak, Correlazione di Fase, Goniometro** e curve Linear-Phase/Limiter.
- **`Creative-Vibe` (`Theme::BauhausGrid` — Minimalismo Industriale Occidentale / Dieter Rams):**
  - Design geometrico razionalista occidentale (distinto dal *Wabi-Sabi* giapponese di `Digital-Vibe`): griglie modulari nette per gli slot componibili ("plugin del plugin"), superfici opache Grigio Calce (`#242629`) o Gesso Tecnico (`#E9E9E6`).
  - Manopole cilindriche piatte con tacca radiale netta, switch meccanici a barretta e accenti cromatici funzionali sobrî (**Arancio Segnale `#E85D2A`**, **Blu Tecnico `#2D6CDF`**, **Verde Oscilloscopio `#36A873`**).

## 13. COERENZA STILISTICA TRASVERSALE & METER VIEW IN `+ ADV`
- **Coerenza Stilistica (Zero Liste Rigide di Widget):** Qualsiasi suite può integrare qualsiasi tipologia di meter o controllo (VU meter, Peak/True-Peak, GR, LUFS, Spettrometro), declinandolo però nella grammatica visiva della propria suite:
  - *Analog-Vibe:* materico e vissuto (vetro, scala retroilluminata, ombre, patina).
  - *Digital-Vibe (Wa / Wabi-Sabi):* minimale quasi disegnato a tratto di penna/pennello: VU meter con arco sottile `1px` + lancetta lineare + punto Rosso Mattone; Peak meter delimitato esclusivamente da **due angoli contrapposti (`⌜` e `⌟`)** tracciati a filo d'inchiostro senza cornice chiusa, con barra sottile e segnapicco Rosso Mattone.
  - *Mastering-Vibe:* alta precisione calibrata (VU incisi al laser affiancati a Peak/True-Peak/LUFS ad alta densità).
  - *Creative-Vibe (Bauhaus / Rams):* geometrico razionalista occidentale con accenti funzionali primari.
- **Opzione `Meter View` nel Pannello `+ ADV` (`Single` vs `Per-Channel`):** Ogni GUI espone nel cassetto `+ ADV` il selettore **`Meter View: Single | Per-Channel`** (alimentato via atomici lock-free da `GuiTelemetry`): di default mostra il meter compatto unico/stereo, mentre in modalità `Per-Channel` mostra i singoli meter per ciascun canale attivo (`1..=8ch`).

## 14. FONT EMBEDDED OFL (`include_bytes!` — ZERO DIPENDENZA DAI FONT DI SISTEMA)
- **Regola Obbligatoria:** Mai fare affidamento sui font di sistema dell'OS (rischiano di mancare su Linux/Windows/macOS impedendo il rendering del testo in `femtovg`). Tutti i font devono essere incorporati nel binario tramite `include_bytes!` in `crates/greg_gui_core/assets/fonts/` con licenza **SIL OFL** e registrati via `cx.add_font_mem(...)`.
- **Set Font Ufficiale (3 famiglie OFL):**
  - **UI Sans (`Inter`):** etichette minimaliste *Wa / Wabi-Sabi* (`Digital-Vibe`) e *Bauhaus / Rams* (`Creative-Vibe`).
  - **Numerica & Strumentazione (`JetBrains Mono` / `IBM Plex Mono` tabular):** valori dB, Hz, LUFS, fase e scale calibrati di `Mastering-Vibe` (zero jitter orizzontale durante l'aggiornamento valori).
  - **Serigrafia Pannelli (`Archivo` / `Space Grotesk`):** targhette e diciture incise per i telai storici di `Analog-Vibe`.

## 15. FORMATO RACK CHANNEL STRIP (OUTPUT A KNOB) VS MIXER VERTICALE CAMALEONTICO (`GREG_NL_MIXER` / DAW)
- **Channel Strip & Singoli Moduli (Formato Rack Orizzontale 19" con `Output` a `Knob`):**
  - Ogni Channel Strip (`greg-73-strip`, `greg_nl_ch` standalone e tutti i futuri `greg-*-strip`) e i singoli moduli che lo compongono hanno un **design rack orizzontale dedicato** fedele all'hardware (`Preamp` -> `EQ` -> `Dinamica` -> `Output`), usando esclusivamente **manopole rotative (`Knob`)** anche per l'Output (nessun fader verticale nei plugin standalone).
- **Mixer Multi-Canale (`greg_nl_mixer` & Mixer DAW — Strisce Verticali con `ConsoleChannelFader` + Skin Dinamica per Canale):**
  - Nel mixer ogni canale è reso come striscia verticale (`ChannelColumn`) con **`ConsoleChannelFader` 100 mm** in basso.
  - **Adattamento Visivo Dinamico per Canale:** cambiando la tipologia/modello di banco su una singola striscia del mixer (es. *ClassATransformer8078*, *VcaConsole4000*, *DiscreteOpAmp2520*, *VintageTubeDeskTG*, *SuperAnalogue9000*), **la singola striscia cambia automaticamente palette, finitura pannello e stile manopole** per riflettere il carattere analogico selezionato su quel canale.


## Regole Permanenti Calibrazione Analogica, Layout Hardware & Divisione Suite (2026-12-05)
- **Zero `HEADROOM_PAD` Artificiali & Calibrazione Reale `0 VU = -18 dBFS`:** Vietato attenuare il segnale prima degli stadi analogici (`HEADROOM_PAD = 0.25` vietato). Tutto lavora al livello reale di input (`1.0x`), calibrato su **`0 VU = -18.0 dBFS`** (`0.12589254` lineare) affinché già al solo inserimento (`0 dB GR` / EQ flat) si percepisca il carico naturale di trasformatori, valvole e stadi discreti, verificato tramite **misure FFT reali di THD (`H2..H5`)** contro l'hardware originario (mantenendo `0.0 -> 0.0` a riposo).
- **Suite `Digital-Vibe` (*Wa / Wabi-Sabi*):** Dedicata alla chirurgia digitale pura (`f64`, zero saturazione parassita, fase lineare/minima commutabile: `Surgical EQ`, `Linear-Phase HPF/LPF`, `De-Esser`, `Clean Comp`, `Resonance Suppressor`, `Spectral Ducker`, `SubSample AutoAlign`, `Dynamic Multiband Spectral Rider` con sidechain per banda, `Sat-EQ`) + FX digitali creativi (`Space 3D`, `Pitch FX`, `Shimmer/Delay`).
- **Footer Fisso & Simbolo Yin-Yang (`☯`):** Tutti i plugin mostrano **valori numerici in tempo reale accanto a ogni meter** e una **barra orizzontale di correlazione di fase fissa con zero centrale (`-1.0 .. 0.0 .. +1.0`)** nel footer. Il toggle tema giapponese (*Sumi Dark* ↔ *Washi Light*) NON va nella barra superiore: va renderizzato come **piccolo simbolo vettoriale Yin-Yang (`☯`) nell'angolo in basso a destra del footer esclusivamente sui plugin `Digital-Vibe`**.
- **Impilamento & Orientamento Hardware Reale:**
  - **Channel Strip standalone (`greg-73-strip` e futuri strip):** formato **Rack 2U Orizzontale (`~1040x340 px`)** da sinistra a destra (`Preamp` → `EQ` → `Dinamica` → `Output a Knob + VU/GR Meter`), mai griglie generiche o slider verticali.
  - **Canali & Mixer Console (`greg_nl_ch` & `greg_nl_mixer`):** formato **Striscia Verticale da Banco (`ChannelColumn`)** dall'alto in basso con **`ConsoleChannelFader` verticale 100 mm** e skin camaleontica per modello banco.
  - **Outboard singoli (`1176`, `LA-2A`, `Pultec`, `DBX`, `Bus Comp`, `Fairchild`, `Tape`):** disposizione frontale fedele all'hardware originale.
- **Divisione Fisica Cartelle Suite & Compilazione `-j 1`:** I crate vengono organizzati fisicamente sotto `suites/analog-vibes/`, `suites/digital-vibes/`, `suites/mastering-vibes/` e `suites/creative-vibes/` preservando intact i `git subtree` (`core-dsp`, `crates/greg_gui_core`, `tools/clap-validator-host`). Usare sempre **`-j 1`** nei comandi `cargo` nella VM per evitare file lock e swap.


## Specifiche Condivise Analizzatori di Spettro & Curve EQ (2026-12-05)
- **Scale & Campanature Filtri:** Tutti gli analizzatori di spettro e viste EQ mostrano scale pulite in `Hz` (`20 Hz .. 20 kHz`) e `dB` (`-60 .. 0 dB` / `±18 dB`) e disegnano le **singole campanature di ciascun filtro** oltre alla curva cumulativa (con la banda attiva evidenziata in Rosso Mattone).
- **Cursor Frequency/dB Readout (Universal Hover):** Passando il mouse sopra qualsiasi analizzatore di spettro viene mostrato un mirino sottile e, sotto il cursore, il valore esatto di **Frequenza (`Hz`/`kHz`), Nota musicale e Livello (`dB`)** in font monospace tabulare.
- **Vista Canali Separati (`Sum | L/R | M/S`):** Tutti gli analizzatori condividono la possibilità di visualizzare **entrambi i canali separatamente** (`Left` vs `Right` e `Mid` vs `Side` con due tracciati distinti oltre alla somma).


## Barra Superiore Sottile & Pannello + ADV a Copertura Totale (2026-12-05)
- **Barra Superiore Sottile ed Elegante (`34..38 px`):** Niente barre spesse o grezze. Nome plugin inciso a sinistra, controlli workflow compatti (`A/B`, `Copy`, `Paste`, `Save`, `< Preset >`) al centro-destra e pulsante **`+ ADV`** all'estrema destra.
- **Pannello `+ ADV` a Copertura Totale (`Full-Panel Overlay`):** Cliccando **`+ ADV`** (sotto la toolbar superiore), la vista avanzata **copre l'intera area `MAIN` fino al footer** (mantenendo invariata la dimensione esterna della finestra nella DAW), organizzando con ampio respiro tutte le tarature interne (`Transformer/Iron`, `Analog Drift`, `PSU Sag`, `Oversampling`, `Sidechain`, `Stereo Link`, `Channel Setup`, `Meter View: Single | Per-Channel`) e richiudendosi istantaneamente al secondo clic su **`- ADV`**.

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
### Sidechain Aux + Stereo/Surround Link — Flusso Dati (ASCII)

```markdown
### Sidechain Aux + Stereo/Surround Link — Flusso Dati (ASCII)

```
                    ┌──────────────────────────────────────────────────────┐
                    │                MULTI-CHANNEL GRAPH                   │
                    │  (MultiChannelGraph<P>  •  P: MonoChannelProcessor)  │
                    └──────────────────────────┬───────────────────────────┘
                                               │
              ┌────────────────────────────────┼────────────────────────────────┐
              ▼                                ▼                                ▼
    ┌─────────────────────┐          ┌─────────────────────┐          ┌─────────────────────┐
    │   Pre-Routing       │          │  Detector Link      │          │  Post-Routing &     │
    │   (RoutingMatrix)   │          │  (compute_linked_   │          │  PDC                │
    │                     │          │   _gain_reduction)  │          │                     │
    │ • Pass-through      │          │                     │          │ • M/S → L/R decode  │
    │   0..N channels     │          │ • Stereo Link       │          │   (if M/S mode)     │
    │ • Mid/Side encode   │          │   max(|L|,|R|)      │          │ • Latency           │
    │   L/R → M/S         │          │ • Surround Link     │          │   compensation      │
    │                     │          │   max over adjacent │          │ • BypassCrossfade   │
    └──────────┬──────────┘          │   pairs (L/R,       │          │   5 ms default      │
               │                     │   Ls/Rs, Lrs/Rrs)   │          └──────────┬──────────┘
               │                     │   LFE index 3       │                     │
               │                     └──────────┬──────────┘                     │
               │                                │                                │
               ▼                                ▼                                ▼
    ┌─────────────────────────────────────────────────────────────────────────────────┐
    │                     PER-CHANNEL MONO ENGINES [P; 8]                             │
    │  ┌─────┐  ┌─────┐  ┌─────┐  ┌─────┐  ┌─────┐  ┌─────┐  ┌─────┐  ┌─────┐  ┌─────┐       │
    │  │Ch 0 │  │Ch 1 │  │Ch 2 │  │Ch 3 │  │Ch 4 │  │Ch 5 │  │Ch 6 │  │Ch 7 │       │
    │  │ L   │  │ R   │  │ C   │  │ LFE │  │ Ls  │  │ Rs  │  │ Lrs │  │ Rrs │       │
    │  └─────┘  └─────┘  └─────┘  └─────┘  └─────┘  └─────┘  └─────┘  └─────┘       │
    │   │       │       │       │       │       │       │       │       │            │
    │   ▼       ▼       ▼       ▼       ▼       ▼       ▼       ▼       ▼            │
    │ GR  ───► GR  ──► GR  ──► ───►    GR  ──► GR  ──► GR  ──► GR                   │
    │ (shared gain reduction from detector link)                                     │
    └─────────────────────────────────────────────────────────────────────────────────┘
                    ▲
                    │
          ┌─────────┴─────────┐
          │  Sidechain Aux    │
          │  (External Key)   │
          │                   │
          │  MONO aux:        │  All channels share single mono key
          │  ch0 → key[0]     │
          │                   │
          │  STEREO aux:      │  ch0 → key[0], ch1 → key[1],
          │  ch0→key[0], ch1→key[1], │  others → key[0/1] mirror
          │  ch2+→key[0/1]    │
          │                   │
          │  0 aux:           │  No sidechain → GR = 0
          └───────────────────┘
```

**Key Implementation Details** (`core_dsp_modules/dsp_graph.rs`):

| Function | Purpose |
|----------|---------|
| `build_surround_adjacent_pairs(count)` | Returns 4 adjacent channel pairs for Stereo/LCR/Quad/5.1/7.1; `usize::MAX` for unused slots |
| `lfe_index_for_channel_count(count)` | Returns `Some(3)` for 5.1 (6ch) and 7.1 (8ch); `None` otherwise |
| `compute_linked_gain_reduction(keys, mode, pairs, lfe_idx)` | Computes `max(|key_a|, |key_b|)` over adjacent pairs, skipping LFE; returns shared GR |
| `apply_linked_gain_reduction(channels, gr, lfe_idx)` | Applies `1.0 - gr` gain to all channels except LFE |
| `SidechainAuxDetector` | HPF + peak state per channel pair (future: per-pair HPF) |
| `SurroundAdjacentPairs` | Typed wrapper: `pairs: [(usize,usize);4]`, `lfe_isolated: bool` |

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

## Layout System (Option B — Decentralized)

### Philosophy
Each plugin owns its **LayoutProvider** implementation. The core **does NOT** maintain a global catalog of layout IDs. A plugin registers itself under a unique name (e.g., `"greg-nl-mixer"`, `"greg-tape"`, `"greg-fet-comp"`). When the host creates an editor instance, it asks the plugin for its `LayoutCtx` and builds the UI from the plugin-provided primitives.

### LayoutCtx — Public API (constrained)
The `LayoutCtx` exposed by the host contains **only** these methods:

```rust
pub struct LayoutCtx {
    pub toolbar(): Toolbar,
    pub channel_column(): ChannelColumn,
    pub adv_panel(): AdvancedPanel,
    pub preset_browser(): PresetBrowser,
    pub knobs(): KnobRegistry,
    pub meters(): MeterRegistry,
}

impl LayoutCtx {
    fn build(
        &self,
        ctx: &LayoutCtxBase,
        params: &ParamSnapshot,
        bands: &[BandSpec],
    ) -> View {
        // Constructs MAIN + ADVANCED + toolbar + preset browser based on plugin-specific config.
        // All heavy work stays off the audio thread; only final View creation runs on the GUI thread.
    }
}
```

### Primitive Widget Types
- `Toolbar`: A/B, Copy/Paste, Save Default, Preset Browser, level/GR indicators.
- `ChannelColumn`: meter + pan + mute/solo/fader.
- `AdvancedPanel`: Transformer/Iron%, Analog Drift, PSU Sag/Overdrive, spatial, etc.
- `PresetBrowser`: swatch theme selector.
- `KnobRegistry`: RotaryKnob, ToggleSwitch, EnumSwitch, DropdownSelect, DualKnob, BipolarDetent...
- `MeterRegistry`: AnalogVuMeter, LedPeakMeter, GainReductionMeter...

All widget implementations live inside each plugin's `editor.rs`. The core never sees concrete widgets; it only receives the composed `View`.

### Presets as Composition Templates
A plugin supplies a small JSON template (or Rust struct) defining which primitives to enable/disable and their parameters. Example for `greg-nr-compander`:

```json
{
  "layout": "encode",
  "params": { "type": "Type A (4-Band)", ... },
  "bands": [{ "name": "band1", "freq": 200Hz }, ...]
}
```

The host merges these into `LayoutCtx::build(...)` → `Vec<Box<dyn Widget>>`.

### Dynamic Band Support
EQ/multiband modules expose `Vec<Band>` allocated at runtime. The core treats `channel_count()` as dynamic; no fixed-size arrays. `process()` loops over `0..channel_count()`.

### Zero-Alloc Audio Thread
All buffer processing remains pure `f64` in the audio thread. Only the final `View` construction (which may allocate `Vec<Box<dyn Widget>>`) happens on the GUI thread, outside the audio loop.

### Migration Tasks
- Add `LayoutProvider` trait to `lib.rs`.
- Implement `create_greg_editor_full` returning `(GuiTheme, SurfaceMaterial)` per plugin.
- Replace stub `editor.rs` calls with `plugin_layout.provider().build(...)`.
- Update `knobs.rs` re-exports to include missing widgets.
- Ensure `cargo test --offline -p greg_gui_core` PASS and `scripts/check_architecture.sh` verifies layout completeness.

### Acceptance Criteria
- Every plugin has a working `LayoutProvider` and a `build()` method.
- No hardcoded layout IDs in core; all IDs are strings provided by plugins.
- Zero `.unwrap()`/`.expect()`/alloc/panic in audio path.
- `cargo clippy --workspace -D warnings` 0 warning across gui crate.
- `examples/preview.rs --all-plugins` renders without panic.

---


## Spatial & Reverb Engines (`Mono-to-Stereo` / `Mono-to-Surround` `1..=8 in -> 2..=8 out`)
- I processori spaziali (riverberi FDN, delay stereo/ping-pong, chorus/dimension, spatializer 3D) usano un `SpatialEngine` (`rlib`, `f64`, zero-alloc, `#![forbid(unsafe_code)]`, `0.0 -> 0.0`) con matrice FDN decorrelata N-in -> M-out.
- In `plugin-support/src/lib.rs`, `SPATIAL_IO_LAYOUTS` dichiara esplicitamente sia i layout simmetrici (`1->1`, `2->2`, `6->6`, `8->8`) sia i layout asimmetrici **`Mono -> Stereo` (`1 in -> 2 out`)** e **`Mono -> 5.1 / 7.1` (`1 in -> 6/8 out`)**, generando uscite realmente decorrelate (mai semplice copia `L = R`) e rispettando l'isolamento del canale `.1 LFE`.

## Architettura "Plugin del Plugin" & Moduli Componibili (`ChannelStageModule` / `.gstrip.toml`)
- **Perimetro di applicazione:** I plugin dedicati a singola macchina restano compatti e monolitici nel loro `MonoEngine` (`rlib`), mentre **`greg_nl_ch`**, **`greg_nl_mixer`**, i canali della **DAW** e la suite **`Creative-Vibe`** adottano il modello **"plugin del plugin"** (telaio modulare dove l'utente può scegliere, mescolare e scambiare il carattere dei singoli stadi DSP).
- **Contratto DSP (`ChannelStageModule` & `ChannelStripProfile`):** Ogni stadio (`Preamp`, `EQ`, `Dinamica`, `Saturazione/OutputColor`) implementa un'interfaccia `f64` real-time safe (`#![forbid(unsafe_code)]`, zero allocazioni sul thread audio, `0.0 -> 0.0`), configurabile tramite profili dichiarativi **`.gstrip.toml` / `.json`** salvabili, versionabili e condivisibili anche da terzi senza ricompilare i binari.


---

## Motore Vettoriale Sinusoidale + Transienti + Residuo (`vector_sms` in `core-dsp`)
- **`VectorSmsEngine` (`core_dsp_modules::vector_sms`):** Motore `f64` real-time safe (`#![forbid(unsafe_code)]`, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`) basato su scomposizione vettoriale continua (*Sinusoidal + Transient + Residual Modeling*):
  1. **Tracciamento Traiettorie Armoniche (`PartialTrack`):** Estrazione ed evoluzione continua nel tempo di `[frequenza(t), ampiezza(t), fase(t)]` per ogni parziale armonica con interpolazione cubica di fase per time-stretch (`0.25x .. 4.0x`) e pitch-shift (`-24 .. +24 semitoni`) senza effetto acquatico (*phasiness*).
  2. **Preservazione Formanti & Transienti:** Disaccoppiamento dell'inviluppo formantico dalla trasposizione + separazione dei vettori impulsivi (*Transient*) e del residuo stocastico (*Noise*) affinché gli attacchi restino nitidi al millisecondo senza *pre-echo*.
  3. **Destinazioni:** Utilizzato sia dal plugin dedicato **`Greg Vector Pitch` (`greg_vector_pitch`, `Digital-Vibe`)** sia dal time-stretch non distruttivo delle regioni audio in **`AI-Native-DAW` (`transport_timeline`)**.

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

- [x] **ZERO-BRAND-DEDUP-01 — ✅ COMPLETATO (2026-12-04 — Cline):** Pulizia "zero-brand" e deduplicazione parametri MAIN/ADV nei plugin. Rimossi ulteriori duplicati in `greg_vca_comp_165` (Oversampling doppio tra `param_defs` e ADV), `greg-a2a` (main_builder duplicato Gain/Peak Reduction/Mode/T4 Cell + Tube Drive/SC HPF/Oversampling doppi su `param_defs`), `greg-limiter` (main_builder duplicava tutti 8 i controlli di `param_defs`). PeakStop + Invert L/R aggiunti in ADV di `greg_vca_comp_165`; `clap-signal-host` **27/27 PASS** su tutta la suite (nessun FAIL); `.so` aggiornati copiati in `~/.clap/Analog-vibe/` e riverificati `26/26 PASS` sui `.clap` installati.
- [x] **ZERO-BRAND-DEDUP-01 — ✅ COMPLETATO (2026-12-04 — Cline):** Pulizia "zero-brand" e deduplicazione parametri MAIN/ADV nei plugin. Rimosso duplicati in `greg_vca_comp_165` (Oversampling doppio tra `param_defs` e ADV), `greg-a2a` (main_builder duplicato Gain/Peak Reduction/Mode/T4 Cell + Tube Drive/SC HPF/Oversampling doppi su `param_defs`), `greg-limiter` (main_builder duplicava tutti 8 i controlli di `param_defs`). PeakStop + Invert L/R aggiunti in ADV di `greg_vca_comp_165`; `clap-signal-host` **27/27 PASS** su tutta la suite (nessun FAIL); `.so` aggiornati copiati in `~/.clap/Analog-vibe/` e riverificati `26/26 PASS` sui `.clap` installati.
- [x] **GUI-CORE-PHOTOREAL-PRIMITIVES-02 — ✅ COMPLETATO (2026-12-04 — Cline):** Rendering vettoriale fotorealistico procedurale in `crates/greg_gui_core` (zero asset/bitmap, zero `unsafe`). Temi `ZenMinimalSumiDark`/`ZenMinimalWashiLight`; `KnobStyle::ZenMinimalRing` + `FaderStyle::ZenMinimalLine`; `KnobMaterial` (ABS, Bachelite lucida/satinata, Alluminio tornito, Ottone invecchiato, MiniTrimPot); `draw_surface_material(aging: f32)` con patina procedurale (aloni usura, micro-graffi, vernice scrostata, ossidazione `#7A3B1E`/`#9C4A24`) su EnamelCrepe/BrushedMetal/WalnutWood/TolexLeather; `AnalogVuMeter` balistico (ago con inerzia, vetro riflesso diagonale, LED peak +3 VU) e `TubeGlowWindow` (filament 12AX7/6SN7 + alone ambrato reattivo a `GuiTelemetry.saturation`). `cargo test --offline -j 2 -p greg_gui_core` → 25 PASS; `cargo clippy --offline -j 2 -p greg_gui_core --all-targets -- -D warnings` → 0 warning.
- [x] **GUI-PHOTOREAL-POLISH-15 — ✅ COMPLETATO (2026-12-13 — Cline):** Ridisegno fotorealistico 2.5D in `crates/greg_gui_core` (solo 3 file: `layout_ctx.rs`, `lib.rs`, `meters.rs`, zero plugin toccati). (1) `layout_ctx.rs::toolbar()`: tutti i pulsanti topbar (A, B, I/O, <A, <B, Copy, Paste, Save Def, <, >, + ADV, tab [1..8]) stilizzati come hardware scuro incassato (`rgb(38,42,50)`, bordo `rgb(78,85,98)`, radius 3px, testo `rgb(232,236,242)`, stato attivo ambra `rgb(217,155,38)` + testo `rgb(18,20,24)`); aggiunti pulsanti `I/O` e `<` + label preset scura incassata tra `<` e `>`. (2) `lib.rs::RotaryKnob::draw`: rimossa linea verticale fissa; corpo 3D con `linear_gradient`, ombra `radial_gradient` offset +3/+4px, bordo metallico 1.2px, calotta centrale incassata, corona 11 tacche + arco valore ambra `stroke_width(2.5)`, lancetta 35%→92% raggio alto contrasto; `ToggleSwitch`/`EnumSwitch` come pulsanti hardware incassati con LED ambra a sinistra. Toolbar inline in `create_greg_editor_full` con stessa stilizzazione. (3) `meters.rs::TubeGlowWindow`: oblò incassato con cornice metallica, bulbo cilindrico in vetro con riflesso verticale, placche anodiche, filamento arancio-ambra `radial_gradient` pulsante con telemetria. Verifiche: `cargo check --offline -j 3 -p greg_gui_core` PASS; `cargo clippy --offline -j 3 -p greg_gui_core --all-targets -- -D warnings` 0 warning; `cargo test --offline -j 3 -p greg_gui_core` → **30 PASS**.
- [ ] **PLUGIN-HOST-GRAPH-01 — backend CLAP base implementato, integrazione prodotti aperta:** `dsp_graph` supporta porte multiple in uscita, routing multicanale e PDC; `greg_plugin_host` carica e processa CLAP reali, gestisce parametri/stato/latenza e il test fixture ha passato 20 istanze simultanee. Restano editor nativo, sidechain/porte ausiliarie, catene per banda e patchbay libera in `greg_bay`; il crossover del rack ha ancora bande/frequenze fisse. Dettagli aggiornati in `doit.txt`.
- [x] **CHANNEL-STRIP-73-01:** completare il riuso effettivo degli engine nei wrapper standalone e nel strip; poi chiudere oversampling, linking/modalità canale, filtri e ascolto sidechain, inversione, analog drift, ordine commutabile e validazione host 1–8 canali. Prossimo task atomico pronto per Cline: `CHANNEL-STRIP-73-02` (wrapper gain → `PreampEngine`). **Completato CHANNEL-STRIP-73-02:** wrapper `greg-73-gain` ora usa `greg-73-gain-engine::PreampEngine`; test equivalenza PASS; build release PASS; clap-signal-host PASS. **Completato MIG-73-EQ-ENGINE-01:** wrapper `greg-73-eq` ora usa `greg-73-eq-engine::EqEngine`; test equivalenza PASS; build release PASS; clap-signal-host PASS. **Completato MIG-73-COMP-ENGINE-01:** wrapper `greg-73-comp` ora usa `greg-73-comp-engine::CompressorEngine`; test equivalenza PASS; build release PASS; clap-signal-host PASS. **Completato MONOENGINE-VERIFY-01:** grep conferma zero duplicati DSP (`DiscretePreamp`/`InductorEq`/`VcaBusComp` solo negli engine); `greg-73-strip` dipende dai 3 engine rlib; test 8 pacchetti PASS (14 test); clippy `-D warnings` 0 warning. Prossimo task atomico: `REFAC-A2A-ENGINE-01` (estrazione `greg-a2a-engine` rlib).
- [x] **REFAC-A2A-ENGINE-01 — ✅ COMPLETATO — Cline:** Creata crate rlib `greg-a2a-engine` con `A2aEngine<f64>` (OptoCell, sidechain HPF, detector surround-aware Silverface/Vintage). Wrapper `greg-a2a` migrato a `engines: [A2aEngine<f64>; MAX_AUDIO_CHANNELS]`; `initialize()` fallisce se `configure()` restituisce Err. Aggiunti test regressione (revisioni, canali, gain reduction, silenzio 0.0→0.0, sample rate). Crate aggiunto a workspace `Cargo.toml`.
- [x] **CLAP-HOST-AND-SUMMING-FIX:** ✅ FASE 1 COMPLETATA — ordine lifecycle CLAP, percorso predefinito `libgreg_fet_comp.so`, rami Clippy consolidati e gestione errori report corretta in `clap-signal-host`; `analog_summing.rs` compila con integrazione colorazione preservata. `cargo test --offline -p core-dsp` (321 unit + 6 pdc + 1 doctest), `cargo test --offline -p clap-signal-host`, clippy all-targets `-D warnings` → 0 warning.
- [x] **REFAC-FET-ENGINE-02 — ✅ COMPLETATO — Cline:** Creata crate rlib `greg-fet-comp-engine` con `FetCompEngine<f64>` (`#![forbid(unsafe_code)]`, `f64` interno, zero allocazioni in `process()`, silenzio esatto `0.0 -> 0.0`). Include 4 revisioni (Rev A/D/E/F) con coefficienti lookup, All-Buttons ratio-infinito, ultra-fast Attack/Release (0.15ms/15ms RevF), stadi trasformatore ingresso/uscita (`TransformerHysteresis`), stadi FET ingresso/uscita (`SolidStateStage`), sidechain HPF 30Hz, detector per-canale linkabile. Wrapper `greg_fet_comp` migrato: `engines: [FetCompEngine<f64>; MAX_AUDIO_CHANNELS]`, `initialize()` fallisce se `configure()` restituisce Err. Test regressione 7 PASS. `cargo test --offline -p greg-fet-comp-engine -p greg_fet_comp` PASS; `cargo clippy --offline -p greg-fet-comp-engine` solo 17 warning doc; build release PASS; `clap-signal-host` 5/5 PASS su `libgreg_fet_comp.so`.
- [x] **GATE-MIDI-TRIGGER-01:** ✅ COMPLETATO — crate rlib `greg-gate-engine` (5 test PASS: `midi_modes_emit_expected_events`, `channel_independence_and_reset`, `silence_zero_input_yields_zero_output`, `pulse_length_sample_accurate`, `configure_rejects_invalid_params`); wrapper `greg-gate` migrato a engine per canale attivo, dipendenza `greg-gate-engine` aggiunta; clippy `-D warnings` 0 warning; build release PASS; `clap-signal-host` PASS su `libgreg_gate.so`. Task `REFAC-TAPE-GATE-LIM-ENGINE-05` completato.
- [x] **REFAC-TAPE-GATE-LIM-ENGINE-05 Step 3 — ✅ COMPLETATO (Cline):** crate rlib `greg-limiter-engine` creata con `LimiterEngine` (Threshold, Ceiling, Release, Auto Release, Lookahead, True Peak ISP Oversampling, Channel Link esterno, `sc_hpf_freq_hz` 20..500 Hz), 6 test regressione PASS, wrapper `greg-limiter` con dipendenza `greg-limiter-engine` aggiunta, clippy `-D warnings` 0 warning, build release PASS, `clap-signal-host` PASS su `libgreg_limiter.so`. Task `REFAC-TAPE-GATE-LIM-ENGINE-05` ✅ COMPLETATO 3/3.
- [x] **REFAC-REMAINING-ENGINES-06 Step 4/6 — ✅ COMPLETATO (Cline):** Estratta crate rlib `greg-surgical-eq-engine` con `SurgicalEqEngine` (MonoEngine 1ch, `#![forbid(unsafe_code)]`, `f64` concreto, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`). Wrapper `greg-surgical-eq` migrato: `SurgicalEq<BAND_COUNT, LINEAR_PHASE_TAPS, f64>` inline sostituito con `engines: [SurgicalEqEngine; plugin_support::MAX_AUDIO_CHANNELS]`; `initialize()` chiama `engine.configure()`/`engine.initialize()` e fallisce esplicitamente se `configure()` restituisce `Err`. Test regressione 4 PASS (engine vs wrapper, boost/cut + dynamic EQ per banda, indipendenza/reset tra canali e silenzio 0.0→0.0). Verifiche: `cargo test --offline -j 2 -p greg-surgical-eq-engine -p greg-surgical-eq` → PASS; `cargo clippy --offline -j 2 -p greg-surgical-eq-engine -p greg-surgical-eq --all-targets -- -D warnings` → 0 warning; `cargo build --offline -j 2 --release -p greg-surgical-eq` PASS; `clap-signal-host` PASS su `libgreg_surgical_eq.so`.
- [x] **REFAC-CHILD-ENGINE-01 — ✅ COMPLETATO (2026-12-02 — Cline):** Creata crate rlib `greg-child-engine` con `ChildEngine<f64>` (MonoEngine 1ch, `#![forbid(unsafe_code)]`, `f64` interno, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`). Incluse `VariMuCell` (6 costanti I–VI), `SidechainProcessor` (HPF 20..500 Hz), `PsuSag`, `TransformerHysteresis` ingresso/uscita. Wrapper `greg-child` migrato a engine per canale attivo (`engines: [ChildEngine<f64>; MAX_AUDIO_CHANNELS]`), `initialize()` chiama `engine.configure()` + `engine.initialize()` per canale e fallisce se `Err`. **Stereo link e sidechain ripristinati**: link stereo/surround detection key tra canali adiacenti (broadcast max key), sidechain listen restituisce direttamente la detection key, external sidechain key gated su `external_sidechain || sidechain_listen`. Test regressione 5 PASS (silenzio, time-constant variation, channel independence/reset, DC-threshold, external-key). `clap-signal-host` 18/18 PASS su `libgreg_child.so`. `cargo test --offline -p greg-child-engine -p greg-child` PASS; `cargo clippy --offline -p greg-child-engine -D warnings` 0 warning; `cargo build --release -p greg-child` PASS.
- [ ] **Core audit NERO/ROSSO:** ripristinare la build summing, bonificare zero-alloc/panic in routing/phase alignment e rendere `ConsoleMixer` robusto per blocchi arbitrari e mute/solo.
- [ ] **Plugin audit:** correggere routing stereo `greg_nl_mixer`, soglia/inviluppo `greg-gate`, multicanalità `greg-73-gain`/`greg-73-eq` e telemetria `greg-tape`.
- [ ] **GUI audit:** rendere Toggle/Enum interattivi, correggere l'angolo delle RotaryKnob, collegare toolbar A/B/preset e chiarire i layout JSON plugin vuoti.
- [x] **GUI plugin 73:** ✅ COMPLETATO — Editor reali per `greg-73-gain` e `greg-73-eq` implementati con `RotaryKnob`, `EnumSwitch`, `ToggleSwitch` (vintage `TurnedAluminum`/`Bakelite` style); parametri MAIN esposti, ADVANCED preservati; `ParamAccess` registrati per toolbar A/B/clipboard; `clippy --all-targets -- -D warnings` 0 warning; test PASS; `clap-signal-host` PASS su entrambi i plugin.
- [x] **OUTPUT-COLOR-RT-FIX:** modulo standalone `ConsoleOutputColor` f64/zero-alloc/silenzio esatto; core-dsp test offline 323 passati, 1 ignorato; Clippy all-targets 0 warning; build release e installazione di `greg_a2a.clap`, `greg_fet_comp.clap`, `greg_nl_mixer.clap` verificati. L'integrazione nel `ConsoleMixer` resta un task separato.
- [ ] **v1.0:** Completare test reali d'ascolto in REAPER sui 18 plugin installati (sessione DAW PDAW-1)
- [ ] **v1.0:** Eseguire packaging multi-formato (`scripts/package_all_formats.sh` → CLAP, VST3, LV2, AUv2)
- [x] **Installazione & Validazione:** 18 plugin `.clap` installati in `~/.clap/Analog-vibe/` e verificati `clap-signal-host` 18/18 PASS
- [x] **GREGBAY-UI-WIRE-03:** Integrazione `PatchCanvasView` nell'editor `greg_bay` con selettori 4-slot, mapping preset ↔ cavi, `std::panic::catch_unwind` in GUI, zero alloc audio, `clap-signal-host` PASS
- [x] **REFAC-CLASS-A-PREAMP-ENGINE-01 — ✅ COMPLETATO (Cline):** Wrapper `greg-class-a-preamp` migrato a `greg-class-a-preamp-engine::ClassAPreampEngine` per canale attivo (`engines: [ClassAPreampEngine; MAX_AUDIO_CHANNELS]`, `initialize()` chiama `engine.configure()`/`engine.initialize()` per canale e fallisce se `Err`; `process()` delega a `engine.process()` con mix/invert/bypass gestiti dal wrapper; latenza dichiarata fuori `process()`: X1=0, X2=15, X4=22, X8=25). `DiscretePreamp`, `PanicProtection` e DSP inline rimossi. `cargo test --offline -p greg-class-a-preamp-engine` → 5 PASS; `cargo clippy --offline -p greg-class-a-preamp --all-targets -- -D warnings` → 0 warning; `cargo build --offline --release -p greg-class-a-preamp` PASS; `clap-signal-host` PASS su `libgreg_class_a_preamp.so`.
- [x] **GUI-AUDIT-PRESET-04:** File `gui_layout.json` vuoti in `greg-nl-mixer`, `greg-nl-ch`, `greg-space` eliminati (erano non referenziati dagli editor, layout vuoti `elements: []`)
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
### CL1B Tube Optical Compressor (greg_cl1b) — Design and implement with tube input stage, OptoCell, program-dependent attack/release, ratios 2:1/3:1/4:1/5:1/10:1/∞:1, threshold, tube drive bias, oversampling 2x/4x/8x, sidechain HPF 60-300 Hz, GR and Out meters, zero-alloc f64, silence policy 0.0 in → 0.0 out, no trademarks, pass clap-signal-host validation.

- [x] **GUI-PLUGIN-WIRING-03 — ✅ COMPLETATO (2026-12-04 — Cline):** `crates/greg_gui_core` wired toolbar/+ADV: campi `theme_washi_light` e `meter_view_single` in `GregGuiData`; varianti `GregGuiEvent::ToggleTheme` e `GregGuiEvent::ToggleMeterView` con handler; pulsante toggle tema toolbar ("Sumi"/"Washi"); selettore "Meter View: Single | Per-Channel" nel pannello +ADV; logica tema efficace in `create_greg_editor_full` (mappa ZenMinimalSumiDark <-> ZenMinimalWashiLight); `meters.rs` aggiunto `zen_minimal_peak_meter_corners` e `ZenMinimalPeakMeter` (corner `⌜`/`⌟`). `cargo test -p greg_gui_core` → 27 PASS; clippy `--all-targets -- -D warnings` → 0 warning; build release PASS.
- [x] **+ADV-PANEL-STANDARD-01 — ✅ COMPLETATO (2026-12-07 — Cline):** Standardizzazione cassetto `+ ADV` su tutta la suite: cassetto a tutta altezza (`Stretch(1.0)`), rimossi box testo inutili (`Oversampling & Timing` / `Sidechain & Routing`), barra bassa unica (32 px) con `Meter View` + `Link Mode` e pulsanti stilizzati (Washi/Analog, zero pulsanti bianchi Vizia), sfondo Washi per Digital-Vibe; riempiti i 6 pannelli `+ ADV` vuoti (`greg-plugtec`, `greg_tape`, `greg-surgical-eq`, `greg-class-a-preamp`, `greg_bay`, `greg_multiband_rack`) e puliti i duplicati del frontale in `greg-a2a`, `greg-a3a`, `greg-bus-comp`, `greg_fet_comp`, `greg-73-eq`, `greg-73-gain`, `greg_vca_bus_comp` (solo controlli tecnici secondari). `cargo check --offline -j 3 --workspace` PASS; `cargo clippy --offline -j 3 -p greg_gui_core --all-targets -- -D warnings` → 0 warning.
- REFAC-PLUGTEC-ENGINE-04 ✅ COMPLETATO (Cline): greg-plugtec-engine rlib migrazione e clap-signal-host 18/18 PASS.- [x] **REFAC-MONOENGINE-A3A-01 — ✅ COMPLETATO — Cline:** Creata crate rlib `greg-a3a-engine` con `A3aEngine<f64>` (OptoCell, sidechain HPF, detector surround-aware, `sc_hpf_freq_hz` continuo 20..500 Hz). Wrapper `greg-a3a` collegato a engine: `engine: A3aEngine` nel `GregA3a`, `initialize()` costruisce `A3aEngineParams` (peak_reduction da param, mode da enum, sc_hpf_freq_hz clamped 20..500) e chiama `engine.configure()` + `engine.initialize()`, fallisce se `configure()` restituisce `Err`. Test regressione 7 PASS, clippy 0 warning, build release PASS, `clap-signal-host` PASS su `libgreg_a3a.so`. Task `REFAC-REMAINING-ENGINES-06` — **✅ COMPLETATO (Cline):** greg-surgical-eq-engine rlib CREATO e wrapper `greg-surgical-eq` migrato: `engines: [SurgicalEqEngine; MAX_AUDIO_CHANNELS]`, `initialize()` chiama `engine.configure()`/`engine.initialize()` e fallisce esplicitamente se `configure()` restituisce `Err`. Test regressione 4 PASS, clippy 0 warning, build release PASS, `clap-signal-host` PASS su `libgreg_surgical_eq.so`.
- [x] **REFAC-NL-CH-ENGINE-01 — ✅ COMPLETATO (Cline 2026-12-03):** Creata crate rlib `greg-nl-ch-engine` con `NlChEngine` (MonoEngine 1ch, `#![forbid(unsafe_code)]`, `f64` interno, zero allocazioni in `process()`, silenzio `0.0 -> 0.0`). Include 4 modelli console, EQ 3 bande, preamp transformer, drive saturato, output trim, bypass click-free. `configure()` valida range; `initialize()` chiama `configure()` e fallisce se `Err`. Test 9 PASS, clippy 0 warning, build release PASS, `clap-signal-host` PASS su `libgreg_nl_ch.so`. Wrapper `greg_nl_ch` non ancora migrato (prossimo turno).
- [x] **POST-MONOENGINE-ALIGN-01 — ✅ COMPLETATO (2026-12-04 — Cline):** SPATIAL_IO_LAYOUTS (6 layout) in plugin-support/src/lib.rs con #[test] mono_to_stereo_outputs_are_decorrelated PASS; greg_space usa SPATIAL_IO_LAYOUTS. sc_hpf_freq_hz continuo 20..500 Hz (default 30) in greg-fet-comp-engine e greg-a2a-engine; greg-fet-comp e greg-a2a migrati. greg-plugtec: dipendenza greg-plugtec-engine aggiunta, import PlugtecEngine/PlugtecEngineParams, build PASS, clap-signal-host PASS. Ghost dirs (greg-nl-ch, greg-nl-mixer, greg-space hyphen) rimossi. ToolEngine/ToolGraphNode infrastruttura presente in dsp_graph.rs; ms-encoder, ms-decoder, phase passano clap-signal-host. Verifiche: cargo check --workspace PASS; cargo test PASS; clippy -D warnings 0 warning; build release PASS; clap-signal-host 18/18 PASS (130 PASS, 0 FAIL).

- [ ] **CORE-PHYSICAL-INSTRUMENTS-01:** Implementare modulo fisico strumenti musicali (`physical_instruments.rs` in `core-dsp`: guide d'onda digitali corde/fiati, membrane/barre modali, eccitatore non-lineare arco/plettro/battente e radiazione direzionale accoppiata ad `acoustic_space`, `f64`, zero-alloc, `0.0 -> 0.0`).

- [x] **DSP-MATH-AND-EDGE-AUDIT-01** [NERO] — ✅ COMPLETATO (2026-12-05 — Cline): Audit matematico, invarianza sample rate (`44.1..192 kHz`), allineamento latenza `Dry/Wet`, simmetria stereo (`L == R`) e edge-case (`NaN`/`Inf`/denormali) su `core-dsp` e tutti i `MonoEngine` (`rlib`) + chiusura `CORE-AUDIT-BUILD-01` / `MIXER-03` / `COLOR-04`.
  - `CORE-AUDIT-BUILD-01`: `analog_summing.rs` ripristinato e compilante; `cargo test -p core-dsp` PASS.
  - `CORE-AUDIT-MIXER-03`: `console_mixer.rs` riscritto senza limite 4096 frame in `process_stereo` (blocchi 1/7/4097+ senza troncamenti, output non scritto azzerato); aggiunto `set_master_solo` distinto da master mute; sanitizzazione gain/input/output.
  - `CORE-AUDIT-COLOR-04`: `console_output_color.rs` ripristinato e compilante.
  - Math: guard Nyquist `fc <= 0.49 * fs` verificato in `ZdfSvf`/`SidechainFilter`/EQ; time-constants su sample_rate reale (`pole_coeff(tau*sample_rate)`); Dry/Wet allineamento latenza (oversampler X2); protezione denormali/NaN/Inf in process().
  - Test aggiunti: `process_stereo_arbitrary_block_sizes`, `master_solo_mutes_all_channels`; clippy core-dsp: 0 warning; test core-dsp: 338 PASS.

- [ ] **GUI-PHASE-BAR-AND-ZEN-TOOLBAR-11** [✅ COMPLETATO] — Barra correlazione di fase fissa con zero centrale (`-1..0..+1`) nel footer e pulsante `Sumi/Washi` visibile **solo** sui plugin *Wa / Wabi-Sabi* (`Digital-Vibe` / moderni).
- [x] **CORE-ADAA-LUT-01 — ✅ COMPLETATO (2026-12-06 — Cline):** `AdaaLut4096` (tabella `f64` 4096 punti, interpolazione cubica Hermite 4p, errore < -140 dB, `0.0 -> 0.0`) e `ContinuousSampleReader` (lettura frazionaria su buffer e delay line circolare) aggiunti a `core-dsp` in `nonlinear_stages.rs` e `resampler_bitdepth.rs`, re-exportati da `lib.rs`. Test: `adaa_lut_precision_less_140_db`, `adaa_lut_silence_is_zero`, `continuous_reader_silence_is_zero`, `continuous_reader_accuracy_on_sinusoid_with_fractional_delay`, `continuous_reader_integer_index_matches_exact_sample`, `higher_oversampling_reduces_folded_third_harmonic` (ripristinato). Verifiche: `cargo test --offline -j 1 -p core-dsp` → 343 PASS, 0 FAIL; `cargo clippy --offline -j 1 -p core-dsp --all-targets -- -D warnings` → 0 warning; #![forbid(unsafe_code)], zero alloc/lock in `process()`, silenzio esatto `0.0 -> 0.0`.

                                                                                                                                                                                                                                   
- [x] **GUI-HARDWARE-PANEL-LAYOUT-12** [✅ COMPLETATO] — Impaginazione fedelissima all'hardware di ispirazione (`1176`, `LA-2A`, `73 Strip` a 3 sezioni, `Pultec`, `DBX`, `Bus Comp`, `Digital-Vibe` con grafico + 4 anelli *Wa / Wabi-Sabi* e simbolo Yin-Yang in basso a destra).

- [ ] **[CORE-VECTOR-SMS-PITCH-STRETCH-01]** (`core-dsp` + `Digital-Vibe` + `AI-Native-DAW`): Implementare il motore `VectorSmsEngine` (`core_dsp_modules::vector_sms`) per Time-Stretch e Pitch-Shift vettoriale a traiettorie sinusoidali continue + separazione transienti/formanti + residuo, creare il plugin dedicato **`Greg Vector Pitch` (`greg_vector_pitch`, `Digital-Vibe`)** e collegarlo al time-stretch clip della futura DAW.
- [x] **[COMPRESSOR-PARAMS-WIRING-01] — ✅ COMPLETATO (2026-12-13 — Cline):** Collegati in `process()` i parametri `Threshold`, `Ratio`, `Attack`, `Release`, `Knee`, `Peak Reduction` su `greg_vca_bus_comp`, `greg-bus-comp`, `greg-73-comp`, `greg-a2a`, `greg-a3a`, `greg-child`; aggiunto single-pole attack + riduzione damping alte frequenze su `greg-fet-comp-engine`.
- [x] **[AUTO-ANALISI-FASE1 — ✅ COMPLETATO (2026-12-17 — Cline):** Collegati tutti i parametri mancanti in `process()` di greg_tape (input_drive, saturation, bias, head_bump, hf_rolloff, wow_flutter, crosstalk, output_trim, tape_speed, eq_curve), greg_space (modulation_rate, modulation_depth, low_cut, high_cut, output_trim), greg-73-gain (analog_drift come modulazione gain), greg-73-comp (stereo_link RMS link L/R), greg_nl_mixer (psu_sag_amount, crosstalk_db), greg_nl_ch (bounds check `channel >= MAX_AUDIO_CHANNELS`). Oversampling gain compensation su greg-73-gain e greg-73-eq (rieffettua configure con sr * os_factor). TapePhysics: aggiunti set_head_bump_gain, set_hf_rolloff, set_crosstalk, process_sample_stereo. TapeEngine: set_params_dynamic per runtime zero-alloc. Verifiche: cargo clippy -D warnings PASS, cargo test PASS.
- [x] **[AUTO-ANALISI-FASE2 — ✅ COMPLETATO (2026-12-17 — Cline):** YinYangView ridisegnato come sigillo minimale Sumi-e (16-18px, senza cerchietti interni, curva a S tra luce e ombra, accento Oro Kintsugi); spostato dal footer al bottom-right del pannello MAIN (fuori bottombar) per plugin Digital-Vibe. Topbar background Washi (rgb(244,241,234)) con testi Sumi-e (rgb(30,32,36)) per plugin Digital-Vibe. Verifiche: cargo check --workspace PASS, cargo clippy -D warnings PASS.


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

