# GUI DESIGN SYSTEM — Greg Audio Analog-Vibe Suite
**Versione 1.0** — Basato su reference hardware reali, zero marchi registrati, stile "Hybrid Bench" piatto 2D.

---

## 1. ANALISI REFERENCE HARDWARE (Directory `/home/greg/Immagini/gui-references/analog/`)

| Hardware Reference | Immagini Disponibili | Elementi Chiave Estratti |
|---|---|---|
| **FET Compressor** (stile 1176LN) | `urei_1176_compressor_01/02/03.jpg` | Manopole chickenhead nere, selettori rotativi a 4 posizioni (4:1, 8:1, 12:1, 20:1), switch "All-Buttons" sovrapposto, VU meter grande con scala -20→+3 dB, grille laterali, LED gain reduction a barre verticali ambra/rossi |
| **Optical Tube Compressor** (stile LA-2A) | `teletronix_la-2a_compressor_01/02.jpg` | Manopole bakelite grandi (Peak Reduction, Gain), VU meter orizzontale centrale con ago, switch "Limit/Compress", pannello grigio chiaro anodizzato, viti a vista, lettering nero inciso |
| **Optical Solid-State** (stile LA-3A) | `teletronix_la-3a_compressor_01/02.jpg` | Stile simile LA-2A ma pannello nero, manopole più piccole, VU meter con scala compressa, indicatori LED per gain reduction |
| **VCA Bus Compressor** (stile API 2500) | `api_2500_stereo_bus_compressor_01/02.jpg` | Manopole coassiali (Threshold/Makeup, Attack/Release), selettori rotativi Ratio, Knee, Thrust, VU meter stereo affiancati, switch a levetta Link, pannello nero opaco |
| **VCA Bus Compressor** (stile SSL G-Bus) | `ssl_g-bus_compressor_01/02.jpg` | Manopole nere con tacca bianca ore 12, selettori Ratio (2:1, 4:1, 10:1), VU meter stereo inclinati, switch Makeup Gain auto, LED GR a barre orizzontali |
| **Vari-Mu Limiter** (stile Fairchild 670) | `fairchild_670_limiter_01.jpg` | Manopole bakelite grandi (Input, Threshold, Time Constants), meter a lancetta grande centrale, 6 time constant positions, pannello grigioverde militare, trasformatori a vista |
| **VCA Compressor** (stile DBX 160) | `dbx_160_vu_compressor_01.jpg` | Manopole nere small, VU meter grande singolo, switch OverEasy, LED GR barre verticali, layout orizzontale compatto |
| **Passive Tube EQ** (stile Pultec EQP-1A) | `pultec_eqp-1a_equalizer_01.jpg` | Manopole chickenhead per frequenze fisse (Low: 20/30/60/100, High: 3k/4k/5k/8k/10k/12k/16k), boost/attenuation separati, switch bandwidth, VU meter piccolo, pannello grigio chiaro |
| **Console Channel** (stile Neve 1073) | `neve_1073_preamp_equalizer_01.jpg` | Manopole coassiali Gain/Output, EQ 3 bande con frequenze commutate, switch HPF/LPF, pannello grigio scuro, lettering bianco |
| **Tape Recorder** (stile Studer A800) | `studer_a800_tape_recorder_01.jpg` | VU meter grandi affiancati, manopole speed (7.5/15/30), bias, EQ curve (NAB/CCIR), switch record/play, pannello nero professionale |
| **Console Channel** (stile Harrison 32C) | `harrison_32c_console_channel_01.jpg` | EQ 4 bande parametriche, manopole concentriche, VU meter integrato, routing switches, pannello grigio antracite |
| **Massive Passive EQ** (stile Manley) | `manley_massive_passive_eq_01.jpg` | 4 bande per canale, manopole grandi per freq/gain, switch bandwidth, tube stage, pannello nero con accenti oro |
| **Preamp 500-series** (stile API 512c) | `api_512c_preamp_01/02.jpg` | Gain knob grande, pad switch, polarity, 48V, DI, output trim, VU meter, pannello nero API classico |

---

## 2. PALETTE COLORI — TOKEN UNIVERSALI (`gui_tokens.rs`)

```rust
// ============================================================================
// GUI TOKENS — Single Source of Truth per tutta la suite Analog-Vibe
// ============================================================================

pub mod tokens {
    // --- Superfici ---
    pub const PANEL_BASE: &str = "#1A1D23";       // Alluminio spazzolato scuro (pannello principale)
    pub const PANEL_RAISED: &str = "#20232A";     // Sezioni rialzate, card interne
    pub const PANEL_SUNKEN: &str = "#14161A";     // Aree meter, display, incassi
    pub const OLED_DARK: &str = "#0D0F14";        // Display numerici, readout, background grafici

    // --- Accenti Funzionali ---
    pub const ACCENT_AMBER: &str = "#E5A93B";     // Tacca ore 12, GR meter, automazione attiva, warning
    pub const ACCENT_CYAN: &str = "#3BC7E5";      // Meter IN/OUT, M/S mid, sidechain attivo, info
    pub const ACCENT_GREEN: &str = "#4EC97A";     // Gain reduction norm, bypass off, safe
    pub const ACCENT_RED: &str = "#E84D4D";       // Clip, overload, mute, limit, danger
    pub const ACCENT_ORANGE: &str = "#F29E3E";    // Gain reduction alta, threshold superato

    // --- Manopole & Controlli ---
    pub const KNOB_BAKELITE: &str = "#141414";    // Corpo manopola bakelite opaco
    pub const KNOB_METAL_RING: &str = "#2A2D32";  // Anello metallico spazzolato
    pub const KNOB_TICK_12: &str = "#E5A93B";     // Tacca ore 12 (ambra)
    pub const KNOB_TICK_WHITE: &str = "#E8E8E8";  // Tacche secondarie
    pub const KNOB_POINTER: &str = "#FFFFFF";     // Puntatore nitido

    // --- Switch & Button ---
    pub const SWITCH_METAL: &str = "#3A3D44";     // Levetta metallica
    pub const SWITCH_METAL_HL: &str = "#4A4E56";  // Highlight levetta
    pub const PILL_BG_OFF: &str = "#1E2127";      // Pill button spento
    pub const PILL_BG_ON: &str = "#2D4A3E";       // Pill button acceso (verde scuro)
    pub const PILL_GLOW: &str = "#4EC97A";        // Glow pill attivo
    pub const TOGGLE_LED_ON: &str = "#E5A93B";    // LED toggle ambra
    pub const TOGGLE_LED_OFF: &str = "#3A3D44";   // LED toggle spento

    // --- Meter & Scale ---
    pub const METER_SCALE: &str = "#7A7D84";      // Tacche scala meter
    pub const METER_SCALE_MAJOR: &str = "#B0B3B8"; // Tacche maggiori
    pub const METER_NEEDLE: &str = "#E5A93B";     // Ago meter ambra
    pub const METER_NEEDLE_HUB: &str = "#2A2D32"; // Mozzo ago
    pub const VU_BACKGROUND: &str = "#0A0C0F";    // Sfondo VU meter
    pub const GR_BAR_LOW: &str = "#4EC97A";       // GR barre verdi
    pub const GR_BAR_MID: &str = "#E5A93B";       // GR barre ambra
    pub const GR_BAR_HIGH: &str = "#E84D4D";      // GR barre rosse

    // --- Testo & Readout ---
    pub const TEXT_PRIMARY: &str = "#E8E8E8";     // Etichette principali
    pub const TEXT_SECONDARY: &str = "#9A9D A4";  // Etichette secondarie, unità
    pub const TEXT_MUTED: &str = "#6A6D74";       // Disabled, hint
    pub const READOUT_VALUE: &str = "#E5A93B";    // Valori numerici OLED
    pub const READOUT_UNIT: &str = "#7A7D84";     // Unità (dB, Hz, ms)

    // --- Geometria ---
    pub const CORNER_RADIUS_SM: f32 = 2.0;
    pub const CORNER_RADIUS_MD: f32 = 4.0;
    pub const CORNER_RADIUS_LG: f32 = 8.0;
    pub const BORDER_WIDTH: f32 = 1.0;
    pub const BORDER_COLOR: &str = "#2A2D32";

    // --- Spaziature (griglia 8px) ---
    pub const SPACE_XS: f32 = 4.0;
    pub const SPACE_SM: f32 = 8.0;
    pub const SPACE_MD: f32 = 16.0;
    pub const SPACE_LG: f32 = 24.0;
    pub const SPACE_XL: f32 = 32.0;

    // --- Dimensioni Knob ---
    pub const KNOB_LARGE: f32 = 64.0;   // Hero controls: Threshold, Output, Drive, EQ Gain main
    pub const KNOB_MEDIUM: f32 = 48.0;  // Secondary: Input, Ratio, Attack, Release, Freq, Mix
    pub const KNOB_SMALL: f32 = 36.0;   // Tertiary: fine trim, width, pan (non usato in layout base)

    // --- Meter Sizes ---
    pub const VU_METER_W: f32 = 120.0;
    pub const VU_METER_H: f32 = 40.0;
    pub const NEEDLE_METER_D: f32 = 96.0;  // Diametro meter a lancetta circolare

    // --- Font Stack (system, no marchi) ---
    pub const FONT_UI: &str = "system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Ubuntu, Cantarell, sans-serif";
    pub const FONT_MONO: &str = "ui-monospace, 'SF Mono', 'Monospace', monospace"; // Readout numerici
    pub const FONT_SIZE_XS: f32 = 10.0;
    pub const FONT_SIZE_SM: f32 = 11.0;
    pub const FONT_SIZE_MD: f32 = 12.0;
    pub const FONT_SIZE_LG: f32 = 13.0;
    pub const FONT_SIZE_XL: f32 = 14.0;
}
```

---

## 3. WIDGET SYSTEM — Componenti Vizia Riutilizzabili (`crates/greg_gui_core/src/widgets/`)

