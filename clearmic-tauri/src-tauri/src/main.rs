#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio_engine;
mod denoiser;
mod dsp;
mod file_cleaner;
mod presets;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering},
    Arc, Mutex,
};
use std::thread;
use std::time::Duration;

use chrono::Local;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};
use serde::Serialize;
use serde_json::{json, Value};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use audio_engine::{list_audio_devices, AudioEngine, DeviceListResponse, TelemetrySnapshot};
use file_cleaner::{
    clean_audio_file, detect_hum_mode, estimate_noise_floor_db, process_buffer_offline,
    write_wav_f32,
};
use presets::{
    build_presets, load_config, load_custom_presets, preset_params_from_settings, recordings_dir,
    save_config, save_custom_presets, AppSettings, PresetDef, SAMPLE_RATE,
};

struct AbPlaybackHolder {
    stop_flag: Arc<AtomicBool>,
    mode: Arc<AtomicBool>, // false = raw, true = clean
    pos: Arc<AtomicUsize>,
    total: usize,
}

#[derive(Default)]
struct AbLabState {
    status: String,
    progress: f32,
    error: String,
    raw: Option<Vec<f32>>,
    clean: Option<Vec<f32>>,
    wave_raw: Vec<f32>,
    wave_clean: Vec<f32>,
    duration_sec: f32,
    raw_floor_db: f32,
    clean_floor_db: f32,
    improvement_db: f32,
}

#[derive(Default)]
struct CleanerState {
    status: String,
    progress: f32,
    error: String,
    output_name: String,
    raw_floor_db: f32,
    clean_floor_db: f32,
    improvement_db: f32,
}

#[derive(Default)]
struct VbInstallState {
    status: String, // "idle" | "downloading" | "extracting" | "done" | "error"
    message: String,
}

struct AppState {
    engine: AudioEngine,
    presets: BTreeMap<String, PresetDef>,
    custom_presets: Mutex<BTreeMap<String, PresetDef>>,
    ab: Arc<Mutex<AbLabState>>,
    ab_play: Mutex<Option<AbPlaybackHolder>>,
    cleaner: Arc<Mutex<CleanerState>>,
    vb_install: Arc<Mutex<VbInstallState>>,
    hotkey_tid: AtomicU32,
}

#[derive(Serialize)]
struct BootstrapPayload {
    settings: AppSettings,
    presets: BTreeMap<String, PresetDef>,
    custom_presets: BTreeMap<String, PresetDef>,
    devices: DeviceListResponse,
    engine_status: String,
}

fn compute_peak_envelope(samples: &[f32], bars: usize) -> Vec<f32> {
    if samples.is_empty() || bars == 0 {
        return vec![0.0; bars];
    }
    let chunk = (samples.len() as f32 / bars as f32).max(1.0);
    let mut out = Vec::with_capacity(bars);
    for i in 0..bars {
        let start = (i as f32 * chunk) as usize;
        let end = (((i + 1) as f32 * chunk) as usize).min(samples.len());
        let mut mx = 0.0_f32;
        if start < end {
            for &v in &samples[start..end] {
                let a = v.abs();
                if a > mx {
                    mx = a;
                }
            }
        }
        out.push((mx * 1000.0).round() / 1000.0);
    }
    out
}

fn emit_settings_changed(app: &AppHandle, settings: &AppSettings) {
    let _ = app.emit("settings-changed", settings.clone());
}

#[tauri::command]
fn bootstrap(state: State<AppState>) -> BootstrapPayload {
    for _ in 0..10 {
        if state
            .engine
            .telemetry
            .lock()
            .map(|t| t.stream_active)
            .unwrap_or(false)
        {
            break;
        }
        thread::sleep(Duration::from_millis(75));
    }
    BootstrapPayload {
        settings: state.engine.settings.lock().unwrap().clone(),
        presets: state.presets.clone(),
        custom_presets: state.custom_presets.lock().unwrap().clone(),
        devices: list_audio_devices(),
        engine_status: state.engine.engine_status.lock().unwrap().clone(),
    }
}

#[tauri::command]
fn get_devices() -> DeviceListResponse {
    list_audio_devices()
}

#[tauri::command]
fn get_telemetry(state: State<AppState>) -> TelemetrySnapshot {
    state.engine.telemetry.lock().unwrap().clone()
}

fn tray_labels(lang: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    if lang == "en" {
        ("Open ClearMIC Pro", "Toggle Mute", "Toggle AI Isolation", "Quit ClearMIC Pro")
    } else {
        ("فتح ClearMIC Pro", "كتم / فتح المايك", "تبديل العزل الذكي", "خروج نهائي")
    }
}

struct TrayMenuHolder {
    show: MenuItem<tauri::Wry>,
    mute: MenuItem<tauri::Wry>,
    ai: MenuItem<tauri::Wry>,
    quit: MenuItem<tauri::Wry>,
}

fn update_tray_language(app: &AppHandle, lang: &str) {
    if let Some(holder) = app.try_state::<TrayMenuHolder>() {
        let (l_show, l_mute, l_ai, l_quit) = tray_labels(lang);
        let _ = holder.show.set_text(l_show);
        let _ = holder.mute.set_text(l_mute);
        let _ = holder.ai.set_text(l_ai);
        let _ = holder.quit.set_text(l_quit);
    }
}

