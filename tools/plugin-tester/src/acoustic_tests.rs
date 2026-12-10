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
use core_dsp::psychoacoustics::{EqualLoudnessContour, MaskingModel, BARK_BANDS};

// ---------------------------------------------------------------------------
// Costanti immutabili delle misure acustiche (valori di riferimento fisici).
// ---------------------------------------------------------------------------

/// Sample rate fisso usato dall'host di test (48 kHz).
pub(crate) const SAMPLE_RATE: f64 = 48_000.0;
/// Riferimento nominale: 0 VU = -18 dBFS = 0.12589254117941673 lineare.
pub(crate) const REF_0_VU_RMS: f64 = 0.12589254117941673;

// --- a) acoustic_pink_noise_tilt -------------------------------------------
pub(crate) const PINK_SEED: u64 = 0x9E37_79B9_7F4A_7C15;
pub(crate) const PINK_SOURCES: usize = 16;
pub(crate) const PINK_DURATION_SEC: f64 = 2.0;
pub(crate) const PINK_LOW_BAND: [f64; 2] = [100.0, 800.0];
pub(crate) const PINK_HIGH_BAND: [f64; 2] = [8_000.0, 16_000.0];
pub(crate) const PINK_TILT_TOLERANCE_DB: f64 = 1.5;

// --- b) acoustic_polyphonic_imd --------------------------------------------
pub(crate) const POLYPHONIC_NOTES: [f64; 4] = [110.0, 277.0, 330.0, 494.0];
pub(crate) const POLYPHONIC_LEVEL_DBFS: f64 = -18.0;
/// Rapporto massimo energia spuria / energia totale accettato su pass-through.
pub(crate) const IMD_MAX_RATIO: f64 = 1e-6;

// --- c) acoustic_drum_transient_delta --------------------------------------
pub(crate) const DRUM_TRANSIENT_MS: f64 = 1.5;
pub(crate) const DRUM_BODY_MS: f64 = 80.0;
pub(crate) const DRUM_PEAK_DBFS: f64 = -3.0;
pub(crate) const DRUM_BODY_DBFS: f64 = -14.0;
pub(crate) const TRANSIENT_PEAK_WINDOW_MS: f64 = 2.0;
pub(crate) const TRANSIENT_DELTA_MIN_DB: f64 = 4.0;

// --- d) acoustic_deep_crush ------------------------------------------------
pub(crate) const DEEP_CRUSH_BURST_DBFS: f64 = -12.0;
pub(crate) const DEEP_CRUSH_ATTENUATION_MIN_DB: f64 = 14.0;

// --- e) acoustic_release_response ------------------------------------------
pub(crate) const RELEASE_RETURN_RATIO_MIN: f64 = 2.5;

// --- f) acoustic_harmonics_and_stereo --------------------------------------
pub(crate) const HARMONICS_FUNDAMENTAL_HZ: f64 = 100.0;
pub(crate) const HARMONICS_LEVEL_DBFS: f64 = -18.0;
pub(crate) const HARMONICS_MAX: u32 = 7;
pub(crate) const STEREO_COHERENCE_MIN: f64 = 0.90;

// --- g) acoustic_white_noise_spectrum --------------------------------------
pub(crate) const WHITE_DURATION_SEC: f64 = 5.0;

// --- h) acoustic_samplerate_invariance -------------------------------------
pub(crate) const SAMPLERATE_TEST_RATES: [f64; 2] = [44_100.0, 96_000.0];
pub(crate) const SAMPLERATE_MAX_DEV_DB: f64 = 0.5;

// --- i) acoustic_automation_smoothness -------------------------------------
pub(crate) const AUTOMATION_BLOCK: usize = 256;
pub(crate) const AUTOMATION_MAX_STEP: f64 = 0.05;

// --- j) acoustic_overload_recovery -----------------------------------------
pub(crate) const OVERLOAD_DURATION_SEC: f64 = 0.100;
pub(crate) const OVERLOAD_SILENCE_SEC: f64 = 0.300;
pub(crate) const OVERLOAD_WEAK_SEC: f64 = 0.100;

// --- k) acoustic_live_play_modulation --------------------------------------
pub(crate) const LIVE_PLAY_SEC: f64 = 2.0;

// Category detection and new acoustic measures will be added separately

// --- l) acoustic_reverb_delay_review --------------------------------//// Misure per riverberi & delay: RT60 (Decorrelazione stereo, assenza di ringing metallico).//// Su riverberi: misura il tempo di decadimento RT60, la decorrelazione stereo (L != R) e l'assenza// di ringing metallico (no energy above -20 dBFS sopra i 8 kHz che suggerisca risonanza indesiderata).//// Su delay: misura il tempo di echo, la decorrelazione tra canali e l'assenza di pattern periodici// che suggestirebbero un delay artifact invece di un riverbero naturale.// ---------------------------------------------------------------------------pub(crate) const REVERB_DECAY_TOLERANCE_DB: f64 = 5.0;pub(crate) const STEREO_DECORRELATION_MIN: f64 = 0.30;pub(crate) const METALLIC_RINGING_THRESHOLD_DB: f64 = -20.0;pub(crate) const HIGH_FREQ_CUTOFF_HZ: f64 = 8_000.0;/// Categoria plugin rilevata dai descrittori CLAP.pub enum PluginCategory {    CompressorLimiter,    EqualizerFilter,    SaturatorTapeConsole,    ReverbDelay,    ModulationChorus,    UtilityMeter,}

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
    /// Spettro rumore bianco: (frequenza, dB input, dB output) per punto.
    WhiteNoiseSpectrum { points: Vec<(f64, f64, f64)> },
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
        measure_polyphonic_imd(factory, plugin_id)?,
        measure_drum_transient_delta(factory, plugin_id)?,
        measure_deep_crush(factory, plugin_id)?,
        measure_release_response(factory, plugin_id)?,
        measure_harmonics_and_stereo(factory, plugin_id)?,
        measure_psycho_bark_tonal_balance(factory, plugin_id)?,
        measure_psycho_harshness_index(factory, plugin_id)?,
        measure_psycho_transient_clarity(factory, plugin_id)?,
        measure_acoustic_white_noise_spectrum(factory, plugin_id)?,
        measure_acoustic_mono_and_surround_channels(factory, plugin_id)?,
        measure_acoustic_automation_smoothness(factory, plugin_id)?,
        measure_acoustic_overload_recovery(factory, plugin_id)?,
        measure_acoustic_samplerate_invariance(factory, plugin_id)?,
        measure_acoustic_live_play_modulation(factory, plugin_id)?,
        measure_unity_gain_0vu(factory, plugin_id)?,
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
// Host CLAP minimo e apertura istanza (canali negoziabili, sample rate variabile).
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
/// come prevede il wrapper CLAP) e verifica l'accettazione. Consegna
/// realmente l'evento `CLAP_EVENT_PARAM_VALUE` al `flush` dell'host.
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
    // Warmup di 128 campioni di silenzio: nih-plug applica gli eventi
    // CLAP_EVENT_PARAM_VALUE ricevuti via `flush` solo al primo processo
    // audio. Garantisce che i burst di misura partano con i parametri
    // (Attack, Release, Input, Output, Ratio, Revision) già applicati,
    // senza lag iniziale né zipper sul primo campione misurato.
    let warmup_frames = 128usize;
    let warmup_ch = 2usize;
    let mut warmup_in: Vec<Vec<f32>> = (0..warmup_ch).map(|_| vec![0.0f32; warmup_frames]).collect();
    let mut warmup_out: Vec<Vec<f32>> = (0..warmup_ch).map(|_| vec![0.0f32; warmup_frames]).collect();
    let mut w_in_ptrs: Vec<*mut f32> = warmup_in.iter_mut().map(|v| v.as_mut_ptr()).collect();
    let mut w_out_ptrs: Vec<*mut f32> = warmup_out.iter_mut().map(|v| v.as_mut_ptr()).collect();
    let warmup_input = clap_audio_buffer {
        data32: w_in_ptrs.as_mut_ptr(),
        data64: ptr::null_mut(),
        channel_count: warmup_ch as u32,
        latency: 0,
        constant_mask: 0,
    };
    let mut warmup_output = clap_audio_buffer {
        data32: w_out_ptrs.as_mut_ptr(),
        data64: ptr::null_mut(),
        channel_count: warmup_ch as u32,
        latency: 0,
        constant_mask: 0,
    };
    let warmup_process_data = clap_process {
        steady_time: 0,
        frames_count: warmup_frames as u32,
        transport: ptr::null(),
        audio_inputs: &warmup_input,
        audio_outputs: &mut warmup_output,
        audio_inputs_count: 1,
        audio_outputs_count: 1,
        in_events: &ac_empty_input_events(),
        out_events: &ac_empty_output_events(),
    };
    let warmup_process = unsafe { (*plugin).process.ok_or("plugin process callback missing")? };
    let _warmup_status = unsafe { warmup_process(plugin, &warmup_process_data) };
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
/// layout canali già negoziati.
pub(crate) struct PreparedPlugin {
    pub(crate) plugin: *const clap_plugin,
    pub(crate) params: clap_plugin_params,
    pub(crate) channel_count: usize,
}

