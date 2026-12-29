//! Native Rust AI noise suppression engines for ClearMIC Pro:
//!   - deepfilter : DeepFilterNet3 full-band 48 kHz streaming ONNX (via `ort` load-dynamic)
//!   - rnnoise    : Pure-Rust RNNoise GRU (via `nnnoiseless`, 10 ms frame)
//!   - spectral   : Pure-Rust overlap-add Wiener spectral suppressor (via `rustfft`)

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use nnnoiseless::DenoiseState;
use ort::ep::DirectML;
use ort::environment::Environment;
use ort::session::{builder::GraphOptimizationLevel, Session};
use ort::value::TensorRef;
use rustfft::{num_complex::Complex, FftPlanner};

use crate::presets::{app_dir, BLOCK_SIZE};

const DF_FRAME: usize = 512;
const DF_DELAY: usize = 1536; // 3 * 512 = 32 ms algorithmic delay

const ERB_INIT_BYTES: &[u8] = include_bytes!("../../resources/erb_norm_state.bin");
const BAND_INIT_BYTES: &[u8] = include_bytes!("../../resources/band_unit_norm_state.bin");

fn bytes_to_f32_vec(bytes: &[u8]) -> Vec<f32> {
    bytes
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect()
}

fn find_resource(name: &str) -> Option<PathBuf> {
    let exe_d = app_dir();
    let candidates = [
        exe_d.join(name),
        exe_d.join("resources").join(name),
        PathBuf::from("resources").join(name),
        PathBuf::from("../resources").join(name),
        PathBuf::from("../../resources").join(name),
    ];
    for p in candidates {
        if p.exists() {
            return Some(p);
        }
    }
    None
}

// =========================================================================
// DXGI Hardware GPU Enumeration — Auto-Select Discrete GPU (e.g. RTX 3050)
// =========================================================================
#[derive(Clone, Debug)]
struct GpuAdapterInfo {
    index: i32,
    name: String,
    vendor_id: u32,
    vram_mb: u64,
}

fn shorten_gpu_name(name: &str) -> String {
    let cleaned = name
        .replace("NVIDIA GeForce ", "")
        .replace(" Laptop GPU", "")
        .replace("AMD Radeon(TM) ", "Radeon ")
        .replace("AMD Radeon ", "Radeon ")
        .replace("Intel(R) ", "Intel ")
        .replace(" Graphics", "");
    cleaned.trim().to_string()
}

#[cfg(target_os = "windows")]
fn enumerate_dxgi_adapters() -> Vec<GpuAdapterInfo> {
    use std::ffi::c_void;

    #[repr(C)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    #[repr(C)]
    struct DxgiAdapterDesc1 {
        description: [u16; 128],
        vendor_id: u32,
        device_id: u32,
        sub_sys_id: u32,
        revision: u32,
        dedicated_video_memory: usize,
        dedicated_system_memory: usize,
        shared_system_memory: usize,
        adapter_luid: i64,
        flags: u32,
    }

    #[link(name = "dxgi")]
    extern "system" {
        fn CreateDXGIFactory1(riid: *const Guid, factory: *mut *mut c_void) -> i32;
    }

    // IID_IDXGIFactory1 = {770aae78-f26f-4dba-a829-253c83d1b387}
    const IID_IDXGIFACTORY1: Guid = Guid {
        data1: 0x770a_ae78,
        data2: 0xf26f,
        data3: 0x4dba,
        data4: [0xa8, 0x29, 0x25, 0x3c, 0x83, 0xd1, 0xb3, 0x87],
    };
    const DXGI_ADAPTER_FLAG_SOFTWARE: u32 = 0x2;

    let mut out = Vec::new();
    unsafe {
        let mut factory: *mut c_void = std::ptr::null_mut();
        if CreateDXGIFactory1(&IID_IDXGIFACTORY1, &mut factory) != 0 || factory.is_null() {
            return out;
        }
        let f_vtbl = *(factory as *const *const *const c_void);
        let enum_adapters1: extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 =
            std::mem::transmute(*f_vtbl.add(12));
        let f_release: extern "system" fn(*mut c_void) -> u32 =
            std::mem::transmute(*f_vtbl.add(2));

        for idx in 0u32..16 {
            let mut adapter: *mut c_void = std::ptr::null_mut();
            if enum_adapters1(factory, idx, &mut adapter) != 0 || adapter.is_null() {
                break;
            }
            let a_vtbl = *(adapter as *const *const *const c_void);
            let get_desc1: extern "system" fn(*mut c_void, *mut DxgiAdapterDesc1) -> i32 =
                std::mem::transmute(*a_vtbl.add(10));
            let a_release: extern "system" fn(*mut c_void) -> u32 =
                std::mem::transmute(*a_vtbl.add(2));

            let mut desc: DxgiAdapterDesc1 = std::mem::zeroed();
            if get_desc1(adapter, &mut desc) == 0 && (desc.flags & DXGI_ADAPTER_FLAG_SOFTWARE) == 0
            {
                let end = desc
                    .description
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(desc.description.len());
                let name = String::from_utf16_lossy(&desc.description[..end]);
                out.push(GpuAdapterInfo {
                    index: idx as i32,
                    name,
                    vendor_id: desc.vendor_id,
                    vram_mb: (desc.dedicated_video_memory as u64) / (1024 * 1024),
                });
            }
            a_release(adapter);
        }
        f_release(factory);
    }
    out
}

