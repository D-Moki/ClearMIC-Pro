/* ClearMIC Pro — Frontend Controller & 60fps Studio Visualizers */

const I18N = {
  ar: {
    status_active: "يعمل الآن — نقي",
    status_bypass: "متوقف مؤقتاً (صوت خام)",
    nav_studio: "الاستوديو",
    nav_eq: "الإكوالايزر والـ DSP",
    nav_ab: "اختبار قبل / بعد",
    nav_cleaner: "تنظيف ملف صوت",
    nav_setup: "إعداد المايك الوهمي",
    stat_sr: "الجودة",
    stat_latency: "التأخير",
    stat_cpu: "حمل المعالجة",
    vb_missing_short: "VB-Cable غير مثبت",
    vb_ok_short: "VB-Cable جاهز ✓",
    legend_raw: "الصوت الأصلي",
    legend_clean: "بعد ClearMIC Pro",
    viz_both: "موجة + طيف",
    viz_wave: "موجة",
    viz_spectrum: "طيف",
    meter_in: "دخل المايك (RAW)",
    meter_out: "خرج نقي (PRO)",
    nr_label: "تقليل الدوشة",
    power_on: "العزل الذكي شغّال",
    power_off: "العزل متوقف (RAW)",
    power_hint_on: "دوس لمقارنة الصوت الأصلي فوراً",
    power_hint_off: "دوس لتشغيل النقاء الاحترافي",
    label_input: "🎙️ المايك (المدخل)",
    label_channel: "🎚️ القناة",
    label_output: "📡 خرج الصوت (المايك الوهمي / السماعة)",
    btn_mute_off: "المايك مفتوح (Ctrl+Shift+M)",
    btn_mute_on: "المايك مكتوم! (Ctrl+Shift+M)",
    btn_save_preset: "+ حفظ الحالي",
    ph_custom_preset: "اسم بريسيت جديد...",
    sec_language: "🌐 لغة الواجهة (Interface Language)",
    sec_language_sub: "تغيير لغة البرنامج واتجاه العرض فوراً وحفظ اختيارك تلقائياً",
    ch_mix: "دمج (L+R)",
    ch_left: "شمال (Ch 1)",
    ch_right: "يمين (Ch 2)",
    toast_lang: "تم تغيير اللغة إلى العربية",
    btn_export: "⬇ تصدير",
    btn_import: "⬆ استيراد",
    sec_hotkeys: "⌨️ اختصارات الكيبورد العالمية (Global Hotkeys)",
    sec_hotkeys_sub: "دوس جوه الخانة واضغط الاختصار اللي تحبه — شغّال حتى وانت جوه لعبة أو ميتنج!",
    btn_save_hotkeys: "حفظ وتفعيل",
    lbl_hk_mute: "اختصار كتم / فتح المايك (Mute)",
    lbl_hk_ai: "اختصار تشغيل / إيقاف العزل (ON / RAW)",
    toast_exported: "تم تصدير البريسيتات إلى: ",
    toast_imported: "تم استيراد البريسيتات بنجاح: ",
    toast_hotkeys_saved: "تم تفعيل الاختصارات الجديدة فوراً! ✓",
    toast_hotkey_needs_mod: "ضيف Ctrl أو Alt أو Win، لأن الحرف أو الرقم لوحده هيبطل يتكتب في أي برنامج",
    toast_preset_saved: "تم حفظ البريسيت بنجاح: ",
    toast_preset_deleted: "تم حذف البريسيت",
    label_monitor_dev: "🎧 سماعة المراقبة (علشان تسمع نفسك)",
    label_monitor_vol: "صوت المراقبة",
    btn_monitor: "اسمع نفسك",
    sec_ai_controls: "التحكم الذكي في النقاء والنعومة",
    label_hum: "إزالة زنّة الكهرباء",
    hum_off: "إيقاف",
    lbl_denoise: "قوة عزل الدوشة والوش (AI)",
    desc_denoise: "يشيل المروحة، التكييف، الوش، وصوت الكيبورد بالذكاء الاصطناعي",
    lbl_deharsh: "إزالة الخشولة والصفير (De-Esser)",
    desc_deharsh: "ينعّم حروف س/ش ويشيل الصوت الخشن والحاد",
    lbl_compressor: "فخامة وثبات الصوت (Compressor)",
    desc_compressor: "يخلي صوتك مليان وواضح زي مايكات البودكاست",
    lbl_out_gain: "مستوى الصوت الخارج (Gain)",
    desc_out_gain: "يرفع صوتك بنعومة مع حماية كاملة من الديستورشن",
    lbl_warmth_drive: "دفء تناظري / إحياء الصوت (Tube)",
    desc_warmth_drive: "يضيف روح وعمق لمايك البودكاست بعد العزل القوي",
    lbl_dereverb: "تقليل صدى الأوضة (De-Reverb)",
    desc_dereverb: "يشيل الصدى والفراغ اللي بيبان بعد إزالة الدوشة",
    lbl_declick: "إزالة طقطقة الفم والنفس (De-Click)",
    desc_declick: "يلغي صوت طقطقة الشفايف واللسان والكليكات الصغيرة",
    lbl_gpu: "⚡ DirectML GPU (تجريبي — يرجع للـ CPU تلقائي)",
    lbl_adaptive: "عزل متكيّف (ضد الصوت المائي)",
    lbl_agc: "تثبيت الصوت تلقائياً (Auto-Gain)",
    btn_calibrate: "🎯 قِس دوشة أوضتك (2 ثانية)",
    calibrating: "⏳ اسكت ثانيتين... جاري قياس أوضتك",
    calibrated_ok: "تم الضبط التلقائي! دوشة أوضتك: ",
    sec_presets: "إعدادات استوديو جاهزة",
    sec_presets_sub: "اختار ستايل صوتك بضغطة واحدة",
    sec_engine: "محرك الذكاء الاصطناعي لعزل الصوت",
    eng_df_desc: "أعلى جودة بودكاست واستوديو (حمل معالج أعلى قليلاً)",
    eng_rnn_desc: "الافتراضي — استهلاك CPU خفيف جداً وتأخير لحظي ممتاز لديسكورد",
    eng_spec_desc: "عزل طيفي سريع جداً بدون أي موديلات عصبية",
    sec_eq_curve: "منحنى الصوت الحي (Studio EQ Curve)",
    btn_reset_preset: "إعادة ضبط البريسيت",
    lbl_lowcut: "قطع الهمهمة (Low Cut)",
    // \u200e (left-to-right mark) keeps "165 Hz" from turning into "Hz 165" inside Arabic text
    lbl_warmth: "دفء وفخامة (\u200e165 Hz)",
    lbl_demud: "تنظيف الكتمة (\u200e320 Hz)",
    lbl_clarity: "وضوح الحروف (\u200e3.4 kHz)",
    lbl_air: "نعومة ولمعة (Air 10.5k)",
    lbl_ingain: "حساسية المايك (Input Gain)",
    sec_dynamics: "البوابة الذكية وحماية الصوت (Gate & Limiter)",
    lbl_gate: "بوابة الضوضاء الذكية (Smart Gate)",
    desc_gate: "تخفي الخلفية تماماً في السكوت بدون ما تقطع آخر الكلام",
    lbl_gate_thresh: "حد البوابة (Threshold)",
    lbl_limiter: "مانع التقطيع الاستباقي (Lookahead Limiter 2ms)",
    desc_limiter: "يمنع أي خشولة أو كليبينج لو صوتك علي فجأة",
    tip_egypt_hum: "💡 نصيحة: لو بتستخدم مايك بسلك أو لابتوب في مصر، خلي فلتر الكهرباء على 50Hz علشان يقضي على الزنّة الكهربائية الخفية!",
    ab_title: "اسمع الفرق بنفسك (قبل / بعد)",
    ab_sub: "سجّل كام ثانية من صوتك وبدّل فوراً بين الصوت الأصلي وبين صوت ClearMIC Pro",
    ab_record: "● ابدأ تسجيل التجربة",
    ab_recording: "جاري التسجيل... اتكلم طبيعي!",
    ab_processing: "جاري المعالجة بالذكاء الاصطناعي...",
    ab_save: "حفظ النسخة النقية",
    ab_idle: "جاهز للتسجيل — اتكلم عادي وفيه دوشة في الخلفية!",
    ab_done: "خلصنا! بدّل بين الأصلي والنقي واسمع الفرق المبهر 🔥",
    ab_raw: "🔊 الأصلي (RAW)",
    ab_clean: "✨ النقي (ClearMIC Pro)",
    ab_stat_raw: "ضوضاء الخلفية الأصلية",
    ab_stat_clean: "ضوضاء بعد التنظيف",
    ab_stat_gain: "نسبة التحسّن",
    cleaner_title: "تنظيف وتحسين ملفات الصوت (WAV / MP3 / M4A / FLAC / OGG)",
    cleaner_sub: "يعالج أي تسجيل بنفس قوة الذكاء الاصطناعي وسلسلة الاستوديو الحالية",
    btn_open_folder: "فتح مجلد الملفات",
    cleaner_pick_hint: "اختر ملف صوت لتنظيفه بجودة استوديو",
    cleaner_pick_btn: "اختيار ملف وبدء التنظيف",
    cleaner_ready: "جاهز للمعالجة",
    cleaner_working: "جاري تنظيف الملف بجودة استوديو...",
    cleaner_done: "تم تنظيف الملف وحفظه بنجاح! ✓",
    vb_banner_missing_t: "لتشغيل المايك النقي داخل Discord و Zoom و OBS",
    vb_banner_missing_d: "ثبّت تعريف VB-Cable المجاني مرة واحدة فقط — بعدها اختار CABLE Output كمايك في أي برنامج!",
    vb_banner_ok_t: "ممتاز! VB-Cable متثبت وجاهز للاستخدام ✓",
    vb_banner_ok_d: "اختر CABLE Input في خرج الصوت هنا، واختار CABLE Output كمايك في ديسكورد أو زووم أو OBS.",
    vb_install_btn: "⚡ تثبيت VB-Cable تلقائياً",
    vb_download_btn: "الموقع الرسمي",
    vb_rescan_btn: "إعادة الفحص",
    vb_downloading: "⏳ جاري تحميل التعريف الرسمي (VBCABLE_Driver_Pack46.zip — 1.3 MB)...",
    vb_extracting: "📦 جاري فك الضغط وفتح برنامج التثبيت بصلاحيات المسؤول (Admin)...",
    vb_launched: "✅ تم فتح مثبت VB-Cable! اضغط Install Driver ثم اضغط «إعادة الفحص» (أو أعد تشغيل الجهاز لو طُلب).",
    setup_steps_title: "خطوات التوصيل في 3 ثواني",
    step1_t: "ثبّت VB-Cable (مرة واحدة فقط)",
    step1_d: "فك ضغط الملف واضغط كليك يمين على VBCABLE_Setup_x64.exe → Run as administrator → وبعدها اضغط \"إعادة الفحص\".",
    step2_t: "في ClearMIC Pro",
    step2_d: "اختار المايك الحقيقي في \"المدخل\"، واختار CABLE Input (VB-Audio Virtual Cable) في \"خرج الصوت\" — والبرنامج هيختاره تلقائياً بمجرد تثبيته!",
    step3_t: "في Discord / Zoom / OBS / Windows",
    step3_d: "اختار المايك: CABLE Output (VB-Audio Virtual Cable) — واقفل Noise Suppression في ديسكورد علشان صوتك يطلع بنقاء الاستوديو الكامل!",
    toast_preset: "تم تفعيل إعداد: ",
    toast_saved: "تم حفظ الملف بنجاح!",
    toast_monitor_on: "تم تشغيل سماعة المراقبة — البس هيدفون علشان مفيش صدى!",
    toast_devices_refreshed: "تم تحديث قائمة أجهزة الصوت",
  },
  en: {
    status_active: "ACTIVE — CRYSTAL CLEAR",
    status_bypass: "BYPASSED (RAW MIC)",
    nav_studio: "Studio",
    nav_eq: "EQ & DSP",
    nav_ab: "A/B Test Lab",
    nav_cleaner: "File Cleaner",
    nav_setup: "Virtual Mic Setup",
    stat_sr: "Sample Rate",
    stat_latency: "Latency",
    stat_cpu: "DSP Load",
    vb_missing_short: "VB-Cable Not Found",
    vb_ok_short: "VB-Cable Ready ✓",
    legend_raw: "Raw Mic",
    legend_clean: "ClearMIC Pro",
    viz_both: "Wave + Spec",
    viz_wave: "Wave",
    viz_spectrum: "Spectrum",
    meter_in: "Input (RAW)",
    meter_out: "Output (PRO)",
    nr_label: "Noise Removed",
    power_on: "AI Isolation Active",
    power_off: "Bypassed (RAW)",
    power_hint_on: "Click to compare raw mic instantly",
    power_hint_off: "Click to engage studio cleanup",
    label_input: "🎙️ Microphone (Input)",
    label_channel: "🎚️ Channel",
    label_output: "📡 Output (Virtual Mic / Speaker)",
    btn_mute_off: "Mic Live (Ctrl+Shift+M)",
    btn_mute_on: "MIC MUTED (Ctrl+Shift+M)",
    btn_save_preset: "+ Save Current",
    ph_custom_preset: "New preset name...",
    sec_language: "🌐 Interface Language",
    sec_language_sub: "Switch app language & layout direction instantly (auto-saved)",
    ch_mix: "Mix (L+R)",
    ch_left: "Left (Ch 1)",
    ch_right: "Right (Ch 2)",
    toast_lang: "Language switched to English",
    btn_export: "⬇ Export",
    btn_import: "⬆ Import",
    sec_hotkeys: "⌨️ Global Keyboard Shortcuts",
    sec_hotkeys_sub: "Click a box and press your desired combo — works inside any game or call!",
    btn_save_hotkeys: "Apply Hotkeys",
    lbl_hk_mute: "Mic Mute / Unmute Hotkey",
    lbl_hk_ai: "Toggle AI Isolation (ON / RAW)",
    toast_exported: "Exported presets to: ",
    toast_imported: "Imported presets count: ",
    toast_hotkeys_saved: "Global hotkeys updated live! ✓",
    toast_hotkey_needs_mod: "Add Ctrl, Alt or Win: a letter or digit on its own would stop working in every program",
    toast_preset_saved: "Custom preset saved: ",
    toast_preset_deleted: "Preset deleted",
    label_monitor_dev: "🎧 Monitor Headphones",
    label_monitor_vol: "Monitor Volume",
    btn_monitor: "Hear Yourself",
    sec_ai_controls: "Smart Clarity & Smoothness",
    label_hum: "Electric Hum Killer",
    hum_off: "Off",
    lbl_denoise: "AI Noise Suppression",
    desc_denoise: "Removes fans, AC hum, hiss, static & keyboard clicks",
    lbl_deharsh: "Anti-Harsh / De-Esser",
    desc_deharsh: "Tames harsh sibilance (S/SH) and sharp metallic grain",
    lbl_compressor: "Vocal Compressor",
    desc_compressor: "Delivers rich, consistent podcast-level loudness",
    lbl_out_gain: "Output Makeup Gain",
    desc_out_gain: "Smooth loudness boost protected by true-peak limiter",
    lbl_warmth_drive: "Analog Tube Warmth",
    desc_warmth_drive: "Adds subtle broadcast harmonic richness after heavy denoise",
    lbl_dereverb: "Room De-Reverb",
    desc_dereverb: "Tightens hollow room echo tails between words",
    lbl_declick: "De-Click / Mouth Noise",
    desc_declick: "Suppresses subtle lip smacks, tongue clicks & sharp ticks",
    lbl_gpu: "⚡ DirectML GPU (Experimental — Auto-CPU)",
    lbl_adaptive: "Adaptive AI (Anti-Watery)",
    lbl_agc: "Speech Auto-Gain Leveler",
    btn_calibrate: "🎯 Auto-Calibrate Room (2s)",
    calibrating: "⏳ Stay quiet for 2s... measuring room",
    calibrated_ok: "Auto-tuned! Room noise floor: ",
    sec_presets: "Studio Voice Presets",
    sec_presets_sub: "Switch your signature sound in one click",
    sec_engine: "AI Noise Cancellation Engine",
    eng_df_desc: "Maximum podcast/studio quality (higher CPU usage)",
    eng_rnn_desc: "Default — ultra-low CPU & RAM with instant ~10ms feel for Discord",
    eng_spec_desc: "Ultra-light classic spectral denoiser fallback",
    sec_eq_curve: "Live Studio EQ Curve",
    btn_reset_preset: "Reset Preset",
    lbl_lowcut: "Low Cut (High-Pass)",
    lbl_warmth: "Warmth (165 Hz)",
    lbl_demud: "De-Mud (320 Hz)",
    lbl_clarity: "Clarity (3.4 kHz)",
    lbl_air: "Air / Silk (10.5 kHz)",
    lbl_ingain: "Input Gain",
    sec_dynamics: "Smart Gate & Peak Protection",
    lbl_gate: "Smart Noise Gate",
    desc_gate: "Silences room noise smoothly without clipping word endings",
    lbl_gate_thresh: "Gate Threshold",
    lbl_limiter: "Lookahead Limiter (2ms • -1dB)",
    desc_limiter: "Prevents clipping & harsh distortion even on loud peaks",
    tip_egypt_hum: "💡 Tip: Use 50 Hz notch in Egypt/Europe/MENA (or 60 Hz in US) to eliminate hidden power-line buzz on 3.5mm mics!",
    ab_title: "Hear the Difference (A/B Studio)",
    ab_sub: "Record a quick clip and flip seamlessly between Raw and ClearMIC Pro",
    ab_record: "● Record Test Clip",
    ab_recording: "Recording... speak normally!",
    ab_processing: "Processing with AI + Studio DSP...",
    ab_save: "Save Clean WAV",
    ab_idle: "Ready — speak normally with background noise!",
    ab_done: "Done! Flip between Raw & ClearMIC Pro to hear the difference 🔥",
    ab_raw: "🔊 Original (RAW)",
    ab_clean: "✨ ClearMIC Pro",
    ab_stat_raw: "Raw Noise Floor",
    ab_stat_clean: "Clean Noise Floor",
    ab_stat_gain: "SNR Improvement",
    cleaner_title: "Audio File Cleaner (WAV / MP3 / M4A / FLAC / OGG)",
    cleaner_sub: "Processes recordings with your active AI & Studio DSP chain",
    btn_open_folder: "Open Folder",
    cleaner_pick_hint: "Pick an audio recording to clean at studio quality",
    cleaner_pick_btn: "Choose File & Clean",
    cleaner_ready: "Ready to process",
    cleaner_working: "Cleaning audio with AI + Studio DSP...",
    cleaner_done: "Cleaned and saved successfully! ✓",
    vb_banner_missing_t: "Route ClearMIC into Discord, Zoom & OBS",
    vb_banner_missing_d: "Install the free VB-Cable driver once, then pick CABLE Output as your mic anywhere!",
    vb_banner_ok_t: "Awesome! VB-Cable is installed & ready ✓",
    vb_banner_ok_d: "Set output here to CABLE Input, and pick CABLE Output as your mic in Discord, Zoom, or OBS.",
    vb_install_btn: "⚡ Auto-Install VB-Cable",
    vb_download_btn: "Official Site",
    vb_rescan_btn: "Re-scan Devices",
    vb_downloading: "⏳ Downloading official VBCABLE_Driver_Pack46.zip (1.3 MB)...",
    vb_extracting: "📦 Extracting & launching installer as Administrator...",
    vb_launched: "✅ VB-Cable installer opened! Click 'Install Driver', then click Re-scan Devices (or reboot if prompted).",
    setup_steps_title: "3-Second Routing Setup",
    step1_t: "Install VB-Cable (one time)",
    step1_d: "Extract the zip, right-click VBCABLE_Setup_x64.exe → Run as administrator → click Re-scan Devices.",
    step2_t: "Inside ClearMIC Pro",
    step2_d: "Pick your real mic as Input and CABLE Input as Output (auto-selected once detected!).",
    step3_t: "Inside Discord / Zoom / OBS / Windows",
    step3_d: "Select CABLE Output (VB-Audio Virtual Cable) as your mic and turn off app noise suppression!",
    toast_preset: "Preset applied: ",
    toast_saved: "File saved successfully!",
    toast_monitor_on: "Monitor ON — use headphones to prevent echo!",
    toast_devices_refreshed: "Audio devices refreshed",
  },
};

