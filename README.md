<div align="center">

<img src="clearmic-tauri/src-tauri/icons/icon.png" alt="ClearMIC Pro Logo" width="110" />

# ClearMIC Pro

**Real-Time AI Noise Removal & Studio Voice Enhancer for Windows**  
*Built natively with **Rust + Tauri v2** • 48 kHz Full-Band • DirectML GPU Accelerated • English (LTR) & Arabic (RTL) UI*

[![Latest Release](https://img.shields.io/github/v/release/D-Moki/ClearMIC-Pro?color=10B981&style=flat-square&label=Release)](https://github.com/D-Moki/ClearMIC-Pro/releases/latest)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11-0078D4?style=flat-square&logo=windows)](https://github.com/D-Moki/ClearMIC-Pro/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Rust-1.101+-DEA584?style=flat-square&logo=rust)](https://www.rust-lang.org)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8DB?style=flat-square&logo=tauri)](https://tauri.app)
[![GPU DirectML](https://img.shields.io/badge/GPU-DirectML%20DX12-76B900?style=flat-square)](https://learn.microsoft.com/en-us/windows/ai/directml/)
[![License: MIT](https://img.shields.io/badge/License-MIT-10B981?style=flat-square)](LICENSE)

[**⬇️ Download Latest Installer (`ClearMIC_Pro_Setup.exe`)**](https://github.com/D-Moki/ClearMIC-Pro/releases/latest) • [**📋 Changelog**](CHANGELOG.md) • [**🐛 Issues**](https://github.com/D-Moki/ClearMIC-Pro/issues)

</div>

---

## ✨ Features

### 🤖 Pluggable AI Noise Suppression Engines
| Engine | Tech | Algo Latency | Best For |
|---|---|---|---|
| **DeepFilterNet3** | Full-band 48 kHz ONNX (`ort` + **DirectML GPU / CPU**) | `32 ms` | Studio voice, podcasts, zero-artifact denoising |
| **RNNoise** | Pure-Rust GRU (`nnnoiseless`) | `10 ms` | Competitive gaming & ultra-low-latency calls |
| **Spectral DSP** | Pure-Rust overlap-add Wiener (`rustfft`) | `10.7 ms` | Ultra-light fallback on any machine |

- **Low-Latency CPU Default + Optional DirectML GPU** — DeepFilterNet3 runs smoothly at `3.8×–5×` faster than real-time on CPU with zero stuttering. Enabling DirectML GPU runs an automatic streaming benchmark and falls back cleanly to CPU if DX12 per-frame sync exceeds real-time budget.
- **Adaptive AI Attenuation** keeps full aggressive noise suppression during silence while remaining ultra-natural during fast speech (no underwater artifacts).

### 🎛️ Zero-Allocation Broadcast Studio DSP Chain
- **Input Gain & Channel Selector** (`Mix L+R` / `Left Ch 1` / `Right Ch 2` for mono XLR audio interfaces)
- **Real-Time De-Click / Mouth-Noise Suppressor**
- **Low-Cut High-Pass Filter** (`40–180 Hz`)
- **Electric Hum Killer** (`50 Hz` / `60 Hz` triple-harmonic notch filter — kills power-line buzz!)
- **4-Band Parametric Studio EQ** (`Warmth`, `De-Mud`, `Clarity`, `Air`) with live frequency-response curve
- **Analog Tube Warmth** (subtle harmonic exciter for rich broadcast body)
- **Dual-Band Dynamic De-Harsh / De-Esser** (`2.85 kHz` harshness + `5.8 kHz` sibilance)
- **Smart Room De-Reverb** (envelope-tail hollow echo reducer)
- **Smart Noise Gate / Downward Expander** (hysteresis + VAD-assisted hold)
- **Speech-Only Auto-Gain Broadcast Leveler** (targets `-18.5 dBFS` active speech RMS)
- **Opto Vocal Compressor** + **True 2 ms Lookahead Limiter** (`-1.0 dBFS` ceiling)
- **4-Point Catmull-Rom Cubic Hermite Resampler** for clean `44.1 kHz ↔ 48 kHz` conversion

### 🚀 Studio UX & Power-User Tools
- **2-Second Auto-Calibrate Room** — measures your room noise floor and detects `50Hz / 60Hz` hum via Goertzel algorithm, auto-tuning Gate, Denoise, and De-Reverb.
- **A/B Test Lab** — record a live clip, view dual Raw vs Clean waveforms, click anywhere to seek, flip seamlessly between Original & Processed, measure SNR improvement (`dB`), and save as 24-bit WAV.
- **Universal Audio File Cleaner** — clean `WAV`, `MP3`, `M4A`, `AAC`, `FLAC`, and `OGG` recordings (powered by `symphonia`).
- **6 Studio Presets + Custom Presets** — save, delete, **Export & Import (`.json`)**.
- **System Tray + Hide-on-Close** — stays live during games & calls.
- **Customizable Global Hotkeys** — native Win32 `RegisterHotKey` (`Ctrl+Shift+M` Mute, `Ctrl+Shift+N` ON/RAW by default — rebind live from the UI with zero restart!).
- **Full Bilingual UI** — instant **English (LTR) / Arabic (RTL)** switcher including dynamic System Tray menu localization.
- **One-Click Virtual Mic Installer** — downloads the official VB-Cable driver pack, extracts it, and launches the elevated Windows installer directly from the Setup tab.
- **60fps Dual Waveform & 64-bin Log FFT Spectrum Analyzer**.

---

## 🏗️ Architecture

```mermaid
flowchart LR
    MIC["Mic Input (WASAPI / cpal)"] --> CH["Channel Select (Mix/L/R) & Cubic Resampler (48kHz)"]
    CH --> PRE["Pre-DSP: De-Click • Gain • HPF • 50/60Hz Notch ×3"]
    PRE --> AI["AI Denoiser: DeepFilterNet3 (GPU DX12/CPU) / RNNoise / Spectral"]
    AI --> POST["Post-DSP: 4-Band EQ • Tube Warmth • De-Harsh • De-Reverb"]
    POST --> DYN["Smart Gate • Speech AGC • Opto Comp • 4ms Lookahead Limiter"]
    DYN --> OUT["Virtual Mic (VB-Cable Input)"]
    DYN --> MON["Headphones Monitor (Optional)"]
    DYN --> VIZ["60fps Dual Waveform & FFT Telemetry (Tauri v2 WebView2)"]
```

---

## 📦 Installation & Virtual Mic Setup

1. Download **`ClearMIC_Pro_Setup.exe`** (~`24.3 MB`) from the **[Latest Release (v3.5.0)](https://github.com/D-Moki/ClearMIC-Pro/releases/latest)** and run it.
2. *(Optional, to route clean mic audio into Discord, Zoom, OBS, or Windows)*:
   - Open the **Virtual Mic Setup** tab and click **Auto-Install VB-Cable** (or manually install **[VB-Cable](https://vb-audio.com/Cable/)**).
   - Inside **ClearMIC Pro**, pick your real microphone as **Input** and **`CABLE Input (VB-Audio Virtual Cable)`** as **Output** (auto-selected once detected).
   - Inside **Discord / Zoom / OBS**, select **`CABLE Output (VB-Audio Virtual Cable)`** as your microphone and disable the app's built-in noise suppression.

---

## 🛠️ Building From Source (Windows)

### Prerequisites
- **Rust** (`stable-x86_64-pc-windows-gnu` or `msvc`)
- **MinGW-w64** (if using `-gnu`) or **Visual Studio Build Tools** (if using `-msvc`)
- **WebView2 Runtime** (pre-installed on Windows 10/11)
- **Inno Setup 6** (optional, to compile `ClearMIC_Pro_Setup.exe`)

### Runtime Assets (place in `clearmic-tauri/resources/` before running)
- `denoiser_model.onnx` (DeepFilterNet3 512-hop streaming ONNX model)
- `onnxruntime.dll` & `onnxruntime_providers_shared.dll` (from `onnxruntime-directml`)
- `DirectML.dll` (from `onnxruntime-directml`)
- `erb_norm_state.bin` & `band_unit_norm_state.bin` *(already included in `resources/`)*

### Build Release EXE
```powershell
cd clearmic-tauri/src-tauri
cargo build --release --features tauri/custom-protocol
```

### Build Windows Installer (Inno Setup 6)
```powershell
iscc clearmic-tauri/ClearMIC_Pro_Setup.iss
```

---

## 📁 Repository Structure

```text
Clear_MIC/
├── clearmic-tauri/
│   ├── ui/                           # Obsidian Studio frontend (HTML/CSS/JS, AR/EN RTL/LTR)
│   ├── resources/                    # Embedded initial state binaries (runtime DLLs/ONNX via Releases)
│   ├── ClearMIC_Pro_Setup.iss        # Inno Setup 6 installer script
│   └── src-tauri/
│       ├── Cargo.toml
│       ├── build.rs
│       ├── tauri.conf.json
│       ├── capabilities/default.json
│       ├── icons/
│       └── src/
│           ├── main.rs               # Tauri v2 commands, System Tray, Win32 Global Hotkeys
│           ├── audio_engine.rs       # Real-time cpal WASAPI engine, dual outputs, FFT telemetry
│           ├── denoiser.rs           # DeepFilterNet3 (DirectML GPU/CPU), RNNoise, Spectral DSP
│           ├── dsp.rs                # Zero-alloc Studio DSP (De-Click, EQ, Warmth, De-Harsh, De-Reverb, AGC, Lookahead Limiter)
│           ├── file_cleaner.rs       # symphonia universal cleaner, cubic resampler, Goertzel hum detector
│           └── presets.rs            # Built-in presets, custom presets, JSON config persistence
├── CHANGELOG.md
├── LICENSE
└── README.md
```

---

## 📄 License

Licensed under the [MIT License](LICENSE).