#[cfg(not(target_os = "windows"))]
fn enumerate_dxgi_adapters() -> Vec<GpuAdapterInfo> {
    Vec::new()
}

fn pick_best_dml_adapter() -> GpuAdapterInfo {
    let adapters = enumerate_dxgi_adapters();
    adapters
        .into_iter()
        .max_by_key(|a| {
            // Prefer dedicated discrete GPUs (NVIDIA 0x10DE / AMD 0x1002) and largest VRAM
            let discrete_bonus = if a.vendor_id == 0x10DE || a.vendor_id == 0x1002 {
                1u64
            } else {
                0u64
            };
            (a.vram_mb, discrete_bonus)
        })
        .unwrap_or(GpuAdapterInfo {
            index: 0,
            name: "Default GPU".into(),
            vendor_id: 0,
            vram_mb: 0,
        })
}

// =========================================================================
// DeepFilterNet3 ONNX Runtime Dynamic Loader (DirectML GPU + CPU Fallback)
// =========================================================================
static ORT_ENV: Mutex<Option<Result<Arc<Environment>, String>>> = Mutex::new(None);
static DF_CPU_SESS: Mutex<Option<Result<Arc<Mutex<Session>>, String>>> = Mutex::new(None);
static DF_GPU_SESS: Mutex<Option<Result<(Arc<Mutex<Session>>, String), String>>> = Mutex::new(None);

fn get_ort_env() -> Result<Arc<Environment>, String> {
    let mut guard = ORT_ENV.lock().map_err(|_| "env lock poisoned".to_string())?;
    if let Some(ref res) = *guard {
        return res.clone();
    }
    let init = (|| -> Result<Arc<Environment>, String> {
        let dll_path = find_resource("onnxruntime.dll")
            .ok_or_else(|| "onnxruntime.dll not found beside executable".to_string())?;
        let env = ort::init_from(dll_path)
            .map_err(|e| format!("ORT init failed: {e}"))?
            .with_name("clearmic_pro")
            .build()
            .map_err(|e| format!("ORT env build failed: {e}"))?;
        Ok(Arc::new(env))
    })();
    *guard = Some(init.clone());
    init
}

fn build_cpu_session(env: &Arc<Environment>, model_path: &PathBuf) -> Result<Arc<Mutex<Session>>, String> {
    // CRITICAL FOR LOW CPU:
    // 1) Disable ORT busy-wait spinning (otherwise threads burn 100% CPU between 10.7ms frames!)
    // 2) Single intra-op thread is faster & avoids multi-thread wake/sync storms on tiny 512-sample frames.
    let session = Session::builder(env)
        .map_err(|e| format!("ORT builder failed: {e}"))?
        .with_optimization_level(GraphOptimizationLevel::Level3)
        .map_err(|e| format!("ORT opt failed: {e}"))?
        .with_parallel_execution(false)
        .map_err(|e| format!("ORT seq failed: {e}"))?
        .with_intra_threads(1)
        .map_err(|e| format!("ORT intra threads failed: {e}"))?
        .with_inter_threads(1)
        .map_err(|e| format!("ORT inter threads failed: {e}"))?
        .with_config_entry("session.intra_op.allow_spinning", "0")
        .map_err(|e| format!("ORT spin cfg failed: {e}"))?
        .with_config_entry("session.inter_op.allow_spinning", "0")
        .map_err(|e| format!("ORT inter spin cfg failed: {e}"))?
        .commit_from_file(model_path)
        .map_err(|e| format!("ONNX load failed: {e}"))?;
    Ok(Arc::new(Mutex::new(session)))
}