#[tauri::command]
fn update_settings(patch: Value, app: AppHandle, state: State<AppState>) -> Value {
    let mut restart_mon: Option<bool> = None;
    let mut new_ch_mode: Option<String> = None;
    let mut new_lang: Option<String> = None;
    let updated = {
        let mut s = state.engine.settings.lock().unwrap();
        let old_mon = s.monitor_enabled;
        let old_ch = s.input_channel.clone();
        let old_lang = s.language.clone();
        if let Ok(mut map) = serde_json::to_value(&*s) {
            if let (Some(base), Some(p)) = (map.as_object_mut(), patch.as_object()) {
                for (k, v) in p {
                    base.insert(k.clone(), v.clone());
                }
                if let Ok(next) = serde_json::from_value::<AppSettings>(map) {
                    *s = next;
                }
            }
        }
        if s.monitor_enabled != old_mon {
            restart_mon = Some(s.monitor_enabled);
        }
        if s.input_channel != old_ch {
            new_ch_mode = Some(s.input_channel.clone());
        }
        if s.language != old_lang {
            new_lang = Some(s.language.clone());
        }
        s.clone()
    };
    if let Some(en) = restart_mon {
        state.engine.update_settings_monitor(en);
    }
    if let Some(ch) = new_ch_mode {
        state.engine.set_channel_mode(&ch);
    }
    if let Some(lang) = new_lang {
        update_tray_language(&app, &lang);
    }
    save_config(&updated);
    json!({ "ok": true, "settings": updated })
}

#[tauri::command]
fn apply_preset(preset_key: String, state: State<AppState>) -> Value {
    let found = state
        .presets
        .get(&preset_key)
        .cloned()
        .or_else(|| state.custom_presets.lock().unwrap().get(&preset_key).cloned());
    let Some(p) = found else {
        return json!({ "ok": false });
    };
    let updated = {
        let mut s = state.engine.settings.lock().unwrap();
        s.preset = preset_key;
        s.enabled = true;
        s.denoise_strength = p.params.denoise_strength;
        s.adaptive_denoise = p.params.adaptive_denoise;
        s.low_cut_hz = p.params.low_cut_hz;
        s.hum_mode = p.params.hum_mode.clone();
        s.deharsh = p.params.deharsh;
        s.declick = p.params.declick;
        s.warmth_drive = p.params.warmth_drive;
        s.dereverb = p.params.dereverb;
        s.auto_gain_enabled = p.params.auto_gain_enabled;
        s.warmth_db = p.params.warmth_db;
        s.demud_db = p.params.demud_db;
        s.clarity_db = p.params.clarity_db;
        s.air_db = p.params.air_db;
        s.gate_enabled = p.params.gate_enabled;
        s.gate_threshold_db = p.params.gate_threshold_db;
        s.compressor = p.params.compressor;
        s.output_gain_db = p.params.output_gain_db;
        s.limiter_enabled = p.params.limiter_enabled;
        s.clone()
    };
    save_config(&updated);
    json!({ "ok": true, "settings": updated })
}

#[tauri::command]
fn save_custom_preset(name: String, state: State<AppState>) -> Value {
    let clean_name = name.trim().to_string();
    if clean_name.is_empty() {
        return json!({ "ok": false, "error": "Name cannot be empty" });
    }
    let key = format!("custom_{}", Local::now().timestamp_millis());
    let params = {
        let s = state.engine.settings.lock().unwrap();
        preset_params_from_settings(&s)
    };
    let def = PresetDef {
        name_en: clean_name.clone(),
        name_ar: clean_name,
        desc_en: "Custom saved profile".into(),
        desc_ar: "بريسيت مخصص محفوظ".into(),
        icon: "sparkles".into(),
        accent: "#06b6d4".into(),
        params,
    };
    let map = {
        let mut custom = state.custom_presets.lock().unwrap();
        custom.insert(key.clone(), def);
        save_custom_presets(&custom);
        custom.clone()
    };
    {
        let mut s = state.engine.settings.lock().unwrap();
        s.preset = key.clone();
        save_config(&s);
    }
    json!({ "ok": true, "key": key, "custom_presets": map })
}

#[tauri::command]
fn delete_custom_preset(preset_key: String, state: State<AppState>) -> Value {
    let map = {
        let mut custom = state.custom_presets.lock().unwrap();
        custom.remove(&preset_key);
        save_custom_presets(&custom);
        custom.clone()
    };
    json!({ "ok": true, "custom_presets": map })
}

#[tauri::command]
fn export_presets(state: State<AppState>) -> Value {
    let picked = rfd::FileDialog::new()
        .add_filter("ClearMIC Presets JSON", &["json"])
        .set_file_name("ClearMIC_Presets.json")
        .save_file();
    let Some(path) = picked else {
        return json!({ "cancelled": true });
    };

    let custom = state.custom_presets.lock().unwrap().clone();
    let cur = state.engine.settings.lock().unwrap().clone();
    let bundle = json!({
        "app": "ClearMIC Pro",
        "version": "3.1.0",
        "current_profile": preset_params_from_settings(&cur),
        "custom_presets": custom,
    });
    match std::fs::write(&path, serde_json::to_string_pretty(&bundle).unwrap_or_default()) {
        Ok(_) => json!({
            "ok": true,
            "filename": path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
            "count": custom.len(),
        }),
        Err(e) => json!({ "ok": false, "error": e.to_string() }),
    }
}

