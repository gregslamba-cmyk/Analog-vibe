//! Engine mono del noise gate `greg-gate`: stato DSP completo e uscita MIDI.
//!
//! Incapsula lo stato mono (Threshold, Range/Floor, Attack, Hold, Release,
//! Hysteresi, Sidechain HPF/LPF, Lookahead) e l'uscita MIDI configurabile.
//! Elaborazione interna in `f64`, zero allocazioni nel thread audio
//! (`process()`), silenzio esatto `0.0 -> 0.0`, e `initialize()` che fallisce
//! se `configure()` restituisce `Err`.

#![forbid(unsafe_code)]

use core_dsp::core_dsp_modules::realtime_controls::EnvelopeFollower;
use crate::midi::{GateMidiEvent, MidiTriggerMode, MidiVelocityMode};

const PI: f64 = std::f64::consts::PI;
/// Capacità fissa del coda eventi MIDI (zero allocazioni in `process()`).
const MAX_MIDI_EVENTS: usize = 128;
/// Limite massimo della lookahead in samples (circa 21 ms a 192 kHz).
const MAX_LOOKAHEAD_SAMPLES: usize = 4096;

/// Parametri del motore mono del noise gate.
#[derive(Clone, Copy, Debug)]
pub struct GateEngineParams {
    /// Soglia in dBFS (intervallo tipico `-40..=0`).
    pub threshold_db: f64,
    /// Valore di attenuazione (0.0..=1.0) quando il gate è chiuso.
    pub floor: f64,
    /// Tempo di attacco in millisecondi.
    pub attack_ms: f64,
    /// Tempo di hold in millisecondi (mantenimento del gate aperto).
    pub hold_ms: f64,
    /// Tempo di rilascio in millisecondi.
    pub release_ms: f64,
    /// Apertura/ristruttura isteresi in decibel (relativa alla soglia di apertura).
    pub hysteresis_db: f64,
    /// Frequenza di cutoff del filtro HPF della sidechain (0 = disattivo).
    pub sidechain_hpf_hz: f64,
    /// Frequenza di cutoff del filtro LPF della sidechain (0 = disattivo).
    pub sidechain_lpf_hz: f64,
    /// Lunghezza della lookahead in millisecondi (0 = nessuna delay).
    pub lookahead_ms: f64,
    /// Modalità di trigger MIDI.
    pub midi_mode: MidiTriggerMode,
    /// Lunghezza dell'impulso in millisecondi (`1..=200`).
    pub pulse_length_ms: f64,
    /// Nota MIDI (`0..=127`).
    pub midi_note: u8,
    /// Canale MIDI (`1..=16`).
    pub midi_channel: u8,
    /// Modalità di velocità.
    pub midi_velocity_mode: MidiVelocityMode,
    /// Velocità fissa per `MidiVelocityMode::Fixed` (`1..=127`).
    pub midi_velocity_fixed: u8,
}

impl Default for GateEngineParams {
    fn default() -> Self {
        Self {
            threshold_db: -20.0,
            floor: 0.0,
            attack_ms: 5.0,
            hold_ms: 0.0,
            release_ms: 100.0,
            hysteresis_db: 3.0,
            sidechain_hpf_hz: 0.0,
            sidechain_lpf_hz: 0.0,
            lookahead_ms: 0.0,
            midi_mode: MidiTriggerMode::Off,
            pulse_length_ms: 10.0,
            midi_note: 36,
            midi_channel: 1,
            midi_velocity_mode: MidiVelocityMode::Fixed,
            midi_velocity_fixed: 100,
        }
    }
}

/// Engine mono completo del noise gate.
///
/// Incapsula lo stato mono di una singola istanza: soglia, range/floor,
/// attacco, hold, release, isteresi, sidechain HPF/LPF, lookahead e la
/// configurazione dell'uscita MIDI (5 modalità, `Pulse Length`,
/// `MIDI Note`, `MIDI Channel`, `Velocity Mode`).
pub struct GateEngine {
    sample_rate: f64,
    params: GateEngineParams,
    envelope: EnvelopeFollower<f64>,
    is_open: bool,
    hold_remaining: u32,
    current_gain: f64,
    open_threshold_linear: f64,
    close_threshold_linear: f64,
    attack_coefficient: f64,
    release_coefficient: f64,
    hold_samples: u32,
    pulse_samples: u32,
    sidechain_hpf: Option<OnePoleFilter>,
    sidechain_lpf: Option<OnePoleFilter>,
    delay_buf: Vec<f64>,
    delay_pos: usize,
    midi_events: [GateMidiEvent; MAX_MIDI_EVENTS],
    midi_len: usize,
    pulse_deadline: Option<(u32, u8)>,
    peak_env: f64,
}


