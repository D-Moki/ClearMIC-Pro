//! Real-time low-latency WASAPI audio engine in pure Rust (cpal + crossbeam + rustfft).

use std::collections::VecDeque;
use std::sync::{
    atomic::{AtomicBool, AtomicU8, Ordering},
    Arc, Mutex,
};
use std::thread;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, SampleFormat, Stream, StreamConfig};
use crossbeam_channel::{bounded, unbounded, Receiver, Sender};
use rustfft::{num_complex::Complex, FftPlanner};
use serde::Serialize;

use crate::denoiser::NoiseSuppressor;
use crate::dsp::{lin_to_db, StudioDsp};
use crate::file_cleaner::StreamResampler;
use crate::presets::{AppSettings, SAMPLE_RATE};

const FFT_SIZE: usize = 1024;
const SPEC_BINS: usize = 64;
const WAVE_PTS: usize = 128;

#[derive(Debug, Clone, Serialize)]
pub struct AudioDeviceEntry {
    pub index: String, // device name acts as stable identifier across sessions
    pub name: String,
    pub hostapi: String,
    pub samplerate: u32,
    pub is_vb_cable: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeviceListResponse {
    pub inputs: Vec<AudioDeviceEntry>,
    pub outputs: Vec<AudioDeviceEntry>,
    pub vb_cable_installed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct TelemetrySnapshot {
    pub rms_in_db: f32,
    pub rms_out_db: f32,
    pub peak_out_db: f32,
    pub noise_reduction_db: f32,
    pub gate_gr_db: f32,
    pub comp_gr_db: f32,
    pub deess_gr_db: f32,
    pub dereverb_gr_db: f32,
    pub agc_gain_db: f32,
    pub declick_count: u32,
    pub gpu_active: bool,
    pub latency_ms: f32,
    pub cpu_percent: f32,
    pub wave_raw: Vec<f32>,
    pub wave_out: Vec<f32>,
    pub spec_raw: Vec<f32>,
    pub spec_out: Vec<f32>,
    pub engine_status: String,
    pub stream_active: bool,
    pub device_error: String,
}

impl Default for TelemetrySnapshot {
    fn default() -> Self {
        Self {
            rms_in_db: -90.0,
            rms_out_db: -90.0,
            peak_out_db: -90.0,
            noise_reduction_db: 0.0,
            gate_gr_db: 0.0,
            comp_gr_db: 0.0,
            deess_gr_db: 0.0,
            dereverb_gr_db: 0.0,
            agc_gain_db: 0.0,
            declick_count: 0,
            gpu_active: false,
            latency_ms: 52.0,
            cpu_percent: 0.0,
            wave_raw: vec![0.0; WAVE_PTS],
            wave_out: vec![0.0; WAVE_PTS],
            spec_raw: vec![0.0; SPEC_BINS],
            spec_out: vec![0.0; SPEC_BINS],
            engine_status: "Initializing...".into(),
            stream_active: false,
            device_error: String::new(),
        }
    }
}

fn is_vb_cable(name: &str) -> bool {
    let low = name.to_lowercase();
    low.contains("cable input") || low.contains("vb-audio") || low.contains("virtual cable")
}

pub fn list_audio_devices() -> DeviceListResponse {
    let host = cpal::default_host();
    let host_name = format!("{:?}", host.id());
    let mut inputs = Vec::new();
    let mut outputs = Vec::new();
    let mut vb_found = false;

    if let Ok(devs) = host.input_devices() {
        for d in devs {
            let name = d.name().unwrap_or_else(|_| "Unknown Input".into());
            let low = name.to_lowercase();
            if low.contains("cable output") || low.contains("vb-audio") {
                vb_found = true;
            }
            let sr = d
                .default_input_config()
                .map(|c| c.sample_rate().0)
                .unwrap_or(SAMPLE_RATE);
            inputs.push(AudioDeviceEntry {
                index: name.clone(),
                name,
                hostapi: host_name.clone(),
                samplerate: sr,
                is_vb_cable: false,
            });
        }
    }

    if let Ok(devs) = host.output_devices() {
        for d in devs {
            let name = d.name().unwrap_or_else(|_| "Unknown Output".into());
            let vb = is_vb_cable(&name);
            if vb {
                vb_found = true;
            }
            let sr = d
                .default_output_config()
                .map(|c| c.sample_rate().0)
                .unwrap_or(SAMPLE_RATE);
            outputs.push(AudioDeviceEntry {
                index: name.clone(),
                name,
                hostapi: host_name.clone(),
                samplerate: sr,
                is_vb_cable: vb,
            });
        }
    }

    outputs.sort_by(|a, b| {
        b.is_vb_cable
            .cmp(&a.is_vb_cable)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    DeviceListResponse {
        inputs,
        outputs,
        vb_cable_installed: vb_found,
    }
}

/// Audio waiting for an output device, already converted from 48 kHz to the device's own rate.
pub(crate) struct OutputRing {
    buf: VecDeque<f32>,
    last: f32,
    rate: u32,
    resampler: StreamResampler,
}

impl OutputRing {
    fn new() -> Self {
        Self {
            buf: VecDeque::with_capacity(SAMPLE_RATE as usize / 2),
            last: 0.0,
            rate: SAMPLE_RATE,
            resampler: StreamResampler::new(SAMPLE_RATE, SAMPLE_RATE),
        }
    }

    fn clear(&mut self) {
        self.buf.clear();
        self.last = 0.0;
    }

    /// Start over for a device that plays `rate` samples per second.
    fn set_rate(&mut self, rate: u32) {
        self.clear();
        self.rate = rate;
        self.resampler = StreamResampler::new(SAMPLE_RATE, rate);
    }

    fn push(&mut self, samples: &[f32]) {
        self.resampler.process(samples, &mut self.buf);
        // Ultra-tight latency ceiling: keep ring buffer under ~30 ms (1440 samples @ 48 kHz)
        // Eliminates the old 110 ms queue bloat that caused noticeable delay in Discord!
        let max_fill = self.rate as usize * 30 / 1000;
        let excess = self.buf.len().saturating_sub(max_fill);
        self.buf.drain(..excess);
    }

    fn buffered_ms(&self) -> f32 {
        (self.buf.len() as f32 / self.rate as f32) * 1000.0
    }

    fn pop_into(&mut self, out: &mut [f32], channels: usize, gain: f32) {
        let frames = out.len() / channels.max(1);
        for f in 0..frames {
            let s = if let Some(v) = self.buf.pop_front() {
                self.last = v;
                v * gain
            } else {
                // Smooth fade-out instead of click on underrun
                self.last *= 0.92;
                self.last * gain
            };
            for c in 0..channels {
                out[f * channels + c] = s;
            }
        }
    }
}

struct SpectrumAnalyzer {
    fft: Arc<dyn rustfft::Fft<f32>>,
    win: Vec<f32>,
    bin_ranges: Vec<(usize, usize)>,
    work: Vec<Complex<f32>>,
}

impl SpectrumAnalyzer {
    fn new() -> Self {
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(FFT_SIZE);
        let win: Vec<f32> = (0..FFT_SIZE)
            .map(|i| 0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / (FFT_SIZE - 1) as f32).cos()))
            .collect();

        let freq_step = SAMPLE_RATE as f32 / FFT_SIZE as f32;
        let f_min = 55.0_f32;
        let f_max = 16500.0_f32;
        let mut bin_ranges = Vec::with_capacity(SPEC_BINS);
        for i in 0..SPEC_BINS {
            let e0 = f_min * (f_max / f_min).powf(i as f32 / SPEC_BINS as f32);
            let e1 = f_min * (f_max / f_min).powf((i + 1) as f32 / SPEC_BINS as f32);
            let lo = (e0 / freq_step).floor() as usize;
            let mut hi = (e1 / freq_step).ceil() as usize;
            if hi <= lo {
                hi = (lo + 1).min(FFT_SIZE / 2 + 1);
            }
            bin_ranges.push((lo.min(FFT_SIZE / 2), hi.min(FFT_SIZE / 2 + 1)));
        }
        Self {
            fft,
            win,
            bin_ranges,
            work: vec![Complex::new(0.0_f32, 0.0); FFT_SIZE],
        }
    }

    fn compute(&mut self, buf: &[f32]) -> Vec<f32> {
        self.work.fill(Complex::new(0.0_f32, 0.0));
        let start = FFT_SIZE.saturating_sub(buf.len());
        let src_start = buf.len().saturating_sub(FFT_SIZE);
        for i in 0..(FFT_SIZE - start) {
            self.work[start + i] = Complex::new(buf[src_start + i] * self.win[start + i], 0.0);
        }
        self.fft.process(&mut self.work);

        let scale = 1.0 / (FFT_SIZE as f32 * 0.25);
        let mut out = Vec::with_capacity(SPEC_BINS);
        for &(lo, hi) in &self.bin_ranges {
            let mut mx = 0.0_f32;
            for k in lo..hi {
                let c = self.work[k];
                let mag = (c.re * c.re + c.im * c.im).sqrt() * scale;
                if mag > mx {
                    mx = mag;
                }
            }
            let db = 20.0 * mx.max(1e-5).log10();
            let norm = ((db + 64.0) / 58.0).clamp(0.0, 1.0);
            out.push((norm * 1000.0).round() / 1000.0);
        }
        out
    }
}

fn downsample_wave(buf: &[f32]) -> Vec<f32> {
    if buf.is_empty() {
        return vec![0.0; WAVE_PTS];
    }
    let slice = if buf.len() > 512 {
        &buf[buf.len() - 512..]
    } else {
        buf
    };
    let mut out = Vec::with_capacity(WAVE_PTS);
    for i in 0..WAVE_PTS {
        let idx = ((i as f32 / WAVE_PTS as f32) * slice.len() as f32) as usize;
        let v = slice[idx.min(slice.len() - 1)];
        out.push((v * 10000.0).round() / 10000.0);
    }
    out
}

enum ControlMsg {
    ReopenDevices {
        input: Option<String>,
        output: Option<String>,
        monitor: Option<String>,
    },
    ToggleMonitor(bool),
    SetEngine(String),
    Stop,
}

#[derive(Default)]
pub struct AbRecordState {
    pub active: bool,
    pub target_samples: usize,
    pub buffer: Vec<f32>,
}

pub fn channel_mode_to_u8(mode: &str) -> u8 {
    match mode {
        "left" => 1,
        "right" => 2,
        _ => 0,
    }
}

pub struct AudioEngine {
    pub settings: Arc<Mutex<AppSettings>>,
    pub telemetry: Arc<Mutex<TelemetrySnapshot>>,
    pub ab_record: Arc<Mutex<AbRecordState>>,
    pub engine_status: Arc<Mutex<String>>,
    pub input_channel_mode: Arc<AtomicU8>,
    ctrl_tx: Sender<ControlMsg>,
    running: Arc<AtomicBool>,
}

impl AudioEngine {
    pub fn start(initial_settings: AppSettings) -> Self {
        let input_channel_mode = Arc::new(AtomicU8::new(channel_mode_to_u8(&initial_settings.input_channel)));
        let settings = Arc::new(Mutex::new(initial_settings.clone()));
        let telemetry = Arc::new(Mutex::new(TelemetrySnapshot::default()));
        let ab_record = Arc::new(Mutex::new(AbRecordState::default()));
        let engine_status = Arc::new(Mutex::new("Loading AI engine...".into()));
        let running = Arc::new(AtomicBool::new(true));

        let (ctrl_tx, ctrl_rx) = unbounded::<ControlMsg>();
        let (audio_tx, audio_rx) = bounded::<(Vec<f32>, u32)>(24);

        let primary_ring = Arc::new(Mutex::new(OutputRing::new()));
        let monitor_ring = Arc::new(Mutex::new(OutputRing::new()));

        // Stream manager thread (owns non-Send cpal::Stream handles safely!)
        {
            let settings_c = Arc::clone(&settings);
            let tele_c = Arc::clone(&telemetry);
            let pri_c = Arc::clone(&primary_ring);
            let mon_c = Arc::clone(&monitor_ring);
            let status_c = Arc::clone(&engine_status);
            let ch_mode_c = Arc::clone(&input_channel_mode);
            let audio_tx_c = audio_tx.clone();

            thread::Builder::new()
                .name("clearmic-streams".into())
                .spawn(move || {
                    stream_manager_loop(
                        ctrl_rx,
                        audio_tx_c,
                        settings_c,
                        tele_c,
                        pri_c,
                        mon_c,
                        status_c,
                        ch_mode_c,
                    );
                })
                .expect("spawn stream manager");
        }

        // DSP + AI processing worker thread
        {
            let settings_c = Arc::clone(&settings);
            let tele_c = Arc::clone(&telemetry);
            let ab_c = Arc::clone(&ab_record);
            let pri_c = Arc::clone(&primary_ring);
            let mon_c = Arc::clone(&monitor_ring);
            let status_c = Arc::clone(&engine_status);
            let running_c = Arc::clone(&running);

            thread::Builder::new()
                .name("clearmic-dsp".into())
                .spawn(move || {
                    dsp_worker_loop(
                        audio_rx,
                        settings_c,
                        tele_c,
                        ab_c,
                        pri_c,
                        mon_c,
                        status_c,
                        running_c,
                    );
                })
                .expect("spawn dsp worker");
        }

        // Ask stream manager to pick best default working devices immediately
        let _ = ctrl_tx.send(ControlMsg::ReopenDevices {
            input: initial_settings.input_device,
            output: initial_settings.output_device,
            monitor: initial_settings.monitor_device,
        });

        Self {
            settings,
            telemetry,
            ab_record,
            engine_status,
            input_channel_mode,
            ctrl_tx,
            running,
        }
    }

    pub fn set_channel_mode(&self, mode: &str) {
        self.input_channel_mode.store(channel_mode_to_u8(mode), Ordering::Relaxed);
    }

    pub fn update_settings_monitor(&self, mon_enabled: bool) {
        let _ = self.ctrl_tx.send(ControlMsg::ToggleMonitor(mon_enabled));
    }

    pub fn set_devices(&self, input: Option<String>, output: Option<String>, monitor: Option<String>) {
        {
            let mut s = self.settings.lock().unwrap();
            s.input_device = input.clone();
            s.output_device = output.clone();
            s.monitor_device = monitor.clone();
        }
        let _ = self.ctrl_tx.send(ControlMsg::ReopenDevices {
            input,
            output,
            monitor,
        });
    }

    pub fn set_engine(&self, engine: String) {
        let _ = self.ctrl_tx.send(ControlMsg::SetEngine(engine));
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
        let _ = self.ctrl_tx.send(ControlMsg::Stop);
    }
}

#[inline]
fn extract_mono_f32(frame: &[f32], ch_mode: u8) -> f32 {
    if frame.len() == 1 {
        return frame[0];
    }
    match ch_mode {
        1 => frame[0],
        2 => frame[1.min(frame.len() - 1)],
        _ => frame.iter().copied().sum::<f32>() / frame.len() as f32,
    }
}

#[inline]
fn extract_mono_i16(frame: &[i16], ch_mode: u8) -> f32 {
    if frame.len() == 1 {
        return frame[0] as f32 / 32768.0;
    }
    match ch_mode {
        1 => frame[0] as f32 / 32768.0,
        2 => frame[1.min(frame.len() - 1)] as f32 / 32768.0,
        _ => frame.iter().map(|&v| v as f32 / 32768.0).sum::<f32>() / frame.len() as f32,
    }
}

/// Order in which to try microphones, lowest first.
fn input_rank(name: &str, requested: Option<&str>, default: Option<&str>) -> u8 {
    let low = name.to_lowercase();
    if requested == Some(name) {
        0
    } else if is_vb_cable(name) {
        // "CABLE Output" carries what we send to "CABLE Input". Falling back to it (Windows may
        // well have made it the default microphone) would feed the app its own output.
        5
    } else if default == Some(name) {
        1
    } else if low.contains("external microphone") {
        2
    } else if low.contains("droidcam") {
        4
    } else {
        3
    }
}

fn open_input_device(
    name_opt: Option<&str>,
    audio_tx: Sender<(Vec<f32>, u32)>,
    ch_mode: Arc<AtomicU8>,
) -> Result<(Stream, String, u32, String), String> {
    let host = cpal::default_host();
    let default_name = host.default_input_device().and_then(|d| d.name().ok());

    let mut all_devs: Vec<cpal::Device> = host
        .input_devices()
        .map(|it| it.collect())
        .unwrap_or_default();

    all_devs.sort_by_key(|d| {
        input_rank(&d.name().unwrap_or_default(), name_opt, default_name.as_deref())
    });

    let mut requested_err = String::new();

    for dev in all_devs {
        let nm = match dev.name() {
            Ok(n) => n,
            Err(_) => continue,
        };
        let def_cfg = match dev.default_input_config() {
            Ok(c) => c,
            Err(e) => {
                if name_opt == Some(nm.as_str()) {
                    requested_err = format!("Failed to open '{nm}': {e}");
                }
                continue;
            }
        };
        let sr = def_cfg.sample_rate().0;
        let ch = def_cfg.channels() as usize;
        let mut cfg_low: StreamConfig = def_cfg.clone().into();
        cfg_low.buffer_size = BufferSize::Fixed(512);
        let cfg_def: StreamConfig = def_cfg.clone().into();
        let tx = audio_tx.clone();
        let cm = Arc::clone(&ch_mode);

        let build_in = |cfg: &StreamConfig| {
            let tx_i = tx.clone();
            let cm_i = Arc::clone(&cm);
            match def_cfg.sample_format() {
                SampleFormat::F32 => dev.build_input_stream(
                    cfg,
                    move |data: &[f32], _| {
                        let mode = cm_i.load(Ordering::Relaxed);
                        let mut mono = Vec::with_capacity(data.len() / ch.max(1) + 1);
                        for frame in data.chunks(ch.max(1)) {
                            mono.push(extract_mono_f32(frame, mode));
                        }
                        let _ = tx_i.try_send((mono, sr));
                    },
                    |_| {},
                    None,
                ),
                SampleFormat::I16 => dev.build_input_stream(
                    cfg,
                    move |data: &[i16], _| {
                        let mode = cm_i.load(Ordering::Relaxed);
                        let mut mono = Vec::with_capacity(data.len() / ch.max(1) + 1);
                        for frame in data.chunks(ch.max(1)) {
                            mono.push(extract_mono_i16(frame, mode));
                        }
                        let _ = tx_i.try_send((mono, sr));
                    },
                    |_| {},
                    None,
                ),
                _ => Err(cpal::BuildStreamError::StreamConfigNotSupported),
            }
        };

        let stream_res = build_in(&cfg_low).or_else(|_| build_in(&cfg_def));

        match stream_res {
            Ok(stream) => {
                if let Err(e) = stream.play() {
                    if name_opt == Some(nm.as_str()) {
                        requested_err = format!("Cannot start '{nm}': {e}");
                    }
                    continue;
                }
                let warn = if !requested_err.is_empty() && name_opt != Some(nm.as_str()) {
                    format!("{requested_err} — switched to '{nm}'")
                } else {
                    String::new()
                };
                return Ok((stream, nm, sr, warn));
            }
            Err(e) => {
                if name_opt == Some(nm.as_str()) {
                    requested_err = format!("Cannot open '{nm}': {e}");
                }
            }
        }
    }
    Err(if requested_err.is_empty() {
        "No working microphone found".into()
    } else {
        requested_err
    })
}

pub fn open_output_device(
    name_opt: Option<&str>,
    ring: Arc<Mutex<OutputRing>>,
    vol_fn: impl Fn() -> f32 + Send + Sync + 'static,
) -> Option<(Stream, String, u32)> {
    let target_name = name_opt?;
    let host = cpal::default_host();
    let dev = host
        .output_devices()
        .ok()?
        .find(|d| d.name().ok().as_deref() == Some(target_name))?;

    let def_cfg = dev.default_output_config().ok()?;
    let sr = def_cfg.sample_rate().0;
    let ch = def_cfg.channels() as usize;
    let mut cfg_low: StreamConfig = def_cfg.clone().into();
    cfg_low.buffer_size = BufferSize::Fixed(512);
    let cfg_def: StreamConfig = def_cfg.clone().into();
    let vol_fn = Arc::new(vol_fn);
    if let Ok(mut r) = ring.lock() {
        r.set_rate(sr);
    }

    let build_out = |cfg: &StreamConfig| {
        let r_i = Arc::clone(&ring);
        let v_i = Arc::clone(&vol_fn);
        match def_cfg.sample_format() {
            SampleFormat::F32 => dev.build_output_stream(
                cfg,
                move |data: &mut [f32], _| {
                    if let Ok(mut r) = r_i.lock() {
                        r.pop_into(data, ch.max(1), v_i());
                    }
                },
                |_| {},
                None,
            ),
            SampleFormat::I16 => dev.build_output_stream(
                cfg,
                move |data: &mut [i16], _| {
                    let mut tmp = vec![0.0_f32; data.len()];
                    if let Ok(mut r) = r_i.lock() {
                        r.pop_into(&mut tmp, ch.max(1), v_i());
                    }
                    for (dst, &src) in data.iter_mut().zip(tmp.iter()) {
                        *dst = (src.clamp(-1.0, 1.0) * 32767.0) as i16;
                    }
                },
                |_| {},
                None,
            ),
            _ => Err(cpal::BuildStreamError::StreamConfigNotSupported),
        }
    };

    let stream = build_out(&cfg_low).or_else(|_| build_out(&cfg_def)).ok()?;
    stream.play().ok()?;
    Some((stream, target_name.to_string(), sr))
}

fn stream_manager_loop(
    ctrl_rx: Receiver<ControlMsg>,
    audio_tx: Sender<(Vec<f32>, u32)>,
    settings: Arc<Mutex<AppSettings>>,
    telemetry: Arc<Mutex<TelemetrySnapshot>>,
    primary_ring: Arc<Mutex<OutputRing>>,
    monitor_ring: Arc<Mutex<OutputRing>>,
    _engine_status: Arc<Mutex<String>>,
    ch_mode: Arc<AtomicU8>,
) {
    let mut _in_stream: Option<Stream> = None;
    let mut _out_stream: Option<Stream> = None;
    let mut _mon_stream: Option<Stream> = None;

    let reopen_monitor = |mon_stream: &mut Option<Stream>| {
        *mon_stream = None;
        if let Ok(mut r) = monitor_ring.lock() {
            r.clear();
        }
        let (enabled, dev_name) = {
            let s = settings.lock().unwrap();
            (s.monitor_enabled, s.monitor_device.clone())
        };
        if !enabled {
            return;
        }
        // Pick Headphones automatically if none specified
        let chosen = dev_name.or_else(|| {
            let list = list_audio_devices();
            list.outputs
                .iter()
                .find(|d| d.name.to_lowercase().contains("headphone"))
                .or_else(|| list.outputs.iter().find(|d| !d.is_vb_cable))
                .map(|d| d.name.clone())
        });
        if let Some(nm) = chosen {
            let s_vol = Arc::clone(&settings);
            if let Some((st, actual, _sr)) = open_output_device(
                Some(&nm),
                Arc::clone(&monitor_ring),
                move || s_vol.lock().map(|s| s.monitor_volume).unwrap_or(0.65),
            ) {
                *mon_stream = Some(st);
                if let Ok(mut s) = settings.lock() {
                    s.monitor_device = Some(actual);
                }
            }
        }
    };

    while let Ok(msg) = ctrl_rx.recv() {
        match msg {
            ControlMsg::ReopenDevices {
                input,
                output,
                monitor,
            } => {
                // Reopen input
                _in_stream = None;
                match open_input_device(input.as_deref(), audio_tx.clone(), Arc::clone(&ch_mode)) {
                    Ok((st, actual_name, _sr, warn)) => {
                        _in_stream = Some(st);
                        if let Ok(mut s) = settings.lock() {
                            s.input_device = Some(actual_name);
                        }
                        if let Ok(mut t) = telemetry.lock() {
                            t.stream_active = true;
                            t.device_error = warn;
                        }
                    }
                    Err(err) => {
                        if let Ok(mut t) = telemetry.lock() {
                            t.stream_active = false;
                            t.device_error = err;
                        }
                    }
                }

                // Reopen primary output (auto-picks VB-Cable Input ONLY if installed)
                _out_stream = None;
                if let Ok(mut r) = primary_ring.lock() {
                    r.clear();
                }
                let out_target = output.or_else(|| {
                    list_audio_devices()
                        .outputs
                        .into_iter()
                        .find(|d| d.is_vb_cable)
                        .map(|d| d.name)
                });
                if let Some(nm) = out_target {
                    if let Some((st, actual, _sr)) =
                        open_output_device(Some(&nm), Arc::clone(&primary_ring), || 1.0)
                    {
                        _out_stream = Some(st);
                        if let Ok(mut s) = settings.lock() {
                            s.output_device = Some(actual);
                        }
                    }
                }

                if monitor.is_some() {
                    if let Ok(mut s) = settings.lock() {
                        s.monitor_device = monitor;
                    }
                }
                reopen_monitor(&mut _mon_stream);
            }
            ControlMsg::ToggleMonitor(enabled) => {
                if let Ok(mut s) = settings.lock() {
                    s.monitor_enabled = enabled;
                }
                reopen_monitor(&mut _mon_stream);
            }
            ControlMsg::SetEngine(eng) => {
                // Handled directly inside DSP worker polling settings.engine
                if let Ok(mut s) = settings.lock() {
                    s.engine = eng;
                }
            }
            ControlMsg::Stop => {
                break;
            }
        }
    }
}

fn dsp_worker_loop(
    audio_rx: Receiver<(Vec<f32>, u32)>,
    settings: Arc<Mutex<AppSettings>>,
    telemetry: Arc<Mutex<TelemetrySnapshot>>,
    ab_record: Arc<Mutex<AbRecordState>>,
    primary_ring: Arc<Mutex<OutputRing>>,
    monitor_ring: Arc<Mutex<OutputRing>>,
    engine_status: Arc<Mutex<String>>,
    running: Arc<AtomicBool>,
) {
    let (initial_eng, initial_gpu) = {
        let s = settings.lock().unwrap();
        (s.engine.clone(), s.gpu_enabled)
    };
    let mut suppressor = NoiseSuppressor::new_with_gpu(&initial_eng, initial_gpu);
    let mut active_requested_eng = initial_eng;
    let mut active_requested_gpu = initial_gpu;
    if let Ok(mut st) = engine_status.lock() {
        *st = suppressor.status_text.clone();
    }
    if let Ok(mut s) = settings.lock() {
        s.engine = suppressor.engine_name.clone();
    }

    let mut dsp = StudioDsp::new(SAMPLE_RATE);
    let mut analyzer = SpectrumAnalyzer::new();
    let mut viz_raw = vec![0.0_f32; FFT_SIZE];
    let mut viz_out = vec![0.0_f32; FFT_SIZE];
    let mut in_fifo = VecDeque::<f32>::with_capacity(4096);
    let mut in_resampler = StreamResampler::new(SAMPLE_RATE, SAMPLE_RATE);
    let mut block = suppressor.block_size();
    let mut raw_blk = vec![0.0_f32; block];
    let mut out_blk = vec![0.0_f32; block];
    let mut nr_smooth = 0.0_f32;
    let mut cpu_smooth = 0.0_f32;
    let mut viz_counter = 0u32;
    let mut s = settings.lock().unwrap().clone();
    let mut last_settings_poll = Instant::now();

    while running.load(Ordering::Relaxed) {
        let (chunk, sr) = match audio_rx.recv_timeout(Duration::from_millis(80)) {
            Ok(item) => item,
            Err(_) => continue,
        };

        // Poll settings snapshot at ~25 Hz instead of cloning strings every single callback
        if last_settings_poll.elapsed() >= Duration::from_millis(40) {
            s = settings.lock().unwrap().clone();
            last_settings_poll = Instant::now();
            if s.engine != active_requested_eng || s.gpu_enabled != active_requested_gpu {
                active_requested_eng = s.engine.clone();
                active_requested_gpu = s.gpu_enabled;
                let status = suppressor.set_engine_with_gpu(&active_requested_eng, active_requested_gpu);
                if let Ok(mut st) = engine_status.lock() {
                    *st = status;
                }
                block = suppressor.block_size();
                raw_blk.resize(block, 0.0);
                out_blk.resize(block, 0.0);
            }
        }

        if sr != in_resampler.from_sr() {
            in_resampler = StreamResampler::new(sr, SAMPLE_RATE);
        }
        in_resampler.process(&chunk, &mut in_fifo);

        // Process in the engine's own block (10 ms RNNoise, 10.67 ms others) — zero per-block heap allocation!
        while in_fifo.len() >= block {
            let t0 = Instant::now();
            for v in raw_blk.iter_mut() {
                *v = in_fifo.pop_front().unwrap_or(0.0);
            }

            // Tap raw audio for A/B comparison recorder
            if let Ok(mut ab) = ab_record.lock() {
                if ab.active {
                    let rem = ab.target_samples.saturating_sub(ab.buffer.len());
                    let take = rem.min(raw_blk.len());
                    ab.buffer.extend_from_slice(&raw_blk[..take]);
                    if ab.buffer.len() >= ab.target_samples {
                        ab.active = false;
                    }
                }
            }

            out_blk.copy_from_slice(&raw_blk);
            let (rms_in, rms_out, peak_out, gate_gr, comp_gr, deess_gr, derev_gr, agc_db, algo_lat) = if s.muted {
                out_blk.fill(0.0);
                let mut sq = 0.0_f64;
                for &v in raw_blk.iter() {
                    sq += (v as f64) * (v as f64);
                }
                let in_db = lin_to_db((sq / block as f64 + 1e-12).sqrt() as f32);
                (in_db, -90.0, -90.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
            } else if s.enabled {
                dsp.process_pre(&mut out_blk, &s);
                let sp = suppressor.process(&mut out_blk, s.denoise_strength, s.adaptive_denoise);
                dsp.process_post(&mut out_blk, &s, sp);
                (
                    dsp.metrics.rms_in_db,
                    dsp.metrics.rms_out_db,
                    dsp.metrics.peak_out_db,
                    dsp.metrics.gate_gr_db,
                    dsp.metrics.comp_gr_db,
                    dsp.metrics.deess_gr_db,
                    dsp.metrics.dereverb_gr_db,
                    dsp.metrics.agc_gain_db,
                    suppressor.latency_ms,
                )
            } else {
                let mut sq = 0.0_f64;
                let mut pk = 0.0_f32;
                for v in out_blk.iter_mut() {
                    *v = v.clamp(-1.0, 1.0);
                    sq += (*v as f64) * (*v as f64);
                    if v.abs() > pk {
                        pk = v.abs();
                    }
                }
                let db = lin_to_db((sq / block as f64 + 1e-12).sqrt() as f32);
                (db, db, lin_to_db(pk), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
            };

            if let Ok(mut r) = primary_ring.lock() {
                r.push(&out_blk);
            }
            if let Ok(mut r) = monitor_ring.lock() {
                r.push(&out_blk);
            }

            let elapsed_ms = t0.elapsed().as_secs_f32() * 1000.0;
            let budget_ms = (block as f32 / SAMPLE_RATE as f32) * 1000.0;
            let cpu = ((elapsed_ms / budget_ms) * 100.0).min(100.0);
            cpu_smooth = cpu_smooth * 0.85 + cpu * 0.15;

            let nr_inst = if s.enabled && rms_in > -80.0 {
                (rms_in - rms_out).max(0.0)
            } else {
                0.0
            };
            nr_smooth = nr_smooth * 0.8 + nr_inst * 0.2;

            // Shift visualizer windows
            let shift = block.min(FFT_SIZE);
            viz_raw.copy_within(shift..FFT_SIZE, 0);
            viz_raw[FFT_SIZE - shift..].copy_from_slice(&raw_blk[block - shift..]);
            viz_out.copy_within(shift..FFT_SIZE, 0);
            viz_out[FFT_SIZE - shift..].copy_from_slice(&out_blk[block - shift..]);

            // Throttle expensive FFT + telemetry snapshots to ~16 Hz (every 6th block)
            viz_counter = viz_counter.wrapping_add(1);
            if viz_counter % 6 == 0 {
                let ring_ms = primary_ring.lock().map(|r| r.buffered_ms()).unwrap_or(0.0);
                let lim_ms = if s.enabled && s.limiter_enabled { 2.0 } else { 0.0 };
                let spec_r = analyzer.compute(&viz_raw);
                let spec_o = analyzer.compute(&viz_out);
                let wave_r = downsample_wave(&viz_raw);
                let wave_o = downsample_wave(&viz_out);
                if let Ok(mut t) = telemetry.lock() {
                    t.rms_in_db = (rms_in * 10.0).round() / 10.0;
                    t.rms_out_db = (rms_out * 10.0).round() / 10.0;
                    t.peak_out_db = (peak_out * 10.0).round() / 10.0;
                    t.noise_reduction_db = (nr_smooth * 10.0).round() / 10.0;
                    t.gate_gr_db = (gate_gr * 10.0).round() / 10.0;
                    t.comp_gr_db = (comp_gr * 10.0).round() / 10.0;
                    t.deess_gr_db = (deess_gr * 10.0).round() / 10.0;
                    t.dereverb_gr_db = (derev_gr * 10.0).round() / 10.0;
                    t.agc_gain_db = (agc_db * 10.0).round() / 10.0;
                    t.declick_count = dsp.metrics.declick_count;
                    t.gpu_active = suppressor.gpu_active;
                    t.latency_ms = ((algo_lat + budget_ms + ring_ms + lim_ms) * 10.0).round() / 10.0;
                    t.cpu_percent = (cpu_smooth * 10.0).round() / 10.0;
                    t.wave_raw = wave_r;
                    t.wave_out = wave_o;
                    t.spec_raw = spec_r;
                    t.spec_out = spec_o;
                    t.engine_status = suppressor.status_text.clone();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_keeps_its_pitch_on_devices_at_any_rate() {
        for rate in [48_000_u32, 44_100, 96_000, 16_000] {
            let mut ring = OutputRing::new();
            ring.set_rate(rate);
            let tone = |i: usize| (std::f64::consts::TAU * 1000.0 * i as f64 / 48_000.0).sin() as f32;

            // The engine delivers 10 ms at 48 kHz, the device takes 10 ms at its own rate.
            ring.push(&(0..480).map(tone).collect::<Vec<_>>());
            let mut played = Vec::new();
            for block in 1..=110 {
                ring.push(&(block * 480..(block + 1) * 480).map(tone).collect::<Vec<_>>());
                let mut buf = vec![0.0; rate as usize / 100];
                ring.pop_into(&mut buf, 1, 1.0);
                played.extend(buf);
            }

            // One second, after the start-up: a 1 kHz sine and nothing else.
            let second = &played[rate as usize / 10..rate as usize * 11 / 10];
            let rising = second.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
            assert!((999..=1001).contains(&rising), "{rate} Hz device plays {rising} Hz");

            let w = std::f32::consts::TAU * 1000.0 / rate as f32;
            let bend = second.windows(3).map(|s| (s[2] - 2.0 * s[1] + s[0]).abs()).fold(0.0, f32::max);
            assert!(bend < w * w * 1.1, "{rate} Hz device: the waveform jumps");
        }
    }

    #[test]
    fn virtual_cable_is_never_preferred_over_a_real_microphone() {
        let cable = "CABLE Output (VB-Audio Virtual Cable)";
        let mic = "Microphone (Realtek(R) Audio)";
        let first = |requested, default| {
            let mut names = [cable, "Headset (DroidCam Virtual Audio)", mic];
            names.sort_by_key(|n| input_rank(n, requested, default));
            names[0]
        };
        assert_eq!(first(None, Some(cable)), mic);
        assert_eq!(first(Some("Unplugged USB mic"), Some(cable)), mic);
        assert_eq!(first(None, Some(mic)), mic);
        // Someone who picks the cable on purpose still gets it.
        assert_eq!(first(Some(cable), Some(mic)), cable);
    }
}
