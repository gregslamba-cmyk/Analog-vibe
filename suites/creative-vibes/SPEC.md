# Suite `Creative-Vibe` — Strumenti, Campionatori & Effetti Modulari Componibili

> **Architettura:** Basata su `core-dsp` (`f64`, `#![forbid(unsafe_code)]`, zero allocazioni sul thread audio), `greg_gui_core` (`LayoutProvider`) e sul modello **"plugin del plugin"** (`ChannelStageModule` + profili `.gstrip.toml` / `.json` scambiabili). Zero marchi registrati nei nomi esposti.

## 1. Strumenti, Campionatori & Groovebox
- **Campionatore Multi-Strumento (`greg_sampler_pro`):** Motore di campionamento polifonico con streaming da disco (`disk_streamer`), round-robin, key-switching, filtri ZDF, inviluppi multi-stadio, importazione formati aperti (SFZ / WAV / FLAC) e bridge di compatibilità per librerie commerciali standard.
- **Synth Wavetable & Modulare Avanzato (`greg_poly_wavetable`):** Oscillatori wavetable ad alta risoluzione anti-aliased, modulazione FM/AM/Phase, matrice di modulazione drag-and-drop e filtri multi-modo (`ZdfSvf`).
- **Groovebox & Drum Sampler (`greg_mpc_groove`):** Basato su `mpc_sampler_engine` con 16 pad sensibili alla velocity, slice automatico dei loop, note-repeat, swing classico e uscita multi-bus.
- **Acid Bassline 303 (`greg_acid_303`):** Oscillatore dente di sega/quadra, filtro ladder risonante 18/24 dB con accento, slide analogico e sequencer interno 16/32 step.
- **Analog Drum Machine 808/909 (`greg_drum_808` / `greg_drum_909`):** Sintesi fisica analogica pura dei singoli generatori percussivi (cassa con decay esteso, rullante, clap, hi-hat metallici, tom) + uscite separate.
- **Synth Vintage Ladder & Polifonici (`greg_mono_ladder`, `greg_poly_analog`):** Emulazione di circuiti discreti a transistor/OTA, drift termico (`analog_variance`), unisono stereo e arpeggiatore smart (`midi_processor`).

## 2. Effetti Creativi & Multi-FX Componibili ("Plugin del Plugin")
- **Moduli Scambiabili (`ChannelStageModule` / `.gstrip.toml`):** Ogni effetto creativo (`greg_destroyer`, `greg_mod_studio`, `greg_ambient_designer`, `greg_granular_fx`, `greg_spectral_resynth`) espone slot modulari intercambiabili dove l'utente può combinare, riordinare e condividere catene di filtri, distorsori, modulazioni e riverberi tramite file `.toml`/`.json`.
- **Resintesi & Timbre Transfer Neurale Offline (`NeuralResynthWorker`):** Elaborazione `.onnx` su thread separato offline (mai nel callback audio real-time) per trasformazione timbrica e design sonoro avanzato.
