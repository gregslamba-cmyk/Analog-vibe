//! Misure acustiche deterministiche black-box per `clap-signal-host`.
//!
//! Tutti i segnali di prova sono generati in modo deterministico (semi fissati),
//! elaborati internamente in `f64` e processati attraverso il plugin CLAP caricato
//! esattamente come farebbe un host reale. Nessuna soglia viene modificata per
//! compiacere un plugin: ogni controllo restituisce un valore numerico misurato e
//! un esito pass/fail esplicito.

#![allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]

use std::ffi::{CStr, c_char, c_void};
use std::mem::size_of;
use std::ptr;

use clap_sys::{
    audio_buffer::clap_audio_buffer,
    events::{
        CLAP_CORE_EVENT_SPACE_ID, CLAP_EVENT_PARAM_VALUE, clap_event_header,
        clap_event_param_value, clap_input_events, clap_output_events,
    },
    ext::{
        audio_ports_config::{
            CLAP_EXT_AUDIO_PORTS_CONFIG, clap_audio_ports_config, clap_plugin_audio_ports_config,
        },
        latency::{CLAP_EXT_LATENCY, clap_plugin_latency},
        params::{CLAP_EXT_PARAMS, CLAP_PARAM_IS_ENUM, CLAP_PARAM_IS_STEPPED, clap_plugin_params},
        thread_check::CLAP_EXT_THREAD_CHECK,
    },
    plugin::clap_plugin,
    factory::plugin_factory::clap_plugin_factory,
    process::clap_process,
    version::CLAP_VERSION,
};
// ---------------------------------------------------------------------------
// Costanti immutabili delle misure acustiche (valori di riferimento fisici).
// ---------------------------------------------------------------------------

/// Sample rate fisso usato dall'host di test (48 kHz).
pub(crate) const SAMPLE_RATE: f64 = 48_000.0;

/// Riferimento nominale: 0 VU = -18 dBFS = 0.12589254117941673 lineare.
pub(crate) const REF_0_VU_RMS: f64 = 0.12589254117941673;

// --- a) acoustic_pink_noise_tilt -------------------------------------------

/// Seme fisso del generatore Voss-McCartney (rumore rosa deterministico).
pub(crate) const PINK_SEED: u64 = 0x9E37_79B9_7F4A_7C15;
/// Numero di sorgenti bianche accodate nel generatore Voss-McCartney.
pub(crate) const PINK_SOURCES: usize = 16;
/// Durata del segnale rosa in secondi.
pub(crate) const PINK_DURATION_SEC: f64 = 2.0;
/// Banda bassa di riferimento (Hz).
pub(crate) const PINK_LOW_BAND: [f64; 3] = [1_000.0, 2_000.0, 4_000.0];
/// Banda alta da verificare (Hz).
pub(crate) const PINK_HIGH_BAND: [f64; 3] = [10_000.0, 14_000.0, 18_000.0];
/// Tolleranza massima di alterazione del tilt tra input e output (dB).
pub(crate) const PINK_TILT_TOLERANCE_DB: f64 = 1.5;

// --- b) acoustic_drum_transient_delta --------------------------------------

/// Durata del transiente d'attacco (ms).
pub(crate) const DRUM_TRANSIENT_MS: f64 = 1.5;
/// Durata del corpo del colpo (ms).
pub(crate) const DRUM_BODY_MS: f64 = 80.0;
/// Livello di picco del transiente (dBFS).
pub(crate) const DRUM_PEAK_DBFS: f64 = -3.0;
/// Livello RMS del corpo (dBFS).
pub(crate) const DRUM_BODY_DBFS: f64 = -14.0;
/// Finestra di misura del picco dopo l'attacco (ms).
pub(crate) const TRANSIENT_PEAK_WINDOW_MS: f64 = 2.0;
/// Delta minimo richiesto tra attacco lento e veloce (dB).
pub(crate) const TRANSIENT_DELTA_MIN_DB: f64 = 4.0;

// --- c) acoustic_deep_crush ------------------------------------------------

/// Livello del burst di schiacciamento (dBFS).
pub(crate) const DEEP_CRUSH_BURST_DBFS: f64 = -12.0;
/// Attenzione reale minima richiesta (dB).
pub(crate) const DEEP_CRUSH_ATTENUATION_MIN_DB: f64 = 14.0;

// --- d) acoustic_polyphonic_imd --------------------------------------------

/// Quattro note dell'accordo di prova (Hz).
pub(crate) const POLYPHONIC_NOTES: [f64; 4] = [110.0, 277.0, 330.0, 494.0];
/// Livello totale dell'accordo (dBFS = 0 VU).
pub(crate) const POLYPHONIC_LEVEL_DBFS: f64 = -18.0;
/// Soglia massima di energia spuria (aliasing/intermodulazione) in dB.
pub(crate) const IMD_MAX_SPURIOUS_DB: f64 = -40.0;

// --- e) acoustic_release_response ------------------------------------------

/// Rapporto minimo richiesto tra tempi di rientro (lento / veloce).
pub(crate) const RELEASE_RETURN_RATIO_MIN: f64 = 2.5;

// --- f) acoustic_harmonics_and_stereo --------------------------------------

/// Fondamentale per l'analisi armonica (Hz).
pub(crate) const HARMONICS_FUNDAMENTAL_HZ: f64 = 100.0;
/// Livello del tono di prova (0 VU = -18 dBFS).
pub(crate) const HARMONICS_LEVEL_DBFS: f64 = -18.0;
/// Ultima armonica misurata (H2..H7).
pub(crate) const HARMONICS_MAX: u32 = 7;
/// Coerenza stereo L/R minima accettabile.
pub(crate) const STEREO_COHERENCE_MIN: f64 = 0.90;

// ---------------------------------------------------------------------------
// Strutture di risultato.
// ---------------------------------------------------------------------------

/// Esito di una singola misura acustica.
pub(crate) struct AcousticMeasure {
    pub(crate) name: &'static str,
    pub(crate) ok: bool,
    pub(crate) skipped: bool,
    pub(crate) measured: Option<f64>,
    pub(crate) reference: Option<f64>,
    pub(crate) detail: String,
    pub(crate) chart: Option<Chart>,
}

/// Dati grafici opzionali da allegare al report `--report`.
#[derive(Clone, Debug)]
pub(crate) enum Chart {
    Bode {
        low_in_db: f64,
        low_out_db: f64,
        high_in_db: f64,
        high_out_db: f64,
    },
    Harmonics { values: Vec<(u32, f64)> },
    Transient { peak_min_db: f64, peak_max_db: f64 },
}

