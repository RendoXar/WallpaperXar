# WallpaperXar 0.5.5 — PERFORMANCE & STABILITY

- Update eframe to 0.34.3, which includes the upstream Windows invisible-window event-loop fix (egui #7905).
- Separate background logic from visible UI; keep the event-driven slideshow, startup and tray controls.
- Refine the verified-update action and hide unavailable actions. Preserve explicit installation and recovery safeguards.
- Avoid extra shuffle allocation, constrain download size to the verified offer and trim unused package capacity.
- Fix known float-literal compiler warnings and update existing GitHub Actions to Node 24 versions.
- Preserve the accepted main window and settings design; native CPU and memory measurements remain the acceptance gate.

Windows x64. Unsigned; verify SHA256SUMS.txt. No launcher or installer required.