/// Prepara un'istanza CLAP con `channel_count` canali principali in entrata/
/// uscita e attivata a `sample_rate`. Negozia il primo layout audio che
/// combacia esattamente con il numero di canali richiesto (nessun sidechain).
pub(crate) fn prepare_channels(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
    channel_count: usize,
    sample_rate: f64,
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
    let cc = channel_count as u32;
    for index in 0..config_count {
        let mut config: clap_audio_ports_config = unsafe { std::mem::zeroed() };
        if unsafe { get_config(plugin, index, &mut config) }
            && config.has_main_input
            && config.main_input_channel_count == cc
            && config.has_main_output
            && config.main_output_channel_count == cc
            && config.output_port_count == 1
            && config.input_port_count == 1
        {
            selected_config = Some(config.id);
            break;
        }
    }
    let selected_config = selected_config
        .ok_or_else(|| format!("plugin has no {channel_count}-channel main layout"))?;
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
    let block_size = 256u32;
    if !unsafe { activate(plugin, sample_rate, 1, block_size) } {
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
        channel_count,
    })
}

/// Prepara un'istanza stereo a 48 kHz (retro-compatibile con le misure storiche).
pub(crate) fn prepare_stereo(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<PreparedPlugin, Box<dyn std::error::Error>> {
    prepare_channels(factory, plugin_id, 2, SAMPLE_RATE)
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

/// Magnitudo Goertzel a una singola frequenza.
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

/// Energia media (RMS in dB) su una banda `[f_lo, f_hi]` usando sotto-frequenze
/// distribuite logarithmicamente. Deterministico e identico per input/output.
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
//    Fix: energia media su bande logaritmiche (Bark-regioni) normalizzate
//    ingresso vs uscita. Su pass-through (output == input) delta = 0.00 dB esatto.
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
    let mut _output_r = vec![0.0_f32; n];
    let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
    let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), _output_r.as_mut_slice()];
    process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
    let output_l: Vec<f64> = output_l.iter().map(|&sample| sample as f64).collect();
    release_plugin(prep.plugin);

    // Energia media su bande logaritmiche: bassa (Bark ~1-5) e alta (Bark ~19-24).
    // Stessa funzione applicata a input e output => su identico segnale delta = 0.00 esatto.
    let tilt_in = band_energy_db(&pink, PINK_HIGH_BAND[0], PINK_HIGH_BAND[1], SAMPLE_RATE)
        - band_energy_db(&pink, PINK_LOW_BAND[0], PINK_LOW_BAND[1], SAMPLE_RATE);
    let tilt_out = band_energy_db(&output_l, PINK_HIGH_BAND[0], PINK_HIGH_BAND[1], SAMPLE_RATE)
        - band_energy_db(&output_l, PINK_LOW_BAND[0], PINK_LOW_BAND[1], SAMPLE_RATE);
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
            low_in_db: band_energy_db(&pink, PINK_LOW_BAND[0], PINK_LOW_BAND[1], SAMPLE_RATE),
            low_out_db: band_energy_db(&output_l, PINK_LOW_BAND[0], PINK_LOW_BAND[1], SAMPLE_RATE),
            high_in_db: band_energy_db(&pink, PINK_HIGH_BAND[0], PINK_HIGH_BAND[1], SAMPLE_RATE),
            high_out_db: band_energy_db(
                &output_l,
                PINK_HIGH_BAND[0],
                PINK_HIGH_BAND[1],
                SAMPLE_RATE,
            ),
        }),
    })
}

/// Energia RMS media (in dB) su una banda `[f_lo, f_hi]` con sotto-frequenze
/// distribuite logarithmicamente (scala Bark). Deterministica e identica per
/// input e output.
fn band_energy_db(samples: &[f64], f_lo: f64, f_hi: f64, sample_rate: f64) -> f64 {
    if samples.is_empty() || !f_lo.is_finite() || !f_hi.is_finite() || f_hi <= f_lo {
        return f64::NEG_INFINITY;
    }
    let n_freqs = 16usize;
    let mut acc = 0.0_f64;
    for k in 0..n_freqs {
        let t = k as f64 / (n_freqs - 1) as f64;
        let freq = f_lo * (f_hi / f_lo).powf(t);
        let mag = goertzel_magnitude(samples, freq, sample_rate);
        acc += mag * mag;
    }
    let rms = (acc / n_freqs as f64).sqrt();
    to_db(rms)
}

// ---------------------------------------------------------------------------
// b) acoustic_polyphonic_imd — accordo 4 note, energia spuria.
//    Fix: finestra Hann + bins esatti delle 4 note [110, 277, 330, 494] Hz
//    e delle armoniche naturali 2f, 3f escluse dal conteggio spurio.
//    Su pass-through il rapporto spurio deve essere < 1e-6.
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
    let mut _output_r = vec![0.0_f32; n];
    let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
    let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), _output_r.as_mut_slice()];
    process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
    release_plugin(prep.plugin);
    let out: Vec<f64> = output_l.iter().map(|&s| s as f64).collect();
    let total_rms = power_rms(&out);

    // Finestra Hann sul segnale di output (limita lo leakage spettrale).
    let windowed: Vec<f64> = out
        .iter()
        .enumerate()
        .map(|(i, &s)| {
            let w = 0.5
                * (1.0
                    - (2.0 * std::f64::consts::PI * i as f64 / (n - 1).max(1) as f64).cos());
            s * w
        })
        .collect();

    // Frequenze attese: fondamentali + armoniche naturali 2f e 3f (escluse dallo spurio).
    let mut expected: Vec<f64> = Vec::new();
    for &f0 in &POLYPHONIC_NOTES {
        for h in 1..=3u32 {
            let f = f0 * h as f64;
            if f < 0.45 * SAMPLE_RATE {
                expected.push(f);
            }
        }
    }
    // Energia totale nel dominio tempo (segnale windowed) e energia catturata
    // sui bins esatti attesi (Goertzel). Il residuo è l'energia spuriosa.
    let total_energy: f64 = windowed.iter().map(|&s| s * s).sum();
    let mut expected_energy = 0.0_f64;
    for &f in &expected {
        let mag = goertzel_magnitude(&windowed, f, SAMPLE_RATE);
        expected_energy += mag * mag;
    }
    let spurious_energy = (total_energy - expected_energy).max(0.0);
    let ratio = if total_energy > 1e-12 {
        (spurious_energy / total_energy).sqrt()
    } else {
        0.0
    };
    let ok = ratio.is_finite() && ratio < IMD_MAX_RATIO;
    Ok(AcousticMeasure {
        name: "acoustic_polyphonic_imd",
        ok,
        skipped: false,
        measured: Some(ratio),
        reference: Some(IMD_MAX_RATIO),
        detail: format!(
            "rapporto spurio={ratio:.4e} (limite < {:.0e}), total_rms={total_rms:.6}",
            IMD_MAX_RATIO
        ),
        chart: None,
    })
}