/// Esegue l'intera suite acustica unificata sul plugin caricato.
///
/// Restituisce `Err` con dettaglio numerico se almeno un controllo non saltato
/// fallisce. Quando `write_report` è vero, scrive CSV e HTML interattivo in
/// `target/acoustic_report.{csv,html}`.
pub(crate) fn run_acoustic_suite(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
    write_report: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let measures: Vec<AcousticMeasure> = vec![
        measure_pink_noise_tilt(factory, plugin_id)?,
        measure_drum_transient_delta(factory, plugin_id)?,
        measure_deep_crush(factory, plugin_id)?,
        measure_polyphonic_imd(factory, plugin_id)?,
        measure_release_response(factory, plugin_id)?,
        measure_harmonics_and_stereo(factory, plugin_id)?,
    ];

    let mut failed: Vec<&'static str> = Vec::new();
    for m in &measures {
        let status = if m.skipped {
            "SKIP"
        } else if m.ok {
            "PASS"
        } else {
            "FAIL"
        };
        println!(
            "ACOUSTIC {:<30} [{}] measured={:?} reference={:?} — {}",
            m.name, status, m.measured, m.reference, m.detail
        );
        if !m.skipped && !m.ok {
            failed.push(m.name);
        }
    }
    if !failed.is_empty() {
        return Err(format!("acoustic checks failed: {}", failed.join(", ")).into());
    }
    if write_report {
        write_acoustic_report(&measures)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Host CLAP minimo e apertura istanza (stereo, 2 canali).
// ---------------------------------------------------------------------------

static ACOUSTIC_HOST_NAME: &CStr = c"Greg Acoustic Test Host";
static ACOUSTIC_HOST_VENDOR: &CStr = c"Greg Audio";
static ACOUSTIC_HOST_URL: &CStr = c"https://example.invalid";
static ACOUSTIC_HOST_VERSION: &CStr = c"0.1.0";

static ACOUSTIC_HOST_THREAD_CHECK: clap_sys::ext::thread_check::clap_host_thread_check =
    clap_sys::ext::thread_check::clap_host_thread_check {
        is_main_thread: Some(ac_host_is_thread),
        is_audio_thread: Some(ac_host_is_thread),
    };

static ACOUSTIC_HOST_PARAMS: clap_sys::ext::params::clap_host_params =
    clap_sys::ext::params::clap_host_params {
        rescan: Some(ac_host_params_rescan),
        clear: Some(ac_host_params_clear),
        request_flush: Some(ac_host_request_flush),
    };

static ACOUSTIC_HOST_LATENCY: clap_sys::ext::latency::clap_host_latency =
    clap_sys::ext::latency::clap_host_latency {
        changed: Some(ac_host_latency_changed),
    };

static ACOUSTIC_HOST: clap_sys::host::clap_host = clap_sys::host::clap_host {
    clap_version: CLAP_VERSION,
    host_data: ptr::null_mut(),
    name: ACOUSTIC_HOST_NAME.as_ptr(),
    vendor: ACOUSTIC_HOST_VENDOR.as_ptr(),
    url: ACOUSTIC_HOST_URL.as_ptr(),
    version: ACOUSTIC_HOST_VERSION.as_ptr(),
    get_extension: Some(ac_host_get_extension),
    request_restart: Some(ac_host_request),
    request_process: Some(ac_host_request),
    request_callback: Some(ac_host_request),
};

unsafe extern "C" fn ac_host_is_thread(_host: *const clap_sys::host::clap_host) -> bool {
    true
}
unsafe extern "C" fn ac_host_request(_host: *const clap_sys::host::clap_host) {}
unsafe extern "C" fn ac_host_latency_changed(_host: *const clap_sys::host::clap_host) {}
unsafe extern "C" fn ac_host_params_rescan(
    _host: *const clap_sys::host::clap_host,
    _flags: u32,
) {
}
unsafe extern "C" fn ac_host_params_clear(
    _host: *const clap_sys::host::clap_host,
    _parameter_id: u32,
    _flags: u32,
) {
}
unsafe extern "C" fn ac_host_request_flush(_host: *const clap_sys::host::clap_host) {}

unsafe extern "C" fn ac_host_get_extension(
    _host: *const clap_sys::host::clap_host,
    extension_id: *const c_char,
) -> *const c_void {
    if extension_id.is_null() {
        return ptr::null();
    }
    let id = unsafe { CStr::from_ptr(extension_id) };
    if id == CLAP_EXT_THREAD_CHECK {
        return (&ACOUSTIC_HOST_THREAD_CHECK as *const clap_sys::ext::thread_check::clap_host_thread_check).cast();
    }
    if id == CLAP_EXT_PARAMS {
        return (&ACOUSTIC_HOST_PARAMS as *const clap_sys::ext::params::clap_host_params).cast();
    }
    if id == CLAP_EXT_LATENCY {
        return (&ACOUSTIC_HOST_LATENCY as *const clap_sys::ext::latency::clap_host_latency).cast();
    }
    ptr::null()
}

/// Raggio di un'estensione CLAP con controllo di nullità esplicito (zero panic).
pub(crate) unsafe fn extension<T: Copy>(
    plugin: *const clap_plugin,
    id: *const c_char,
) -> Result<T, Box<dyn std::error::Error>> {
    let get_extension = unsafe {
        (*plugin)
            .get_extension
            .ok_or("plugin get_extension callback missing")?
    };
    let ext = unsafe { get_extension(plugin, id) };
    if ext.is_null() {
        return Err(
            format!(
                "plugin does not expose extension {}",
                unsafe { CStr::from_ptr(id) }.to_string_lossy()
            )
            .into(),
        );
    }
    Ok(unsafe { *ext.cast::<T>() })
}

/// Imposta un parametro per ID in gamma nativa (mappato a [0,1] normalizzato,
/// come prevede il wrapper CLAP) e verifica l'accettazione.
pub(crate) fn set_parameter_by_id(
    plugin: *const clap_plugin,
    params: clap_plugin_params,
    param_id: u32,
    min_value: f64,
    max_value: f64,
    value: f64,
) -> Result<(), Box<dyn std::error::Error>> {
    let count_fn = params.count.ok_or("parameter count callback missing")?;
    let get_info = params.get_info.ok_or("parameter get_info callback missing")?;
    let count = unsafe { count_fn(plugin) };
    let mut flags = 0u32;
    let mut cookie: *mut c_void = ptr::null_mut();
    for index in 0..count {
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
        if unsafe { get_info(plugin, index, &mut info) } && info.id == param_id {
            flags = info.flags;
            cookie = info.cookie;
            break;
        }
    }
    let is_discrete = (flags & CLAP_PARAM_IS_STEPPED) != 0 || (flags & CLAP_PARAM_IS_ENUM) != 0;
    let normalized_value = if is_discrete {
        let step_count = ((max_value - min_value).round() + 1.0).max(1.0);
        ((value - min_value).round().clamp(0.0, step_count - 1.0)) as u64 as f64
    } else if (max_value - min_value).abs() > f64::EPSILON {
        ((value - min_value) / (max_value - min_value)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let event = clap_event_param_value {
        header: clap_event_header {
            size: size_of::<clap_event_param_value>() as u32,
            time: 0,
            space_id: CLAP_CORE_EVENT_SPACE_ID,
            type_: CLAP_EVENT_PARAM_VALUE,
            flags: 0,
        },
        param_id,
        cookie,
        note_id: -1,
        port_index: -1,
        channel: -1,
        key: -1,
        value: normalized_value,
    };
    // Costruisce un input-events che consegna realmente l'evento CLAP_EVENT_PARAM_VALUE
    // al `flush` dell'host nih-plug (size=1, get restituisce l'evento puntato da ctx).
    // Senza di ciò nih-plug riceve un flush vuoto e i parametri restano ai default
    // (nessun lag di smoothing: il valore target è attivo dal primo blocco di process).
    let events = clap_input_events {
        ctx: (&event as *const clap_event_param_value).cast_mut().cast(),
        size: Some(ac_input_event_size_one),
        get: Some(ac_input_event_get_one),
    };
    let output_events = ac_empty_output_events();
    let flush_fn = params.flush.ok_or("parameter flush callback missing")?;
    unsafe {
        flush_fn(plugin, &events, &output_events);
    }
    let mut current_value = 0.0;
    let get_value_opt = params.get_value;
    if let Some(get_value) = get_value_opt
        && unsafe { get_value(plugin, param_id, &mut current_value) }
        && (current_value - normalized_value).abs() > 1.0e-4
    {
        eprintln!(
            "  [warn] parameter {param_id} (flags={flags:#x}, min={min_value}, max={max_value}) did not accept {value} (normalized {normalized_value}); current value is {current_value}; continuing with current value"
        );
    }
    Ok(())
}

/// Plugin pronto per il processing: istanza attivata, estensione parametri e
/// layout stereo 2 in / 2 out già negoziati.
pub(crate) struct PreparedPlugin {
    pub(crate) plugin: *const clap_plugin,
    pub(crate) params: clap_plugin_params,
    pub(crate) channel_count: usize,
}

pub(crate) fn prepare_stereo(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<PreparedPlugin, Box<dyn std::error::Error>> {
    let create_plugin = unsafe {
        (*factory).create_plugin.ok_or("CLAP factory create callback missing")?
    };
    let plugin = unsafe { create_plugin(factory, &ACOUSTIC_HOST, plugin_id.as_ptr()) };
    if plugin.is_null() {
        return Err("CLAP factory failed to create plugin instance".into());
    }

    let port_configs: clap_plugin_audio_ports_config =
        unsafe { extension(plugin, CLAP_EXT_AUDIO_PORTS_CONFIG.as_ptr())? };
    let count_fn = port_configs
        .count
        .ok_or("audio-port config count callback missing")?;
    let get_config = port_configs
        .get
        .ok_or("audio-port config get callback missing")?;
    let config_count = unsafe { count_fn(plugin) };
    let mut selected_config = None;
    for index in 0..config_count {
        let mut config: clap_audio_ports_config = unsafe { std::mem::zeroed() };
        if unsafe { get_config(plugin, index, &mut config) }
            && config.has_main_input
            && config.main_input_channel_count == 2
            && config.has_main_output
            && config.main_output_channel_count == 2
            && config.output_port_count == 1
            && config.input_port_count == 1
        {
            selected_config = Some(config.id);
            break;
        }
    }
    let selected_config = selected_config.ok_or("plugin has no 2-channel stereo layout")?;
    let select_fn = port_configs
        .select
        .ok_or("audio-port config select callback missing")?;
    if !unsafe { select_fn(plugin, selected_config) } {
        return Err("plugin rejected the requested audio-port configuration".into());
    }

    let init_fn = unsafe { (*plugin).init.ok_or("plugin init callback missing")? };
    if !unsafe { init_fn(plugin) } {
        return Err("plugin init returned false".into());
    }

    let params = unsafe { extension(plugin, CLAP_EXT_PARAMS.as_ptr())? };
    let latency_ext =
        unsafe { extension::<clap_plugin_latency>(plugin, CLAP_EXT_LATENCY.as_ptr())? };
    let activate = unsafe { (*plugin).activate.ok_or("plugin activate callback missing")? };
    if !unsafe { activate(plugin, SAMPLE_RATE, 1, 256) } {
        return Err("plugin activation failed".into());
    }
    let get_latency = latency_ext.get.ok_or("latency get callback missing")?;
    let _ = unsafe { get_latency(plugin) };
    let start_processing = unsafe {
        (*plugin).start_processing.ok_or("plugin start_processing callback missing")?
    };
    if !unsafe { start_processing(plugin) } {
        return Err("plugin start_processing failed".into());
    }

    Ok(PreparedPlugin {
        plugin,
        params,
        channel_count: 2,
    })
}

/// Ferma e distrugge un'istanza plugin con controlli di nullità espliciti.
pub(crate) fn release_plugin(plugin: *const clap_plugin) {
    if let Some(stop) = unsafe { (*plugin).stop_processing } {
        unsafe { stop(plugin) };
    }
    if let Some(deactivate) = unsafe { (*plugin).deactivate } {
        unsafe { deactivate(plugin) };
    }
    if let Some(destroy) = unsafe { (*plugin).destroy } {
        unsafe { destroy(plugin) };
    }
}

/// Restituisce zero eventi in input (usato durante il process loop di test).
unsafe extern "C" fn ac_input_event_size(_events: *const clap_input_events) -> u32 {
    0
}
unsafe extern "C" fn ac_input_event_get(
    _events: *const clap_input_events,
    _index: u32,
) -> *const clap_event_header {
    ptr::null()
}
/// Restituisce 1: l'input-events passato a `flush` contiene un singolo evento.
unsafe extern "C" fn ac_input_event_size_one(_events: *const clap_input_events) -> u32 {
    1
}

/// Restituisce l'unico evento di parametro puntato da `ctx` (index 0), null altrimenti.
unsafe extern "C" fn ac_input_event_get_one(
    events: *const clap_input_events,
    index: u32,
) -> *const clap_event_header {
    if index != 0 || events.is_null() {
        return ptr::null();
    }
    unsafe { (*events).ctx as *const clap_event_header }
}
fn ac_empty_input_events() -> clap_input_events {
    clap_input_events {
        ctx: ptr::null_mut(),
        size: Some(ac_input_event_size),
        get: Some(ac_input_event_get),
    }
}
/// Accetta sempre (e ignora) gli eventi di output del plugin di test.
unsafe extern "C" fn ac_accept_output_event(
    _events: *const clap_output_events,
    _event: *const clap_event_header,
) -> bool {
    true
}
fn ac_empty_output_events() -> clap_output_events {
    clap_output_events {
        ctx: ptr::null_mut(),
        try_push: Some(ac_accept_output_event),
    }
}

/// Processa l'intero buffer attraverso il plugin a blocchi di 4096 frame
/// (nessuna allocazione dentro il ciclo di process: i buffer sono pre-allocati).
pub(crate) fn process_in_blocks(
    prep: &PreparedPlugin,
    inputs: &mut [&mut [f32]],
    outputs: &mut [&mut [f32]],
) -> Result<(), Box<dyn std::error::Error>> {
    let frames_total = inputs[0].len();
    for output in outputs.iter() {
        if output.len() != frames_total {
            return Err("input/output length mismatch".into());
        }
    }
    if inputs.len() != prep.channel_count || outputs.len() != prep.channel_count {
        return Err("channel count mismatch".into());
    }
    let process = unsafe { (*prep.plugin).process.ok_or("plugin process callback missing")? };
    const BLOCK: usize = 4096;
    let mut block_start = 0;
    while block_start < frames_total {
        let frames = (frames_total - block_start).min(BLOCK);
        let mut in_ptrs: Vec<*mut f32> = inputs
            .iter_mut()
            .map(|ch| ch[block_start..].as_mut_ptr())
            .collect();
        let mut out_ptrs: Vec<*mut f32> = outputs
            .iter_mut()
            .map(|ch| ch[block_start..].as_mut_ptr())
            .collect();
        let input_buffer = clap_audio_buffer {
            data32: in_ptrs.as_mut_ptr(),
            data64: ptr::null_mut(),
            channel_count: u32::try_from(prep.channel_count)?,
            latency: 0,
            constant_mask: 0,
        };
        let input_buffers = [input_buffer];
        let mut output_buffer = clap_audio_buffer {
            data32: out_ptrs.as_mut_ptr(),
            data64: ptr::null_mut(),
            channel_count: u32::try_from(prep.channel_count)?,
            latency: 0,
            constant_mask: 0,
        };
        let in_events = ac_empty_input_events();
        let out_events = ac_empty_output_events();
        let process_data = clap_process {
            steady_time: block_start as i64,
            frames_count: u32::try_from(frames)?,
            transport: ptr::null(),
            audio_inputs: input_buffers.as_ptr(),
            audio_outputs: &mut output_buffer,
            audio_inputs_count: 1,
            audio_outputs_count: 1,
            in_events: &in_events,
            out_events: &out_events,
        };
        let status = unsafe { process(prep.plugin, &process_data) };
        if !(1..=4).contains(&status) {
            return Err(format!("unexpected CLAP process status: {status}").into());
        }
        block_start += frames;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Generatori di segnale e utilità DSP (deterministici, interamente f64).
// ---------------------------------------------------------------------------

/// Generatore congruenziale lineare deterministico (seme fisso riproducibile).
fn lcg_next(state: &mut u64) -> f64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    let value = (*state >> 11) as f64;
    (value / (0x1_FFFF_FFFF_FFFFu64 as f64)) * 2.0 - 1.0
}

/// Rumore rosa Voss-McCartney: somma di `sources` sorgenti bianche con
/// aggiornamento round-robin, completamente deterministico dal seme.
fn voss_mccartney_pink(state: &mut u64, sources: usize, output: &mut [f64]) {
    let mut levels = [0.0_f64; 32];
    let sources = sources.clamp(2, 32);
    for level in &mut levels[..sources] {
        *level = lcg_next(state);
    }
    let mut idx = 0usize;
    for sample in output.iter_mut() {
        let mut sum = 0.0;
        for &level in &levels[..sources] {
            sum += level;
        }
        *sample = sum / sources as f64;
        idx = idx.wrapping_add(1);
        if idx >= sources {
            idx = 0;
        }
        levels[idx] = lcg_next(state);
    }
}

fn power_rms(samples: &[f64]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    (samples.iter().map(|&x| x * x).sum::<f64>() / samples.len() as f64).sqrt()
}

fn to_db(amplitude: f64) -> f64 {
    20.0 * amplitude.max(1e-12).log10()
}

fn ratio_db(ratio: f64) -> f64 {
    20.0 * ratio.max(1e-12).log10()
}

fn goertzel_magnitude(samples: &[f64], freq_hz: f64, sample_rate: f64) -> f64 {
    if samples.is_empty() || !freq_hz.is_finite() || freq_hz <= 0.0 {
        return 0.0;
    }
    let coeff = 2.0 * (std::f64::consts::TAU * freq_hz / sample_rate).cos();
    let mut s1 = 0.0_f64;
    let mut s2 = 0.0_f64;
    for &sample in samples {
        let s0 = sample + coeff * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    (s1 * s1 + s2 * s2 - coeff * s1 * s2).sqrt().max(0.0)
}

fn band_db(samples: &[f64], freqs: &[f64], sample_rate: f64) -> f64 {
    let mut acc = 0.0_f64;
    for &freq in freqs {
        acc += to_db(goertzel_magnitude(samples, freq, sample_rate));
    }
    acc / freqs.len() as f64
}

/// Burst batteria: transiente 1.5 ms a -3 dBFS + corpo 80 ms a -14 dBFS.
fn drum_burst(duration_sec: f64, sample_rate: f64) -> Vec<f64> {
    let n = (duration_sec * sample_rate) as usize;
    let n_trans = ((DRUM_TRANSIENT_MS / 1000.0) * sample_rate) as usize;
    let peak_amp = 10.0_f64.powf(DRUM_PEAK_DBFS / 20.0);
    let body_rms = 10.0_f64.powf(DRUM_BODY_DBFS / 20.0);
    let body_amp = body_rms * 2.0_f64.sqrt();
    (0..n).map(|i| {
        if i < n_trans {
            let t = i as f64 / n_trans.max(1) as f64;
            peak_amp * (std::f64::consts::PI * t).sin()
        } else {
            body_amp * (std::f64::consts::TAU * 55.0 * i as f64 / sample_rate).sin()
        }
    }).collect()
}

/// Accordo polifonico 4 note normalizzato a 0 VU (-18 dBFS RMS totale).
fn polyphonic_chord(notes: &[f64], duration_sec: f64, sample_rate: f64) -> Vec<f64> {
    let n = (duration_sec * sample_rate) as usize;
    let mut sum = vec![0.0_f64; n];
    for &freq in notes {
        for (sample, i) in sum.iter_mut().zip(0..n) {
            *sample += (std::f64::consts::TAU * freq * i as f64 / sample_rate).sin();
        }
    }
    let scale = 10.0_f64.powf(POLYPHONIC_LEVEL_DBFS / 20.0) / power_rms(&sum).max(1e-12);
    for s in &mut sum {
        *s *= scale;
    }
    sum
}

/// Cerca un parametro per nome (matching case-insensibile sulle parole chiave).
fn find_param(
    plugin: *const clap_plugin,
    params: clap_plugin_params,
    keywords: &[&str],
) -> Result<u32, Box<dyn std::error::Error>> {
    let count_fn = params.count.ok_or("parameter count callback missing")?;
    let get_info = params.get_info.ok_or("parameter get_info callback missing")?;
    let count = unsafe { count_fn(plugin) };
    for index in 0..count {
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
        if unsafe { get_info(plugin, index, &mut info) } {
            let name = unsafe { CStr::from_ptr(info.name.as_ptr()) }
                .to_string_lossy()
                .to_lowercase();
            if keywords.iter().any(|keyword| name.contains(keyword)) {
                return Ok(info.id);
            }
        }
    }
    Err(format!("parameter matching {keywords:?} not found").into())
}

/// Restituisce (min_value, max_value) del primo parametro che matcha le keyword.
fn param_range(
    plugin: *const clap_plugin,
    params: clap_plugin_params,
    keywords: &[&str],
) -> Result<(f64, f64), Box<dyn std::error::Error>> {
    let count_fn = params.count.ok_or("parameter count callback missing")?;
    let get_info = params.get_info.ok_or("parameter get_info callback missing")?;
    let count = unsafe { count_fn(plugin) };
    for index in 0..count {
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
        if unsafe { get_info(plugin, index, &mut info) } {
            let name = unsafe { CStr::from_ptr(info.name.as_ptr()) }
                .to_string_lossy()
                .to_lowercase();
            if keywords.iter().any(|keyword| name.contains(keyword)) {
                return Ok((info.min_value, info.max_value));
            }
        }
    }
    Err(format!("parameter matching {keywords:?} not found").into())
}

// ---------------------------------------------------------------------------
// a) acoustic_pink_noise_tilt — tilt Voss-McCartney a 0 VU.
// ---------------------------------------------------------------------------

pub(crate) fn measure_pink_noise_tilt(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let prep = prepare_stereo(factory, plugin_id)?;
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
    for ((left, right), &sample) in input_l
        .iter_mut()
        .zip(input_r.iter_mut())
        .zip(pink.iter())
    {
        *left = sample as f32;
        *right = sample as f32;
    }
    let mut output_l = vec![0.0_f32; n];
    let mut output_r = vec![0.0_f32; n];
    let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
    let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), output_r.as_mut_slice()];
    process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
    let output_l: Vec<f64> = output_l.iter().map(|&sample| sample as f64).collect();
    release_plugin(prep.plugin);

    let tilt_in = band_db(&pink, &PINK_HIGH_BAND, SAMPLE_RATE)
        - band_db(&pink, &PINK_LOW_BAND, SAMPLE_RATE);
    let tilt_out = band_db(&output_l, &PINK_HIGH_BAND, SAMPLE_RATE)
        - band_db(&output_l, &PINK_LOW_BAND, SAMPLE_RATE);
    let delta = tilt_out - tilt_in;
    let ok = delta.is_finite() && delta.abs() <= PINK_TILT_TOLERANCE_DB;
    Ok(AcousticMeasure {
        name: "acoustic_pink_noise_tilt",
        ok,
        skipped: false,
        measured: Some(delta),
        reference: Some(PINK_TILT_TOLERANCE_DB),
        detail: format!(
            "tilt in={tilt_in:+.2} dB out={tilt_out:+.2} dB delta={delta:+.2} dB (tolleranza ±{:.1} dB)",
            PINK_TILT_TOLERANCE_DB
        ),
        chart: Some(Chart::Bode {
            low_in_db: band_db(&pink, &PINK_LOW_BAND, SAMPLE_RATE),
            low_out_db: band_db(&output_l, &PINK_LOW_BAND, SAMPLE_RATE),
            high_in_db: band_db(&pink, &PINK_HIGH_BAND, SAMPLE_RATE),
            high_out_db: band_db(&output_l, &PINK_HIGH_BAND, SAMPLE_RATE),
        }),
    })
}

// ---------------------------------------------------------------------------
// b) acoustic_drum_transient_delta — finestre d'attacco veloce vs lento.
// ---------------------------------------------------------------------------

pub(crate) fn measure_drum_transient_delta(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let prep = prepare_stereo(factory, plugin_id)?;
    let attack_id = match find_param(prep.plugin, prep.params, &["attack"]) {
        Ok(id) => id,
        Err(_) => {
            release_plugin(prep.plugin);
            return Ok(AcousticMeasure {
                name: "acoustic_drum_transient_delta",
                ok: true,
                skipped: true,
                measured: None,
                reference: None,
                detail: "parameter 'attack' not found: skipped".into(),
                chart: None,
            });
        }
    };
    let (attack_min, attack_max) = param_range(prep.plugin, prep.params, &["attack"])?;
    release_plugin(prep.plugin);

    let sig = drum_burst(
        (DRUM_TRANSIENT_MS + DRUM_BODY_MS) / 1000.0,
        SAMPLE_RATE,
    );
    let n = sig.len();
    let window = ((TRANSIENT_PEAK_WINDOW_MS / 1000.0) * SAMPLE_RATE) as usize;
    let mut peaks = [0.0_f32; 2];
    for (slot, &attack_value) in [attack_min, attack_max].iter().enumerate() {
        let prep = prepare_stereo(factory, plugin_id)?;
        set_parameter_by_id(prep.plugin, prep.params, attack_id, attack_min, attack_max, attack_value)?;
        // Causa 1: sui compressori 1176-style (soglia implicita via `Input`) si spinge l'Input
        // al massimo affinché l'attacco agisca realmente sul transiente del burst.
        if let Ok(input_id) = find_param(prep.plugin, prep.params, &["input"]) {
            let (input_min, input_max) = param_range(prep.plugin, prep.params, &["input"])?;
            let _ = set_parameter_by_id(prep.plugin, prep.params, input_id, input_min, input_max, input_max);
        }
        let mut input_l: Vec<f32> = sig.iter().map(|&s| s as f32).collect();
        let mut input_r = input_l.clone();
        let mut output_l = vec![0.0_f32; n];
        let mut output_r = vec![0.0_f32; n];
        let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
        let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), output_r.as_mut_slice()];
        process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
        let w = window.min(n);
        let peak_l = output_l[..w].iter().map(|&s| s.abs()).fold(0.0_f32, f32::max);
        let peak_r = output_r[..w].iter().map(|&s| s.abs()).fold(0.0_f32, f32::max);
        peaks[slot] = peak_l.max(peak_r);
        release_plugin(prep.plugin);
    }
    let delta = if peaks[0] > 1e-9 && peaks[1] > 1e-9 {
        ratio_db(peaks[1] as f64 / peaks[0] as f64)
    } else {
        f64::NAN
    };
    let ok = delta.is_finite() && delta >= TRANSIENT_DELTA_MIN_DB;
    Ok(AcousticMeasure {
        name: "acoustic_drum_transient_delta",
        ok,
        skipped: false,
        measured: Some(delta),
        reference: Some(TRANSIENT_DELTA_MIN_DB),
        detail: format!(
            "peak 2 ms attack=min={:.6} attack=max={:.6} delta={delta:+.2} dB (richiesto >= {:.1} dB)",
            peaks[0],
            peaks[1],
            TRANSIENT_DELTA_MIN_DB
        ),
        chart: Some(Chart::Transient {
            peak_min_db: to_db(peaks[0].max(1e-9) as f64),
            peak_max_db: to_db(peaks[1].max(1e-9) as f64),
        }),
    })
}

// ---------------------------------------------------------------------------
// c) acoustic_deep_crush — schiacciamento reale su burst -12 dBFS.
// ---------------------------------------------------------------------------

pub(crate) fn measure_deep_crush(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let prep = prepare_stereo(factory, plugin_id)?;
    let threshold_id = match find_param(prep.plugin, prep.params, &["threshold"]) {
        Ok(id) => id,
        Err(_) => {
            release_plugin(prep.plugin);
            return Ok(AcousticMeasure {
                name: "acoustic_deep_crush",
                ok: true,
                skipped: true,
                measured: None,
                reference: None,
                detail: "parameter 'threshold' not found: skipped".into(),
                chart: None,
            });
        }
    };
    let ratio_id = match find_param(prep.plugin, prep.params, &["ratio"]) {
        Ok(id) => id,
        Err(_) => {
            release_plugin(prep.plugin);
            return Ok(AcousticMeasure {
                name: "acoustic_deep_crush",
                ok: true,
                skipped: true,
                measured: None,
                reference: None,
                detail: "parameter 'ratio' not found: skipped".into(),
                chart: None,
            });
        }
    };
    let (threshold_min, threshold_max) = param_range(prep.plugin, prep.params, &["threshold"])?;
    set_parameter_by_id(prep.plugin, prep.params, threshold_id, threshold_min, threshold_max, threshold_min)?;
    let (ratio_min, ratio_max) = param_range(prep.plugin, prep.params, &["ratio"])?;
    set_parameter_by_id(prep.plugin, prep.params, ratio_id, ratio_min, ratio_max, ratio_max)?;
    if let Ok(drive_id) = find_param(prep.plugin, prep.params, &["drive"]) {
        let (drive_min, drive_max) = param_range(prep.plugin, prep.params, &["drive"])?;
        let _ = set_parameter_by_id(prep.plugin, prep.params, drive_id, drive_min, drive_max, drive_max);
    }
    // Causa 1: i compressori tipo 1176/LA-2A non hanno una soglia efficace; il controllo
    // `Input` è di fatto la `threshold_db` (più input = più compressione su soglia fissa).
    // Quando manca `threshold` ma c'è `input`, lo portiamo al massimo invece che al minimo.
    if find_param(prep.plugin, prep.params, &["threshold"]).is_err()
        && let Ok(input_id) = find_param(prep.plugin, prep.params, &["input"])
    {
        let (input_min, input_max) = param_range(prep.plugin, prep.params, &["input"])?;
        let _ = set_parameter_by_id(prep.plugin, prep.params, input_id, input_min, input_max, input_max);
    }

    // 1 blocco di warmup silenzioso: nih-plug applica gli eventi CLAP_EVENT_PARAM_VALUE
    // ricevuti via `flush` solo al primo processo audio. Senza di esso il burst verrebbe
    // misurato con i valori default dei parametri (lag di smoothing sul primo blocco).
    let warmup_frames = 256usize.min(SAMPLE_RATE as usize / 100);
    let mut warmup_l = vec![0.0_f32; warmup_frames];
    let mut warmup_r = vec![0.0_f32; warmup_frames];
    let mut zero_out_l = vec![0.0_f32; warmup_frames];
    let mut zero_out_r = vec![0.0_f32; warmup_frames];
    let mut w_in: [&mut [f32]; 2] = [warmup_l.as_mut_slice(), warmup_r.as_mut_slice()];
    let mut w_out: [&mut [f32]; 2] = [zero_out_l.as_mut_slice(), zero_out_r.as_mut_slice()];
    let _ = process_in_blocks(&prep, &mut w_in, &mut w_out);

    let n = (SAMPLE_RATE * 0.300) as usize;
    let amp = 10.0_f64.powf(DEEP_CRUSH_BURST_DBFS / 20.0);
    let sig: Vec<f32> = (0..n)
        .map(|i| {
            (amp * (std::f64::consts::TAU * 100.0 * i as f64 / SAMPLE_RATE).sin()) as f32
        })
        .collect();
    let rms_in = power_rms(&sig.iter().map(|&s| s as f64).collect::<Vec<f64>>());
    let mut input_l = sig.clone();
    let mut input_r = input_l.clone();
    let mut output_l = vec![0.0_f32; n];
    let mut output_r = vec![0.0_f32; n];
    let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
    let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), output_r.as_mut_slice()];
    process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
    release_plugin(prep.plugin);
    let out64: Vec<f64> = output_l.iter().map(|&s| s as f64).collect();
    let rms_out = power_rms(&out64);
    let attenuation = ratio_db(rms_in / rms_out.max(1e-12));
    let ok = attenuation.is_finite() && attenuation >= DEEP_CRUSH_ATTENUATION_MIN_DB;
    Ok(AcousticMeasure {
        name: "acoustic_deep_crush",
        ok,
        skipped: false,
        measured: Some(attenuation),
        reference: Some(DEEP_CRUSH_ATTENUATION_MIN_DB),
        detail: format!(
            "rms in={rms_in:.6} out={rms_out:.6} attenuazione={attenuation:+.2} dB (richiesta >= {:.1} dB)",
            DEEP_CRUSH_ATTENUATION_MIN_DB
        ),
        chart: None,
    })
}

// ---------------------------------------------------------------------------
// d) acoustic_polyphonic_imd — accordo 4 note, ricerca energia spuria.
// ---------------------------------------------------------------------------

pub(crate) fn measure_polyphonic_imd(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let prep = prepare_stereo(factory, plugin_id)?;
    let chord = polyphonic_chord(&POLYPHONIC_NOTES, 1.0, SAMPLE_RATE);
    let n = chord.len();
    let mut input_l: Vec<f32> = chord.iter().map(|&s| s as f32).collect();
    let mut input_r = input_l.clone();
    let mut output_l = vec![0.0_f32; n];
    let mut output_r = vec![0.0_f32; n];
    let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
    let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), output_r.as_mut_slice()];
    process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
    release_plugin(prep.plugin);
    let out: Vec<f64> = output_l.iter().map(|&s| s as f64).collect();
    let total_rms = power_rms(&out);

    let mut expected: Vec<f64> = Vec::new();
    for &f0 in &POLYPHONIC_NOTES {
        let mut harmonic = 1u32;
        loop {
            let freq = f0 * harmonic as f64;
            if freq > 0.45 * SAMPLE_RATE {
                break;
            }
            expected.push(freq);
            harmonic += 1;
        }
    }
    let is_expected = |freq: f64| -> bool {
        expected.iter().any(|&reference| (freq - reference).abs() < 4.0)
    };
    let spur_abs = 10.0_f64.powf(-60.0 / 20.0);
    let mut spurious = 0.0_f64;
    let mut freq = 40.0_f64;
    let steps = ((8000.0 - 40.0) / 25.0) as usize + 1;
    for _ in 0..steps {
        if !is_expected(freq) {
            let magnitude = goertzel_magnitude(&out, freq, SAMPLE_RATE);
            if magnitude > spur_abs {
                spurious += magnitude * magnitude;
            }
        }
        freq += 25.0;
    }
    let spur_rms = (spurious / steps as f64).sqrt();
    let ratio = if total_rms > 1e-12 {
        spur_rms / total_rms
    } else {
        f64::INFINITY
    };
    let limit = 10.0_f64.powf(IMD_MAX_SPURIOUS_DB / 20.0);
    let ok = ratio.is_finite() && ratio <= limit;
    Ok(AcousticMeasure {
        name: "acoustic_polyphonic_imd",
        ok,
        skipped: false,
        measured: Some(ratio),
        reference: Some(limit),
        detail: format!(
            "energia spuria={ratio:.4e} (limite {limit:.4e} = {IMD_MAX_SPURIOUS_DB:.0} dB), total_rms={total_rms:.6}"
        ),
        chart: None,
    })
}

