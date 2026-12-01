# OUTPUT SUMMING INTEGRATION — Piano di Integrazione ConsoleOutputColor

**Obiettivo**: Integrare lo stadio di colorazione analogica `ConsoleOutputColor` nel master bus di output summing (`ConsoleMixer` → `VirtualEarthSummer`) e nel crosstalk matrix (`AdjacentCrosstalkMatrix`), mantenendo `f64`, zero-alloc, NaN-safe, silence-in→silence-out.

---

## 1. Stato Attuale (Analisi)

### `ConsoleMixer` (`console_mixer.rs`)
- `process(&[f64], &mut [f64]) -> usize` — **input/output mono per canale**
- `master_gain_db: f64`, `master_mute: bool`
- `MAX_CHANNELS: usize = 128`
- **Manca**: bus stereo master, integrazione `ConsoleOutputColor`

### `AdjacentCrosstalkMatrix` (`analog_summing.rs`)
- `db_to_atten(db)` clamp [-90,-20]; coupling -65 dB default
- `process()` — lavora su array di `&mut [f64]` (multi-canale)
- **Manca**: stadio colorazione post-summing

### `VirtualEarthSummer` (`analog_summing.rs`)
- `bus_drive`, `psu_sag`
- `process_sum(&mut self, stereo_pairs, out_left, out_right, num_samples)` — **già somma stereo pairs a L/R**
- **Manca**: `ConsoleOutputColor` post-somma

### `ConsoleOutputColor` (`console_output_color.rs`)
- `process_stereo(&mut [f64], n)` — **in-place stereo interleaved**
- `ColorMode`: Linear / Transformer / Tube / Tape
- `ConsoleOutputColorParams`: mode, drive_db, hysteresis, bass_weight, output_floor_db
- `MAX_CONSOLE_OUTPUT_CHANNELS: 64`
- `process_console_bus_stereo()` — helper per multi-canale

---

## 2. Modifiche Richieste

### 2.1 Aggiungere `pub mod console_output_color;` in `core_dsp_modules.rs`

```rust
// AGGIUNGERE alla fine della lista mod in core_dsp_modules.rs
pub mod console_output_color;
```

### 2.2 Estendere `ConsoleMixer` con bus stereo master e colorazione

**File**: `core-dsp/src/core_dsp_modules/console_mixer.rs`

#### Aggiungere import
```rust
use crate::core_dsp_modules::console_output_color::{
    ConsoleOutputColor, ConsoleOutputColorParams, ColorMode, MAX_CONSOLE_OUTPUT_CHANNELS,
};
```

#### Nuovi campi in `ConsoleMixer`
```rust
pub struct ConsoleMixer {
    sample_rate: f64,
    num_channels: usize,
    channels: Vec<ChannelState>,
    master_gain_db: f64,
    master_mute: bool,
    // NUOVI: bus stereo master
    master_output_l: Vec<f64>,
    master_output_r: Vec<f64>,
    // NUOVO: stadio colorazione master
    output_color: ConsoleOutputColor,
    output_color_params: ConsoleOutputColorParams,
    // NUOVO: opzioni master bus
    master_pan_law: PanLaw,
    master_solo: bool,
}
```

#### Nuovi metodi pubblici
```rust
impl ConsoleMixer {
    // ... existing methods ...

    /// Imposta i parametri di colorazione master bus
    pub fn set_master_color_params(&mut self, params: ConsoleOutputColorParams) {
        self.output_color_params = params;
        self.output_color.set_params(params);
    }

    /// Restituisce i parametri di colorazione correnti
    pub fn master_color_params(&self) -> ConsoleOutputColorParams {
        self.output_color_params
    }

    /// Imposta la modalità di colorazione (Linear/Transformer/Tube/Tape)
    pub fn set_master_color_mode(&mut self, mode: ColorMode) {
        self.output_color_params.mode = mode;
        self.output_color.set_params(self.output_color_params);
    }

    /// Imposta drive in dB per colorazione master
    pub fn set_master_color_drive_db(&mut self, drive_db: f64) {
        self.output_color_params.drive_db = drive_db.clamp(-24.0, 24.0);
        self.output_color.set_params(self.output_color_params);
    }

    /// Processa e restituisce il bus stereo master (L/R interleaved)
    /// Restituisce il numero di campioni processati per canale
    pub fn process_stereo(
        &mut self,
        inputs: &[f64],      // [ch0_samp0, ch1_samp0, ...] interleaved per sample
        outputs: &mut [f64], // [L0, R0, L1, R1, ...] stereo interleaved output
        n_samples: usize,
    ) -> usize {
        // 1. Processa canali mono (logica esistente)
        // 2. Somma a bus stereo L/R
        // 3. Applica master gain
        // 4. Applica ConsoleOutputColor
        // 5. Scrive output stereo interleaved
    }
}
```

