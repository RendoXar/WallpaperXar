<div align="center">

<img src="assets/readme-banner.svg" alt="WallpaperXar — Multi-monitor wallpaper slideshows by RendoXar" width="100%">

</div>

**Local multi-monitor wallpaper slideshows.** Rust · Windows x64 · GPL-3.0-only · DE / EN.

Version 0.3.0 · First public release candidate.

- Separate folder, interval (seconds, minutes or hours) and shuffle option for each detected monitor.
- Manual start, stop and next image.
- JPG, JPEG, PNG, BMP and WebP. Direct WebP playback was verified on the initial Windows 11 test system; other Windows versions may differ.
- No persistent image cache, telemetry, app-created registry entries or Windows service.
- Per-user settings in `%APPDATA%\RendoXar\WallpaperXar\settings.json`.

Download the Windows x64 ZIP from [Releases](https://github.com/RendoXar/WallpaperXar/releases) when available, extract it to a permanent folder and run WallpaperXar.exe. The executable is unsigned; verify the published SHA-256 checksum before running. Portable Windows executable. Optional per-user startup shortcut, tray controls, start slideshow on launch, start hidden and close to tray. Autostart is opt-in. Playback is handled by an independent thread, including when the window is hidden or minimized. The application runs as an ordinary user process. Exit from the tray to stop it. Disable startup before moving or deleting the portable executable; re-enable after moving it. Reset removes the owned startup shortcut and settings. Existing Windows wallpaper positioning is retained. The app does not intentionally modify source images.

## Build
Install stable Rust (MSVC) and Visual Studio C++ Build Tools, then:
```powershell
cargo test
cargo build --release
```

Manual Windows builds: [Actions](https://github.com/RendoXar/WallpaperXar/actions).

[Deutsch](README.de.md) · [License](LICENSE) · by RendoXar