// ---------------------------------------------------------------------------
// e) acoustic_release_response — rientro 63.2% GR, release lento vs veloce.
// ---------------------------------------------------------------------------

pub(crate) fn measure_release_response(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let prep = prepare_stereo(factory, plugin_id)?;
    let release_id = match find_param(prep.plugin, prep.params, &["release"]) {
        Ok(id) => id,
        Err(_) => {
            release_plugin(prep.plugin);
            return Ok(AcousticMeasure {
                name: "acoustic_release_response",
                ok: true,
                skipped: true,
                measured: None,
                reference: None,
                detail: "parameter 'release' not found: skipped".into(),
                chart: None,
            });
        }
    };
    let (release_min, release_max) = param_range(prep.plugin, prep.params, &["release"])?;
    release_plugin(prep.plugin);

    let strong_amp = 10.0_f64.powf(-12.0 / 20.0);
    let weak_amp = 10.0_f64.powf(-40.0 / 20.0);
    let n_strong = (0.300 * SAMPLE_RATE) as usize;
    let n_weak = (0.900 * SAMPLE_RATE) as usize;
    let n = n_strong + n_weak;
    let mut sig = vec![0.0_f64; n];
    for (sample, i) in sig.iter_mut().take(n_strong).zip(0..) {
        *sample = strong_amp * (std::f64::consts::TAU * 200.0 * i as f64 / SAMPLE_RATE).sin();
    }
    for (sample, i) in sig.iter_mut().skip(n_strong).zip(n_strong..) {
        *sample = weak_amp * (std::f64::consts::TAU * 200.0 * i as f64 / SAMPLE_RATE).sin();
    }

    let window = (0.010 * SAMPLE_RATE) as usize;
    let mut t63 = [0.0_f64; 2];
    for (slot, &release_value) in [release_min, release_max].iter().enumerate() {
        let prep = prepare_stereo(factory, plugin_id)?;
        set_parameter_by_id(prep.plugin, prep.params, release_id, release_min, release_max, release_value)?;
        // Causa 1: sui compressori 1176-style (soglia implicita via `Input`) si spinge l'Input
        // al massimo affinché il segmento forte generi GR e il rilascio sia misurabile.
        if let Ok(input_id) = find_param(prep.plugin, prep.params, &["input"]) {
            let (input_min, input_max) = param_range(prep.plugin, prep.params, &["input"])?;
            let _ = set_parameter_by_id(prep.plugin, prep.params, input_id, input_min, input_max, input_max);
        }
        let mut input_l: Vec<f32> = sig.iter().map(|&s| s as f32).collect();
        let mut input_r = input_l.clone();
        let mut output_l = vec![0.0_f32; n];
        let mut output_r = vec![0.0_f32; n];
        let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
        let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), output_r.as_mut_slice()];
        process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
        release_plugin(prep.plugin);

        let mut envs: Vec<f64> = Vec::new();
        let mut i = n_strong;
        while i + window <= n {
            let block: Vec<f64> = output_l[i..i + window].iter().map(|&s| s as f64).collect();
            envs.push(power_rms(&block));
            i += window;
        }
        if envs.len() < 2 {
            return Err("release response: too few envelope windows".into());
        }
        let env_init = envs[0];
        let tail_start = envs.len().saturating_sub(20);
        let env_final = envs[tail_start..].iter().sum::<f64>() / (envs.len() - tail_start) as f64;
        if !env_init.is_finite() || !env_final.is_finite() {
            return Err("release response: non-finite envelope".into());
        }
        let target = env_init + 0.632 * (env_final - env_init);
        let mut t = envs.len() as f64 * window as f64 / SAMPLE_RATE;
        for (idx, &env) in envs.iter().enumerate() {
            if env >= target {
                t = idx as f64 * window as f64 / SAMPLE_RATE;
                break;
            }
        }
        t63[slot] = t;
    }
    let ratio = if t63[0] > 0.0 {
        t63[1] / t63[0]
    } else {
        0.0
    };
    let ok = ratio.is_finite() && ratio >= RELEASE_RETURN_RATIO_MIN;
    Ok(AcousticMeasure {
        name: "acoustic_release_response",
        ok,
        skipped: false,
        measured: Some(ratio),
        reference: Some(RELEASE_RETURN_RATIO_MIN),
        detail: format!(
            "t63 release=min={:.4} s max={:.4} s ratio={ratio:.2}x (richiesto >= {:.1}x)",
            t63[0],
            t63[1],
            RELEASE_RETURN_RATIO_MIN
        ),
        chart: None,
    })
}

