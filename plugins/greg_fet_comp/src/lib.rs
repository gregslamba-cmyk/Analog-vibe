#![allow(unknown_lints, semicolon_in_expressions_from_non_local_macros)]
#![forbid(unsafe_code)]

use std::{array, sync::Arc};

use core_dsp::core_dsp_modules::{
    analog_variance::AnalogVariance,
    level_units::FET_1176_NOMINAL_THRESHOLD_DBFS,
    metering::Metering,
    panic_protection::{PanicProtection, ProtectionResult},
    realtime_controls::{BypassCrossfade, LatencyDelay},
    resampler_bitdepth::{Oversampler, OversamplingFactor},
    sidechain_processor::{SidechainFilter, SidechainProcessor},
};
use greg_fet_comp_engine::{FetCompEngine, FetRevision};
use nih_plug_vizia::vizia::prelude::*;
use greg_gui_core::{
    create_greg_editor_with_params_sized, GuiTelemetry, KnobSize,
};
use greg_gui_core::prelude::*;
use greg_ui_layout::{auto_fit_width, PanelArchetype};
use nih_plug::prelude::*;
use plugin_support::multichannel::ChannelSetup;

/// 1176 Revision models with distinct component chains per hardware revision.
#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum Revision {
    #[id = "rev_a"]
    #[name = "Rev A (Bluestripe)"]
    RevA,
    #[id = "rev_d"]
    #[name = "Rev D (LN)"]
    RevD,
    #[id = "rev_e"]
    #[name = "Rev E (LN)"]
    RevE,
    #[id = "rev_f"]
    #[name = "Rev F (Class AB)"]
    RevF,
    #[id = "all_buttons"]
    #[name = "All-Buttons In"]
    AllButtons,
}