const PRESET_ICONS = {
  mic: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3Z"/><path d="M19 10v2a7 7 0 0 1-14 0v-2"/><line x1="12" y1="19" x2="12" y2="22"/></svg>`,
  sparkles: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="m12 3-1.9 5.8a2 2 0 0 1-1.3 1.3L3 12l5.8 1.9a2 2 0 0 1 1.3 1.3L12 21l1.9-5.8a2 2 0 0 1 1.3-1.3L21 12l-5.8-1.9a2 2 0 0 1-1.3-1.3Z"/></svg>`,
  headset: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 18v-6a9 9 0 0 1 18 0v6"/><path d="M21 19a2 2 0 0 1-2 2h-1a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h3zM3 19a2 2 0 0 0 2 2h1a2 2 0 0 0 2-2v-3a2 2 0 0 0-2-2H3z"/></svg>`,
  feather: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20.24 12.24a6 6 0 0 0-8.49-8.49L5 10.5V19h8.5z"/><line x1="16" y1="8" x2="2" y2="22"/><line x1="17.5" y1="15" x2="9" y2="15"/></svg>`,
  radio: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="2"/><path d="M16.24 7.76a6 6 0 0 1 0 8.49m-8.48-.01a6 6 0 0 1 0-8.49m11.31-2.82a10 10 0 0 1 0 14.14m-14.14 0a10 10 0 0 1 0-14.14"/></svg>`,
  briefcase: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="7" width="20" height="14" rx="2"/><path d="M16 21V5a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v16"/></svg>`,
};