// ---------------------------------------------------------------------------
// f) acoustic_harmonics_and_stereo — armoniche H2..H7 a 0 VU + coerenza stereo.
// ---------------------------------------------------------------------------

pub(crate) fn measure_harmonics_and_stereo(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let prep = prepare_stereo(factory, plugin_id)?;
    let n = (SAMPLE_RATE * 1.0) as usize;
    let amp = (10.0_f64.powf(HARMONICS_LEVEL_DBFS / 20.0) * 2.0_f64.sqrt()) as f32;
    let sig: Vec<f32> = (0..n)
        .map(|i| {
            (amp as f64
                * (std::f64::consts::TAU * HARMONICS_FUNDAMENTAL_HZ * i as f64 / SAMPLE_RATE).sin())
                as f32
        })
        .collect();
    let mut input_l = sig.clone();
    let mut input_r = input_l.clone();
    let mut output_l = vec![0.0_f32; n];
    let mut output_r = vec![0.0_f32; n];
    let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
    let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), output_r.as_mut_slice()];
    process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
    release_plugin(prep.plugin);
    let out_l: Vec<f64> = output_l.iter().map(|&s| s as f64).collect();
    let out_r: Vec<f64> = output_r.iter().map(|&s| s as f64).collect();

    let fund = goertzel_magnitude(&out_l, HARMONICS_FUNDAMENTAL_HZ, SAMPLE_RATE);
    let mut harmonics = Vec::new();
    for h in 2..=HARMONICS_MAX {
        let magnitude =
            goertzel_magnitude(&out_l, HARMONICS_FUNDAMENTAL_HZ * h as f64, SAMPLE_RATE);
        harmonics.push((h, to_db(magnitude / fund.max(1e-12))));
    }

    let (mut l_sq, mut r_sq, mut cross) = (0.0_f64, 0.0_f64, 0.0_f64);
    for (&l, &r) in out_l.iter().zip(out_r.iter()) {
        l_sq += l * l;
        r_sq += r * r;
        cross += l * r;
    }
    let coherence = cross / (l_sq * r_sq).sqrt().max(f64::MIN_POSITIVE);
    let ok = fund > 1e-6 && coherence.is_finite() && coherence >= STEREO_COHERENCE_MIN;
    Ok(AcousticMeasure {
        name: "acoustic_harmonics_and_stereo",
        ok,
        skipped: false,
        measured: Some(coherence),
        reference: Some(STEREO_COHERENCE_MIN),
        detail: format!(
            "fondamentale={fund:.6} H2..H7={:?} dB coerenza stereo={coherence:.3} (min {STEREO_COHERENCE_MIN:.2})",
            harmonics
        ),
        chart: Some(Chart::Harmonics { values: harmonics }),
    })
}

