<div align="center">

<img src="assets/readme-banner.svg" alt="WallpaperXar — by RendoXar" width="100%">

**Independent wallpaper slideshows for every monitor — lightweight, local and portable.**

**Available** · Windows x64 · Rust · GPL-3.0-only

[Downloads](https://github.com/RendoXar/WallpaperXar/releases/latest) · [Source](https://github.com/RendoXar/WallpaperXar) · [Report an issue](https://github.com/RendoXar/WallpaperXar/issues) · [Xar family](https://github.com/RendoXar#02--xar-utility-family)

[English](README.md) · [Deutsch](README.de.md)

</div>

<img src="https://raw.githubusercontent.com/RendoXar/RendoXar/cc385fab7f50333fc9a7cc13e6bb49c7e1f57584/assets/section-divider.svg" alt="" width="100%">

<a name="overview"></a>

## 01 / Overview

WallpaperXar is a lightweight, portable Windows utility for independent desktop wallpaper slideshows. Give each monitor its own image folder, interval and playback mode. Let the slideshow run in the notification area without keeping the main window open.

The published compact multi-monitor workspace is a product-specific reference in the approved [XAR DESIGN MASTER 1.1 — SLINT REVISION](https://github.com/RendoXar/RendoXar/blob/main/docs/XAR-SEAMLESS-UI.md), retaining its original SEAMLESS layout. Fractional minute/hour intervals use exact M:SS or H:MM:SS notation; whole units and decimal input remain supported.

### Lightweight by design

- **Low idle memory:** Slint software rendering and event-driven UI updates avoid the previous GPU renderer. In the owner's Windows tests, observed idle Task Manager memory fell from approximately 53–55 MB with the former egui/OpenGL implementation to about 5 MB. These are observed values, not guaranteed RAM usage or a controlled cross-machine benchmark; the displayed metric is not private commit or total process memory.
- **Isolated folder selection:** the native folder picker runs temporarily in the same executable as a separate process. If the picker fails, the main application remains usable and existing folder assignments are preserved. Opening the picker temporarily increases memory use.
- **No extra resident service:** no mandatory runtime, GPU renderer or artificial working-set trimming. Playback continues within WallpaperXar itself.

**Published: [WallpaperXar 0.6.0 — SOFTWARE RENDERING](https://github.com/RendoXar/WallpaperXar/releases/tag/v0.6.0).** See [release notes](RELEASE-NOTES.md) and [technical measurement and acceptance evidence](docs/ISOLATED-FOLDER-DIALOG.md) for details.

The [release build](https://github.com/RendoXar/WallpaperXar/actions/runs/49682442916) passed 28/28 automated tests, Rustfmt, strict Clippy, locked software-only dependency checks and portable packaging. The owner confirmed normal use of the earlier candidate, with native picker lifecycle checks and six owner-reported isolated updater scenarios. This is bounded practical acceptance, not a separate complete native release test; the remaining limits, including DPI/window/monitor combinations, matched private working set and live update coverage, are recorded in [native acceptance](docs/SLINT-ACCEPTANCE.md).

<a name="features"></a>

## 02 / Features

| Area | Capabilities |
| --- | --- |
| 🖥️ **Displays** | Automatic detection, independent folder and active switch per monitor |
| ▶️ **Playback** | Separate intervals in seconds, minutes or hours, or Manual per display; sorted or random order |
| 🖼️ **Formats** | JPEG, PNG, BMP and WebP |
| 🎛️ **Controls** | Start, stop and next image; tray menu and optional hidden launch |
| 🚀 **Startup** | Optional startup with Windows and automatic slideshow on launch |
| ⚙️ **Preferences** | Local settings, English and German interface, explicit reset |
| ⚡ **Resource efficiency** | Software-rendered, event-driven UI; temporary isolated native folder picker |
| 🔄 **Integrated updater** | Optional checks, verified downloads, explicit installation and recovery on failed startup |

The slideshow runs independently of the visible window. WallpaperXar passes images directly to the Windows wallpaper interface and retains the existing Windows wallpaper positioning. Native WebP playback was verified on the initial Windows 11 test system; systems without native WebP wallpaper support may require PNG or JPEG.

<img src="https://raw.githubusercontent.com/RendoXar/RendoXar/cc385fab7f50333fc9a7cc13e6bb49c7e1f57584/assets/section-divider.svg" alt="" width="100%">

<a name="download-and-use"></a>

## 03 / Download and use

1. Download the Windows x64 ZIP from [the latest release](https://github.com/RendoXar/WallpaperXar/releases/latest).
2. Compare the ZIP with its published SHA-256 checksum, extract it to a permanent directory and run `WallpaperXar.exe`.
3. Assign an image folder and interval to each active monitor, or select Manual to retain the current wallpaper until you explicitly select Next image. Your previous interval remains saved.
4. Start the slideshow using the footer switch. Enable startup and tray options if desired.

No installer, Rust installation or separate runtime is needed. The executable is unsigned; Windows may display a security warning. Only run software from a trusted source.

To calculate the checksum in PowerShell:

```powershell
Get-FileHash -LiteralPath '.\YOUR-DOWNLOADED-FILE.zip' -Algorithm SHA256
```

Replace `YOUR-DOWNLOADED-FILE.zip` with the actual name of the downloaded ZIP.

<a name="tray-and-windows-startup"></a>

## 04 / Tray and Windows startup

The tray menu allows you to reopen the window, start or stop playback, or exit the application. Closing the window hides it when the corresponding preference is enabled.

Windows startup is opt-in. WallpaperXar creates a shortcut in the current user's Startup folder, not a Windows service or an application registry entry. Before moving or deleting the executable, disable startup; re-enable it from the new location if desired. The settings reset removes the application's own startup shortcut as well.

<a name="updates"></a>

## 05 / Updates

Open the **Settings gear** in the footer. General contains language, startup and tray behavior; Updates contains optional update checks; Maintenance contains the confirmed reset. Changes are saved automatically when settings are valid. Check for published releases, download and verify the replacement executable, then explicitly choose installation. Version 0.6.0 additionally verifies the update file immediately before replacement. WallpaperXar fully exits for the replacement, preserving monitor settings and the startup shortcut. The independent slideshow resumes according to the saved launch options. Use the standard executable filename in a writable program directory. A temporary helper retains a recovery copy until startup is confirmed. For updates initiated by this version, launch failure, early process exit or a missing startup confirmation after 40 seconds triggers automatic restoration. Only the launched replacement process is terminated if needed; the recovery copy is kept until the restored application confirms startup. If restoration cannot be confirmed, retain the recovery directory for manual recovery. Known staging files are cleaned after confirmed success or rollback; interrupted cleanup may leave files. The first update from an older version (including 0.5.6) still uses that version's helper. Unsigned releases are verified by HTTPS and SHA-256, not by publisher signature.

<a name="local-data-and-privacy"></a>

## 06 / Local data and privacy

Settings are stored in `%APPDATA%\RendoXar\WallpaperXar\settings.json`. Playback state is held in memory. WallpaperXar does not intentionally modify source images or create a persistent wallpaper cache. Windows itself may maintain its own wallpaper files.

If existing settings cannot be read, WallpaperXar protects them from being overwritten, shows a warning and blocks preference changes and update installation until an explicit reset or a restart after repair.

No accounts, telemetry, cloud processing or permanent logs. Optional update checks contact GitHub; no image files are uploaded. See the [Xar Clean Storage Standard](https://github.com/RendoXar/WallpaperXar/blob/main/docs/XAR-CLEAN-STORAGE.md).

<img src="https://raw.githubusercontent.com/RendoXar/RendoXar/cc385fab7f50333fc9a7cc13e6bb49c7e1f57584/assets/section-divider.svg" alt="" width="100%">

<a name="build-from-source"></a>

## 07 / Build from source

Requirements: Rust **1.100.1** (pinned in `rust-toolchain.toml`), Windows MSVC toolchain and Visual Studio C++ Build Tools, including the Windows SDK. The committed `Cargo.lock` pins dependency resolution.

```powershell
cargo test --locked
cargo build --locked --release
```

Executable: `target/release/wallpaperxar.exe`. The [Windows workflow](https://github.com/RendoXar/WallpaperXar/actions/workflows/windows-build.yml) runs tests, builds the executable and prepares a draft release on version-file changes on main. Manual builds remain available; publication is explicit.

Built with Rust, Slint 1.17.1 (software rendering), windows-rs and tray-icon. Release history and binaries are available under [Releases](https://github.com/RendoXar/WallpaperXar/releases).

<a name="license"></a>

## 08 / License

WallpaperXar is free and open-source software under the [GNU General Public License v3.0 only](LICENSE).

<img src="https://raw.githubusercontent.com/RendoXar/RendoXar/cc385fab7f50333fc9a7cc13e6bb49c7e1f57584/assets/section-divider.svg" alt="" width="100%">

<div align="center">

**Xar utility family · by RendoXar**

**Professional Software. Unprofessional Developers.**

*Compact. Consistent. Focused.*

Standalone. Local. Focused on what matters.

<img src="https://raw.githubusercontent.com/RendoXar/RendoXar/cc385fab7f50333fc9a7cc13e6bb49c7e1f57584/assets/section-divider.svg" alt="" width="66%">

Quality Assurance by **IG Stein.**

[RENDOXAR HQ](https://rendoxar.de/) · [GitHub](https://github.com/RendoXar)

</div>
