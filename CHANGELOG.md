# Changelog

All notable changes to **ClearMIC Pro** are documented in this file.

## [3.7.1] - 2026-12-30
### Fixed / Performance
- **Dynamic Discrete GPU Selection (DXGI):** Replaced the hardcoded `DirectML` `device_id(0)` with DXGI adapter enumeration that automatically picks the highest-VRAM non-software GPU (e.g. **NVIDIA GeForce RTX 3050**, `Dev 1`, instead of integrated **Intel Iris Xe**, `Dev 0`), and reports the selected GPU name in the engine status.
- **Scoped WebView2 High-Performance GPU Hints:** Exported `NvOptimusEnablement` / `AmdPowerXpressRequestHighPerformance` and appended `--force_high_performance_gpu` to `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` for ClearMIC Pro's own WebView2 instance only (no global Windows setting changes).
- **Dramatic WebView2 CPU & GPU Reduction (measured on 8-core RTX 3050 laptop, default RNNoise):**
  - Total process tree CPU dropped **`35.9%` → `3.51%`** (`↓ 10.2×`)
  - `WebView2 GPU Process` CPU dropped **`23.4%` → `1.25%`** (`↓ 18.7×`)
  - `WebView2 Renderer` CPU dropped **`7.5%` → `1.36%`** (`↓ 5.5×`)
  - Integrated Intel Iris Xe (`GPU 0 - 3D`) dropped **`81.6%` → `0%`**; RTX 3050 (`GPU 1`) runs at **`1%` 3D** (`10%` Copy)
  - Simplified Obsidian Studio UI (removed stacked `backdrop-filter: blur`, runtime blur halos, masked conic spin, heavy `box-shadow` glows, and overlapping radial gradients while preserving the dark emerald studio look)
  - Switched meters to GPU-only `transform: scaleX(...)` and made the live visualizer event-driven (`~12 Hz`, `1×` canvas, no `shadowBlur` or per-bar gradient allocation, skips redraws during silence and hidden/non-Studio tabs).
### Added
- Unit test verifying DXGI adapter selection prefers the highest-VRAM discrete GPU on dual-GPU systems.

## [3.7.0] - 2026-12-29
### Fixed
- **RNNoise (the default engine) no longer echoes itself:** the original and the denoised voice were mixed 19 ms apart, which made it sound hollow. RNNoise now runs on its native 10 ms block, so its real delay is the advertised **10 ms** instead of `19.3 ms`, and the small dropouts right after it starts are gone.
- **Outputs that are not at 48 kHz** (a 44.1 kHz headset or VB-Cable, for example) played at the wrong pitch with constant crackling.
- **Microphones that are not at 48 kHz** had a small click at every buffer edge.
- **Feedback loop:** the app no longer falls back to VB-Cable's own `CABLE Output` as the microphone.
- **Auto-Gain** did not follow the voice while the noise gate was off.
- **A/B lab and file cleaner:** the cleaned audio now lines up with the original.
- **"Install for all users":** settings, presets and recordings could not be saved. They now go to `%LOCALAPPDATA%\ClearMIC_Pro` when the app folder is read-only.
- **Opening the app again** while it is in the tray brings its window back instead of starting a second copy.
- **Hotkeys** can be recorded while an Arabic keyboard layout is active, and a letter or digit on its own is refused, because it would stop working in every other program.
- **Arabic layout:** values such as `-32 dB` and `50 Hz` are no longer shown backwards.
- **Re-scan Devices** selects VB-Cable once it is installed, as the setup steps say.
### Security
- An imported preset file could run code inside the app. Preset texts are now treated as plain text, and a content security policy is enabled.
### Added
- Unit tests, and a GitHub Actions check that tests and builds the app on Windows.

## [3.6.0] - 2026-12-29
### Fixed / Performance
- **Massive CPU & RAM Reduction (measured on 8-core laptop):**
  - Switched default real-time engine to **pure-Rust RNNoise (`nnnoiseless`)**: drops steady-state CPU from **`~10.7%` → `~4.8%`**, RAM from **`67.3 MB` → `31.3 MB`**, and algo latency from **`32 ms` → `10 ms`**! (`DeepFilterNet3` remains one-click selectable for maximum podcast/offline quality.)
  - Disabled ONNX Runtime busy-wait spinning (`session.intra_op.allow_spinning=0`, `session.inter_op.allow_spinning=0`) and switched DeepFilterNet3 CPU session to **single-threaded sequential execution** (`intra_threads=1`, `inter_threads=1`).
  - Eliminated per-block heap allocations in the DSP worker loop (`raw_blk`, `out_blk`) and `SpectrumAnalyzer`.
  - Throttled 1024-point FFT spectrum + telemetry snapshots to **~16 Hz** (6× fewer FFTs with identical visual smoothness) and throttled settings cloning to ~25 Hz.
  - Automatically pauses frontend telemetry IPC and canvas rendering whenever the window is hidden or minimized to the **System Tray** (`document.hidden`), giving near-0% UI CPU while gaming.

