# REFERENCE GUI — Analog-Vibe Suite

**Regola assoluta:** zero marchi registrati in nomi file, struct, enum, parametri, preset, etichette UI, commenti o documentazione. Usare sempre nomenclature tecniche allusive (`Greg_siglamodello`). In questo documento i riferimenti commerciali sono **volutamente omessi**: si cercano per *tipologia costruttiva*, non per marca.

## Come usare questo documento

Per ogni plugin:
1. **Hardware di riferimento** — tipologia circuitale/storica da cui deriva il DSP.
2. **Controlli fisici** — ciò che deve essere mappato sulla GUI 2D Vizia.
3. **Metering richiesto** — IN / OUT / GR e loro posizione (regola: GR centrale sotto i parametri, grande e leggibile).
4. **Estetica e materiali** — palette, texture ammesse, dimensioni controlli.
5. **Query di ricerca web** — cosa cercare per trovare foto hardware e GUI di plugin concorrenti.

## Regola trasversale del meter GR

- Il **GR meter deve stare al centro, subito sotto il gruppo Threshold/Ratio/Attack/Release**, grande e con scala leggibile (0 / −3 / −6 / −12 / −20 dB).
- **Non** nel pannello inferiore angolare.
- IN meter in alto a sinistra, OUT meter in alto a destra, GR centrale sotto i parametri principali.
- Nei plugin non dinamici il GR non compare (niente spazio vuoto: si riempie con il meter che serve).

---

## A. EQUALIZZATORI

### 1. `greg_passive_eq` — EQ passivo valvolare a programmi
- **Hardware:** equalizzatore passivo a reti induttive/capacitive con stadio valvolare di make-up gain.
- **Controlli:** Low Freq (switch), Low Boost, Low Atten, High Freq (switch), High Boost, High Atten, Gain make-up, Input, Output.
- **Metering:** IN, OUT. Nessun GR.
- **Estetica:** pannello scuro opaco, manopole grandi bakelite, switch a levetta metallici, serigrafia bianca.
- **Query:** `passive program equalizer valve panel photo`, `induttori equalizzatore passivo interno`, `passive EQ plugin GUI vintage`.

### 2. `greg_console_eq` — EQ parametrico/proporzionale da banco discreto
- **Hardware:** modulo EQ di canale console discreto Classe A, con HP/LP e bande proporzionali.
- **Controlli:** HPF, LPF, 4 bande (Freq, Gain, Q), In/Out per banda, Output.
- **Metering:** IN, OUT.
- **Estetica:** alluminio spazzolato, manopole piccole dense, LED di banda, layout a righe orizzontali.
- **Query:** `discrete class A console channel EQ module photo`, `console EQ strip knobs layout`, `console EQ plugin GUI`.

### 3. `greg_surgical_eq` — EQ chirurgico multi-banda a colonne
- **Hardware:** riferimento concettuale è il plug-in digitale chirurgico, non un outboard storico.
- **Controlli:** colonne verticali per banda (Gain grande, Freq/Q medi, Type dropdown, Enable/Solo), Dynamic EQ, M/S per banda, Auto-Gain.
- **Metering:** IN, OUT, spettro/analizzatore.
- **Estetica:** OLED dark, curve interattive, accento ambra, massima leggibilità.
- **Query:** `surgical parametric EQ plugin GUI columns`, `dynamic EQ GUI layout`, `spectrum analyzer plugin GUI`.

### 4. `greg_air_eq` — EQ presenza/aria con armoniche morbide
- **Hardware:** shelving EQ di presenza con stadio di saturazione morbida.
- **Controlli:** Sub, Air, Presence, Drive, Mix, Output.
- **Metering:** IN, OUT.
- **Estetica:** pannello chiaro/argento, manopole grandi, LED ambra.
- **Query:** `air presence EQ plugin GUI`, `treble shelving EQ hardware photo`.

### 5. `greg_tilt_eq` — Bilanciamento tonale a perno centrale
- **Hardware:** tilt EQ con trasformatore di ingresso/uscita.
- **Controlli:** Tilt, Pivot Freq, Drive, Output.
- **Metering:** IN, OUT.
- **Estetica:** minimale, due manopole grandi centrali, pannello scuro.
- **Query:** `tilt EQ plugin GUI`, `tilt equalizer hardware panel`.

---

## B. COMPRESSORI & LIMITER

### 6. `greg_fet_comp` — Compressore FET ultra-veloce
- **Hardware:** compressore a FET con rapporti fissi e modalità "tutti i pulsanti premuti".
- **Controlli:** Input, Output, Attack, Release, Ratio (4:1–20:1), Threshold, All-Buttons, Mix.
- **Metering:** IN, OUT, **GR centrale grande** (0/−3/−6/−12/−20).
- **Estetica:** pannello nero, manopole nere con indice bianco, meter VU a lancetta + GR digitale sovrapposto, pulsanti rettangolari.
- **Query:** `FET compressor all buttons mode panel photo`, `FET compressor plugin GUI`, `VU meter face analog`.