### 3.1 RotaryKnob — Manopola Rotativa Universale
```rust
pub struct RotaryKnob {
    pub size: KnobSize,           // Large(64) / Medium(48) / Small(36)
    pub param_id: ClapParamId,    // Bidirezionale con host
    pub label: String,            // Etichetta sotto (es. "THRESHOLD")
    pub unit: String,             // Unità (es. "dB", "ms", "Hz", "%")
    pub range: (f64, f64),        // Min, Max normalizzato 0.0-1.0
    pub default: f64,             // Valore default = tacca ore 12
    pub bipolar: bool,            // True se centro = default (pan, width, tilt)
    pub ticks: Vec<f64>,          // Tacche maggiori (es. [0.0, 0.25, 0.5, 0.75, 1.0])
    pub style: KnobStyle,         // Bakelite / Metal / Chickenhead
    pub show_value: bool,         // Readout numerico sotto la manopola
}

pub enum KnobSize { Large, Medium, Small }
pub enum KnobStyle { Bakelite, Metal, Chickenhead } // Mappa a famiglie hardware
```

**Rendering (FemtoVG 2D piatto):**
- Corpo: cerchio `KNOB_BAKELITE` + anello `KNOB_METAL_RING` (2px)
- Tacca ore 12: linea 3px `KNOB_TICK_12` da raggio 0.75→0.95
- Tacche secondarie: linee 1.5px `KNOB_TICK_WHITE` ogni 30°
- Puntatore: triangolo sottile `KNOB_POINTER` da centro a raggio 0.65
- Hover/Active: glow sottile `ACCENT_AMBER` 2px attorno ad anello
- Value readout: `FONT_MONO`, `READOUT_VALUE`, `FONT_SIZE_SM`, centrato sotto

**Gesture:** Drag verticale (su=+ giù=-), Shift+scroll = fine, Double-click = reset default, Right-click = menu contestuale (GUI Designer)

---

### 3.2 VuMeter — Meter VU Analogico a Lancetta
```rust
pub struct VuMeter {
    pub orientation: MeterOrientation,  // Horizontal / Vertical / Circular
    pub param_in: ClapParamId,          // Input level (pre-gain)
    pub param_out: ClapParamId,         // Output level (post-makeup)
    pub param_gr: Option<ClapParamId>,  // Gain Reduction (opzionale)
    pub scale_db: Vec<f32>,             // Es. [-20, -12, -6, -3, 0, +3]
    pub show_needle: bool,              // True = ago analogico, False = barre LED
    pub needle_color: &str,             // Default ACCENT_AMBER
    pub gr_bar_count: usize,            // 12-16 barre per GR
}
```

**Stili per famiglia:**
- **FET/Opto/Vari-Mu:** Circolare `NEEDLE_METER_D` (96px), ago centrale, scala -20→+3 dB, fondo `VU_BACKGROUND`
- **VCA Bus/Console:** Orizzontale affiancati IN/OUT (120×40px), GR centrale sotto Threshold
- **Tape/Space:** Verticali grandi affiancati (40×120px), scale NAB/CCIR
- **Surgical/Limiter:** Barre LED verticali 24 segmenti, scale -48→0 dBFS, True-Peak indicator

**Animazione:** Smoothing esponenziale `τ = 50ms` (VU) / `τ = 10ms` (PPM) / `τ = 2ms` (True-Peak). Zero alloc: usa `AtomicU32` da thread audio.

---

### 3.3 EnumSwitch — Selettore Rotativo a Scatti (Hardware-Style)
```rust
pub struct EnumSwitch {
    pub param_id: ClapParamId,
    pub labels: Vec<String>,        // Es. ["4:1", "8:1", "12:1", "20:1", "ALL"]
    pub positions: usize,           // Numero posizioni (3-6 tipico)
    pub style: SwitchStyle,         // RotaryClick / ToggleRow / PillRow
    pub show_led: bool,             // LED ambra posizione attiva
}
```

**Rendering:**
- **RotaryClick:** Manopola `KNOB_SMALL` con tacche fisse, scatto uditivo (solo visivo), LED `TOGGLE_LED_ON` posizione
- **ToggleRow:** Levetta metallica orizzontale `SWITCH_METAL`, 3-5 posizioni, incavo centrale
- **PillRow:** Pill button affiancati `PILL_BG_OFF/ON`, glow `PILL_GLOW` su attivo

**Gesture:** Click per posizione, drag orizzontale, scroll wheel. **Deve invocare** `begin_set_parameter`/`set_parameter_normalized`/`end_set_parameter`.

---

### 3.4 ToggleSwitch — Interruttore a Levetta / Pulsante LED
```rust
pub struct ToggleSwitch {
    pub param_id: ClapParamId,
    pub style: ToggleStyle,         // Lever / PillLED / PushButton
    pub label_on: String,           // Es. "LINK", "AUTO", "HPF"
    pub label_off: String,          // Es. "OFF", "MAN", "FLAT"
    pub led_color: &str,            // Default ACCENT_AMBER
}
```

**Stili:**
- **Lever:** Levetta metallica 3D piatta (ombra 1px), scatto centro
- **PillLED:** Pill rettangolare `PILL_BG_OFF/ON` + LED tondo 6px `TOGGLE_LED_ON`
- **PushButton:** Quadrato 24×24px, bordo `BORDER_COLOR`, fill `ACCENT_AMBER` quando premuto

---

### 3.5 DropdownSelect — Menu a Tendina Tecnico
```rust
pub struct DropdownSelect {
    pub param_id: ClapParamId,
    pub options: Vec<(String, f64)>, // (Label, valore normalizzato)
    pub placeholder: String,        // Es. "CHANNEL SETUP"
    pub style: DropdownStyle,       // Standard / Compact / IconRow
}
```

**Rendering:** Trigger `PILL_BG_OFF` + freccia `TEXT_MUTED`, popup `PANEL_RAISED` con ombreggiatura 4px, selezione `ACCENT_AMBER` highlight. **Deve invocare gesture parametro host.**

---

### 3.6 OledReadout — Display Numerico Stile OLED
```rust
pub struct OledReadout {
    pub param_id: ClapParamId,
    pub format: ReadoutFormat,      // DB / HZ / MS / PCT / DBFS / LUFS
    pub decimals: usize,            // 1 o 2
    pub prefix: String,             // Es. "GR ", "THR ", "OUT "
    pub size: ReadoutSize,          // Small / Large (Large per GR meter centrale)
}
```

**Stile:** Background `OLED_DARK`, bordo `BORDER_COLOR`, font `FONT_MONO`, colore `READOUT_VALUE`, unità `READOUT_UNIT`.

---

### 3.7 TopBar — Barra Universale (Sempre Presente)
```rust
pub struct TopBar {
    pub ab_compare: bool,           // A/B compare
    pub copy_paste: bool,           // Copy/Paste state
    pub save_default: bool,         // Save as default
    pub preset_browser: bool,       // Preset < > navigate
    pub adv_toggle: bool,           // + ADV panel
    pub meters: TopBarMeters,       // LUFS-M / LUFS-S / True-Peak / GR
}
```
**Layout:** Sinistra: A/B | Copy | Paste | Save Default | Centro: Preset Browser | Destra: LUFS-M | LUFS-S | TP | GR | + ADV (pill `PILL_BG_OFF` → `PILL_BG_ON` quando aperto)

---

### 3.8 EqColumn — Colonna EQ Verticale (per `greg_surgical_eq`)
```rust
pub struct EqColumn {
    pub band_index: usize,
    pub param_freq: ClapParamId,
    pub param_gain: ClapParamId,    // Large knob
    pub param_q: ClapParamId,
    pub param_type: ClapParamId,    // DropdownSelect: Bell/HP/LP/Notch/Shelf/Tilt
    pub param_dynamic: ClapParamId, // ToggleSwitch: Dynamic ON/OFF
    pub param_ms: ClapParamId,      // EnumSwitch: L/R / M/S / M / S
    pub param_auto_gain: ClapParamId,
    pub param_enable: ClapParamId,  // ToggleSwitch LED
    pub param_solo: ClapParamId,    // ToggleSwitch LED
    pub curve_view: CurveView,      // Interattiva, drag punto = freq/gain, scroll = Q
}
```
**Layout colonna (top→bottom):** Type dropdown → Enable/Solo pill → **Gain Large knob** → Freq Medium knob → Q Medium knob → Dynamic toggle → M/S enum → Auto-Gain toggle → Curve view (altezza 180px)

---

### 3.9 AdvPanel — Pannello Avanzato a Scomparsa (`+ ADV`)
```rust
pub struct AdvPanel {
    pub sections: Vec<AdvSection>,
}
pub struct AdvSection {
    pub title: String,              // Es. "TRANSFORMER", "DRIFT", "OVERSAMPLING"
    pub controls: Vec<AdvControl>,
}
pub enum AdvControl {
    Knob(RotaryKnob),
    Toggle(ToggleSwitch),
    Dropdown(DropdownSelect),
    Slider(LinearSlider),
}
```
**Attivazione:** Click `+ ADV` in TopBar → slide down 200ms easing, altezza variabile (max 40% finestra). Contiene solo parametri "tarature interne".

---

## 4. STILE PER FAMIGLIA HARDWARE (Mapping KnobStyle → Plugin)

| Famiglia | Plugin | KnobStyle | Meter Style | Colore Accento Secondario |
|---|---|---|---|---|
| **FET Vintage** | `greg_76` | Chickenhead | Circolare ago + GR barre verticali | Ambra calda |
| **Opto Tube** | `greg-a2a` | Bakelite Large | Orizzontale ago (stile VU classico) | Ambra/Arancio |
| **Opto Solid-State** | `greg-a3a` | Bakelite Medium | Orizzontale ago + LED GR | Ciano/Ambra |
| **VCA Bus API** | `greg_2500` | Metal (coassiali) | Stereo orizzontali affiancati | Ciano |
| **VCA Bus SSL** | `greg-bus-comp` | Metal (tacca bianca) | Stereo orizzontali + GR barre | Verde/Ambra |
| **Vari-Mu** | `greg-child` | Bakelite Large | Circolare grande ago centrale | Ambra/Oro |
| **VCA DBX** | `greg_160`, `greg_165` | Metal Small | VU singolo + LED GR verticali | Rosso/Verde |
| **Passive Tube EQ** | `greg-eqp1a` | Chickenhead | VU piccolo orizzontale | Ambra |
| **Console Channel** | `greg_nl_ch` | Metal (coassiali Gain/Out) | VU integrato canale | Ciano |
| **Surgical EQ** | `greg-surgical-eq` | Metal (clean) | Barre LED verticali PPM | Ciano/Verde |
| **Tape** | `greg_tape` | Metal + Bakelite mix | VU verticali grandi NAB/CCIR | Ambra/Verde |
| **Space/Reverb** | `greg_space` | Metal | Barre LED + correlazione | Ciano/Viola |
| **Limiter** | `greg-limiter` | Metal | True-Peak LED 24 seg + GR | Rosso/Ambra |
| **Gate** | `greg-gate` | Metal | LED verticali + envelope view | Verde/Ciano |
| **Utility (MS/Phase)** | `greg-ms-*`, `greg-phase` | Metal | Correlazione + fase | Ciano/Viola |
| **Modular/Mixer** | `greg_nl_mixer`, `greg_bay` | Metal | VU per canale/bus | Multi |