#[tauri::command]
fn import_presets(state: State<AppState>) -> Value {
    let picked = rfd::FileDialog::new()
        .add_filter("ClearMIC Presets JSON", &["json"])
        .pick_file();
    let Some(path) = picked else {
        return json!({ "cancelled": true });
    };
    let raw = match std::fs::read_to_string(&path) {
        Ok(r) => r,
        Err(e) => return json!({ "ok": false, "error": e.to_string() }),
    };
    let parsed: Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(e) => return json!({ "ok": false, "error": format!("Invalid JSON: {e}") }),
    };

    let mut imported_count = 0usize;
    let map = {
        let mut custom = state.custom_presets.lock().unwrap();
        if let Some(cp_val) = parsed.get("custom_presets") {
            if let Ok(incoming) = serde_json::from_value::<BTreeMap<String, PresetDef>>(cp_val.clone()) {
                for (k, v) in incoming {
                    custom.insert(k, v);
                    imported_count += 1;
                }
            }
        }
        // Also allow importing a raw single preset profile if present
        if imported_count == 0 {
            if let Some(prof_val) = parsed.get("current_profile") {
                if let Ok(params) = serde_json::from_value::<presets::PresetParams>(prof_val.clone()) {
                    let stem = path
                        .file_stem()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "Imported".into());
                    let key = format!("custom_{}", Local::now().timestamp_millis());
                    custom.insert(
                        key,
                        PresetDef {
                            name_en: stem.clone(),
                            name_ar: stem,
                            desc_en: "Imported profile".into(),
                            desc_ar: "بريسيت مستورد".into(),
                            icon: "sparkles".into(),
                            accent: "#06b6d4".into(),
                            params,
                        },
                    );
                    imported_count = 1;
                }
            }
        }
        save_custom_presets(&custom);
        custom.clone()
    };

    if imported_count == 0 {
        return json!({ "ok": false, "error": "No presets found in file" });
    }
    json!({ "ok": true, "imported": imported_count, "custom_presets": map })
}

#[tauri::command]
fn set_hotkeys(mute: String, toggle_ai: String, state: State<AppState>) -> Value {
    let m = mute.trim().to_string();
    let a = toggle_ai.trim().to_string();
    if parse_hotkey(&m).is_none() {
        return json!({ "ok": false, "error": format!("Invalid Mute hotkey: {m}") });
    }
    if parse_hotkey(&a).is_none() {
        return json!({ "ok": false, "error": format!("Invalid AI Toggle hotkey: {a}") });
    }
    let updated = {
        let mut s = state.engine.settings.lock().unwrap();
        s.hotkey_mute = m.clone();
        s.hotkey_toggle_ai = a.clone();
        s.clone()
    };
    save_config(&updated);

    // Notify Win32 hotkey thread to re-register immediately!
    let tid = state.hotkey_tid.load(Ordering::Relaxed);
    if tid != 0 {
        unsafe {
            use windows_sys::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_APP};
            let _ = PostThreadMessageW(tid, WM_APP + 1, 0, 0);
        }
    }
    json!({ "ok": true, "settings": updated })
}

#[tauri::command]
fn set_engine(engine_name: String, state: State<AppState>) -> Value {
    state.engine.set_engine(engine_name.clone());
    {
        let mut s = state.engine.settings.lock().unwrap();
        s.engine = engine_name.clone();
        save_config(&s);
    }
    thread::sleep(Duration::from_millis(80));
    let status = state.engine.engine_status.lock().unwrap().clone();
    json!({ "ok": true, "engine": engine_name, "status": status })
}

#[tauri::command]
fn set_devices(
    input_dev: Option<String>,
    output_dev: Option<String>,
    monitor_dev: Option<String>,
    state: State<AppState>,
) -> Value {
    state.engine.set_devices(input_dev, output_dev, monitor_dev);
    thread::sleep(Duration::from_millis(220));
    let tele = state.engine.telemetry.lock().unwrap().clone();
    let s = state.engine.settings.lock().unwrap().clone();
    save_config(&s);
    json!({
        "ok": tele.stream_active,
        "error": tele.device_error,
        "settings": s,
    })
}

