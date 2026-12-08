
# CHANGELOG — Analog-Vibe Suite (2026-12)

## [Release 2026-12] — Verified & Released

- **GUI-HARDWARE-LAYOUTS-BLOCK-1 — Completato:** restyling fondamenta `crates/greg_gui_core` (manopole valore reale, track Ore 12, stili 2.5D per ogni `KnobStyle`; switch cliccabili con testo valore dentro il box accanto al LED; `AnalogVuMeter` crema/ambra -20..+3 VU con zona rossa e riflesso vetro; rimossa colonna IN a sinistra, `MaterialBackdropView` con 4 viti Torx) + frontpaneli `MAIN` hardware per `greg_fet_comp`, `greg-a2a`, `greg-a3a`, `greg-child` (`DC Thresh` wired), `greg-bus-comp`, `greg_vca_bus_comp`, `greg-plugtec` (`Bandwidth` wired); ceiling uscita +18 dBFS + test su `greg-fet-comp-engine`. `cargo check --offline -j 3 --workspace` EXIT=0; `cargo clippy --offline -j 3 -p greg_gui_core -p greg-fet-comp-engine --all-targets -- -D warnings` 0 warning.

- **Item 12 MOD-PREAMP-610-01** — Completato: migrazione engine rlib per `greg_pre_610`, `greg_pre_610_engine`, API allineate a `nih-plug`/`greg_gui_core`. Parametro **Bypass** bloccato (`#[id="bypass"]`, `BoolParam::new("Bypass", false).make_bypass()`).
- **Layout MAIN hardware panel finalizzato** per plugin rimanenti: `greg-plugtec`, `greg-child`, VCA comps (`vca_comp_160/165`), `greg_tape`, console strip (`greg-73-strip`), moduli Digital-Vibe (Surgical EQ, Limiter, Gate, Phase, MS Encoder/Decoder, Space) con tema ZenMinimal.
- Build release `-j 3 --workspace` PASS, `cargo clippy --all-targets -D warnings` → 0 warning, `clap-signal-host` **27/27 PASS** su tutti i `libgreg_*.so`.
- `.so` files copiati in `~/.clap/Analog-vibe/greg_*.clap`; 18 plugin `.clap` installati e validati.
- GUI 2D attiva di default, Yin-Yang footer solo su Digital-Vibe, zero allocazioni/lock thread audio, `#![forbid(unsafe_code)]`.
- **Standardizzazione pannelli `+ ADV` (tutti i plugin):** cassetto `+ ADV` a tutta altezza (`Stretch(1.0)`), rimossi box testo inutili `Oversampling & Timing` / `Sidechain & Routing`; barra bassa unica (32 px) con `Meter View` + `Link Mode` e pulsanti stilizzati (sfondo hardware scuro su Analog-Vibe, carta Washi `rgb(235,230,220)` con bordo Sumi-e su Digital-Vibe); sfondo Washi `rgb(244,241,234)` su tutto il cassetto per Digital-Vibe. Riempiti i 6 pannelli `+ ADV` vuoti (`greg-plugtec`, `greg_tape`, `greg-surgical-eq`, `greg-class-a-preamp`, `greg_bay`, `greg_multiband_rack`) e puliti i duplicati del frontale in `greg-a2a`, `greg-a3a`, `greg-bus-comp`, `greg_fet_comp`, `greg-73-eq`, `greg-73-gain`, `greg_vca_bus_comp` (solo controlli tecnici secondari: `oversampling`, `sidechain_*`, `analog_drift`, `transformer_iron`, `bypass`, `invert_left`, `invert_right`).
- Task `P0-11 FIX-DYN` (dynamics.rs), `P0-10 Bonifica marchi enum core-dsp`, `NERO-1 feedback_matrix`, etc., completati al 100%.