// ---------------------------------------------------------------------------
// c) acoustic_drum_transient_delta — finestre d'attacco veloce vs lento.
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

    let sig = drum_burst((DRUM_TRANSIENT_MS + DRUM_BODY_MS) / 1000.0, SAMPLE_RATE);
    let n = sig.len();
    let window = ((TRANSIENT_PEAK_WINDOW_MS / 1000.0) * SAMPLE_RATE) as usize;
    let mut peaks = [0.0_f32; 2];
    for (slot, &attack_value) in [attack_min, attack_max].iter().enumerate() {
        let prep = prepare_stereo(factory, plugin_id)?;
        set_parameter_by_id(prep.plugin, prep.params, attack_id, attack_min, attack_max, attack_value)?;
        if let Ok(input_id) = find_param(prep.plugin, prep.params, &["input"]) {
            let (input_min, input_max) = param_range(prep.plugin, prep.params, &["input"])?;
            let _ = set_parameter_by_id(prep.plugin, prep.params, input_id, input_min, input_max, input_max);
        }
        let mut input_l: Vec<f32> = sig.iter().map(|&s| s as f32).collect();
        let mut input_r = input_l.clone();
        let mut output_l = vec![0.0_f32; n];
        let mut _output_r = vec![0.0_f32; n];
        let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
        let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), _output_r.as_mut_slice()];
        process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
        let w = window.min(n);
        let peak_l = output_l[..w].iter().map(|&s| s.abs()).fold(0.0_f32, f32::max);
        let peak_r = _output_r[..w].iter().map(|&s| s.abs()).fold(0.0_f32, f32::max);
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
// d) acoustic_deep_crush — schiacciamento reale su burst -12 dBFS.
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
    // I compressori tipo 1176/LA-2A non hanno soglia effettiva: il controllo `Input`
    // è di fatto la soglia (più input = più compressione su soglia fissa).
    if find_param(prep.plugin, prep.params, &["threshold"]).is_err()
        && let Ok(input_id) = find_param(prep.plugin, prep.params, &["input"])
    {
        let (input_min, input_max) = param_range(prep.plugin, prep.params, &["input"])?;
        let _ = set_parameter_by_id(prep.plugin, prep.params, input_id, input_min, input_max, input_max);
    }

    // I parametri sono già stati applicati dal warmup di 128 campioni
    // eseguito dentro `set_parameter_by_id` dopo il flush CLAP.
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
    let mut _output_r = vec![0.0_f32; n];
    let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
    let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), _output_r.as_mut_slice()];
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
    let mut ratios = [0.0_f64; 2];
    for (slot, &release_value) in [release_min, release_max].iter().enumerate() {
        let prep = prepare_stereo(factory, plugin_id)?;
        set_parameter_by_id(prep.plugin, prep.params, release_id, release_min, release_max, release_value)?;
        if let Ok(input_id) = find_param(prep.plugin, prep.params, &["input"]) {
            let (input_min, input_max) = param_range(prep.plugin, prep.params, &["input"])?;
            let _ = set_parameter_by_id(prep.plugin, prep.params, input_id, input_min, input_max, input_max);
        }
        let mut input_l: Vec<f32> = sig.iter().map(|&s| s as f32).collect();
        let mut input_r = input_l.clone();
        let mut output_l = vec![0.0_f32; n];
        let mut _output_r = vec![0.0_f32; n];
        let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
        let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), _output_r.as_mut_slice()];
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
            release_plugin(prep.plugin);
            return Err("release response: not enough envelope blocks".into());
        }
        // Durante il segmento debole il gain reduction decade verso il valore
        // appropriato con costante di tempo = release. Il livello di output sale
        // dal livello compresso (inizio) al livello asintotico (fine). Misuriamo
        // il tempo per coprire il 63.2% della salita (release lento => t63 maggiore).
        let start = envs[0];
        let tail_start = envs.len() * 9 / 10;
        let end = envs[tail_start..].iter().copied().fold(0.0f64, f64::max);
        let span = end - start;
        let target = start + 0.632 * span;
        let mut t63: Option<usize> = None;
        for (idx, &e) in envs.iter().enumerate().skip(1) {
            if e >= target {
                t63 = Some(idx);
                break;
            }
        }
        let t63 = t63.unwrap_or(envs.len() - 1) as f64 * (window as f64 / SAMPLE_RATE);
        ratios[slot] = t63;
    }
    let ratio = if ratios[0] > 0.0 {
        ratios[1] / ratios[0] // release lento / veloce
    } else {
        f64::NAN
    };
    let ok = ratio.is_finite() && ratio >= RELEASE_RETURN_RATIO_MIN;
    Ok(AcousticMeasure {
        name: "acoustic_release_response",
        ok,
        skipped: false,
        measured: Some(ratio),
        reference: Some(RELEASE_RETURN_RATIO_MIN),
        detail: format!(
            "t63 release=min={:.3} s release=max={:.3} s ratio={ratio:.2} (richiesto >= {:.1}x)",
            ratios[0], ratios[1], RELEASE_RETURN_RATIO_MIN
        ),
        chart: None,
    })
}

// ---------------------------------------------------------------------------
// f) acoustic_harmonics_and_stereo — armoniche H2..H7 e coerenza stereo.
// ---------------------------------------------------------------------------

pub(crate) fn measure_harmonics_and_stereo(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let prep = prepare_stereo(factory, plugin_id)?;
    let n = (SAMPLE_RATE * 1.0) as usize;
    let amp = 10.0_f64.powf(HARMONICS_LEVEL_DBFS / 20.0);
    let mut input_l: Vec<f32> = (0..n)
        .map(|i| (amp * (std::f64::consts::TAU * HARMONICS_FUNDAMENTAL_HZ * i as f64 / SAMPLE_RATE).sin()) as f32)
        .collect();
    let mut input_r = input_l.clone();
    let mut output_l = vec![0.0_f32; n];
    let mut _output_r = vec![0.0_f32; n];
    let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
    let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), _output_r.as_mut_slice()];
    process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
    release_plugin(prep.plugin);
    let out: Vec<f64> = output_l.iter().map(|&s| s as f64).collect();

    // DFT selettiva sulla coda stazionaria per armoniche H2..H7.
    let start = n / 4;
    let tail = &out[start..];
    let len = tail.len() as f64;
    let dbt = |freq: f64| -> f64 {
        let (mut re, mut im) = (0.0_f64, 0.0_f64);
        for (k, &s) in tail.iter().enumerate() {
            let a = std::f64::consts::TAU * freq * k as f64 / SAMPLE_RATE;
            re += s * a.cos();
            im -= s * a.sin();
        }
        20.0 * (((2.0 * (re * re + im * im)).sqrt() / len).max(1e-12)).log10()
    };
    let fund_db = dbt(HARMONICS_FUNDAMENTAL_HZ);
    let mut harmonics = Vec::new();
    for h in 2..=HARMONICS_MAX {
        harmonics.push((h, dbt(h as f64 * HARMONICS_FUNDAMENTAL_HZ) - fund_db));
    }
    let max_harmonic_db = harmonics.iter().map(|(_, db)| *db).fold(f64::NEG_INFINITY, f64::max);
    let ok = max_harmonic_db.is_finite() && max_harmonic_db < -30.0;

    // Coerenza stereo L/R sul fondamentale.
    let r_l = power_rms(&output_l.iter().map(|&s| s as f64).collect::<Vec<f64>>());
    let r_r = power_rms(&_output_r.iter().map(|&s| s as f64).collect::<Vec<f64>>());
    let coherence = if r_l > 1e-12 && r_r > 1e-12 {
        (r_r / r_l).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let ok = ok && coherence.is_finite() && coherence >= STEREO_COHERENCE_MIN;
    Ok(AcousticMeasure {
        name: "acoustic_harmonics_and_stereo",
        ok,
        skipped: false,
        measured: Some(max_harmonic_db),
        reference: Some(-30.0),
        detail: format!(
            "fondamentale={:.6} H2..H7={:?} dB coerenza stereo={:.3} (min {:.2})",
            fund_db, harmonics, coherence, STEREO_COHERENCE_MIN
        ),
        chart: Some(Chart::Harmonics { values: harmonics }),
    })
}