fn get_or_load_df_session(prefer_gpu: bool) -> Result<(Arc<Mutex<Session>>, bool, String), String> {
    let env = get_ort_env()?;
    let model_path = find_resource("denoiser_model.onnx")
        .ok_or_else(|| "denoiser_model.onnx not found beside executable".to_string())?;

    if prefer_gpu {
        let mut g_guard = DF_GPU_SESS.lock().map_err(|_| "gpu lock poisoned".to_string())?;
        if g_guard.is_none() {
            let load_gpu = (|| -> Result<(Arc<Mutex<Session>>, String), String> {
                let gpu = pick_best_dml_adapter();
                let short_name = shorten_gpu_name(&gpu.name);
                let label = format!("GPU DirectML • {short_name} (Dev {})", gpu.index);

                let session = Session::builder(&env)
                    .map_err(|e| format!("ORT GPU builder failed: {e}"))?
                    .with_parallel_execution(false)
                    .map_err(|e| format!("ORT seq failed: {e}"))?
                    .with_memory_pattern(false)
                    .map_err(|e| format!("ORT mempat failed: {e}"))?
                    .with_optimization_level(GraphOptimizationLevel::Level3)
                    .map_err(|e| format!("ORT opt failed: {e}"))?
                    .with_config_entry("session.intra_op.allow_spinning", "0")
                    .map_err(|e| format!("ORT spin cfg failed: {e}"))?
                    .with_execution_providers([DirectML::default().with_device_id(gpu.index).build()])
                    .map_err(|e| format!("DirectML EP failed ({short_name}): {e}"))?
                    .commit_from_file(&model_path)
                    .map_err(|e| format!("ONNX GPU load failed ({short_name}): {e}"))?;

                let arc_sess = Arc::new(Mutex::new(session));
                {
                    let mut probe = DeepFilterStream::new(Arc::clone(&arc_sess));
                    let dummy = [0.0_f32; DF_FRAME];
                    // 2 warm-up frames so DirectML finishes DX12 shader compilation before timing
                    let _ = probe.run_frame(&dummy);
                    let _ = probe.run_frame(&dummy);
                    let t0 = std::time::Instant::now();
                    for _ in 0..6 {
                        let _ = probe.run_frame(&dummy);
                    }
                    let avg_ms = t0.elapsed().as_secs_f32() * 1000.0 / 6.0;
                    if avg_ms > 8.5 {
                        return Err(format!(
                            "{short_name} (Dev {}) {avg_ms:.1} ms/frame > 8.5 ms budget",
                            gpu.index
                        ));
                    }
                }
                Ok((arc_sess, label))
            })();
            *g_guard = Some(load_gpu);
        }
        if let Some(Ok((ref sess, ref label))) = *g_guard {
            return Ok((Arc::clone(sess), true, label.clone()));
        }
        let gpu_err = g_guard
            .as_ref()
            .and_then(|r| r.as_ref().err())
            .cloned()
            .unwrap_or_else(|| "unavailable".into());
        let short_err: String = gpu_err.chars().take(68).collect();

        let mut c_guard = DF_CPU_SESS.lock().map_err(|_| "cpu lock poisoned".to_string())?;
        if c_guard.is_none() {
            *c_guard = Some(build_cpu_session(&env, &model_path));
        }
        if let Some(Ok(ref sess)) = *c_guard {
            return Ok((
                Arc::clone(sess),
                false,
                format!("CPU Eco ({short_err})"),
            ));
        }
        return Err(c_guard
            .as_ref()
            .and_then(|r| r.as_ref().err())
            .cloned()
            .unwrap_or_else(|| "ONNX failed".into()));
    }

    let mut c_guard = DF_CPU_SESS.lock().map_err(|_| "cpu lock poisoned".to_string())?;
    if c_guard.is_none() {
        *c_guard = Some(build_cpu_session(&env, &model_path));
    }
    match *c_guard {
        Some(Ok(ref sess)) => Ok((Arc::clone(sess), false, "CPU Eco (1-Thread, Zero-Spin)".to_string())),
        Some(Err(ref e)) => Err(e.clone()),
        None => Err("Session missing".into()),
    }
}

struct DeepFilterStream {
    session: Arc<Mutex<Session>>,
    // Recurrent & rolling buffer states (flat Vec<f32>)
    erb_norm: Vec<f32>,          // [32]
    band_unit_norm: Vec<f32>,    // [1, 96, 1]
    analysis_mem: Vec<f32>,      // [512]
    synthesis_mem: Vec<f32>,     // [512]
    rolling_erb: Vec<f32>,       // [1, 1, 3, 32]
    rolling_feat_spec: Vec<f32>, // [1, 2, 3, 96]
    rolling_c0: Vec<f32>,        // [1, 64, 5, 96]
    rolling_spec_x: Vec<f32>,    // [5, 513, 2]
    rolling_spec_y: Vec<f32>,    // [7, 513, 2]
    enc_hidden: Vec<f32>,        // [1, 1, 256]
    erb_dec_hidden: Vec<f32>,    // [2, 1, 256]
    df_dec_hidden: Vec<f32>,     // [2, 1, 256]