const state = {
  lang: "ar",
  settings: {},
  presets: {},
  customPresets: {},
  devices: { inputs: [], outputs: [], vb_cable_installed: false },
  vizMode: "both",
  abDuration: 6,
  abHasClip: false,
  abMode: "clean",
  abWaveRaw: [],
  abWaveClean: [],
  abPlayTimer: null,
  lastDevErr: "",
  lastRingKey: "",
  vizWasSilent: false,
  smoothSpecRaw: new Float32Array(64),
  smoothSpecOut: new Float32Array(64),
  waveRaw: new Float32Array(128),
  waveOut: new Float32Array(128),
  latestMeters: null,
  polling: false,
  toastTimer: null,
};

const $ = (id) => document.getElementById(id);
const _invoke = (cmd, args) => window.__TAURI__.core.invoke(cmd, args || {});
const _tauriApi = {
  bootstrap: () => _invoke("bootstrap"),
  get_devices: () => _invoke("get_devices"),
  get_telemetry: () => _invoke("get_telemetry"),
  update_settings: (patch) => _invoke("update_settings", { patch }),
  apply_preset: (preset_key) => _invoke("apply_preset", { presetKey: preset_key }),
  save_custom_preset: (name) => _invoke("save_custom_preset", { name }),
  delete_custom_preset: (preset_key) => _invoke("delete_custom_preset", { presetKey: preset_key }),
  export_presets: () => _invoke("export_presets"),
  import_presets: () => _invoke("import_presets"),
  set_hotkeys: (mute, toggle_ai) => _invoke("set_hotkeys", { mute, toggleAi: toggle_ai }),
  set_engine: (engine_name) => _invoke("set_engine", { engineName: engine_name }),
  set_devices: (input_dev, output_dev, monitor_dev) =>
    _invoke("set_devices", {
      inputDev: input_dev || null,
      outputDev: output_dev || null,
      monitorDev: monitor_dev || null,
    }),
  ab_start_record: (duration_sec) => _invoke("ab_start_record", { durationSec: duration_sec }),
  ab_status: () => _invoke("ab_status"),
  ab_play: (mode, start_frac) => _invoke("ab_play", { mode, startFrac: start_frac ?? null }),
  ab_stop: () => _invoke("ab_stop"),
  ab_seek: (frac) => _invoke("ab_seek", { frac }),
  ab_play_progress: () => _invoke("ab_play_progress"),
  ab_save_clean: () => _invoke("ab_save_clean"),
  pick_and_clean_file: () => _invoke("pick_and_clean_file"),
  cleaner_status: () => _invoke("cleaner_status"),
  open_recordings_folder: () => _invoke("open_recordings_folder"),
  open_vb_cable_download: () => _invoke("open_vb_cable_download"),
  install_vb_cable: () => _invoke("install_vb_cable"),
  vb_install_status: () => _invoke("vb_install_status"),
  auto_calibrate_room: () => _invoke("auto_calibrate_room"),
  minimize_window: () => _invoke("minimize_window"),
  toggle_maximize: () => _invoke("toggle_maximize"),
  close_window: () => _invoke("close_window"),
};
const api = () => (window.__TAURI__ && window.__TAURI__.core ? _tauriApi : null);

function t(key) {
  return (I18N[state.lang] && I18N[state.lang][key]) || I18N.en[key] || key;
}

function showToast(msg, isError = false) {
  const el = $("toast");
  el.textContent = msg;
  el.classList.toggle("error", isError);
  el.classList.add("show");
  clearTimeout(state.toastTimer);
  state.toastTimer = setTimeout(() => el.classList.remove("show"), 3200);
}

function applyLanguage(lang) {
  state.lang = lang === "en" ? "en" : "ar";
  document.documentElement.lang = state.lang;
  document.documentElement.dir = state.lang === "ar" ? "rtl" : "ltr";

  document.querySelectorAll("[data-lang]").forEach((b) => {
    b.classList.toggle("active", b.dataset.lang === state.lang);
  });
  document.querySelectorAll("[data-lang-card]").forEach((c) => {
    c.classList.toggle("active", c.dataset.langCard === state.lang);
  });

  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (key) el.textContent = t(key);
  });

  document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
    const key = el.getAttribute("data-i18n-placeholder");
    if (key) el.setAttribute("placeholder", t(key));
  });

  const chSel = $("inputChannelSelect");
  if (chSel && chSel.options.length === 3) {
    chSel.options[0].textContent = t("ch_mix");
    chSel.options[1].textContent = t("ch_left");
    chSel.options[2].textContent = t("ch_right");
  }

  renderPresets();
  updateStatusUI();
  updateVbCableUI();
  drawEQCurve();
}

function formatParamValue(key, val) {
  val = Number(val);
  switch (key) {
    case "denoise_strength":
    case "deharsh":
    case "declick":
    case "compressor":
    case "warmth_drive":
    case "dereverb":
      return `${Math.round(val)}%`;
    case "monitor_volume":
      return `${Math.round(val * 100)}%`;
    case "low_cut_hz":
      return `${Math.round(val)} Hz`;
    case "gate_threshold_db":
      return `${Math.round(val)} dB`;
    case "input_gain_db":
    case "output_gain_db":
    case "warmth_db":
    case "demud_db":
    case "clarity_db":
    case "air_db":
      return `${val >= 0 ? "+" : ""}${val.toFixed(1)} dB`;
    default:
      return String(val);
  }
}