/// Filtro one-pole per la sidechain HPF/LPF.
struct OnePoleFilter {
    coefficient: f64,
    state: f64,
}

impl OnePoleFilter {
    fn new() -> Self {
        Self { coefficient: 0.0, state: 0.0 }
    }

    /// Imposta la frequenza di taglio (Hz) e resetta lo stato.
    fn set_cutoff(&mut self, hz: f64, sample_rate: f64) {
        let w0 = (2.0 * PI * hz / sample_rate.max(1.0)).min(1.0);
        self.coefficient = 1.0 - (-w0).exp();
        self.state = 0.0;
    }

    /// Elabora un campione e restituisce il valore filtrato.
    fn process(&mut self, sample: f64) -> f64 {
        let y = self.coefficient * self.state + (1.0 - self.coefficient) * (sample - self.state);
        self.state = sample;
        y
    }
}

impl GateEngine {
    /// Crea un nuovo engine mono per il sample rate fornito.
    pub fn new(sample_rate: f64) -> Self {
        let mut engine = Self {
            sample_rate,
            params: GateEngineParams::default(),
            envelope: EnvelopeFollower::default(),
            is_open: false,
            hold_remaining: 0,
            current_gain: 1.0,
            open_threshold_linear: 1.0,
            close_threshold_linear: 1.0,
            attack_coefficient: 0.0,
            release_coefficient: 0.0,
            hold_samples: 0,
            pulse_samples: 1,
            sidechain_hpf: None,
            sidechain_lpf: None,
            delay_buf: Vec::new(),
            delay_pos: 0,
            midi_events: [GateMidiEvent::NoteOn { sample_offset: 0, note: 0, velocity: 0.0 }; MAX_MIDI_EVENTS],
            midi_len: 0,
            pulse_deadline: None,
            peak_env: 0.0,
        };
        let _ = engine.configure(GateEngineParams::default());
        let _ = engine.initialize(sample_rate);
        engine
    }
    /// Configura i parametri del motore. Restituisce `Err` se i parametri
    /// non sono validi o il sample rate corrente non è valido.
    pub fn configure(&mut self, params: GateEngineParams) -> Result<(), String> {
        if !params.threshold_db.is_finite() || params.threshold_db > 0.0 {
            return Err("threshold_db deve essere finito e <= 0".into());
        }
        if !params.floor.is_finite() || !(0.0..=1.0).contains(&params.floor) {
            return Err("floor deve essere finito in [0,1]".into());
        }
        if !params.attack_ms.is_finite() || params.attack_ms < 0.0 {
            return Err("attack_ms deve essere finito e >= 0".into());
        }
        if !params.hold_ms.is_finite() || params.hold_ms < 0.0 {
            return Err("hold_ms deve essere finito e >= 0".into());
        }
        if !params.release_ms.is_finite() || params.release_ms < 0.0 {
            return Err("release_ms deve essere finito e >= 0".into());
        }
        if !params.hysteresis_db.is_finite() || params.hysteresis_db < 0.0 {
            return Err("hysteresis_db deve essere finito e >= 0".into());
        }
        if !params.sidechain_hpf_hz.is_finite() || params.sidechain_hpf_hz < 0.0 {
            return Err("sidechain_hpf_hz deve essere finito e >= 0".into());
        }
        if !params.sidechain_lpf_hz.is_finite() || params.sidechain_lpf_hz < 0.0 {
            return Err("sidechain_lpf_hz deve essere finito e >= 0".into());
        }
        if !params.lookahead_ms.is_finite() || params.lookahead_ms < 0.0 {
            return Err("lookahead_ms deve essere finito e >= 0".into());
        }
        if params.midi_note > 127 {
            return Err("midi_note deve essere 0..=127".into());
        }
        if !(1..=16).contains(&params.midi_channel) {
            return Err("midi_channel deve essere 1..=16".into());
        }
        if !params.pulse_length_ms.is_finite() || !(1.0..=200.0).contains(&params.pulse_length_ms) {
            return Err("pulse_length_ms deve essere finito in [1,200]".into());
        }
        if self.sample_rate <= 0.0 || !self.sample_rate.is_finite() {
            return Err("sample rate non valido".into());
        }
        self.params = params;
        self.apply_config();
        Ok(())
    }

