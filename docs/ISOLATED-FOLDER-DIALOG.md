# Isolated folder dialog — native acceptance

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