---

## 5. LAYOUT PER CATEGORIA PLUGIN

### 5.1 Compressori FET / Opto / Vari-Mu / VCA (Layout Unificato)

```
┌─────────────────────────────────────────────────────────────────┐
│ TOP BAR: A/B  Copy  Paste  SaveDef  [Preset Browser]  LUFS  TP  GR  +ADV │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│   ┌──────────────┐                           ┌──────────────┐   │
│   │   VU IN      │                           │   VU OUT     │   │
│   │  (circolare  │                           │  (circolare  │   │
│   │   ago)       │                           │   ago)       │   │
│   └──────────────┘                           └──────────────┘   │
│        INPUT ◉                                    OUTPUT ◉      │
│        (Medium)                                   (Medium)      │
│                                                                 │
│   ┌─────────────────────────────────────────────────────────┐   │
│   │                    GR METER CENTRALE                     │   │
│   │         (Circolare ago 96px OPPURE Barre verticali)     │   │
│   │              GR -X.Y dB  [OledReadout Large]             │   │
│   └─────────────────────────────────────────────────────────┘   │
│                                                                 │
│   ┌──────┐  ┌──────┐  ┌──────┐  ┌──────┐  ┌────────────────┐   │
│   │ THR  │  │RATIO │ │ ATK  │ │ REL  │ │  MAKEUP/OUTPUT │   │
│   │(Large)│ │(Enum)│ │(Med) │ │(Med) │ │    (Large)      │   │
│   └──────┘  └──────┘  └──────┘  └──────┘  └────────────────┘   │
│                                                                 │
│   [Opzionale: Knee, Sidechain HPF, Mix, Link, Mode switches]   │
└─────────────────────────────────────────────────────────────────┘
```

**Parametri MAIN (sempre visibili):**
| Parametro | Knob | Note |
|---|---|---|
| Input Gain | Medium | Pre-threshold |
| Threshold | **Large** | Hero control, tacca ore 12 = 0 dB / -20 dB secondo tipo |
| Ratio | EnumSwitch | 4-6 posizioni + ALL per FET |
| Attack | Medium | ms, log scale |
| Release | Medium | ms, log scale |
| Output / Makeup | **Large** | Post-compression |
| Mix (Dry/Wet) | Medium | Solo se parallel compression supportata |

**Parametri ADVANCED (`+ ADV`):**
| Sezione | Controlli |
|---|---|
| **TRANSFORMER** | Iron % (0-100), Hysteresis %, Saturation Type (Clean/Warm/Iron) |
| **DRIFT** | Component Tolerance %, Temp Drift %, Age Simulation |
| **CROSSTALK** | L→R %, R→L %, Phase Shift ° |
| **OVERSAMPLING** | Dropdown: Off / 2x / 4x / 8x (Linear/Min Phase) |
| **CHANNEL SETUP** | Enum: Stereo Link / Dual Mono / M/S / Mid Only / Side Only |
| **SIDECHAIN** | HPF Freq, Tilt, Listen Toggle, External Key Toggle |

---

### 5.2 Equalizzatori Passivi / Console / Surgical

#### 5.2.1 Passive Tube EQ (`greg-eqp1a`) — Stile Program EQ
```
┌─────────────────────────────────────────────────────────────────┐
│ TOP BAR                                                           │
├─────────────────────────────────────────────────────────────────┤
│  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌───────┐  │
│  │ LOW FREQ│  │LOW BOOST│  │LOW CUT  │  │HIGH FREQ│  │HIGH   │  │
│  │ (Enum)  │  │(Chicken)│  │(Enum)   │  │ (Enum)  │  │BOOST  │  │
│  └─────────┘  └─────────┘  └─────────┘  └─────────┘  │(Chick)│  │
│       │           │           │           │           └───────┘  │
│       ▼           ▼           ▼           ▼           ▼          │
│  [20,30,60,   [0..10]     [Off,20,    [3k,4k,5k,  [0..10]      │
│   100 Hz]                     30,60Hz]   8k,10k,   (Boost)      │
│                                   12k,16k]   (Atten)           │
│                                                                 │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │  VU METER (piccolo, orizzontale)    BANDWIDTH (Enum)    │   │
│  └─────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────┘
```
**MAIN:** Low Freq (Enum), Low Boost (Large Chickenhead), Low Cut (Enum), High Freq (Enum), High Boost (Large Chickenhead), High Atten (Large Chickenhead), Bandwidth (Enum)
**ADV:** Tube Drive %, Transformer Iron %, PSU Sag %, Oversampling, Channel Setup

#### 5.2.2 Console Channel EQ (`greg_nl_ch`) — 3/4 Bande Parametriche
```
┌─────────────────────────────────────────────────────────────────┐
│ TOP BAR                                                           │
├─────────────────────────────────────────────────────────────────┤
│  PREAMP SECTION                    EQ SECTION                    │
│  ┌──────┐  ┌──────┐              ┌──────┐  ┌──────┐  ┌──────┐   │
│  │ GAIN │  │ OUT  │              │ HIGH │ │HIGH F│ │ HIGH │   │
│  │(Large)│ │(Large)│             │(Large)│ │(Med) │ │ Q    │   │
│  └──────┘  └──────┘              └──────┘  └──────┘  └──────┘   │
│       │       │                    MID     MID F   MID Q        │
│       ▼       ▼                    LOW     LOW F   LOW Q        │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │  HPF (Enum)  LPF (Enum)  PHASE  VU METER  +ADV          │   │
│  └─────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────┘
```

#### 5.2.3 Surgical EQ (`greg_surgical_eq`) — Colonne Verticali per Banda
```
┌────────────────────────────────────────────────────────────────────────────┐
│ TOP BAR (con LUFS, TP, GR, +ADV)                                              │
├────────────────────────────────────────────────────────────────────────────┤
│  CURVE VIEW INTERATTIVA (altezza 220px, full width, drag punti, scroll Q)   │
├──────┬──────┬──────┬──────┬──────┬──────┬──────┬──────┬──────┬──────┬──────┤
│BAND 1│BAND 2│BAND 3│BAND 4│BAND 5│BAND 6│BAND 7│BAND 8│ ...  │ MAST │      │
├──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┤
│TYPE  │TYPE  │TYPE  │TYPE  │TYPE  │TYPE  │TYPE  │TYPE  │      │ GAIN │      │
│(DD)  │(DD)  │(DD)  │(DD)  │(DD)  │(DD)  │(DD)  │(DD)  │      │(Large)│     │
├──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┤
│ EN/SO│ EN/SO│ EN/SO│ EN/SO│ EN/SO│ EN/SO│ EN/SO│ EN/SO│      │  FREQ │     │
│(Pill)│(Pill)│(Pill)│(Pill)│(Pill)│(Pill)│(Pill)│(Pill)│      │ (Med) │     │
├──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┤
│ GAIN │ GAIN │ GAIN │ GAIN │ GAIN │ GAIN │ GAIN │ GAIN │      │   Q   │     │
│(Large) (Large) (Large) (Large) (Large) (Large) (Large) (Large)    │ (Med) │     │
├──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┤
│ FREQ │ FREQ │ FREQ │ FREQ │ FREQ │ FREQ │ FREQ │ FREQ │      │AUTO-G │     │
│(Med) │(Med) │(Med) │(Med) │(Med) │(Med) │(Med) │(Med) │      │(Toggle)    │
├──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┤
│  Q   │  Q   │  Q   │  Q   │  Q   │  Q   │  Q   │  Q   │      │ DYN   │     │
│(Med) │(Med) │(Med) │(Med) │(Med) │(Med) │(Med) │(Med) │      │(Toggle)    │
├──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┼──────┤
│ M/S  │ M/S  │ M/S  │ M/S  │ M/S  │ M/S  │ M/S  │ M/S  │      │       │     │
│(Enum)│(Enum)│(Enum)│(Enum)│(Enum)│(Enum)│(Enum)│(Enum)│      │       │     │
└──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┴──────┘
```
**MAIN:** Tutte le colonne bande (max 16, scroll orizzontale) + Master Gain + Curve View
**ADV:** Oversampling, Linear/Min Phase, Latency Comp, Channel Setup, Spectrum Analyzer Overlay

---

### 5.3 Saturatori, Console, Nastro

#### 5.3.1 Tube Saturator / Transformer Iron
```
┌─────────────────────────────────────────────────────────────────┐
│ TOP BAR                                                           │
├─────────────────────────────────────────────────────────────────┤
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐        │
│  │  DRIVE   │  │  BIAS    │  │  MIX     │  │  OUTPUT  │        │
│  │ (Large)  │  │ (Medium) │  │ (Medium) │  │ (Large)  │        │
│  └──────────┘  └──────────┘  └──────────┘  └──────────┘        │
│       │            │            │            │                   │
│       ▼            ▼            ▼            ▼                   │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │  HARMONICS: H2% ◉  H3% ◉  H4% ◉  H5% ◉   VU IN/OUT     │   │
│  └─────────────────────────────────────────────────────────┘   │
│                                                                 │
│  [Model: Triode/Pentode/Triode+Transformer]  [Oversampling]    │
└─────────────────────────────────────────────────────────────────┘
```
**MAIN:** Drive (Large), Bias (Medium), Mix (Medium), Output (Large), Harmonics readout (4 barre H2-H5)
**ADV:** Transformer Model, Iron Hysteresis %, PSU Sag %, Component Drift, Oversampling, Channel Setup