    in_fifo: VecDeque<f32>,
    out_fifo: VecDeque<f32>,
    dry_delay: VecDeque<f32>,
    dry_scratch: Vec<f32>,
    wet_scratch: Vec<f32>,
}

impl DeepFilterStream {
    fn new(session: Arc<Mutex<Session>>) -> Self {
        let mut s = Self {
            session,
            erb_norm: Vec::new(),
            band_unit_norm: Vec::new(),
            analysis_mem: Vec::new(),
            synthesis_mem: Vec::new(),
            rolling_erb: Vec::new(),
            rolling_feat_spec: Vec::new(),
            rolling_c0: Vec::new(),
            rolling_spec_x: Vec::new(),
            rolling_spec_y: Vec::new(),
            enc_hidden: Vec::new(),
            erb_dec_hidden: Vec::new(),
            df_dec_hidden: Vec::new(),
            in_fifo: VecDeque::with_capacity(4096),
            out_fifo: VecDeque::with_capacity(4096),
            dry_delay: VecDeque::with_capacity(DF_DELAY + 2048),
            dry_scratch: vec![0.0; 1024],
            wet_scratch: vec![0.0; 1024],
        };
        s.reset();
        s
    }

    fn reset(&mut self) {
        self.erb_norm = bytes_to_f32_vec(ERB_INIT_BYTES);
        self.band_unit_norm = bytes_to_f32_vec(BAND_INIT_BYTES);
        self.analysis_mem = vec![0.0; 512];
        self.synthesis_mem = vec![0.0; 512];
        self.rolling_erb = vec![0.0; 1 * 1 * 3 * 32];
        self.rolling_feat_spec = vec![0.0; 1 * 2 * 3 * 96];
        self.rolling_c0 = vec![0.0; 1 * 64 * 5 * 96];
        self.rolling_spec_x = vec![0.0; 5 * 513 * 2];
        self.rolling_spec_y = vec![0.0; 7 * 513 * 2];
        self.enc_hidden = vec![0.0; 1 * 1 * 256];
        self.erb_dec_hidden = vec![0.0; 2 * 1 * 256];
        self.df_dec_hidden = vec![0.0; 2 * 1 * 256];
        self.in_fifo.clear();
        self.out_fifo.clear();
        // Zero redundant prime delay — saves 10.7 ms of extra latency!
        self.dry_delay.clear();
        self.dry_delay.extend(std::iter::repeat(0.0).take(DF_DELAY));
    }