#[tauri::command]
fn ab_start_record(duration_sec: f32, state: State<AppState>) -> Value {
    let _ = ab_stop_inner(&state);
    if !state.engine.telemetry.lock().unwrap().stream_active {
        return json!({ "ok": false, "error": "No microphone stream active" });
    }
    let dur = duration_sec.clamp(1.0, 15.0);
    let target = (dur * SAMPLE_RATE as f32) as usize;
    {
        let mut ab_rec = state.engine.ab_record.lock().unwrap();
        ab_rec.buffer.clear();
        ab_rec.target_samples = target;
        ab_rec.active = true;
    }
    {
        let mut ab = state.ab.lock().unwrap();
        ab.status = "recording".into();
        ab.progress = 0.0;
        ab.error.clear();
    }

    let ab_rec = Arc::clone(&state.engine.ab_record);
    let ab_state = Arc::clone(&state.ab);
    let settings = Arc::clone(&state.engine.settings);

    thread::spawn(move || {
        loop {
            let (active, len) = {
                let r = ab_rec.lock().unwrap();
                (r.active, r.buffer.len())
            };
            {
                let mut ab = ab_state.lock().unwrap();
                ab.progress = (len as f32 / target.max(1) as f32) * 0.65;
            }
            if !active {
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }

        let raw = ab_rec.lock().unwrap().buffer.clone();
        if raw.len() < (SAMPLE_RATE / 4) as usize {
            let mut ab = ab_state.lock().unwrap();
            ab.status = "error".into();
            ab.error = "No audio captured from microphone".into();
            return;
        }
        {
            let mut ab = ab_state.lock().unwrap();
            ab.status = "processing".into();
            ab.progress = 0.68;
        }
        let s = settings.lock().unwrap().clone();
        let ab_p = Arc::clone(&ab_state);
        let (clean, raw_db, clean_db, imp_db) =
            process_buffer_offline(&raw, SAMPLE_RATE, &s, |p| {
                if let Ok(mut ab) = ab_p.lock() {
                    ab.progress = 0.68 + p * 0.32;
                }
            });
        let wave_raw = compute_peak_envelope(&raw, 180);
        let wave_clean = compute_peak_envelope(&clean, 180);
        let dur_sec = raw.len() as f32 / SAMPLE_RATE as f32;

        let mut ab = ab_state.lock().unwrap();
        ab.raw = Some(raw);
        ab.clean = Some(clean);
        ab.wave_raw = wave_raw;
        ab.wave_clean = wave_clean;
        ab.duration_sec = (dur_sec * 10.0).round() / 10.0;
        ab.raw_floor_db = (raw_db * 10.0).round() / 10.0;
        ab.clean_floor_db = (clean_db * 10.0).round() / 10.0;
        ab.improvement_db = (imp_db * 10.0).round() / 10.0;
        ab.progress = 1.0;
        ab.status = "ready".into();
    });

    json!({ "ok": true })
}

#[tauri::command]
fn ab_status(state: State<AppState>) -> Value {
    let ab = state.ab.lock().unwrap();
    json!({
        "state": ab.status,
        "progress": (ab.progress * 1000.0).round() / 1000.0,
        "error": ab.error,
        "raw_floor_db": ab.raw_floor_db,
        "clean_floor_db": ab.clean_floor_db,
        "improvement_db": ab.improvement_db,
        "duration_sec": ab.duration_sec,
        "wave_raw": ab.wave_raw,
        "wave_clean": ab.wave_clean,
    })
}

fn ab_stop_inner(state: &AppState) -> Value {
    if let Some(holder) = state.ab_play.lock().unwrap().take() {
        holder.stop_flag.store(true, Ordering::SeqCst);
    }
    json!({ "ok": true })
}

#[tauri::command]
fn ab_stop(state: State<AppState>) -> Value {
    ab_stop_inner(&state)
}

#[tauri::command]
fn ab_seek(frac: f32, state: State<AppState>) -> Value {
    if let Some(ref holder) = *state.ab_play.lock().unwrap() {
        let idx = ((frac.clamp(0.0, 0.999)) * holder.total as f32) as usize;
        holder.pos.store(idx, Ordering::Relaxed);
    }
    json!({ "ok": true })
}

#[tauri::command]
fn ab_play_progress(state: State<AppState>) -> Value {
    if let Some(ref holder) = *state.ab_play.lock().unwrap() {
        let active = !holder.stop_flag.load(Ordering::Relaxed);
        let frac = (holder.pos.load(Ordering::Relaxed) as f32 / holder.total.max(1) as f32)
            .clamp(0.0, 1.0);
        let mode = if holder.mode.load(Ordering::Relaxed) {
            "clean"
        } else {
            "raw"
        };
        return json!({ "playing": active, "position_frac": frac, "mode": mode });
    }
    json!({ "playing": false, "position_frac": 0.0, "mode": "clean" })
}

#[tauri::command]
fn ab_play(mode: String, start_frac: Option<f32>, state: State<AppState>) -> Value {
    let use_clean = mode != "raw";
    if let Some(ref holder) = *state.ab_play.lock().unwrap() {
        if !holder.stop_flag.load(Ordering::Relaxed) {
            holder.mode.store(use_clean, Ordering::Relaxed);
            if let Some(f) = start_frac {
                let idx = ((f.clamp(0.0, 0.999)) * holder.total as f32) as usize;
                holder.pos.store(idx, Ordering::Relaxed);
            }
            return json!({ "ok": true, "mode": mode });
        }
    }

    let (raw, clean) = {
        let ab = state.ab.lock().unwrap();
        match (ab.raw.clone(), ab.clean.clone()) {
            (Some(r), Some(c)) => (r, c),
            _ => return json!({ "ok": false, "error": "Record a clip first" }),
        }
    };

    let host = cpal::default_host();
    let mon_pref = state.engine.settings.lock().unwrap().monitor_device.clone();
    let dev = mon_pref
        .and_then(|nm| {
            host.output_devices()
                .ok()?
                .find(|d| d.name().ok().as_deref() == Some(nm.as_str()))
        })
        .or_else(|| host.default_output_device());

    let Some(dev) = dev else {
        return json!({ "ok": false, "error": "No output device found" });
    };
    let Ok(def_cfg) = dev.default_output_config() else {
        return json!({ "ok": false, "error": "Cannot read output config" });
    };

    let sr = def_cfg.sample_rate().0;
    let raw_rs = file_cleaner::resample_linear(&raw, SAMPLE_RATE, sr);
    let clean_rs = file_cleaner::resample_linear(&clean, SAMPLE_RATE, sr);
    let total = raw_rs.len().min(clean_rs.len());
    let init_pos = ((start_frac.unwrap_or(0.0).clamp(0.0, 0.99)) * total as f32) as usize;
    let ch = def_cfg.channels() as usize;
    let cfg: StreamConfig = def_cfg.clone().into();

    let pos = Arc::new(AtomicUsize::new(init_pos));
    let stop_flag = Arc::new(AtomicBool::new(false));
    let mode_flag = Arc::new(AtomicBool::new(use_clean));

    let pos_c = Arc::clone(&pos);
    let stop_c = Arc::clone(&stop_flag);
    let stop_wait = Arc::clone(&stop_flag);
    let mode_c = Arc::clone(&mode_flag);

    thread::spawn(move || {
        let stream = match def_cfg.sample_format() {
            SampleFormat::F32 => dev.build_output_stream(
                &cfg,
                move |data: &mut [f32], _| {
                    let src = if mode_c.load(Ordering::Relaxed) {
                        &clean_rs
                    } else {
                        &raw_rs
                    };
                    let frames = data.len() / ch.max(1);
                    for f in 0..frames {
                        let i = pos_c.fetch_add(1, Ordering::Relaxed);
                        let v = if i < total {
                            src[i]
                        } else {
                            stop_c.store(true, Ordering::Relaxed);
                            0.0
                        };
                        for c in 0..ch {
                            data[f * ch + c] = v;
                        }
                    }
                },
                |_| {},
                None,
            ),
            SampleFormat::I16 => dev.build_output_stream(
                &cfg,
                move |data: &mut [i16], _| {
                    let src = if mode_c.load(Ordering::Relaxed) {
                        &clean_rs
                    } else {
                        &raw_rs
                    };
                    let frames = data.len() / ch.max(1);
                    for f in 0..frames {
                        let i = pos_c.fetch_add(1, Ordering::Relaxed);
                        let v = if i < total {
                            src[i]
                        } else {
                            stop_c.store(true, Ordering::Relaxed);
                            0.0
                        };
                        let s = (v.clamp(-1.0, 1.0) * 32767.0) as i16;
                        for c in 0..ch {
                            data[f * ch + c] = s;
                        }
                    }
                },
                |_| {},
                None,
            ),
            _ => return,
        };

        if let Ok(st) = stream {
            if st.play().is_ok() {
                while !stop_wait.load(Ordering::Relaxed) {
                    thread::sleep(Duration::from_millis(30));
                }
            }
        }
    });

    *state.ab_play.lock().unwrap() = Some(AbPlaybackHolder {
        stop_flag,
        mode: mode_flag,
        pos,
        total,
    });
    json!({ "ok": true, "mode": mode })
}

#[tauri::command]
fn ab_save_clean(state: State<AppState>) -> Value {
    let clean = match state.ab.lock().unwrap().clean.clone() {
        Some(c) => c,
        None => return json!({ "ok": false, "error": "No cleaned clip recorded yet" }),
    };
    let ts = Local::now().format("%Y%m%d_%H%M%S").to_string();
    let filename = format!("ClearMIC_Pro_{ts}.wav");
    let out_path = recordings_dir().join(&filename);
    match write_wav_f32(&out_path, &clean, SAMPLE_RATE) {
        Ok(_) => json!({ "ok": true, "path": out_path.to_string_lossy(), "filename": filename }),
        Err(e) => json!({ "ok": false, "error": e }),
    }
}

#[tauri::command]
fn pick_and_clean_file(state: State<AppState>) -> Value {
    let picked = rfd::FileDialog::new()
        .add_filter("Audio Files", &["wav", "mp3", "m4a", "aac", "flac", "ogg"])
        .pick_file();
    let Some(in_path): Option<PathBuf> = picked else {
        return json!({ "cancelled": true });
    };
    let in_name = in_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let stem = in_path
        .file_stem()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "audio".into());
    let out_path = recordings_dir().join(format!("{stem}_ClearMIC_PRO.wav"));

    {
        let mut c = state.cleaner.lock().unwrap();
        c.status = "working".into();
        c.progress = 0.0;
        c.error.clear();
        c.output_name.clear();
    }

    let c_state = Arc::clone(&state.cleaner);
    let settings = state.engine.settings.lock().unwrap().clone();
    thread::spawn(move || {
        let cp = Arc::clone(&c_state);
        match clean_audio_file(&in_path, &out_path, &settings, |p| {
            if let Ok(mut c) = cp.lock() {
                c.progress = p;
            }
        }) {
            Ok(res) => {
                let mut c = c_state.lock().unwrap();
                c.status = "done".into();
                c.progress = 1.0;
                c.output_name = res.output_name;
                c.raw_floor_db = res.raw_floor_db;
                c.clean_floor_db = res.clean_floor_db;
                c.improvement_db = res.improvement_db;
            }
            Err(err) => {
                let mut c = c_state.lock().unwrap();
                c.status = "error".into();
                c.error = err;
            }
        }
    });

    json!({ "ok": true, "input_name": in_name })
}

