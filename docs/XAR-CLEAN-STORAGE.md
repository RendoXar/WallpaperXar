# Xar Clean Storage — WallpaperXar

The canonical shared rules are maintained in [RendoXar / Xar Clean Storage Standard](https://github.com/RendoXar/RendoXar/blob/main/docs/XAR-CLEAN-STORAGE.md). The following product-specific constraints remain binding.

WallpaperXar stores monitor assignments, intervals, per-monitor manual mode, shuffle, language and launch preferences in settings.json. Original wallpapers remain untouched. Slideshow state stays in RAM in one independent playback thread; this is part of the same user process, not a separate service. Optional autostart creates exactly one identified per-user startup shortcut; disable or reset removes only that owned shortcut. No service or installer. Windows itself may maintain its own wallpaper files.

See the [shared updater safety contract](https://github.com/RendoXar/RendoXar/blob/main/docs/XAR-UPDATER-STANDARD.md) for staging, verification, rollback and cleanup. The local [updater audit](XAR-UPDATER-AUDIT.md) retains historical evidence.