function syncControlsFromSettings() {
  const s = state.settings;
  const sliderKeys = [
    "denoise_strength", "deharsh", "declick", "compressor", "output_gain_db",
    "warmth_drive", "dereverb",
    "low_cut_hz", "warmth_db", "demud_db", "clarity_db", "air_db",
    "input_gain_db", "gate_threshold_db",
  ];
  for (const key of sliderKeys) {
    const sl = $(`slider_${key}`);
    const vl = $(`val_${key}`);
    if (sl && s[key] !== undefined) sl.value = s[key];
    if (vl && s[key] !== undefined) vl.textContent = formatParamValue(key, s[key]);
  }

  const mVol = Math.round((s.monitor_volume ?? 0.65) * 100);
  if ($("slider_monitor_volume")) $("slider_monitor_volume").value = mVol;
  if ($("val_monitor_volume")) $("val_monitor_volume").textContent = `${mVol}%`;

  if ($("toggle_gate_enabled")) $("toggle_gate_enabled").checked = !!s.gate_enabled;
  if ($("toggle_limiter_enabled")) $("toggle_limiter_enabled").checked = !!s.limiter_enabled;
  if ($("toggle_adaptive_denoise")) $("toggle_adaptive_denoise").checked = s.adaptive_denoise !== false;
  if ($("toggle_auto_gain_enabled")) $("toggle_auto_gain_enabled").checked = s.auto_gain_enabled !== false;
  if ($("toggle_gpu_enabled")) $("toggle_gpu_enabled").checked = !!s.gpu_enabled;

  // Hum segmented control
  document.querySelectorAll("#humSeg .seg-btn").forEach((b) => {
    b.classList.toggle("active", b.dataset.val === String(s.hum_mode || "50"));
  });

  // Monitor button
  const monOn = !!s.monitor_enabled;
  $("monitorBtn").classList.toggle("active", monOn);
  $("monitorVolWrap").style.display = monOn ? "block" : "none";

  // Engine cards
  document.querySelectorAll("#engineGrid .engine-card").forEach((c) => {
    c.classList.toggle("active", c.dataset.engine === (s.engine || "deepfilter"));
  });

  if ($("inputChannelSelect")) {
    $("inputChannelSelect").value = s.input_channel || "mix";
  }
  if ($("hotkeyMuteInput")) {
    $("hotkeyMuteInput").value = s.hotkey_mute || "Ctrl+Shift+M";
  }
  if ($("hotkeyAiInput")) {
    $("hotkeyAiInput").value = s.hotkey_toggle_ai || "Ctrl+Shift+N";
  }

  renderPresets();
  updateStatusUI();
  drawEQCurve();
}

function updateStatusUI() {
  const on = !!state.settings.enabled;
  const muted = !!state.settings.muted;
  $("ambientBg").classList.toggle("bypassed", !on || muted);
  $("powerCard").classList.toggle("off", !on);
  $("powerBtnLabel").textContent = on ? "ON" : "RAW";
  $("powerStatusText").textContent = muted
    ? (state.lang === "ar" ? "🔇 المايك مكتوم حالياً" : "🔇 MIC MUTED")
    : (on ? t("power_on") : t("power_off"));

  const mb = $("muteBtn");
  const mt = $("muteBtnText");
  if (mb && mt) {
    mb.classList.toggle("muted", muted);
    const hk = state.settings.hotkey_mute || "Ctrl+Shift+M";
    mt.textContent = muted
      ? (state.lang === "ar" ? `المايك مكتوم! (${hk})` : `MIC MUTED (${hk})`)
      : (state.lang === "ar" ? `المايك مفتوح (${hk})` : `Mic Live (${hk})`);
    mb.title = hk;
  }

  $("livePill").classList.toggle("off", !on || muted);
  $("livePillText").textContent = muted
    ? (state.lang === "ar" ? "مكتوم (MUTED)" : "MUTED")
    : (on ? t("status_active") : t("status_bypass"));

  const engMap = {
    deepfilter: "DeepFilterNet3 • 48kHz",
    rnnoise: "RNNoise AI • 48kHz",
    spectral: "Spectral DSP • 48kHz",
  };
  $("engineBadge").textContent = engMap[state.settings.engine] || "AI • 48kHz";
}

function updateVbCableUI() {
  const ok = !!state.devices.vb_cable_installed;
  const sideBtn = $("vbSidebarBtn");
  sideBtn.classList.toggle("ok", ok);
  $("vbSidebarText").textContent = ok ? t("vb_ok_short") : t("vb_missing_short");

  const banner = $("setupBanner");
  banner.classList.toggle("ok", ok);
  $("setupBannerTitle").textContent = ok ? t("vb_banner_ok_t") : t("vb_banner_missing_t");
  $("setupBannerDesc").textContent = ok ? t("vb_banner_ok_d") : t("vb_banner_missing_d");
  $("downloadVbBtn").style.display = ok ? "none" : "inline-flex";
  if ($("installVbBtn")) $("installVbBtn").style.display = ok ? "none" : "inline-flex";
}

function populateDeviceSelects() {
  const inSel = $("inputDeviceSelect");
  const outSel = $("outputDeviceSelect");
  const monSel = $("monitorDeviceSelect");

  const fill = (sel, list, selectedVal, allowNone = false) => {
    sel.innerHTML = "";
    if (allowNone) {
      const o = document.createElement("option");
      o.value = "";
      o.textContent = state.lang === "ar" ? "— الافتراضي —" : "— Default —";
      sel.appendChild(o);
    }
    for (const dev of list) {
      const o = document.createElement("option");
      o.value = String(dev.index);
      o.textContent = dev.is_vb_cable ? `★ ${dev.name}` : dev.name;
      if (selectedVal !== null && selectedVal !== undefined && String(dev.index) === String(selectedVal)) {
        o.selected = true;
      }
      sel.appendChild(o);
    }
  };

  fill(inSel, state.devices.inputs || [], state.settings.input_device, false);
  fill(outSel, state.devices.outputs || [], state.settings.output_device, true);
  fill(monSel, state.devices.outputs || [], state.settings.monitor_device, true);
  updateVbCableUI();
}

function renderPresets() {
  const grid = $("presetsGrid");
  if (!grid) return;
  grid.innerHTML = "";
  const activeKey = state.settings.preset;
  const merged = [
    ...Object.entries(state.presets || {}).map(([k, v]) => [k, v, false]),
    ...Object.entries(state.customPresets || {}).map(([k, v]) => [k, v, true]),
  ];
  for (const [key, p, isCustom] of merged) {
    const btn = document.createElement("button");
    btn.className = `preset-card ${activeKey === key ? "active" : ""}`;
    btn.style.setProperty("--preset-color", p.accent || "#10b981");
    const name = state.lang === "ar" ? p.name_ar : p.name_en;
    const desc = state.lang === "ar" ? p.desc_ar : p.desc_en;
    btn.innerHTML = `
      <div class="preset-top">
        <div class="preset-icon">${PRESET_ICONS[p.icon] || PRESET_ICONS.mic}</div>
        <div class="preset-name"></div>
      </div>
      <div class="preset-desc"></div>
    `;
    // Custom presets can come from a file somebody shared. Insert their text as text: as HTML, a
    // name could carry a script that controls the app.
    btn.querySelector(".preset-name").textContent = name;
    btn.querySelector(".preset-desc").textContent = desc;
    if (isCustom) {
      const del = document.createElement("span");
      del.className = "preset-del";
      del.dataset.del = key;
      del.title = "Delete";
      del.textContent = "×";
      btn.prepend(del);
    }
    btn.addEventListener("click", async (ev) => {
      if (ev.target && ev.target.dataset && ev.target.dataset.del) {
        ev.stopPropagation();
        if (!api()) return;
        const delRes = await api().delete_custom_preset(ev.target.dataset.del);
        if (delRes && delRes.custom_presets) {
          state.customPresets = delRes.custom_presets;
          renderPresets();
          showToast(t("toast_preset_deleted"));
        }
        return;
      }
      if (!api()) return;
      const res = await api().apply_preset(key);
      if (res && res.settings) {
        state.settings = res.settings;
        syncControlsFromSettings();
        showToast(t("toast_preset") + name);
      }
    });
    grid.appendChild(btn);
  }
}

async function updateSetting(patch) {
  Object.assign(state.settings, patch);
  if (api()) {
    await api().update_settings(patch);
  }
  drawEQCurve();
}

