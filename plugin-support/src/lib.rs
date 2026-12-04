#![forbid(unsafe_code)]
#![allow(clippy::field_reassign_with_default)]

use nih_plug::prelude::{AudioIOLayout, PortNames, new_nonzero_u32};

/// Tutti i layout di canali standard supportati (Mono → 7.1).
/// Ordine: 1=Mono, 2=Stereo, 3=LCR, 4=Quad, 5=5.0, 6=5.1/6.0, 7=7.0, 8=7.1.
const CHANNELS: [u32; 8] = [2, 1, 3, 4, 5, 6, 7, 8];

const MONO_SIDECHAIN: [std::num::NonZeroU32; 1] = [new_nonzero_u32(1)];
const STEREO_SIDECHAIN: [std::num::NonZeroU32; 1] = [new_nonzero_u32(2)];
const SIDECHAIN_NAME: &[&str] = &["Sidechain In"];

const fn layout(channels: u32) -> AudioIOLayout {
    AudioIOLayout {
        main_input_channels: Some(new_nonzero_u32(channels)),
        main_output_channels: Some(new_nonzero_u32(channels)),
        ..AudioIOLayout::const_default()
    }
}

const fn layout_with_aux(
    channels: u32,
    sidechain: &'static [std::num::NonZeroU32],
) -> AudioIOLayout {
    AudioIOLayout {
        main_input_channels: Some(new_nonzero_u32(channels)),
        main_output_channels: Some(new_nonzero_u32(channels)),
        aux_input_ports: sidechain,
        names: PortNames {
            aux_inputs: SIDECHAIN_NAME,
            ..PortNames::const_default()
        },
        ..AudioIOLayout::const_default()
    }
}

/// Layout for plugin utility/surround (no sidechain) — all formats 1-8 channels.
/// Stereo (`2 -> 2`) is placed first so DAWs (e.g., Reaper) open in Stereo by default.
pub const SURROUND_IO_LAYOUTS: [AudioIOLayout; 8] = [
    layout(CHANNELS[0]),
    layout(CHANNELS[1]),
    layout(CHANNELS[2]),
    layout(CHANNELS[3]),
    layout(CHANNELS[4]),
    layout(CHANNELS[5]),
    layout(CHANNELS[6]),
    layout(CHANNELS[7]),
];

/// Layout with explicit input and output channel counts (for spatial/expansion plugins).
const fn layout_in_out(in_channels: u32, out_channels: u32) -> AudioIOLayout {
    AudioIOLayout {
        main_input_channels: Some(new_nonzero_u32(in_channels)),
        main_output_channels: Some(new_nonzero_u32(out_channels)),
        ..AudioIOLayout::const_default()
    }
}

/// Layout per plugin spaziali (Stereo default, Mono-to-Stereo, Mono-to-5.1, Mono-to-7.1, plus symmetric).
/// Stereo (`2 -> 2`) is placed first so DAWs (e.g., Reaper) open in Stereo by default.
pub const SPATIAL_IO_LAYOUTS: [AudioIOLayout; 6] = [
    // Symmetric 2 -> 2 (Stereo passthrough, default in DAWs)
    layout(2),
    // 1 -> 2 (Mono-to-Stereo)
    layout_in_out(1, 2),
    // 1 -> 6 (Mono-to-5.1)
    layout_in_out(1, 6),
    // 1 -> 8 (Mono-to-7.1)
    layout_in_out(1, 8),
    // Symmetric 6 -> 6 (5.1 passthrough)
    layout(6),
    // Symmetric 8 -> 8 (7.1 passthrough)
    layout(8),
];

/// Layout per plugin dinamici (con sidechain), covering 1..=8 main channels.
/// Stereo (`2 -> 2`) is placed first so DAWs (e.g., Reaper) open in Stereo by default.
pub const DYNAMICS_IO_LAYOUTS: [AudioIOLayout; 24] = [
    // Stereo
    layout(CHANNELS[0]),
    layout_with_aux(CHANNELS[0], &MONO_SIDECHAIN),
    layout_with_aux(CHANNELS[0], &STEREO_SIDECHAIN),
    // Mono
    layout(CHANNELS[1]),
    layout_with_aux(CHANNELS[1], &MONO_SIDECHAIN),
    layout_with_aux(CHANNELS[1], &STEREO_SIDECHAIN),
    // Quad
    layout(CHANNELS[3]),
    layout_with_aux(CHANNELS[3], &MONO_SIDECHAIN),
    layout_with_aux(CHANNELS[3], &STEREO_SIDECHAIN),
    // 5.0
    layout(CHANNELS[4]),
    layout_with_aux(CHANNELS[4], &MONO_SIDECHAIN),
    layout_with_aux(CHANNELS[4], &STEREO_SIDECHAIN),
    // 5.1
    layout(CHANNELS[5]),
    layout_with_aux(CHANNELS[5], &MONO_SIDECHAIN),
    layout_with_aux(CHANNELS[5], &STEREO_SIDECHAIN),
    // 7.0
    layout(CHANNELS[6]),
    layout_with_aux(CHANNELS[6], &MONO_SIDECHAIN),
    layout_with_aux(CHANNELS[6], &STEREO_SIDECHAIN),
    // 7.1
    layout(CHANNELS[7]),
    layout_with_aux(CHANNELS[7], &MONO_SIDECHAIN),
    layout_with_aux(CHANNELS[7], &STEREO_SIDECHAIN),
    // LCR appended to preserve the existing layout ordering.
    layout(CHANNELS[2]),
    layout_with_aux(CHANNELS[2], &MONO_SIDECHAIN),
    layout_with_aux(CHANNELS[2], &STEREO_SIDECHAIN),
];