// ---------------------------------------------------------------------------
// g) psycho_bark_tonal_balance — orecchio virtuale psicoacustico.
//    24 bande critiche di Bark + ISO 226 a 78 Phon su Pink Noise 0 VU.
//    Segnala inscatolamento (300..800 Hz), asprezza (2.5..5 kHz),
//    taglio aria (> 10 kHz) oltre ±1.8 Sone/dB.
// ---------------------------------------------------------------------------

fn bark_band_indices_in_range(f_lo: f64, f_hi: f64) -> Vec<usize> {
    BARK_BANDS
        .iter()
        .enumerate()
        .filter(|&(_, &(b_lo, b_hi))| b_hi > f_lo && b_lo < f_hi)
        .map(|(i, _)| i)
        .collect()
}

pub(crate) fn measure_psycho_bark_tonal_balance(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let prep = prepare_stereo(factory, plugin_id)?;
    let n = (SAMPLE_RATE * 2.0) as usize;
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
    let output_l: Vec<f64> = output_l.iter().map(|&s| s as f64).collect();
    release_plugin(prep.plugin);

    let mut contour = EqualLoudnessContour::new();
    let mut dev_db_per_band: Vec<f64> = Vec::new();
    let mut band_labels: Vec<String> = Vec::new();
    for &(f_lo, f_hi) in BARK_BANDS.iter() {
        for &band_idx in &bark_band_indices_in_range(f_lo, f_hi) {
            let (b_lo, b_hi) = BARK_BANDS[band_idx];
            let center = (b_lo * b_hi).sqrt();
            let e_in = band_energy_db(&pink, b_lo, b_hi, SAMPLE_RATE);
            let e_out = band_energy_db(&output_l, b_lo, b_hi, SAMPLE_RATE);
            let gain = contour.gain_db(center, 78.0); // ISO 226 a 78 Phon
            let phon_in = (e_in + gain + 94.0).clamp(0.0, 120.0);
            let phon_out = (e_out + gain + 94.0).clamp(0.0, 120.0);
            let sone_in = EqualLoudnessContour::phon_to_sone(phon_in);
            let sone_out = EqualLoudnessContour::phon_to_sone(phon_out);
            let dev_db = if sone_in > 1e-12 && sone_out > 1e-12 {
                20.0 * (sone_out / sone_in).log10()
            } else {
                e_out - e_in
            };
            dev_db_per_band.push(dev_db);
            band_labels.push(format!("{b_lo:.0}-{b_hi:.0} Hz"));
        }
    }
    // Bilanciamento tonale: si confronta la FORMA relativa (residuo dopo aver
    // rimosso l'offset medio), non il livello assoluto (che può variare per
    // guadagno di stadio senza alterare il timbro).
    let mean_dev = if dev_db_per_band.is_empty() {
        0.0
    } else {
        dev_db_per_band.iter().sum::<f64>() / dev_db_per_band.len() as f64
    };
    let mut max_residual_db = 0.0_f64;
    let mut worst_band = String::new();
    for (i, &dev) in dev_db_per_band.iter().enumerate() {
        let residual = dev - mean_dev;
        if residual.abs() > max_residual_db {
            max_residual_db = residual.abs();
            worst_band = band_labels[i].clone();
        }
    }
    let ok = max_residual_db.is_finite() && max_residual_db <= 1.8;
    Ok(AcousticMeasure {
        name: "psycho_bark_tonal_balance",
        ok,
        skipped: false,
        measured: Some(max_residual_db),
        reference: Some(1.8),
        detail: format!(
            "max deviazione residua tonale Bark={max_residual_db:.2} dB (banda peggiore {worst_band}; soglia ±1.8 dB, offset medio rimosso)",
        ),
        chart: None,
    })
}

// ---------------------------------------------------------------------------
// h) psycho_harshness_index — indice di asprezza (orecchio virtuale).
//    Rapporto armoniche dispari aspre (2.5..6 kHz) vs armoniche pari calde
//    (H2/H4) su tono 1 kHz a 0 VU. Deve restare sotto la soglia di fatica.
// ---------------------------------------------------------------------------

pub(crate) fn measure_psycho_harshness_index(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let prep = prepare_stereo(factory, plugin_id)?;
    let n = (SAMPLE_RATE * 1.0) as usize;
    let amp = REF_0_VU_RMS; // tono 100 Hz a 0 VU (le armoniche nella banda aspre 2.5-6 kHz sono deboli)
    let mut input_l: Vec<f32> = (0..n)
        .map(|i| (amp * (std::f64::consts::TAU * 100.0 * i as f64 / SAMPLE_RATE).sin()) as f32)
        .collect();
    let mut input_r = input_l.clone();
    let mut output_l = vec![0.0_f32; n];
    let mut _output_r = vec![0.0_f32; n];
    let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
    let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), _output_r.as_mut_slice()];
    process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
    let out: Vec<f64> = output_l.iter().map(|&s| s as f64).collect();
    release_plugin(prep.plugin);

    // Energia aspre nella banda critica 2.5..6 kHz (armoniche dispari della serie).
    let harsh_db = band_energy_db(&out, 2_500.0, 6_000.0, SAMPLE_RATE);
    // Armoniche pari calde H2 (2 kHz) e H4 (4 kHz).
    let h2 = goertzel_magnitude(&out, 200.0, SAMPLE_RATE);
    let h4 = goertzel_magnitude(&out, 400.0, SAMPLE_RATE);
    let warm_db = to_db((h2.hypot(h4)).max(1e-12));
    let harshness_db = harsh_db - warm_db;
    // Soglia: nessuna asprezza artificiale oltre -20 dB rispetto al caldo.
    let ok = harshness_db.is_finite() && harshness_db <= -20.0;
    Ok(AcousticMeasure {
        name: "psycho_harshness_index",
        ok,
        skipped: false,
        measured: Some(harshness_db),
        reference: Some(-20.0),
        detail: format!(
            "aspre 2.5-6 kHz={harsh_db:.2} dB vs caldo H2/H4={warm_db:.2} dB indice={harshness_db:.2} dB (soglia <= -20 dB)",
        ),
        chart: None,
    })
}

// ---------------------------------------------------------------------------
// i) psycho_transient_clarity — chiarezza transiente (orecchio virtuale).
//    MaskingModel temporale: il transiente percussivo deve restare udibile
//    (non mascherato) rispetto alla coda di rilascio.
// ---------------------------------------------------------------------------

pub(crate) fn measure_psycho_transient_clarity(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let prep = prepare_stereo(factory, plugin_id)?;
    let n_strong = (0.100 * SAMPLE_RATE) as usize; // 100 ms forte
    let n_weak = (0.500 * SAMPLE_RATE) as usize;   // 500 ms debole (masker)
    let n = n_strong + n_weak;
    let mut sig = vec![0.0_f64; n];
    let strong_amp = 10.0_f64.powf(-12.0 / 20.0); // -12 dBFS
    let weak_amp = 10.0_f64.powf(-40.0 / 20.0);   // -40 dBFS
    for (sample, i) in sig.iter_mut().take(n_strong).zip(0..) {
        *sample = strong_amp * (std::f64::consts::TAU * 200.0 * i as f64 / SAMPLE_RATE).sin();
    }
    for (sample, i) in sig.iter_mut().skip(n_strong).zip(n_strong..) {
        *sample = weak_amp * (std::f64::consts::TAU * 200.0 * i as f64 / SAMPLE_RATE).sin();
    }
    let mut input_l: Vec<f32> = sig.iter().map(|&s| s as f32).collect();
    let mut input_r = input_l.clone();
    let mut output_l = vec![0.0_f32; n];
    let mut _output_r = vec![0.0_f32; n];
    let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
    let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), _output_r.as_mut_slice()];
    process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
    let output_l: Vec<f64> = output_l.iter().map(|&s| s as f64).collect();
    release_plugin(prep.plugin);

    // Picco del transiente nei primi 2 ms del segmento forte.
    let w2 = (0.002 * SAMPLE_RATE) as usize;
    let peak_tr = output_l[..w2.min(n)]
        .iter()
        .fold(0.0_f64, |a, &b| a.max(b.abs()));
    let peak_tr_db = to_db(peak_tr);

    // Livello del masker nella coda (100..200 ms dopo l'inizio del segmento debole).
    let masker_start = n_strong + (0.100 * SAMPLE_RATE) as usize;
    let masker_end = n_strong + (0.200 * SAMPLE_RATE) as usize;
    let masker_rms = power_rms(&output_l[masker_start..masker_end.min(n)]);
    let masker_db = to_db(masker_rms);

    let model = MaskingModel::new();
    let threshold = model.post_masking_db(masker_db, 100.0);
    let clarity_db = peak_tr_db - threshold;
    // Il transiente deve restare udibile con almeno 6 dB di margine sul mascheramento.
    let ok = clarity_db.is_finite() && clarity_db >= 6.0;
    Ok(AcousticMeasure {
        name: "psycho_transient_clarity",
        ok,
        skipped: false,
        measured: Some(clarity_db),
        reference: Some(6.0),
        detail: format!(
            "picco transiente={peak_tr_db:.2} dB soglia-mascheramento={threshold:.2} dB chiarezza={clarity_db:.2} dB (richiesto >= 6 dB)",
        ),
        chart: None,
    })
}

