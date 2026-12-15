# WallpaperXar — current developer entry

Read [shared RendoXar agent rules](https://github.com/RendoXar/RendoXar/blob/main/AGENTS.md), then this file. Other docs only when relevant.

## Isolated folder-dialog experiment
- This branch only, based on successful build #23 / `0d8743c`: run the existing native rfd picker in a short-lived invocation of the same executable. No second executable, no resident service, no allocator changes or RAM trimming. See [dialog acceptance](docs/ISOLATED-FOLDER-DIALOG.md). No release, no production adoption until native acceptance.

## Pre-release quality hardening
- On this experiment only: protect unreadable settings until explicit reset, reflect partial reset outcomes, use weak tray callback ownership, reverify update bytes immediately before swap and exercise Windows job cleanup. See [dialog acceptance](docs/ISOLATED-FOLDER-DIALOG.md). Build #26 (d1ad24d) passed 28 Windows tests and owner smoke test; reported 4.8 MB before and after the picker, 8.8 MB while open. Full native resource and updater acceptance remains pending. Its exact Cargo.lock and Rust 1.100.1 are pinned on this branch; CI must use --locked, never regenerate the lockfile implicitly. Manual Rustfmt/Clippy review #28 passed; formatted sources and eight targeted lint corrections are applied on this experiment. Build #29 (7b47247, run 49668027713) passed Rustfmt, Clippy with warnings denied, all 28 tests and packaging. Owner's six parent samples ended at 6.14 MiB private commit, 7 threads, 280 handles; tray exit with picker open and forced picker termination passed. Owner reports 6/6 isolated updater scenarios passed after closing a separately named 0.5.6 instance. Localize abnormal picker exit text in the next candidate; rerun the ordinary build and finish remaining native checks. Cache remains deferred until acceptance.

## Development candidate — 0.6.0 (15 December 2026)
- Slint 1.17.1 software-only port; no egui/eframe/Glow in production source. Existing settings, playback, native tray and update helper retained. No working-set trimming. See [native acceptance](docs/SLINT-ACCEPTANCE.md). Native acceptance, dependency-graph check, Windows build and release approval remain pending. Published main baseline below remains 0.5.6.

## Released baseline (15 December 2026)
- Cargo.toml 0.5.6, standalone Windows x64 Rust/egui wallpaper slideshow. Verify current HEAD, published tag and build before any change.
- Preserve existing independent multi-monitor operation and updater. SEAMLESS UI uses a single direct multi-monitor workspace; 0.5.2 uses product-specific 760 × 540 / 680 × 420 window sizes, 28-unit controls, 4-unit radius, geometric icon actions, flat intervals and a global playback switch instead of a large primary action. The project owner visually accepted the 0.5.2 main window; 0.5.3 changes only the settings presentation (General, Updates, Maintenance, shared switches and full-width bounded scroll area). The project owner accepted the 0.5.3 design and reported sustained 6.0–6.2% CPU load. 0.5.4 removes periodic UI repainting and skips hidden/minimized UI construction after startup; the playback worker requests repaint on changed snapshots. The 0.5.4 native test still reported >6% CPU when hidden. 0.5.5 pins eframe 0.34.3 (upstream hidden-window fix #7905), separates logic/UI, refines the update action, and reduces transient image-selection/download allocations. The owner confirmed CPU improved (0.1% shown) and reported 53.6 MB after full restart, with transient or persistent higher RAM after in-app update. 0.5.6 keeps eframe and the UI unchanged, streams executable staging, verification and recovery comparison, frees the staged download immediately, and selects wallpaper paths with bounded memory. Idle memory and post-update process lifecycle remain unverified; use the existing Windows recovery audit and compare per-process private memory before/after update and restart. The previously installed version supplies the helper.
- No redesign or release initiated by documentation cleanup.

## Product contract
Independent monitor assignments, image folders, remembered intervals, independent manual-only mode, shuffle and playback controls; local only. Original wallpaper files untouched. Same-process playback thread; optional Windows startup shortcut is the owned integration, not a service. Preserve monitor-specific state, product-specific preferences and reset boundaries.
Use actual task workflow, not ImageXar's guided menus. Keep Windows integration tests isolated from productive settings and shortcuts.

## Targeted references and delivery
- [README](README.md) for user-facing capabilities, limits and build; synchronize German README on public changes.
- app/ui/main.slint: UI; desktop/wallpaper/slideshow: Windows integration and playback; settings: persistence; updater: optional updates.
- [Product storage specifics](docs/XAR-CLEAN-STORAGE.md); shared [Updater Standard](https://github.com/RendoXar/RendoXar/blob/main/docs/XAR-UPDATER-STANDARD.md), [historical updater audit](docs/XAR-UPDATER-AUDIT.md). Read recovery details only when working on updater.
- Inspect existing Cargo.toml and Windows workflow before building. Use existing checks, explicit publication only. Do not copy ImageXar's pinned toolchain/lockfile policy into this product without a concrete task.