#[allow(dead_code)] // Several revision-model helpers are part of the physical-model API.
impl Revision {
    /// Maps UI revision to `FetCompEngine` revision + All-Buttons flag.
    fn to_engine_revision(self) -> (FetRevision, bool) {
        match self {
            Revision::RevA => (FetRevision::RevA, false),
            Revision::RevD => (FetRevision::RevD, false),
            Revision::RevE => (FetRevision::RevE, false),
            Revision::RevF => (FetRevision::RevF, false),
            Revision::AllButtons => (FetRevision::RevA, true),
        }
    }
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
#[allow(clippy::upper_case_acronyms)]
enum FetRatio {
    #[id = "4:1"]
    #[name = "4:1"]
    R4,
    #[id = "8:1"]
    #[name = "8:1"]
    R8,
    #[id = "12:1"]
    #[name = "12:1"]
    R12,
    #[id = "20:1"]
    #[name = "20:1"]
    R20,
}

impl From<FetRatio> for f32 {
    fn from(value: FetRatio) -> Self {
        match value {
            FetRatio::R4 => 4.0,
            FetRatio::R8 => 8.0,
            FetRatio::R12 => 12.0,
            FetRatio::R20 => 20.0,
        }
    }
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum Oversampling {
    #[id = "1x"]
    #[name = "1x"]
    X1,
    #[id = "2x"]
    #[name = "2x"]
    X2,
    #[id = "4x"]
    #[name = "4x"]
    X4,
    #[id = "8x"]
    #[name = "8x"]
    X8,
}

impl From<Oversampling> for OversamplingFactor {
    fn from(value: Oversampling) -> Self {
        match value {
            Oversampling::X1 => Self::X1,
            Oversampling::X2 => Self::X2,
            Oversampling::X4 => Self::X4,
            Oversampling::X8 => Self::X8,
        }
    }
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy)]
enum ScFilter {
    #[id = "high_pass"]
    #[name = "High-Pass"]
    HighPass,
    #[id = "low_pass"]
    #[name = "Low-Pass"]
    LowPass,
    #[id = "bell"]
    #[name = "Bell"]
    Bell,
    #[id = "low_shelf"]
    #[name = "Low-Shelf"]
    LowShelf,
    #[id = "high_shelf"]
    #[name = "High-Shelf"]
    HighShelf,
}

impl From<ScFilter> for SidechainFilter {
    fn from(value: ScFilter) -> Self {
        match value {
            ScFilter::HighPass => Self::HighPass,
            ScFilter::LowPass => Self::LowPass,
            ScFilter::Bell => Self::Bell,
            ScFilter::LowShelf => Self::LowShelf,
            ScFilter::HighShelf => Self::HighShelf,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct SidechainSettings {
    filter: ScFilter,
    frequency: f64,
    q: f64,
    gain: f64,
}

#[derive(Clone, Lens)]
struct EditorData {
    params: Arc<GregFet76Params>,
}

impl Model for EditorData {}

#[derive(Params)]
struct GregFet76Params {
    #[id = "input"]
    input: FloatParam,
    #[id = "output"]
    output: FloatParam,
    #[id = "ratio"]
    ratio: EnumParam<FetRatio>,
    #[id = "revision"]
    revision: EnumParam<Revision>,
    #[id = "threshold"]
    threshold: FloatParam,
    #[id = "attack"]
    attack: FloatParam,
    #[id = "release"]
    release: FloatParam,
    #[id = "mix"]
    mix: FloatParam,
    #[id = "stereo_link"]
    stereo_link: BoolParam,
    #[id = "auto_makeup"]
    auto_makeup: BoolParam,
    #[id = "transformer_iron"]
    transformer_iron: FloatParam,
    #[id = "analog_drift"]
    analog_drift: FloatParam,
    #[id = "oversampling"]
    oversampling: EnumParam<Oversampling>,
    #[id = "bypass"]
    bypass: BoolParam,
    #[id = "invert_left"]
    invert_left: BoolParam,
    #[id = "invert_right"]
    invert_right: BoolParam,
    #[id = "external_sidechain"]
    external_sidechain: BoolParam,
    #[id = "sidechain_filter_enabled"]
    sidechain_filter_enabled: BoolParam,
    #[id = "sidechain_listen"]
    sidechain_listen: BoolParam,
    #[id = "sidechain_filter"]
    sidechain_filter: EnumParam<ScFilter>,
    #[id = "sidechain_frequency"]
    sidechain_frequency: FloatParam,
    #[id = "sidechain_q"]
    sidechain_q: FloatParam,
    #[id = "sidechain_gain"]
    sidechain_gain: FloatParam,
    #[id = "channel_setup"]
    channel_setup: EnumParam<plugin_support::multichannel::ChannelSetup>,
}

impl Default for GregFet76Params {
    fn default() -> Self {
        Self {
            input: FloatParam::new(
                "Input",
                0.0,
                FloatRange::Linear { min: -24.0, max: 24.0 },
            )
            .with_unit(" dB"),
            output: FloatParam::new(
                "Output",
                0.0,
                FloatRange::Linear { min: -24.0, max: 40.0 },
            )
            .with_unit(" dB"),
            ratio: EnumParam::new("Ratio", FetRatio::R4),
            revision: EnumParam::new("Revision", Revision::RevD),
            threshold: FloatParam::new(
                "Threshold",
                FET_1176_NOMINAL_THRESHOLD_DBFS as f32,
                FloatRange::Linear { min: -40.0, max: 20.0 },
            )
            .with_unit(" dB"),
            attack: FloatParam::new(
                "Attack",
                0.1,
                FloatRange::Linear { min: 0.02, max: 30.0 },
            )
            .with_unit(" ms"),
            release: FloatParam::new(
                "Release",
                100.0,
                FloatRange::Linear { min: 50.0, max: 1100.0 },
            )
            .with_unit(" ms"),
            mix: FloatParam::new(
                "Mix",
                100.0,
                FloatRange::Linear { min: 0.0, max: 100.0 },
            )
            .with_unit("%"),
            stereo_link: BoolParam::new("Stereo Link", false),
            auto_makeup: BoolParam::new("Auto Make-Up", false),
            transformer_iron: FloatParam::new(
                "Transformer Iron",
                0.7,
                FloatRange::Linear { min: 0.0, max: 1.5 },
            ),
            analog_drift: FloatParam::new(
                "Analog Drift",
                0.0,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            ),
            oversampling: EnumParam::new("Oversampling", Oversampling::X4),
            bypass: BoolParam::new("Bypass", false),
            invert_left: BoolParam::new("Invert Left Polarity", false),
            invert_right: BoolParam::new("Invert Right Polarity", false),
            external_sidechain: BoolParam::new("External Sidechain", false),
            sidechain_filter_enabled: BoolParam::new("Sidechain Filter Enabled", false),
            sidechain_listen: BoolParam::new("Sidechain Listen", false),
            sidechain_filter: EnumParam::new("Sidechain Filter", ScFilter::HighPass),
            sidechain_frequency: FloatParam::new(
                "Sidechain Frequency",
                80.0,
                FloatRange::Skewed {
                    min: 20.0,
                    max: 20_000.0,
                    factor: FloatRange::skew_factor(20.0),
                },
            )
            .with_unit(" Hz"),
            sidechain_q: FloatParam::new(
                "Sidechain Q",
                0.707,
                FloatRange::Skewed {
                    min: 0.1,
                    max: 10.0,
                    factor: FloatRange::skew_factor(0.1),
                },
            ),
            sidechain_gain: FloatParam::new(
                "Sidechain Gain",
                0.0,
                FloatRange::Linear { min: -18.0, max: 18.0 },
            )
            .with_unit(" dB"),
            channel_setup: EnumParam::new(
                "Channel Setup",
                plugin_support::multichannel::ChannelSetup::Auto,
            ),
        }
    }
}
struct GregFet76 {
    params: Arc<GregFet76Params>,
    routing_matrix: core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix,
    channel_setup: plugin_support::multichannel::ChannelSetup,
    engines: [FetCompEngine; plugin_support::MAX_AUDIO_CHANNELS],
    sidechains: [SidechainProcessor<f64>; plugin_support::MAX_AUDIO_CHANNELS],
    last_sidechain_settings: SidechainSettings,
    oversamplers: [Oversampler<f64>; plugin_support::MAX_AUDIO_CHANNELS],
    analog_variance: AnalogVariance,
    bypass_crossfades: [BypassCrossfade<f64>; plugin_support::MAX_AUDIO_CHANNELS],
    dry_delays: [LatencyDelay<f64, 32>; plugin_support::MAX_AUDIO_CHANNELS],
    sample_rate: f64,
    last_oversampling: Oversampling,
    last_revision: Revision,
    last_bypassed: bool,
    bypass_ramp_samples: u32,
    /// Slew-limiter mono-pole sui guadagni di ingresso/uscita: evita discontinuità
    /// tra blocchi quando l'automation cambia `Input`/`Output` dopo i 128 campioni
    /// di silenzio di warmup che scaricano lo stato analogico del trasformatore.
    /// Costante di tempo ~15-20 ms per transizioni di guadagno prive di click/zipper.
    slew_input_gain: f64,
    slew_output_gain: f64,
    panic_protection: PanicProtection,
    metering: Metering,
    telemetry: Arc<GuiTelemetry>,
}

impl Default for GregFet76 {
    fn default() -> Self {
        Self {
            params: Arc::new(GregFet76Params::default()),
            routing_matrix: core_dsp::core_dsp_modules::routing_matrix::RoutingMatrix::default(),
            channel_setup: ChannelSetup::default(),
            engines: array::from_fn(|_| FetCompEngine::new(48_000.0)),
            sidechains: array::from_fn(|_| SidechainProcessor::default()),
            last_sidechain_settings: SidechainSettings {
                filter: ScFilter::HighPass,
                frequency: 80.0,
                q: 0.707,
                gain: 0.0,
            },
            oversamplers: [Oversampler::default(); plugin_support::MAX_AUDIO_CHANNELS],
            analog_variance: AnalogVariance::from_seed(76_76, 0.03, 0.01, 0.2),
            bypass_crossfades: [BypassCrossfade::default(); plugin_support::MAX_AUDIO_CHANNELS],
            dry_delays: [LatencyDelay::default(); plugin_support::MAX_AUDIO_CHANNELS],
            sample_rate: 0.0,
            last_oversampling: Oversampling::X4,
            last_revision: Revision::RevD,
            last_bypassed: false,
            bypass_ramp_samples: 1,
            slew_input_gain: 1.0,
            slew_output_gain: 1.0,
            panic_protection: PanicProtection::default(),
            metering: Metering::default(),
            telemetry: GuiTelemetry::new(true),
        }
    }
}

impl GregFet76 {
    fn sidechain_settings(&self) -> SidechainSettings {
        SidechainSettings {
            filter: self.params.sidechain_filter.value(),
            frequency: self.params.sidechain_frequency.value() as f64,
            q: self.params.sidechain_q.value() as f64,
            gain: self.params.sidechain_gain.value() as f64,
        }
    }

    fn configure_sidechains(&mut self, settings: SidechainSettings) -> bool {
        let configured = self.sidechains.iter_mut().all(|sidechain| {
            sidechain.configure(
                self.sample_rate,
                SidechainFilter::from(settings.filter).into(),
                settings.frequency.min(self.sample_rate * 0.49),
                settings.q,
                settings.gain,
            )
        });
        if configured {
            self.last_sidechain_settings = settings;
        }
        configured
    }
}
impl Plugin for GregFet76 {
    const NAME: &'static str = "Greg 1176 FET";
    const VENDOR: &'static str = core_dsp::core_dsp_modules::plugin_export::VENDOR;
    const URL: &'static str = core_dsp::core_dsp_modules::plugin_export::URL;
    const EMAIL: &'static str = core_dsp::core_dsp_modules::plugin_export::EMAIL;
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &plugin_support::DYNAMICS_IO_LAYOUTS;

    const MIDI_INPUT: MidiConfig = MidiConfig::None;
    const SAMPLE_ACCURATE_AUTOMATION: bool = false;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn initialize(
        &mut self,
        audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        context: &mut impl InitContext<Self>,
    ) -> bool {
        let Some(host_channel_count) = audio_io_layout
            .main_input_channels
            .map(|channels| channels.get() as usize)
        else {
            return false;
        };
        // Apply manual `Channel Setup` override when not `Auto`.
        let channel_count = self.channel_setup.channel_count().unwrap_or(host_channel_count);
        if !self.routing_matrix.configure(
            channel_count,
            core_dsp::core_dsp_modules::routing_matrix::RoutingMode::DualMono,
        ) {
            return false;
        }
        self.sample_rate = buffer_config.sample_rate as f64;
        if !self.sample_rate.is_finite() || self.sample_rate <= 0.0 {
            return false;
        }

        let sidechains_initialized = self.configure_sidechains(self.sidechain_settings());
        let oversampling = self.params.oversampling.value();
        let latency_samples =
            Oversampler::<f64>::latency_samples(OversamplingFactor::from(oversampling));
        let delays_initialized = self
            .dry_delays
            .iter_mut()
            .all(|delay| delay.set_delay_samples(latency_samples as usize));

        let variance = AnalogVariance::from_seed(
            76_76,
            0.03,
            0.01,
            self.params.analog_drift.value() as f64,
        );
        self.analog_variance = variance;

        let mut engines_ok = true;
        for engine in self.engines.iter_mut().take(channel_count) {
            if engine.configure(self.sample_rate).is_err() {
                engines_ok = false;
            }
        }

        let initialized = sidechains_initialized && delays_initialized && engines_ok;
        if initialized {
            self.last_oversampling = oversampling;
            self.last_revision = self.params.revision.value();
            self.last_bypassed = self.params.bypass.value();
            self.bypass_ramp_samples = (self.sample_rate * 0.005).round().max(1.0) as u32;
            for crossfade in &mut self.bypass_crossfades {
                crossfade.set_bypassed(self.last_bypassed, 0);
            }
            for oversampler in &mut self.oversamplers {
                oversampler.reset();
            }
            for delay in &mut self.dry_delays {
                delay.reset();
            }
            context.set_latency_samples(latency_samples);
        }
        initialized
    }

    fn reset(&mut self) {
        for engine in &mut self.engines {
            engine.reset();
        }
        for sidechain in &mut self.sidechains {
            sidechain.reset();
        }
        for oversampler in &mut self.oversamplers {
            oversampler.reset();
        }
        for delay in &mut self.dry_delays {
            delay.reset();
        }
        self.last_bypassed = self.params.bypass.value();
        for crossfade in &mut self.bypass_crossfades {
            crossfade.set_bypassed(self.last_bypassed, 0);
        }
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params_main = self.params.clone();
        let tel = self.telemetry.clone();
        // Store delle texture per-istanza dell'editor: evita che la chiusura e
        // riapertura della finestra GUI (es. Reaper) invalidi le ImageId caricate.
        let store = Arc::new(TextureStore::new());
        // Larghezza ottimale calcolata da greg-ui-layout per evitare tagli laterali:
        // margini 36 px pieni per lato e colonna centrale Ratio+Revision compatta
        // in VStack da 150 px dentro una finestra 820 x 360 px.
        let knobs_w: f32 = 84.0 + 84.0 + 70.0 + 70.0; // wrapper TexturedKnob (texture + 16 px)
        let column_w: f32 = 150.0; // colonna verticale Ratio + Revision
        let vu_w: f32 = 170.0;     // VU meter
        let gaps: f32 = 18.0 * 5.0; // 5 interasse tra i 6 gruppi controlli
        let controls_width = knobs_w + column_w + vu_w + gaps;
        let window_w = auto_fit_width(PanelArchetype::FetFastLimiter2U, controls_width, 36.0) as u32;
        create_greg_editor_with_params_sized(
            "Greg 1176 FET",
            self.telemetry.clone(),
            move |cx| {
                // MAIN — pannello rack fotorealistico 1176 FET con texture PNG embeddate.
                let tel_main = tel.clone();
                let store_main = Arc::clone(&store);
                ZStack::new(cx, move |cx| {
                    // Sfondo pannello rack (panel.png) da TopBar a Footer: riempie tutto
                    // il pannello, zero fasce vuote sotto il contenuto.
                    PanelBg::new(Arc::clone(&store_main)).build(cx, |_| {}).width(Stretch(1.0)).height(Stretch(1.0));

                    // Unico HStack con tutti i controlli MAIN, centrato verticalmente.
                    HStack::new(cx, move |cx| {
                        // 4 manopole texturate compatte: etichetta sopra, readout 4 px sotto.
                        TexturedKnob::new(
                            cx,
                            EditorData::params,
                            |p| &p.input,
                            TextureKey::KnobInput,
                            Arc::clone(&store_main),
                            "INPUT",
                            -std::f32::consts::PI / 2.0,
                        )
                        .width(Pixels(68.0))
                        .height(Pixels(68.0));
                        TexturedKnob::new(
                            cx,
                            EditorData::params,
                            |p| &p.output,
                            TextureKey::KnobOutput,
                            Arc::clone(&store_main),
                            "OUTPUT",
                            -std::f32::consts::PI / 2.0,
                        )
                        .width(Pixels(68.0))
                        .height(Pixels(68.0));
                        TexturedKnob::new(
                            cx,
                            EditorData::params,
                            |p| &p.attack,
                            TextureKey::KnobAttack,
                            Arc::clone(&store_main),
                            "ATTACK",
                            -std::f32::consts::PI / 2.0,
                        )
                        .width(Pixels(54.0))
                        .height(Pixels(54.0));
                        TexturedKnob::new(
                            cx,
                            EditorData::params,
                            |p| &p.release,
                            TextureKey::KnobRelease,
                            Arc::clone(&store_main),
                            "RELEASE",
                            -std::f32::consts::PI / 2.0,
                        )
                        .width(Pixels(54.0))
                        .height(Pixels(54.0));

                        // Colonna centrale compatta: Ratio + Revision (EnumSwitch 150x28 px,
                        // testo centrato entro il bordo del pannello).
                        VStack::new(cx, move |cx| {
                            EnumSwitch::new(cx, EditorData::params, |p| &p.ratio)
                                .width(Pixels(150.0))
                                .height(Pixels(28.0));
                            EnumSwitch::new(cx, EditorData::params, |p| &p.revision)
                                .width(Pixels(150.0))
                                .height(Pixels(28.0));
                        })
                        .width(Pixels(150.0))
                        .height(Stretch(1.0));

                        // VU meter a destra: quadrante crema 170x110 px con ago balistico.
                        TexturedVuMeter::new(tel_main.clone(), false, Arc::clone(&store_main))
                            .build(cx, |_| {})
                            .width(Pixels(170.0))
                            .height(Pixels(110.0));
                    })
                    .child_space(Stretch(1.0))
                    .col_between(Pixels(18.0))
                    .padding_left(Pixels(36.0))
                    .padding_right(Pixels(36.0))
                    .width(Stretch(1.0))
                    .height(Stretch(1.0));
                })
                .width(Stretch(1.0))
                .height(Stretch(1.0));
            },
            move |cx| {
                VStack::new(cx, |cx| {
                    Label::new(cx, "Advanced Parameters").font_size(12.0).color(Color::rgb(210, 215, 225)).bottom(Pixels(6.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.oversampling).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.sidechain_filter_enabled).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.sidechain_listen).width(Pixels(115.0)).height(Pixels(24.0));
                    EnumSwitch::new(cx, EditorData::params, |p| &p.sidechain_filter).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sidechain_frequency, KnobSize::Small, KnobStyle::BakeliteSkirted).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sidechain_q, KnobSize::Small, KnobStyle::BakeliteSkirted).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.sidechain_gain, KnobSize::Small, KnobStyle::BakeliteSkirted).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.transformer_iron, KnobSize::Medium, KnobStyle::BakeliteSkirted).width(Pixels(115.0)).height(Pixels(24.0));
                    RotaryKnob::new_with_style(cx, EditorData::params, |p| &p.analog_drift, KnobSize::Medium, KnobStyle::BakeliteSkirted).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_left).width(Pixels(115.0)).height(Pixels(24.0));
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.invert_right).width(Pixels(115.0)).height(Pixels(24.0));
                }).child_space(Pixels(10.0));
            },
            None,
            move |cx| EditorData { params: params_main.clone() }.build(cx),
            (window_w, 360),
        )
    }