// ---------------------------------------------------------------------------
// Report --report: CSV + HTML con grafici SVG (Bode, armoniche, transiente).
// ---------------------------------------------------------------------------

fn csv_field(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn status_label(m: &AcousticMeasure) -> &'static str {
    if m.skipped {
        "skipped"
    } else if m.ok {
        "pass"
    } else {
        "fail"
    }
}

pub(crate) fn write_acoustic_report(measures: &[AcousticMeasure]) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all("target")?;

    let mut csv = String::from("measure,status,skipped,measured,reference,detail\n");
    for m in measures {
        csv.push_str(&format!(
            "{},{},{},{:?},{:?},{}\n",
            csv_field(m.name),
            status_label(m),
            m.skipped,
            m.measured,
            m.reference,
            csv_field(&m.detail)
        ));
    }
    std::fs::write("target/acoustic_report.csv", csv)?;

    let mut bode: Option<&Chart> = None;
    let mut harmonics: Option<&Chart> = None;
    let mut transient: Option<&Chart> = None;
    for m in measures {
        if let Some(chart) = &m.chart {
            match chart {
                Chart::Bode { .. } => bode = Some(chart),
                Chart::Harmonics { .. } => harmonics = Some(chart),
                Chart::Transient { .. } => transient = Some(chart),
            }
        }
    }

    let mut html = String::new();
    html.push_str("<!DOCTYPE html><html><head><meta charset='utf-8'><title>Acoustic Black-Box Report</title>");
    html.push_str("<style>body{font-family:monospace;margin:20px;background:#1a1b1d;color:#e5e2da}table{border-collapse:collapse;width:100%;max-width:900px}th,td{border:1px solid #4a4e55;padding:6px 10px;text-align:left}th{background:#2a2d33}tr.pass td{color:#7fbf7f}tr.fail td{color:#e57373}tr.skip td{color:#b08d3e}.ok{color:#7fbf7f}.fail{color:#e57373}.skip{color:#b08d3e}svg{display:block;margin:14px auto;border:1px solid #4a4e55;background:#25262a}</style>");
    html.push_str("</head><body><h1>Unified Acoustic Test Bench</h1>");
    html.push_str("<p>Misure acustiche black-box deterministiche eseguite da <code>clap-signal-host --report</code>.</p>");
    html.push_str("<table><tr><th>Measure</th><th>Status</th><th>Measured</th><th>Reference</th><th>Detail</th></tr>");
    for m in measures {
        let status = if m.skipped { "SKIP" } else if m.ok { "PASS" } else { "FAIL" };
        let class = if m.skipped { "skip" } else if m.ok { "pass" } else { "fail" };
        html.push_str(&format!(
            "<tr class='{}'><td>{}</td><td class='{}'>{}</td><td>{:?}</td><td>{:?}</td><td>{}</td></tr>",
            class, csv_field(m.name), class, status, m.measured, m.reference, csv_field(&m.detail)
        ));
    }
    html.push_str("</table>");

    if let Some(Chart::Bode { low_in_db, low_out_db, high_in_db, high_out_db }) = bode {
        html.push_str("<h2>Risposta in frequenza (rumore rosa Voss-McCartney)</h2>");
        html.push_str(&svg_bode(*low_in_db, *low_out_db, *high_in_db, *high_out_db));
    }
    if let Some(Chart::Harmonics { values }) = harmonics {
        html.push_str("<h2>Armoniche H2..H7 (0 VU = -18 dBFS)</h2>");
        html.push_str(&svg_harmonics(values));
    }
    if let Some(Chart::Transient { peak_min_db, peak_max_db }) = transient {
        html.push_str("<h2>Transiente batteria — picco 2 ms</h2>");
        html.push_str(&svg_transient(*peak_min_db, *peak_max_db));
    }
    html.push_str("</body></html>");
    std::fs::write("target/acoustic_report.html", html)?;

    eprintln!("Acoustic report: target/acoustic_report.csv, target/acoustic_report.html");
    Ok(())
}