pub const MAX_AUDIO_CHANNELS: usize = 128;

pub mod multichannel;
pub use multichannel::{
    ChannelSetup, MonoChannelProcessor, MultiChannelDetectorLink, MultiChannelGraph,
};
pub use core_dsp::core_dsp_modules::sidechain_processor::MultiChannelLinkMode;
use nih_plug::prelude::*;

#[cfg(test)]
mod spatial_layout_tests {
    use super::*;
    use core_dsp::core_dsp_modules::spatial_3d::{Spatial3d, Spatial3dConfig, SpeakerPosition};

    /// Verifica che su ingresso mono `1 -> 2` (Mono-to-Stereo) le uscite L e R
    /// siano realmente decorrelate (`L != R`), come richiesto da
    /// `SPATIAL-MONO-TO-STEREO-01`.
    #[test]
    fn mono_to_stereo_outputs_are_decorrelated() {
        // Verifica che il layout `1 -> 2` esponga 1 canale di ingresso e 2 di uscita.
        let layout = SPATIAL_IO_LAYOUTS
            .iter()
            .find(|l| {
                l.main_input_channels.map(|c| c.get()) == Some(1)
                    && l.main_output_channels.map(|c| c.get()) == Some(2)
            })
            .expect("SPATIAL_IO_LAYOUTS deve contenere il layout Mono-to-Stereo 1->2");

        // Motore spaziale configurato per stereo binaurale con sorgente a destra.
        let mut spatial = Spatial3d::default();
        let positions = [
            SpeakerPosition::from_degrees(-30.0, 0.0),
            SpeakerPosition::from_degrees(30.0, 0.0),
        ];
        let cfg = Spatial3dConfig::with_gain(48_000.0, true, 1.0);
        assert!(spatial.initialize(48_000.0, cfg, &positions));

        // Ingresso mono costante: con sorgente a destra (azimut > 0) L e R devono differire.
        let mono_input = 0.5_f64;
        let (left, right) = spatial.process_sample(mono_input, 30.0_f64.to_radians(), 0.0);

        assert!(left.is_finite(), "uscita L non finita");
        assert!(right.is_finite(), "uscita R non finita");
        assert!(
            (left - right).abs() > 1e-6,
            "L e R devono essere decorrelati su ingresso mono 1->2 (L={}, R={})",
            left,
            right
        );

        // Il layout deve dichiarare 2 canali di uscita.
        assert_eq!(layout.main_output_channels.map(|c| c.get()), Some(2));
    }

    #[test]
    fn default_layouts_start_with_stereo_2_to_2() {
        assert_eq!(
            SURROUND_IO_LAYOUTS[0].main_input_channels.map(|c| c.get()),
            Some(2)
        );
        assert_eq!(
            SURROUND_IO_LAYOUTS[0].main_output_channels.map(|c| c.get()),
            Some(2)
        );
        assert_eq!(
            SURROUND_IO_LAYOUTS[1].main_input_channels.map(|c| c.get()),
            Some(1)
        );

        assert_eq!(
            SPATIAL_IO_LAYOUTS[0].main_input_channels.map(|c| c.get()),
            Some(2)
        );
        assert_eq!(
            SPATIAL_IO_LAYOUTS[0].main_output_channels.map(|c| c.get()),
            Some(2)
        );

        assert_eq!(
            DYNAMICS_IO_LAYOUTS[0].main_input_channels.map(|c| c.get()),
            Some(2)
        );
        assert_eq!(
            DYNAMICS_IO_LAYOUTS[0].main_output_channels.map(|c| c.get()),
            Some(2)
        );
    }
}

// ============================================================================
// Inter-Plugin Bus (lock-free local telemetry bus)
// ============================================================================
// Bus telemetrico lock-free locale per visualizzare collisioni spettrali tra
// istanze e collegare `greg_nl_ch` con `greg_nl_mixer`.

use std::sync::atomic::{AtomicU64, Ordering};

/// Costante dimensione ring-buffer del bus inter-plugin (canali di telemetria).
const INTER_PLUGIN_BUS_CAPACITY: usize = 1024;

/// Canale di telemetria inter-plugin lock-free basato su ring-buffer atomico.
/// Supporta scrittura dal thread audio e lettura dal thread UI/host senza lock.
pub struct InterPluginBus {
    /// Ring buffer di valori f64 (codificati come bit-pattern u64 per atomicità).
    buffer: [AtomicU64; INTER_PLUGIN_BUS_CAPACITY],
    /// Posizione di scrittura corrente (modulo capacità).
    write_pos: AtomicU64,
    /// Posizione di lettura corrente (modulo capacità).
    read_pos: AtomicU64,
    /// Numero totale di campioni scritti (per statistiche).
    total_written: AtomicU64,
}