#### 5.3.2 Tape (`greg_tape`)
```
┌─────────────────────────────────────────────────────────────────┐
│ TOP BAR                                                           │
├─────────────────────────────────────────────────────────────────┤
│  ┌────────┐  ┌────────┐  ┌────────┐  ┌────────┐  ┌────────┐    │
│  │ SPEED  │  │  BIAS  │  │  DRIVE │  │  MIX   │  │ OUTPUT │    │
│  │ (Enum) │  │ (Med)  │  │ (Large)│  │ (Med)  │  │ (Large)│    │
│  └────────┘  └────────┘  └────────┘  └────────┘  └────────┘    │
│       │        │        │        │        │        │            │
│       ▼        ▼        ▼        ▼        ▼        ▼            │
│  [7.5,15,30]  [±%]    [Sat%]   [Dry/Wet] [Trim]                  │
│   ips         NAB/CCIR                  (dB)                   │
│                                                                 │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │  VU IN (vert)     VU OUT (vert)     GR/COMP (ago)       │   │
│  │  [NAB/CCIR]       [NAB/CCIR]        [Head Bump Hz]       │   │
│  └─────────────────────────────────────────────────────────┘   │
│                                                                 │
│  [Wow/Flutter %]  [Crosstalk %]  [Asperity %]  [Oversampling]  │
└─────────────────────────────────────────────────────────────────┘
```
**MAIN:** Speed (Enum 7.5/15/30), Bias (Medium), Drive (Large), Mix (Medium), Output (Large), EQ Curve (Enum NAB/CCIR), Head Bump (Medium)
**ADV:** Wow/Flutter %, Crosstalk %, Asperity %, Hysteresis %, Reel Size, Oversampling, Channel Setup

---

### 5.4 Spazio, Modulazione, Utility

#### 5.4.1 Space / Reverb (`greg_space`)
```
┌─────────────────────────────────────────────────────────────────┐
│ TOP BAR                                                           │
├─────────────────────────────────────────────────────────────────┤
│  ┌─────────────────────────────────────────────────────────┐   │
│  │           3D POSITIONING VIEW (XY + Z)                   │   │
│  │   [Source ◆] → [Early Reflections] → [Late FDN Tail]    │   │
│  └─────────────────────────────────────────────────────────┘   │
│                                                                 │
│  ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌────────────┐  │
│  │ PRE  │ │ SIZE │ │ DECAY│ │ DAMP │ │ MIX  │ │  WIDTH     │  │
│  │(Med) │ │(Large)│ │(Large)│ │(Med) │ │(Large)│ │ (Med)     │  │
│  └──────┘ └──────┘ └──────┘ └──────┘ └──────┘ └────────────┘  │
│                                                                 │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │  CORRELATION METER (goniometro)  VU IN/OUT  LUFS/TP     │   │
│  └─────────────────────────────────────────────────────────┘   │
│                                                                 │
│  [Engine: FDN / Acoustic Room / Hybrid]  [Oversampling]  +ADV  │
└─────────────────────────────────────────────────────────────────┘
```

#### 5.4.2 Chorus Ensemble (`greg_chorus_ensemble`)
```
┌─────────────────────────────────────────────────────────────────┐
│ TOP BAR                                                           │
├─────────────────────────────────────────────────────────────────┤
│  ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌────────────┐  │
│  │ RATE │ │ DEPTH│ │VOICES│ │ SPREAD│ │ MIX  │ │  OUTPUT    │  │
│  │(Med) │ │(Med) │ │(Enum)│ │(Med) │ │(Large)│ │ (Large)    │  │
│  └──────┘ └──────┘ └──────┘ └──────┘ └──────┘ └────────────┘  │
│                                                                 │
│  [Mode: Mono/Stereo/Ensemble]  [BBD Model: Clean/Warm/Dirty]   │
│  VU IN/OUT  +ADV                                                │
└─────────────────────────────────────────────────────────────────┘
```

#### 5.4.3 Stereo Imager (`greg_stereo_imager`)
```
┌─────────────────────────────────────────────────────────────────┐
│ TOP BAR                                                           │
├─────────────────────────────────────────────────────────────────┤
│  ┌─────────────────────────────────────────────────────────┐   │
│  │        CORRELATION METER + GONIOMETRO (full width)       │   │
│  └─────────────────────────────────────────────────────────┘   │
│                                                                 │
│  ┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐ ┌────────────────────┐   │
│  │ WIDTH│ │ MONO │ │  TILT│ │ PAN  │ │   OUTPUT GAIN      │   │
│  │(Large)│ │(Enum)│ │(Med) │ │(Med) │ │     (Large)        │   │
│  └──────┘ └──────┘ └──────┘ └──────┘ └────────────────────┘   │
│       │      FREQ    │      │                                  │
│       ▼      (Med)   ▼      ▼                                  │
│  [Mono Maker < Freq]  [Phase Correlation]  VU IN/OUT  +ADV    │
└─────────────────────────────────────────────────────────────────┘
```

#### 5.4.4 Meter Suite (`greg_meter_suite`) — Solo Metering, Nessun Controllo Audio
```
┌─────────────────────────────────────────────────────────────────┐
│ TOP BAR (Preset: K-14 / K-20 / EBU R128 / Custom)               │
├─────────────────────────────────────────────────────────────────┤
│  ┌─────────────────┐  ┌─────────────────┐  ┌────────────────┐  │
│  │  SPECTRUM       │  │  GONIOMETER     │  │  LUFS HISTORY  │  │
│  │  ANALYZER       │  │  + CORRELATION  │  │  (M/S/I)       │  │
│  │  (1/3 oct,      │  │  (Lissajous +   │  │  M  S  I       │  │
│  │   peak hold,    │  │   correlation   │  │  ◉  ◉  ◉       │  │
│  │   configurable) │  │   meter)        │  │  -14 -14 -14   │  │
│  └─────────────────┘  └─────────────────┘  └────────────────┘  │
│                                                                 │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │  TRUE PEAK METER (4x oversampled)  |  VU IN/OUT (opt)   │   │
│  │  L: -0.3 dBTP  R: -0.1 dBTP                            │   │
│  └─────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────┘
```

---

### 5.5 Console Modulare & Patchbay

#### 5.5.1 Console Mixer (`greg_nl_mixer`) — 24ch + 8 Bus
```
┌─────────────────────────────────────────────────────────────────────────────┐
│ TOP BAR (Global: A/B, Copy/Paste, Preset, +ADV, Master LUFS/TP)              │
├─────────────────────────────────────────────────────────────────────────────┤
│  CHANNEL STRIPS (scroll orizzontale, 24 canali)                              │
│  ┌────┬────┬────┬────┬────┬────┬────┬────┬────┬────┬────┬────┬────┬────┐   │
│  │CH 1│CH 2│CH 3│CH 4│CH 5│CH 6│CH 7│CH 8│CH 9│CH10│CH11│CH12│...│CH24│   │
│  ├────┼────┼────┼────┼────┼────┼────┼────┼────┼────┼────┼────┼────┼────┤   │
│  │GAIN│GAIN│GAIN│GAIN│GAIN│GAIN│GAIN│GAIN│GAIN│GAIN│GAIN│GAIN│   │GAIN│   │
│  │(Med) (Med) (Med) (Med) (Med) (Med) (Med) (Med) (Med) (Med) (Med) (Med)  │   │
│  ├────┼────┼────┼────┼────┼────┼────┼────┼────┼────┼────┼────┼────┼────┤   │
│  │ VU │ VU │ VU │ VU │ VU │ VU │ VU │ VU │ VU │ VU │ VU │ VU │   │ VU │   │
│  └────┴────┴────┴────┴────┴────┴────┴────┴────┴────┴────┴────┴────┴────┘   │
│                                                                              │
│  BUS SECTION (8 Bus + Master)                                                │
│  ┌────┬────┬────┬────┬────┬────┬────┬────┬──────────┐                       │
│  │BUS1│BUS2│BUS3│BUS4│BUS5│BUS6│BUS7│BUS8│  MASTER  │                       │
│  ├────┼────┼────┼────┼────┼────┼────┼────┼──────────┤                       │
│  │LEVEL│LEVEL│LEVEL│LEVEL│LEVEL│LEVEL│LEVEL│LEVEL│  LEVEL   │               │
│  │(Med) (Med) (Med) (Med) (Med) (Med) (Med) (Med)  (Large)  │               │
│  ├────┼────┼────┼────┼────┼────┼────┼────┼──────────┤                       │
│  │ VU  │ VU  │ VU  │ VU  │ VU  │ VU  │ VU  │ VU  │   VU     │               │
│  └────┴────┴────┴────┴────┴────┴────┴────┴──────────┘                       │
│                                                                              │
│  [Crosstalk %] [Transformer Iron %] [PSU Sag %] [Oversampling] [+ADV]       │
└─────────────────────────────────────────────────────────────────────────────┘
```

#### 5.5.2 Patchbay / Sub-host (`greg_bay`)
```
┌─────────────────────────────────────────────────────────────────┐
│ TOP BAR (Preset Chain, +ADV)                                      │
├─────────────────────────────────────────────────────────────────┤
│  ┌─────────────────────────────────────────────────────────┐   │
│  │         VISUAL SIGNAL FLOW (nodi CLAP collegabili)       │   │
│  │  [IN] → [PLUGIN 1] → [PLUGIN 2] → [PLUGIN 3] → [OUT]    │   │
│  │           ↓          ↓          ↓                        │   │
│  │        [SEND 1]    [SEND 2]    [INSERT]                  │   │
│  └─────────────────────────────────────────────────────────┘   │
│                                                                 │
│  SLOT RACK (8 slot verticali, drag-drop plugin CLAP)            │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │ SLOT 1  [Plugin Name ▼]  [BYPASS]  [EDIT]  [X]          │   │
│  │ SLOT 2  [Plugin Name ▼]  [BYPASS]  [EDIT]  [X]          │   │
│  │ ...                                                    │   │
│  │ SLOT 8  [Plugin Name ▼]  [BYPASS]  [EDIT]  [X]          │   │
│  └─────────────────────────────────────────────────────────┘   │
│                                                                 │
│  MASTER:  [VU IN]  [VU OUT]  [LUFS]  [TP]  [DRY/WET]  [BYPASS]  │
└─────────────────────────────────────────────────────────────────┘
```