## [3.5.0] - 2026-12-29
### Fixed
- **Fixed DirectML GPU Audio Stuttering:** Added a live 4-frame streaming self-benchmark on DirectML GPU sessions. When per-frame DX12 sync overhead exceeds the 10.7 ms real-time budget (common with small stateful RNN graphs), ClearMIC Pro automatically rejects GPU and switches cleanly to ultra-fast CPU inference (`3.8×–5×` faster than real-time). Changed default to `gpu_enabled: false` and marked DirectML as experimental.
- **Massively Reduced Discord / Live Mic Delay (~3×–4× lower latency):**
  - Lowered DSP processing block size from `960` (`20 ms`) to **`512` (`10.67 ms`)**, matching DeepFilterNet3's native frame hop.
  - Removed the redundant `512`-sample output FIFO prime delay (`-10.7 ms`).
  - Tightened `OutputRing` buffer cap from `5280` (`110 ms`) to **`1440` (`30 ms`)**, eliminating runaway queue lag.
  - Requested **`BufferSize::Fixed(512)`** on both WASAPI input and output streams (with automatic fallback to device default).
  - Reduced Lookahead Limiter from `4 ms` to **`2 ms`** (`96` samples).
  - Updated live telemetry to report **true end-to-end latency** (algorithmic + block + ring + limiter).

## [3.3.0] - 2026-12-29
### Added
- **One-Click VB-Cable Virtual Mic Auto-Installer** in the Setup view — downloads the official `VBCABLE_Driver_Pack46.zip` (with automatic fallback), extracts it cleanly, and launches `VBCABLE_Setup_x64.exe` as Administrator with live step-by-step progress.
- Aligned package & installer metadata to `3.3.0`.

## [3.2.0] - 2026-12-29
### Added
- Prominant **Arabic (RTL) / English (LTR)** segmented language switcher in the titlebar.
- Dedicated **Interface Language** selector cards in the Settings / Setup view.
- Dynamic **System Tray** menu localization matching the active language.
- Complete i18n coverage for placeholders, channel labels, and tooltips.

## [3.1.0] - 2026-12-29
### Added
- **Export / Import Presets (`.json`)** via native Windows file dialogs (merges cleanly without overwriting existing user profiles).
- **Customizable Global Keyboard Shortcuts** with click-to-record UI and instant live Win32 `RegisterHotKey` re-registration (no restart required).
- Updated Inno Setup installer (`ClearMIC_Pro_Setup.exe` v3.1.0).

## [3.0.0] - 2026-12-29
### Added
- **DirectML GPU Acceleration (DX12)** for DeepFilterNet3 (`onnxruntime-directml 1.24.4` + `DirectML.dll`) with automatic CPU fallback and live UI toggle.
- **True 4 ms Lookahead Limiter** (`-1.0 dBFS` ceiling, circular lookahead delay buffer).
- **Real-Time De-Click / Mouth-Noise Suppressor**.
- **4-Point Catmull-Rom Cubic Hermite Resampler** replacing linear resampling.
- **Inno Setup 6 Installer (`ClearMIC_Pro_Setup.exe`)** with optional desktop shortcut, autostart with Windows, and clean uninstaller.

## [2.5.0] - 2026-12-29
### Added
- **System Tray** integration (`X` hides to tray so live audio keeps running during games/calls).
- Dedicated **Mic Mute** toggle + default global hotkeys (`Ctrl+Shift+M`, `Ctrl+Shift+N`).
- **Input Channel Selector** (`Mix` / `Left` / `Right`) for mono XLR audio interfaces.
- **Custom User Presets** (save & delete profiles).
- **Universal File Cleaner** (`WAV`, `MP3`, `M4A`, `AAC`, `FLAC`, `OGG`) powered by `symphonia`.
- **Interactive A/B Waveform Player** with live playhead and click-to-seek.
- **Zero-allocation `DeepFilterStream::process`** buffers.
- Window **Maximize / Restore** button & device open error reporting.

## [2.1.0] - 2026-12-29
### Added
- **Analog Tube Warmth** (subtle harmonic exciter).
- **Dual-Band Dynamic De-Harsh / De-Esser** (`2.85 kHz` + `5.8 kHz`).
- **Smart Room De-Reverb**.
- **Speech-Only Auto-Gain Broadcast Leveler**.
- **Adaptive AI Denoise** (anti-watery speech modulation).
- **2-Second Auto-Calibrate Room** with Goertzel `50Hz / 60Hz` hum detection.

## [2.0.0] - 2026-12-29
### Added
- Complete native **Rust + Tauri v2** rewrite (`ClearMIC_Pro.exe`).
- Engines: **DeepFilterNet3 ONNX**, **RNNoise (`nnnoiseless`)**, **Spectral Wiener DSP (`rustfft`)**.
- Broadcast Studio DSP chain, 6 built-in presets, 60fps dual waveform/FFT visualizers, and A/B Test Lab.
