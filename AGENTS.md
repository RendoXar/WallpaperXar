# WallpaperXar — current developer entry

Read [shared RendoXar agent rules](https://github.com/RendoXar/RendoXar/blob/main/AGENTS.md), then this file. Other docs only when relevant.

## Version 0.6.0 — published (status verified 17 December 2026)
- Main is the released product branch. [v0.6.0](https://github.com/RendoXar/WallpaperXar/releases/tag/v0.6.0) was published 16 December 2026, 00:40 UTC, at commit `607cd13fbdade6b542cae3cb64e0b1c7ab7a70a1`; EXE, ZIP and SHA256SUMS.txt are available. [Source snapshot 98cf2df](https://github.com/RendoXar/WallpaperXar/tree/98cf2dfe4e566bc3207a53f8a8b846e8e0ffad6c) differs from that tag only in the two public READMEs. Verify current HEAD, manifest and published release for new tasks.
- Slint 1.17.1 software-only UI, event-driven updates, temporary native picker in the same EXE with Windows job cleanup. No GPU renderer, allocator change, artificial working-set trimming, extra resident service or mandatory runtime. Preserve local settings and updater contracts.
- [Release CI #32](https://github.com/RendoXar/WallpaperXar/actions/runs/49682442916) at the release commit passed 28/28 Windows tests, Rustfmt, Clippy with warnings denied, software-only graph, packaging and draft creation. Application source matches accepted builds #30/#31. Owner-confirmed normal operation, native picker lifecycle and owner-reported 6/6 isolated updater scenarios belong to the bounded candidate acceptance, not a new exhaustive native test of the release. Explicitly deferred cases remain documented in [native acceptance](docs/SLINT-ACCEPTANCE.md).
- [Measured resource results, historical evidence and lessons](docs/ISOLATED-FOLDER-DIALOG.md). No further optimization without a concrete issue. Development/slint and experiment branches are historical development references for this release, not newer candidates.
- Pin Cargo.lock and Rust 1.100.1, always use --locked. GitHub-native Cargo dependency cache verified in experiment build #31 attempt 2 (2m53s vs #30 11m27s, exact key). Adopted on main; release #32 populated its separate cold cache successfully. Warm main-branch timing has not been measured. No paid extension, new triggers or automatic publication. Quality gate applies to release builds as well.

## Product contract
Standalone Windows x64 wallpaper slideshow. Independent monitor assignments, image folders, remembered intervals, independent manual-only mode, shuffle and playback controls; local only. Original wallpaper files untouched. Same-process playback thread; optional Windows startup shortcut is the owned integration, not a service. Preserve monitor-specific state, product-specific preferences and reset boundaries.
Use actual task workflow, not ImageXar's guided menus. [XAR DESIGN MASTER 1.1 — SLINT REVISION](https://github.com/RendoXar/RendoXar/blob/main/docs/XAR-SEAMLESS-UI.md), approved 17 December 2026, includes WallpaperXar 0.6.0 as a product-specific visual reference. Apply it to relevant future work; no redesign or blanket native conformance claim follows from the revision. Keep Windows integration tests isolated from productive settings and shortcuts.

## Targeted references and delivery
- [README](README.md) for user-facing capabilities, limits and build; public EN/DE README changes belong to Chaotic Documentation Studio.
- app/ui/main.slint: UI; desktop/wallpaper/slideshow: Windows integration and playback; settings: persistence; updater: optional updates; folder_dialog: temporary Windows picker.
- [Product storage specifics](docs/XAR-CLEAN-STORAGE.md); shared [Updater Standard](https://github.com/RendoXar/RendoXar/blob/main/docs/XAR-UPDATER-STANDARD.md), [historical updater audit](docs/XAR-UPDATER-AUDIT.md). Read recovery details only when working on updater.
- Inspect existing Cargo.toml and Windows workflow before building. Use existing checks, explicit publication only. Prior 0.5.x baseline and evidence remain in Git history and linked acceptance record.
- Manual XAR-SYNC follows the shared entry rules: update authorized canonical docs, no build, release, version change or workflow modification.