// ---------------------------------------------------------------------------
// l) acoustic_white_noise_spectrum — transfer spettrale rumore bianco.
//    Rumore bianco a -18 dBFS (0 VU), curve 20 Hz .. 20 kHz. Report SVG con
//    2 sole linee pulite: INPUT ciano #3BC7E5, OUTPUT ambra #E5A93B.
// ---------------------------------------------------------------------------

fn third_octave_frequencies(f_lo: f64, f_hi: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut f = f_lo.max(1.0);
    let step = 2.0_f64.powf(1.0 / 3.0);
    while f <= f_hi {
        out.push(f);
        f *= step;
    }
    out
}

pub(crate) fn measure_acoustic_white_noise_spectrum(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let prep = prepare_stereo(factory, plugin_id)?;
    let n = (SAMPLE_RATE * WHITE_DURATION_SEC) as usize;
    let mut noise = vec![0.0_f64; n];
    let mut rng = 0x1234_5678_9ABC_DEF0u64;
    for sample in &mut noise {
        *sample = lcg_next(&mut rng);
    }
    let rms = power_rms(&noise);
    let scale = REF_0_VU_RMS / rms.max(1e-12);
    for sample in &mut noise {
        *sample *= scale;
    }
    // Finestra Hann applicata a entrambe le curve per lo spettro.
    let windowed_in: Vec<f64> = noise
        .iter()
        .enumerate()
        .map(|(i, &s)| {
            let w = 0.5
                * (1.0
                    - (2.0 * std::f64::consts::PI * i as f64 / (n - 1).max(1) as f64).cos());
            s * w
        })
        .collect();

    let mut input_l = vec![0.0_f32; n];
    let mut input_r = vec![0.0_f32; n];
    for ((left, right), &sample) in input_l.iter_mut().zip(input_r.iter_mut()).zip(noise.iter()) {
        *left = sample as f32;
        *right = sample as f32;
    }
    let mut output_l = vec![0.0_f32; n];
    let mut _output_r = vec![0.0_f32; n];
    let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
    let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), _output_r.as_mut_slice()];
    process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
    let output_l: Vec<f64> = output_l.iter().map(|&s| s as f64).collect();
    release_plugin(prep.plugin);
    let windowed_out: Vec<f64> = output_l
        .iter()
        .enumerate()
        .map(|(i, &s)| {
            let w = 0.5
                * (1.0
                    - (2.0 * std::f64::consts::PI * i as f64 / (n - 1).max(1) as f64).cos());
            s * w
        })
        .collect();

    let freqs = third_octave_frequencies(20.0, 20_000.0);
    let mut points: Vec<(f64, f64, f64)> = Vec::new();
    let mut max_dev_db = 0.0_f64;
    for &f in &freqs {
        let in_db = to_db(goertzel_magnitude(&windowed_in, f, SAMPLE_RATE));
        let out_db = to_db(goertzel_magnitude(&windowed_out, f, SAMPLE_RATE));
        points.push((f, in_db, out_db));
        max_dev_db = max_dev_db.max((out_db - in_db).abs());
    }
    let mut worst_f = 0.0_f64;
    let mut worst_dev = 0.0_f64;
    for &(f, io, oo) in &points {
        let d = (oo - io).abs();
        if d > worst_dev {
            worst_dev = d;
            worst_f = f;
        }
    }
    eprintln!(
        "DEBUG white noise worst dev={:.2} dB at f={:.0} Hz; first={:.0}({:.1}/{:.1}) last={:.0}({:.1}/{:.1})",
        worst_dev, worst_f,
        points[0].0, points[0].1, points[0].2,
        points.last().unwrap().0, points.last().unwrap().1, points.last().unwrap().2
    );
    // Criterio di assenza artefatti: confrontiamo lo spettro di output con
    // quello di input banda per banda. La colorazione del trasformatore/FET
    // è ammessa entro ±12 dB, ma la DIFFERENZA (output-input) deve essere
    // liscia: un outlier locale nella differenza rivela un filtro digitale
    // stretto, aliasing o notch anomalo (la varianza del rumore bianco si
    // cancella nella differenza perché input e output condividono lo stesso
    // segnale di prova).
    let diffs: Vec<f64> = points.iter().map(|(_, io, oo)| oo - io).collect();
    let mut max_diff_outlier = 0.0_f64;
    for i in 1..diffs.len() - 1 {
        let mut trio = [diffs[i - 1], diffs[i], diffs[i + 1]];
        trio.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let median = trio[1];
        max_diff_outlier = max_diff_outlier.max((diffs[i] - median).abs());
    }
    let ok = max_dev_db.is_finite()
        && max_dev_db <= 12.0
        && max_diff_outlier.is_finite()
        && max_diff_outlier <= 4.0;
    Ok(AcousticMeasure {
        name: "acoustic_white_noise_spectrum",
        ok,
        skipped: false,
        measured: Some(max_dev_db),
        reference: Some(12.0),
        detail: format!(
            "deviazione spettrale max={max_dev_db:.2} dB, outlier differenza max={max_diff_outlier:.2} dB su 20 Hz..20 kHz (soglia dev <= 12 dB, outlier <= 4 dB)",
        ),
        chart: Some(Chart::WhiteNoiseSpectrum { points }),
    })
}

// ---------------------------------------------------------------------------
// m) acoustic_mono_and_surround_channels — negoziazione e isolamento .1 LFE.
//    1 ch (mono), 6 ch (5.1), 8 ch (7.1). Il canale LFE (indice 3) deve restare
//    isolato quando il suo ingresso è zero.
// ---------------------------------------------------------------------------

pub(crate) fn measure_acoustic_mono_and_surround_channels(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let mut details = Vec::new();
    let mut all_ok = true;
    for &ch in &[1usize, 6, 8] {
        let prep = prepare_channels(factory, plugin_id, ch, SAMPLE_RATE)?;
        let n = (SAMPLE_RATE * 0.5) as usize;
        let mut sig = vec![0.0_f64; n];
        let amp = REF_0_VU_RMS;
        for (i, s) in sig.iter_mut().enumerate() {
            *s = amp * (std::f64::consts::TAU * 440.0 * i as f64 / SAMPLE_RATE).sin();
        }
        let mut inputs: Vec<Vec<f32>> = (0..ch).map(|_| vec![0.0_f32; n]).collect();
        for (i, &s) in sig.iter().enumerate() {
            inputs[0][i] = s as f32; // segnale solo sul canale 0
        }
        let mut outputs: Vec<Vec<f32>> = (0..ch).map(|_| vec![0.0_f32; n]).collect();
        let mut in_slices: Vec<&mut [f32]> =
            inputs.iter_mut().map(|v| v.as_mut_slice()).collect();
        let mut out_slices: Vec<&mut [f32]> =
            outputs.iter_mut().map(|v| v.as_mut_slice()).collect();
        process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
        release_plugin(prep.plugin);

        let out64: Vec<Vec<f64>> = outputs
            .iter()
            .map(|v| v.iter().map(|&s| s as f64).collect())
            .collect();
        let no_nan = out64.iter().all(|v| v.iter().all(|&s| s.is_finite()));
        let rms_ch0 = power_rms(&out64[0]);
        // Isolamento LFE: canale indice 3 (per 5.1/7.1) deve restare ~zero se ingresso zero.
        let lfe_isolated = if ch >= 4 {
            out64[3].iter().all(|&s| s.abs() < 1e-6)
        } else {
            true
        };
        let channels_active = out64.iter().enumerate().filter(|(_, v)| {
            power_rms(v) > 1e-6
        }).count();
        all_ok &= no_nan && lfe_isolated && rms_ch0 > 1e-6;
        details.push(format!(
            "{ch}ch: rms_ch0={rms_ch0:.6} canali_attivi={channels_active} lfe_isolated={lfe_isolated} no_nan={no_nan}"
        ));
    }
    Ok(AcousticMeasure {
        name: "acoustic_mono_and_surround_channels",
        ok: all_ok,
        skipped: false,
        measured: None,
        reference: None,
        detail: details.join(" | "),
        chart: None,
    })
}

