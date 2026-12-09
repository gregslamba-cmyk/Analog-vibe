# crates/greg-ui-layout

## Descrizione
`crates/greg-ui-layout` è una libreria Rust per la progettazione e l'audit automatico dei layout GUI nei plugin Greg Audio. Fornisce `LayoutBlueprint` come unica fonte di verità geometrica e `DesignCritiqueAuditor` con 5 regole bloccanti per garantire la qualità visiva.

## Caratteristiche
- `LayoutBlueprint`: fonte unica di verità per posizionamento widget e audit
- `DesignCritiqueAuditor`: 5 regole bloccanti (copertura pannello, aspect ratio, collisione testo-immagine, ago VU, scale controlli)
- `DesignGrammar`: 3 grammatiche di design (AnalogIndustrial, WaWabiSabi, MinimalStudio)
- `AestheticGrammarEngine`: motore di punteggio estetico (score >= 85/100 obbligatorio)
- `MandatoryPngTextureError`: bocciatura immediata se pannelli TexturedKnob/TexturedVuMeter usano disegno vettoriale finto invece di PNG reale
- `KnobClearanceAudit`: clearance >= 14 px tra ghiere adiacenti
- `HiDpiScaleAudit`: scale supportate (1.0x, 1.25x, 1.5x)
- `SignalFlowOrderAudit`: flusso da sinistra a destra
- Test unitari completi con `cargo test --offline`

## Installazione
```bash
# Build the crate
cargo build --release -p greg-ui-layout

# Run tests
cargo test --offline -p greg-ui-layout

# Clippy check (0 warning required)
cargo clippy --offline -p greg-ui-layout --all-targets -- -D warnings
```

## Audit del Layout
L'audit verifica automaticamente:
1. **PanelCoverageError**: BasePanel deve coprire >= 95% dell'area centrale
2. **AspectRatioDistortionError**: ratio w/h image bounds non puo deviare >12% da native PNG
3. **TextImageCollisionError**: label/value bounds non possono intersecare image_bounds
4. **NeedleContainmentError**: ago VU deve restare 100% interno a image_bounds con margine >= 4 px
5. **MinimumControlScaleError**: su pannelli AnalogIndustrial, manopole >= 64 px, secondarie >= 48 px, VU meter >= 140x85 px

## Licenza
Duale: GNU GPLv3 o successiva + Licenza Commerciale Proprietaria (Alberto Gregorio Ferraris).