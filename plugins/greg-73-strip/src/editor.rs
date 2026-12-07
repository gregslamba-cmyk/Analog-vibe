use std::sync::Arc;

use greg_gui_core::prelude::*;
use greg_gui_core::{GuiTelemetry, KnobSize, ParamDef, create_greg_editor_with_params};
use nih_plug::prelude::Editor;

use crate::params::StripParams;

#[derive(Clone, Lens)]
struct EditorData {
    params: Arc<StripParams>,
}

impl Model for EditorData {}

pub(crate) fn create_editor(
    params: Arc<StripParams>,
    telemetry: Arc<GuiTelemetry>,
) -> Option<Box<dyn Editor>> {
    let params_main = params.clone();
    let param_defs: &'static [ParamDef] = greg_gui_core::greg_static_params!(vec![
        ParamDef::knob(
            "Input Gain",
            Box::new(|cx| {
                RotaryKnob::new(
                    cx,
                    EditorData::params,
                    |p| &p.input_gain_db,
                    KnobSize::Large,
                );
            }),
        ),
        ParamDef::knob(
            "Low Gain",
            Box::new(|cx| {
                RotaryKnob::new(cx, EditorData::params, |p| &p.low_gain_db, KnobSize::Medium);
            }),
        ),
        ParamDef::knob(
            "Mid Gain",
            Box::new(|cx| {
                RotaryKnob::new(cx, EditorData::params, |p| &p.mid_gain_db, KnobSize::Medium);
            }),
        ),
        ParamDef::knob(
            "High Gain",
            Box::new(|cx| {
                RotaryKnob::new(
                    cx,
                    EditorData::params,
                    |p| &p.high_gain_db,
                    KnobSize::Medium,
                );
            }),
        ),
        ParamDef::knob(
            "Threshold",
            Box::new(|cx| {
                RotaryKnob::new(
                    cx,
                    EditorData::params,
                    |p| &p.threshold_db,
                    KnobSize::Medium,
                );
            }),
        ),
        ParamDef::knob(
            "Ratio",
            Box::new(|cx| {
                RotaryKnob::new(cx, EditorData::params, |p| &p.ratio, KnobSize::Medium);
            }),
        ),
        ParamDef::knob(
            "Output Volume",
            Box::new(|cx| {
                RotaryKnob::new(
                    cx,
                    EditorData::params,
                    |p| &p.output_gain_db,
                    KnobSize::Large,
                );
            }),
        ),
        ParamDef::knob(
            "Mix",
            Box::new(|cx| {
                RotaryKnob::new(cx, EditorData::params, |p| &p.mix, KnobSize::Medium);
            }),
        ),
    ]);

    create_greg_editor_with_params(
        "Greg 1073 Strip",
        telemetry,
        move |cx| {
            VStack::new(cx, |cx| {
                Label::new(cx, "Revision").font_size(10.0).hoverable(false);
                EnumSwitch::new(cx, EditorData::params, |p| &p.revision);
                Label::new(cx, "Bypass").font_size(10.0).hoverable(false);
                ToggleSwitch::new(cx, EditorData::params, |p| &p.bypass);
            })
            .child_space(Pixels(8.0));
        },
        move |cx| {
            VStack::new(cx, |cx| {
                HStack::new(cx, |cx| {
                    EnumSwitch::new(cx, EditorData::params, |p| &p.hpf_frequency);
                    EnumSwitch::new(cx, EditorData::params, |p| &p.low_frequency);
                    EnumSwitch::new(cx, EditorData::params, |p| &p.mid_frequency);
                })
                .child_space(Pixels(8.0));
                HStack::new(cx, |cx| {
                    RotaryKnob::new(
                        cx,
                        EditorData::params,
                        |p| &p.preamp_drive,
                        KnobSize::Medium,
                    );
                    RotaryKnob::new(
                        cx,
                        EditorData::params,
                        |p| &p.preamp_output_db,
                        KnobSize::Medium,
                    );
                    RotaryKnob::new(cx, EditorData::params, |p| &p.mid_q, KnobSize::Medium);
                    RotaryKnob::new(cx, EditorData::params, |p| &p.attack_ms, KnobSize::Medium);
                    RotaryKnob::new(cx, EditorData::params, |p| &p.release_ms, KnobSize::Medium);
                })
                .child_space(Pixels(8.0));
                HStack::new(cx, |cx| {
                    RotaryKnob::new(
                        cx,
                        EditorData::params,
                        |p| &p.compressor_drive,
                        KnobSize::Medium,
                    );
                    RotaryKnob::new(cx, EditorData::params, |p| &p.iron_amount, KnobSize::Medium);
                    RotaryKnob::new(cx, EditorData::params, |p| &p.pan, KnobSize::Medium);
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.external_sidechain);
                    ToggleSwitch::new(cx, EditorData::params, |p| &p.sidechain_listen);
                    RotaryKnob::new(
                        cx,
                        EditorData::params,
                        |p| &p.sidechain_hpf_hz,
                        KnobSize::Medium,
                    );
                    EnumSwitch::new(cx, EditorData::params, |p| &p.channel_setup);
                })
                .child_space(Pixels(8.0));
            })
            .child_space(Pixels(8.0));
        },
        Some(param_defs),
        move |cx| {
            EditorData {
                params: params_main.clone(),
            }
            .build(cx)
        },
    )
}