#### Modificare `process()` esistente per supportare anche stereo
```rust
// Mantenere process() mono per backward compatibility
// Aggiungere process_stereo() come sopra
```

### 2.3 Integrare `ConsoleOutputColor` in `VirtualEarthSummer`

**File**: `core-dsp/src/core_dsp_modules/analog_summing.rs`

#### Aggiungere import
```rust
use crate::core_dsp_modules::console_output_color::{
    ConsoleOutputColor, ConsoleOutputColorParams, ColorMode,
};
```

#### Estendere `VirtualEarthSummer`
```rust
pub struct VirtualEarthSummer {
    bus_drive: f64,
    psu_sag: f64,
    // NUOVO: stadio colorazione post-summing
    output_color: ConsoleOutputColor,
    output_color_params: ConsoleOutputColorParams,
}
```

#### Nuovi metodi
```rust
impl VirtualEarthSummer {
    pub fn set_output_color_params(&mut self, params: ConsoleOutputColorParams) {
        self.output_color_params = params;
        self.output_color.set_params(params);
    }

    pub fn output_color_params(&self) -> ConsoleOutputColorParams {
        self.output_color_params
    }

    pub fn set_output_color_mode(&mut self, mode: ColorMode) {
        self.output_color_params.mode = mode;
        self.output_color.set_params(self.output_color_params);
    }

    pub fn set_output_color_drive_db(&mut self, drive_db: f64) {
        self.output_color_params.drive_db = drive_db.clamp(-24.0, 24.0);
        self.output_color.set_params(self.output_color_params);
    }

    /// Processa la somma e applica colorazione (IN-PLACE su out_left/out_right)
    pub fn process_sum(
        &mut self,
        stereo_pairs: &mut [&mut [f64]], // array di buffer stereo [L0,R0,L1,R1...] per canale
        out_left: &mut [f64],
        out_right: &mut [f64],
        num_samples: usize,
    ) {
        // 1. Somma esistente (logica corrente)
        // 2. Crea buffer interleaved [L0, R0, L1, R1, ...]
        // 3. Applica ConsoleOutputColor::process_stereo()
        // 4. De-interleaved torna in out_left/out_right
    }
}
```

### 2.4 Integrare `ConsoleOutputColor` in `AdjacentCrosstalkMatrix`

**File**: `core-dsp/src/core_dsp_modules/analog_summing.rs`

#### Estendere `AdjacentCrosstalkMatrix`
```rust
pub struct AdjacentCrosstalkMatrix {
    coupling_db: f64,
    coupling_alpha: f64,
    // NUOVO: stadio colorazione per canale post-crosstalk
    output_colors: Vec<ConsoleOutputColor>,
    output_color_params: ConsoleOutputColorParams,
}
```

#### Nuovi metodi
```rust
impl AdjacentCrosstalkMatrix {
    pub fn set_output_color_params(&mut self, params: ConsoleOutputColorParams) {
        self.output_color_params = params;
        // Ricrea istanze per tutti i canali
        self.output_colors = (0..self.output_colors.len().max(1))
            .map(|_| {
                let mut c = ConsoleOutputColor::default();
                c.set_params(params);
                c
            })
            .collect();
    }

    /// Processa con crosstalk + colorazione per canale
    /// channels: array di &mut [f64] (un buffer per canale, interleaved L/R)
    /// num_samples: campioni per canale
    pub fn process_with_color(
        &mut self,
        channels: &mut [&mut [f64]],
        num_samples: usize,
    ) {
        // 1. Applica crosstalk matrix (logica esistente)
        // 2. Per ogni canale, applica ConsoleOutputColor::process_stereo()
        //    sul buffer interleaved di quel canale
    }
}
```