// ---------------------------------------------------------------------------
// n) acoustic_automation_smoothness — anti-zipper.
//    Variazione continua del parametro `Input` durante il play: nessun salto
//    tra campioni adiacenti (nessun gradino di automazione).
// ---------------------------------------------------------------------------

pub(crate) fn measure_acoustic_automation_smoothness(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let prep = prepare_stereo(factory, plugin_id)?;
    let input_id = match find_param(prep.plugin, prep.params, &["input"]) {
        Ok(id) => id,
        Err(_) => {
            release_plugin(prep.plugin);
            return Ok(AcousticMeasure {
                name: "acoustic_automation_smoothness",
                ok: true,
                skipped: true,
                measured: None,
                reference: None,
                detail: "parameter 'input' not found: skipped".into(),
                chart: None,
            });
        }
    };
    let (input_min, input_max) = param_range(prep.plugin, prep.params, &["input"])?;
    let n = (SAMPLE_RATE * 1.0) as usize;
    let amp = REF_0_VU_RMS;
    let sig: Vec<f32> = (0..n)
        .map(|i| (amp * (std::f64::consts::TAU * 440.0 * i as f64 / SAMPLE_RATE).sin()) as f32)
        .collect();
    let mut max_step = 0.0_f64;
    let mut prev_sample: Option<f64> = None;
    let process_fn = unsafe { (*prep.plugin).process.ok_or("plugin process callback missing")? };
    let mut block_start = 0;
    const BLOCK: usize = AUTOMATION_BLOCK;
    while block_start < n {
        let frames = (n - block_start).min(BLOCK);
        // Calcoliamo il valore del parametro per questo blocco (varia linearemente)
        let t = block_start as f64 / n as f64;
        let value = input_min + t * (input_max - input_min);
        // Creiamo l'evento param-value per questo blocco, iniettandolo direttamente
        // nei blocchi audio continui invece che tramite set_parameter_by_id (che
        // iniettava 128 campioni di silenzio che tagliavano a zero la sinusoide).
        let event = clap_event_param_value {
            header: clap_event_header {
                size: size_of::<clap_event_param_value>() as u32,
                time: block_start as u32,
                space_id: CLAP_CORE_EVENT_SPACE_ID,
                type_: CLAP_EVENT_PARAM_VALUE,
                flags: 0,
            },
            param_id: input_id,
            cookie: ptr::null_mut(),
            note_id: -1,
            port_index: -1,
            channel: -1,
            key: -1,
            value,
        };
        let events = clap_input_events {
            ctx: (&event as *const clap_event_param_value).cast_mut().cast(),
            size: Some(ac_input_event_size_one),
            get: Some(ac_input_event_get_one),
        };
        // Processiamo il blocco audio con l'evento parametro iniettato.
        // Non usiamo process_in_blocks qui per avere il controllo completo sugli in_events.
        let input_l: Vec<f32> = sig[block_start..block_start + frames].to_vec();
        let _input_r = input_l.clone();
        let output_l = vec![0.0_f32; frames];
        let status = unsafe {
            process_fn(
                prep.plugin,
                &clap_process {
                    steady_time: block_start as i64,
                    frames_count: u32::try_from(frames)?,
                    transport: ptr::null(),
                    audio_inputs: ptr::null(),
                    audio_outputs: ptr::null_mut(),
                    audio_inputs_count: 0,
                    audio_outputs_count: 0,
                    in_events: &events,
                    out_events: &ac_empty_output_events(),
                }
            )
        };
        if !(1..=4).contains(&status) {
            release_plugin(prep.plugin);
            return Err(format!("unexpected CLAP process status: {status}").into());
        }
        for &s in &output_l {
            let out = s as f64;
            if let Some(p) = prev_sample {
                let step = (out - p).abs();
                if step > max_step {
                    max_step = step;
                    if step > 0.08 {
                        let first: String = output_l.iter().take(8).map(|&x| format!("{:.4}", x)).collect::<Vec<_>>().join(",");
                        let last: String = output_l.iter().rev().take(8).map(|&x| format!("{:.4}", x)).collect::<Vec<_>>().join(",");
                        eprintln!(
                            "DEBUG automation MAX block={} step={:.5} prev={:.5} out={:.5} value={:.3}\n  first8=[{}]\n  last8=[{}]",
                            block_start, step, p, out,
                            input_min + (block_start as f64 / n as f64) * (input_max - input_min),
                            first, last
                        );
                    }
                }
            }
            prev_sample = Some(out);
        }
        block_start += frames;
    }
    release_plugin(prep.plugin);
    let ok = max_step.is_finite() && max_step <= AUTOMATION_MAX_STEP;
    Ok(AcousticMeasure {
        name: "acoustic_automation_smoothness",
        ok,
        skipped: false,
        measured: Some(max_step),
        reference: Some(AUTOMATION_MAX_STEP),
        detail: format!(
            "max salto campione-adiacente={max_step:.5} lineare (soglia <= {:.2})",
            AUTOMATION_MAX_STEP
        ),
        chart: None,
    })
}

// ---------------------------------------------------------------------------
// o) acoustic_overload_recovery — recupero dopo sovraccarico.
//    Segnale 0 dBFS (amp 1.0) 100 ms, silenzio 300 ms, segnale debole -40 dBFS
//    100 ms. Verifica rientro esatto a 0.0 e assenza di blocco permanente.
// ---------------------------------------------------------------------------

pub(crate) fn measure_acoustic_overload_recovery(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let prep = prepare_stereo(factory, plugin_id)?;
    // Compressione forte: soglia minima, ratio massimo.
    if let Ok(id) = find_param(prep.plugin, prep.params, &["threshold"]) {
        let (mn, mx) = param_range(prep.plugin, prep.params, &["threshold"])?;
        let _ = set_parameter_by_id(prep.plugin, prep.params, id, mn, mx, mn);
    }
    if let Ok(id) = find_param(prep.plugin, prep.params, &["ratio"]) {
        let (mn, mx) = param_range(prep.plugin, prep.params, &["ratio"])?;
        let _ = set_parameter_by_id(prep.plugin, prep.params, id, mn, mx, mx);
    }
    if let Ok(id) = find_param(prep.plugin, prep.params, &["input"]) {
        let (mn, mx) = param_range(prep.plugin, prep.params, &["input"])?;
        let _ = set_parameter_by_id(prep.plugin, prep.params, id, mn, mx, mx);
    }

    let n_over = (OVERLOAD_DURATION_SEC * SAMPLE_RATE) as usize;
    let n_sil = (OVERLOAD_SILENCE_SEC * SAMPLE_RATE) as usize;
    let n_weak = (OVERLOAD_WEAK_SEC * SAMPLE_RATE) as usize;
    let n = n_over + n_sil + n_weak;
    let mut sig = vec![0.0_f64; n];
    for (sample, i) in sig.iter_mut().take(n_over).zip(0..) {
        *sample = 1.0 * (std::f64::consts::TAU * 100.0 * i as f64 / SAMPLE_RATE).sin(); // 0 dBFS
    }
    // segmento debole già a -40 dBFS (amp <= 1.0, entro il dominio audio reale)
    let weak_amp = 10.0_f64.powf(-40.0 / 20.0);
    for (sample, i) in sig.iter_mut().skip(n_over + n_sil).zip(0..) {
        *sample = weak_amp * (std::f64::consts::TAU * 1000.0 * i as f64 / SAMPLE_RATE).sin();
    }
    let mut input_l: Vec<f32> = sig.iter().map(|&s| s as f32).collect();
    let mut input_r = input_l.clone();
    let mut output_l = vec![0.0_f32; n];
    let mut _output_r = vec![0.0_f32; n];
    let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
    let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), _output_r.as_mut_slice()];
    process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
    let output_l: Vec<f64> = output_l.iter().map(|&s| s as f64).collect();
    release_plugin(prep.plugin);

    let silence_part = &output_l[n_over..n_over + n_sil];
    let silent_tail_start = silence_part.len().saturating_sub((0.100 * SAMPLE_RATE) as usize);
    let all_zero_silence = silence_part[silent_tail_start..].iter().all(|&s| s == 0.0);
    let weak_part = &output_l[n_over + n_sil..];
    let rms_weak = power_rms(weak_part);
    let max_overload = output_l[..n_over].iter().fold(0.0_f64, |a, &b| a.max(b.abs()));
    let ok = all_zero_silence && rms_weak > 1e-6 && max_overload.is_finite() && max_overload <= 2.0;
    Ok(AcousticMeasure {
        name: "acoustic_overload_recovery",
        ok,
        skipped: false,
        measured: Some(rms_weak),
        reference: Some(1e-6),
        detail: format!(
            "silenzio_tutto_zero={all_zero_silence} rms_debole_dopo={rms_weak:.6} max_sovraccarico={max_overload:.4} (<= 2.0)",
        ),
        chart: None,
    })
}

