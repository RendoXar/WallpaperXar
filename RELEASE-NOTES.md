# WallpaperXar 0.2.1

Fix for playback stopping when the window is hidden in the tray. A dedicated in-process slideshow thread owns monitor detection and playback timers, independent of UI repaints. Tray start/stop commands go directly to that thread. No extra process, dependencies or persistent files. The existing EXE icon, Windows wallpaper API, opt-in startup and preferences are retained. Windows desktop retest required.