---

## 6. PARTIZIONE PARAMETRI MAIN / ADVANCED PER PLUGIN

### 6.1 Compressori (6 plugin)

| Plugin | MAIN (Hero + Essential) | ADVANCED (`+ ADV`) |
|---|---|---|
| `greg_76` (FET) | Input, **Threshold**, Ratio (Enum), Attack, Release, **Output**, Mix | Transformer Iron%, Hysteresis%, Drift%, Oversampling, Channel Setup, Sidechain HPF/Tilt/Listen/Ext |
| `greg-a2a` (Opto Tube) | **Peak Reduction**, **Gain**, Limit/Compress (Enum), VU Meter Mode | Tube Bias%, Transformer Iron%, PSU Sag%, Cell Response (T4 Vintage/Silverface), Oversampling, Channel Setup |
| `greg-a3a` (Opto SS) | **Peak Reduction**, **Gain**, Limit/Compress (Enum), VU Meter Mode | Discrete Opamp Model%, PSU Sag%, Drift%, Oversampling, Channel Setup, Sidechain |
| `greg_2500` (VCA API) | **Threshold**, Ratio (Enum), Attack, Release, **Makeup**, Mix, Thrust (Enum), Knee (Enum) | Feed-forward/Feedback (Enum), Transformer Iron%, Crosstalk%, Oversampling, Channel Setup, Sidechain HPF/Tilt |
| `greg-bus-comp` (VCA SSL) | **Threshold**, Ratio (Enum), Attack, Release, **Makeup**, Auto Makeup (Toggle), Mix | Transformer Iron%, Crosstalk%, Oversampling, Channel Setup, Sidechain HPF/Listen |
| `greg-child` (Vari-Mu) | **Input**, **Threshold**, Time Constants (Enum 6 pos), **Output**, Mix | Transformer Iron%, Hysteresis%, Tube Bias%, PSU Sag%, Oversampling, Channel Setup, Sidechain |

> **Nota:** Tutti i compressori espongono `Threshold` come parametro automabile (Large knob), come da `GUI_SPEC.md` §4.5.

---

### 6.2 Equalizzatori (2 plugin implementati)

| Plugin | MAIN | ADVANCED |
|---|---|---|
| `greg-eqp1a` (Passive Tube) | Low Freq (Enum), Low Boost (Large), Low Cut (Enum), High Freq (Enum), High Boost (Large), High Atten (Large), Bandwidth (Enum), VU Meter | Tube Drive%, Transformer Iron%, PSU Sag%, Oversampling, Channel Setup |
| `greg-surgical-eq` (Surgical) | **8-16 Bande** (ciascuna: Type DD, Enable/Solo Pill, **Gain Large**, Freq Med, Q Med, Dynamic Toggle, M/S Enum, Auto-Gain Toggle) + Master Gain Large + Curve View | Oversampling, Linear/Min Phase, Latency Comp, Channel Setup, Spectrum Overlay, Auto-Gain Reference |

---

### 6.3 Saturazione, Console, Nastro (3 plugin implementati)

| Plugin | MAIN | ADVANCED |
|---|---|---|
| `greg_nl_ch` (Console Channel) | **Gain Large**, **Output Large**, EQ: High Gain Large / High Freq Med / High Q Med, Mid Gain/Freq/Q, Low Gain/Freq/Q, HPF Enum, LPF Enum, Phase Toggle, VU | Transformer In/Out Iron%, Hysteresis%, Opamp Model%, PSU Sag%, Drift%, Oversampling, Channel Setup |
| `greg_tape` (Tape) | Speed Enum (7.5/15/30), Bias Med, **Drive Large**, Mix Med, **Output Large**, EQ Curve Enum (NAB/CCIR), Head Bump Med, Wow/Flutter Med | Hysteresis%, Crosstalk%, Asperity%, Reel Size, Oversampling, Channel Setup |
| `greg_nl_mixer` (Console Mixer) | 24× Gain Med + VU, 8 Bus Level Med + VU, Master Level Large + VU, Crosstalk Global Med | Transformer Iron%, PSU Sag%, Impedance Load%, Oversampling, Channel Setup per canale/bus |

---

### 6.4 Spazio, Modulazione, Utility (4 plugin implementati)

| Plugin | MAIN | ADVANCED |
|---|---|---|
| `greg_space` (Reverb) | Pre-Delay Med, **Size Large**, **Decay Large**, Damp Med, **Mix Large**, Width Med, Engine Enum (FDN/Room/Hybrid), 3D Position View | Oversampling, Modulation Depth/Rate, Early Reflection Count, Late Diffusion, Channel Setup |
| `greg_chorus_ensemble` | Rate Med, Depth Med, Voices Enum (1/2/4/6/8), Spread Med, **Mix Large**, **Output Large**, Mode Enum (Mono/Stereo/Ensemble), BBD Model Enum | Oversampling, LFO Shape, Feedback %, Channel Setup |
| `greg_stereo_imager` | **Width Large**, Mono Maker Enum (Off/80/120/200/300/500Hz), Tilt Med, Pan Med, **Output Large**, Correlation Meter | Oversampling, Phase Rotation, Channel Setup |
| `greg_meter_suite` | **Nessun controllo audio** — Solo metering: Spectrum, Goniometer, LUFS History, True Peak, VU In/Out (opt) | Reference Level (K-14/K-20/EBU), Spectrum Config, Goniometer Config, LUFS Window, Channel Setup |

---

### 6.5 Utility Matrici (3 plugin implementati)

| Plugin | MAIN | ADVANCED |
|---|---|---|
| `greg-ms-encoder` | **Nessun controllo** — Matrice fissa L/R → M/S, VU In/Out | Channel Setup, Phase Invert L/R |
| `greg-ms-decoder` | **Nessun controllo** — Matrice fissa M/S → L/R, VU In/Out | Channel Setup, Phase Invert M/S |
| `greg-phase` | Polarity L (Toggle), Polarity R (Toggle), Delay L Med, Delay R Med, Link (Toggle), VU In/Out | Oversampling, Channel Setup |

---

### 6.6 Limiter & Gate (2 plugin implementati)

| Plugin | MAIN | ADVANCED |
|---|---|---|
| `greg-limiter` (True-Peak) | **Threshold Large**, **Ceiling Large**, Release Med, **Output Large**, Mix Med, Oversampling Enum (2x/4x/8x), Lookahead Med, Knee Med | True-Peak Mode, Transient Preserve %, Channel Setup, Dither (TPDF/Noise-Shaping) |
| `greg-gate` (Gate/Expander) | **Threshold Large**, Ratio Enum (Expander 1.5:1..∞:1), Attack Med, Hold Med, Release Med, **Range Large**, **Output Large**, Hysteresis Med, Sidechain HPF Med | Lookahead, Zero-Cross Detector, Channel Setup, Sidechain Listen/Ext |

---

## 7. REGOLE DI STILE VINCOLANTI (Checklist per Cline)

### 7.1 Colori & Token
- [ ] Tutti i colori riferiti a `tokens::*` — **zero hardcoded hex** nei widget
- [ ] `ACCENT_AMBER` usato per: tacca ore 12, GR meter, automazione attiva, warning
- [ ] `ACCENT_CYAN` usato per: meter IN/OUT, M/S Mid, sidechain attivo
- [ ] `ACCENT_GREEN` usato per: gain reduction norm, bypass off, safe
- [ ] `ACCENT_RED` usato per: clip, overload, mute, limit
- [ ] `OLED_DARK` per tutti i readout numerici e background grafici

### 7.2 Manopole & Controlli
- [ ] **Tutte** le manopole hanno tacca ore 12 al valore default/neutro
- [ ] Large (64px) solo per: Threshold, Output/Makeup, Drive/Trim, EQ Gain principali
- [ ] Medium (48px) per: Input, Ratio (se knob), Attack, Release, Mix, Freq, Q, Width
- [ ] Small (36px) **non usato** in layout base (riservato a GUI Designer)
- [ ] Bipolari (Pan, Width, Tilt) → tacca ore 12 = centro (0%)
- [ ] KnobStyle mappato per famiglia hardware (Tabella §4)

### 7.3 Meter
- [ ] Meter IN/OUT sempre visibili in MAIN (posizione: IN alto sx, OUT alto dx)
- [ ] GR meter **centrale** sotto Threshold/Ratio/Attack/Release, ≥ 120×40px se barre, 96px diametro se ago
- [ ] Smoothing: VU τ=50ms, PPM τ=10ms, True-Peak τ=2ms
- [ ] Thread audio scrive **solo** `AtomicU32`/`AtomicBool` `Ordering::Relaxed` + sanitizzazione `is_finite()`

### 7.4 Top Bar & ADV
- [ ] TopBar universale su **tutti** i plugin (A/B, Copy, Paste, Save Default, Preset <>, LUFS-M, LUFS-S, TP, GR, +ADV)
- [ ] `+ ADV` apre pannello slide-down 200ms, max 40% altezza finestra
- [ ] ADV contiene **solo** tarature interne (Transformer, Drift, Crosstalk, Oversampling, Channel Setup, Sidechain dettagli)

### 7.5 EQ Surgical — Colonne Verticali
- [ ] Ogni banda = colonna verticale completa (Type DD → Enable/Solo → Gain Large → Freq Med → Q Med → Dynamic → M/S → Auto-Gain)
- [ ] Curve View interattiva full-width sopra le colonne (drag punto = freq/gain, scroll = Q)
- [ ] Scroll orizzontale se bande > 8

### 7.6 Zero Marchi Registrati
- [ ] Nomi parametri: tecnici allusivi (`threshold_db`, `ratio_enum`, `attack_ms`, `transformer_iron_pct`)
- [ ] Enum variant: `GregDiscreteFetRevA`, `GregDiscreteOptoTube`, `GregDiscreteVariMu670`, ecc.
- [ ] Preset: `Greg FET Fast`, `Greg Opto Vocal`, `Greg VariMu Mastering`, ecc.
- [ ] Commenti/codice: zero "Neve", "SSL", "API", "Fairchild", "Pultec", "Urei", "Teletronix", "DBX", "Manley", "Harrison", "Studer", ecc.