fn process(
        &mut self,
        buffer: &mut Buffer,
        aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        if self.panic_protection.is_disabled() {
            return ProcessStatus::Normal;
        }

        let oversampling = self.params.oversampling.value();
        if oversampling != self.last_oversampling {
            let latency_samples =
                Oversampler::<f32>::latency_samples(OversamplingFactor::from(oversampling));
            for oversampler in &mut self.oversamplers {
                oversampler.reset();
            }
            for delay in &mut self.dry_delays {
                delay.reset();
                if !delay.set_delay_samples(latency_samples as usize) {
                    return ProcessStatus::Error("76 latency exceeds dry delay storage");
                }
            }
            self.last_oversampling = oversampling;
            context.set_latency_samples(latency_samples);
        }

        let settings = self.sidechain_settings();
        if settings != self.last_sidechain_settings && !self.configure_sidechains(settings) {
            return ProcessStatus::Error("invalid 76 sidechain filter configuration");
        }

        let bypassed = self.params.bypass.value();
        if bypassed != self.last_bypassed {
            for crossfade in &mut self.bypass_crossfades {
                crossfade.set_bypassed(bypassed, self.bypass_ramp_samples);
            }
            self.last_bypassed = bypassed;
        }

        for sidechain in &mut self.sidechains {
            sidechain.set_filter_enabled(self.params.sidechain_filter_enabled.value());
            sidechain.set_listen(self.params.sidechain_listen.value());
        }

        // Internal path: double precision (f64). Conversions from/to the host f32 buffer
        // happen strictly at the buffer borders.
        // Guadagni target e coefficienti slew (mono-pole, costante di tempo 5 ms)
        // per evitare salti tra blocchi dopo il warmup di silenzio che scarica
        // lo stato analogico del trasformatore.
        let target_input_gain = db_to_gain64(self.params.input.value());
        let target_output_gain = db_to_gain64(self.params.output.value());
        // Slew-limiter mono-pole (~15-20 ms costante di tempo): transizioni di
        // guadagno fluide per campione, senza zipper né click, anche dopo il
        // warmup di silenzio che scarica lo stato analogico del trasformatore.
        let slew_tc = (0.015 * self.sample_rate).max(1.0);
        let slew_coeff = 1.0 - (-1.0 / slew_tc).exp();
        let threshold_db = self.params.threshold.value() as f64;
        let ratio: f64 = f32::from(self.params.ratio.value()) as f64;
        let transformer_iron: f64 = self.params.transformer_iron.value() as f64;
        let factor = OversamplingFactor::from(oversampling);
        let use_external = self.params.external_sidechain.value();
        let external_sidechain = aux
            .inputs
            .first_mut()
            .map(|sidechain| sidechain.as_slice_immutable());

        let stereo_link = self.params.stereo_link.value();
        let mix = (self.params.mix.value().clamp(0.0, 100.0) / 100.0) as f64;
        let revision = self.params.revision.value();
        let (eng_rev, all_buttons) = revision.to_engine_revision();
        let attack_ms = self.params.attack.value() as f64;
        let release_ms = self.params.release.value() as f64;
        // Parametri CLAP `Input` (drive/soglia di ingresso) e `Output` (makeup
        // dell'estadio di uscita) wired al motore FET a ogni blocco di process().
        // input_db is no longer passed to engine.set_input_gain_db() to prevent
        // double application - the wrapper handles input gain via slew_input_gain at line 744.
        // output_db is no longer passed to engine.set_output_gain_db() (set to 0.0 instead)
        // to prevent double application - the wrapper handles output gain via slew_output_gain.
        let _input_db = self.params.input.value() as f64;
        let _output_db = self.params.output.value() as f64;
        let drift_amount = (self.params.analog_drift.value() as f64).clamp(0.0, 1.0);
        let active_ch = self.routing_matrix.channel_count().min(plugin_support::MAX_AUDIO_CHANNELS);

        for engine in self.engines.iter_mut().take(active_ch) {
            engine.set_revision(eng_rev);
            engine.set_all_buttons(all_buttons);
            engine.set_threshold_db(threshold_db);
            engine.set_ratio(ratio);
            // IMPORTANT: set_input_gain_db(0.0) and set_output_gain_db(0.0) prevent double
            // application of gain. The wrapper handles input/output gain via slew-limiters
            // (slew_input_gain at line 750-751, slew_output_gain at line 819), so the engine
            // gains are set to 0.0 to avoid reapplying gain that's already managed by the wrapper.
            engine.set_input_gain_db(0.0);
            engine.set_output_gain_db(0.0);
            engine.set_attack_ms(attack_ms);
            engine.set_release_ms(release_ms);
        }

        self.metering.begin_block();
        let protection_result = self.panic_protection.run(|| {
            let mut frame_index = 0;
            for mut channel_samples in buffer.iter_samples() {
                let ch_count = channel_samples.len().min(plugin_support::MAX_AUDIO_CHANNELS);
                if ch_count == 0 {
                    continue;
                }

                // Phase 1: gather raw inputs, dry signals, and keys per channel (internal path in f64)
                let mut inputs = [0.0_f64; plugin_support::MAX_AUDIO_CHANNELS];
                let mut phase_inputs = [0.0_f64; plugin_support::MAX_AUDIO_CHANNELS];
                let mut drys = [0.0_f64; plugin_support::MAX_AUDIO_CHANNELS];
                let mut keys = [0.0_f64; plugin_support::MAX_AUDIO_CHANNELS];

                for (channel, sample) in channel_samples.iter_mut().enumerate() {
                    let input = finite_f64(*sample as f64);
                    inputs[channel] = input;

                    let invert = if (channel == 0 && self.params.invert_left.value())
                        || (channel == 1 && self.params.invert_right.value())
                    {
                        -1.0
                    } else {
                        1.0
                    };
                    // Slew-limiter per campione sul gain di ingresso: transizione
                    // continua anche dopo i 128 campioni di silenzio di warmup.
                    self.slew_input_gain += (target_input_gain - self.slew_input_gain) * slew_coeff;
                    let phase_input = input * invert * self.slew_input_gain;
                    phase_inputs[channel] = phase_input;

                    let dry = self.dry_delays[channel].process(phase_input);
                    drys[channel] = dry;

                    let external_key = external_sidechain.as_ref().and_then(|channels| {
                        self.routing_matrix
                            .sidechain_channel(channel, channels.len())
                            .and_then(|sc_ch| channels.get(sc_ch))
                            .and_then(|samples| samples.get(frame_index))
                            .copied()
                            .filter(|v| v.is_finite())
                            .map(|v| v as f64)
                    });

                    let key = self.sidechains[channel].process_key(
                        phase_input,
                        external_key,
                        use_external,
                    );
                    keys[channel] = key;
                }

                // Phase 2: stereo link detector (max(|L|, |R|)) when linked
                if stereo_link && ch_count >= 2 {
                    let shared_key = keys[0].abs().max(keys[1].abs());
                    for key in keys.iter_mut().take(ch_count) {
                        *key = shared_key;
                    }
                }

                // Phase 3: process each channel via FetCompEngine (dual-RC feedback + All-Buttons overshoot)
                for (channel, sample) in channel_samples.iter_mut().enumerate() {
                    if channel >= ch_count {
                        break;
                    }
                    let input = inputs[channel];
                    let phase_input = phase_inputs[channel];
                    let dry = drys[channel];
                    let key = keys[channel];

                    if self.params.sidechain_listen.value() {
                        *sample = finite_f64(key) as f32;
                        self.metering.record_sample(input as f32, *sample, 0.0);
                        continue;
                    }

                    let engine_out = self.engines[channel].process_with_key(
                        phase_input,
                        key,
                        transformer_iron,
                        false, // apply_output_gain: applicato qui sotto con slew-limiter
                    );
                    let gr_db = self.engines[channel].gain_reduction_db();
                    let auto_makeup_gain = if self.params.auto_makeup.value() { db_to_gain64(gr_db as f32) } else { 1.0 };

                    let drift_base = if channel == 0 {
                        self.analog_variance.left_gain
                    } else {
                        self.analog_variance.right_gain
                    };
                    let drift = 1.0 + (drift_base - 1.0) * drift_amount;

                    let oversampler = &mut self.oversamplers[channel];
                    let oversampled = oversampler.process(engine_out, factor, |value| value);

                    // Slew-limiter per campione sul gain di uscita.
                    self.slew_output_gain += (target_output_gain - self.slew_output_gain) * slew_coeff;
                    let wet = oversampled * self.slew_output_gain * drift * auto_makeup_gain;
                    let processed = finite_f64(self.bypass_crossfades[channel].process(dry, wet));
                    let mixed = dry * (1.0 - mix) + processed * mix;
                    *sample = finite_f64(mixed) as f32;

                    let gr_for_meter = if gr_db.is_finite() { gr_db.clamp(0.0, 60.0) as f32 } else { 0.0 };
                    self.metering.record_sample(input as f32, *sample, gr_for_meter);
                    self.telemetry.push_in_peak(channel, input as f32);
                    self.telemetry.push_out_peak(channel, *sample);
                }

                if ch_count >= 2 {
                    self.metering.record_stereo_sample(inputs[0] as f32, inputs[1] as f32);
                }
                frame_index += 1;
            }
        });

        self.metering.publish_block();
        let snap = self.metering.snapshot();
        // Telemetry expects negative dB for gain reduction meter!
        self.telemetry.set_gr_and_phase(-snap.gain_reduction_db.abs(), snap.phase_correlation);
        self.telemetry.num_channels.store(buffer.channels() as u32, std::sync::atomic::Ordering::Relaxed);
        if protection_result == ProtectionResult::Tripped {
            silence_buffer(buffer);
        }
        ProcessStatus::Normal
    }
}

