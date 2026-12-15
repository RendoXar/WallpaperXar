# Isolated memory lifecycle probe — not a release

Baseline: published WallpaperXar 0.5.6. No change to production main, normal application code, update protocol, dependencies' versions or version number.

Run the existing Windows build manually on this branch with draft_release unchecked. Download the Windows-x64 artifact into an isolated folder; never replace the installed executable with this diagnostic build. From PowerShell in that folder run:

```powershell
Start-Process -FilePath ".\WallpaperXar.exe" -ArgumentList "--xar-memory-probe" -Wait
```

The same process samples total working set, private working set (if supported by Windows), private commit and machine-normalized CPU every two seconds. A real slideshow worker with no assignments runs throughout. There is no tray, settings load/save, updater or image modification. A representative GUI uses the current theme and OpenGL integration, not the full production app. Six 30-second phases: no GUI; visible; hidden; renderer/window closed; reopened; closed again. Compare medians of the last 10 seconds per phase and the two closed phases. Exclude transition and complete. A missing complete row or measurement_error is not a successful run. If it hangs, end only the diagnostic process in Task Manager; never kill by image name. CSV is created next to the executable; no automatic transfer. Existing productive app can be closed for a clean comparison.

Acceptance: measurable private working set and commit reduction after full renderer teardown; no sustained CPU regression; second window starts successfully and closes; no rising closed-phase memory beyond ordinary measurement variability. The probe does not establish full native tray integration or production compatibility; those require a separate implementation if the experiment succeeds. The existing eframe root-window hidden path retains graphics state; run_and_return uses an on-demand event loop and destroys the painter on exit, while the thread-local event loop and driver caches may remain.

No release, no new scheduled workflow, no published artifact. Do not merge this diagnostic branch into main.


## Software renderer comparison

The second experiment adds Slint 1.17.1 (GPL-3.0-compatible option, only on this diagnostic branch) with only the winit software renderer enabled. The representative 760 × 540 UI uses the same palette, two monitor rows and similar controls; it is not an exact pixel match or a production UI port. Both probes share the same playback worker, sampler, timing and phase labels. No mimalloc, working-set trimming, extra resident process, settings writes or graphics driver environment tweaks.

Build this branch once using the existing manually dispatched workflow (draft_release unchecked). Extract the artifact into an isolated folder. Close the production application for the cleanest comparison, and run sequentially in separate processes:

```powershell
Start-Process -FilePath ".\WallpaperXar.exe" -ArgumentList "--xar-memory-probe" -Wait
Start-Process -FilePath ".\WallpaperXar.exe" -ArgumentList "--xar-software-probe" -Wait
```

Each process takes roughly three minutes. Let the windows open, hide and close automatically. Do not run both concurrently. The new CSV filenames are memory-probe-opengl-*.csv and memory-probe-software-*.csv. Compare private working set AND private commit medians of the final 10 s of each phase; check CPU after transitions, successful reopen, and repeated close. An empty private-working-set column means Windows did not support the EX2 counter; use private commit and total WS, not an invented number. CPU and memory targets (tray <10 MiB private WS, open <20 MiB private WS, low idle CPU) remain aspirations, not an established result. Distinguish a real commit reduction from changes in residency. No renderer migration without evidence and a separate approved product delivery.

The old 0.5.6 release and main remain untouched. This comparison intentionally links both GUI libraries in the diagnostic binary but initializes only one in each process; image mapping and common allocator behavior may differ from a future single-renderer production build. The same-build OpenGL control accounts for this to a degree. No paid services, no release, no persistent automation.