    fn run_frame(&mut self, frame: &[f32; DF_FRAME]) -> Result<[f32; DF_FRAME], String> {
        let mut sess = self.session.lock().map_err(|_| "session lock poisoned".to_string())?;

        let t_in = TensorRef::from_array_view(([512usize], frame.as_slice()))
            .map_err(|e| e.to_string())?;
        let t_erb = TensorRef::from_array_view(([32usize], self.erb_norm.as_slice()))
            .map_err(|e| e.to_string())?;
        let t_band = TensorRef::from_array_view(([1usize, 96, 1], self.band_unit_norm.as_slice()))
            .map_err(|e| e.to_string())?;
        let t_ana = TensorRef::from_array_view(([512usize], self.analysis_mem.as_slice()))
            .map_err(|e| e.to_string())?;
        let t_syn = TensorRef::from_array_view(([512usize], self.synthesis_mem.as_slice()))
            .map_err(|e| e.to_string())?;
        let t_rerb = TensorRef::from_array_view(([1usize, 1, 3, 32], self.rolling_erb.as_slice()))
            .map_err(|e| e.to_string())?;
        let t_rfeat =
            TensorRef::from_array_view(([1usize, 2, 3, 96], self.rolling_feat_spec.as_slice()))
                .map_err(|e| e.to_string())?;
        let t_rc0 = TensorRef::from_array_view(([1usize, 64, 5, 96], self.rolling_c0.as_slice()))
            .map_err(|e| e.to_string())?;
        let t_rsx =
            TensorRef::from_array_view(([5usize, 513, 2], self.rolling_spec_x.as_slice()))
                .map_err(|e| e.to_string())?;
        let t_rsy =
            TensorRef::from_array_view(([7usize, 513, 2], self.rolling_spec_y.as_slice()))
                .map_err(|e| e.to_string())?;
        let t_enc = TensorRef::from_array_view(([1usize, 1, 256], self.enc_hidden.as_slice()))
            .map_err(|e| e.to_string())?;
        let t_edec =
            TensorRef::from_array_view(([2usize, 1, 256], self.erb_dec_hidden.as_slice()))
                .map_err(|e| e.to_string())?;
        let t_ddec =
            TensorRef::from_array_view(([2usize, 1, 256], self.df_dec_hidden.as_slice()))
                .map_err(|e| e.to_string())?;

        let outputs = sess
            .run(ort::inputs![
                "input_frame" => t_in,
                "erb_norm_state" => t_erb,
                "band_unit_norm_state" => t_band,
                "analysis_mem" => t_ana,
                "synthesis_mem" => t_syn,
                "rolling_erb_buf" => t_rerb,
                "rolling_feat_spec_buf" => t_rfeat,
                "rolling_c0_buf" => t_rc0,
                "rolling_spec_buf_x" => t_rsx,
                "rolling_spec_buf_y" => t_rsy,
                "enc_hidden" => t_enc,
                "erb_dec_hidden" => t_edec,
                "df_dec_hidden" => t_ddec,
            ])
            .map_err(|e| e.to_string())?;

        let mut enh = [0.0_f32; DF_FRAME];
        {
            let (_, slice) = outputs["enhanced_audio_frame"]
                .try_extract_tensor::<f32>()
                .map_err(|e| e.to_string())?;
            enh.copy_from_slice(&slice[..DF_FRAME]);
        }

        let copy_state = |dst: &mut Vec<f32>, key: &str| -> Result<(), String> {
            let (_, slice) = outputs[key]
                .try_extract_tensor::<f32>()
                .map_err(|e| e.to_string())?;
            dst.copy_from_slice(slice);
            Ok(())
        };

        copy_state(&mut self.erb_norm, "new_erb_norm_state")?;
        copy_state(&mut self.band_unit_norm, "new_band_unit_norm_state")?;
        copy_state(&mut self.analysis_mem, "new_analysis_mem")?;
        copy_state(&mut self.synthesis_mem, "new_synthesis_mem")?;
        copy_state(&mut self.rolling_erb, "new_rolling_erb_buf")?;
        copy_state(&mut self.rolling_feat_spec, "new_rolling_feat_spec_buf")?;
        copy_state(&mut self.rolling_c0, "new_rolling_c0_buf")?;
        copy_state(&mut self.rolling_spec_x, "new_rolling_spec_buf_x")?;
        copy_state(&mut self.rolling_spec_y, "new_rolling_spec_buf_y")?;
        copy_state(&mut self.enc_hidden, "new_enc_hidden")?;
        copy_state(&mut self.erb_dec_hidden, "new_erb_dec_hidden")?;
        copy_state(&mut self.df_dec_hidden, "new_df_dec_hidden")?;

        Ok(enh)
    }

    fn process(&mut self, samples: &mut [f32], strength: f32, adaptive: bool) -> Option<f32> {
        let n = samples.len();
        if n == 0 {
            return None;
        }

        if self.dry_scratch.len() < n {
            self.dry_scratch.resize(n, 0.0);
            self.wet_scratch.resize(n, 0.0);
        }

        // Zero-alloc phase-accurate delay-aligned dry buffer
        for i in 0..n {
            self.dry_delay.push_back(samples[i]);
            self.dry_scratch[i] = self.dry_delay.pop_front().unwrap_or(0.0);
            self.in_fifo.push_back(samples[i]);
        }

        let mut frame = [0.0_f32; DF_FRAME];
        while self.in_fifo.len() >= DF_FRAME {
            for s in frame.iter_mut() {
                *s = self.in_fifo.pop_front().unwrap_or(0.0);
            }
            if let Ok(enh) = self.run_frame(&frame) {
                self.out_fifo.extend(enh.iter().copied());
            } else {
                self.out_fifo.extend(frame.iter().copied());
            }
        }

        let mut in_e = 1e-10_f32;
        let mut out_e = 1e-10_f32;
        for i in 0..n {
            let wet = self.out_fifo.pop_front().unwrap_or(0.0);
            self.wet_scratch[i] = wet;
            let d = self.dry_scratch[i];
            in_e += d * d;
            out_e += wet * wet;
        }
        let sp = if in_e > 1e-5 {
            ((out_e / in_e) * 1.15).clamp(0.0, 1.0)
        } else {
            0.0
        };

        // Adaptive anti-watery attenuation: full suppression in silence, gently natural during speech
        let base_mix = strength.clamp(0.0, 1.0);
        let mix = if adaptive && sp > 0.45 && in_e > 8e-5 {
            (base_mix * (1.0 - 0.14 * ((sp - 0.45) / 0.55))).clamp(0.45, 1.0)
        } else {
            base_mix
        };

        for i in 0..n {
            let wet = self.wet_scratch[i];
            let d = self.dry_scratch[i];
            let blended = if mix >= 0.995 {
                wet
            } else if mix <= 0.005 {
                d
            } else {
                wet * mix + d * (1.0 - mix)
            };
            samples[i] = if blended.is_finite() { blended } else { 0.0 };
        }
        Some(sp)
    }
}

