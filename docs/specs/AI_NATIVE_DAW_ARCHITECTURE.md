# Relazione Tecnica — AI-Native DAW (Architettura Futura)

> **Vincolo Fondamentale:** Tutte le fondamenta DSP ed engine devono essere basate su `core-dsp` (evoluzione `Rust-DSP-Core`), `greg_plugin_host` e `greg_gui_core`; se un modulo manca nel core, lo si crea direttamente nel core.

---

## 1. Principi Fondamentali del Sistema
- **Architettura 100% Modulare & Formato Modulo Sostituibile:** Ogni pezzo nella DAW (tracce, mixer, editor, motore di rendering, synth, sampler, effetti) è un modulo sostituibile con un altro tramite un formato modulo dedicato, oppure estendibile per aggiungere nuove funzioni alla DAW.
- **Patchbay Synth/Sampler & Librerie DSP Esposte (`MonoEngine` + Mini-Linguaggio):**
  - Patchbay integrata per costruire i propri sintetizzatori e sampler modulari.
  - Librerie core (`MonoEngine`, `SpatialEngine` e primitive `core-dsp`) messe a disposizione dell'utente per programmare i propri effetti — esportabili e scambiabili — anche tramite un piccolo linguaggio di programmazione DSP dedicato (sandboxed e real-time safe).
- **Editing Non Distruttivo & Revisione Umana (Staging AI):** Nessuna operazione (editing audio/MIDI, split, tempo/pitch, demix o generazione AI) altera mai i file sorgente o sovrascrive tacitamente l'arrangiamento. L'AI opera in modalità *staging/proposta* (anteprima ascoltabile su layer/lane o bozza di partitura) e applica modifiche solo su conferma esplicita o merge selettivo dell'utente.
- **Real-Time Safety & CPU Overload Stop:** Il thread audio rispetta rigorosamente i vincoli di `core-dsp` (elaborazione interna fino a `f64` floating-point, zero allocazioni dinamiche, zero lock bloccanti o syscall nel callback audio). In caso di **CPU overload**, il motore interviene in modo controllato (stop/protezione immediata del flusso per evitare XRUN incontrollati o rumore dannoso, con notifica chiara e ripristino guidato).
- **Sandbox per Progetto (`Reference/` isolata):** Isolamento e perimetro pulito per ciascun progetto, con cartella dedicata `Reference/` per brani di riferimento o materiali di supporto separati dai media attivi della sessione.
- **Everything-is-Config:** Configurazioni, profili non lineari (canale e somma), shortcut, macro, mappe control surface MIDI, temi e layout GUI sono rappresentati in file testuali strutturati (`.toml`/`.json`), versionabili, esportabili e scambiabili.

---

## 2. Motore Audio, Routing, Rete e Hardware I/O
- **Grafo a Matrice & Omni-Track Illimitati:** Struttura a grafo dinamico di canali e mandate con **patchbay integrata** e **Plugin Delay Compensation (PDC) al singolo campione**. Numero di canali illimitato (limitato solo dalla potenza hardware disponibile). Ogni traccia è universale (*Omni-Track*): può contenere audio, MIDI, strumenti e processori, operare in mono, stereo o multicanale/surround/immersivo, ed essere trasformata in canale, bus, VCA e in tutte le conformazioni.
- **Gerarchie, VCA & Loop Station:** Supporto nativo a gruppi di tracce, **VCA reali**, gruppi di clip e **Loop Station** multi-strumento / multi-pattern in stile clip/session grid (Ableton style).
- **Motori Nativi & Host Plugin Sandboxed:**
  - Motori integrati: `synth_engine`, `sampler_engine`, `drum_machine`, **resampling engine** interno, **demix engine** integrato (`u_net_demix` / `stem_splitter`), più pitch-shift e time-stretch di livello professionale.
  - Host esterno `greg_plugin_host` con supporto nativo a **CLAP, VST/VST3, AU** e bridge per formati open-source tipo **JSFX**, eseguiti in **sandboxing separato** per isolare eventuali crash senza abbattere la DAW.
- **Modellazione Non Lineare Configurabile:** Stadi di saturazione, trasformatori, crosstalk e somma non lineare (sia per singolo canale sia per somma bus/console) alimentati da file di configurazione selezionabili e scambiabili.
- **I/O, Multi-Device, Live Network & Sync:**
  - Gestione classica di sample rate e buffer size, più **aggregazione di più schede audio** con resampling adattivo.
  - Supporto a **protocolli audio su rete/live** (es. Dante o standard aperti/AES67/IP).
  - **Sincronizzazione esterna** tramite **MTC**, **MIDI Clock** e **Ableton Link**, oltre a **Metronomo Program-Smart** e **Cue Click dedicato**.

---

## 3. Tempo, Registrazione, Editing, Storia & Rendering
- **Tempo, Metrica & Espressività:** Autodetect dei BPM, **BPM match** delle clip con il brano e adattamento automatico delle clip alle variazioni di BPM sulla timeline, metriche complesse, scale musicali complete, supporto MIDI totale (inclusa espressività polifonica **MPE** e control surface MIDI completa).
- **Registrazione & Comping:** Modalità di registrazione complete (normal, cycle/loop, punch-in/out, pre-roll e post-roll), **retrospective ring recording buffer** sempre attivo, **comping** multi-take e **marker** di navigazione/struttura.
- **Editing, Video & Freeze:**
  - **Smart Tool** contestuale (stile Pro Tools) e **split dinamico** dei file con messa in griglia.
  - **Freeze / Bounce in Place** (stile Reaper) con file di alta qualità, potendo continuare a mixare fader, pan, send e insert successivi dopo il bounce.
  - **Supporto video completo** collegato alla timeline.