- **[COMPRESSOR-MATH-AND-HF-RESCUE-01] — Completato:** taratura Threshold/Attack/Release e ripristino alte frequenze su tutti i compressori (`2500`, `4000G`, `1176`, `160/165`): `attack` già in ms su `greg_vca_bus_comp` (rimosso `* 1000.0`); `detector_offset_db` 22.0 / 18.0 (0 VU = -18 dBFS) sui bus engine; `threshold_db` default -26.0 e recupero uscita `* 1.15` sul FET engine; inviluppo attack/release reale da `attack_ms`/`release_ms` sul 160/165 engine; detector dB corretto (mean-square via `10*log10`); rilevamento picco istantaneo `level = key.abs()` sul bus engine; Miller roll-off dei `SolidStateStage` portato a >= 28 kHz (clampato sotto Nyquist) in `core-dsp`. Aggiunti 9 test di regressione (GR >= 18 dB su burst -12 dBFS; finestra transiente >= +6 dB sui primi 2 ms; risposta 16 kHz entro ±0.5 dB). `cargo test --offline -j 3` sui 5 crate PASS; `cargo clippy --offline -j 3 --workspace --all-targets -- -D warnings` → 0 warning.

- **[GUI-PHOTOREAL-TEXTURE-01] — Completato:** prima GUI fotorealistica completa sul plugin pilota `Greg 1176 FET` (`crates/greg_gui_core` + `plugins/greg_fet_comp`). Nuovo modulo `texture_skin.rs` con `TextureStore` (asset PNG embeddati via `include_bytes!`, decodifica `image::load_from_memory`, `ImageId` in `OnceLock` per contesto `femtovg` senza ricarico per-frame, fallback sicuro), widget `TexturedKnob` (rotazione 135°..405° indice Ore 12 + readout dB/ms), `TexturedVuMeter` (ago balistico da telemetria), `TexturedPushBank`/`draw_push_bank` (bancate Ratio/Meter `btn_on`/`btn_off`), `TexturedToggle` (levetta `toggle.png` + gioiello `jewel.png`), `PanelBg` (sfondo `panel.png`). Asset in `assets/greg_fet_comp/` (10 PNG, zero asset esterni). Editor riscritto: sfondo rack grafite, 4 manopole texturate, bancate Ratio/Revision cliccabili, levetta Bypass, spia gioiello, VU texturizzato. `cargo check --offline -j 3 -p greg_gui_core -p greg_fet_comp` EXIT=0; `cargo clippy --offline -j 3 -p greg_gui_core -p greg_fet_comp --all-targets -- -D warnings` → **0 warning**.

