# WallpaperXar — current developer entry

Read [shared RendoXar agent rules](https://github.com/RendoXar/RendoXar/blob/main/AGENTS.md), then this file. Other docs only when relevant.

## Version 0.6.0 — approved for release (16 December 2026)
- Project owner approved adoption on main and publication. Verify actual CI and latest published release before reporting availability; 0.5.6 was the published version at approval. Existing version-file push workflow builds and creates a draft; publication is a separate manual action.
- Slint 1.17.1 software-only UI, event-driven updates, temporary native picker in the same EXE with Windows job cleanup. No GPU renderer, allocator change, artificial working-set trimming, extra resident service or mandatory runtime. Preserve local settings and updater contracts.
- Accepted application source is identical to build #30 (6e09169) and #31 (53bc124). Owner confirmed ordinary operation; 28/28 Windows tests, Rustfmt, Clippy with warnings denied, software-only graph, native picker lifecycle and owner-reported 6/6 isolated updater scenarios passed. Practical acceptance complete; remaining untested special cases are documented, not a standing retest mandate.
- [Acceptance, historical evidence and lessons](docs/ISOLATED-FOLDER-DIALOG.md); [native acceptance scope](docs/SLINT-ACCEPTANCE.md). No further optimization without a concrete issue.
- Pin Cargo.lock and Rust 1.100.1, always use --locked. GitHub-native Cargo dependency cache verified in experiment build #31 attempt 2 (2m53s vs #30 11m27s, exact key). Adopt the same bounded cache on main; branch scope/runner changes can produce a cold miss. No paid extension, new triggers or automatic publication. Quality gate applies to release builds as well.

## Product contract
Standalone Windows x64 wallpaper slideshow. Independent monitor assignments, image folders, remembered intervals, independent manual-only mode, shuffle and playback controls; local only. Original wallpaper files untouched. Same-process playback thread; optional Windows startup shortcut is the owned integration, not a service. Preserve monitor-specific state, product-specific preferences and reset boundaries.
Use actual task workflow, not ImageXar's guided menus. Follow the shared XAR DESIGN MASTER 1.0; keep Windows integration tests isolated from productive settings and shortcuts.

## Targeted references and delivery
- [README](README.md) for user-facing capabilities, limits and build; synchronize German README on public changes.
- app/ui/main.slint: UI; desktop/wallpaper/slideshow: Windows integration and playback; settings: persistence; updater: optional updates; folder_dialog: temporary Windows picker.
- [Product storage specifics](docs/XAR-CLEAN-STORAGE.md); shared [Updater Standard](https://github.com/RendoXar/RendoXar/blob/main/docs/XAR-UPDATER-STANDARD.md), [historical updater audit](docs/XAR-UPDATER-AUDIT.md). Read recovery details only when working on updater.
- Inspect existing Cargo.toml and Windows workflow before building. Use existing checks, explicit publication only. Prior 0.5.x baseline and evidence remain in Git history and linked acceptance record.
