use core_dsp::core_dsp_modules::console_output_color::{ColorMode, ConsoleOutputColorParams};
use greg_73_comp_engine::CompressorParameters;
use greg_73_eq_engine::{EqParameters, EqRevision};
use greg_73_gain_engine::PreampRevision;
use greg_73_strip_engine::ChannelStripParameters;
use nih_plug::prelude::*;
use plugin_support::multichannel::ChannelSetup;

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy, Default)]
pub(crate) enum StripRevision {
    #[id = "rev_73"]
    #[name = "Rev 73"]
    #[default]
    Rev73,
    #[id = "rev_81"]
    #[name = "Rev 81"]
    Rev81,
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy, Default)]
pub(crate) enum HighPassFrequency {
    #[id = "off"]
    #[name = "Off"]
    #[default]
    Off,
    #[id = "50_hz"]
    #[name = "50 Hz"]
    Hz50,
    #[id = "80_hz"]
    #[name = "80 Hz"]
    Hz80,
    #[id = "160_hz"]
    #[name = "160 Hz"]
    Hz160,
    #[id = "300_hz"]
    #[name = "300 Hz"]
    Hz300,
}

impl HighPassFrequency {
    fn frequency_hz(self) -> f64 {
        match self {
            Self::Off => 0.0,
            Self::Hz50 => 50.0,
            Self::Hz80 => 80.0,
            Self::Hz160 => 160.0,
            Self::Hz300 => 300.0,
        }
    }
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy, Default)]
pub(crate) enum LowFrequency {
    #[id = "35_hz"]
    #[name = "35 Hz"]
    Hz35,
    #[id = "60_hz"]
    #[name = "60 Hz"]
    Hz60,
    #[id = "110_hz"]
    #[name = "110 Hz"]
    #[default]
    Hz110,
    #[id = "220_hz"]
    #[name = "220 Hz"]
    Hz220,
}

impl LowFrequency {
    fn frequency_hz(self) -> f64 {
        match self {
            Self::Hz35 => 35.0,
            Self::Hz60 => 60.0,
            Self::Hz110 => 110.0,
            Self::Hz220 => 220.0,
        }
    }
}

#[derive(Enum, Debug, PartialEq, Eq, Clone, Copy, Default)]
pub(crate) enum MidFrequency {
    #[id = "360_hz"]
    #[name = "360 Hz"]
    Hz360,
    #[id = "700_hz"]
    #[name = "700 Hz"]
    #[default]
    Hz700,
    #[id = "1600_hz"]
    #[name = "1.6 kHz"]
    Hz1600,
    #[id = "3200_hz"]
    #[name = "3.2 kHz"]
    Hz3200,
    #[id = "4800_hz"]
    #[name = "4.8 kHz"]
    Hz4800,
    #[id = "7200_hz"]
    #[name = "7.2 kHz"]
    Hz7200,
}

impl MidFrequency {
    fn frequency_hz(self) -> f64 {
        match self {
            Self::Hz360 => 360.0,
            Self::Hz700 => 700.0,
            Self::Hz1600 => 1_600.0,
            Self::Hz3200 => 3_200.0,
            Self::Hz4800 => 4_800.0,
            Self::Hz7200 => 7_200.0,
        }
    }
}

#[derive(Params)]
pub(crate) struct StripParams {
    #[id = "bypass"]
    pub bypass: BoolParam,
    #[id = "revision"]
    pub revision: EnumParam<StripRevision>,
    #[id = "input_gain_db"]
    pub input_gain_db: FloatParam,
    #[id = "preamp_drive"]
    pub preamp_drive: FloatParam,
    #[id = "preamp_output_db"]
    pub preamp_output_db: FloatParam,
    #[id = "hpf_frequency"]
    pub hpf_frequency: EnumParam<HighPassFrequency>,
    #[id = "low_frequency"]
    pub low_frequency: EnumParam<LowFrequency>,
    #[id = "low_gain_db"]
    pub low_gain_db: FloatParam,
    #[id = "mid_frequency"]
    pub mid_frequency: EnumParam<MidFrequency>,
    #[id = "mid_gain_db"]
    pub mid_gain_db: FloatParam,
    #[id = "mid_q"]
    pub mid_q: FloatParam,
    #[id = "high_gain_db"]
    pub high_gain_db: FloatParam,
    #[id = "threshold_db"]
    pub threshold_db: FloatParam,
    #[id = "ratio"]
    pub ratio: FloatParam,
    #[id = "attack_ms"]
    pub attack_ms: FloatParam,
    #[id = "release_ms"]
    pub release_ms: FloatParam,
    #[id = "compressor_drive"]
    pub compressor_drive: FloatParam,
    #[id = "stereo_link"]
    pub stereo_link: BoolParam,
    #[id = "external_sidechain"]
    pub external_sidechain: BoolParam,
    #[id = "sidechain_listen"]
    pub sidechain_listen: BoolParam,
    #[id = "sidechain_hpf_hz"]
    pub sidechain_hpf_hz: FloatParam,
    #[id = "output_gain_db"]
    pub output_gain_db: FloatParam,
    #[id = "iron_amount"]
    pub iron_amount: FloatParam,
    #[id = "pan"]
    pub pan: FloatParam,
    #[id = "mix"]
    pub mix: FloatParam,
    #[id = "channel_setup"]
    pub channel_setup: EnumParam<ChannelSetup>,
}