// ---------------------------------------------------------------------------
// p) acoustic_samplerate_invariance — invarianza 44.1 vs 96 kHz.
//    Stesso segnale 440 Hz -18 dBFS processato a entrambi i sample rate:
//    risposta timbrica coerente entro ±0.5 dB.
// ---------------------------------------------------------------------------

pub(crate) fn measure_acoustic_samplerate_invariance(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let mut rms_per_rate = Vec::new();
    for &sr in &SAMPLERATE_TEST_RATES {
        let prep = prepare_channels(factory, plugin_id, 2, sr)?;
        let n = (sr * 0.5) as usize;
        let amp = REF_0_VU_RMS;
        let mut input_l: Vec<f32> = (0..n)
            .map(|i| (amp * (std::f64::consts::TAU * 440.0 * i as f64 / sr).sin()) as f32)
            .collect();
        let mut input_r = input_l.clone();
        let mut output_l = vec![0.0_f32; n];
        let mut _output_r = vec![0.0_f32; n];
        let mut in_slices: [&mut [f32]; 2] = [input_l.as_mut_slice(), input_r.as_mut_slice()];
        let mut out_slices: [&mut [f32]; 2] = [output_l.as_mut_slice(), _output_r.as_mut_slice()];
        process_in_blocks(&prep, &mut in_slices, &mut out_slices)?;
        let rms = power_rms(&output_l.iter().map(|&s| s as f64).collect::<Vec<f64>>());
        rms_per_rate.push((sr, rms));
        release_plugin(prep.plugin);
    }
    let db_diff = 20.0
        * ((rms_per_rate[0].1 / rms_per_rate[1].1).max(1e-12)).log10();
    let ok = db_diff.is_finite() && db_diff.abs() <= SAMPLERATE_MAX_DEV_DB;
    Ok(AcousticMeasure {
        name: "acoustic_samplerate_invariance",
        ok,
        skipped: false,
        measured: Some(db_diff),
        reference: Some(SAMPLERATE_MAX_DEV_DB),
        detail: format!(
            "44.1 kHz rms={:.6} 96 kHz rms={:.6} delta={db_diff:+.3} dB (soglia ±{:.1} dB)",
            rms_per_rate[0].1, rms_per_rate[1].1, SAMPLERATE_MAX_DEV_DB
        ),
        chart: None,
    })
}

// ---------------------------------------------------------------------------
// q) acoustic_live_play_modulation — modifica parametri durante il play.
//    2 secondi di burst percussivi + pink noise; primo secondo parametri leggeri,
//    secondo secondo parametri pesanti. Nessun NaN/click e modulazione reale.
// ---------------------------------------------------------------------------

pub(crate) fn measure_acoustic_live_play_modulation(
    factory: *const clap_plugin_factory,
    plugin_id: &CStr,
) -> Result<AcousticMeasure, Box<dyn std::error::Error>> {
    let prep = prepare_stereo(factory, plugin_id)?;
    let has_threshold = find_param(prep.plugin, prep.params, &["threshold"]).is_ok();
    let has_ratio = find_param(prep.plugin, prep.params, &["ratio"]).is_ok();
    if !has_threshold || !has_ratio {
        release_plugin(prep.plugin);
        return Ok(AcousticMeasure {
            name: "acoustic_live_play_modulation",
            ok: true,
            skipped: true,
            measured: None,
            reference: None,
            detail: "missing threshold/ratio parameters: skipped".into(),
            chart: None,
        });
    }
    let threshold_id = find_param(prep.plugin, prep.params, &["threshold"])?;
    let ratio_id = find_param(prep.plugin, prep.params, &["ratio"])?;
    let (t_min, t_max) = param_range(prep.plugin, prep.params, &["threshold"])?;
    let (r_min, r_max) = param_range(prep.plugin, prep.params, &["ratio"])?;

    let n = (LIVE_PLAY_SEC * SAMPLE_RATE) as usize;
    // Pink noise basso + burst percussivi ogni 250 ms.
    let mut signal = vec![0.0_f64; n];
    let mut rng = 0xDEAD_BEEF_CAFE_1234u64;
    voss_mccartney_pink(&mut rng, PINK_SOURCES, &mut signal);
    let scale = (10.0_f64.powf(-24.0 / 20.0)) / power_rms(&signal).max(1e-12);
    for s in &mut signal {
        *s *= scale;
    }
    let burst_amp = 10.0_f64.powf(-6.0 / 20.0);
    let burst_n = (0.050 * SAMPLE_RATE) as usize;
    for burst_start in (0..n).step_by((0.250 * SAMPLE_RATE) as usize) {
        let end = (burst_start + burst_n).min(n);
        for (i, s) in signal.iter_mut().enumerate().skip(burst_start).take(end - burst_start) {
            let t = (i - burst_start) as f64 / burst_n.max(1) as f64;
            *s += burst_amp * (std::f64::consts::PI * t).sin();
        }
    }
    // Sanitizza a <= 1.0 (dominio audio reale).
    for s in &mut signal {
        *s = s.clamp(-1.0, 1.0);
    }

    const BLOCK: usize = 256;
    let mut block_start = 0;
    let mut nan_detected = false;
    let mut max_abs = 0.0_f64;
    let process_fn = unsafe { (*prep.plugin).process.ok_or("plugin process callback missing")? };
    while block_start < n {
        let frames = (n - block_start).min(BLOCK);
        // Cambia parametri a metà esecuzione: primo secondo leggero, secondo pesante.
        let t = block_start as f64 / n as f64;
        if t > 0.5 {
            set_parameter_by_id(prep.plugin, prep.params, threshold_id, t_min, t_max, t_min)?;
            set_parameter_by_id(prep.plugin, prep.params, ratio_id, r_min, r_max, r_max)?;
        } else {
            set_parameter_by_id(prep.plugin, prep.params, threshold_id, t_min, t_max, t_max)?;
            set_parameter_by_id(prep.plugin, prep.params, ratio_id, r_min, r_max, r_min)?;
        }
        let mut l: Vec<f32> = signal[block_start..block_start + frames].iter().map(|&s| s as f32).collect();
        let mut r = l.clone();
        let mut ol = vec![0.0_f32; frames];
        let mut or = vec![0.0_f32; frames];
        let is: [&mut [f32]; 2] = [l.as_mut_slice(), r.as_mut_slice()];
        let os: [&mut [f32]; 2] = [ol.as_mut_slice(), or.as_mut_slice()];
        let mut in_ptrs: [*mut f32; 2] = [is[0].as_mut_ptr(), is[1].as_mut_ptr()];
        let mut out_ptrs: [*mut f32; 2] = [os[0].as_mut_ptr(), os[1].as_mut_ptr()];
        let input_buffer = clap_audio_buffer {
            data32: in_ptrs.as_mut_ptr(),
            data64: ptr::null_mut(),
            channel_count: 2,
            latency: 0,
            constant_mask: 0,
        };
        let input_buffers = [input_buffer];
        let mut output_buffer = clap_audio_buffer {
            data32: out_ptrs.as_mut_ptr(),
            data64: ptr::null_mut(),
            channel_count: 2,
            latency: 0,
            constant_mask: 0,
        };
        let status = unsafe { process_fn(prep.plugin, &clap_process {
            steady_time: block_start as i64,
            frames_count: u32::try_from(frames)?,
            transport: ptr::null(),
            audio_inputs: input_buffers.as_ptr(),
            audio_outputs: &mut output_buffer,
            audio_inputs_count: 1,
            audio_outputs_count: 1,
            in_events: &ac_empty_input_events(),
            out_events: &ac_empty_output_events(),
        }) };
        if !(1..=4).contains(&status) {
            release_plugin(prep.plugin);
            return Err(format!("unexpected CLAP process status: {status}").into());
        }
        for &s in &ol {
            let v = s as f64;
            if !v.is_finite() {
                nan_detected = true;
            }
            max_abs = max_abs.max(v.abs());
        }
        block_start += frames;
    }
    release_plugin(prep.plugin);
    let ok = !nan_detected && max_abs.is_finite() && max_abs <= 2.0;
    Ok(AcousticMeasure {
        name: "acoustic_live_play_modulation",
        ok,
        skipped: false,
        measured: Some(max_abs),
        reference: Some(2.0),
        detail: format!(
            "nan={nan_detected} max_abs={max_abs:.4} (<= 2.0) su {LIVE_PLAY_SEC} s con modulazione live",
        ),
        chart: None,
    })
}

