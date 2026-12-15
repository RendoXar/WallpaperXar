# WallpaperXar — current developer entry

Read [shared RendoXar agent rules](https://github.com/RendoXar/RendoXar/blob/main/AGENTS.md), then this file. Other docs only when relevant.

## Baseline (15 December 2026)
- Cargo.toml 0.5.5, standalone Windows x64 Rust/egui wallpaper slideshow. Verify current HEAD, published tag and build before any change.
- Preserve existing independent multi-monitor operation and updater. SEAMLESS UI uses a single direct multi-monitor workspace; 0.5.2 uses product-specific 760 × 540 / 680 × 420 window sizes, 28-unit controls, 4-unit radius, geometric icon actions, flat intervals and a global playback switch instead of a large primary action. The project owner visually accepted the 0.5.2 main window; 0.5.3 changes only the settings presentation (General, Updates, Maintenance, shared switches and full-width bounded scroll area). The project owner accepted the 0.5.3 design and reported sustained 6.0–6.2% CPU load. 0.5.4 removes periodic UI repainting and skips hidden/minimized UI construction after startup; the playback worker requests repaint on changed snapshots. The 0.5.4 native test still reported >6% CPU when hidden. 0.5.5 pins eframe 0.34.3 (upstream hidden-window fix #7905), separates logic/UI, refines the update action, and reduces transient image-selection/download allocations. Verify Windows CI, native tray/restore, updater and playback behavior, and measured idle CPU/private memory before claiming the performance issue resolved.
- No redesign or release initiated by documentation cleanup.

## Product contract
Independent monitor assignments, image folders, remembered intervals, independent manual-only mode, shuffle and playback controls; local only. Original wallpaper files untouched. Same-process playback thread; optional Windows startup shortcut is the owned integration, not a service. Preserve monitor-specific state, product-specific preferences and reset boundaries.
Use actual task workflow, not ImageXar's guided menus. Keep Windows integration tests isolated from productive settings and shortcuts.

## Targeted references and delivery
- [README](README.md) for user-facing capabilities, limits and build; synchronize German README on public changes.
- app/chrome/theme: UI; desktop/wallpaper/slideshow: Windows integration and playback; settings: persistence; updater: optional updates.
- [Product storage specifics](docs/XAR-CLEAN-STORAGE.md); shared [Updater Standard](https://github.com/RendoXar/RendoXar/blob/main/docs/XAR-UPDATER-STANDARD.md), [historical updater audit](docs/XAR-UPDATER-AUDIT.md). Read recovery details only when working on updater.
- Inspect existing Cargo.toml and Windows workflow before building. Use existing checks, explicit publication only. Do not copy ImageXar's pinned toolchain/lockfile policy into this product without a concrete task.