- **Storia, Backup, Crash Recovery & Asset Management:**
  - **Undo e redo illimitato con timestamp**, per recuperare selettivamente anche un singolo elemento o stato della sessione.
  - Template personali salvabili dall'utente.
  - File media tenuti fuori dal file di stato della sessione (riferimenti esterni puliti), **versionamento smart dei backup**, **crash recovery** all'avvio, **pulizia a richiamo dei file di sessione non usati** e **Cross-Platform Path & Asset Relocator**.
- **Groove Pool, Track Versions & Multi-Mic Auto-Align:**
  - **Quantizzazione & Groove Pool:** estrazione del groove ritmico da clip audio o MIDI e applicazione non distruttiva ad altre tracce (con intensità, swing e humanize regolabili).
  - **Track Versions / Playlist:** alternative complete di arrangiamento sulla stessa traccia (es. diverse stesure di basso o voce) commutabili con un clic senza creare decine di tracce mute.
  - **Auto-Align Phase Multi-Mic:** allineamento automatico sub-sample e rotazione di fase continua (`SubSampleAutoAlign`) tra tracce multi-microfoniche selezionate.
- **Export / Bounce & Interscambio:** Bounce **offline e online** multi-formato (**WAV, FLAC, AIFF, MP3** e formati configurabili) e formati di interscambio progetti DAW.

---

## 4. Control Room, Flusso AI e Interfaccia (GUI)
- **Control Room / Control Zone:** Intera Control Zone con routing dedicato verso **DAC personalizzabili**, **insert propri** per la catena di ascolto, **aux/cue** dedicati e **simulazione di ascolti** a numero di profili personalizzabile, separata dal Master di esportazione.
- **Flusso Ibrido AI (Locale o API):** Accetta input testuali, sonori (`audio_to_midi` + stima BPM/Key) e MIDI per generare partiture modificabili (**ABC Notation / MusicXML / MIDI**) e tracce multi-canale suonate dai motori interni e dai plugin esterni dentro `console_mixer` + `transport_timeline`, con scelta tra **inferenza locale** o **servizi esterni tramite API** (sempre con anteprima e revisione umana).
- **GUI Configurabile (`greg_gui_core`):**
  - Pannelli modulari configurabili, **browser di file e tag**, **macro personalizzabili**, workflow veloce col mouse e shortcut semplici.
  - Metering completo per canale: **dB, RMS, LUFS**.
  - **Layout a 3 Colonne:**
    - **Sinistra:** Visualizzazione del canale attivo (inspector, parametri, routing, non-linearità, metering).
    - **Centro:** Workspace con `transport_timeline`, `console_mixer`, **editor audio interno completo**, **MIDI editor completo** ed **editor di notazione completo**.
    - **Destra:** **Master** o **Group Out** e controlli di ascolto/Control Zone.

---

## 5. Struttura Cartella Progetto Standard
```text
NomeProgetto/
├── NomeProgetto.session        # Stato della sessione (grafo, clip, MIDI, automazioni, undo history)
├── Audio Files/                # Registrazioni e file audio importati (mai sovrascritti)
├── Frozen_Bounced/             # File generati da Freeze (Reaper style) e Stem/Resampling interni
├── MIDI_Scores/                # Partiture ABC Notation / MusicXML / MIDI esportate o versionate
├── Video/                      # File video collegati alla timeline
├── Reference/                  # Tracce/materiali di riferimento esterni al mix (cartella isolata)
├── Peaks_Cache/                # Waveform peak files, analisi transienti/BPM/Key e thumbnail video (rigenerabili)
├── Backups/                    # Auto-save e snapshot versionati con timestamp
├── Config_Overrides/           # Eventuali profili locali del progetto (non-linearità, patchbay, control surface, layout)
└── Exports/                    # Bounce finali (WAV, FLAC, AIFF, MP3) e pacchetti di interscambio
```

---

## 6. Controllo Hardware Scheda Audio & Console Channel Strip Integrati
- **Hardware Preamp Control (Linux ALSA `ctl` / UAC2):**
  - Rilevamento automatico dei controlli hardware esposti dal driver della scheda audio su Linux (guadagno preamplificatore microfonico/linea, `48V` Phantom, `Pad`, `Inst/Hi-Z`) tramite thread di controllo asincrono (zero I/O o lock sul thread audio real-time).
  - Quando supportato dall'interfaccia, i controlli hardware del preamp compaiono direttamente in testa alla striscia d'ingresso della DAW sincronizzati bidirezionalmente con l'hardware.
- **Console Channel Strip Integrati & Selezionabili su Ogni Canale (oltre a Insert e Send):**
  - Ogni canale del mixer della DAW integra nativamente una striscia completa basata sui `MonoEngine` (`rlib`) condivisi (`Preamp/Drive` → `HPF/LPF` → `EQ Console` → `Dinamica Comp/Gate` → `Non-Linearità di Uscita sul Fader`), affiancata agli **slot Insert liberi** e agli **Aux/Cue Send**.
  - L'utente può selezionare per singolo canale o per intero banco il **modello di console** (es. *Class-A 1073/8078*, *VCA 4000*, *Discrete 2520/1608*, *32C*, *Vintage Tube*, *Transparent*) oppure bypassare singole sezioni a zero CPU.
