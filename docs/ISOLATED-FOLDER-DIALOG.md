# Isolated folder dialog — native acceptance

**Status (17 December 2026):** Historical development/acceptance record for the now published 0.6.0. Earlier candidate, pending-release and experiment-only statements below describe their respective stages, not current work orders. See the release closure at the end and [current developer entry](../AGENTS.md).

Reference: Windows build #23, commit `0d8743c`, version 0.6.0 on development/slint. No changes to its branch, slideshow worker, renderer, updater or settings format.

## Evidence (owner's Windows measurement, one PID)
| Phase | Private commit (MiB) | Threads | Handles |
| --- | ---: | ---: | ---: |
| Fresh | 6.20 | 11 | 272 |
| Dialog open | 14.38 | 25 | 885 |
| Cancel + 30s | 13.83 | 16 | 590 |
| Repeated dialogs | 14.07 | 16 | 590 |
| Five manual wallpaper changes + >3min | 13.84 | 11 | 567 |

Working-set figures in the task manager are not equivalent to private commit. The final thread count recovered; a lasting commit/handle increase was observed, not proof of a growing leak. The wallpaper changes did not produce further sustained commit growth in this sequence.

## Scope
- One EXE, temporary child only on folder selection. Child runs the same rfd 0.15.3 picker before UI, settings, singleton and updater handling. Parent HWND is passed and checked against its PID. Anonymous stdin gate prevents opening before assigning child to an unnamed kill-on-close Windows job; anonymous stdout carries the selected UTF-16 path, empty on cancellation. No path files or extra executable.
- Existing one-dialog guard stays active until completion and child wait. Fail closed if helper launch/job assignment fails; no in-process fallback. Parent completion callback uses a generation to reject stale results; no selection on cancel/error. Modal owner restored after abnormal exit. Shutdown closes job and joins waiter. No permanent worker.
- Existing behavior of rfd conflates cancellation and picker errors returning None. Cross-process modality and job compatibility require Windows verification. No working-set trimming.

## Manual test
Use a copy of existing settings in an isolated APPDATA, no reset, autostart changes or updater installation on productive files. Compare same DPI, window, folder and manual mode against build #23.
1. Fresh start: record parent private working set, private commit, threads, handles; idle CPU.
2. Open picker, measure both processes (combined transient cost), cancel; verify child exits and parent remains responsive. Repeat five times; after 30s and 3min record parent counters again. Confirm no second child from repeated clicks.
3. Pick an empty folder and a real folder on different monitors; cancel must preserve old selection. Verify Unicode/spaces, focus, tray restoration, manual wallpaper switches, existing interval and language behavior. Test exit from tray during a picker: child must terminate, no orphan. Test abnormal child termination: parent usable and no settings change. No publication.
4. Accept only if the stable private commit and private working set improve by >=2 MiB or >=25% relative to the reference under the same workload, idle baseline/CPU remain comparable, no accumulating handles/threads or functional regressions, and transient overhead is reasonable. A remaining stable allocation alone is not a leak. Record actual measured results before adopting.

## Quality hardening before 0.6.0
- Build #25 (commit 3d78b93) passed Windows CI (25 tests). First owner test: Task Manager 5.0 MB before, 13.7 MB while picker open, 5.0 MB after. This is observed working-set behavior, not a private-commit or full acceptance result.
- Following review: failed settings load blocks preference mutations and update installation, keeps a visible warning until explicit reset or repaired restart. Saving also checks an existing file for readable valid JSON. Reset reports the actual startup shortcut state on partial failure and completes fallible stale-file cleanup before deleting the settings. Add isolated regression test.
- tray-icon/muda global callbacks are OnceCells, not replaceable; callbacks now use weak references to live tray state, and their target is dropped before native icon destruction. Recheck tray open/start/stop/exit on Windows.
- Updater revalidates the unchanged expected digest, staging paths and streamed executable hash after waiting for the old process, immediately before replacement; this reduces but does not eliminate races against malicious local writers. Previous installed version still supplies the helper.
- Add Windows job-close fixture coverage (five child processes, no actual picker in CI). Native picker cancellation/selection/owner exit/abnormal exit and sustained parent counters remain required. Do not equate fixture tests with 100 real native dialogs.
- Exact Cargo.lock from successful build #25 (662 packages, SHA-256 `17656cb959f76fd860b65b2c97d062c29b36e6c9e8594a4f104d9a2e7950908b`) is committed; Rust 1.100.1 is pinned in rust-toolchain.toml. CI no longer updates stable or regenerates Cargo.lock; metadata, graph, tests and build use --locked. This pins dependency resolution and the Rust compiler, not the entire Windows runner or byte-for-byte output. Verify the next Windows build. Formatting, Clippy, Cargo cache and publisher signing remain separate. No release before full acceptance.