    /// Inizializza il motore al sample rate fornito. Fallisce se il sample
    /// rate non è valido o la configurazione corrente non è valida.
    pub fn initialize(&mut self, sample_rate: f64) -> bool {
        if !sample_rate.is_finite() || sample_rate <= 0.0 {
            return false;
        }
        self.sample_rate = sample_rate;
        if self.configure(self.params).is_err() {
            return false;
        }
        true
    }

    /// Applica la configurazione corrente ai coefficienti e ai filtri.
    fn apply_config(&mut self) {
        let open = 10.0_f64.powf(self.params.threshold_db / 20.0);
        let close = open * 10.0_f64.powf(-self.params.hysteresis_db / 20.0);
        self.open_threshold_linear = open;
        self.close_threshold_linear = close;
        self.hold_samples = ((self.params.hold_ms / 1000.0) * self.sample_rate).round().max(0.0) as u32;
        self.pulse_samples = (((self.params.pulse_length_ms / 1000.0) * self.sample_rate).round().max(1.0)) as u32;
        let lookahead_samples = ((self.params.lookahead_ms / 1000.0) * self.sample_rate).round().max(0.0) as usize;
        if lookahead_samples == 0 {
            self.delay_buf.clear();
            self.delay_pos = 0;
        } else {
            let len = lookahead_samples.min(MAX_LOOKAHEAD_SAMPLES);
            self.delay_buf = vec![0.0; len];
            self.delay_pos = 0;
        }
        self.sidechain_hpf = if self.params.sidechain_hpf_hz > 0.0 {
            let mut filter = OnePoleFilter::new();
            filter.set_cutoff(self.params.sidechain_hpf_hz, self.sample_rate);
            Some(filter)
        } else {
            None
        };
        self.sidechain_lpf = if self.params.sidechain_lpf_hz > 0.0 {
            let mut filter = OnePoleFilter::new();
            filter.set_cutoff(self.params.sidechain_lpf_hz, self.sample_rate);
            Some(filter)
        } else {
            None
        };
        // Coefficienti di smussamento del guadagno (attacco/rilascio esponenziale)
        let atk_tau = (self.params.attack_ms / 1000.0).max(1e-6);
        let rel_tau = (self.params.release_ms / 1000.0).max(1e-6);
        self.attack_coefficient = (-1.0 / ((atk_tau * self.sample_rate).max(1.0e-6))).exp();
        self.release_coefficient = (-1.0 / ((rel_tau * self.sample_rate).max(1.0e-6))).exp();
        // Reset envelope follower
        self.envelope = EnvelopeFollower::default();
        self.envelope.initialize(
            self.sample_rate,
            atk_tau,
            rel_tau,
        );
    }
    /// Processa un campione mono con offset di campionamento relativo al blocco.
    /// Restituisce il campione elaborato e accoda eventuali eventi MIDI
    /// nel buffer interno a capacità fissa.
    #[allow(clippy::collapsible_if)]
    pub fn process_sample(&mut self, input: f64, sample_offset: u32) -> f64 {
        let x = if input.is_finite() { input } else { 0.0 };

        // Delay line per la lookahead
        let mut delayed = x;
        if !self.delay_buf.is_empty() {
            let len = self.delay_buf.len();
            let old = self.delay_buf[self.delay_pos];
            self.delay_buf[self.delay_pos] = x;
            delayed = old;
            self.delay_pos = (self.delay_pos + 1) % len;
        }

        // Sidechain filtering per il detector
        let mut det = x;
        if let Some(filter) = self.sidechain_hpf.as_mut() {
            det = filter.process(det);
        }
        if let Some(filter) = self.sidechain_lpf.as_mut() {
            det = filter.process(det);
        }

        // Envelope follower
        let env = self.envelope.next(det);
        if env > self.peak_env {
            self.peak_env = env;
        }

        // State machine del gate
        let open_thr = self.open_threshold_linear;
        let close_thr = self.close_threshold_linear;
        let mut target_open = self.is_open;

        if target_open {
            if env < close_thr {
                if self.hold_remaining == 0 {
                    target_open = false;
                }
            } else {
                self.hold_remaining = self.hold_samples;
            }
        } else if env > open_thr {
            target_open = true;
            self.hold_remaining = self.hold_samples;
        }

        let opened_now = target_open && !self.is_open;
        let closed_now = !target_open && self.is_open;

        // Gain smoothing
        let target_gain = if target_open { 1.0 } else { self.params.floor };
        if target_gain > self.current_gain {
            self.current_gain +=
                (target_gain - self.current_gain) * self.attack_coefficient.max(1e-6);
        } else if target_gain < self.current_gain {
            self.current_gain +=
                (target_gain - self.current_gain) * self.release_coefficient.max(1e-6);
        }
        self.current_gain = self.current_gain.clamp(0.0, 1.0);

        // MIDi transitions
        if opened_now {
            self.is_open = true;
            self.push_midi_on_open(sample_offset);
        }
        if closed_now {
            self.is_open = false;
            self.push_midi_on_close(sample_offset);
        }
        // Check pulse deadline
        if let Some((deadline, note)) = self.pulse_deadline {
            if sample_offset >= deadline {
                self.push_midi(GateMidiEvent::NoteOff { sample_offset: deadline, note });
                self.pulse_deadline = None;
            }
        }

        let out = delayed * self.current_gain;
        if out.is_finite() { out } else { 0.0 }
    }

