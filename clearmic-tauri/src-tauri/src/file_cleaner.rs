//! Offline audio processing & universal file cleaner (WAV, MP3, M4A, AAC, FLAC, OGG) in pure Rust.

use std::collections::VecDeque;
use std::fs::File;
use std::path::Path;

use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use serde::Serialize;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::errors::Error as SymphError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

use crate::denoiser::NoiseSuppressor;
use crate::dsp::{StudioDsp, LOOKAHEAD_SAMPLES};
use crate::presets::{AppSettings, BLOCK_SIZE, SAMPLE_RATE};

/// Catmull-Rom cubic between `p[1]` and `p[2]`, at `t` = 0..1 of the way.
#[inline]
fn catmull_rom(p: [f32; 4], t: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p[1])
        + (-p[0] + p[2]) * t
        + (2.0 * p[0] - 5.0 * p[1] + 4.0 * p[2] - p[3]) * t2
        + (-p[0] + 3.0 * p[1] - 3.0 * p[2] + p[3]) * t3)
}

/// Streaming twin of `resample_linear` for live audio. It remembers where it stopped, so chunks
/// join seamlessly; resampling each chunk on its own leaves a small click at every chunk edge.
pub struct StreamResampler {
    from_sr: u32,
    step: f64, // input samples per output sample
    t: f64,    // where the next output sample falls between hist[1] and hist[2]
    hist: [f32; 4],
}

impl StreamResampler {
    pub fn new(from_sr: u32, to_sr: u32) -> Self {
        Self {
            from_sr,
            step: from_sr as f64 / to_sr as f64,
            t: 0.0,
            hist: [0.0; 4],
        }
    }

    pub fn from_sr(&self) -> u32 {
        self.from_sr
    }

    /// Convert `input` and append the result to `out`.
    pub fn process(&mut self, input: &[f32], out: &mut VecDeque<f32>) {
        if self.step == 1.0 {
            out.extend(input.iter().copied());
            return;
        }
        for &x in input {
            self.hist = [self.hist[1], self.hist[2], self.hist[3], x];
            while self.t < 1.0 {
                out.push_back(catmull_rom(self.hist, self.t as f32));
                self.t += self.step;
            }
            self.t -= 1.0;
        }
    }
}

/// High-quality 4-point Catmull-Rom Cubic Hermite resampler (eliminates linear aliasing).
pub fn resample_linear(input: &[f32], from_sr: u32, to_sr: u32) -> Vec<f32> {
    if from_sr == to_sr || input.is_empty() {
        return input.to_vec();
    }
    let len = input.len();
    let ratio = from_sr as f64 / to_sr as f64;
    let out_len = ((len as f64) / ratio).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(out_len);
    let last = len - 1;

    for i in 0..out_len {
        let pos = i as f64 * ratio;
        let idx = pos.floor() as isize;
        let t = (pos - idx as f64) as f32;

        let p0 = input[idx.saturating_sub(1).clamp(0, last as isize) as usize];
        let p1 = input[idx.clamp(0, last as isize) as usize];
        let p2 = input[(idx + 1).clamp(0, last as isize) as usize];
        let p3 = input[(idx + 2).clamp(0, last as isize) as usize];

        out.push(catmull_rom([p0, p1, p2, p3], t).clamp(-1.5, 1.5));
    }
    out
}

pub fn estimate_noise_floor_db(audio: &[f32], frame_len: usize) -> f32 {
    if audio.len() < frame_len {
        let sum: f64 = audio.iter().map(|&v| (v as f64) * (v as f64)).sum();
        let rms = (sum / audio.len().max(1) as f64 + 1e-12).sqrt() as f32;
        return (20.0 * (rms + 1e-9).log10()).max(-90.0);
    }
    let mut rms_list: Vec<f32> = audio
        .chunks_exact(frame_len)
        .map(|chunk| {
            let s: f64 = chunk.iter().map(|&v| (v as f64) * (v as f64)).sum();
            (s / frame_len as f64 + 1e-12).sqrt() as f32
        })
        .collect();
    rms_list.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let p15_idx = ((rms_list.len() - 1) as f32 * 0.15).round() as usize;
    let p15 = rms_list[p15_idx];
    (20.0 * (p15 + 1e-9).log10()).max(-90.0)
}