### 7.7 Real-Time Safety
- [ ] `#![forbid(unsafe_code)]` in ogni crate
- [ ] `process()`: zero alloc, zero lock, zero I/O, `f64` interno, sanitizzazione NaN/Inf→0.0
- [ ] Bypass crossfade click-free, Dry-Wet crossfade click-free
- [ ] Silence-in → silence-out garantito

---

## 8. FILE DA CREARE / AGGIORNARE

| File | Descrizione |
|---|---|
| `crates/greg_gui_core/src/gui_tokens.rs` | Token colori, geometria, font (singola fonte verità) |
| `crates/greg_gui_core/src/widgets/rotary_knob.rs` | RotaryKnob completo (Large/Medium/Small, 3 stili, gesture) |
| `crates/greg_gui_core/src/widgets/vu_meter.rs` | VuMeter (circolare ago, orizzontale, verticale, barre LED) |
| `crates/greg_gui_core/src/widgets/enum_switch.rs` | EnumSwitch (RotaryClick, ToggleRow, PillRow + gesture host) |
| `crates/greg_gui_core/src/widgets/toggle_switch.rs` | ToggleSwitch (Lever, PillLED, PushButton) |
| `crates/greg_gui_core/src/widgets/dropdown_select.rs` | DropdownSelect (gesture host completo) |
| `crates/greg_gui_core/src/widgets/oled_readout.rs` | OledReadout (formati DB/HZ/MS/PCT/DBFS/LUFS) |
| `crates/greg_gui_core/src/widgets/top_bar.rs` | TopBar universale |
| `crates/greg_gui_core/src/widgets/eq_column.rs` | EqColumn per surgical EQ |
| `crates/greg_gui_core/src/widgets/adv_panel.rs` | AdvPanel slide-down |
| `crates/greg_gui_core/src/layout/` | Layout JSON per ogni plugin (`gui_layout_<plugin>.json`) |
| `docs/GUI_STYLE_GUIDE.md` | Questo documento (versione markdown per riferimento umano) |
| `docs/PLUGIN_LAYOUTS.md` | Tabella MAIN/ADVANCED per plugin (estratta da §6) |

---

## 9. PROSSIMI TASK PER CLINE (Priorità)

1. **P2-17** — Implementare `gui_tokens.rs` + tutti i widget base (§3) con test unitari Vizia
2. **P2-18** — Creare `gui_layout_<plugin>.json` per i 18 plugin usando layout §5
3. **P2-19** — Integrare widget nei plugin: collegare `param_id` bidirezionale, verificare `clap-signal-host` 18/18 PASS
4. **P2-20** — Fix GR meter scrivendo da `process()` (già tracciato P2-15 ✅) + verifica EnumSwitch/DropdownSelect gesture
5. **P2-21** — Audit marchi registrati su tutti i file `.rs`, `.json`, `.md` (grep zero occorrenze brand)
6. **P2-22** — Build release, `cargo test --workspace`, `cargo clippy -D warnings`, install `~/.clap/Analog-vibe/`, aggiorna `STATE.md`

---

*Documento generato per Greg Audio Analog-Vibe Suite — Design System v1.0*  
*Basato su reference hardware reali, zero marchi registrati, stile Hybrid Bench piatto 2D*  
*Proprietà: Alberto Gregorio Ferraris — Licenza Dual GPLv3+ / Commerciale*| **Console Channel** (stile Neve 1073) | `neve_1073_preamp_equalizer_01.jpg` | Manopole nere con anello metallico, selettori Frequency a 4 posizioni, EQ a 3 bande con switch, VU meter, pannello blu notte, viti Torx |
| **Console Channel** (stile Harrison 32C) | `harrison_32c_console_channel_01.jpg` | Manopole nere grandi, switch a levetta, fader lungo, meter LED a 12 segmenti, layout modulare verticale |
| **Passive Tube EQ** (stile Pultec EQP-1A) | `pultec_eqp-1a_equalizer_01.jpg` | Manopole grandi nere, switch Boost/Cut separati per low/high, selettori Frequency, amplificatore valvolare a vista, pannello alluminio spazzolato |
| **Massive Passive EQ** (stile Manley) | `manley_massive_passive_eq_01.jpg` | Manopole nere con tacca bianca, switch a levetta, meter LED, layout stereo affiancato, pannello nero |
| **Tape Recorder** (stile Studer A800) | `studer_a800_tape_recorder_01.jpg` | Pulsanti rettangolari illuminati, VU meter analogici, selettori rotativi Speed/EQ, pannello grigio chiaro, display digitale rosso |
| **Preamp** (stile API 512c) | `api_512c_preamp_01/02.jpg` | Manopola Gain grande, switch Polarity/Pad, LED Signal Present (verde), pannello nero, connettori XLR a vista |

---

## 2. SINTESI STILE ESTRATTO

**Caratteristiche comuni ricorrenti:**
- Pannello frontale: alluminio anodizzato spazzolato (grigio chiaro `#1A1D23` / nero opaco `#20232A`) o blu notte console (`#1E2A3A`)
- Manopole: bakelite nera lucida con tacca bianca ore 12, anello metallico satinato attorno
- Meter: lancetta analogica con scala -20/-10/-7/-5/-3/0/+3 dB, retroilluminazione ambra `#E5A93B`
- Switch: levetta metallica bipolare (on/off, limit/compress) o selettore rotativo a scatti
- LED: verde signal present, ambra gain reduction, rosso clip
- Viti Torx a vista ai 4 angoli
- Lettering bianco/nero inciso, font sans-serif tecnico
- Zero gradienti 3D, zero glassmorphism, zero neon — tutto piatto 2D

---

## 3. PALETTE COLORI TOKEN (Unica Definizione in `crates/greg_gui_core/src/gui_tokens.rs`)

```rust
// gui_tokens.rs — Greg Audio Design Tokens
pub struct Palette {
    // Superfici strutturali
    pub panel_base: Color,       // #1A1D23 — alluminio anodizzato scuro
    pub panel_alt: Color,        // #20232A — pannello secondario
    pub panel_console: Color,    // #1E2A3A — blu notte console
    pub surface_dark: Color,     // #0D0F14 — OLED/meter background
    pub border_hairline: Color,  // #3A3F4A — bordo sottile
    pub screw_void: Color,       // #08090C — foro vite

    // Testi e etichette
    pub label_primary: Color,    // #F0F0F0 — bianco caldo
    pub label_secondary: Color,  // #A0A4A8 — grigio chiaro
    pub label_muted: Color,      // #6A6E72 — grigio spento

    // Accenti funzionali
    pub accent_amber: Color,     // #E5A93B — ambra (meter, GR, focus)
    pub accent_cyan: Color,      // #3BC7E5 — ciano (secondario, link stereo)
    pub accent_green: Color,     // #4ADE80 — verde (signal present, enable)
    pub accent_red: Color,       // #EF4444 — rosso (clip, bypass attivo)
    pub accent_violet: Color,    // #8B5CF6 — viola (M/S, mid/side mode)

    // Manopole
    pub knob_body: Color,        // #0F1115 — bakelite nera
    pub knob_ring: Color,        // #4A4F5A — anello metallico satinato
    pub knob_indicator: Color,   // #FFFFFF — tacca bianca ore 12
    pub knob_track: Color,       // #2A2E36 — arco di selezione

    // Meter
    pub meter_face: Color,       // #0D0F14 — fondo lancetta
    pub meter_scale: Color,      // #E5E5E5 — tacche scala
    pub meter_needle: Color,     // #E5A93B — ago ambra
    pub meter_red_zone: Color,   // #EF4444 — zona rossa +3/+6 dB

    // LED e indicatori
    pub led_green: Color,        // #4ADE80
    pub led_amber: Color,        // #E5A93B
    pub led_red: Color,          // #EF4444

    // Stati UI
    pub state_hover: Color,      // rgba(255,255,255,0.08)
    pub state_active: Color,     // rgba(229,169,59,0.20)
    pub state_disabled: Color,   // rgba(160,164,168,0.30)
}
```

---

## 4. WIDGET SYSTEM (Componenti Vizia Riutilizzabili)

### 4.1 KnobLarge (64×64 px)
- Corpo cerchio bakelite `#0F1115`, diametro 64
- Anello metallico esterno `#4A4F5A`, spessore 2px
- Arco di selezione (track) `#2A2E36` da -135° a +135°
- Valore attivo arco ambra `#E5A93B`
- Tacca bianca ore 12 (default) — rotazione -135°→+135°
- Valore numerico sotto (font sans-serif 11px, label_secondary)
- Drag verticale, doppio-click reset default
- Supporto bipolar: tacca ore 12 = 0.0 (es. Pan, M/S Width)
- Supporto unipolar: tacca ore 12 = 50% default

### 4.2 KnobMedium (48×48 px)
- Come KnobLarge ma diametro 48, font 10px
- Per parametri secondari MAIN

### 4.3 KnobSmall (36×36 px)
- Diametro 36, font 9px
- Per parametri ADVANCED o dense metering

### 4.4 RotarySwitch (46×46 px)
- Cerchio bakelite `#0F1115`, diametro 46
- Tacca bianca indicante posizione
- Label sotto (es. "4:1", "80 Hz", "Off")
- Click cicla posizioni, drag verticale
- Per Ratio, Frequency, Attack, Release, Knee

### 4.5 ToggleSwitch (40×24 px)
- Levetta metallica bipolare
- Background track `#2A2E36`
- Levetta grigio metallico `#4A4F5A` con ombra 1px
- Label sotto
- Per Limit/Compress, In/Out, Polarity, Bypass

### 4.6 LedButton (28×28 px)
- Cerchio LED diametro 28
- Off: `#2A2E36` spento
- On green: `#4ADE80` + glow 2px
- On amber: `#E5A93B`
- On red: `#EF4444`
- Per Signal Present, Clip, Bypass, Enable Band