// =========================================================================
// Pure-Rust RNNoise (nnnoiseless) — 480 samples / 10 ms frame
// =========================================================================
const RN_FRAME: usize = DenoiseState::FRAME_SIZE;

struct RnnoiseStream {
    state: Box<DenoiseState<'static>>,
    dry_delay: VecDeque<f32>,
    inp: Vec<f32>,
    out: Vec<f32>,
    last_prob: f32,
}

impl RnnoiseStream {
    fn new() -> Self {
        let mut s = Self {
            state: DenoiseState::new(),
            dry_delay: VecDeque::with_capacity(RN_FRAME * 2),
            inp: vec![0.0; RN_FRAME],
            out: vec![0.0; RN_FRAME],
            last_prob: 0.0,
        };
        s.reset();
        s
    }

    fn reset(&mut self) {
        self.state = DenoiseState::new();
        // RNNoise returns every frame one frame late (overlap-add). The dry signal has to wait
        // just as long, otherwise blending the two is an echo (comb filter), not a mix.
        self.dry_delay.clear();
        self.dry_delay.extend(std::iter::repeat(0.0).take(RN_FRAME));
        self.last_prob = 0.0;
    }

    /// `samples` must hold whole 480-sample frames (see `NoiseSuppressor::block_size`).
    fn process(&mut self, samples: &mut [f32], strength: f32, adaptive: bool) -> Option<f32> {
        debug_assert_eq!(samples.len() % RN_FRAME, 0, "RNNoise needs whole frames");
        let base_mix = strength.clamp(0.0, 1.0);

        for frame in samples.chunks_exact_mut(RN_FRAME) {
            for (dst, &x) in self.inp.iter_mut().zip(frame.iter()) {
                // nnnoiseless expects 16-bit PCM scale [-32768..32767]
                *dst = x.clamp(-1.0, 1.0) * 32767.0;
            }
            self.last_prob = self.state.process_frame(&mut self.out, &self.inp);

            let mix = if adaptive && self.last_prob > 0.55 {
                (base_mix * (1.0 - 0.14 * ((self.last_prob - 0.55) / 0.45))).clamp(0.45, 1.0)
            } else {
                base_mix
            };
            for (x, &y) in frame.iter_mut().zip(self.out.iter()) {
                self.dry_delay.push_back(*x);
                let dry = self.dry_delay.pop_front().unwrap_or(0.0);
                let wet = (y / 32767.0).clamp(-1.0, 1.0);
                let blended = wet * mix + dry * (1.0 - mix);
                *x = if blended.is_finite() { blended } else { 0.0 };
            }
        }
        Some(self.last_prob)
    }
}

// =========================================================================
// Pure-Rust Adaptive Spectral Wiener Denoiser (rustfft)
// =========================================================================
const SP_FFT: usize = 1024;
const SP_HOP: usize = 512;

struct SpectralStream {
    fft_fwd: Arc<dyn rustfft::Fft<f32>>,
    fft_inv: Arc<dyn rustfft::Fft<f32>>,
    win: Vec<f32>,
    in_fifo: VecDeque<f32>,
    out_fifo: VecDeque<f32>,
    ola: Vec<f32>,
    noise_psd: Vec<f32>,
    prev_gain: Vec<f32>,
    frames_seen: u32,
}