#[tauri::command]
fn cleaner_status(state: State<AppState>) -> Value {
    let c = state.cleaner.lock().unwrap();
    json!({
        "state": c.status,
        "progress": (c.progress * 1000.0).round() / 1000.0,
        "error": c.error,
        "output_name": c.output_name,
        "raw_floor_db": c.raw_floor_db,
        "clean_floor_db": c.clean_floor_db,
        "improvement_db": c.improvement_db,
    })
}

#[tauri::command]
fn auto_calibrate_room(state: State<AppState>) -> Value {
    if !state.engine.telemetry.lock().unwrap().stream_active {
        return json!({ "ok": false, "error": "No microphone stream active" });
    }
    let target = (SAMPLE_RATE * 2) as usize;
    {
        let mut ab_rec = state.engine.ab_record.lock().unwrap();
        ab_rec.buffer.clear();
        ab_rec.target_samples = target;
        ab_rec.active = true;
    }
    let deadline = std::time::Instant::now() + Duration::from_millis(2800);
    while std::time::Instant::now() < deadline {
        if !state.engine.ab_record.lock().unwrap().active {
            break;
        }
        thread::sleep(Duration::from_millis(45));
    }
    let sample = {
        let mut ab_rec = state.engine.ab_record.lock().unwrap();
        ab_rec.active = false;
        ab_rec.buffer.clone()
    };
    if sample.len() < (SAMPLE_RATE / 3) as usize {
        return json!({ "ok": false, "error": "Could not capture room audio" });
    }

    let floor_db = estimate_noise_floor_db(&sample, 960);
    let hum = detect_hum_mode(&sample, SAMPLE_RATE);

    let gate_thresh = (floor_db + 7.5).clamp(-56.0, -34.0).round();
    let denoise = if floor_db > -36.0 {
        98.0
    } else if floor_db > -45.0 {
        92.0
    } else if floor_db > -55.0 {
        84.0
    } else {
        74.0
    };
    let dereverb = if floor_db > -44.0 { 42.0 } else { 28.0 };

    let updated = {
        let mut s = state.engine.settings.lock().unwrap();
        s.hum_mode = hum.to_string();
        s.gate_enabled = true;
        s.gate_threshold_db = gate_thresh;
        s.denoise_strength = denoise;
        s.dereverb = dereverb;
        s.adaptive_denoise = floor_db <= -38.0;
        s.clone()
    };
    save_config(&updated);

    json!({
        "ok": true,
        "room_floor_db": (floor_db * 10.0).round() / 10.0,
        "detected_hum": hum,
        "settings": updated,
    })
}

