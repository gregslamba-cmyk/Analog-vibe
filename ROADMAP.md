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

## Ricerca & Tecnologie Game-Changer v2.0 (Post-Suite v1.0)
- **Vector Timbral Morphing & Formant Transfer (`vector_sms`):** Interpolazione continua delle traiettorie armoniche `[freq(t), amp(t), phase(t)]` e trasferimento dell'inviluppo formantico tra sorgenti diverse senza latenza neurale.
- **Acoustic De-Reverb & Direct/Diffuse Un-Mixing:** Separazione tra suono diretto coerente (transienti + parziali sinusoidali) e riflessioni tardive diffuse per recuperare riprese in ambienti non trattati.
- **Transient / Sustain Split EQ (`transient_splitter` + `ZdfSvf`):** Equalizzazione chirurgica indipendente per la sola fase di attacco impulsivo (*Transient*) e per il corpo (*Sustain*).
- **Physical Waveguide & Modal Body Modeling:** Risonatori fisici a guide d'onda e sintesi modale in `f64` (piastre, molle, casse armoniche e risonanza simpatica eccitabile da audio o MIDI).
- **Wave Digital Filters (WDF — Bidirectional Circuit Modeling):** Simulazione bidirezionale tensione/corrente dei componenti non-lineari (valvole, diodi, induttori) con accoppiamento dinamico d'impedenza tra stadi.
- **Dynamic Volterra Kernels (Multi-Tone Memory):** Cattura della memoria non-lineare multi-frequenza per coesione armonica naturale su bus complessi.
- **Sub-Sample Fractional Delay & All-Pass Phase Linearization:** Allineamento temporale sub-campione (`1/64` sample) e compensazione di fase per zero comb-filtering in parallelo e multi-mic.
- **Perceptual Bark-Band Micro-Dynamic Contrast & Front-to-Back Depth:** Esaltazione del micro-dettaglio armonico e decorrelazione micro-temporale (`0.05–0.4 ms`) per profondità 3D senza riverbero e piena compatibilità mono.

## Laboratorio Sperimentale & R&D Avanzato (Post-v2.0 — Solo Prototipazione Controllata)
*Nota operativa: queste tecnologie restano isolate in fase sperimentale e verranno prototipate in `core-dsp` solo dopo il completamento e la validazione completa delle suite principali (`Analog-Vibe`, `Digital-Vibe`, `Mastering-Vibe`).*

1. **Thermodynamic Air & Viscous Boundary-Layer Physics (Priorità Alta — CPU < 0.2%, Zero Latenza):**
   - Equazioni differenziali adiabatiche ($PV^\gamma$) e strato limite viscoso in `f64` campione per campione per arrotondare naturalmente le creste dei transienti e dare setosità acustica da sala reale.
