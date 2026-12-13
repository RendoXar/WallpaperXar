<div align="center">

<img src="assets/readme-banner.svg" alt="WallpaperXar — by RendoXar" width="100%">

**Independent wallpaper slideshows for every monitor.**

Windows x64 · Rust · GPL-3.0-only

[Downloads](https://github.com/RendoXar/WallpaperXar/releases/latest) · [Source](https://github.com/RendoXar/WallpaperXar) · [Report an issue](https://github.com/RendoXar/WallpaperXar/issues) · [Deutsch](README.de.md)

</div>

## Overview

WallpaperXar is a portable Windows utility for managing desktop wallpaper slideshows across multiple monitors. Assign a different image folder and interval to each display, then let the slideshow continue in the notification area.

## Features

| Area | Capabilities |
| --- | --- |
| Displays | Automatic detection, independent folder and active switch per monitor |
| Playback | Separate intervals in seconds, minutes or hours; sorted or random order |
| Formats | JPEG, PNG, BMP and WebP |
| Controls | Start, stop and next image; tray menu and optional hidden launch |
| Startup | Optional startup with Windows and automatic slideshow on launch |
| Preferences | Local settings, English and German interface, explicit reset |

The slideshow runs independently of the visible window. WallpaperXar passes images directly to the Windows wallpaper interface and retains the existing Windows wallpaper positioning. Native WebP playback was verified on the initial Windows 11 test system; systems without native WebP wallpaper support may require PNG or JPEG.

## Download and use

1. Download the Windows x64 ZIP from [the latest release](https://github.com/RendoXar/WallpaperXar/releases/latest).
2. Compare the ZIP with its published SHA-256 checksum, extract it to a permanent directory and run `WallpaperXar.exe`.
3. Assign an image folder and interval to each active monitor.
4. Start the slideshow. Enable startup and tray options if desired.

No installer, Rust installation or separate runtime is needed. The executable is unsigned; Windows may display a security warning. Only run software from a trusted source.

To calculate the checksum in PowerShell:

```powershell
Get-FileHash .\WallpaperXar-v0.3.0-Windows-x64.zip -Algorithm SHA256
```

Replace the filename with that of your downloaded release.

## Tray and Windows startup

The tray menu allows you to reopen the window, start or stop playback, or exit the application. Closing the window hides it when the corresponding preference is enabled.

Windows startup is opt-in. WallpaperXar creates a shortcut in the current user's Startup folder, not a Windows service or an application registry entry. Before moving or deleting the executable, disable startup; re-enable it from the new location if desired. The settings reset removes the application's own startup shortcut as well.

## Local data and privacy

Settings are stored in `%APPDATA%\RendoXar\WallpaperXar\settings.json`. Playback state is held in memory. WallpaperXar does not intentionally modify source images or create a persistent wallpaper cache. Windows itself may maintain its own wallpaper files.

No accounts, telemetry, cloud processing or permanent logs. See the [Xar Clean Storage Standard](docs/XAR-CLEAN-STORAGE.md).

## Build from source

Requirements: stable Rust with the Windows MSVC toolchain and Visual Studio C++ Build Tools, including the Windows SDK.

```powershell
cargo test
cargo build --release
```

Executable: `target/release/wallpaperxar.exe`. The [manual Windows workflow](https://github.com/RendoXar/WallpaperXar/actions/workflows/windows-build.yml) runs tests, builds the executable and optionally prepares a draft release with SHA-256 checksums.

Built with Rust, egui/eframe, windows-rs and tray-icon. Release history and binaries are available under [Releases](https://github.com/RendoXar/WallpaperXar/releases).

## License

WallpaperXar is free and open-source software under the [GNU General Public License v3.0 only](LICENSE).

Part of the Xar utility family · **by RendoXar**