impl SpectralStream {
    fn new() -> Self {
        let mut planner = FftPlanner::<f32>::new();
        let win: Vec<f32> = (0..SP_FFT)
            .map(|i| {
                let h = 0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / (SP_FFT - 1) as f32).cos());
                h.sqrt()
            })
            .collect();
        let mut s = Self {
            fft_fwd: planner.plan_fft_forward(SP_FFT),
            fft_inv: planner.plan_fft_inverse(SP_FFT),
            win,
            in_fifo: VecDeque::with_capacity(SP_FFT * 2),
            out_fifo: VecDeque::with_capacity(SP_FFT * 2),
            ola: vec![0.0; SP_FFT],
            noise_psd: vec![1e-6; SP_FFT / 2 + 1],
            prev_gain: vec![1.0; SP_FFT / 2 + 1],
            frames_seen: 0,
        };
        s.reset();
        s
    }

    fn reset(&mut self) {
        self.in_fifo.clear();
        self.in_fifo.extend(std::iter::repeat(0.0).take(SP_FFT - SP_HOP));
        self.out_fifo.clear();
        self.ola.fill(0.0);
        self.noise_psd.fill(1e-6);
        self.prev_gain.fill(1.0);
        self.frames_seen = 0;
    }

    fn process(&mut self, samples: &mut [f32], strength: f32) -> Option<f32> {
        let n = samples.len();
        if n == 0 {
            return None;
        }
        for &x in samples.iter() {
            self.in_fifo.push_back(x);
        }

        let str_c = strength.clamp(0.0, 1.0);
        let alpha_ov = 1.0 + 1.8 * str_c;
        let floor = 0.04 + (1.0 - str_c) * 0.25;
        let bins = SP_FFT / 2 + 1;
        let mut spec = vec![Complex::new(0.0_f32, 0.0); SP_FFT];
        let norm = 1.0 / SP_FFT as f32;

        while self.in_fifo.len() >= SP_FFT {
            for i in 0..SP_FFT {
                spec[i] = Complex::new(self.in_fifo[i] * self.win[i], 0.0);
            }
            for _ in 0..SP_HOP {
                self.in_fifo.pop_front();
            }

            self.fft_fwd.process(&mut spec);

            for k in 0..bins {
                let psd = spec[k].re * spec[k].re + spec[k].im * spec[k].im;
                if self.frames_seen < 12 {
                    let fs = self.frames_seen as f32;
                    self.noise_psd[k] = (self.noise_psd[k] * fs + psd) / (fs + 1.0);
                } else {
                    let ratio = psd / (self.noise_psd[k] + 1e-10);
                    let upd = if ratio < 2.2 { 0.08 } else { 0.002 };
                    self.noise_psd[k] = (1.0 - upd) * self.noise_psd[k] + upd * psd;
                }
                let raw_g = (1.0 - alpha_ov * (self.noise_psd[k] / (psd + 1e-10))).max(floor);
                let g = 0.55 * self.prev_gain[k] + 0.45 * raw_g.sqrt().clamp(floor, 1.0);
                self.prev_gain[k] = g;
                spec[k] *= g;
                if k > 0 && k < bins - 1 {
                    spec[SP_FFT - k] = spec[k].conj();
                }
            }
            self.frames_seen = self.frames_seen.saturating_add(1);

            self.fft_inv.process(&mut spec);

            for i in 0..SP_FFT {
                self.ola[i] += spec[i].re * norm * self.win[i];
            }
            self.out_fifo.extend(self.ola[..SP_HOP].iter().copied());
            self.ola.copy_within(SP_HOP..SP_FFT, 0);
            self.ola[SP_FFT - SP_HOP..].fill(0.0);
        }

        for x in samples.iter_mut() {
            let y = self.out_fifo.pop_front().unwrap_or(0.0);
            *x = if y.is_finite() { y } else { 0.0 };
        }
        None
    }
}

// =========================================================================
// Unified Engine Wrapper
// =========================================================================
enum EngineImpl {
    DeepFilter(DeepFilterStream),
    Rnnoise(RnnoiseStream),
    Spectral(SpectralStream),
}

pub struct NoiseSuppressor {
    inner: EngineImpl,
    pub engine_name: String,
    pub gpu_active: bool,
    pub status_text: String,
    pub latency_ms: f32,
}

impl NoiseSuppressor {
    #[allow(dead_code)]
    pub fn new(preferred: &str) -> Self {
        Self::new_with_gpu(preferred, true)
    }

    pub fn new_with_gpu(preferred: &str, prefer_gpu: bool) -> Self {
        let mut ns = Self {
            inner: EngineImpl::Spectral(SpectralStream::new()),
            engine_name: "spectral".into(),
            gpu_active: false,
            status_text: "Spectral DSP Ready".into(),
            latency_ms: 10.7,
        };
        ns.set_engine_with_gpu(preferred, prefer_gpu);
        ns
    }

    pub fn set_engine_with_gpu(&mut self, requested: &str, prefer_gpu: bool) -> String {
        let req = requested.trim().to_lowercase();
        let mut note = String::new();

        if req == "deepfilter" {
            match get_or_load_df_session(prefer_gpu) {
                Ok((sess, is_gpu, label)) => {
                    self.inner = EngineImpl::DeepFilter(DeepFilterStream::new(sess));
                    self.engine_name = "deepfilter".into();
                    self.gpu_active = is_gpu;
                    self.latency_ms = 32.0;
                    self.status_text = format!("DeepFilterNet3 • {label} (32 ms)");
                    return self.status_text.clone();
                }
                Err(err) => {
                    note = format!(" (DF3 fallback: {})", err.chars().take(48).collect::<String>());
                }
            }
        }

        self.gpu_active = false;
        if req == "rnnoise" || req == "deepfilter" {
            self.inner = EngineImpl::Rnnoise(RnnoiseStream::new());
            self.engine_name = "rnnoise".into();
            self.latency_ms = 10.0;
            self.status_text = format!("RNNoise Native Rust Ready (10 ms){note}");
            return self.status_text.clone();
        }

        self.inner = EngineImpl::Spectral(SpectralStream::new());
        self.engine_name = "spectral".into();
        self.latency_ms = 10.7;
        self.status_text = format!("Spectral DSP Ready (Native Rust){note}");
        self.status_text.clone()
    }

