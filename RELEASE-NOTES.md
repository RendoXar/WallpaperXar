# WallpaperXar 0.5.4 — PERFORMANCE UPDATE

- Replace the fixed one-second UI repaint timer with playback state change notifications.
- Skip UI construction while hidden in the tray or minimized, preserving the first startup frame and tray commands.
- Preserve monitor discovery, manual and automatic playback, settings, accepted design and update/recovery behavior.
- Add a regression test for change-only playback notifications. No new dependencies.

Native idle CPU improvement must be confirmed on Windows.

Windows x64. Unsigned; verify SHA256SUMS.txt. No launcher or installer required.
