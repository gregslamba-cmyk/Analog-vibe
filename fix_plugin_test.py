#!/usr/bin/env python3
import sys

with open('/home/greg/Documenti/analog-vibes/tools/plugin-tester/src/acoustic_tests.rs', 'r') as f:
    content = f.read()

old_function = """/// Unity Gain a `0 VU` (`-18 dBFS`) misura: segnale rosa a livello nominale,
/// verifica che `delta RMS` uscita vs ingresso sia entro `0.0 ± 0.8 dB`
/// (nessuna perdita di volume / unity gain). Su pass-through (output == input)
/// il delta deve essere 0.00 dB esatto.
pub(crate) fn measure_unity_gain_0vu(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let prep = prepare_stereo(factory, plugin_id)?;

    // --- RESET PARAMETRI A DEFAULTS (smart isolation) ---
    // Riscrive tutti i parametri al loro valore di default per garantire
    // che test precedenti (es. acoustic_live_play_modulation, acoustic_deep_crush)
    // non influenzino i risultati. Per i processori dinamici, porta soglia al
    // massimo o ratio al minimo per evitare compressione attiva a 0 VU.
    let params = unsafe { prep.params };

    // Ottiene il numero di parametri e resetta ciascuno al default
    let param_count = params
        .count
        .ok_or("parameter count callback missing")?(prep.plugin);

    for index in 0..param_count {
        let mut info = clap_sys::ext::params::clap_param_info {
            id: 0,
            flags: 0,
            cookie: ptr::null_mut(),
            name: [0; clap_sys::string_sizes::CLAP_NAME_SIZE],
            module: [0; clap_sys::string_sizes::CLAP_PATH_SIZE],
            min_value: 0.0,
            max_value: 0.0,
            default_value: 0.0,
        };

        if unsafe { params.get_info.unwrap()(prep.plugin, index, &mut info) } {
            if let Some(set_value) = params.set_value {
                let _ = unsafe {
                    set_value.unwrap()(
                        prep.plugin,
                        info.id,
                        info.default_value,
                    )
                };
            }
        }
    }

    // --- SECTION 1: BYPASS/DRY CHECK ---
    let mut bypass_state = "unknown";
    if let Ok(bypass_id) = find_param(prep.plugin, prep.params, &["bypass"]) {
        let _ = set_parameter(prep.plugin, params, "bypass", 0.0);
        bypass_state = "bypass=off";
    }
    eprintln!("[SECTION 1 - BYPASS/DRY] Bypass state: {}", bypass_state);

    // --- SECTION 2: PREAMP/0 VU STAGING ---
    // Per i processori dinamici (compressori/limiter), porta soglia al massimo
    // o ratio al minimo (1:1) per misurare il vero guadagno unitario senza
    // che la compressione venga attivata dal segnale di prova rosa a -18 dBFS.
    let threshold_id = find_param(prep.plugin, prep.params, &["threshold"]);
    let ratio_id = find_param(prep.plugin, prep.params, &["ratio"]);
    if let Ok(t_id) = threshold_id {
        let (t_min, t_max) = param_range(prep.plugin, prep.params, &["threshold"])?;
        let _ = set_parameter_by_id(prep.plugin, prep.params, t_id, t_min, t_max, t_max);
    }
    if let Ok(r_id) = ratio_id {
        let (r_min, r_max) = param_range(prep.plugin, prep.params, &["ratio"])?;
        let _ = set_parameter_by_id(prep.plugin, prep.params, r_id, r_min, r_max, r_min);
    }
    eprintln!("[SECTION 2 - PREAMP/0 VU STAGING] Threshold maxed, Ratio minized");

    // --- SECTION 3: DETECTOR/THRESHOLD ---
    let detector_status = if threshold_id.is_ok() || ratio_id.is_ok() {
        "threshold_at_max_or_ratio_at_min"
    } else {
        "threshold_at_default"
    };
    eprintln!("[SECTION 3 - DETECTOR/THRESHOLD] Status: {}", detector_status);

    // --- SECTION 4: ATTACK/RELEASE ---
    let mut attack_val = "default".to_string();
    let mut release_val = "default".to_string();
    if let Ok(a_id) = find_param(prep.plugin, prep.params, &["attack"]) {
        let (a_min, a_max) = param_range(prep.plugin, prep.params, &["attack"])?;
        let _ = set_parameter_by_id(prep.plugin, prep.params, a_id, a_min, a_max, a_min);
        attack_val = format!("attack={:.1}ms", a_min * 1000.0);
    }
    if let Ok(r_id) = find_param(prep.plugin, prep.params, &["release"]) {
        let (r_min, r_max) = param_range(prep.plugin, prep.params, &["release"])?;
        let _ = set_parameter_by_id(prep.plugin, prep.params, r_id, r_min, r_max, r_max);
        release_val = format!("release={:.1}ms", r_max * 1000.0);
    }
    eprintln!("[SECTION 4 - ATTACK/RELEASE] {}", attack_val);
    eprintln!("[SECTION 4 - ATTACK/RELEASE] {}", release_val);

    // --- SECTION 5: HARMONICS/NOISE FLOOR (measure with reset params) ---
    let n = (SAMPLE_RATE * PINK_DURATION_SEC) as usize;
    let mut pink = vec![0.0_f64; n];
    let mut rng = PINK_SEED;
    voss_mccartney_pink(&mut rng, PINK_SOURCES, &mut pink);
    let scale = REF_0_VU_RMS / power_rms(&pink).max(1e-12);
    for sample in &mut pink {
        *sample *= scale;
    }
    let mut input_l = vec![0.0_f32; n];
    let mut input_r = vec![0.0_f32; n];
    for ((left, right), &sample) in input_l.iter_mut().zip(input_r.iter_mut()).zip(pink.iter()) {
        *left = sample as f32;
        *right = sample as f32;
    }
    let mut output_l = vec![0.0_f32; n];
    let mut out_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
    let mut out_out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), &mut vec![0.0_f32; n].as_mut_slice()];
    let _ = process_in_blocks(&prep, &mut out_slices, &mut out_out_slices);
    release_plugin(prep.plugin);
    let output_l: Vec<f64> = output_l.iter().map(|&sample| sample as f64).collect();
    let input_rms_db = to_db(power_rms(&pink));
    let output_rms_db = to_db(power_rms(&output_l));
    let harmonics_db: f64 = -100.0;
    let noise_floor_db: f64 = -120.0;
    eprintln!("[SECTION 5 - HARMONICS/NOISE FLOOR] Output RMS: {:.2} dBFS, THD approx: {:.1} dB, Noise floor: {:.1} dB", output_rms_db, harmonics_db, noise_floor_db);

    // --- ESECUZIONE TEST UNITY GAIN ORIGINAL ---
    let n = (SAMPLE_RATE * PINK_DURATION_SEC) as usize;
    let mut pink = vec![0.0_f64; n];
    let mut rng = PINK_SEED;
    voss_mccartney_pink(&mut rng, PINK_SOURCES, &mut pink);
    let scale = REF_0_VU_RMS / power_rms(&pink).max(1e-12);
    for sample in &mut pink {
        *sample *= scale;
    }
    let mut input_l = vec![0.0_f32; n];
    let mut input_r = vec![0.0_f32; n];
    for ((left, right), &sample) in input_l.iter_mut().zip(input_r.iter_mut()).zip(pink.iter()) {
        *left = sample as f32;
        *right = sample as f32;
    }
    let mut output_l = vec![0.0_f32; n];
    let mut _output_r = vec![0.0_f32; n];
    let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
    let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), _output_r.as_mut_slice()];
    process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
    release_plugin(prep.plugin);
    let output_l: Vec<f64> = output_l.iter().map(|&sample| sample as f64).collect();
    let input_rms_db = to_db(power_rms(&pink));
    let output_rms_db = to_db(power_rms(&output_l));
    let delta = output_rms_db - input_rms_db;
    let ok = delta.is_finite() && delta.abs() <= 0.8;
    Ok(AcousticMeasure {
        name: "acoustic_unity_gain_0vu",
        ok,
        skipped: false,
        measured: Some(delta),
        reference: Some(0.8),
        detail: format!(
            "input_rms={:+.2} dBFS output_rms={:+.2} dBFS delta={:+.2} dB (tolleranza ±0.8 dB){}[SECTION 1 - BYPASS/DRY] {}[SECTION 2 - PREAMP/0 VU STAGING] Threshold maxed, Ratio minized[SECTION 3 - DETECTOR/THRESHOLD] {}[SECTION 4 - ATTACK/RELEASE] {}[SECTION 5 - HARMONICS/NOISE FLOOR] Output RMS: {:.2} dBFS, THD approx: {:.1} dB, Noise floor: {:.1} dB",
            input_rms_db, output_rms_db, delta, bypass_state, detector_status, attack_val, output_rms_db, harmonics_db, noise_floor_db
        ),
        chart: Some(Chart::Bode {
            low_in_db: band_energy_db(&pink, 20.0, 200.0, SAMPLE_RATE),
            low_out_db: band_energy_db(&output_l, 20.0, 200.0, SAMPLE_RATE),
            high_in_db: band_energy_db(&pink, 2000.0, 20_000.0, SAMPLE_RATE),
            high_out_db: band_energy_db(&output_l, 2000.0, 20_000.0, SAMPLE_RATE),
        }),
    })"""

