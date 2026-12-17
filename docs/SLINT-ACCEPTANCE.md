# Slint port — acceptance gate

**Status (17 December 2026):** 0.6.0 is published. This document preserves the original candidate gate, historical results and the later bounded owner acceptance. Earlier pending-release and development-branch wording is historical; the current product branch is main. See the release evidence below.

Approved after the isolated renderer comparison. The production candidate is 0.6.0 on development/slint. No release without explicit approval. The diagnostic branch is historical evidence and is not merged. The Slint dependency is pinned to 1.17.1 with the software renderer only. No allocator replacement, trim calls, GPU renderer or parallel GUI framework.

## Build and static gate
Use the existing Windows workflow on development/slint with draft_release disabled. All existing tests must pass. The existing Windows workflow checks the enabled dependency graph for old UI and GPU renderers and enforces the old updater's 64 MiB executable limit. Some optional packages may appear in the generated lockfile; only the selected build graph matters. The Windows build and native acceptance are not implied by the source commit.

## Native gate (isolated Windows profile or VM)
- Stop the original instance first. Preserve a copy of existing settings, use disposable wallpaper files and an isolated user profile for startup/reset/update recovery tests. Never replace the production executable with a candidate before approval.
- Test both languages, 760x540 and 680x420, Windows DPI, monitor refresh/hotplug, multiple independent assignments, folder selection, exact interval entry (whole, decimal, clock notation), mode changes without altering seconds, enable/shuffle/manual/next, empty/error states, start/stop.
- Exercise chrome drag, double-click, minimize, maximize/restore, eight resize edges, keyboard focus, centered settings/reset, scrolling and update notification. Standard Slint widgets have not yet been visually accepted; geometry/icons may require refinement.
- Tray open, click/menu, Start/Stop, close-to-tray, explicit Exit, start hidden, second launch reactivates existing instance. Check idle CPU and private working set/private commit after 30s and repeated open/hide, with active real assignments. Targets <10 MiB private WS in tray, <20 MiB visible, near-zero idle CPU; no artificial trimming. The diagnostic was not a full app.
- Autostart shortcut ownership and reset boundaries, settings migration from 0.5.6, no original file mutation. Test the existing isolated updater audit including old-helper transition, valid start acknowledgement and failed-start rollback. Preserve original recovery files. 
- Keep a single Windows process outside temporary updater helper, no install or extra runtime.

Do not claim the gate passes until the owner has checked the actual Windows build.

## Candidate evidence — 16 December 2026
Build #29 on experiment/isolated-folder-dialog passed static/build gates (28 tests, Rustfmt, Clippy without warnings, software-only graph). Native smoke, repeated resource measurements, picker-owner exit and forced picker termination, and owner-reported 6/6 isolated updater scenarios are recorded in [dialog acceptance](ISOLATED-FOLDER-DIALOG.md). These are not a completed full native matrix. The temporary picker process is an intentional exception to the one-process idle contract. No main/development merge or publication. Remaining checks include exact comparable private working set, language correction on the next build, and the not-yet-confirmed native settings/reset/startup, window and monitor cases above.

## Bounded owner acceptance — build #30
On 16 December 2026 the owner confirmed normal operation of build #30 following the successful build, prior native resource/lifecycle checks and six isolated updater scenarios. The agreed practical test cycle stops here unless a concrete defect appears. Remaining optional/unverified cases (exact matched private working set, every DPI/window/monitor combination, isolated reset/startup and damaged-settings UI, both-language reproduction of the corrected error) are retained as limitations, not silently marked passed. The application source is unchanged by the final cache-only experiment. No release without approval.

## Published release — verified 17 December 2026
[Release v0.6.0](https://github.com/RendoXar/WallpaperXar/releases/tag/v0.6.0), published 16 December 2026 at 00:40 UTC, and [release CI #32](https://github.com/RendoXar/WallpaperXar/actions/runs/49682442916) both target `607cd13fbdade6b542cae3cb64e0b1c7ab7a70a1`. All 28 automated tests, Rustfmt, Clippy with warnings denied, dependency graph and packaging passed. Main snapshot `98cf2df` contains only subsequent public README changes relative to the tag. Owner acceptance remains the bounded candidate evidence above; publication and release CI do not establish the deferred native matrix or a separate complete native release test. No new test mandate. See [dialog acceptance and release closure](ISOLATED-FOLDER-DIALOG.md).