### 7. `greg_opto_comp` — Livellatore ottico a due stadi di rilascio
- **Hardware:** livellatore opto-elettronico con cellula fotoresistiva e rilascio a due tempi.
- **Controlli:** Peak Reduction, Gain, Emphasis (HF), Threshold, Mix.
- **Metering:** IN, OUT, **GR centrale** con scala in dB.
- **Estetica:** pannello scuro, due manopole grandi, meter GR orizzontale centrale.
- **Query:** `optical leveling amplifier panel photo`, `opto compressor plugin GUI`, `two-stage release opto`.

### 8. `greg_vca_bus_comp` — Compressore VCA stereo da bus
- **Hardware:** compressore VCA da bus mix con sidechain HPF.
- **Controlli:** Threshold, Ratio, Attack, Release, Sidechain HPF, Make-up, Mix, Link L/R.
- **Metering:** IN L/R, OUT L/R, **GR centrale stereo**.
- **Estetica:** pannello grigio industriale, manopole medie in fila, LED verdi/ambra.
- **Query:** `VCA bus compressor console panel`, `bus compressor plugin GUI`, `stereo GR meter`.

### 9. `greg_vari_mu_comp` — Compressore valvolare a transconduttanza variabile
- **Hardware:** compressore valvolare a transconduttanza variabile, uso mastering.
- **Controlli:** Input, Threshold, Ratio, Attack, Release, Output, Mix.
- **Metering:** IN, OUT, **GR centrale grande** con scala estesa.
- **Estetica:** pannello nero/ottone, manopole grandi bakelite, meter a lancetta.
- **Query:** `variable mu valve compressor panel photo`, `vari-mu compressor plugin GUI`.

### 10. `greg_multiband_comp` — Compressore/expander multi-banda
- **Hardware:** crossover phase-coherent + dinamica per banda.
- **Controlli:** 3/4 bande (Threshold, Ratio, Attack, Release, Make-up, Solo/Bypass), Crossover Freq.
- **Metering:** IN, OUT, **GR per banda + GR totale centrale**.
- **Estetica:** OLED dark, bande colorate, meter verticali.
- **Query:** `multiband compressor plugin GUI`, `phase coherent crossover`.

### 11. `greg_brickwall_limiter` — Limiter True-Peak lookahead
- **Hardware:** limiter digitale con lookahead e True-Peak.
- **Controlli:** Ceiling, Input, Release, Lookahead, True-Peak, Dither.
- **Metering:** IN, OUT, **GR centrale**, True-Peak hold.
- **Estetica:** nero OLED, numeri grandi, LED rosso clipping.
- **Query:** `brickwall limiter plugin GUI`, `true peak limiter meter`.

---

## C. SATURAZIONE, CONSOLE & NASTRO

### 12. `greg_console_channel` — Canale console analogica
- **Hardware:** singolo canale console (preamp, trasformatore IN/OUT, H2/H3).
- **Controlli:** Input Trim, Drive, H2, H3, HPF, Output, Mix.
- **Metering:** IN, OUT, THD indicativo.
- **Estetica:** alluminio, manopole medie, LED di saturazione.
- **Query:** `analog console channel strip panel`, `console channel plugin GUI`.

### 13. `greg_console_mixer` — Sommatore console multi-canale
- **Hardware:** bus summing console con crosstalk e headroom.
- **Controlli:** 8/16 canali (Fader, Pan, Send), Bus Trim, Crosstalk, Headroom, Output.
- **Metering:** IN per canale, OUT bus, **GR bus centrale**.
- **Estetica:** fader verticali, pannello scuro, meter verticali.
- **Query:** `analog summing mixer panel photo`, `console mixer plugin GUI`.

### 14. `greg_tube_saturator` — Saturazione valvolare multi-stadio
- **Hardware:** stadio triodo/pentodo con bias regolabile.
- **Controlli:** Drive, Bias, Triode/Pentode, H2/H3, Mix, Output.
- **Metering:** IN, OUT, THD.
- **Estetica:** pannello nero, valvola stilizzata, manopole grandi, LED ambra.
- **Query:** `valve saturation unit panel photo`, `tube saturator plugin GUI`, `triode pentode switch`.

### 15. `greg_transformer_iron` — Modellazione nucleo ferromagnetico
- **Hardware:** trasformatore audio (isteresi, saturazione LF, peso armonico).
- **Controlli:** Drive, Iron, LF Sat, Harmonics, Mix, Output.
- **Metering:** IN, OUT.
- **Estetica:** minimale, nucleo stilizzato, due manopole grandi.
- **Query:** `audio transformer core photo`, `transformer saturation plugin GUI`, `hysteresis core`.