## Build #26 and code-quality review
- CI run 49662151760 / d1ad24d: all 28 tests passed, including invalid preferences and kill-on-close fixture; locked Rust 1.100.1, software-only graph, release executable and portable package passed. No draft or publication.
- Owner reports ordinary folder selection, wallpaper changes and tray controls working. Task Manager: 4.8 MB idle, 8.8 MB with dialog, 4.8 MB after closure. The displayed metric and process grouping were not independently verified; combined transient memory, private commit, handles and parent/child exit tests remain open. No further memory architecture changes planned without evidence.
- Manual quality_review input runs pinned Rustfmt and Clippy on Windows, returns exact formatted Rust sources for review, and produces no executable or release. No CI write permission or automatic commit. Ordinary build remains unchanged. Apply reviewed formatting and actionable warnings in a subsequent bounded commit, then run the ordinary build and native acceptance. Cargo cache remains deferred until the accepted baseline; no new dependencies or allocator changes.

## Code-quality review #28
- Successful manual review run 49666634083 (3433f5d). Rustfmt formatted nine Rust files; Clippy completed with seven unique program warnings and one additional test warning, all targeted style/idiom suggestions. Applied formatted output from CI and these eight corrections: const thread-local initializer, integer divisibility, fixed-size UTF-16 decoding, test initialization. No dependency, renderer, updater protocol, UI or settings-format change.
- Remove temporary review-only dispatch mode and use one ordinary manual experiment build to verify Rustfmt, Clippy with warnings denied, all tests and Windows executable. The extra gate applies only to the experiment branch. No source pushes from CI. Full native resource and update/rollback acceptance still open. No publication.