/// Grafico a barre: potenza banda bassa/alta input vs output (dB ref arbitrarie).
fn svg_bode(low_in_db: f64, low_out_db: f64, high_in_db: f64, high_out_db: f64) -> String {
    let w = 700.0;
    let h = 300.0;
    let values = [
        ("1-4 kHz in", low_in_db),
        ("1-4 kHz out", low_out_db),
        ("10-18 kHz in", high_in_db),
        ("10-18 kHz out", high_out_db),
    ];
    let min_db = values.iter().map(|(_, v)| *v).fold(f64::INFINITY, f64::min) - 6.0;
    let max_db = values.iter().map(|(_, v)| *v).fold(f64::NEG_INFINITY, f64::max) + 6.0;
    let range = (max_db - min_db).max(1.0);
    let mut svg = format!("<svg viewBox='0 0 {w} {h}'><rect x='0' y='0' width='{w}' height='{h}' fill='#25262a'/><text x='20' y='28' fill='#e5e2da' font-size='15'>Bande potenza (dB, riferimento arbitrario)</text>");
    let mut x = 70.0;
    for (label, value) in values {
        let height = ((value - min_db) / range * (h - 90.0)).clamp(0.0, h - 90.0);
        let color = if label.contains("out") { "#7fbf7f" } else { "#5b8dd9" };
        svg.push_str(&format!(
            "<rect x='{x}' y='{}' width='56' height='{}' fill='{}'/><text x='{}' y='{}' fill='#e5e2da' font-size='11' text-anchor='middle'>{}</text><text x='{}' y='{}' fill='#8aa0b8' font-size='10' text-anchor='middle'>{:.1}</text>",
            h - 70.0 - height, height, color, x + 28.0, h - 48.0, label, x + 28.0, h - 30.0, value
        ));
        x += 120.0;
    }
    svg.push_str("</svg>");
    svg
}

