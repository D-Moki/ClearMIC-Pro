use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

pub const SAMPLE_RATE: u32 = 48_000;
pub const BLOCK_SIZE: usize = 512; // 10.67 ms at 48 kHz — matches DeepFilterNet3 native hop for ultra-low latency!

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub enabled: bool,
    pub muted: bool,
    pub engine: String, // "deepfilter" | "rnnoise" | "spectral"
    pub gpu_enabled: bool,
    pub preset: String,
    pub language: String, // "ar" | "en"
    pub hotkey_mute: String,
    pub hotkey_toggle_ai: String,
    pub input_device: Option<String>,
    pub input_channel: String, // "mix" | "left" | "right"
    pub output_device: Option<String>,
    pub monitor_device: Option<String>,
    pub monitor_enabled: bool,
    pub monitor_volume: f32,
    pub input_gain_db: f32,
    pub output_gain_db: f32,
    pub denoise_strength: f32,
    pub adaptive_denoise: bool,
    pub low_cut_hz: f32,
    pub hum_mode: String, // "off" | "50" | "60"
    pub deharsh: f32,
    pub declick: f32,            // 0..100 % Real-Time De-Click / Mouth-Noise Suppressor
    pub warmth_drive: f32,       // 0..100 % Analog Tube Warmth / Harmonic Exciter
    pub dereverb: f32,           // 0..100 % Smart Room De-Reverb
    pub auto_gain_enabled: bool, // Broadcast Loudness Leveler (speech-only AGC)
    pub warmth_db: f32,
    pub demud_db: f32,
    pub clarity_db: f32,
    pub air_db: f32,
    pub gate_enabled: bool,
    pub gate_threshold_db: f32,
    pub compressor: f32,
    pub limiter_enabled: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            muted: false,
            engine: "rnnoise".into(), // Ultra-low CPU (~4% total), 31 MB RAM, ~25-35ms latency!
            gpu_enabled: false,
            preset: "studio_broadcast".into(),
            language: "ar".into(),
            hotkey_mute: "Ctrl+Shift+M".into(),
            hotkey_toggle_ai: "Ctrl+Shift+N".into(),
            input_device: None,
            input_channel: "mix".into(),
            output_device: None,
            monitor_device: None,
            monitor_enabled: false,
            monitor_volume: 0.65,
            input_gain_db: 0.0,
            output_gain_db: 2.0,
            denoise_strength: 88.0,
            adaptive_denoise: true,
            low_cut_hz: 85.0,
            hum_mode: "50".into(),
            deharsh: 55.0,
            declick: 40.0,
            warmth_drive: 28.0,
            dereverb: 32.0,
            auto_gain_enabled: true,
            warmth_db: 2.8,
            demud_db: -2.2,
            clarity_db: 2.4,
            air_db: 2.0,
            gate_enabled: true,
            gate_threshold_db: -46.0,
            compressor: 50.0,
            limiter_enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetParams {
    pub denoise_strength: f32,
    pub adaptive_denoise: bool,
    pub low_cut_hz: f32,
    pub hum_mode: String,
    pub deharsh: f32,
    pub declick: f32,
    pub warmth_drive: f32,
    pub dereverb: f32,
    pub auto_gain_enabled: bool,
    pub warmth_db: f32,
    pub demud_db: f32,
    pub clarity_db: f32,
    pub air_db: f32,
    pub gate_enabled: bool,
    pub gate_threshold_db: f32,
    pub compressor: f32,
    pub output_gain_db: f32,
    pub limiter_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetDef {
    pub name_en: String,
    pub name_ar: String,
    pub desc_en: String,
    pub desc_ar: String,
    pub icon: String,
    pub accent: String,
    pub params: PresetParams,
}

pub fn build_presets() -> BTreeMap<String, PresetDef> {
    let mut m = BTreeMap::new();
    m.insert(
        "studio_broadcast".into(),
        PresetDef {
            name_en: "Studio Broadcast".into(),
            name_ar: "بودكاست واستوديو".into(),
            desc_en: "Rich, warm radio voice with crystal clarity & zero hiss".into(),
            desc_ar: "صوت إذاعي دافي وفخم بوضوح عالي وبدون أي وش".into(),
            icon: "mic".into(),
            accent: "#10b981".into(),
            params: PresetParams {
                denoise_strength: 88.0,
                adaptive_denoise: true,
                low_cut_hz: 85.0,
                hum_mode: "50".into(),
                deharsh: 55.0,
                declick: 45.0,
                warmth_drive: 32.0,
                dereverb: 35.0,
                auto_gain_enabled: true,
                warmth_db: 2.8,
                demud_db: -2.2,
                clarity_db: 2.4,
                air_db: 2.0,
                gate_enabled: true,
                gate_threshold_db: -46.0,
                compressor: 50.0,
                output_gain_db: 2.0,
                limiter_enabled: true,
            },
        },
    );
    m.insert(
        "pure_clean".into(),
        PresetDef {
            name_en: "Pure Natural".into(),
            name_ar: "نقي وطبيعي".into(),
            desc_en: "Transparent noise removal keeping your authentic voice".into(),
            desc_ar: "إزالة دوشة شفافة مع الحفاظ على طبيعة صوتك الحقيقية".into(),
            icon: "sparkles".into(),
            accent: "#06b6d4".into(),
            params: PresetParams {
                denoise_strength: 78.0,
                adaptive_denoise: true,
                low_cut_hz: 70.0,
                hum_mode: "50".into(),
                deharsh: 35.0,
                declick: 25.0,
                warmth_drive: 12.0,
                dereverb: 18.0,
                auto_gain_enabled: false,
                warmth_db: 0.5,
                demud_db: -1.0,
                clarity_db: 1.0,
                air_db: 0.8,
                gate_enabled: true,
                gate_threshold_db: -52.0,
                compressor: 22.0,
                output_gain_db: 1.0,
                limiter_enabled: true,
            },
        },
    );
    m.insert(
        "gaming_discord".into(),
        PresetDef {
            name_en: "Discord & Gaming".into(),
            name_ar: "ديسكورد وألعاب".into(),
            desc_en: "Kills keyboard clicks, fans & AC noise aggressively".into(),
            desc_ar: "يقضي تماماً على صوت الكيبورد والمروحة والتكييف".into(),
            icon: "headset".into(),
            accent: "#8b5cf6".into(),
            params: PresetParams {
                denoise_strength: 100.0,
                adaptive_denoise: false,
                low_cut_hz: 105.0,
                hum_mode: "50".into(),
                deharsh: 60.0,
                declick: 55.0,
                warmth_drive: 20.0,
                dereverb: 42.0,
                auto_gain_enabled: true,
                warmth_db: 1.2,
                demud_db: -2.8,
                clarity_db: 3.2,
                air_db: 1.5,
                gate_enabled: true,
                gate_threshold_db: -40.0,
                compressor: 60.0,
                output_gain_db: 2.5,
                limiter_enabled: true,
            },
        },
    );
    m.insert(
        "vocal_silk".into(),
        PresetDef {
            name_en: "Anti-Harsh Silk".into(),
            name_ar: "ناعم بدون خشولة".into(),
            desc_en: "Tames sharp laptop/headset mics & sibilance smoothly".into(),
            desc_ar: "ينعّم المايكات الحادة ويقتل صوت الخشولة والصفير".into(),
            icon: "feather".into(),
            accent: "#f59e0b".into(),
            params: PresetParams {
                denoise_strength: 92.0,
                adaptive_denoise: true,
                low_cut_hz: 90.0,
                hum_mode: "50".into(),
                deharsh: 85.0,
                declick: 50.0,
                warmth_drive: 42.0,
                dereverb: 30.0,
                auto_gain_enabled: true,
                warmth_db: 3.5,
                demud_db: -2.5,
                clarity_db: 0.5,
                air_db: 0.0,
                gate_enabled: true,
                gate_threshold_db: -45.0,
                compressor: 48.0,
                output_gain_db: 2.0,
                limiter_enabled: true,
            },
        },
    );
    m.insert(
        "voiceover_radio".into(),
        PresetDef {
            name_en: "Deep Voiceover".into(),
            name_ar: "فويس أوفر فخم".into(),
            desc_en: "Heavy cinematic bass warmth & broadcast punch".into(),
            desc_ar: "عمق سينمائي وتخين احترافي مناسب للتعليق الصوتي".into(),
            icon: "radio".into(),
            accent: "#ec4899".into(),
            params: PresetParams {
                denoise_strength: 90.0,
                adaptive_denoise: true,
                low_cut_hz: 65.0,
                hum_mode: "50".into(),
                deharsh: 62.0,
                declick: 60.0,
                warmth_drive: 52.0,
                dereverb: 45.0,
                auto_gain_enabled: true,
                warmth_db: 4.8,
                demud_db: -3.0,
                clarity_db: 2.6,
                air_db: 2.8,
                gate_enabled: true,
                gate_threshold_db: -47.0,
                compressor: 65.0,
                output_gain_db: 2.5,
                limiter_enabled: true,
            },
        },
    );
    m.insert(
        "meetings_call".into(),
        PresetDef {
            name_en: "Meetings & Calls".into(),
            name_ar: "ميتنج ومكالمات".into(),
            desc_en: "Ultra-intelligible voice for Zoom, Teams & WhatsApp".into(),
            desc_ar: "أوضح صوت ممكن لاجتماعات زووم وتيمز وواتساب".into(),
            icon: "briefcase".into(),
            accent: "#3b82f6".into(),
            params: PresetParams {
                denoise_strength: 95.0,
                adaptive_denoise: true,
                low_cut_hz: 100.0,
                hum_mode: "50".into(),
                deharsh: 50.0,
                declick: 40.0,
                warmth_drive: 18.0,
                dereverb: 38.0,
                auto_gain_enabled: true,
                warmth_db: 0.8,
                demud_db: -2.4,
                clarity_db: 3.0,
                air_db: 1.2,
                gate_enabled: true,
                gate_threshold_db: -44.0,
                compressor: 52.0,
                output_gain_db: 2.0,
                limiter_enabled: true,
            },
        },
    );
    m
}

/// Folder of the exe, which also holds the bundled DLLs and model.
pub fn app_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Where settings, presets and recordings live: beside the exe if that folder is writable,
/// otherwise in the user's AppData. "Install for all users" puts the exe in Program Files,
/// where saving fails unless the app runs as administrator.
pub fn data_dir() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| pick_data_dir(app_dir(), std::env::var_os("LOCALAPPDATA").map(PathBuf::from)))
        .clone()
}