pub fn process_buffer_offline<F>(
    raw_mono: &[f32],
    sr: u32,
    settings: &AppSettings,
    mut on_progress: F,
) -> (Vec<f32>, f32, f32, f32)
where
    F: FnMut(f32),
{
    if raw_mono.is_empty() {
        return (Vec::new(), -90.0, -90.0, 0.0);
    }
    let work = resample_linear(raw_mono, sr, SAMPLE_RATE);
    let raw_floor = estimate_noise_floor_db(&work, BLOCK_SIZE);

    let mut suppressor = NoiseSuppressor::new_with_gpu(&settings.engine, settings.gpu_enabled);
    let mut dsp = StudioDsp::new(SAMPLE_RATE);

    let pad_tail = (SAMPLE_RATE / 8) as usize;
    let mut padded = work.clone();
    padded.resize(work.len() + pad_tail, 0.0);

    let total = padded.len();
    let block = suppressor.block_size();
    let mut processed = Vec::with_capacity(total + block);

    for (bi, chunk) in padded.chunks(block).enumerate() {
        let mut blk = vec![0.0_f32; block];
        blk[..chunk.len()].copy_from_slice(chunk);
        dsp.process_pre(&mut blk, settings);
        let sp = suppressor.process(&mut blk, settings.denoise_strength, settings.adaptive_denoise);
        dsp.process_post(&mut blk, settings, sp);
        processed.extend_from_slice(&blk);
        if bi % 8 == 0 {
            on_progress(((bi * block) as f32 / total.max(1) as f32).min(0.98));
        }
    }

    // Cut the processing delay off the front so the result lines up with the original
    // (`pad_tail` is longer than any engine's delay, so the end is never lost).
    let mut delay = suppressor.delay_samples();
    if settings.limiter_enabled {
        delay += LOOKAHEAD_SAMPLES;
    }
    let clean_48k = &processed[delay..delay + work.len()];

    let clean_floor = estimate_noise_floor_db(clean_48k, BLOCK_SIZE);
    let improvement = (raw_floor - clean_floor).max(0.0);

    let mut out = resample_linear(clean_48k, SAMPLE_RATE, sr);
    out.resize(raw_mono.len(), 0.0);
    for v in out.iter_mut() {
        *v = v.clamp(-1.0, 1.0);
    }
    on_progress(1.0);
    (out, raw_floor, clean_floor, improvement)
}

/// Measure energy at a target frequency using Goertzel's algorithm (for 50Hz vs 60Hz hum detection).
pub fn goertzel_power(samples: &[f32], sr: u32, target_hz: f32) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let w = 2.0 * std::f64::consts::PI * target_hz as f64 / sr as f64;
    let coeff = 2.0 * w.cos();
    let mut s_prev = 0.0_f64;
    let mut s_prev2 = 0.0_f64;
    for &x in samples {
        let s = x as f64 + coeff * s_prev - s_prev2;
        s_prev2 = s_prev;
        s_prev = s;
    }
    let power = s_prev2 * s_prev2 + s_prev * s_prev - coeff * s_prev * s_prev2;
    (power / (samples.len() as f64 * samples.len() as f64)).max(0.0)
}

/// Auto-detect dominant electric mains hum ("50", "60", or "off") from a silent room sample.
pub fn detect_hum_mode(samples: &[f32], sr: u32) -> &'static str {
    let p50 = goertzel_power(samples, sr, 50.0) + goertzel_power(samples, sr, 100.0) * 0.5;
    let p60 = goertzel_power(samples, sr, 60.0) + goertzel_power(samples, sr, 120.0) * 0.5;
    let total_sq: f64 = samples.iter().map(|&v| (v as f64) * (v as f64)).sum();
    let avg_sq = total_sq / samples.len().max(1) as f64;
    if p50 > p60 * 1.4 && p50 > avg_sq * 0.04 {
        "50"
    } else if p60 > p50 * 1.4 && p60 > avg_sq * 0.04 {
        "60"
    } else if avg_sq > 1e-6 {
        "50"
    } else {
        "off"
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CleanFileResult {
    pub ok: bool,
    pub output_path: String,
    pub output_name: String,
    pub raw_floor_db: f32,
    pub clean_floor_db: f32,
    pub improvement_db: f32,
}

pub fn write_wav_f32(path: &Path, samples: &[f32], sample_rate: u32) -> Result<(), String> {
    let spec = WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 24,
        sample_format: SampleFormat::Int,
    };
    let mut writer = WavWriter::create(path, spec).map_err(|e| e.to_string())?;
    let scale = 8_388_607.0_f32;
    for &s in samples {
        let val = (s.clamp(-1.0, 1.0) * scale).round() as i32;
        writer.write_sample(val).map_err(|e| e.to_string())?;
    }
    writer.finalize().map_err(|e| e.to_string())
}

fn decode_with_symphonia(input_path: &Path) -> Result<(Vec<f32>, u32), String> {
    let file = File::open(input_path).map_err(|e| format!("Cannot open file: {e}"))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = input_path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| format!("Unsupported audio format: {e}"))?;

    let mut format = probed.format;
    let track = format
        .default_track()
        .ok_or_else(|| "No audio track found in file".to_string())?;
    let track_id = track.id;
    let sr = track.codec_params.sample_rate.unwrap_or(SAMPLE_RATE);

    let mut decoder = symphonia::default::get_codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| format!("Cannot initialize decoder: {e}"))?;

    let mut mono = Vec::new();
    let mut sample_buf: Option<SampleBuffer<f32>> = None;

    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymphError::IoError(err)) if err.kind() == std::io::ErrorKind::UnexpectedEof => {
                break
            }
            Err(SymphError::ResetRequired) => break,
            Err(_) => break,
        };
        if packet.track_id() != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(d) => d,
            Err(_) => continue,
        };
        let spec = *decoded.spec();
        let ch = spec.channels.count().max(1);
        if sample_buf.is_none() {
            sample_buf = Some(SampleBuffer::<f32>::new(decoded.capacity() as u64, spec));
        }
        if let Some(buf) = sample_buf.as_mut() {
            buf.copy_interleaved_ref(decoded);
            for frame in buf.samples().chunks(ch) {
                let sum: f32 = frame.iter().copied().sum();
                mono.push(sum / frame.len() as f32);
            }
        }
    }

    if mono.is_empty() {
        return Err("Decoded audio is empty".into());
    }
    Ok((mono, sr))
}

