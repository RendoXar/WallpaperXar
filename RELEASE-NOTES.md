# WallpaperXar 0.5.6 — MEMORY OPTIMIZATION

- Copy, verify and compare staged executables using bounded buffers instead of whole-file copies in memory.
- Allocate the bounded update download once and release it after successful staging; preserve the verified in-memory download until installation is approved.
- Select sorted or shuffled wallpapers directly from the directory without retaining a complete file list.
- Add regression coverage for streaming verification, byte-exact recovery copies and selection behavior.
- Keep the 0.5.5 CPU fix, appearance, settings, update consent, startup acknowledgement and recovery contract unchanged.

Native idle memory and post-update process lifetime remain acceptance criteria. The installed previous version supplies the helper for the transition to 0.5.6.

Windows x64. Unsigned; verify SHA256SUMS.txt. No launcher or installer required.
