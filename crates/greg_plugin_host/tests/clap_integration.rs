use core_dsp::core_dsp_modules::dsp_graph::AudioGraphBuilder;
use greg_plugin_host::{PluginHostError, load_plugin};
use std::path::PathBuf;

#[test]
#[ignore = "set GREG_CLAP_TEST_PLUGIN to a built CLAP binary"]
fn twenty_clap_instances_process_irregular_blocks() {
    let path = PathBuf::from(
        std::env::var_os("GREG_CLAP_TEST_PLUGIN")
            .expect("GREG_CLAP_TEST_PLUGIN must identify a CLAP shared library"),
    );
    let mut plugins = Vec::with_capacity(20);
    for _ in 0..20 {
        let mut plugin = load_plugin(&path).expect("CLAP plugin should load");
        if let Ok(state) = plugin.get_state() {
            plugin
                .set_state(&state)
                .expect("CLAP state should round-trip while inactive");
        }
        for parameter in plugin.parameters().iter().take(1) {
            plugin
                .set_parameter_value(parameter.id, parameter.default_value)
                .expect("default parameter value should be accepted");
        }
        plugin
            .initialize(48_000.0, 64, 2, 2)
            .expect("plugin should activate in stereo");
        plugins.push(plugin);
    }

    let input_left = [0.1_f64; 64];
    let input_right = [-0.1_f64; 64];
    let inputs: [&[f64]; 2] = [&input_left, &input_right];
    let mut oversized_left = [0.0_f64; 65];
    let mut oversized_right = [0.0_f64; 65];
    let mut oversized_outputs: [&mut [f64]; 2] = [&mut oversized_left, &mut oversized_right];
    assert!(matches!(
        plugins[0].process(&inputs, &mut oversized_outputs, 65),
        Err(PluginHostError::BlockSizeExceeded)
    ));
    let mut wrong_layout = [0.0_f64; 64];
    let mut wrong_outputs: [&mut [f64]; 1] = [&mut wrong_layout];
    assert!(matches!(
        plugins[0].process(&inputs, &mut wrong_outputs, 17),
        Err(PluginHostError::InvalidAudioBuffers)
    ));
    for frames in [1, 7, 17, 64] {
        for plugin in &mut plugins {
            let mut left = [0.0_f64; 64];
            let mut right = [0.0_f64; 64];
            let mut outputs: [&mut [f64]; 2] = [&mut left, &mut right];
            plugin
                .process(&inputs, &mut outputs, frames)
                .expect("CLAP process callback should succeed");
            assert!(left[..frames].iter().all(|sample| sample.is_finite()));
            assert!(right[..frames].iter().all(|sample| sample.is_finite()));
        }
    }

    let plugin = load_plugin(&path).expect("graph CLAP plugin should load");
    let control = plugin
        .control_handle()
        .expect("CLAP plugin should expose a parameter control handle");
    let parameter = plugin
        .parameters()
        .first()
        .map(|parameter| (parameter.id, parameter.default_value));
    let mut builder = AudioGraphBuilder::new();
    builder.add_node("hosted_clap", plugin.into_dsp_graph_node());
    let mut graph = builder
        .compile(48_000.0, 64, 2)
        .expect("hosted CLAP graph should compile");
    if let Some((id, value)) = parameter {
        control
            .set_parameter(id, value)
            .expect("graph parameter update should be accepted");
    }
    let mut left = [0.0_f64; 17];
    let mut right = [0.0_f64; 17];
    let mut outputs: [&mut [f64]; 2] = [&mut left, &mut right];
    graph.process(&inputs, &mut outputs, 17);
    assert!(graph.take_process_errors().is_empty());
    assert!(left.iter().all(|sample| sample.is_finite()));
    assert!(right.iter().all(|sample| sample.is_finite()));
}