---

## 3. Mapping Parametri MAIN/ADVANCED (GUI)

### ConsoleMixer Master Bus
| Parametro | Tipo | MAIN/ADV | Default | Range | Note |
|-----------|------|----------|---------|-------|------|
| `master_gain_db` | Knob Medium | MAIN | 0.0 dB | -48..+12 | Gain stereo master |
| `master_mute` | Toggle | MAIN | false | - | Mute master bus |
| `master_solo` | Toggle | MAIN | false | - | Solo master bus |
| `color_mode` | EnumSwitch | ADV | Linear | Linear/Transformer/Tube/Tape | Modalità colorazione |
| `color_drive_db` | Knob Medium | ADV | 0.0 dB | -24..+24 | Drive colorazione |
| `color_hysteresis` | Knob Small | ADV | 0.0 | 0.0..0.985 | Isteresi trasformatore |
| `color_bass_weight` | Knob Small | ADV | 0.0 | 0.0..1.0 | Peso bassi "warm" |
| `color_output_floor_db` | Knob Small | ADV | -60 dB | -96..-20 | Floor rumore |

### VirtualEarthSummer
| Parametro | Tipo | MAIN/ADV | Default | Range | Note |
|-----------|------|----------|---------|-------|------|
| `bus_drive` | Knob Medium | MAIN | 0.0 dB | -12..+12 | Drive bus summing |
| `psu_sag` | Knob Small | ADV | 0.0 | 0.0..1.0 | Sag alimentatore |
| `color_mode` | EnumSwitch | ADV | Linear | Linear/Transformer/Tube/Tape | Colorazione post-sum |
| `color_drive_db` | Knob Medium | ADV | 0.0 dB | -24..+24 | Drive colorazione |
| `color_hysteresis` | Knob Small | ADV | 0.0 | 0.0..0.985 | Isteresi |
| `color_bass_weight` | Knob Small | ADV | 0.0 | 0.0..1.0 | Peso bassi |

### AdjacentCrosstalkMatrix
| Parametro | Tipo | MAIN/ADV | Default | Range | Note |
|-----------|------|----------|---------|-------|------|
| `crosstalk_db` | Knob Medium | MAIN | -65 dB | -90..-20 | Crosstalk adiacente |
| `color_mode` | EnumSwitch | ADV | Linear | Linear/Transformer/Tube/Tape | Colorazione per canale |
| `color_drive_db` | Knob Medium | ADV | 0.0 dB | -24..+24 | Drive per canale |
| `color_hysteresis` | Knob Small | ADV | 0.0 | 0.0..0.985 | Isteresi per canale |

---

## 4. Ordine di Elaborazione (Signal Flow)

```
┌─────────────────────────────────────────────────────────────────┐
│                    CONSOLE MIXER MASTER BUS                     │
├─────────────────────────────────────────────────────────────────┤
│  Channel 1 ──┐                                                  │
│  Channel 2 ──┤                                                  │
│    ...       ├──► Mono Process → Pan → Sum L/R ──► Master Gain  │
│  Channel N ──┘                                                  │
│                                    │                            │
│                                    ▼                            │
│                         ┌─────────────────────┐                │
│                         │  ConsoleOutputColor │  ◄── MASTER    │
│                         │  (Transformer/Tube/ │     COLOR      │
│                         │   Tape/Linear)      │     PARAMS     │
│                         └──────────┬──────────┘                │
│                                    │                            │
│                                    ▼                            │
│                         ┌─────────────────────┐                │
│                         │  Stereo Output      │                │
│                         │  [L0,R0,L1,R1...]   │                │
│                         └─────────────────────┘                │
└─────────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────────┐
│                    VIRTUAL EARTH SUMMER                         │
├─────────────────────────────────────────────────────────────────┤
│  Stereo Pair 1 ──┐                                              │
│  Stereo Pair 2 ──┤                                              │
│     ...          ├──► Virtual Earth Sum → out_L, out_R          │
│  Stereo Pair N ──┘                                              │
│                          │                                      │
│                          ▼                                      │
│                 ┌─────────────────────┐                         │
│                 │  ConsoleOutputColor │  ◄── BUS COLOR PARAMS  │
│                 └──────────┬──────────┘                         │
│                            │                                     │
│                            ▼                                     │
│                 ┌─────────────────────┐                         │
│                 │  Final L/R Output   │                         │
│                 └─────────────────────┘                         │
└─────────────────────────────────────────────────────────────────┘

┌─────────────────────────────────────────────────────────────────┐
│                    ADJACENT CROSSTALK MATRIX                    │
├─────────────────────────────────────────────────────────────────┤
│  Ch 1 ───► Crosstalk ──► ConsoleOutputColor ──► Out 1          │
│  Ch 2 ───► Crosstalk ──► ConsoleOutputColor ──► Out 2          │
│    ...                                                         │
│  Ch N ───► Crosstalk ──► ConsoleOutputColor ──► Out N          │
└─────────────────────────────────────────────────────────────────┘
```