fn decode_wav_hound(input_path: &Path) -> Result<(Vec<f32>, u32), String> {
    let mut reader = WavReader::open(input_path).map_err(|e| format!("Cannot open WAV: {e}"))?;
    let spec = reader.spec();
    let ch = spec.channels.max(1) as usize;
    let sr = spec.sample_rate;

    let interleaved: Vec<f32> = match (spec.sample_format, spec.bits_per_sample) {
        (SampleFormat::Float, 32) => reader.samples::<f32>().map(|r| r.unwrap_or(0.0)).collect(),
        (SampleFormat::Int, 16) => reader
            .samples::<i16>()
            .map(|r| r.unwrap_or(0) as f32 / 32768.0)
            .collect(),
        (SampleFormat::Int, 24) => reader
            .samples::<i32>()
            .map(|r| r.unwrap_or(0) as f32 / 8_388_608.0)
            .collect(),
        (SampleFormat::Int, 32) => reader
            .samples::<i32>()
            .map(|r| r.unwrap_or(0) as f32 / 2_147_483_648.0)
            .collect(),
        _ => return Err("Unsupported WAV bit depth".into()),
    };

    let mut mono = Vec::with_capacity(interleaved.len() / ch + 1);
    for frame in interleaved.chunks(ch) {
        let sum: f32 = frame.iter().copied().sum();
        mono.push(sum / frame.len() as f32);
    }
    Ok((mono, sr))
}

pub fn clean_audio_file<F>(
    input_path: &Path,
    output_path: &Path,
    settings: &AppSettings,
    on_progress: F,
) -> Result<CleanFileResult, String>
where
    F: FnMut(f32),
{
    let is_wav = input_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.eq_ignore_ascii_case("wav"))
        .unwrap_or(false);

    let (mono, sr) = if is_wav {
        decode_wav_hound(input_path).or_else(|_| decode_with_symphonia(input_path))?
    } else {
        decode_with_symphonia(input_path)?
    };

    let (clean, raw_db, clean_db, imp_db) =
        process_buffer_offline(&mono, sr, settings, on_progress);

    if let Some(parent) = output_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    write_wav_f32(output_path, &clean, sr)?;

    Ok(CleanFileResult {
        ok: true,
        output_path: output_path.to_string_lossy().to_string(),
        output_name: output_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
        raw_floor_db: (raw_db * 10.0).round() / 10.0,
        clean_floor_db: (clean_db * 10.0).round() / 10.0,
        improvement_db: (imp_db * 10.0).round() / 10.0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_resampler_ignores_how_the_audio_is_chunked() {
        let x: Vec<f32> = (0..44_100).map(|i| (i as f32 * 0.17).sin() * 0.5).collect();
        let convert = |chunk: usize| {
            let mut rs = StreamResampler::new(44_100, 48_000);
            let mut out = VecDeque::new();
            x.chunks(chunk).for_each(|c| rs.process(c, &mut out));
            out
        };
        let whole = convert(x.len());
        assert!(whole.len().abs_diff(48_000) <= 1, "one second became {} samples", whole.len());
        for chunk in [441, 448, 512, 7] {
            assert_eq!(convert(chunk), whole, "{chunk}-sample chunks");
        }
    }

    #[test]
    fn cleaned_audio_lines_up_with_the_original() {
        let x: Vec<f32> = (0..48_000)
            .map(|i| {
                let t = i as f32 / 48_000.0;
                0.2 * (std::f32::consts::TAU * (200.0 * t + 350.0 * t * t)).sin()
            })
            .collect();
        for (engine, limiter_enabled) in [("rnnoise", true), ("spectral", true), ("spectral", false)] {
            let settings = AppSettings { engine: engine.into(), limiter_enabled, ..Default::default() };
            let (clean, ..) = process_buffer_offline(&x, SAMPLE_RATE, &settings, |_| {});
            assert_eq!(clean.len(), x.len());

            let score = |lag: isize| -> f32 {
                (20_000..26_000).map(|i| clean[(i as isize + lag) as usize] * x[i]).sum()
            };
            let lag = (-1500..1500).max_by(|&a, &b| score(a).total_cmp(&score(b))).unwrap();
            // The EQ shifts phase a little; a missed delay would be off by 96 samples or more.
            assert!(lag.abs() <= 12, "{engine}, limiter {limiter_enabled}: off by {lag} samples");
        }
    }
}
