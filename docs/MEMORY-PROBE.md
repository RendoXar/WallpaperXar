# Isolated memory lifecycle probe — not a release

Baseline: published WallpaperXar 0.5.6. No change to production main, normal application code, update protocol, dependencies' versions or version number.

Run the existing Windows build manually on this branch with draft_release unchecked. Download the Windows-x64 artifact into an isolated folder; never replace the installed executable with this diagnostic build. From PowerShell in that folder run:

```powershell
Start-Process -FilePath ".\WallpaperXar.exe" -ArgumentList "--xar-memory-probe" -Wait
```

The same process samples total working set, private working set (if supported by Windows), private commit and machine-normalized CPU every two seconds. A real slideshow worker with no assignments runs throughout. There is no tray, settings load/save, updater or image modification. A representative GUI uses the current theme and OpenGL integration, not the full production app. Six 30-second phases: no GUI; visible; hidden; renderer/window closed; reopened; closed again. Compare medians of the last 10 seconds per phase and the two closed phases. Exclude transition and complete. A missing complete row or measurement_error is not a successful run. If it hangs, end only the diagnostic process in Task Manager; never kill by image name. CSV is created next to the executable; no automatic transfer. Existing productive app can be closed for a clean comparison.

Acceptance: measurable private working set and commit reduction after full renderer teardown; no sustained CPU regression; second window starts successfully and closes; no rising closed-phase memory beyond ordinary measurement variability. The probe does not establish full native tray integration or production compatibility; those require a separate implementation if the experiment succeeds. The existing eframe root-window hidden path retains graphics state; run_and_return uses an on-demand event loop and destroys the painter on exit, while the thread-local event loop and driver caches may remain.

No release, no new scheduled workflow, no published artifact. Do not merge this diagnostic branch into main.