2. **Riemannian Phase-Space Trajectory Shaping (Priorità Alta — CPU ~0.4%, Zero Latenza):**
   - Limitazione geodetica liscia nello spazio delle fasi $(x, \dot{x}, \ddot{x})$ (velocità e accelerazione dell'onda) per densità RMS estrema nel mastering senza clipping né durezza digitale.
3. **Information-Theoretic Entropy & Complexity Sculpting (Priorità Media — CPU ~1.5–2.5%, Latenza STFT):**
   - Separazione basata sull'entropia locale di Shannon tra struttura musicale coerente e caoticità stocastica (stanza/riverbero/confusione) per trasparenza e de-reverb in `Digital-Vibe` / `Creator-Vibe`.
4. **Acoustic Optimal Transport — Wasserstein Spectral Redistribution (Ricerca Esplorativa v3.0 — CPU ~4–6%):**
   - Redistribuzione conservativa dell'energia lungo le traiettorie armoniche invece del taglio/boost verticale statico (zero ringing, zero perdita di energia).
- **Fractional Calculus DSP ($D^\alpha$, CPU ~0.5%, Zero Latenza):** Filtri a pendenza continua non-intera (es. `3.7 dB/oct`) e inviluppi viscoelastici a memoria distribuita per code di rilascio organiche.
- **Port-Hamiltonian Energy-Conserving Systems (CPU ~0.6–1.0%, Zero Latenza):** Formulazione hamiltoniana passiva per circuiti non-lineari e risonatori sotto modulazione veloce a velocità audio con stabilità energetica garantita.
- **Lie-Group Geodesic Modulation on $SO(2)/SU(2)$ (CPU < 0.2%, Zero Latenza):** Trasporto parallelo di fase e ritardo per chorus/phaser/rotary a energia costante senza svuotamento del centro stereo.
- **Koopman Operator Orthogonal Linearization (CPU ~0.4–0.7%, Zero Latenza):** Proiezione su basi ortogonali di Chebyshev/Legendre per saturazione armonica controllata e linearità di fase senza oversampling estremo.

### Rappresentazioni del Segnale Avanzate (Attuali & Frontiera R&D)
- **Constant-Q / Wavelet Transform (CQT — Attuale, Alta Risoluzione Logaritmica):** Alta risoluzione in frequenza sulle basse (`40–100 Hz`) e alta risoluzione temporale sub-millisecondo sulle alte (`10–20 kHz`) senza pre-echo sui transienti.
- **Synchrosqueezing Transform (SST — Attuale, Fase Istantanea Invertibile):** Concentrazione chirurgica dell'energia armonica tramite derivata della fase per isolamento/rimozione di singole parziali senza sfasamenti.
- **2D Modulation Spectrum ($f_{\text{acustica}} \times f_{\text{modulazione}}$ — Frontiera):** Separazione geometrica tra transienti, vibrato naturale, riverbero di stanza e rumore nello spazio delle modulazioni d'inviluppo (`0.5–200 Hz`).
- **Sparse Gabor Atomic Dictionaries / Matching Pursuit (Frontiera):** Scomposizione in atomi tempo-frequenza adattivi senza finestre rettangolari fisse per time-stretch e pulizia privi di *phasiness*.

## Studio GUI Standalone Previewer & Visual Inspector (Post-v1.0)
- **Windowed Standalone Preview (`examples/preview.rs`):** Apertura finestra grafica nativa Vizia/`baseview` per qualsiasi plugin senza DAW, con generatori simulati di telemetria (`IN/OUT/GR/Saturation`) per testare balistica VU meter e bagliore valvolare.
- **Alignment Grid (`8 px`) & Hot-Reload Asset PNG:** Sovrapposizione griglia di allineamento e ricaricamento immediato delle texture `assets/hardware_skins/` e `assets/wa_skin/` durante il tuning visivo.
- **Automated Headless Screenshot & Layout Audit (`--screenshot`):** Esportazione automatica di screenshot PNG ad alta risoluzione per ciascun plugin (documentazione, catalogo e regressione visiva).

## Studio GUI Builder, Smart Guides & Auto-Doc Screenshotter (Post-v1.0)
- **Windowed Standalone Preview (`examples/preview.rs`):** Apertura finestra grafica nativa Vizia/`baseview` per qualsiasi plugin senza DAW, con simulatori telemetria (`IN/OUT/GR/Saturation`) per balistica VU meter e bagliore valvolare.
- **Drag-and-Drop PNG Asset Palette (`assets/hardware_skins/` & `assets/wa_skin/`):** Barra laterale con miniature dei pannelli, manopole, VU meter, tasti e valvole trascinabili direttamente sul canvas.
- **Smart Magnetic Construction Guides (`8 px` Grid & Center Snap):** Linee di costruzione magnetiche automatiche per allineamento al millimetro tra centri, bordi e spaziature dei controlli.
- **CLAP Parameter Inspector & Visual Binder:** Elenco interattivo dei parametri reali esposti dal plugin CLAP per associare con un clic ciascun elemento grafico PNG al rispettivo parametro (`param_id`), con export diretto del layout.
- **Automated Documentation Screenshotter (`--screenshot`):** Generazione automatica di screenshot PNG ad alta risoluzione (`MAIN` e `+ ADV`) per manuali utente e catalogo suite.
- **Integrated Live Audio Player & Test Loop:** Riproduzione diretta di loop di batteria/voce/Pink Noise nel builder per testare suono, balistica VU e bagliore valvolare in tempo reale senza DAW.
- **Undo/Redo (`Ctrl+Z`/`Ctrl+Y`) & Quick Duplicate (`Ctrl+D`):** Cronologia illimitata e duplicazione istantanea dei controlli allineati.
- **Text Overlap & Bounds Linter:** Evidenziazione visiva automatica di etichette tagliate o sovrapposte ai bordi dei widget prima della compilazione.
- **One-Click Rust Code Export:** Generazione diretta del codice Rust `LayoutCtx` / `TextureStore` pronto per il plugin senza trascrizione manuale.
- **Live Bridge with `clap-signal-host`:** Verifica automatica che ogni widget abbinato nel builder modifichi realmente il segnale audio (`Test All Controls`), anteprima live della curva White Noise / Armoniche `H2..H7` mentre si ruotano le manopole e generazione congiunta di screenshot GUI + report tecnico.

## Analizzatore Hardware Reale & Loopback I/O (`clap-signal-host --hardware-loopback`)
- **Physical Audio Interface Loopback (PipeWire / JACK / ALSA):** Emissione dei segnali di prova (White/Pink Noise, Drum Burst, Sweep, Multi-Tone) verso uscite analogiche reali della scheda audio e registrazione simultanea degli ingressi con calibrazione automatica della latenza round-trip.
- **Hardware vs Plugin Side-by-Side Comparison (`--compare-hw`):** Sovrapposizione diretta nei report SVG di curva di risposta, armoniche `H2..H7`, inviluppo transiente e profilo psicoacustico di Bark tra un'unità hardware reale e il corrispondente plugin CLAP.
- **Hardware Signature Capture (`--capture-profile`):** Esportazione della risposta fisica misurata in un profilo JSON di riferimento per validazioni offline ripetibili.

- **Opzione `Panel Wear: Mint | Studio Aged` (`greg_gui_core`):** Layer procedurale `femtovg` disattivabile in `+ ADV` sopra i pannelli PNG per simulare patina d’uso reale (vignettatura bordi, alone dita intorno alle manopole, micro-graffi deterministici e riflesso vetro VU).
- **Bidirectional Current-Voltage Circuit Modeling (WDF + Port-Hamiltonian Coupling):** Estensione della fisica analogica in `core-dsp` con accoppiamento bidirezionale corrente/tensione tra stadi (valvole, trasformatori, condensatori di accoppiamento e rail di alimentazione) per variazione dinamica dell'impedenza sotto carico.