#[tauri::command]
fn open_recordings_folder() -> Value {
    let _ = open::that(recordings_dir());
    json!({ "ok": true })
}

#[tauri::command]
fn open_vb_cable_download() -> Value {
    let _ = open::that("https://vb-audio.com/Cable/");
    json!({ "ok": true })
}

#[tauri::command]
fn install_vb_cable(state: State<AppState>) -> Value {
    {
        let mut vb = state.vb_install.lock().unwrap();
        if vb.status == "downloading" || vb.status == "extracting" {
            return json!({ "ok": false, "error": "Installation already in progress" });
        }
        vb.status = "downloading".into();
        vb.message = "Downloading official VBCABLE_Driver_Pack46.zip...".into();
    }

    let vb_state = Arc::clone(&state.vb_install);
    thread::spawn(move || {
        use std::os::windows::process::CommandExt;
        use std::process::Command;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let local_app = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
        let base_dir = PathBuf::from(local_app).join("ClearMIC_Pro").join("vb_cable");
        let zip_path = base_dir.join("VBCABLE_Driver_Pack46.zip");
        let ext_dir = base_dir.join("extracted");
        let _ = std::fs::create_dir_all(&ext_dir);

        let dl_script = format!(
            "$ErrorActionPreference='Stop'; \
             [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             New-Item -ItemType Directory -Force -Path '{base}' | Out-Null; \
             try {{ Invoke-WebRequest -Uri 'https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack46.zip' -OutFile '{zip}' -UseBasicParsing -TimeoutSec 45 }} \
             catch {{ Invoke-WebRequest -Uri 'https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack45.zip' -OutFile '{zip}' -UseBasicParsing -TimeoutSec 45 }}",
            base = base_dir.to_string_lossy().replace('\'', "''"),
            zip = zip_path.to_string_lossy().replace('\'', "''"),
        );

        let dl_res = Command::new("powershell")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &dl_script])
            .creation_flags(CREATE_NO_WINDOW)
            .output();

        match dl_res {
            Ok(out) if out.status.success() && zip_path.exists() => {}
            Ok(out) => {
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let mut vb = vb_state.lock().unwrap();
                vb.status = "error".into();
                vb.message = if err.is_empty() {
                    "Download failed — check your internet connection.".into()
                } else {
                    err.chars().take(160).collect()
                };
                return;
            }
            Err(e) => {
                let mut vb = vb_state.lock().unwrap();
                vb.status = "error".into();
                vb.message = format!("Failed to start download: {e}");
                return;
            }
        }

        {
            let mut vb = vb_state.lock().unwrap();
            vb.status = "extracting".into();
            vb.message = "Extracting driver package...".into();
        }

        let ext_script = format!(
            "$ErrorActionPreference='Stop'; \
             if (Test-Path '{ext}') {{ Remove-Item '{ext}' -Recurse -Force }}; \
             New-Item -ItemType Directory -Force -Path '{ext}' | Out-Null; \
             Expand-Archive -Path '{zip}' -DestinationPath '{ext}' -Force; \
             $setup = Join-Path '{ext}' 'VBCABLE_Setup_x64.exe'; \
             if (-not (Test-Path $setup)) {{ $setup = Join-Path '{ext}' 'VBCABLE_Setup.exe' }}; \
             if (-not (Test-Path $setup)) {{ throw 'Setup executable not found inside zip.' }}; \
             Start-Process -FilePath $setup -WorkingDirectory '{ext}' -Verb RunAs",
            ext = ext_dir.to_string_lossy().replace('\'', "''"),
            zip = zip_path.to_string_lossy().replace('\'', "''"),
        );

        let run_res = Command::new("powershell")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ext_script])
            .creation_flags(CREATE_NO_WINDOW)
            .output();

        match run_res {
            Ok(out) if out.status.success() => {
                let mut vb = vb_state.lock().unwrap();
                vb.status = "done".into();
                vb.message = "Installer launched! Click 'Install Driver', then Re-scan Devices.".into();
            }
            Ok(out) => {
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                let mut vb = vb_state.lock().unwrap();
                vb.status = "error".into();
                vb.message = if err.to_lowercase().contains("canceled") || err.to_lowercase().contains("cancelled") {
                    "Administrator prompt was cancelled.".into()
                } else if err.is_empty() {
                    "Could not launch VB-Cable installer.".into()
                } else {
                    err.chars().take(160).collect()
                };
            }
            Err(e) => {
                let mut vb = vb_state.lock().unwrap();
                vb.status = "error".into();
                vb.message = format!("Extraction/launch error: {e}");
            }
        }
    });

    json!({ "ok": true })
}

