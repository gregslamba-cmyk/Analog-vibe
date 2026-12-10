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

## REGOLA OBBLIGATORIA DI COLLAUDO ACUSTICO PRIMA DI CHIUDERE UN TASK DSP
- Nessun task che modifica un engine DSP (`core-dsp` o `plugins/*-engine`) può essere considerato completato senza aver eseguito e verificato i numeri fisici reali:
  1. **Schiacciamento / Dinamica Reale**: su compressori/limiter, con Threshold al minimo e Ratio alta, `GR` reale `>= 18 dB` su burst a `-12 dBFS` e `auto_makeup` OFF di default.
  2. **Finestra Progressiva dell'Attacco**: il picco nei primi `2 ms` di un burst percussivo con `Attack` lento (`30 ms`) deve superare di almeno `+6 dB` il picco con `Attack` veloce (`0.1 ms`).
  3. **Alte Frequenze Aperte (`>= 28 kHz`)**: nessuna attenuazione parassita alle alte (`16 kHz` entro `±0.5 dB` rispetto a `1 kHz` in assenza di saturazione estrema) e centroide spettrale preservato.
  4. **Headroom Sicuro**: nessun picco d'uscita oltre `+18 dBFS` a guadagni nominali (anti auto-mute DAW).
  5. **Esecuzione `clap-signal-host`**: quando il binario release del singolo plugin è compilato (`cargo build --release -j 3 -p <plugin> -p clap-signal-host`), eseguire `./target/release/clap-signal-host target/release/lib<plugin>.so` e riportare i valori misurati nel riepilogo finale.

## REGOLA INVALICABILE DI VALIDAZIONE CLI (`verify-plugin-cli`)
- Prima di chiudere qualsiasi task su un plugin (`plugins/*`), Cline DEVE compilare il binario release (`cargo build --release --offline -j 3 -p <plugin_crate>`) ed eseguire obbligatoriamente dal terminale:
  `$HOME/.local/bin/verify-plugin-cli <plugin_id> target/release/lib<plugin_crate>.so`
- Nessun plugin può essere dichiarato completato finché `$HOME/.local/bin/verify-plugin-cli` non esce con `EXIT=0` (superando `plugin-tester --report`, `gui-tester`, `clap-validator`, `pluginval` e installando automaticamente `<plugin_id>.clap` in `$HOME/.clap/Analog-vibe/`).
- È severamente vietato modificare o ricompilare i binari sigillati `$HOME/.local/bin/plugin-tester`, `$HOME/.local/bin/gui-tester` e `$HOME/.local/bin/verify-plugin-cli` per far passare un plugin: si corregge esclusivamente il codice DSP o GUI del plugin sotto esame.


## REGOLA INVALICABILE DI VALIDAZIONE CLI (`verify-plugin-cli`)
- Prima di chiudere qualsiasi task su un plugin (`plugins/*`), Cline DEVE compilare il binario release (`cargo build --release --offline -j 3 -p <plugin_crate>`) ed eseguire obbligatoriamente dal terminale:
  `$HOME/.local/bin/verify-plugin-cli <plugin_id> target/release/lib<plugin_crate>.so`
- Nessun plugin può essere dichiarato completato finché `$HOME/.local/bin/verify-plugin-cli` non esce con `EXIT=0` (superando `plugin-tester --report`, `gui-tester`, `clap-validator`, `pluginval` e installando automaticamente `<plugin_id>.clap` in `$HOME/.clap/Analog-vibe/`).
- È severamente vietato modificare o ricompilare i binari sigillati `$HOME/.local/bin/plugin-tester`, `$HOME/.local/bin/gui-tester` e `$HOME/.local/bin/verify-plugin-cli` per far passare un plugin: si corregge esclusivamente il codice DSP o GUI del plugin sotto esame.


## REGOLA INVALICABILE DI VALIDAZIONE CLI + VALIDATORI UFFICIALI (`verify-plugin-cli`)
- Prima di chiudere qualsiasi task su **OGNI** plugin (`plugins/*`), Cline DEVE compilare il binario release (`cargo build --release --offline -j 3 -p <plugin_crate>`) ed eseguire obbligatoriamente dal terminale:
  `$HOME/.local/bin/verify-plugin-cli <plugin_id> target/release/lib<plugin_crate>.so`
- La pipeline di validazione obbligatoria per **ogni plugin** comprende tutti e 4 i livelli in sequenza:
  1. `$HOME/.local/bin/plugin-tester <so> --report` (misure DSP reali, qualità acustica, Punch/EQ/Gain/Saturation, stabilità RT)
  2. `$HOME/.local/bin/gui-tester <plugin_id>` (scienza del colore OKLCH, 60-30-10, Squint check, Legge di Miller, clearance >= 14 px, HiDPI)
  3. `clap-validator validate <so>` (conformità ufficiale specifica CLAP)
  4. `pluginval --strictness-level 8 --validate <so>` (stress test ufficiale DAW host)
- Nessun plugin può essere dichiarato completato o pronto per Reaper finché `$HOME/.local/bin/verify-plugin-cli` non esce con `EXIT=0` installando automaticamente `<plugin_id>.clap` in `$HOME/.clap/Analog-vibe/`.
- È severamente vietato modificare i binari sigillati (`chmod 555`) in `$HOME/.local/bin/`: si corregge esclusivamente il codice DSP o GUI del plugin sotto esame.

