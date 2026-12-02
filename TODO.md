# TODO — Analog-Vibe (Suite Plugin & Release — Collegato a `ROADMAP.md`)
Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

- [ ] **PLUGIN-HOST-GRAPH-01 — backend CLAP base implementato, integrazione prodotti aperta:** `dsp_graph` supporta porte multiple in uscita, routing multicanale e PDC; `greg_plugin_host` carica e processa CLAP reali, gestisce parametri/stato/latenza e il test fixture ha passato 20 istanze simultanee. Restano editor nativo, sidechain/porte ausiliarie, catene per banda e patchbay libera in `greg_bay`; il crossover del rack ha ancora bande/frequenze fisse. Dettagli aggiornati in `doit.txt`.
- [x] **CHANNEL-STRIP-73-01:** completare il riuso effettivo degli engine nei wrapper standalone e nel strip; poi chiudere oversampling, linking/modalità canale, filtri e ascolto sidechain, inversione, analog drift, ordine commutabile e validazione host 1–8 canali. Prossimo task atomico pronto per Cline: `CHANNEL-STRIP-73-02` (wrapper gain → `PreampEngine`). **Completato CHANNEL-STRIP-73-02:** wrapper `greg-73-gain` ora usa `greg-73-gain-engine::PreampEngine`; test equivalenza PASS; build release PASS; clap-signal-host PASS. **Completato MIG-73-EQ-ENGINE-01:** wrapper `greg-73-eq` ora usa `greg-73-eq-engine::EqEngine`; test equivalenza PASS; build release PASS; clap-signal-host PASS. **Completato MIG-73-COMP-ENGINE-01:** wrapper `greg-73-comp` ora usa `greg-73-comp-engine::CompressorEngine`; test equivalenza PASS; build release PASS; clap-signal-host PASS. **Completato MONOENGINE-VERIFY-01:** grep conferma zero duplicati DSP (`DiscretePreamp`/`InductorEq`/`VcaBusComp` solo negli engine); `greg-73-strip` dipende dai 3 engine rlib; test 8 pacchetti PASS (14 test); clippy `-D warnings` 0 warning. Prossimo task atomico: `REFAC-A2A-ENGINE-01` (estrazione `greg-a2a-engine` rlib).
- [x] **REFAC-A2A-ENGINE-01 — ✅ COMPLETATO — Cline:** Creata crate rlib `greg-a2a-engine` con `A2aEngine<f64>` (OptoCell, sidechain HPF, detector surround-aware Silverface/Vintage). Wrapper `greg-a2a` migrato a `engines: [A2aEngine<f64>; MAX_AUDIO_CHANNELS]`; `initialize()` fallisce se `configure()` restituisce Err. Aggiunti test regressione (revisioni, canali, gain reduction, silenzio 0.0→0.0, sample rate). Crate aggiunto a workspace `Cargo.toml`.
- [x] **CLAP-HOST-AND-SUMMING-FIX:** ✅ FASE 1 COMPLETATA — ordine lifecycle CLAP, percorso predefinito `libgreg_fet_comp.so`, rami Clippy consolidati e gestione errori report corretta in `clap-signal-host`; `analog_summing.rs` compila con integrazione colorazione preservata. `cargo test --offline -p core-dsp` (321 unit + 6 pdc + 1 doctest), `cargo test --offline -p clap-signal-host`, clippy all-targets `-D warnings` → 0 warning.
- [ ] **Core audit NERO/ROSSO:** ripristinare la build summing, bonificare zero-alloc/panic in routing/phase alignment e rendere `ConsoleMixer` robusto per blocchi arbitrari e mute/solo.
- [ ] **Plugin audit:** correggere routing stereo `greg_nl_mixer`, soglia/inviluppo `greg-gate`, multicanalità `greg-73-gain`/`greg-73-eq` e telemetria `greg-tape`.
- [ ] **GUI audit:** rendere Toggle/Enum interattivi, correggere l'angolo delle RotaryKnob, collegare toolbar A/B/preset e chiarire i layout JSON plugin vuoti.
- [ ] **GUI plugin 73:** implementare editor reali per `greg-73-gain` e `greg-73-eq`, attualmente privi di widget.
- [x] **OUTPUT-COLOR-RT-FIX:** modulo standalone `ConsoleOutputColor` f64/zero-alloc/silenzio esatto; core-dsp test offline 323 passati, 1 ignorato; Clippy all-targets 0 warning; build release e installazione di `greg_a2a.clap`, `greg_fet_comp.clap`, `greg_nl_mixer.clap` verificati. L'integrazione nel `ConsoleMixer` resta un task separato.
- [ ] **v1.0:** Completare test reali d'ascolto in REAPER sui 18 plugin installati (sessione DAW PDAW-1)
- [ ] **v1.0:** Eseguire packaging multi-formato (`scripts/package_all_formats.sh` → CLAP, VST3, LV2, AUv2)
- [x] **Installazione & Validazione:** 18 plugin `.clap` installati in `~/.clap/Analog-vibe/` e verificati `clap-signal-host` 18/18 PASS
- [x] **GREGBAY-UI-WIRE-03:** Integrazione `PatchCanvasView` nell'editor `greg_bay` con selettori 4-slot, mapping preset ↔ cavi, `std::panic::catch_unwind` in GUI, zero alloc audio, `clap-signal-host` PASS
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