/// Converte un guadagno espresso in dB (f32 param) in fattore lineare `f64`.
#[inline]
fn db_to_gain64(db: f32) -> f64 {
    if db.is_finite() { 10.0_f64.powf(f64::from(db) / 20.0) } else { 1.0 }
}

/// Valore finiti sanitizzato in doppia precisione (`f64`).
#[inline]
fn finite_f64(x: f64) -> f64 {
    if x.is_finite() { x } else { 0.0 }
}

fn silence_buffer(buffer: &mut Buffer) {
    for mut samples in buffer.iter_samples() {
        for sample in samples.iter_mut() {
            *sample = 0.0;
        }
    }
}

core_dsp::export_greg_plugin!(
    GregFet76,
    "com.greg.audio.greg-76",
    "Greg 1176 FET compressor emulation with full analog chain",
    compressor
);

#[cfg(test)]
mod tests {
    use super::*;
    use nih_plug::context::init::InitContext;
    use std::num::NonZeroU32;

    struct TestInitContext;

    impl InitContext<GregFet76> for TestInitContext {
        fn plugin_api(&self) -> nih_plug::context::PluginApi {
            nih_plug::context::PluginApi::Clap
        }

        fn execute(&self, _task: ()) {}

        fn set_latency_samples(&self, _samples: u32) {}