- **[PILOT-1176-GREEN-01] — ✅ COMPLETATO / VERDE:** `tools/clap-signal-host` completato con il banco di collaudo esteso: fix matematico `measure_pink_noise_tilt` (0.00 dB su pass-through, energia media su bande logaritmiche/Bark in vs out) e `measure_polyphonic_imd` (<1e-6, finestra Hann, bins esatti 4 note [110,277,330,494] Hz + armoniche 2f/3f escluse). Aggiunti 9 nuovi test: `psycho_bark_tonal_balance` (24 bande Bark + ISO 226 a 78 Phon), `psycho_harshness_index` (2.5..6 kHz dispari vs H2/H4), `psycho_transient_clarity` (MaskingModel temporale), `acoustic_white_noise_spectrum` (rumore bianco -18 dBFS, SVG 2 linee INPUT ciano #3BC7E5 / OUTPUT ambra #E5A93B), `acoustic_mono_and_surround_channels` (1/6/8 ch con isolamento LFE), `acoustic_automation_smoothness`, `acoustic_overload_recovery`, `acoustic_samplerate_invariance` (44.1 vs 96 kHz), `acoustic_live_play_modulation`. `core_dsp::psychoacoustics` esteso con `hz_to_bark`, `BARK_BANDS` (24), `SpecificLoudness` (Sone) e `MaskingModel`. `clap-signal-host --report` su `greg_fet_comp`: **15/15 PASS, exit code 0**. `cargo clippy --offline -j 3 ... -- -D warnings`: **0 warning**. `.clap` installato in `~/.clap/Analog-vibe/greg_fet_comp.clap`.

---

## Recent Changes (Dec 2026)

| Date | Item | Status |
|------|------|--------|
| 2026-12-03 | GUI-HARDWARE-MAIN-YINYANG-01 | ✅ COMPLETATO |
| 2026-12-06 | GUI-HARDWARE-PANEL-LAYOUT-12 (toolbar multicanale) | ✅ COMPLETATO |
| 2026-12-07 | +ADV-PANEL-STANDARD-01 — Standardizzazione cassetto `+ ADV` (tutta altezza, barra bassa Meter/Link, Washi/Analog styling, pannelli vuoti riempiti e duplicati rimossi) | ✅ COMPLETATO |
| 2026-12-07 | VALIDATOR-SAFETY-01 (FFI null-check) | ✅ COMPLETATO |
| 2026-12-08 | SPATIAL-MONO-TO-STEREO-01 | ✅ COMPLETATO |
| 2026-12-09 | MOD-PREAMP-610-01 (engine migration + Bypass flag) | ✅ COMPLETATO |
| 2026-12-10 | GRAPH-SIDECHAIN-LINK-01 | ✅ COMPLETATO |
| 2026-12-11 | ZERO-BRAND-DEDUP-01 | ✅ COMPLETATO |
| 2026-12-13 | GUI-HARDWARE-PANEL-LAYOUT-FINAL (remaining plugins) | ✅ COMPLETATO |
| 2026-12-13 | COMPRESSOR-PARAMS-WIRING-01 (Threshold/Ratio/Attack/Release/Knee/Peak Reduction wiring + single-pole attack + HF damping on FET engine) | ✅ COMPLETATO |
| 2026-12-13 | GUI-PHOTOREAL-POLISH-15 (2.5D knob draw, dark hardware topbar, TubeGlowWindow, Washi theme) | ✅ COMPLETATO |
| 2026-12-17 | AUTO-ANALISI-FASE1 — Collegati parametri mancanti in `process()` (greg_tape: tutti i parametri nastro; greg_space: modulation_rate/depth, low_cut/high_cut, output_trim; greg-73-gain: analog_drift; greg-73-comp: stereo_link RMS; greg_nl_mixer: psu_sag_amount, crosstalk_db; greg_nl_ch: bounds check) | ✅ COMPLETATO |
| 2026-12-17 | AUTO-ANALISI-FASE1 — Oversampling gain compensation su greg-73-gain e greg-73-eq (rieffettua configure con sr * os_factor) | ✅ COMPLETATO |
| 2026-12-17 | AUTO-ANALISI-FASE1 — TapePhysics: aggiunti set_head_bump_gain, set_hf_rolloff, set_crosstalk, process_sample_stereo; TapeEngine: set_params_dynamic per runtime zero-alloc | ✅ COMPLETATO |
| 2026-12-17 | AUTO-ANALISI-FASE2 — YinYangView ridisegnato come sigillo minimale Sumi-e (16-18px, senza cerchietti interni, curva a S); spostato dal footer al bottom-right del pannello MAIN | ✅ COMPLETATO |
| 2026-12-17 | AUTO-ANALISI-FASE2 — Topbar background Washi (rgb(244,241,234)) per plugin Digital-Vibe | ✅ COMPLETATO |
| 2026-12-08 | UNIFIED-ACOUSTIC-TEST-BENCH-01 — Banco acustico unificato black-box in `clap-signal-host` (Pink Noise, Drum Burst, Deep Crush, Polyphonic IMD, Release timing, H2-H7) + flag `--report` CSV/HTML; fix `db_to_linear` in `clap-validator-host` | ✅ COMPLETATO |
| 2026-12-07 | GUI-PHOTOREAL-TEXTURE-01 — Photorealistic textured GUI on Greg 1176 FET (femtovg image assets) | ✅ COMPLETATO |

---

*Copyright (c) 2026 Alberto Gregorio Ferraris. All rights reserved.*