/// Grafico a barre: armoniche H2..H7 in dB sotto il fondamentale.
fn svg_harmonics(values: &[(u32, f64)]) -> String {
    let w = 700.0;
    let h = 300.0;
    let mut svg = format!("<svg viewBox='0 0 {w} {h}'><rect x='0' y='0' width='{w}' height='{h}' fill='#25262a'/><text x='20' y='28' fill='#e5e2da' font-size='15'>Armoniche H2..H7 (dB sotto il fondamentale)</text>");
    let mut x = 50.0;
    for (harmonic, db) in values {
        let height = (-db.min(0.0)).clamp(0.0, 60.0) / 60.0 * (h - 90.0);
        svg.push_str(&format!(
            "<rect x='{x}' y='{}' width='44' height='{}' fill='#c8523b'/><text x='{}' y='{}' fill='#e5e2da' font-size='11' text-anchor='middle'>H{}</text><text x='{}' y='{}' fill='#8aa0b8' font-size='10' text-anchor='middle'>{:.1}</text>",
            h - 70.0 - height, height, x + 22.0, h - 48.0, harmonic, x + 22.0, h - 30.0, db
        ));
        x += 78.0;
    }
    svg.push_str("</svg>");
    svg
}

/// Grafico a barre: picco 2 ms del transiente, attacco lento vs veloce.
fn svg_transient(peak_min_db: f64, peak_max_db: f64) -> String {
    let w = 700.0;
    let h = 300.0;
    let values = [("attack lento", peak_min_db), ("attack veloce", peak_max_db)];
    let min_db = values.iter().map(|(_, v)| *v).fold(f64::INFINITY, f64::min) - 6.0;
    let max_db = values.iter().map(|(_, v)| *v).fold(f64::NEG_INFINITY, f64::max) + 6.0;
    let range = (max_db - min_db).max(1.0);
    let mut svg = format!("<svg viewBox='0 0 {w} {h}'><rect x='0' y='0' width='{w}' height='{h}' fill='#25262a'/><text x='20' y='28' fill='#e5e2da' font-size='15'>Picco 2 ms dopo l'attacco (dBFS)</text>");
    let mut x = 110.0;
    for (label, value) in values {
        let height = ((value - min_db) / range * (h - 90.0)).clamp(0.0, h - 90.0);
        svg.push_str(&format!(
            "<rect x='{x}' y='{}' width='64' height='{}' fill='#c8523b'/><text x='{}' y='{}' fill='#e5e2da' font-size='11' text-anchor='middle'>{}</text><text x='{}' y='{}' fill='#8aa0b8' font-size='10' text-anchor='middle'>{:.1}</text>",
            h - 70.0 - height, height, x + 32.0, h - 48.0, label, x + 32.0, h - 30.0, value
        ));
        x += 170.0;
    }
    svg.push_str("</svg>");
    svg
}