function setupEventListeners() {
  // Window controls & Language switcher (Titlebar pills + Settings cards)
  $("btnMinimize").addEventListener("click", () => api() && api().minimize_window());
  if ($("btnMaximize")) $("btnMaximize").addEventListener("click", () => api() && api().toggle_maximize());
  $("btnClose").addEventListener("click", () => api() && api().close_window());
  const setLang = async (next) => {
    if (next === state.lang) return;
    applyLanguage(next);
    await updateSetting({ language: next });
    showToast(t("toast_lang"));
  };
  document.querySelectorAll("[data-lang]").forEach((b) => {
    b.addEventListener("click", () => setLang(b.dataset.lang));
  });
  document.querySelectorAll("[data-lang-card]").forEach((c) => {
    c.addEventListener("click", () => setLang(c.dataset.langCard));
  });

  // Navigation
  document.querySelectorAll(".nav-item").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll(".nav-item").forEach((b) => b.classList.remove("active"));
      document.querySelectorAll(".view").forEach((v) => v.classList.remove("active"));
      btn.classList.add("active");
      const view = $(`view-${btn.dataset.tab}`);
      if (view) view.classList.add("active");
      if (btn.dataset.tab === "studio") {
        state.vizWasSilent = false;
        setTimeout(drawMainVisualizer, 20);
      }
      if (btn.dataset.tab === "eq") setTimeout(drawEQCurve, 30);
      if (btn.dataset.tab === "ab") setTimeout(drawABWaveform, 30);
    });
  });

  $("vbSidebarBtn").addEventListener("click", () => {
    document.querySelector('.nav-item[data-tab="setup"]').click();
  });

  // Visualizer mode
  document.querySelectorAll(".viz-mode-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll(".viz-mode-btn").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      state.vizMode = btn.dataset.viz;
      state.vizWasSilent = false;
      drawMainVisualizer();
    });
  });

  // Power Orb & Mute toggle
  $("powerBtn").addEventListener("click", async () => {
    const next = !state.settings.enabled;
    state.settings.enabled = next;
    updateStatusUI();
    await updateSetting({ enabled: next });
  });
  if ($("muteBtn")) {
    $("muteBtn").addEventListener("click", async () => {
      const next = !state.settings.muted;
      state.settings.muted = next;
      updateStatusUI();
      await updateSetting({ muted: next });
    });
  }
  if ($("inputChannelSelect")) {
    $("inputChannelSelect").addEventListener("change", async (e) => {
      const ch = e.target.value;
      state.settings.input_channel = ch;
      await updateSetting({ input_channel: ch });
    });
  }
  if ($("saveCustomPresetBtn")) {
    $("saveCustomPresetBtn").addEventListener("click", async () => {
      if (!api()) return;
      const inp = $("customPresetName");
      const name = (inp.value || "").trim();
      if (!name) {
        inp.focus();
        return;
      }
      const res = await api().save_custom_preset(name);
      if (res && res.ok) {
        state.customPresets = res.custom_presets || {};
        state.settings.preset = res.key;
        inp.value = "";
        renderPresets();
        showToast(t("toast_preset_saved") + name);
      }
    });
  }
  if ($("exportPresetsBtn")) {
    $("exportPresetsBtn").addEventListener("click", async () => {
      if (!api()) return;
      const res = await api().export_presets();
      if (res && res.cancelled) return;
      if (res && res.ok) showToast(t("toast_exported") + res.filename);
      else showToast(res?.error || "Export failed", true);
    });
  }
  if ($("importPresetsBtn")) {
    $("importPresetsBtn").addEventListener("click", async () => {
      if (!api()) return;
      const res = await api().import_presets();
      if (res && res.cancelled) return;
      if (res && res.ok) {
        state.customPresets = res.custom_presets || {};
        renderPresets();
        showToast(t("toast_imported") + res.imported);
      } else {
        showToast(res?.error || "Import failed", true);
      }
    });
  }

  // Hotkey Combo Recorder
  // e.key follows the keyboard layout: on an Arabic one the M key says "ة", and Shift+1 says "!".
  // Hotkeys work on the key itself, so whatever is not a Latin letter or digit is read from e.code.
  const hotkeyName = (e) => {
    if (/^Numpad[0-9]$/.test(e.code)) return e.code;
    if (/^[a-z0-9]$/i.test(e.key)) return e.key.toUpperCase();
    const physical = /^(?:Key|Digit)([A-Z0-9])$/.exec(e.code);
    if (physical) return physical[1];
    return e.key === " " ? "Space" : e.key;
  };
  const bindHotkeyCapture = (id) => {
    const el = $(id);
    if (!el) return;
    el.addEventListener("keydown", (e) => {
      e.preventDefault();
      e.stopPropagation();
      const parts = [];
      if (e.ctrlKey) parts.push("Ctrl");
      if (e.altKey) parts.push("Alt");
      if (e.shiftKey) parts.push("Shift");
      if (e.metaKey) parts.push("Win");
      const k = e.key;
      const ignore = ["Control", "Alt", "Shift", "Meta"];
      if (ignore.includes(k)) return;
      const label = hotkeyName(e);
      const typesText = label.length === 1 || label === "Space" || label.startsWith("Numpad");
      if (typesText && !(e.ctrlKey || e.altKey || e.metaKey)) {
        showToast(t("toast_hotkey_needs_mod"), true);
        return;
      }
      parts.push(label);
      el.value = parts.join("+");
    });
  };
  bindHotkeyCapture("hotkeyMuteInput");
  bindHotkeyCapture("hotkeyAiInput");

  if ($("saveHotkeysBtn")) {
    $("saveHotkeysBtn").addEventListener("click", async () => {
      if (!api()) return;
      const m = ($("hotkeyMuteInput")?.value || "").trim();
      const a = ($("hotkeyAiInput")?.value || "").trim();
      const res = await api().set_hotkeys(m, a);
      if (res && res.ok && res.settings) {
        state.settings = res.settings;
        updateStatusUI();
        showToast(t("toast_hotkeys_saved"));
      } else {
        showToast(res?.error || "Invalid hotkey", true);
      }
    });
  }
  if ($("abWaveWrap")) {
    $("abWaveWrap").addEventListener("click", async (e) => {
      if (!api() || !state.abHasClip) return;
      const rect = e.currentTarget.getBoundingClientRect();
      const frac = Math.max(0, Math.min(0.99, (e.clientX - rect.left) / rect.width));
      await playAB(state.abMode, frac);
    });
  }

  // Devices
  $("inputDeviceSelect").addEventListener("change", async (e) => {
    const val = e.target.value === "" ? null : e.target.value;
    state.settings.input_device = val;
    if (api()) {
      const res = await api().set_devices(val, state.settings.output_device, state.settings.monitor_device);
      if (res && res.error) showToast(res.error, true);
      if (res && res.settings) {
        state.settings = res.settings;
        populateDeviceSelects();
      }
    }
  });
  $("outputDeviceSelect").addEventListener("change", async (e) => {
    const val = e.target.value === "" ? null : e.target.value;
    state.settings.output_device = val;
    if (api()) await api().set_devices(state.settings.input_device, val, state.settings.monitor_device);
  });
  $("monitorDeviceSelect").addEventListener("change", async (e) => {
    const val = e.target.value === "" ? null : e.target.value;
    state.settings.monitor_device = val;
    if (api()) await api().set_devices(state.settings.input_device, state.settings.output_device, val);
  });
  $("refreshDevicesBtn").addEventListener("click", async () => {
    await refreshDevices(true);
  });

  // Monitor toggle & volume
  $("monitorBtn").addEventListener("click", async () => {
    const next = !state.settings.monitor_enabled;
    state.settings.monitor_enabled = next;
    $("monitorBtn").classList.toggle("active", next);
    $("monitorVolWrap").style.display = next ? "block" : "none";
    await updateSetting({ monitor_enabled: next });
    if (next) showToast(t("toast_monitor_on"));
  });

  $("slider_monitor_volume").addEventListener("input", (e) => {
    const v = Number(e.target.value) / 100.0;
    $("val_monitor_volume").textContent = `${e.target.value}%`;
    updateSetting({ monitor_volume: v });
  });

  // Sliders
  document.querySelectorAll("input[data-param]").forEach((sl) => {
    sl.addEventListener("input", (e) => {
      const key = sl.dataset.param;
      const val = Number(e.target.value);
      const vl = $(`val_${key}`);
      if (vl) vl.textContent = formatParamValue(key, val);
      updateSetting({ [key]: val });
    });
  });

  // Toggles
  $("toggle_gate_enabled").addEventListener("change", (e) => {
    updateSetting({ gate_enabled: e.target.checked });
  });
  $("toggle_limiter_enabled").addEventListener("change", (e) => {
    updateSetting({ limiter_enabled: e.target.checked });
  });
  if ($("toggle_adaptive_denoise")) {
    $("toggle_adaptive_denoise").addEventListener("change", (e) => {
      updateSetting({ adaptive_denoise: e.target.checked });
    });
  }
  if ($("toggle_auto_gain_enabled")) {
    $("toggle_auto_gain_enabled").addEventListener("change", (e) => {
      updateSetting({ auto_gain_enabled: e.target.checked });
    });
  }
  if ($("toggle_gpu_enabled")) {
    $("toggle_gpu_enabled").addEventListener("change", (e) => {
      updateSetting({ gpu_enabled: e.target.checked });
    });
  }
  if ($("autoCalibrateBtn")) {
    $("autoCalibrateBtn").addEventListener("click", async () => {
      if (!api()) return;
      const btn = $("autoCalibrateBtn");
      btn.disabled = true;
      btn.textContent = t("calibrating");
      try {
        const res = await api().auto_calibrate_room();
        if (res && res.ok && res.settings) {
          state.settings = res.settings;
          syncControlsFromSettings();
          showToast(`${t("calibrated_ok")}\u200e${res.room_floor_db.toFixed(1)} dB • Hum: ${res.detected_hum.toUpperCase()}`);
        } else {
          showToast(res?.error || "Calibration failed", true);
        }
      } finally {
        btn.disabled = false;
        btn.textContent = t("btn_calibrate");
      }
    });
  }

  // Hum killer
  document.querySelectorAll("#humSeg .seg-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll("#humSeg .seg-btn").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      updateSetting({ hum_mode: btn.dataset.val });
    });
  });

  // Engine selector
  document.querySelectorAll("#engineGrid .engine-card").forEach((card) => {
    card.addEventListener("click", async () => {
      const eng = card.dataset.engine;
      document.querySelectorAll("#engineGrid .engine-card").forEach((c) => c.classList.remove("active"));
      card.classList.add("active");
      state.settings.engine = eng;
      updateStatusUI();
      if (api()) {
        const res = await api().set_engine(eng);
        if (res && res.status) $("engineDetailStatus").textContent = res.status;
      }
    });
  });

  $("resetPresetBtn").addEventListener("click", async () => {
    const key = state.settings.preset || "studio_broadcast";
    if (!api()) return;
    const res = await api().apply_preset(key);
    if (res && res.settings) {
      state.settings = res.settings;
      syncControlsFromSettings();
    }
  });

  // A/B Test Lab
  document.querySelectorAll("#abDurationSeg .seg-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll("#abDurationSeg .seg-btn").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      state.abDuration = Number(btn.dataset.sec);
    });
  });

  $("abRecordBtn").addEventListener("click", startABRecording);
  $("abPlayRawBtn").addEventListener("click", () => playAB("raw"));
  $("abPlayCleanBtn").addEventListener("click", () => playAB("clean"));
  $("abStopBtn").addEventListener("click", () => api() && api().ab_stop());
  $("abSaveBtn").addEventListener("click", async () => {
    if (!api()) return;
    const res = await api().ab_save_clean();
    if (res && res.ok) showToast(t("toast_saved") + " → " + res.filename);
    else showToast(res?.error || "Error", true);
  });

  // File Cleaner
  $("pickAndCleanBtn").addEventListener("click", startFileCleaning);
  $("openRecordingsBtn").addEventListener("click", () => api() && api().open_recordings_folder());

  // Setup
  if ($("installVbBtn")) {
    $("installVbBtn").addEventListener("click", async () => {
      if (!api()) return;
      const btn = $("installVbBtn");
      const bar = $("vbInstallBar");
      btn.disabled = true;
      bar.style.display = "block";
      bar.textContent = t("vb_downloading");
      const start = await api().install_vb_cable();
      if (!start || !start.ok) {
        btn.disabled = false;
        bar.textContent = start?.error || "Error";
        return;
      }
      const timer = setInterval(async () => {
        const st = await api().vb_install_status();
        if (!st) return;
        if (st.state === "downloading") {
          bar.textContent = t("vb_downloading");
        } else if (st.state === "extracting") {
          bar.textContent = t("vb_extracting");
        } else if (st.state === "done") {
          clearInterval(timer);
          btn.disabled = false;
          bar.textContent = t("vb_launched");
          showToast(t("vb_launched"));
        } else if (st.state === "error") {
          clearInterval(timer);
          btn.disabled = false;
          bar.textContent = `⚠️ ${st.message}`;
          showToast(st.message, true);
        }
      }, 250);
    });
  }
  $("downloadVbBtn").addEventListener("click", () => {
    if (api()) api().open_vb_cable_download();
  });
  $("rescanVbBtn").addEventListener("click", async () => {
    await refreshDevices(true);
  });
}

