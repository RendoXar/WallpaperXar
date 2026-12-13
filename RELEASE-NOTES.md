# WallpaperXar 0.4.0

- Separate native settings window in the footer, including language, startup, tray behavior, local reset and optional update checks.
- Portable self-update from published GitHub releases: SHA-256 verification, explicit installation, full exit instead of hide-to-tray, replacement and restart. Recovery copy retained until startup confirmation.
- Automatic Windows builds and draft releases on Cargo.toml changes on main; publication remains manual.
- Independent slideshow and existing monitor settings retained.

Windows x64. Unsigned; verify SHA256SUMS.txt. No launcher or installer required.