### 4.7 VUMeter (200×120 px orizzontale / 120×200 verticale)
- Sfondo `#0D0F14`
- Scala -20/-10/-7/-5/-3/0/+3 dB, tacche `#E5E5E5`
- Zona rossa +3/+6 dB `#EF4444`
- Ago ambra `#E5A93B`, pivot centrale basso
- Animazione ballistica (attack 10ms, release 300ms)
- Retroilluminazione ambra soffusa

### 4.8 GRBarMeter (120×16 px)
- Barra orizzontale, sfondo `#0D0F14`
- Fill ambra `#E5A93B` da sinistra (0 dB) a destra (-20 dB)
- Valore numerico -X.X dB sotto
- Aggiornamento real-time atomic

### 4.9 PeakMeter (12×80 px verticale)
- Barra verticale LED-like
- Segmenti: verde 0-80%, ambra 80-95%, rosso 95-100%
- Hold peak 2s

### 4.10 ColumnEQ (Colonna verticale per banda)
- Header: Enable LED + Solo LED + Bypass LED
- Freq: KnobMedium + RotarySwitch (Hz)
- Gain: KnobLarge verticale (dB)
- Q: KnobSmall
- Type: Dropdown (Bell/Shelf/HP/LP/Notch)
- Dynamic: ToggleSwitch + Threshold KnobSmall
- M/S: EnumSwitch (Mid/Side/Stereo)
- Curve visuale interattiva in background (Waveform plot)
- Larghezza colonna 90px, altezza 280px

### 4.11 TopBar (Universale, altezza 48px)
- SX: Logo "GREG" + Plugin Name
- Centro: Preset Browser dropdown + A/B Compare + Copy/Paste + Save Default
- DX: Input Meter (PeakMeter mini) + Output Meter + GRBarMeter
- Sfondo `#1A1D23`, border-bottom 1px `#3A3F4A`

### 4.12 AdvancedDrawer (+ADV)
- Toggle in alto a destra
- Apre pannello scorrevole bottom/side
- Contiene: Oversampling, Drift, Crosstalk, Channel Setup, Polarity, Knee, Auto-Makeup, Sidechain HPF
- Sfondo `#20232A`, border-top 1px `#3A3F4A`

---

## 5. LAYOUT PER PLUGIN

### 5.1 EQUALIZZATORI

#### `greg_passive_eq` (EQ Passivo Valvolare)
- **MAIN**: Low Freq (KnobLarge), Low Boost (KnobLarge), Low Cut (KnobLarge), High Freq (KnobLarge), High Boost (KnobLarge), High Cut (KnobLarge), Output Gain (KnobMedium), Bypass (ToggleSwitch)
- **ADVANCED**: Tube Bias (KnobSmall), Hysteresis Amount (KnobSmall), Oversampling (EnumSwitch), Channel Setup (EnumSwitch Mono/Stereo), Polarity L/R (ToggleSwitch)
- **Layout**: Pannello alluminio `#1A1D23`. Due sezioni LOW/HIGH affiancate, ogni sezione 3 knobLarge verticali (Freq, Boost, Cut). Output Gain + Bypass in basso. Stile: manopole bakelite nere, switch Boost/Cut separati (ricordo EQP-1A). Nessun meter (EQ passivo pulito).

#### `greg_console_eq` (EQ Console Classe A)
- **MAIN**: HP Freq (RotarySwitch), LP Freq (RotarySwitch), Low Freq (KnobLarge), Low Gain (KnobLarge), Mid Freq (KnobLarge), Mid Gain (KnobLarge), Mid Q (KnobSmall), High Freq (KnobLarge), High Gain (KnobLarge), Output (KnobMedium)
- **ADVANCED**: Transformer Drive (KnobSmall), Crosstalk (KnobSmall), Oversampling (EnumSwitch), Channel Setup, Polarity
- **Layout**: Pannello blu notte `#1E2A3A` (console). HP/LP in alto (RotarySwitch). 3 bande EQ in fila (Low/Mid/High), ognuna Freq+Gain affiancati, Q sotto Mid. Output in basso dx. Stile: manopole nere con anello metallico, selettori Frequency a scatti (ricordo console channel).

#### `greg_surgical_eq` (EQ Chirurgico Multi-Banda)
- **MAIN**: 8 Colonne EQ verticali (ognuna: Enable LED, Freq KnobMedium, Gain KnobLarge, Q KnobSmall, Type Dropdown, Solo LED, Bypass LED). Global: Output Gain (KnobMedium), Auto-Gain (ToggleSwitch), Phase Mode (EnumSwitch Min/Linear)
- **ADVANCED**: Dynamic per banda (Toggle + Threshold + Ratio), M/S per banda (EnumSwitch), Oversampling (EnumSwitch 2x/4x/8x), Channel Setup, Lookahead (KnobSmall)
- **Layout**: 8 colonne verticali affiancate, larghezza 90px ciascuna. Curve EQ interattive in background (plot full-width). TopBar universale. Stile: moderno digitale pulito, colonne verticali (esplicito requisito GUI_SPEC).

#### `greg_air_eq` (EQ Presenza/Aria)
- **MAIN**: Sub Freq (KnobLarge), Sub Gain (KnobLarge), Air Freq (KnobLarge), Air Gain (KnobLarge), Presence Freq (KnobMedium), Presence Gain (KnobMedium), Output (KnobMedium)
- **ADVANCED**: Harmonic Amount (KnobSmall), Oversampling (EnumSwitch), Channel Setup, Polarity
- **Layout**: 3 sezioni (SUB, PRESENCE, AIR) orizzontali. Knobs grandi per Sub/Air, medi per Presence. Pannello `#1A1D23`. Stile pulito, accento ambra su Sub, ciano su Air.

#### `greg_tilt_eq` (EQ Tilt)
- **MAIN**: Tilt Frequency (KnobLarge, perno centrale ore 12 = 0 dB), Tilt Amount (KnobLarge), Output (KnobMedium), Bypass
- **ADVANCED**: Transformer Saturation (KnobSmall), Oversampling, Channel Setup, Polarity
- **Layout**: Centrale: grande KnobLarge Tilt (bipolare, tacca ore 12). Sotto: Tilt Amount. Pannello minimale. Stile: perno centrale con arco ambra/ciano (basso/alto).

---

### 5.2 COMPRESSORI & LIMITER

#### `greg_fet_comp` (FET Compressor)
- **MAIN**: Threshold (KnobLarge), Ratio (RotarySwitch 4:1/8:1/12:1/20:1), Attack (KnobMedium), Release (KnobMedium), Input Gain (KnobMedium), Output Gain (KnobMedium), All-Buttons (ToggleSwitch), Bypass
- **ADVANCED**: Knee (KnobSmall), Oversampling (EnumSwitch), Channel Setup, Polarity L/R, Sidechain HPF (KnobSmall), Auto-Makeup (ToggleSwitch)
- **Layout**: SX: Input/Output Gain verticali. Centro: Threshold grande, Ratio selettore, Attack/Release affiancati. DX: VUMeter grande (200×120) + GRBarMeter sotto. All-Buttons switch sopra Ratio. Pannello `#20232A` nero. Stile: grille laterali (texture sottile), manopole chickenhead, VU meter ambra (ricordo FET compressor).

#### `greg_opto_comp` (Optical Compressor)
- **MAIN**: Peak Reduction (KnobLarge), Gain (KnobLarge), Limit/Compress (ToggleSwitch), Bypass
- **ADVANCED**: Release Program-dependent (EnumSwitch), Tube Warmth (KnobSmall), Oversampling, Channel Setup, Polarity
- **Layout**: Centrale: Peak Reduction + Gain affiancati (KnobLarge). VUMeter orizzontale 200×120 sotto. Limit/Compress switch in basso. Pannello grigio chiaro `#1A1D23` (alluminio). Stile: manopole bakelite grandi, VU meter lancetta centrale (ricordo LA-2A).

#### `greg_vca_bus_comp` (VCA Bus Compressor)
- **MAIN**: Threshold (KnobLarge), Ratio (RotarySwitch), Attack (KnobMedium), Release (KnobMedium), Knee (RotarySwitch), Makeup Gain (KnobMedium), Link (ToggleSwitch), Bypass
- **ADVANCED**: Thrust (RotarySwitch), Sidechain HPF (KnobSmall), Oversampling, Channel Setup, Polarity, Auto-Makeup
- **Layout**: SX: Threshold + Ratio. Centro: Attack/Release/Knee. DX: Makeup + Link. Sotto: VU Meter stereo affiancati (2× 160×100) + GRBarMeter. Pannello nero opaco. Stile: manopole coassiali, selettori a scatti (ricordo API 2500 / SSL G-Bus).

#### `greg_vari_mu_comp` (Vari-Mu Compressor)
- **MAIN**: Input (KnobLarge), Threshold (KnobLarge), Time Constants (RotarySwitch 6 pos), Output (KnobMedium), Bypass
- **ADVANCED**: Program Mode (EnumSwitch), Oversampling, Channel Setup, Polarity, Sidechain HPF
- **Layout**: Centrale: Input/Threshold affiancati (KnobLarge). VUMeter lancetta grande 220×140 sopra. Time Constants selettore sotto. Pannello grigioverde `#1A1D23`. Stile: manopole bakelite, meter lancetta (ricordo Vari-Mu limiter).

#### `greg_multiband_comp` (Multiband Compressor)
- **MAIN**: 4 Bande (ognuna: Threshold KnobMedium, Ratio KnobSmall, Attack KnobSmall, Release KnobSmall, Gain KnobSmall, Enable LED, Solo LED). Global: Crossover Freq 1/2/3 (KnobMedium), Output (KnobMedium), Bypass
- **ADVANCED**: Phase Mode (EnumSwitch Linear/Min), Oversampling, Channel Setup, Lookahead, Knee per banda
- **Layout**: 4 colonne verticali (banda) + colonna Crossover. Ogni colonna 100px. Curve dinamiche in background. Pannello digitale `#0D0F14`. Stile: moderno, LED per banda.

