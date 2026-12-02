//! Definizioni MIDI del noise gate: modalità di trigger, modalità di velocità
//! e tipi di evento MIDI di uscita.
//!
//! I eventi hanno offset di campionamento (sample offset) relativo al blocco
//! audio corrente, garantendo l'accuratezza del tempo (sample-accurate).

#![forbid(unsafe_code)]

/// Modalità di trigger MIDI in uscita dal noise gate.
///
/// Ogni variante comporta una transizione (apertura/chiusura) del gate e
/// decide quali eventi MIDI `NoteOn`/`NoteOff` vengono emessi:
///
/// - `Off`: nessun evento.
/// - `Gate`: `NoteOn` all'apertura, `NoteOff` alla chiusura.
/// - `PulseOnOpen`: impulso `NoteOn` + `NoteOff` dopo `Pulse Length`
///   all'apertura del gate.
/// - `PulseOnClose`: impulso `NoteOn` + `NoteOff` dopo `Pulse Length`
///   alla chiusura del gate.
/// - `PulseOnBoth`: impulso sia all'apertura sia alla chiusura.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MidiTriggerMode {
    /// Disattivo: nessun evento MIDI in uscita.
    Off,
    /// Gate: `NoteOn` all'apertura e `NoteOff` alla chiusura.
    Gate,
    /// Pulse on Open (On+Off): impulso `NoteOn` + `NoteOff` dopo `Pulse Length` all'apertura.
    PulseOnOpen,
    /// Pulse on Close (On+Off): impulso `NoteOn` + `NoteOff` dopo `Pulse Length` alla chiusura.
    PulseOnClose,
    /// Pulse on Both (Open & Close): impulso sia all'apertura sia alla chiusura.
    PulseOnBoth,
}

/// Modalità di velocità del MIDI note.
///
/// - `Fixed`: velocità fissa (`midi_velocity_fixed`, range `1..127`).
/// - `Dynamic`: velocità proporzionale al picco audio (`peak_env`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MidiVelocityMode {
    /// Velocità fissa su `1..127`.
    Fixed,
    /// Velocità proporzionale al picco audio.
    Dynamic,
}

/// Evento MIDI di uscita dal gate, con offset di campionamento relativo al
/// blocco audio corrente.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GateMidiEvent {
    /// Interruzione di una nota (es. apertura del gate in modalità Gate).
    NoteOn {
        /// Offset di campionamento (sample) nell'attuale blocco audio.
        sample_offset: u32,
        /// Numero MIDI della nota (`0..127`).
        note: u8,
        /// Velocità normalizzata (`0.0..=1.0`).
        velocity: f64,
    },
    /// Fine di una nota (es. chiusura del gate in modalità Gate).
    NoteOff {
        /// Offset di campionamento (sample) nell'attuale blocco audio.
        sample_offset: u32,
        /// Numero MIDI della nota (`0..127`).
        note: u8,
    },
}