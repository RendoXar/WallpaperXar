# WallpaperXar full application memory experiment

Scope: isolated branch `experiment/full-memory-lifecycle`, based on accepted tray-rendering fix `0d8743cddb822604f18cde96cbe1356da3995cd5`. Not a release candidate. Keep main and development/slint unchanged. No demo window, fake monitor model, disabled worker, working-set trim, periodic sampler inside the app, renderer fork, release, or cache-policy change.

## Full-code review and test hypotheses

The current application uses one process, an event-driven Slint controller, native tray and single-instance event thread, a real slideshow worker with a 10-second monitor refresh, bounded folder enumeration, local JSON settings, and the existing verified updater. These runtime paths remain intact. Slideshow does not decode wallpaper pixels itself (Windows IDesktopWallpaper); updater retains a downloaded executable only while a verified update is ready, not normal idle; monitor models contain small strings rather than bitmaps. These paths must be exercised, not replaced with simplified substitutes.

Softbuffer 0.4.8 uses a 32-bit Windows DIB, retained at the same size until its surface is dropped. At 760 × 540 physical pixels its payload is 1,641,600 bytes; allocation rounded to pages is close to the observed 1,604 KiB VMMap region, but size/region labels alone cannot prove ownership. Slint 1.17.1 has an internal, undocumented `SLINT_DESTROY_WINDOW_ON_HIDE` flag that suspends the native surface; this is a hypothesis, not a supported production setting. Re-creation may affect native focus, geometry, icon, DPI, maximization, modal parent handles and repaint correctness. Failure to reopen or any regression rejects this route regardless of memory.

Litecord 1.4.0-beta (commit 332dd878a058d989b777aaa8d3285be3dbeebb40) uses mimalloc and an explicit v3 page-commit option; its Windows tray path also trims the working set, which is not an allocation reduction. This experiment uses the pinned mimalloc wrapper 0.1.52 and libmimalloc-sys 0.1.49 with the v2 feature, not the reported problematic bundled v3.3.2. No raw option numbers, no process-wide C malloc override, no additional allocator settings. v2 is a separate candidate, not an exact reproduction of Litecord's tuning.

References:
- https://github.com/slint-ui/slint/blob/v1.17.1/internal/backends/winit/winitwindowadapter.rs
- https://github.com/slint-ui/slint/blob/v1.17.1/internal/backends/winit/renderer/sw.rs
- https://github.com/rust-windowing/softbuffer/blob/v0.4.8/src/backends/win32.rs
- https://github.com/Ak4ai/Litecord/blob/332dd878a058d989b777aaa8d3285be3dbeebb40/src/main.rs
- https://github.com/pola-rs/polars/issues/29883
- https://docs.rs/crate/mimalloc/0.1.52/features

## Four comparable modes, two binaries

| Mode | Rust allocator | Native surface on hide |
| --- | --- | --- |
| A | system | keep (baseline) |
| B | system | destroy (internal Slint flag) |
| C | mimalloc v2 | keep |
| D | mimalloc v2 | destroy |

Both binaries are built from the same commit, compiler and shared Cargo.lock, with the original release profile and all unit tests. Only the optional allocator feature differs. The native surface policy is passed by the external test launcher in the child's environment, not hardcoded in the app. A/B and C/D use identical binaries respectively. CI keeps the software-only dependency gate and 64 MiB executable limit. There is no release job.

## Durchführung (Windows)

1. Download and unpack the artifact `WallpaperXar-Full-Memory-Experiment`. Exit the installed app using its tray menu; keep the original exe and settings. Do not run variants concurrently.
2. Open PowerShell in the extracted folder. Run ` .\Xar-Memory-Experiment.ps1 -Mode A ` and follow prompts. Repeat with B, C and D. Start each in a fresh process. For credible results repeat each mode at least three times, alternate order, keep same wallpaper workload, DPI, normal 760x540 window, update-check setting, and monitor configuration.
3. The script makes a separate local copy of original settings for every run and sets only the child APPDATA. Configure close-to-tray in each disposable copy if needed. No reset, autostart changes or update installs on the productive Windows user; use an isolated account/VM for those. Actual slideshow changes the desktop and uses original images read-only. No settings files need to be uploaded.
4. Each phase has a 30-second settle period, then five external samples at two-second intervals. GUI, TRAY, TRAY_REPEAT (10 cycles), REOPEN, TRAY_FINAL. Exit normally. If a variant fails, record the phase and symptom, preserve incomplete CSV and skip further runs of that variant until analysed. If counters fail, use VMMap CSVs per phase. Upload only memory.csv files, not the local appdata directories. For visual errors record video.
5. Native functional checks: tray open from icon and menu, second launch, start/stop, real wallpaper timing while hidden, folder picker and cancel, interval input, both languages, modal dialogs, resize, maximize/restore, DPI/multi-monitor, no partial redraw, normal exit and start-hidden. Existing native updater/rollback, startup and reset audits remain mandatory in a disposable Windows profile before any adoption. Use same workload and window geometry; run a longer soak for promising modes.

## Decision gate

Compare per-phase medians and ranges; compare B−A (surface), C−A (allocator), D−C (surface with allocator), D−B (allocator with surface), D−A (combined). Judge sustained private working set AND private commit; total working set and CPU are additional context. Require >=2 MiB lower sustained private working set from same-run baseline, corroborating reduction in private commit (not just moved pages), no repeat-cycle drift, near-zero idle CPU and no visual, functional or updater regressions. A candidate saving less is rejected unless the owner explicitly revises the threshold. No adoption on estimates or one snapshot. All variants may fail or use more memory; preserve baseline. Any winning change must be independently reviewed for maintenance burden; the experimental flag is not an approved production solution. Only document validated results for project leadership after product acceptance; no other repository modifications.