fn pick_data_dir(app: PathBuf, local_app_data: Option<PathBuf>) -> PathBuf {
    let probe = app.join(format!("write_test_{}.tmp", std::process::id()));
    if fs::write(&probe, b"").is_ok() {
        let _ = fs::remove_file(&probe);
        return app;
    }
    let Some(base) = local_app_data else {
        return app;
    };
    let dir = base.join("ClearMIC_Pro");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn recordings_dir() -> PathBuf {
    let dir = data_dir().join("recordings");
    let _ = fs::create_dir_all(&dir);
    dir
}

const CONFIG_FILE: &str = "clearmic_config.json";
const CUSTOM_PRESETS_FILE: &str = "clearmic_custom_presets.json";

/// Falls back to the copy beside the exe, which an earlier version may have written there.
fn load_json<T: DeserializeOwned>(name: &str) -> Option<T> {
    [data_dir(), app_dir()]
        .iter()
        .find_map(|dir| serde_json::from_str(&fs::read_to_string(dir.join(name)).ok()?).ok())
}

/// Writes a temporary file and swaps it in, so a crash halfway through cannot leave a damaged
/// file, which would silently reset everything on the next start.
fn save_json<T: Serialize>(path: &Path, value: &T) {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _guard = ONE_AT_A_TIME.lock();
    let Ok(json) = serde_json::to_string_pretty(value) else {
        return;
    };
    let tmp = path.with_extension("tmp");
    if fs::write(&tmp, &json).is_ok() && fs::rename(&tmp, path).is_err() {
        // Something (an antivirus scan, for example) has the file open: overwrite it instead
        let _ = fs::write(path, &json);
        let _ = fs::remove_file(&tmp);
    }
}

pub fn load_config() -> AppSettings {
    load_json(CONFIG_FILE).unwrap_or_default()
}

pub fn save_config(cfg: &AppSettings) {
    save_json(&data_dir().join(CONFIG_FILE), cfg);
}

pub fn load_custom_presets() -> BTreeMap<String, PresetDef> {
    load_json(CUSTOM_PRESETS_FILE).unwrap_or_default()
}

pub fn save_custom_presets(map: &BTreeMap<String, PresetDef>) {
    save_json(&data_dir().join(CUSTOM_PRESETS_FILE), map);
}

pub fn preset_params_from_settings(s: &AppSettings) -> PresetParams {
    PresetParams {
        denoise_strength: s.denoise_strength,
        adaptive_denoise: s.adaptive_denoise,
        low_cut_hz: s.low_cut_hz,
        hum_mode: s.hum_mode.clone(),
        deharsh: s.deharsh,
        declick: s.declick,
        warmth_drive: s.warmth_drive,
        dereverb: s.dereverb,
        auto_gain_enabled: s.auto_gain_enabled,
        warmth_db: s.warmth_db,
        demud_db: s.demud_db,
        clarity_db: s.clarity_db,
        air_db: s.air_db,
        gate_enabled: s.gate_enabled,
        gate_threshold_db: s.gate_threshold_db,
        compressor: s.compressor,
        output_gain_db: s.output_gain_db,
        limiter_enabled: s.limiter_enabled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("clearmic_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn data_goes_to_appdata_only_when_the_app_folder_is_read_only() {
        let root = scratch_dir("data_dir");
        let appdata = root.join("AppData");

        assert_eq!(pick_data_dir(root.clone(), Some(appdata.clone())), root);
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0, "the write test leaves nothing behind");

        // A folder that cannot be written to (here: it does not exist)
        let locked = root.join("Program Files");
        let picked = pick_data_dir(locked.clone(), Some(appdata.clone()));
        assert_eq!(picked, appdata.join("ClearMIC_Pro"));
        assert!(picked.is_dir());
        assert_eq!(pick_data_dir(locked.clone(), None), locked);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn saving_replaces_the_old_file_and_cleans_up() {
        let root = scratch_dir("save_json");
        let path = root.join(CONFIG_FILE);
        save_json(&path, &AppSettings::default());
        save_json(&path, &AppSettings { denoise_strength: 12.0, ..Default::default() });

        let saved: AppSettings = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved.denoise_strength, 12.0);
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1, "no temporary file left");
        fs::remove_dir_all(root).unwrap();
    }
}