### 16. `greg_tape` — Simulatore nastro completo
- **Hardware:** registratore a nastro (velocità, bias, head bump, EQ NAB/CCIR, crosstalk, wow/flutter).
- **Controlli:** Tape Speed (7.5/15/30 ips), Bias, Head Bump, EQ Curve, Saturation/Iron, Wow/Flutter, Crosstalk, Input/Output.
- **Metering:** IN, OUT, **GR/compressione nastro centrale**.
- **Estetica:** pannello a bobina stilizzata, manopole grandi, VU analogico.
- **Query:** `reel to reel tape recorder panel photo`, `tape machine plugin GUI`, `tape head bump curve`.

---

## D. SPAZIO, MODULAZIONE & UTILITY

### 17. `greg_space` — Riverbero/ambiente ibrido
- **Hardware:** riverbero a rete di delay + ambiente acustico.
- **Controlli:** Size, Decay, Pre-Delay, Diffusion, Damping, Width, Mix.
- **Metering:** IN, OUT, GR se compressore interno.
- **Estetica:** OLED dark, ambiente stilizzato, manopole medie.
- **Query:** `algorithmic reverb plugin GUI`, `acoustic room simulator plugin`.

### 18. `greg_chorus_ensemble` — Modulazione BBD stereo/ensemble
- **Hardware:** chorus a linea di ritardo a bucket-brigade multi-voce.
- **Controlli:** Rate, Depth, Voices, Width, Mix, Output.
- **Metering:** IN, OUT.
- **Estetica:** pannello vintage, manopole piccole, LED di modulazione.
- **Query:** `BBD chorus ensemble pedal photo`, `chorus plugin GUI`, `bucket brigade delay`.

### 19. `greg_stereo_imager` — Controllo ampiezza M/S
- **Hardware:** processore M/S con mono-maker.
- **Controlli:** Width, Mono Freq, Balance, Correlation, Output.
- **Metering:** IN, OUT, correlazione di fase, goniometro.
- **Estetica:** OLED dark, goniometro centrale, manopole medie.
- **Query:** `stereo imager plugin GUI`, `phase correlation meter`, `goniometer plugin`.

### 20. `greg_meter_suite` — Analizzatore e metering ITU-R BS.1770-4
- **Hardware:** meter suite digitale (spettro, goniometro, LUFS, True-Peak).
- **Controlli:** selezione meter, target LUFS, hold, reset.
- **Metering:** spettro, goniometro, correlazione, LUFS M/S/I, True-Peak.
- **Estetica:** nero OLED, grafici nitidi, palette ambra/ciano.
- **Query:** `loudness meter plugin GUI`, `ITU-R BS.1770 meter`, `spectrum goniometer analyzer`.

---

## E. MATERIALI E PALETTE (token condivisi)

- **Pannello base:** alluminio spazzolato `#1A1D23` / `#20232A`.
- **Superfici OLED:** `#0D0F14`.
- **Accento:** ambra `#E5A93B`; secondario ciano `#3BC7E5`.
- **Manopole:** bakelite nera + anello metallico, indicatore bianco.
- **Meter:** VU analogico (lancetta) + GR digitale sovrapposto.
- **Dimensioni:** knob 64/48/36 px; meter GR centrale ≥ 120×40 px.
- **Vietato:** gradienti pesanti, neon, glassmorphism, asset esterni a runtime.

## F. Prossimo passo

1. Greg fornisce link/foto (hardware + GUI concorrenti) per ciascuna voce.
2. Le reference vengono filtrate: solo dettagli mappabili in Vizia, zero marchi nei nomi.
3. Aggiornamento di `GUI_SPEC.md` sez. 4.5–4.6 con le reference approvate.
4. Task Cline per il fix GR meter (posizione centrale) e dropdown/EnumSwitch.

## Assegnazione Temi *Wa / Wabi-Sabi* (Plugin Non Storici / Chirurgici / Utility)
- **`greg-surgical-eq`:** `WashiWhite` (default, spettrometro + curve EQ a tutta larghezza) / `SumiCharcoal`.
- **`greg-limiter`, `greg_space`, `greg_multiband_rack`:** `KuroganeRaku` / `WashiWhite`.
- **`greg-ms-encoder`, `greg-ms-decoder`, `greg-phase`, `greg_bay`:** `AizomeIndigo` / `WashiWhite`.

## Formato Rack Channel Strip (Output a Knob) vs Strisce Verticali Camaleontiche nel Mixer
- **Channel Strip & Singoli Moduli (`greg-73-strip`, `greg_nl_ch` standalone, `greg-*-strip`):** sempre formato **Rack Orizzontale** con design dedicato per modello e **`Output` a `Knob` rotativo** (mai slider verticale).
- **Mixer Multi-Canale (`greg_nl_mixer` & Mixer DAW):** strisce verticali (`ChannelColumn`) con **`ConsoleChannelFader` 100 mm**; cambiando la tipologia di banco su un canale, **quella singola striscia adatta istantaneamente tema, colori e stile manopole** al modello analogico selezionato.