impl Default for StripParams {
    fn default() -> Self {
        Self {
            bypass: BoolParam::new("Bypass", false),
            revision: EnumParam::new("Revision", StripRevision::Rev73),
            input_gain_db: FloatParam::new(
                "Input Gain",
                0.0,
                FloatRange::Linear {
                    min: -24.0,
                    max: 24.0,
                },
            )
            .with_unit(" dB"),
            preamp_drive: FloatParam::new(
                "Preamp Drive",
                1.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 16.0,
                },
            ),
            preamp_output_db: FloatParam::new(
                "Preamp Output",
                0.0,
                FloatRange::Linear {
                    min: -12.0,
                    max: 12.0,
                },
            )
            .with_unit(" dB"),
            hpf_frequency: EnumParam::new("HPF", HighPassFrequency::Off),
            low_frequency: EnumParam::new("Low Frequency", LowFrequency::Hz110),
            low_gain_db: FloatParam::new(
                "Low Gain",
                0.0,
                FloatRange::Linear {
                    min: -16.0,
                    max: 16.0,
                },
            )
            .with_unit(" dB"),
            mid_frequency: EnumParam::new("Mid Frequency", MidFrequency::Hz700),
            mid_gain_db: FloatParam::new(
                "Mid Gain",
                0.0,
                FloatRange::Linear {
                    min: -18.0,
                    max: 18.0,
                },
            )
            .with_unit(" dB"),
            mid_q: FloatParam::new("Mid Q", 1.0, FloatRange::Linear { min: 0.2, max: 4.0 }),
            high_gain_db: FloatParam::new(
                "High Gain",
                0.0,
                FloatRange::Linear {
                    min: -16.0,
                    max: 16.0,
                },
            )
            .with_unit(" dB"),
            threshold_db: FloatParam::new(
                "Threshold",
                -20.0,
                FloatRange::Linear {
                    min: -40.0,
                    max: 0.0,
                },
            )
            .with_unit(" dB"),
            ratio: FloatParam::new(
                "Ratio",
                4.0,
                FloatRange::Linear {
                    min: 1.0,
                    max: 20.0,
                },
            ),
            attack_ms: FloatParam::new(
                "Attack",
                5.0,
                FloatRange::Linear {
                    min: 0.1,
                    max: 100.0,
                },
            )
            .with_unit(" ms"),
            release_ms: FloatParam::new(
                "Release",
                100.0,
                FloatRange::Linear {
                    min: 10.0,
                    max: 2_000.0,
                },
            )
            .with_unit(" ms"),
            compressor_drive: FloatParam::new(
                "Compressor Drive",
                1.0,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            ),
            stereo_link: BoolParam::new("Stereo Link", false),
            external_sidechain: BoolParam::new("External Sidechain", false),
            sidechain_listen: BoolParam::new("Sidechain Listen", false),
            sidechain_hpf_hz: FloatParam::new(
                "SC HPF",
                80.0,
                FloatRange::Linear {
                    min: 20.0,
                    max: 500.0,
                },
            )
            .with_unit(" Hz"),
            output_gain_db: FloatParam::new(
                "Output Volume",
                0.0,
                FloatRange::Linear {
                    min: -24.0,
                    max: 24.0,
                },
            )
            .with_unit(" dB")
            .with_smoother(SmoothingStyle::Linear(5.0)),
            iron_amount: FloatParam::new("Iron", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 }),
            pan: FloatParam::new(
                "Pan",
                0.0,
                FloatRange::Linear {
                    min: -1.0,
                    max: 1.0,
                },
            ),
            mix: FloatParam::new("Mix", 1.0, FloatRange::Linear { min: 0.0, max: 1.0 }),
            channel_setup: EnumParam::new("Channel Setup", ChannelSetup::Auto),
        }
    }
}

impl StripParams {
    pub(crate) fn engine_parameters(&self) -> ChannelStripParameters {
        let revision = self.revision.value();
        ChannelStripParameters {
            preamp_revision: match revision {
                StripRevision::Rev73 => PreampRevision::Rev73,
                StripRevision::Rev81 => PreampRevision::Rev81,
            },
            preamp_gain_db: self.input_gain_db.value() as f64,
            preamp_drive: self.preamp_drive.value() as f64,
            preamp_output_level_db: self.preamp_output_db.value() as f64,
            eq: EqParameters {
                revision: match revision {
                    StripRevision::Rev73 => EqRevision::Rev73,
                    StripRevision::Rev81 => EqRevision::Rev81,
                },
                hpf_freq_hz: self.hpf_frequency.value().frequency_hz(),
                low_freq_hz: self.low_frequency.value().frequency_hz(),
                low_gain_db: self.low_gain_db.value() as f64,
                mid_freq_hz: self.mid_frequency.value().frequency_hz(),
                mid_gain_db: self.mid_gain_db.value() as f64,
                mid_q: self.mid_q.value() as f64,
                high_gain_db: self.high_gain_db.value() as f64,
            },
            compressor: CompressorParameters {
                threshold_db: self.threshold_db.value() as f64,
                ratio: self.ratio.value() as f64,
                attack_ms: self.attack_ms.value() as f64,
                release_ms: self.release_ms.value() as f64,
                sidechain_hpf_hz: self.sidechain_hpf_hz.value() as f64,
                vca_drive: self.compressor_drive.value() as f64,
            },
            output_color: {
                let amount = self.iron_amount.value() as f64;
                ConsoleOutputColorParams {
                    mode: if amount > 0.0 {
                        ColorMode::Transformer
                    } else {
                        ColorMode::Linear
                    },
                    drive_db: amount * 8.0,
                    hysteresis: amount * 0.8,
                    bass_weight: 0.0,
                    output_floor_db: -120.0,
                    output_drive_db: 0.0,
                    output_trim_db: 0.0,
                }
            },
        }
    }
}