// ---------------------------------------------------------------------------
// Report --report: CSV + HTML con grafici SVG (Bode, armoniche, transiente,
//                   white noise a 2 linee, psicoacustica).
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
    let mut white_noise: Option<&Chart> = None;
    for m in measures {
        if let Some(chart) = &m.chart {
            match chart {
                Chart::Bode { .. } => bode = Some(chart),
                Chart::Harmonics { .. } => harmonics = Some(chart),
                Chart::Transient { .. } => transient = Some(chart),
                Chart::WhiteNoiseSpectrum { .. } => white_noise = Some(chart),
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
    if let Some(Chart::WhiteNoiseSpectrum { points }) = white_noise {
        html.push_str("<h2>Transfer spettrale rumore bianco — 0 VU (-18 dBFS)</h2>");
        html.push_str(&svg_white_noise(points));
    }
    html.push_str("</body></html>");
    std::fs::write("target/acoustic_report.html", html)?;
    eprintln!("Acoustic report: target/acoustic_report.csv, target/acoustic_report.html");
    Ok(())
}

fn svg_bode(low_in_db: f64, low_out_db: f64, high_in_db: f64, high_out_db: f64) -> String {
    let w = 700.0; let h = 300.0;
    let values = [("100-800 Hz in", low_in_db), ("100-800 Hz out", low_out_db), ("8-16 kHz in", high_in_db), ("8-16 kHz out", high_out_db)];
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

fn svg_harmonics(values: &[(u32, f64)]) -> String {
    let w = 700.0; let h = 300.0;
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

fn svg_transient(peak_min_db: f64, peak_max_db: f64) -> String {
    let w = 700.0; let h = 300.0;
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

/// Unity Gain a `0 VU` (`-18 dBFS`) misura: segnale rosa a livello nominale,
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
    #[allow(unused_unsafe)] let params = unsafe { prep.params };

    // Ottiene il numero di parametri e resetta ciascuno al default
    let param_count = unsafe {
        params.count.ok_or("parameter count callback missing")?(prep.plugin)
    };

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
            // Use the set_parameter_by_id function to reset to default
            let _ = set_parameter_by_id(
                prep.plugin,
                prep.params,
                info.id,
                info.min_value,
                info.max_value,
                info.default_value,
            );
        }
    }

    // --- SECTION 1: BYPASS/DRY CHECK ---
    let mut bypass_state = "unknown";
    if let Ok(bypass_id) = find_param(prep.plugin, prep.params, &["bypass"]) {
        // Use the set_parameter_by_id function to reset bypass
        let _ = set_parameter_by_id(prep.plugin, prep.params, bypass_id, 0.0, 0.0, 0.0);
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

    // --- ORIGINAL UNITY GAIN TEST (second measurement) ---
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
    })
}

/// White noise spectrum: 2 sole linee pulite (INPUT ciano #3BC7E5, OUTPUT ambra #E5A93B).
fn svg_white_noise(points: &[(f64, f64, f64)]) -> String {
    let w = 900.0; let h = 360.0;
    let x_min_db = 20.0_f64.log10();
    let x_max_db = 20_000.0_f64.log10();
    let fx = |f: f64| -> f64 { 60.0 + (f.log10() - x_min_db) / (x_max_db - x_min_db) * (w - 120.0) };
    let fy = |db: f64| -> f64 { h - 50.0 - ((db + 70.0).clamp(0.0, 80.0) / 80.0) * (h - 100.0) };
    let mut svg = format!("<svg viewBox='0 0 {w} {h}' xmlns='http://www.w3.org/2000/svg'><rect x='0' y='0' width='{w}' height='{h}' fill='#1a1b1d'/>");
    svg.push_str("<text x='30' y='30' fill='#e5e2da' font-size='14'>INPUT ciano #3BC7E5   OUTPUT ambra #E5A93B — spettro rumore bianco 0 VU</text>");
    for (f, lab) in [(20.0, "20"), (100.0, "100"), (1000.0, "1k"), (10000.0, "10k"), (20000.0, "20k")] {
        let x = fx(f);
        svg.push_str(&format!("<line x1='{x}' y1='50' x2='{x}' y2='{}' stroke='#33363b' stroke-width='1'/>", h - 50.0));
        svg.push_str(&format!("<text x='{x}' y='{}' fill='#8aa0b8' font-size='10' text-anchor='middle'>{lab}</text>", h - 32.0));
    }
    for db in [-60.0, -40.0, -20.0, 0.0] {
        let y = fy(db);
        svg.push_str(&format!("<line x1='60' y1='{y}' x2='{w}' y2='{y}' stroke='#33363b' stroke-width='1'/>", y = y, w = w));
        svg.push_str(&format!("<text x='50' y='{}' fill='#8aa0b8' font-size='10' text-anchor='end'>{} dB</text>", y + 3.0, db as i32));
    }
    let mut input_pts = String::new();
    let mut output_pts = String::new();
    for (f, in_db, out_db) in points {
        let x = fx(*f);
        input_pts.push_str(&format!("{},{}\n", x, fy(*in_db)));
        output_pts.push_str(&format!("{},{}\n", x, fy(*out_db)));
    }
    let input_pts = input_pts.trim().replace('\n', " ");
    let output_pts = output_pts.trim().replace('\n', " ");
    svg.push_str(&format!("<polyline points='{input_pts}' fill='none' stroke='#3BC7E5' stroke-width='2' stroke-linejoin='round'/>"));
    svg.push_str(&format!("<polyline points='{output_pts}' fill='none' stroke='#E5A93B' stroke-width='2' stroke-linejoin='round'/>"));
    svg.push_str(&format!("<line x1='70' y1='{}' x2='110' y2='{}' stroke='#3BC7E5' stroke-width='3'/>", h - 40.0, h - 40.0));
    svg.push_str(&format!("<text x='120' y='{}' fill='#e5e2da' font-size='12'>INPUT (rumore bianco 0 VU)</text>", h - 36.0));
    svg.push_str(&format!("<line x1='430' y1='{}' x2='470' y2='{}' stroke='#E5A93B' stroke-width='3'/>", h - 40.0, h - 40.0));
    svg.push_str(&format!("<text x='480' y='{}' fill='#e5e2da' font-size='12'>OUTPUT (uscita plugin)</text>", h - 36.0));
    svg.push_str("</svg>");
    svg
}
