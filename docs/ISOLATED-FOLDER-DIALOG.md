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