impl Default for InterPluginBus {
    fn default() -> Self {
        Self::new()
    }
}

impl InterPluginBus {
    /// Crea un nuovo bus inter-plugin vuoto.
    pub fn new() -> Self {
        Self {
            buffer: core::array::from_fn(|_| AtomicU64::new(0)),
            write_pos: AtomicU64::new(0),
            read_pos: AtomicU64::new(0),
            total_written: AtomicU64::new(0),
        }
    }

    /// Scrive un campione nel bus (thread-safe, lock-free).
    #[inline]
    pub fn write(&self, sample: f64) {
        let s = if sample.is_finite() { sample } else { 0.0 };
        let bits = s.to_bits();
        let pos = self.write_pos.fetch_add(1, Ordering::Relaxed) % INTER_PLUGIN_BUS_CAPACITY as u64;
        self.buffer[pos as usize].store(bits, Ordering::Relaxed);
        self.total_written.fetch_add(1, Ordering::Relaxed);
    }

    /// Legge il campione più recente dal bus (thread-safe, lock-free).
    #[inline]
    pub fn read_latest(&self) -> f64 {
        let written = self.total_written.load(Ordering::Relaxed);
        if written == 0 {
            return 0.0;
        }
        let wpos = (self.write_pos.load(Ordering::Relaxed) + INTER_PLUGIN_BUS_CAPACITY as u64 - 1)
            % INTER_PLUGIN_BUS_CAPACITY as u64;
        let bits = self.buffer[wpos as usize].load(Ordering::Relaxed);
        f64::from_bits(bits)
    }

    /// Ritorna il numero totale di campioni scritti.
    pub fn total_written(&self) -> u64 {
        self.total_written.load(Ordering::Relaxed)
    }

    /// Reset del bus (svuota buffer e contatori).
    pub fn reset(&self) {
        for slot in &self.buffer {
            slot.store(0, Ordering::Relaxed);
        }
        self.write_pos.store(0, Ordering::Relaxed);
        self.read_pos.store(0, Ordering::Relaxed);
        self.total_written.store(0, Ordering::Relaxed);
    }
}

/// Istanza globale statica del bus inter-plugin (per comunicazione tra plugin).
static INTER_PLUGIN_BUS: InterPluginBus = InterPluginBus {
    buffer: [const { AtomicU64::new(0) }; INTER_PLUGIN_BUS_CAPACITY],
    write_pos: AtomicU64::new(0),
    read_pos: AtomicU64::new(0),
    total_written: AtomicU64::new(0),
};

/// Scrive un valore di telemetria sul bus inter-plugin globale.
pub fn inter_plugin_bus_write(sample: f64) {
    INTER_PLUGIN_BUS.write(sample);
}

/// Legge l'ultimo valore di telemetria dal bus inter-plugin globale.
pub fn inter_plugin_bus_read() -> f64 {
    INTER_PLUGIN_BUS.read_latest()
}

/// Reset del bus inter-plugin globale.
pub fn inter_plugin_bus_reset() {
    INTER_PLUGIN_BUS.reset();
}

/// Source selection for sidechain input.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Enum)]
pub enum SidechainSource {
    #[default]
    #[id = "internal"]
    #[name = "Internal"]
    Internal,
    #[id = "external"]
    #[name = "External"]
    External,
}

/// Parameters common to all plugins with channel setup override.
#[derive(Params)]
pub struct CommonChannelParams {
    #[id = "channel_setup"]
    pub channel_setup: EnumParam<ChannelSetup>,
}

/// Extended parameters for dynamics processors (compressors, gate, limiter).
#[derive(Params)]
pub struct DynamicsExtendedParams {
    #[id = "channel_setup"]
    pub channel_setup: EnumParam<ChannelSetup>,
    #[id = "sc_source"]
    pub sc_source: EnumParam<SidechainSource>,
    #[id = "sc_listen"]
    pub sc_listen: BoolParam,
    #[id = "sc_hpf"]
    pub sc_hpf: BoolParam,
    #[id = "sc_lpf"]
    pub sc_lpf: BoolParam,
    #[id = "channel_mode"]
    pub channel_mode: EnumParam<MultiChannelLinkMode>,
}

impl Default for CommonChannelParams {
    fn default() -> Self {
        Self {
            channel_setup: EnumParam::new("Channel Setup", ChannelSetup::Auto),
        }
    }
}

impl Default for DynamicsExtendedParams {
    fn default() -> Self {
        Self {
            channel_setup: EnumParam::new("Channel Setup", ChannelSetup::Auto),
            sc_source: EnumParam::new("SC Source", SidechainSource::Internal),
            sc_listen: BoolParam::new("SC Listen", false),
            sc_hpf: BoolParam::new("SC HPF", false),
            sc_lpf: BoolParam::new("SC LPF", false),
            channel_mode: EnumParam::new("Channel Mode", MultiChannelLinkMode::Unlinked),
        }
    }
}