## Build #29 — measured native results (16 December 2026)
CI [run 49668027713](https://github.com/RendoXar/WallpaperXar/actions/runs/49668027713), commit 7b47247: Rustfmt, Clippy with warnings denied, software-only graph, 28/28 tests and Windows package passed. Duration 9m49s. No draft.

Owner PowerShell samples, same parent PID:
| Sample | Total working set (MiB) | Private commit (MiB) | Threads | Handles |
| --- | ---: | ---: | ---: | ---: |
| 1 | 45.49 | 6.26 | 11 | 279 |
| 2 | 45.53 | 6.26 | 11 | 279 |
| 3 | 45.64 | 6.14 | 7 | 280 |
| 4 | 45.67 | 6.14 | 7 | 280 |
| 5 | 45.82 | 6.14 | 7 | 280 |
| 6 | 45.83 | 6.14 | 7 | 280 |

Samples were supplied in sequence after the requested repeated picker/manual-change test; individual phases were not labeled. No sustained commit growth in these samples. Compared with #23 final private commit (13.84 MiB), #29 final is 7.70 MiB lower (55.6%); handles 567 to 280. Workload equivalence is owner-reported, not a controlled benchmark. Total working set is not private working set. Earlier task-manager readings suggest a lower private working set, but the comparable private-working-set counter was not recorded in this final sequence.

- Separate open-picker observation: two WallpaperXar processes, total working sets 44.93 and 71.79 MiB (sum 116.72 MiB; shared pages may be counted twice), handles 280 and 877 respectively. The larger process is consistent with the temporary picker. Not a combined private-memory measurement.
- Native exit from tray during an open picker: owner confirmed both processes disappear; Get-Process found none. Forced termination of the dialog helper: screenshot shows error feedback and preserved folder assignments; owner confirms main UI remains usable. Reopen is not separately confirmed. Do not repeat the successful exit test.
- Owner reports 6/6 isolated update/rollback scenarios passed for #29, including 0.5.6 -> 0.6.0 helper transition, old-helper failure, invalid executable, early exit, timeout and double failure (test plan). First upgrade attempt failed to start both replacement and restored application while a separately named 0.5.6 process was running; both share the same single-instance mutex. Retry after closing it passed. Test harness should check executable identity rather than only exact process name. No live release/download path or independent per-assertion transcript verified in this run.
- Abnormal picker termination originally displayed an English diagnostic in German UI. Next candidate localizes that specific message and retains the numeric exit code. No picker protocol, lifecycle, renderer, updater or settings-format changes. Raw platform errors remain as technical details.
- Remaining: final candidate build and targeted native language/ordinary picker check, explicit isolated damaged-settings/reset/startup and outstanding UI/monitor checks in SLINT-ACCEPTANCE.md. Resource improvement in private commit is demonstrated; exact matched private-working-set acceptance remains open. Do not claim exhaustive acceptance or publish. Cache experiment follows the accepted baseline.

## Build #30 — bounded practical acceptance
[Run 49675316098](https://github.com/RendoXar/WallpaperXar/actions/runs/49675316098), commit 6e09169: 28/28 tests, Rustfmt, Clippy with warnings denied, locked dependency graph and portable package passed; 11m27s. Owner confirmed normal operation after downloading the candidate. The owner and developer agreed to stop repeating completed acceptance work and defer unobserved special cases rather than expand the matrix indefinitely. No claim that every optional case was performed; see the remaining limits above. No production merge or release. The localized error wording is compiled but not separately reproduced in both languages.

## Development lessons and handoff to project leadership
- Measure the actual cost before changing architecture. Slint software rendering substantially reduced observed idle task-manager memory relative to the egui/GPU baseline (about 53–55 MB versus about 5 MB). Do not equate that display with private commit or claim cross-machine benchmark equivalence.
- Distinguish an increase that remains after the first operation from a continuously growing leak. The Windows native picker was associated with sustained private commit and handles. Temporary same-EXE isolation with a kill-on-close job eliminated the observed sustained increase in the tested sequence. The trade-off is a transient second process and higher combined working set while the dialog is open.
- Keep event-driven idle operation, bounded file selection, no forced working-set trimming, and no allocator replacement without measured benefit. The mimalloc experiment increased commit and was not adopted. The retained low-memory architecture is product-specific, not a mandate to replace other products' UI framework.
- Pin Cargo.lock and Rust toolchain for stable dependency resolution. Retain normal tests, Rustfmt and Clippy; do not confuse static quality or fixture tests with native acceptance. Test the *previous* updater helper when changing the candidate, and use isolated copies. Include version-suffixed executable names in test preflight because the same single-instance mutex applies.
- Batch related implementation and verification. Avoid reopening passed work for cosmetic changes or marginal theoretical improvements. Builds #29 and #30 took 9m49s and 11m27s respectively; repeated cold builds were a substantial development cost.
- Final CI-only experiment: GitHub's built-in cache, actions/cache v6.1.0 pinned to 55cc8345863c7cc4c66a329aec7e433d2d1c52a9, restores registry and debug/release dependency directories under an exact OS/architecture/runner-image/manifest/lock/toolchain key. No broad fallback, no incremental directories, no Cargo credentials or release outputs. Remove the workspace crate artifacts after successful packaging before saving. Save only after successful tests/build, and treat cache failure as non-blocking. All existing locked build and quality gates remain. No paid service or quota increase, no automatic dispatch.
- The first manual cache-enabled run can populate the cache; a later ordinary run with the same key can measure actual restore, compile, save and total durations. A cold run is not evidence of speedup. Do not schedule benchmark loops or claim a speedup before a real cache hit. If cache restore/save is slower overall or quota/compatibility causes trouble, remove the cache rather than complicate the workflow.

## Cache verification — completed (16 December 2026)
[Build #31, commit 53bc124, attempt 1](https://github.com/RendoXar/WallpaperXar/actions/runs/49678696453/attempts/1): 13m53s, cold cache miss, successful cache save after successful packaging and 28/28 tests.
[Same commit, attempt 2](https://github.com/RendoXar/WallpaperXar/actions/runs/49678696453/attempts/2): exact cache hit, 2m53s total, all quality gates and 28/28 tests passed, package uploaded, draft skipped. Cache archive 1,314,798,519 bytes (1.315 GB / 1.224 GiB). Restore about 68s; Clippy dev profile 11.40s, test profile 18.60s, release profile 30.84s. Cache save skipped on hit.
Against cold uncached build #30 (11m27s), observed time saving is 8m34s (74.8%, 3.97x speedup); against the identical-commit first attempt including cache population, 11m00s (79.2%). This is one observed warm run, not a guaranteed duration. A changed runner image, dependency graph or cache eviction can require a cold build. Cache is scoped to the manual experiment branch; adopting it on other branches/products requires deliberate review, not assumed reuse.
Practical acceptance, CI optimization and lessons capture complete. No additional build for documentation alone. Owner release/branch adoption decision remains outstanding; main and development/slint unchanged. Project leadership receives this evidence for product-specific evaluation.

## Release closure — 17 December 2026
- The owner approved release adoption. [v0.6.0](https://github.com/RendoXar/WallpaperXar/releases/tag/v0.6.0) is published, not a draft, since 16 December 2026 at 00:40 UTC. Release tag and CI target `607cd13fbdade6b542cae3cb64e0b1c7ab7a70a1` match; the executable, portable ZIP and SHA256SUMS.txt are present.
- [Release CI #32](https://github.com/RendoXar/WallpaperXar/actions/runs/49682442916) passed all 28 tests, Rustfmt, Clippy, locked software-only graph, packaging and draft creation. The main branch cache missed on its first run and saved successfully; total workflow 17m15s including release preparation. The 2m53s warm result above is from the experiment branch, not main.
- Main snapshot `98cf2dfe4e566bc3207a53f8a8b846e8e0ffad6c` differs from the release commit only in README.md and README.de.md. No application change or renewed native test is implied.
- The bounded native acceptance above and its documented limitations remain unchanged. Release availability is separate evidence. The shared [XAR DESIGN MASTER 1.1](https://github.com/RendoXar/RendoXar/blob/main/docs/XAR-SEAMLESS-UI.md) now uses the published WallpaperXar UI as a product-specific reference; no additional design or QA task follows.