    /// Samples to pass to `process` at a time. Matching the engine's own frame means nothing has
    /// to be queued between calls, which would add delay on top of `delay_samples`.
    pub fn block_size(&self) -> usize {
        match &self.inner {
            EngineImpl::Rnnoise(_) => RN_FRAME,
            EngineImpl::DeepFilter(_) | EngineImpl::Spectral(_) => BLOCK_SIZE,
        }
    }

    /// How far the output lags the input, in samples.
    pub fn delay_samples(&self) -> usize {
        match &self.inner {
            EngineImpl::DeepFilter(_) => DF_DELAY,
            EngineImpl::Rnnoise(_) => RN_FRAME,
            EngineImpl::Spectral(_) => SP_FFT - SP_HOP,
        }
    }

    #[allow(dead_code)]
    pub fn reset(&mut self) {
        match &mut self.inner {
            EngineImpl::DeepFilter(s) => s.reset(),
            EngineImpl::Rnnoise(s) => s.reset(),
            EngineImpl::Spectral(s) => s.reset(),
        }
    }

    pub fn process(&mut self, samples: &mut [f32], strength_pct: f32, adaptive: bool) -> Option<f32> {
        let strength = strength_pct.clamp(0.0, 100.0) / 100.0;
        match &mut self.inner {
            EngineImpl::DeepFilter(s) => s.process(samples, strength, adaptive),
            EngineImpl::Rnnoise(s) => s.process(samples, strength, adaptive),
            EngineImpl::Spectral(s) => s.process(samples, strength),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two seconds of something voice-like: a wobbling 140 Hz pitch with harmonics, in syllables.
    fn voice() -> Vec<f32> {
        let mut phase = 0.0_f32;
        (0..96_000)
            .map(|i| {
                let t = i as f32 / 48_000.0;
                phase += std::f32::consts::TAU * (140.0 + 18.0 * (5.0 * t).sin()) / 48_000.0;
                let tone: f32 = (1..=18).map(|h| (phase * h as f32).sin() / h as f32).sum();
                0.12 * tone * (0.55 + 0.45 * (std::f32::consts::TAU * 3.5 * t).sin())
            })
            .collect()
    }

    fn run(engine: &str, input: &[f32], strength: f32) -> (Vec<f32>, usize) {
        let mut ns = NoiseSuppressor::new_with_gpu(engine, false);
        let mut out = input.to_vec();
        for blk in out.chunks_exact_mut(ns.block_size()) {
            ns.process(blk, strength, false);
        }
        (out, ns.delay_samples())
    }

    /// Lag (in samples) at which `out` matches `input` best.
    fn best_lag(input: &[f32], out: &[f32]) -> usize {
        let score = |lag: usize| -> f32 {
            (30_000..40_000).map(|i| out[i] * input[i - lag]).sum()
        };
        (0..1500).max_by(|&a, &b| score(a).total_cmp(&score(b))).unwrap()
    }

    #[test]
    fn denoised_audio_lags_by_the_reported_delay() {
        let x = voice();
        for engine in ["rnnoise", "spectral"] {
            let (wet, delay) = run(engine, &x, 100.0);
            // The engines also filter the sound, which can move the best match by a sample or so.
            let lag = best_lag(&x, &wet);
            assert!(lag.abs_diff(delay) <= 2, "{engine}: lags {lag}, reports {delay}");
        }
    }

    #[test]
    fn rnnoise_dry_signal_is_delayed_like_the_denoised_one() {
        let x = voice();
        let (dry, delay) = run("rnnoise", &x, 0.0);
        let whole = dry.len() / RN_FRAME * RN_FRAME;
        assert_eq!(dry[delay..whole], x[..whole - delay]);
    }

    #[test]
    fn dxgi_prefers_discrete_gpu_over_integrated() {
        let best = pick_best_dml_adapter();
        let all = enumerate_dxgi_adapters();
        if all.len() >= 2 {
            let max_vram = all.iter().map(|a| a.vram_mb).max().unwrap_or(0);
            assert_eq!(best.vram_mb, max_vram, "expected highest-VRAM GPU, got {best:?} from {all:?}");
        }
    }

    #[test]
    fn rnnoise_starts_without_gaps() {
        let mut seed = 1u32;
        let hiss: Vec<f32> = (0..9_600)
            .map(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (seed >> 8) as f32 / 8_388_608.0 * 0.2 - 0.2
            })
            .collect();
        let (out, delay) = run("rnnoise", &hiss, 100.0);
        let silent = out[delay..].chunks_exact(16).filter(|c| c.iter().all(|&v| v == 0.0)).count();
        assert_eq!(silent, 0);
    }
}