    fn push_midi_on_open(&mut self, offset: u32) {
        match self.params.midi_mode {
            MidiTriggerMode::Off => {}
            MidiTriggerMode::Gate => {
                self.push_midi(GateMidiEvent::NoteOn {
                    sample_offset: offset,
                    note: self.params.midi_note,
                    velocity: self.midi_velocity(),
                });
            }
            MidiTriggerMode::PulseOnOpen | MidiTriggerMode::PulseOnBoth => {
                self.push_midi(GateMidiEvent::NoteOn {
                    sample_offset: offset,
                    note: self.params.midi_note,
                    velocity: self.midi_velocity(),
                });
                self.pulse_deadline = Some((offset + self.pulse_samples, self.params.midi_note));
            }
            MidiTriggerMode::PulseOnClose => {}
        }
    }

    fn push_midi_on_close(&mut self, offset: u32) {
        match self.params.midi_mode {
            MidiTriggerMode::Off => {}
            MidiTriggerMode::Gate => {
                self.push_midi(GateMidiEvent::NoteOff {
                    sample_offset: offset,
                    note: self.params.midi_note,
                });
            }
            MidiTriggerMode::PulseOnClose | MidiTriggerMode::PulseOnBoth => {
                self.push_midi(GateMidiEvent::NoteOn {
                    sample_offset: offset,
                    note: self.params.midi_note,
                    velocity: self.midi_velocity(),
                });
                self.pulse_deadline = Some((offset + self.pulse_samples, self.params.midi_note));
            }
            MidiTriggerMode::PulseOnOpen => {}
        }
    }

    fn midi_velocity(&self) -> f64 {
        match self.params.midi_velocity_mode {
            MidiVelocityMode::Fixed => self.params.midi_velocity_fixed as f64 / 127.0,
            MidiVelocityMode::Dynamic => self.peak_env.clamp(0.0, 1.0),
        }
    }

    fn push_midi(&mut self, ev: GateMidiEvent) {
        if self.midi_len < MAX_MIDI_EVENTS {
            self.midi_events[self.midi_len] = ev;
            self.midi_len += 1;
        }
    }
    /// Restituisce gli eventi MIDI accumulati dal blocco corrente.
    pub fn midi_events(&self) -> &[GateMidiEvent] {
        &self.midi_events[..self.midi_len]
    }

    /// Svuota il buffer eventi MIDI (chiamare dopo averli letti).
    pub fn clear_midi_events(&mut self) {
        self.midi_len = 0;
    }

    /// Restituisce `true` se il gate è attualmente aperto.
    pub fn is_open(&self) -> bool {
        self.is_open
    }