#[tauri::command]
fn vb_install_status(state: State<AppState>) -> Value {
    let vb = state.vb_install.lock().unwrap();
    json!({
        "state": vb.status,
        "message": vb.message,
    })
}

#[tauri::command]
fn minimize_window(window: WebviewWindow) {
    let _ = window.minimize();
}

#[tauri::command]
fn toggle_maximize(window: WebviewWindow) {
    if window.is_maximized().unwrap_or(false) {
        let _ = window.unmaximize();
    } else {
        let _ = window.maximize();
    }
}

#[tauri::command]
fn close_window(window: WebviewWindow) {
    // Hide smoothly to System Tray so your live mic stays active during games & calls!
    let _ = window.hide();
}

#[tauri::command]
fn quit_app(app: AppHandle, state: State<AppState>) {
    let _ = ab_stop_inner(&state);
    state.engine.stop();
    app.exit(0);
}

fn parse_hotkey(spec: &str) -> Option<(u32, u32)> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN,
    };
    let mut mods = MOD_NOREPEAT;
    let mut vk: Option<u32> = None;

    for raw in spec.split('+') {
        let tok = raw.trim().to_uppercase();
        if tok.is_empty() {
            continue;
        }
        match tok.as_str() {
            "CTRL" | "CONTROL" => mods |= MOD_CONTROL,
            "ALT" => mods |= MOD_ALT,
            "SHIFT" => mods |= MOD_SHIFT,
            "WIN" | "META" | "SUPER" => mods |= MOD_WIN,
            "SPACE" => vk = Some(0x20),
            "INSERT" | "INS" => vk = Some(0x2D),
            "DELETE" | "DEL" => vk = Some(0x2E),
            "HOME" => vk = Some(0x24),
            "END" => vk = Some(0x23),
            "PAGEUP" | "PGUP" => vk = Some(0x21),
            "PAGEDOWN" | "PGDN" => vk = Some(0x22),
            "PAUSE" => vk = Some(0x13),
            k if k.len() == 1 => {
                let ch = k.as_bytes()[0];
                if ch.is_ascii_uppercase() || ch.is_ascii_digit() {
                    vk = Some(ch as u32);
                }
            }
            k if k.starts_with('F') => {
                if let Ok(num) = k[1..].parse::<u32>() {
                    if (1..=12).contains(&num) {
                        vk = Some(0x70 + (num - 1));
                    }
                }
            }
            k if k.starts_with("NUMPAD") => {
                if let Ok(num) = k[6..].parse::<u32>() {
                    if num <= 9 {
                        vk = Some(0x60 + num);
                    }
                }
            }
            _ => return None,
        }
    }
    let vk = vk?;
    // A global hotkey swallows its keys in every program, so a bare "M" (or Shift+M) would make
    // that letter impossible to type anywhere. F-keys, Pause, Insert... are fine on their own.
    let types_text = vk == 0x20 || (0x30..=0x5A).contains(&vk) || (0x60..=0x69).contains(&vk);
    if types_text && mods & (MOD_CONTROL | MOD_ALT | MOD_WIN) == 0 {
        return None;
    }
    Some((mods, vk))
}

fn spawn_global_hotkeys(app: AppHandle) {
    thread::Builder::new()
        .name("clearmic-hotkeys".into())
        .spawn(move || unsafe {
            use windows_sys::Win32::System::Threading::GetCurrentThreadId;
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
                RegisterHotKey, UnregisterHotKey,
            };
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                GetMessageW, MSG, WM_APP, WM_HOTKEY,
            };

            const ID_MUTE: i32 = 1001;
            const ID_TOGGLE_AI: i32 = 1002;
            const WM_RELOAD: u32 = WM_APP + 1;

            let my_tid = GetCurrentThreadId();
            app.state::<AppState>()
                .hotkey_tid
                .store(my_tid, Ordering::Relaxed);

            let apply_regs = |app_h: &AppHandle| {
                let _ = UnregisterHotKey(std::ptr::null_mut(), ID_MUTE);
                let _ = UnregisterHotKey(std::ptr::null_mut(), ID_TOGGLE_AI);
                let (m_str, a_str) = {
                    let st = app_h.state::<AppState>();
                    let s = st.engine.settings.lock().unwrap();
                    (s.hotkey_mute.clone(), s.hotkey_toggle_ai.clone())
                };
                if let Some((mods, vk)) = parse_hotkey(&m_str) {
                    let _ = RegisterHotKey(std::ptr::null_mut(), ID_MUTE, mods, vk);
                }
                if let Some((mods, vk)) = parse_hotkey(&a_str) {
                    let _ = RegisterHotKey(std::ptr::null_mut(), ID_TOGGLE_AI, mods, vk);
                }
            };

            apply_regs(&app);

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                if msg.message == WM_RELOAD {
                    apply_regs(&app);
                } else if msg.message == WM_HOTKEY {
                    let id = msg.wParam as i32;
                    let st = app.state::<AppState>();
                    let updated = {
                        let mut s = st.engine.settings.lock().unwrap();
                        if id == ID_MUTE {
                            s.muted = !s.muted;
                        } else if id == ID_TOGGLE_AI {
                            s.enabled = !s.enabled;
                        }
                        s.clone()
                    };
                    save_config(&updated);
                    emit_settings_changed(&app, &updated);
                }
            }
            let _ = UnregisterHotKey(std::ptr::null_mut(), ID_MUTE);
            let _ = UnregisterHotKey(std::ptr::null_mut(), ID_TOGGLE_AI);
        })
        .ok();
}

