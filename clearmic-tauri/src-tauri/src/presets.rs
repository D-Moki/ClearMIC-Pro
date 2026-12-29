use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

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
            engine: "deepfilter".into(),
            gpu_enabled: false, // CPU is dramatically faster & zero-stutter for 512-sample streaming RNN frames!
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

pub fn app_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn config_path() -> PathBuf {
    app_dir().join("clearmic_config.json")
}

pub fn recordings_dir() -> PathBuf {
    let dir = app_dir().join("recordings");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn load_config() -> AppSettings {
    let path = config_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<AppSettings>(&raw) {
            return cfg;
        }
    }
    AppSettings::default()
}

pub fn save_config(cfg: &AppSettings) {
    let path = config_path();
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(path, json);
    }
}

pub fn custom_presets_path() -> PathBuf {
    app_dir().join("clearmic_custom_presets.json")
}

pub fn load_custom_presets() -> BTreeMap<String, PresetDef> {
    let path = custom_presets_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(map) = serde_json::from_str::<BTreeMap<String, PresetDef>>(&raw) {
            return map;
        }
    }
    BTreeMap::new()
}

pub fn save_custom_presets(map: &BTreeMap<String, PresetDef>) {
    let path = custom_presets_path();
    if let Ok(json) = serde_json::to_string_pretty(map) {
        let _ = fs::write(path, json);
    }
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