    /// Restituisce il picco dell'inviluppo raggiunto nel blocco corrente.
    pub fn peak_env(&self) -> f64 {
        self.peak_env
    }

    /// Restituisce la riduzione di guadagno in dB (positiva = attenuazione).
    /// Restituisce 0.0 quando il gate è chiuso (`!is_open`) o quando non c'è attenuazione.
    pub fn gain_reduction_db(&self) -> f64 {
        if !self.is_open() || self.current_gain >= 1.0 {
            0.0
        } else {
            -20.0 * self.current_gain.log10()
        }
    }

    /// Resetta completamente lo stato del motore.
    pub fn reset(&mut self) {
        self.is_open = false;
        self.hold_remaining = 0;
        self.current_gain = self.params.floor;
        self.peak_env = 0.0;
        self.midi_len = 0;
        self.pulse_deadline = None;
        self.delay_pos = 0;
        self.delay_buf.fill(0.0);
        self.envelope = EnvelopeFollower::default();
        let _ = self.envelope.initialize(
            self.sample_rate,
            (self.params.attack_ms / 1000.0).max(1e-6),
            (self.params.release_ms / 1000.0).max(1e-6),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_zero_input_yields_zero_output() {
        let mut engine = GateEngine::new(48_000.0);
        engine.configure(GateEngineParams::default()).unwrap();
        engine.initialize(48_000.0);
        assert_eq!(engine.process_sample(0.0, 0), 0.0);
        assert_eq!(engine.process_sample(0.0, 1), 0.0);
    }

    #[test]
    fn configure_rejects_invalid_params() {
        let mut engine = GateEngine::new(48_000.0);
        let p = GateEngineParams { threshold_db: 1.0, ..Default::default() };
        assert!(engine.configure(p).is_err());
        let p = GateEngineParams { midi_note: 128, ..Default::default() };
        assert!(engine.configure(p).is_err());
        let p = GateEngineParams { midi_channel: 17, ..Default::default() };
        assert!(engine.configure(p).is_err());
        let p = GateEngineParams { pulse_length_ms: 300.0, ..Default::default() };
        assert!(engine.configure(p).is_err());
        let mut e2 = GateEngine::new(0.0);
        assert!(!e2.initialize(0.0));
    }

    #[test]
    fn midi_modes_emit_expected_events() {
        let sr = 48_000.0;
        let mut p = GateEngineParams {
            threshold_db: -20.0,
            attack_ms: 1.0,
            release_ms: 1.0,
            hold_ms: 0.0,
            hysteresis_db: 0.0,
            midi_note: 60,
            midi_channel: 1,
            midi_velocity_mode: MidiVelocityMode::Fixed,
            midi_velocity_fixed: 100,
            pulse_length_ms: 10.0,
            midi_mode: MidiTriggerMode::Gate,
            ..Default::default()
        };

        // Gate
        let mut e = GateEngine::new(sr);
        e.configure(p).unwrap();
        e.initialize(sr);
        for i in 0..100 { e.process_sample(1.0, i); }
        for i in 100..300 { e.process_sample(0.0, i); }
        let evs = e.midi_events();
        assert_eq!(evs.len(), 2, "Gate: {:?}", evs);
        assert!(matches!(evs[0], GateMidiEvent::NoteOn { note: 60, .. }));
        assert!(matches!(evs[1], GateMidiEvent::NoteOff { note: 60, .. }));
        e.clear_midi_events();

        // PulseOnOpen
        p.midi_mode = MidiTriggerMode::PulseOnOpen;
        let mut e = GateEngine::new(sr);
        e.configure(p).unwrap();
        e.initialize(sr);
        for i in 0..100 { e.process_sample(1.0, i); }
        for i in 100..700 { e.process_sample(0.0, i); }
        let evs = e.midi_events();
        assert_eq!(evs.len(), 2, "PulseOnOpen: {:?}", evs);
        let (on_open, off_open) = match (&evs[0], &evs[1]) {
            (GateMidiEvent::NoteOn { sample_offset: a, note: 60, .. }, GateMidiEvent::NoteOff { sample_offset: b, note: 60 }) => (*a, *b),
            _ => panic!("PulseOnOpen: {:?}", evs),
        };
        assert!(on_open < 20, "open offset {}", on_open);
        assert!((off_open as i32 - (on_open as i32 + 480)).abs() < 2, "pulse length {}", off_open - on_open);
        e.clear_midi_events();

        // PulseOnClose
        p.midi_mode = MidiTriggerMode::PulseOnClose;
        let mut e = GateEngine::new(sr);
        e.configure(p).unwrap();
        e.initialize(sr);
        for i in 0..100 { e.process_sample(1.0, i); }
        for i in 100..700 { e.process_sample(0.0, i); }
        let evs = e.midi_events();
        assert_eq!(evs.len(), 2, "PulseOnClose: {:?}", evs);
        let (on_close, off_close) = match (&evs[0], &evs[1]) {
            (GateMidiEvent::NoteOn { sample_offset: a, note: 60, .. }, GateMidiEvent::NoteOff { sample_offset: b, note: 60 }) => (*a, *b),
            _ => panic!("PulseOnClose: {:?}", evs),
        };
        assert!(on_close > 30 && on_close < 300, "close offset {}", on_close);
        assert!((off_close as i32 - (on_close as i32 + 480)).abs() < 2, "pulse length {}", off_close - on_close);
        e.clear_midi_events();

        // PulseOnBoth
        p.midi_mode = MidiTriggerMode::PulseOnBoth;
        let mut e = GateEngine::new(sr);
        e.configure(p).unwrap();
        e.initialize(sr);
        for i in 0..100 { e.process_sample(1.0, i); }
        for i in 100..700 { e.process_sample(0.0, i); }
        let evs = e.midi_events();
        assert_eq!(evs.len(), 3, "PulseOnBoth: {:?}", evs);
        assert!(matches!(evs[0], GateMidiEvent::NoteOn { note: 60, .. }));
        assert!(matches!(evs[1], GateMidiEvent::NoteOn { note: 60, .. }));
        assert!(matches!(evs[2], GateMidiEvent::NoteOff { note: 60, .. }));
        e.clear_midi_events();
    }

    #[test]
    fn pulse_length_sample_accurate() {
        let sr = 48_000.0;
        let p = GateEngineParams {
            threshold_db: -20.0,
            attack_ms: 1.0,
            release_ms: 1.0,
            hold_ms: 0.0,
            hysteresis_db: 0.0,
            midi_note: 60,
            midi_channel: 1,
            midi_velocity_mode: MidiVelocityMode::Fixed,
            midi_velocity_fixed: 100,
            pulse_length_ms: 10.0,
            midi_mode: MidiTriggerMode::PulseOnOpen,
            ..Default::default()
        };

        let mut e = GateEngine::new(sr);
        e.configure(p).unwrap();
        e.initialize(sr);
        for i in 0..10 { e.process_sample(1.0, i); }
        for i in 10..2000 { e.process_sample(0.0, i); }
        let evs = e.midi_events();
        assert_eq!(evs.len(), 2, "PulseOnOpen length: {:?}", evs);
        if let (GateMidiEvent::NoteOn { sample_offset: on, .. }, GateMidiEvent::NoteOff { sample_offset: off, .. }) = (&evs[0], &evs[1]) {
            let diff = *off as i32 - *on as i32;
            assert!((diff - 480).abs() < 2, "pulse length diff {} vs expected 480", diff);
        }
    }

    #[test]
    fn channel_independence_and_reset() {
        let mut e1 = GateEngine::new(48_000.0);
        let mut e2 = GateEngine::new(48_000.0);
        let p = GateEngineParams { threshold_db: -20.0, attack_ms: 1.0, release_ms: 10.0, ..Default::default() };
        e1.configure(p).unwrap();
        e2.configure(p).unwrap();
        e1.initialize(48_000.0);
        e2.initialize(48_000.0);
        for i in 0..100 { e1.process_sample(1.0, i); }
        for i in 0..100 { e2.process_sample(0.0, i); }
        assert!(e1.is_open());
        assert!(!e2.is_open());
        e1.reset();
        e2.reset();
        assert!(!e1.is_open());
        assert!(!e2.is_open());
        assert_eq!(e1.gain_reduction_db(), 0.0);
        assert_eq!(e2.gain_reduction_db(), 0.0);
    }
}