fn show_main_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let init_lang = app.state::<AppState>().engine.settings.lock().unwrap().language.clone();
    let (l_show, l_mute, l_ai, l_quit) = tray_labels(&init_lang);
    let show_i = MenuItem::with_id(app, "show", l_show, true, None::<&str>)?;
    let mute_i = MenuItem::with_id(app, "mute", l_mute, true, None::<&str>)?;
    let ai_i = MenuItem::with_id(app, "toggle_ai", l_ai, true, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", l_quit, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_i, &mute_i, &ai_i, &quit_i])?;
    app.manage(TrayMenuHolder {
        show: show_i.clone(),
        mute: mute_i.clone(),
        ai: ai_i.clone(),
        quit: quit_i.clone(),
    });

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("ClearMIC Pro — AI Noise Removal")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let st = app.state::<AppState>();
            match event.id.as_ref() {
                "show" => show_main_window(app),
                "mute" => {
                    let updated = {
                        let mut s = st.engine.settings.lock().unwrap();
                        s.muted = !s.muted;
                        s.clone()
                    };
                    save_config(&updated);
                    emit_settings_changed(app, &updated);
                }
                "toggle_ai" => {
                    let updated = {
                        let mut s = st.engine.settings.lock().unwrap();
                        s.enabled = !s.enabled;
                        s.clone()
                    };
                    save_config(&updated);
                    emit_settings_changed(app, &updated);
                }
                "quit" => {
                    let _ = ab_stop_inner(&st);
                    st.engine.stop();
                    app.exit(0);
                }
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }
    let _ = builder.build(app)?;
    Ok(())
}

// Ask NVIDIA Optimus / AMD Switchable Graphics drivers to assign the discrete GPU (e.g. RTX 3050).
#[cfg(target_os = "windows")]
#[no_mangle]
pub static NvOptimusEnablement: u32 = 0x0000_0001;

#[cfg(target_os = "windows")]
#[no_mangle]
pub static AmdPowerXpressRequestHighPerformance: i32 = 1;

fn configure_webview_gpu() {
    #[cfg(target_os = "windows")]
    {
        const FLAG: &str = "--force_high_performance_gpu";
        let current = std::env::var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").unwrap_or_default();
        if !current.contains(FLAG) {
            let next = if current.trim().is_empty() {
                FLAG.to_string()
            } else {
                format!("{current} {FLAG}")
            };
            std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", next);
        }
    }
}

fn main() {
    // Scoped strictly to ClearMIC Pro's WebView2 instance so it uses the discrete GPU (GPU 1)
    // instead of saturating the integrated Intel Iris GPU, without altering global Windows settings.
    configure_webview_gpu();

    let app = tauri::Builder::default()
        // Closing the window only hides it, so people start the app again to get it back. A second
        // copy would process the same microphone too, and the voice would come out twice.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_main_window(app)))
        .setup(|app| {
            let _ = setup_tray(app.handle());
            spawn_global_hotkeys(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            get_devices,
            get_telemetry,
            update_settings,
            apply_preset,
            save_custom_preset,
            delete_custom_preset,
            export_presets,
            import_presets,
            set_hotkeys,
            set_engine,
            set_devices,
            ab_start_record,
            ab_status,
            ab_play,
            ab_stop,
            ab_seek,
            ab_play_progress,
            ab_save_clean,
            pick_and_clean_file,
            cleaner_status,
            auto_calibrate_room,
            open_recordings_folder,
            open_vb_cable_download,
            install_vb_cable,
            vb_install_status,
            minimize_window,
            toggle_maximize,
            close_window,
            quit_app,
        ])
        .build(tauri::generate_context!())
        .expect("error while running ClearMIC Pro");

    // A second copy has exited by now, so only one ever opens the audio devices. No window exists
    // before `run`, so every command finds this state in place.
    app.manage(AppState {
        engine: AudioEngine::start(load_config()),
        presets: build_presets(),
        custom_presets: Mutex::new(load_custom_presets()),
        ab: Arc::new(Mutex::new(AbLabState::default())),
        ab_play: Mutex::new(None),
        cleaner: Arc::new(Mutex::new(CleanerState::default())),
        vb_install: Arc::new(Mutex::new(VbInstallState::default())),
        hotkey_tid: AtomicU32::new(0),
    });
    app.run(|_, _| {});
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkeys_never_take_over_normal_typing() {
        for ok in ["Ctrl+Shift+M", "Alt+1", "Win+Space", "Ctrl+Numpad5", "F8", "Shift+F8", "Pause", "Insert"] {
            assert!(parse_hotkey(ok).is_some(), "{ok} should work");
        }
        for bad in ["M", "Shift+M", "5", "Space", "Numpad5", "Ctrl+Shift", "Ctrl+\u{629}", ""] {
            assert!(parse_hotkey(bad).is_none(), "{bad:?} should be refused");
        }
        assert_eq!(parse_hotkey("ctrl + shift + m").map(|(_, vk)| vk), Some('M' as u32));
    }
}