---

## 5. Task per Cline (Ordinati per Priorità)

### Task 1: Registrazione modulo `console_output_color` [NERO]
```bash
# In core_dsp_modules.rs, aggiungere:
pub mod console_output_color;
```
**Verifica**: `cargo check -p core-dsp` PASS

### Task 2: ConsoleMixer — Bus Stereo Master + Colorazione [ROSSO]
- Aggiungere campi `master_output_l`, `master_output_r`, `output_color`, `output_color_params`
- Implementare `process_stereo()` 
- Implementare setter/getter parametri colorazione
- Test: silence-in→silence-out, NaN-safe, f64

### Task 3: VirtualEarthSummer — Colorazione Post-Sum [ROSSO]
- Aggiungere `output_color`, `output_color_params`
- Modificare `process_sum()` per chiamare `ConsoleOutputColor::process_stereo()`
- Implementare setter/getter
- Test: `cargo test -p core-dsp virtual_earth`

### Task 4: AdjacentCrosstalkMatrix — Colorazione Per Canale [ROSSO]
- Aggiungere `output_colors: Vec<ConsoleOutputColor>`, `output_color_params`
- Implementare `process_with_color()` che fa crosstalk + colorazione
- Implementare setter/getter
- Test: `cargo test -p core-dsp crosstalk`

### Task 5: Test Integrazione Completa [BIANCO]
```bash
cargo test -p core-dsp --all-targets
cargo clippy -p core-dsp --all-targets -- -D warnings
cargo run -p clap-signal-host -- --validate  # 18/18 PASS
```

### Task 6: Aggiornare GUI_SPEC.md e Mapping MAIN/ADV [BIANCO]
- Aggiungere tabelle parametri master bus nelle sezioni appropriate
- Verificare nomenclature zero-marchi

---

## 6. Vincoli Assoluti (Quality Gate)

1. **Zero allocazioni heap in `process()`** — usare `Vec` pre-allocati nei campi struct
2. **f64 interno** — conversione `f32` solo ai bordi host
3. **Silenzio assoluto**: `0.0 in → 0.0 out` (test obbligatorio)
4. **NaN/Inf → 0.0** sanitizzazione prima output
5. **No marchi registrati** — solo nomenclatura tecnica `Greg*`
6. **Tacca ore 12** su tutti i knob bipolar (default al centro)
7. **Crossfade click-free** su bypass/mute/solo
8. **Latency dichiarata** — campioni aggiunti da colorazione = 0 (in-place)

---

## 7. Note Implementative