async function refreshDevices(notify = false) {
  if (!api()) return;
  const info = await api().get_devices();
  if (info) {
    state.devices = info;
    // VB-Cable was just installed and nothing is routed yet: use it, as the setup steps promise
    const cable = info.outputs.find((d) => d.is_vb_cable);
    if (cable && !state.settings.output_device) {
      state.settings.output_device = cable.index;
      await api().set_devices(state.settings.input_device, cable.index, state.settings.monitor_device);
    }
    populateDeviceSelects();
    if (notify) showToast(t("toast_devices_refreshed"));
  }
}

/* ==================== A/B Test Lab ==================== */
async function startABRecording() {
  if (!api()) return;
  const btn = $("abRecordBtn");
  btn.disabled = true;
  $("abPlayRawBtn").disabled = true;
  $("abPlayCleanBtn").disabled = true;
  $("abSaveBtn").disabled = true;
  $("abStopBtn").disabled = true;
  $("abStatusText").textContent = t("ab_recording");
  $("abProgress").style.width = "0%";

  const startRes = await api().ab_start_record(state.abDuration);
  if (!startRes || !startRes.ok) {
    showToast(startRes?.error || "Recording failed", true);
    btn.disabled = false;
    return;
  }

  const timer = setInterval(async () => {
    const st = await api().ab_status();
    if (!st) return;
    $("abProgress").style.width = `${Math.round((st.progress || 0) * 100)}%`;
    if (st.state === "processing") {
      $("abStatusText").textContent = t("ab_processing");
    } else if (st.state === "ready") {
      clearInterval(timer);
      btn.disabled = false;
      $("abPlayRawBtn").disabled = false;
      $("abPlayCleanBtn").disabled = false;
      $("abSaveBtn").disabled = false;
      $("abStopBtn").disabled = false;
      $("abProgress").style.width = "100%";
      $("abStatusText").textContent = t("ab_done");
      $("abRawFloor").textContent = `${st.raw_floor_db.toFixed(1)} dB`;
      $("abCleanFloor").textContent = `${st.clean_floor_db.toFixed(1)} dB`;
      const imp = st.improvement_db;
      $("abImprovement").textContent = `${imp >= 0 ? "+" : ""}${imp.toFixed(1)} dB`;
      state.abWaveRaw = st.wave_raw || [];
      state.abWaveClean = st.wave_clean || [];
      state.abHasClip = true;
      drawABWaveform();
    } else if (st.state === "error") {
      clearInterval(timer);
      btn.disabled = false;
      $("abStatusText").textContent = st.error || "Error";
      showToast(st.error || "Error", true);
    }
  }, 120);
}

async function playAB(mode, startFrac = null) {
  if (!api() || !state.abHasClip) return;
  state.abMode = mode;
  $("abPlayRawBtn").classList.toggle("active", mode === "raw");
  $("abPlayCleanBtn").classList.toggle("active", mode === "clean");
  await api().ab_play(mode, startFrac);

  clearInterval(state.abPlayTimer);
  const head = $("abPlayhead");
  state.abPlayTimer = setInterval(async () => {
    if (!api()) return;
    const p = await api().ab_play_progress();
    if (!p) return;
    if (head) {
      head.classList.toggle("active", !!p.playing);
      head.style.left = `${(p.position_frac || 0) * 100}%`;
    }
    if (!p.playing) {
      clearInterval(state.abPlayTimer);
      if (head) head.classList.remove("active");
    }
  }, 45);
}

function drawABWaveform() {
  const canvas = $("abWaveCanvas");
  if (!canvas) return;
  const dpr = window.devicePixelRatio || 1;
  const rect = canvas.getBoundingClientRect();
  if (rect.width === 0 || rect.height === 0) return;
  canvas.width = Math.round(rect.width * dpr);
  canvas.height = Math.round(rect.height * dpr);
  const ctx = canvas.getContext("2d");
  ctx.scale(dpr, dpr);

  const W = rect.width, H = rect.height, mid = H * 0.5;
  ctx.clearRect(0, 0, W, H);
  ctx.strokeStyle = "rgba(255,255,255,0.08)";
  ctx.beginPath();
  ctx.moveTo(0, mid);
  ctx.lineTo(W, mid);
  ctx.stroke();

  const raw = state.abWaveRaw || [];
  const clean = state.abWaveClean || [];
  const n = Math.max(raw.length, clean.length);
  if (!n) return;
  const barW = W / n;
  for (let i = 0; i < n; i++) {
    const x = i * barW;
    const rv = Math.min(1, (raw[i] || 0) * 1.4);
    const cv = Math.min(1, (clean[i] || 0) * 1.4);
    const rh = Math.max(2, rv * H * 0.85);
    const ch = Math.max(2, cv * H * 0.85);
    ctx.fillStyle = "rgba(245, 158, 11, 0.32)";
    ctx.fillRect(x + 0.5, mid - rh / 2, Math.max(1.2, barW - 1.2), rh);
    ctx.fillStyle = "rgba(52, 211, 153, 0.78)";
    ctx.fillRect(x + 0.5, mid - ch / 2, Math.max(1.2, barW - 1.2), ch);
  }
}

/* ==================== File Cleaner ==================== */
async function startFileCleaning() {
  if (!api()) return;
  const res = await api().pick_and_clean_file();
  if (!res || res.cancelled) return;
  if (!res.ok) {
    showToast(res.error || "Error", true);
    return;
  }
  $("pickAndCleanBtn").disabled = true;
  $("cleanerFileLabel").textContent = res.input_name || "";
  $("cleanerStatus").textContent = t("cleaner_working");
  $("cleanerProgress").style.width = "5%";

  const timer = setInterval(async () => {
    const st = await api().cleaner_status();
    if (!st) return;
    $("cleanerProgress").style.width = `${Math.round((st.progress || 0) * 100)}%`;
    if (st.state === "done") {
      clearInterval(timer);
      $("pickAndCleanBtn").disabled = false;
      $("cleanerProgress").style.width = "100%";
      $("cleanerStatus").textContent = t("cleaner_done");
      $("cleanerResultPath").textContent = st.output_name || "";
      $("cleanStatRaw").textContent = `${st.raw_floor_db.toFixed(1)} dB`;
      $("cleanStatOut").textContent = `${st.clean_floor_db.toFixed(1)} dB`;
      $("cleanStatGain").textContent = `+${Math.max(0, st.improvement_db).toFixed(1)} dB`;
      showToast(t("cleaner_done"));
    } else if (st.state === "error") {
      clearInterval(timer);
      $("pickAndCleanBtn").disabled = false;
      $("cleanerStatus").textContent = st.error || "Error";
      showToast(st.error || "Error", true);
    }
  }, 160);
}

