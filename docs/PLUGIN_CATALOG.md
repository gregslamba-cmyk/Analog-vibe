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
