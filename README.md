<div align="center">

<img src="assets/readme-banner.svg" alt="WallpaperXar — Multi-monitor wallpaper slideshows by RendoXar" width="100%">

</div>

**Local multi-monitor wallpaper slideshows.** Rust · Windows x64 · GPL-3.0-only · DE / EN.

First test build (0.1.0). Not yet a finished public release.

- Separate folder, interval and shuffle option for each detected monitor.
- Manual start, stop and next image.
- JPG, JPEG, PNG, BMP and WebP files are included; WebP support through the Windows wallpaper API must be verified on a real Windows desktop.
- No persistent image cache, telemetry, app-created registry entries or Windows service.
- Per-user settings in `%APPDATA%\RendoXar\WallpaperXar\settings.json`.

Portable Windows executable. Autostart and tray integration are planned, not present in this test build. The application must remain open for playback. Existing Windows wallpaper positioning is retained. The app does not intentionally modify source images.

## Build
Install stable Rust (MSVC) and Visual Studio C++ Build Tools, then:
```powershell
cargo test
cargo build --release
```

Manual Windows builds: [Actions](https://github.com/RendoXar/WallpaperXar/actions).

[Deutsch](README.de.md) · [License](LICENSE) · by RendoXar
