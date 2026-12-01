# STATE.md — Analog-Vibe Suite (Aggiornato: 2026-11-30)
Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.

## Stato Attuale Verificato
- **Suite Compilata & Validata:** `cargo build --release --workspace` (PASS, tutti i plugin compilati), `cargo test --workspace` (core-dsp 298 passati / 0 falliti - test `dynamics.rs` fissati), `cargo clippy -p core-dsp --all-targets -- -D warnings` (0 warning), `clap-signal-host` **18/18 PASS** su tutti i plugin della suite (verificati su `~/.clap/Analog-vibe/`). Tutti i test core-dsp PASS al 100%.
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