### ConsoleMixer `process_stereo()` — Pseudocodice
```rust
pub fn process_stereo(
    &mut self,
    inputs: &[f64],      // [ch0_s0, ch1_s0, ch2_s0, ...] per sample
    outputs: &mut [f64], // [L0, R0, L1, R1, ...] stereo interleaved
    n_samples: usize,
) -> usize {
    // 1. Resize buffer master se necessario
    if self.master_output_l.len() < n_samples {
        self.master_output_l.resize(n_samples, 0.0);
        self.master_output_r.resize(n_samples, 0.0);
    }
    // 2. Clear master buffers
    self.master_output_l.fill(0.0);
    self.master_output_r.fill(0.0);
    // 3. Per ogni sample
    for s in 0..n_samples {
        // Somma tutti i canali con pan law
        let mut sum_l = 0.0;
        let mut sum_r = 0.0;
        for ch in 0..self.num_channels {
            let input_idx = ch * n_samples + s; // input layout per canale
            let x = inputs[input_idx];
            // Applica pan law del canale
            let (l, r) = self.channels[ch].pan_law.apply(x);
            sum_l += l * self.channels[ch].gain_linear;
            sum_r += r * self.channels[ch].gain_linear;
        }
        self.master_output_l[s] = sum_l;
        self.master_output_r[s] = sum_r;
    }
    // 4. Master gain
    if self.master_gain_db != 0.0 && !self.master_mute {
        let gain = 10.0_f64.powf(self.master_gain_db / 20.0);
        for s in 0..n_samples {
            self.master_output_l[s] *= gain;
            self.master_output_r[s] *= gain;
        }
    }
    // 5. Mute master
    if self.master_mute || self.master_solo {
        self.master_output_l.fill(0.0);
        self.master_output_r.fill(0.0);
    }
    // 6. ConsoleOutputColor (in-place su buffer interleaved)
    // Crea buffer interleaved temporaneo
    let mut interleaved = vec![0.0; n_samples * 2];
    for s in 0..n_samples {
        interleaved[s * 2] = self.master_output_l[s];
        interleaved[s * 2 + 1] = self.master_output_r[s];
    }
    self.output_color.process_stereo(&mut interleaved, n_samples).ok();
    // 7. De-interleave in output
    for s in 0..n_samples {
        outputs[s * 2] = interleaved[s * 2];
        outputs[s * 2 + 1] = interleaved[s * 2 + 1];
    }
    n_samples
}
```

### VirtualEarthSummer `process_sum()` — Integrazione
```rust
pub fn process_sum(
    &mut self,
    stereo_pairs: &mut [&mut [f64]], // ogni buffer: [L0,R0,L1,R1...] per quel canale
    out_left: &mut [f64],
    out_right: &mut [f64],
    num_samples: usize,
) {
    // 1. Logica somma esistente (Virtual Earth)
    // ... somma tutti i stereo_pairs in out_left/out_right ...
    
    // 2. Applica bus_drive se presente
    if self.bus_drive != 0.0 {
        let drive = 10.0_f64.powf(self.bus_drive / 20.0);
        for s in 0..num_samples {
            out_left[s] *= drive;
            out_right[s] *= drive;
        }
    }
    
    // 3. PSU Sag
    if self.psu_sag > 0.0 {
        // ... logica PSU sag esistente ...
    }
    
    // 4. ConsoleOutputColor post-summing
    let mut interleaved = vec![0.0; num_samples * 2];
    for s in 0..num_samples {
        interleaved[s * 2] = out_left[s];
        interleaved[s * 2 + 1] = out_right[s];
    }
    self.output_color.process_stereo(&mut interleaved, num_samples).ok();
    
    // 5. De-interleave
    for s in 0..num_samples {
        out_left[s] = interleaved[s * 2];
        out_right[s] = interleaved[s * 2 + 1];
    }
}
```

---

## 8. Verifica Finale (Checklist)

- [ ] `pub mod console_output_color;` in `core_dsp_modules.rs`
- [ ] `ConsoleMixer` ha bus stereo master + `process_stereo()`
- [ ] `ConsoleMixer` espone parametri colorazione (setter/getter)
- [ ] `VirtualEarthSummer` ha `output_color` + `process_sum()` integrato
- [ ] `AdjacentCrosstalkMatrix` ha `output_colors` + `process_with_color()`
- [ ] `cargo test -p core-dsp` TUTTI PASS
- [ ] `cargo clippy -p core-dsp --all-targets -- -D warnings` → 0 warning
- [ ] `clap-signal-host` 100% PASS su plugin modificati
- [ ] Silence test: `0.0 in → 0.0 out` verificato
- [ ] NaN test: `NaN in → 0.0 out` verificato
- [ ] GUI_SPEC.md aggiornato con parametri MAIN/ADV master bus
- [ ] Zero marchi registrati in codice/parametri/preset