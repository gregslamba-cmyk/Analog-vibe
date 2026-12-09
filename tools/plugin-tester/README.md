# clap-signal-host

## Descrizione
`clap-signal-host` è un host di validazione CLAP per plugin audio Greg. Esegue test acustici deterministici, psychoacustici e di validazione del layout GUI per garantire la qualità del suono e l'integrità dell'interfaccia.

## Caratteristiche
- Test deterministici black-box con segnali di prova semi-fissi
- Elaborazione interna in `f64` con `#![forbid(unsafe_code)]`
- Zero allocazioni/lock nel thread audio
- Politica silenzio: `0.0 in → 0.0 out` (rumore termico/ripple OFF)
- Supporto multicanale da Mono a 7.1 Surround (1-8 canali)
- Bypass click-free e sample rate dinamico in `initialize()`/`reset()`
- Test psicoacustici (ISO 226, Bark, SpecificLoudness, MaskingModel)
- Hardware reference matching (`--match-reference`)
- Bilanciamento tonale di Bark, indice di asprezza, chiarezza transiente

## Installazione
```bash
# Build release
cargo build --release -p clap-signal-host

# Install CLAP bundle
cp target/release/libgreg_*.so ~/.clap/Analog-vibe/

# Run validation
clap-signal-host target/release/libgreg_*.so --report
```

## Esecuzione
```bash
# Validare un singolo plugin
./target/release/clap-signal-host /path/to/libgreg_plugin.so

# Validare tutta la suite
for so in target/release/libgreg_*.so; do
    ./target/release/clap-signal-host "$so" || exit 1
done

# Eseguire il gate a 2 fasi
$HOME/.local/bin/greg-release-gate target/release/libgreg_plugin.so
```

## Test Acustici
La suite include test per:
- Tilt rumore rosa su bande logaritmiche
- IMD polifonico (energia spuria)
- Delta transitorio attacco
- Deep crush su burst -12 dBFS
- Risposta al rilascio
- Armoniche e stereo
- Bilanciamento tonale Bark (ISO 226 a 78 Phon)
- Indice di asprezza (2.5..6 kHz dispari vs H2/H4)
- Chiarezza transiente (masking temporale)
- Spettro rumore bianco
- Canali mono e surround (isolamento LFE)
- Fluidità automazione (anti-zipper)
- Recupero overload
- Invarianza sample rate (44.1 vs 96 kHz)
- Modulazione live (continuità senza click)
- Unity gain a 0 VU (-18 dBFS)

## Licenza
Duale: GNU GPLv3 o successiva + Licenza Commerciale Proprietaria (Alberto Gregorio Ferraris).