#### `greg_brickwall_limiter` (Brickwall Limiter)
- **MAIN**: Threshold (KnobLarge), Ceiling (KnobLarge), Release (KnobMedium), Attack (KnobSmall), Oversampling (EnumSwitch), Bypass
- **ADVANCED**: Lookahead (KnobSmall), Channel Setup, Polarity, True-Peak Mode (ToggleSwitch), Dither (EnumSwitch)
- **Layout**: SX: Threshold/Ceiling verticali. Centro: Release/Attack. DX: PeakMeter + TruePeakMeter. Pannello nero. Stile: minimale, digitale pulito.

---

### 5.3 SATURAZIONE, CONSOLE & NASTRO

#### `greg_console_channel` (Console Channel)
- **MAIN**: Input Gain (KnobLarge), HP/LP (RotarySwitch), EQ Low/Mid/High (3× KnobLarge + Freq), Output (KnobMedium), Bypass
- **ADVANCED**: Transformer Drive (KnobSmall), Crosstalk (KnobSmall), Oversampling, Channel Setup, Polarity, Insert Point (EnumSwitch)
- **Layout**: Modulare verticale. Alto: Input Gain + HP/LP. Centro: 3 bande EQ. Basso: Output + VUMeter. Pannello blu notte `#1E2A3A`. Stile: manopole nere anello metallico (ricordo console channel).

#### `greg_console_mixer` (Console Mixer)
- **MAIN**: 8 Canali (ognuno: Gain KnobSmall, Pan KnobSmall, Mute LED, Solo LED). Master: Output (KnobLarge), Bypass
- **ADVANCED**: Crosstalk (KnobSmall), Headroom (KnobSmall), Oversampling, Channel Setup, Polarity
- **Layout**: 8 fader verticali affiancati + Master section dx. Pannello `#1A1D23`. Stile: modulare, LED per canale.

#### `greg_tube_saturator` (Tube Saturator)
- **MAIN**: Drive (KnobLarge), Bias (KnobMedium), Type (EnumSwitch Triode/Pentode), Output (KnobMedium), Bypass
- **ADVANCED**: Hysteresis (KnobSmall), Oversampling (EnumSwitch 2x/4x/8x), Channel Setup, Polarity
- **Layout**: Centrale: Drive grande, Bias/Type sotto. Output dx. Pannello `#20232A`. Stile: valvola stilizzata flat 2D (no 3D), accento ambra.

#### `greg_transformer_iron` (Transformer Iron)
- **MAIN**: Drive (KnobLarge), Low Freq Saturation (KnobMedium), Output (KnobMedium), Bypass
- **ADVANCED**: Hysteresis Curve (KnobSmall), Oversampling, Channel Setup, Polarity
- **Layout**: Centrale: Drive + Low Freq. Pannello `#1A1D23`. Stile: nucleo ferro stilizzato flat, accento ambra.

#### `greg_tape` (Tape Simulator)
- **MAIN**: Tape Speed (RotarySwitch 7.5/15/30 ips), Input (KnobLarge), Output (KnobLarge), Wow/Flutter (KnobMedium), Tape Type (EnumSwitch), Bypass
- **ADVANCED**: Bias (KnobSmall), Head Bump (KnobSmall), EQ Curve (EnumSwitch NAB/CCIR), Saturation/Iron (KnobSmall), Crosstalk (KnobSmall), Oversampling, Channel Setup
- **Layout**: SX: Speed selettore + Tape Type. Centro: Input/Output. DX: Wow/Flutter + VUMeter. Pannello grigio chiaro `#1A1D23` (reel-to-reel). Stile: pulsanti rettangolari illuminati, VU meter (ricordo tape recorder).

---

### 5.4 SPAZIO, MODULAZIONE & UTILITY

#### `greg_space` (Riverbero Ibrido)
- **MAIN**: Decay (KnobLarge), Pre-Delay (KnobMedium), Size (KnobMedium), Mix (KnobLarge), Damp (KnobSmall), Type (EnumSwitch Hall/Room/Plate)
- **ADVANCED**: Diffusion (KnobSmall), Modulation (KnobSmall), Oversampling, Channel Setup, Freeze (ToggleSwitch)
- **Layout**: Centrale: Decay/Size. Sotto: Pre-Delay/Damp. Mix dx. Pannello `#0D0F14`. Stile: digitale pulito, accento ciano.

#### `greg_chorus_ensemble` (Chorus Ensemble)
- **MAIN**: Rate (KnobLarge), Depth (KnobMedium), Mix (KnobLarge), Voices (RotarySwitch 1/2/3), Bypass
- **ADVANCED**: Delay (KnobSmall), Feedback (KnobSmall), Oversampling, Channel Setup, Polarity
- **Layout**: SX: Rate/Depth. Centro: Mix/Voices. Pannello `#1A1D23`. Stile: modulazione analogica, accento ambra.

#### `greg_stereo_imager` (Stereo Imager)
- **MAIN**: Width (KnobLarge, bipolare ore 12 = 100% stereo), Mono-Maker Freq (KnobMedium), Output (KnobMedium), Bypass
- **ADVANCED**: Correlation Meter (visual), Oversampling, Channel Setup, Phase Invert L/R
- **Layout**: Centrale: Width grande. Sotto: Mono-Maker. Goniometro dx. Pannello `#0D0F14`. Stile: M/S, accento viola.

#### `greg_meter_suite` (Meter Suite)
- **MAIN**: Mode (EnumSwitch Spectrum/Goniometer/LUFS), Scale (EnumSwitch), Hold (ToggleSwitch), Reset
- **ADVANCED**: Oversampling, Channel Setup, Reference Level (KnobSmall)
- **Layout**: Full-screen plot (spectrum o goniometro). TopBar. Pannello `#0D0F14`. Stile: analizzatore, accenti ambra/ciano.

---

## 6. REGOLE DI IMPLEMENTAZIONE

1. **Zero Marchi Registrati**: Nomi file, struct, enum, parametri, preset, etichette UI, commenti → solo nomenclature tecniche allusive `Greg_siglamodello` (es. `Greg_FetComp`, `Greg_OptoComp`, `Greg_PassiveEq`).
2. **Zero Font Proprietari**: Usare font di sistema sans-serif (es. `System-ui`, `-apple-system`, `BlinkMacSystemFont`, `Segoe UI`, `Roboto`, `Helvetica Neue`, `Arial`). Nessun font custom caricato.
3. **Palette Token Unica**: Definita una sola volta in `crates/greg_gui_core/src/gui_tokens.rs`, importata da tutti i plugin.
4. **Manopole Bipolari**: Tacca ore 12 = valore neutro (0 dB, Pan center, Width 100%).
5. **EQ a Colonne Verticali**: `greg_surgical_eq` e `greg_multiband_comp` → colonne verticali per banda.
6. **TopBar Universale**: Presente in tutti i plugin, altezza 48px.
7. **+ADV Drawer**: Pannello avanzato nascosto di default, toggle in alto dx.
8. **Real-Time Safety**: `gui_editor().telemetry` atomiche, `cx.schedule_repaint()`.
9. **Build & Verify**: `cargo test -p greg_gui_core`, `cargo clippy -p greg_gui_core -- -D warnings`, `clap-signal-host` 100% PASS.

---

*Generato da Lead UI/UX Product Designer — Greg Audio (c) 2026 Alberto Gregorio Ferraris.*
## Formato Rack Channel Strip (Output a Knob) vs Strisce Verticali Camaleontiche nel Mixer
- **Channel Strip & Singoli Moduli (`greg-73-strip`, `greg_nl_ch` standalone, `greg-*-strip`):** sempre formato **Rack Orizzontale** con design dedicato per modello e **`Output` a `Knob` rotativo** (mai slider verticale).
- **Mixer Multi-Canale (`greg_nl_mixer` & Mixer DAW):** strisce verticali (`ChannelColumn`) con **`ConsoleChannelFader` 100 mm**; cambiando la tipologia di banco su un canale, **quella singola striscia adatta istantaneamente tema, colori e stile manopole** al modello analogico selezionato.


---

## Specifiche Pannelli Hardware Dedicati per Famiglia (`GUI-HARDWARE-PANEL-LAYOUT-12`)
1. **`Greg 610 Tube Pre` (`greg_pre_610` — Unità Desktop da Banco):**
   - Telaio da appoggio sul banco (`~620 x 260 px`) con fianchetti laterali sagomati, piedini d'appoggio e griglia superiore di aerazione con finestra valvolare illuminata (`TubeGlowWindow` per `12AX7` + `6072A`).
   - Sinistra: selettore impedenza (`Mic 500 Ω | Mic 2 kΩ | Hi-Z`), manopola grande `Gain` e levette metalliche (`Phase`, `HPF Off/40/80 Hz`).
   - Centro: `AnalogVuMeter` illuminato + finestra valvole.
   - Destra: selettori frequenza (`Low 70/100/200 Hz`, `High 4.5/7/10 kHz`), manopole `Low Shelf` / `High Shelf` e manopola grande `Output Level`.
2. **Equalizzatori & Preamp Serie 500 / 1073:**
   - **`Greg EQP-1A` (`greg-plugtec`):** layout a due blocchi affiancati (sinistra `Low Boost/Atten` con manopole grandi + selettore step; destra `High Boost/Atten + Bandwidth` + `Output`).
   - **`Greg 1073 Strip` (`greg-73-strip`):** formato **Rack 2U Orizzontale** diviso in 4 sezioni (`Preamp` | `3-Band EQ + HPF` | `Compressor` | `Output Volume + VU/GR Meter`).
   - **`Greg 1073 Pre` / `1073 EQ` / `1073 Comp` / `Pre 512`:** moduli verticali Serie 500 / 1073 con aspect ratio stretto e manopole rotonde/concentriche.
3. **Console, Tape & Digital-Vibe:**
   - **`Greg Console Ch` & `Greg Console 32`:** strisce verticali da banco con fader 100 mm (`ConsoleChannelFader`), Pan, Mute/Solo e selettore 8 banchi in alto.
   - **`Greg Analog Tape` (`greg_tape`):** contatore nastro/bobine, selettore velocità `7.5 / 15 / 30 IPS`, formula nastro e doppi VU meter.
   - **`Greg Surgical EQ` & `Greg 3D Space` (`Digital-Vibe`):** tema chiaro *Washi / Sumi-e* con curva spettrale/EQ interattiva, mappa stanza 3D e simbolo **Yin-Yang (`☯`)** in basso a destra.
