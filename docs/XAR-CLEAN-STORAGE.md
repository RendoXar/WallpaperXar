# Xar Clean Storage Standard

Applies to the Xar utility family.

- The portable binary and shipped assets live in the program directory.
- Store only necessary preferences in the per-user RendoXar/<tool>/settings.json directory.
- No persistent previews, thumbnail caches, telemetry, app-created registry entries, background services or permanent logs.
- Temporary files use identifiable app-owned names, are removed on failure, and stale settings temporaries are cleaned on startup.
- Migration must verify the replacement before deleting old settings; never recursively delete user directories.
- Offer an explicit, confirmed local-preferences reset. Do not remove images, exported files or other tools' data.
- Future updater/launcher: verify downloaded packages before replacing binaries, remove completed download packages and obsolete app-owned versions, never touch user documents.
- Unexpected termination can leave temporary or unfinished export files. Do not silently delete user output directories or unknown files.

WallpaperXar stores monitor assignments, intervals, shuffle, language and launch preferences in settings.json. Original wallpapers remain untouched. Slideshow state stays in RAM in one independent playback thread; this is part of the same user process, not a separate service. Optional autostart creates exactly one identified per-user startup shortcut; disable or reset removes only that owned shortcut. No service or installer. Windows itself may maintain its own wallpaper files.

Updates are optional and contact only the public GitHub release endpoints over HTTPS. Verified executable downloads stay in RAM until explicit installation. A unique app-owned staging directory beside the portable executable contains the helper, replacement and recovery copy. Confirmed startup or confirmed rollback allows cleanup. If a replacement fails to launch, exits early or times out, restore from the retained recovery copy after the launched child has exited. Keep the backup until the restored version confirms startup; an unconfirmed recovery, interrupted update or failed cleanup may retain recovery files. Never kill processes by name. Never recursively delete an update directory or unrelated files.
