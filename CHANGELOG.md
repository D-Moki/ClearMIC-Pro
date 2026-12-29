# Changelog

All notable changes to **ClearMIC Pro** are documented in this file.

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