/* ==================== EQ Frequency Response Curve ==================== */
function biquadMagDb(freq, fc, gainDb, q, type) {
  const sr = 48000;
  const w = (2 * Math.PI * freq) / sr;
  const w0 = (2 * Math.PI * fc) / sr;
  const cw = Math.cos(w0);
  const sw = Math.sin(w0);
  const alpha = sw / (2 * q);
  const A = Math.pow(10, gainDb / 40);
  let b0, b1, b2, a0, a1, a2;

  if (type === "lowshelf") {
    const sq = 2 * Math.sqrt(A) * alpha;
    b0 = A * (A + 1 - (A - 1) * cw + sq);
    b1 = 2 * A * (A - 1 - (A + 1) * cw);
    b2 = A * (A + 1 - (A - 1) * cw - sq);
    a0 = A + 1 + (A - 1) * cw + sq;
    a1 = -2 * (A - 1 + (A + 1) * cw);
    a2 = A + 1 + (A - 1) * cw - sq;
  } else if (type === "highshelf") {
    const sq = 2 * Math.sqrt(A) * alpha;
    b0 = A * (A + 1 + (A - 1) * cw + sq);
    b1 = -2 * A * (A - 1 + (A + 1) * cw);
    b2 = A * (A + 1 + (A - 1) * cw - sq);
    a0 = A + 1 - (A - 1) * cw + sq;
    a1 = 2 * (A - 1 - (A + 1) * cw);
    a2 = A + 1 - (A - 1) * cw - sq;
  } else if (type === "peak") {
    b0 = 1 + alpha * A;
    b1 = -2 * cw;
    b2 = 1 - alpha * A;
    a0 = 1 + alpha / A;
    a1 = -2 * cw;
    a2 = 1 - alpha / A;
  } else {
    // 2nd-order Butterworth highpass approximation
    const r = freq / fc;
    return 10 * Math.log10((r ** 4) / (1 + r ** 4) + 1e-8);
  }

  const c1 = Math.cos(-w), s1 = Math.sin(-w);
  const c2 = Math.cos(-2 * w), s2 = Math.sin(-2 * w);
  const nr = b0 + b1 * c1 + b2 * c2;
  const ni = b1 * s1 + b2 * s2;
  const dr = a0 + a1 * c1 + a2 * c2;
  const di = a1 * s1 + a2 * s2;
  const mag = Math.sqrt((nr * nr + ni * ni) / (dr * dr + di * di + 1e-12));
  return 20 * Math.log10(Math.max(mag, 1e-5));
}

function drawEQCurve() {
  const canvas = $("eqCanvas");
  if (!canvas) return;
  const dpr = window.devicePixelRatio || 1;
  const rect = canvas.getBoundingClientRect();
  if (rect.width === 0 || rect.height === 0) return;
  canvas.width = Math.round(rect.width * dpr);
  canvas.height = Math.round(rect.height * dpr);
  const ctx = canvas.getContext("2d");
  ctx.scale(dpr, dpr);

  const W = rect.width;
  const H = rect.height;
  const s = state.settings;
  const padX = 28, padY = 18;
  const plotW = W - padX * 2;
  const plotH = H - padY * 2;

  ctx.clearRect(0, 0, W, H);

  const fMin = 25, fMax = 20000;
  const dbMin = -12, dbMax = 12;
  const fx = (f) => padX + (Math.log10(f / fMin) / Math.log10(fMax / fMin)) * plotW;
  const dy = (db) => padY + ((dbMax - Math.max(dbMin, Math.min(dbMax, db))) / (dbMax - dbMin)) * plotH;

  // Grid
  ctx.strokeStyle = "rgba(255,255,255,0.055)";
  ctx.lineWidth = 1;
  ctx.font = "10px Consolas, monospace";
  ctx.fillStyle = "rgba(148,163,184,0.65)";

  for (const db of [-9, -6, -3, 0, 3, 6, 9]) {
    const y = dy(db);
    ctx.beginPath();
    ctx.strokeStyle = db === 0 ? "rgba(255,255,255,0.14)" : "rgba(255,255,255,0.045)";
    ctx.moveTo(padX, y);
    ctx.lineTo(W - padX, y);
    ctx.stroke();
    if (db % 6 === 0) ctx.fillText(`${db > 0 ? "+" : ""}${db}`, 4, y + 3);
  }

  for (const f of [50, 100, 200, 500, 1000, 2000, 5000, 10000, 16000]) {
    const x = fx(f);
    ctx.beginPath();
    ctx.strokeStyle = "rgba(255,255,255,0.04)";
    ctx.moveTo(x, padY);
    ctx.lineTo(x, H - padY);
    ctx.stroke();
    const label = f >= 1000 ? `${f / 1000}k` : String(f);
    ctx.fillText(label, x - 9, H - 5);
  }

  // Curve
  const pts = [];
  const N = 220;
  for (let i = 0; i <= N; i++) {
    const freq = fMin * Math.pow(fMax / fMin, i / N);
    let db = 0;
    db += biquadMagDb(freq, Number(s.low_cut_hz || 85), 0, 0.7, "hp");
    db += biquadMagDb(freq, 165, Number(s.warmth_db || 0), 0.72, "lowshelf");
    db += biquadMagDb(freq, 320, Number(s.demud_db || 0), 1.4, "peak");
    db += biquadMagDb(freq, 3400, Number(s.clarity_db || 0), 1.15, "peak");
    db += biquadMagDb(freq, 10500, Number(s.air_db || 0), 0.75, "highshelf");
    pts.push({ x: fx(freq), y: dy(db) });
  }

  // Gradient Fill
  const fillGrad = ctx.createLinearGradient(0, padY, 0, H - padY);
  fillGrad.addColorStop(0, "rgba(16,185,129,0.28)");
  fillGrad.addColorStop(0.5, "rgba(6,182,212,0.10)");
  fillGrad.addColorStop(1, "rgba(6,182,212,0.0)");

  ctx.beginPath();
  ctx.moveTo(pts[0].x, dy(0));
  pts.forEach((p) => ctx.lineTo(p.x, p.y));
  ctx.lineTo(pts[pts.length - 1].x, dy(0));
  ctx.closePath();
  ctx.fillStyle = fillGrad;
  ctx.fill();

  // Stroke
  const strokeGrad = ctx.createLinearGradient(padX, 0, W - padX, 0);
  strokeGrad.addColorStop(0, "#10b981");
  strokeGrad.addColorStop(0.5, "#06b6d4");
  strokeGrad.addColorStop(1, "#8b5cf6");

  ctx.beginPath();
  pts.forEach((p, idx) => (idx === 0 ? ctx.moveTo(p.x, p.y) : ctx.lineTo(p.x, p.y)));
  ctx.strokeStyle = strokeGrad;
  ctx.lineWidth = 2.6;
  ctx.shadowColor = "rgba(16,185,129,0.5)";
  ctx.shadowBlur = 10;
  ctx.stroke();
  ctx.shadowBlur = 0;

  // Control nodes
  const nodes = [
    { f: 165, db: Number(s.warmth_db || 0), c: "#10b981" },
    { f: 320, db: Number(s.demud_db || 0), c: "#f59e0b" },
    { f: 3400, db: Number(s.clarity_db || 0), c: "#06b6d4" },
    { f: 10500, db: Number(s.air_db || 0), c: "#8b5cf6" },
  ];
  for (const n of nodes) {
    const x = fx(n.f), y = dy(n.db);
    ctx.beginPath();
    ctx.arc(x, y, 5, 0, Math.PI * 2);
    ctx.fillStyle = "#0b111e";
    ctx.fill();
    ctx.lineWidth = 2.2;
    ctx.strokeStyle = n.c;
    ctx.stroke();
  }
}

/* ==================== Ultra-Light Event-Driven Visualizer ==================== */
function dbToPct(db) {
  return Math.max(0, Math.min(100, ((db + 68) / 68) * 100));
}