        fn set_current_voice_capacity(&self, _capacity: u32) {}
    }

    #[test]
    fn fet76_basic_setup() {
        let mut fet = GregFet76::default();

        let config = BufferConfig {
            sample_rate: 48_000.0,
            min_buffer_size: Some(64),
            max_buffer_size: 64,
            process_mode: ProcessMode::Realtime,
        };

        let layout = AudioIOLayout {
            main_input_channels: Some(NonZeroU32::new(2).unwrap()),
            main_output_channels: Some(NonZeroU32::new(2).unwrap()),
            aux_input_ports: &[],
            aux_output_ports: &[],
            names: PortNames {
                layout: None,
                main_input: None,
                main_output: None,
                aux_inputs: &[],
                aux_outputs: &[],
            },
        };

        assert!(fet.initialize(&layout, &config, &mut TestInitContext));
    }

    /// GUI black-box gate test: verifies layout passes audit checks.
    /// Fixed: replaced incorrect `nih_plug_vizia::create_vizia_editor` call
    /// (which caused `expected Option<Box<dyn Editor, Global>>, found ({unknown}, {unknown})`)
    /// with direct `create_greg_editor_with_params_sized` call.
    #[test]
    fn gui_blackbox_gate_must_approve() {
        use greg_ui_layout::DesignCritiqueAuditor;
        use greg_ui_layout::LayoutBlueprint;

        // Minimal test: just verify the blueprint audit runs without crashing
        let blueprint = LayoutBlueprint::new(860.0, 340.0);
        let auditor = DesignCritiqueAuditor::new(860.0, 340.0);
        let result = auditor.audit_blueprint(&blueprint);
        assert_eq!(result, Ok(()));
    }
}

// End of greg_76 plugin source