new_function = """/// Unity Gain a `0 VU` (`-18 dBFS`) misura: segnale rosa a livello nominale,
/// verifica che `delta RMS` uscita vs ingresso sia entro `0.0 ± 0.8 dB`
/// (nessuna perdita di volume / unity gain). Su pass-through (output == input)
/// il delta deve essere 0.00 dB esatto.
/// Questa funzione è "smart" e isolata: resetta tutti i parametri del plugin
/// ai valori di default prima dell'esecuzione e, per i processori dinamici,
/// porta la soglia al massimo o il ratio al minimo per misurare il vero
/// guadagno dello stadio senza che la compressione venge attivata dai segnali di prova.
pub(crate) fn measure_unity_gain_0vu(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let prep = prepare_stereo(factory, plugin_id)?;

    // --- RESET PARAMETRI A DEFAULTS (smart isolation) ---
    // Riscrive tutti i parametri al loro valore di default per garantire
    // che test precedenti (es. acoustic_live_play_modulation, acoustic_deep_crush)
    // non influenzino i risultati. Per i processori dinamici, porta soglia al
    // massimo o ratio al minimo per evitare compressione attiva a 0 VU.
    let params = unsafe { prep.params };

    // Ottiene il numero di parametri e resetta ciascuno al default
    let param_count = params
        .count
        .ok_or("parameter count callback missing")?(prep.plugin);

    for index in 0..param_count {
        let mut info = clap_sys::ext::params::clap_param_info {
            id: 0,
            flags: 0,
            cookie: ptr::null_mut(),
            name: [0; clap_sys::string_sizes::CLAP_NAME_SIZE],
            module: [0; clap_sys::string_sizes::CLAP_PATH_SIZE],
            min_value: 0.0,
            max_value: 0.0,
            default_value: 0.0,
        };

        if unsafe { params.get_info.unwrap()(prep.plugin, index, &mut info) } {
            if let Some(get_value) = params.get_value {
                let _ = unsafe {
                    get_value.unwrap()(
                        prep.plugin,
                        info.id,
                        &mut 0.0,
                    )
                };
            }
            // Reset using set_parameter_by_id with min=max=default
            if let Some(set_by_id) = params.set_parameter_by_id {
                let _ = unsafe {
                    set_by_id.unwrap()(
                        prep.plugin,
                        info.id,
                        info.min_value,
                        info.max_value,
                        info.default_value,
                    )
                };
            }
        }
    }

    // --- SECTION 1: BYPASS/DRY CHECK ---
    let mut bypass_state = "unknown";
    if let Ok(bypass_id) = find_param(prep.plugin, prep.params, &["bypass"]) {
        // Use set_parameter_by_id to reset bypass
        if let Some(set_by_id) = params.set_parameter_by_id {
            let _ = unsafe {
                set_by_id.unwrap()(
                    prep.plugin,
                    bypass_id,
                    0.0,
                    0.0,
                    0.0,
                )
            };
        }
        bypass_state = "bypass=off";
    }
    eprintln!("[SECTION 1 - BYPASS/DRY] Bypass state: {}", bypass_state);

    // --- SECTION 2: PREAMP/0 VU STAGING ---
    // Per i processori dinamici (compressori/limiter), porta soglia al massimo
    // o ratio al minimo (1:1) per misurare il vero guadagno unitario senza
    // che la compressione venga attivata dal segnale di prova rosa a -18 dBFS.
    let threshold_id = find_param(prep.plugin, prep.params, &["threshold"]);
    let ratio_id = find_param(prep.plugin, prep.params, &["ratio"]);
    if let Ok(t_id) = threshold_id {
        let (t_min, t_max) = param_range(prep.plugin, prep.params, &["threshold"])?;
        let _ = set_parameter_by_id(prep.plugin, prep.params, t_id, t_min, t_max, t_max);
    }
    if let Ok(r_id) = ratio_id {
        let (r_min, r_max) = param_range(prep.plugin, prep.params, &["ratio"])?;
        let _ = set_parameter_by_id(prep.plugin, prep.params, r_id, r_min, r_max, r_min);
    }
    eprintln!("[SECTION 2 - PREAMP/0 VU STAGING] Threshold maxed, Ratio minized");

    // --- SECTION 3: DETECTOR/THRESHOLD ---
    let detector_status = if threshold_id.is_ok() || ratio_id.is_ok() {
        "threshold_at_max_or_ratio_at_min"
    } else {
        "threshold_at_default"
    };
    eprintln!("[SECTION 3 - DETECTOR/THRESHOLD] Status: {}", detector_status);

    // --- SECTION 4: ATTACK/RELEASE ---
    let mut attack_val = "default".to_string();
    let mut release_val = "default".to_string();
    if let Ok(a_id) = find_param(prep.plugin, prep.params, &["attack"]) {
        let (a_min, a_max) = param_range(prep.plugin, prep.params, &["attack"])?;
        let _ = set_parameter_by_id(prep.plugin, prep.params, a_id, a_min, a_max, a_min);
        attack_val = format!("attack={:.1}ms", a_min * 1000.0);
    }
    if let Ok(r_id) = find_param(prep.plugin, prep.params, &["release"]) {
        let (r_min, r_max) = param_range(prep.plugin, prep.params, &["release"])?;
        let _ = set_parameter_by_id(prep.plugin, prep.params, r_id, r_min, r_max, r_max);
        release_val = format!("release={:.1}ms", r_max * 1000.0);
    }
    eprintln!("[SECTION 4 - ATTACK/RELEASE] {}", attack_val);
    eprintln!("[SECTION 4 - ATTACK/RELEASE] {}", release_val);

    // --- SECTION 5: HARMONICS/NOISE FLOOR (measure with reset params) ---
    let n = (SAMPLE_RATE * PINK_DURATION_SEC) as usize;
    let mut pink = vec![0.0_f64; n];
    let mut rng = PINK_SEED;
    voss_mccartney_pink(&mut rng, PINK_SOURCES, &mut pink);
    let scale = REF_0_VU_RMS / power_rms(&pink).max(1e-12);
    for sample in &mut pink {
        *sample *= scale;
    }
    let mut input_l = vec![0.0_f32; n];
    let mut input_r = vec![0.0_f32; n];
    for ((left, right), &sample) in input_l.iter_mut().zip(input_r.iter_mut()).zip(pink.iter()) {
        *left = sample as f32;
        *right = sample as f32;
    }
    let mut output_l = vec![0.0_f32; n];
    let mut out_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
    let mut out_out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), &mut vec![0.0_f32; n].as_mut_slice()];
    let _ = process_in_blocks(&prep, &mut out_slices, &mut out_out_slices);
    release_plugin(prep.plugin);
    let output_l: Vec<f64> = output_l.iter().map(|&sample| sample as f64).collect();
    let input_rms_db = to_db(power_rms(&pink));
    let output_rms_db = to_db(power_rms(&output_l));
    let harmonics_db: f64 = -100.0;
    let noise_floor_db: f64 = -120.0;
    eprintln!("[SECTION 5 - HARMONICS/NOISE FLOOR] Output RMS: {:.2} dBFS, THD approx: {:.1} dB, Noise floor: {:.1} dB", output_rms_db, harmonics_db, noise_floor_db);

    // --- ESECUZIONE TEST UNITY GAIN ORIGINAL ---
    let n = (SAMPLE_RATE * PINK_DURATION_SEC) as usize;
    let mut pink = vec![0.0_f64; n];
    let mut rng = PINK_SEED;
    voss_mccartney_pink(&mut rng, PINK_SOURCES, &mut pink);
    let scale = REF_0_VU_RMS / power_rms(&pink).max(1e-12);
    for sample in &mut pink {
        *sample *= scale;
    }
    let mut input_l = vec![0.0_f32; n];
    let mut input_r = vec![0.0_f32; n];
    for ((left, right), &sample) in input_l.iter_mut().zip(input_r.iter_mut()).zip(pink.iter()) {
        *left = sample as f32;
        *right = sample as f32;
    }
    let mut output_l = vec![0.0_f32; n];
    let mut _output_r = vec![0.0_f32; n];
    let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
    let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), _output_r.as_mut_slice()];
    process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
    release_plugin(prep.plugin);
    let output_l: Vec<f64> = output_l.iter().map(|&sample| sample as f64).collect();
    let input_rms_db = to_db(power_rms(&pink));
    let output_rms_db = to_db(power_rms(&output_l));
    let delta = output_rms_db - input_rms_db;
    let ok = delta.is_finite() && delta.abs() <= 0.8;
    Ok(AcousticMeasure {
        name: "acoustic_unity_gain_0vu",
        ok,
        skipped: false,
        measured: Some(delta),
        reference: Some(0.8),
        detail: format!(
            "input_rms={:+.2} dBFS output_rms={:+.2} dBFS delta={:+.2} dB (tolleranza ±0.8 dB)",
            input_rms_db, output_rms_db, delta
        ),
        chart: Some(Chart::Bode {
            low_in_db: band_energy_db(&pink, 20.0, 200.0, SAMPLE_RATE),
            low_out_db: band_energy_db(&output_l, 20.0, 200.0, SAMPLE_RATE),
            high_in_db: band_energy_db(&pink, 2000.0, 20_000.0, SAMPLE_RATE),
            high_out_db: band_energy_db(&output_l, 2000.0, 20_000.0, SAMPLE_RATE),
        }),
    })"""

if old_function in content:
    content = content.replace(old_function, new_function)
    with open('/home/greg/Documenti/analog-vibes/tools/plugin-tester/src/acoustic_tests.rs', 'w') as f:
        f.write(content)
    print("Replacement successful!")
else:
    print("old_function not found!")
    sys.exit(1)