function drawMainVisualizer() {
  const studioView = $("view-studio");
  if (document.hidden || !studioView || !studioView.classList.contains("active")) return;

  const canvas = $("mainVisualizer");
  if (!canvas) return;
  const rect = canvas.getBoundingClientRect();
  if (rect.width === 0 || rect.height === 0) return;

  // Detect silence: avoid repainting the canvas when nothing is moving (saves GPU & PCIe copy!)
  let peak = 0;
  for (let i = 0; i < state.smoothSpecOut.length; i++) {
    if (state.smoothSpecOut[i] > peak) peak = state.smoothSpecOut[i];
    if (state.smoothSpecRaw[i] > peak) peak = state.smoothSpecRaw[i];
  }
  const isSilent = peak < 0.012;
  if (isSilent && state.vizWasSilent) return;
  state.vizWasSilent = isSilent;

  // Integer 1× pixels cut fill & cross-GPU copy bandwidth significantly while staying crisp
  const targetW = Math.round(rect.width);
  const targetH = Math.round(rect.height);
  if (canvas.width !== targetW || canvas.height !== targetH) {
    canvas.width = targetW;
    canvas.height = targetH;
  }
  const ctx = canvas.getContext("2d", { alpha: true });
  const W = targetW;
  const H = targetH;
  const midY = H * 0.5;
  ctx.clearRect(0, 0, W, H);

  // Subtle center axis
  ctx.fillStyle = "rgba(255,255,255,0.07)";
  ctx.fillRect(0, Math.round(midY), W, 1);

  if (isSilent) return;

  // Spectrum bars (flat crisp colors — zero gradient allocation or GPU blur)
  if (state.vizMode === "both" || state.vizMode === "spectrum") {
    const bins = state.smoothSpecOut.length;
    const barW = W / bins;
    const barFillW = Math.max(1.5, barW - 2.5);

    ctx.fillStyle = "rgba(245, 158, 11, 0.24)";
    for (let i = 0; i < bins; i++) {
      const rawV = state.smoothSpecRaw[i];
      if (rawV > 0.012) {
        const rh = rawV * H * 0.85;
        ctx.fillRect(i * barW + 1, H - rh, barFillW, rh);
      }
    }
    ctx.fillStyle = state.settings.enabled
      ? "rgba(16, 185, 129, 0.50)"
      : "rgba(244, 63, 94, 0.45)";
    for (let i = 0; i < bins; i++) {
      const outV = state.smoothSpecOut[i];
      if (outV > 0.012) {
        const oh = outV * H * 0.85;
        ctx.fillRect(i * barW + 1, H - oh, barFillW, oh);
      }
    }
  }

  // Waveform traces (single crisp line — zero shadowBlur or double-stroke pass)
  if (state.vizMode === "both" || state.vizMode === "wave") {
    const tracePath = (arr) => {
      const len = arr.length;
      ctx.beginPath();
      for (let i = 0; i < len; i++) {
        const x = (i / (len - 1)) * W;
        const y = midY - Math.max(-0.95, Math.min(0.95, arr[i] * 2.1)) * (H * 0.42);
        if (i === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      }
    };

    tracePath(state.waveRaw);
    ctx.strokeStyle = "rgba(245, 158, 11, 0.48)";
    ctx.lineWidth = 1.25;
    ctx.stroke();

    tracePath(state.waveOut);
    ctx.strokeStyle = state.settings.enabled ? "#34d399" : "#fb7185";
    ctx.lineWidth = 1.85;
    ctx.stroke();
  }
}

/* ==================== Backend Telemetry Polling ==================== */
async function pollTelemetry() {
  if (!api()) {
    setTimeout(pollTelemetry, 140);
    return;
  }
  // Zero UI/IPC CPU when minimized or hidden in System Tray during games!
  if (document.hidden) {
    setTimeout(pollTelemetry, 450);
    return;
  }
  try {
    const m = await api().get_telemetry();
    if (m) {
      const inDb = m.rms_in_db ?? -90;
      const outDb = m.rms_out_db ?? -90;
      const nrDb = m.noise_reduction_db ?? 0;

      $("inDbText").textContent = `${inDb.toFixed(0)} dB`;
      $("outDbText").textContent = `${outDb.toFixed(0)} dB`;
      $("inMeterFill").style.transform = `scaleX(${(dbToPct(inDb) / 100).toFixed(3)})`;
      $("outMeterFill").style.transform = `scaleX(${(dbToPct(outDb) / 100).toFixed(3)})`;
      $("nrDbText").textContent = `${nrDb.toFixed(1)} dB`;

      $("statLatency").textContent = `${(m.latency_ms ?? 0).toFixed(0)} ms`;
      const cpu = m.cpu_percent ?? 0;
      const cpuEl = $("statCpu");
      cpuEl.textContent = `${cpu.toFixed(0)}%`;
      cpuEl.className = `value ${cpu < 55 ? "good" : "warn"}`;

      // GR Pills
      const gGr = m.gate_gr_db ?? 0;
      const cGr = m.comp_gr_db ?? 0;
      const dGr = m.deess_gr_db ?? 0;
      const rGr = m.dereverb_gr_db ?? 0;
      const aGain = m.agc_gain_db ?? 0;
      const pg = $("pillGate"), pc = $("pillComp"), pd = $("pillDeess"), pr = $("pillRev"), pa = $("pillAgc");
      pg.textContent = `GATE ${gGr.toFixed(0)}dB`;
      pg.classList.toggle("active", gGr < -2);
      pc.textContent = `COMP ${cGr.toFixed(0)}dB`;
      pc.classList.toggle("active", cGr < -1);
      pd.textContent = `DE-S ${dGr.toFixed(0)}dB`;
      pd.classList.toggle("active", dGr < -1);
      if (pr) {
        pr.textContent = `REV ${rGr.toFixed(0)}dB`;
        pr.classList.toggle("active", rGr < -1.5);
      }
      if (pa) {
        pa.textContent = `AGC ${aGain >= 0 ? "+" : ""}${aGain.toFixed(0)}dB`;
        pa.classList.toggle("active", Math.abs(aGain) > 1);
      }

      // Reactive Power Ring pulse (quantized opacity — avoids conflicting with spinSlow transform)
      const energy = Math.max(0, Math.min(1, (outDb + 55) / 45));
      if (state.settings.enabled) {
        const q = Math.round(energy * 20) / 20;
        const ringKey = `${q}`;
        if (ringKey !== state.lastRingKey) {
          state.lastRingKey = ringKey;
          $("powerRing").style.opacity = String(0.32 + q * 0.58);
        }
      }

      if (m.wave_raw && m.wave_raw.length) {
        for (let i = 0; i < Math.min(128, m.wave_raw.length); i++) {
          state.waveRaw[i] = state.waveRaw[i] * 0.25 + m.wave_raw[i] * 0.75;
        }
      }
      if (m.wave_out && m.wave_out.length) {
        for (let i = 0; i < Math.min(128, m.wave_out.length); i++) {
          state.waveOut[i] = state.waveOut[i] * 0.25 + m.wave_out[i] * 0.75;
        }
      }
      if (m.spec_raw && m.spec_raw.length) {
        for (let i = 0; i < Math.min(64, m.spec_raw.length); i++) {
          const target = m.spec_raw[i];
          state.smoothSpecRaw[i] = target > state.smoothSpecRaw[i]
            ? state.smoothSpecRaw[i] * 0.3 + target * 0.7
            : state.smoothSpecRaw[i] * 0.78 + target * 0.22;
        }
      }
      if (m.spec_out && m.spec_out.length) {
        for (let i = 0; i < Math.min(64, m.spec_out.length); i++) {
          const target = m.spec_out[i];
          state.smoothSpecOut[i] = target > state.smoothSpecOut[i]
            ? state.smoothSpecOut[i] * 0.3 + target * 0.7
            : state.smoothSpecOut[i] * 0.78 + target * 0.22;
        }
      }

      if (m.engine_status) {
        $("engineDetailStatus").textContent = m.engine_status;
      }
      if (state.settings.engine === "deepfilter") {
        $("engineBadge").textContent = m.gpu_active
          ? "DeepFilterNet3 • GPU DX12"
          : "DeepFilterNet3 • CPU 48k";
      }
      if (m.device_error && m.device_error !== state.lastDevErr) {
        state.lastDevErr = m.device_error;
        showToast(m.device_error, true);
      } else if (!m.device_error) {
        state.lastDevErr = "";
      }
      drawMainVisualizer();
    }
  } catch (err) {
    // ignore transient bridge error during shutdown
  }
  setTimeout(pollTelemetry, 85);
}

/* ==================== Bootstrap ==================== */
async function initApp() {
  document.addEventListener("visibilitychange", () => {
    document.body.classList.toggle("tab-hidden", document.hidden);
    if (!document.hidden) {
      state.vizWasSilent = false;
      drawMainVisualizer();
    }
  });
  setupEventListeners();
  window.addEventListener("resize", () => {
    state.vizWasSilent = false;
    drawMainVisualizer();
    drawEQCurve();
  });

  if (!api()) {
    // Preview fallback when opened without pywebview
    applyLanguage("ar");
    return;
  }

  try {
    const boot = await api().bootstrap();
    if (boot) {
      state.settings = boot.settings || {};
      state.presets = boot.presets || {};
      state.customPresets = boot.custom_presets || {};
      state.devices = boot.devices || { inputs: [], outputs: [], vb_cable_installed: false };
      applyLanguage(state.settings.language || "ar");
      populateDeviceSelects();
      syncControlsFromSettings();
      if (boot.engine_status) $("engineDetailStatus").textContent = boot.engine_status;
    }
    if (window.__TAURI__ && window.__TAURI__.event) {
      window.__TAURI__.event.listen("settings-changed", (ev) => {
        if (ev && ev.payload) {
          state.settings = ev.payload;
          syncControlsFromSettings();
        }
      });
    }
  } catch (e) {
    console.error("Bootstrap error:", e);
  }
  pollTelemetry();
}

if (document.readyState === "loading") {
  window.addEventListener("DOMContentLoaded", initApp);
} else {
  initApp();
}
