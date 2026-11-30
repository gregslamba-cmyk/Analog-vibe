# TODO — Analog-Vibe (Suite Plugin & Release — Collegato a `ROADMAP.md`)
Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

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
- [x] **P2-16:** Fix gain-reduction telemetry (ROSSO) — `GuiTelemetry.set_gr_and_phase()` aggiunto nel `process()` di `greg_fet_comp` (GR era bloccato a 0); gli altri plugin compressori/limiter (greg-vca-bus-comp, greg-limiter, greg-bus-comp, greg-child, greg-gate, greg-a2a, greg-a3a, greg_bay, greg_tape, greg_space, greg-vca-comp-160/165) scrivono già `set_gr_and_phase`. `greg_fet_comp` build+clippy+clap-signal-host PASS; suite completa 24/24 PASS.
    - [ ] Dropdown/EnumSwitch parametro: i widget in `crates/greg_gui_core/src/lib.rs` invocano già `begin_set_parameter/set_normalized_value/end_set_parameter` (EnumSwitch clic+doppio-clic reset; DropdownSelect scelta con `set_normalized_value`). Verifica finale GUI in corso.
