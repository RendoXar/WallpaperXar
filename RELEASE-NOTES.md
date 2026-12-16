# WallpaperXar 0.6.0 — SOFTWARE RENDERING

## Deutsch
- Wechsel von egui/OpenGL zu Slint mit Software-Rendering. Deutlich geringerer beobachteter Speicherbedarf im Ruhezustand; keine künstliche Speicherbereinigung.
- Native Ordnerauswahl in einem kurzlebigen Prozess derselben EXE. Der Hauptprozess bleibt bei einem Fehler des Ordnerdialogs benutzbar.
- Verbesserter Schutz vorhandener Einstellungen bei Lesefehlern und zusätzliche Prüfung der Update-Datei unmittelbar vor dem Austausch.
- Unabhängige Monitorzuweisungen, Intervalle, Tray, Autostart und lokale Einstellungen bleiben erhalten.

## English
- Switch from egui/OpenGL to Slint software rendering, substantially reducing observed idle memory without artificial working-set trimming.
- Native folder selection runs in a short-lived invocation of the same EXE; the main application remains usable if the picker fails.
- Improved protection of existing settings when loading fails, and additional update-file verification immediately before replacement.
- Independent monitor assignments, intervals, tray operation, optional Windows startup and local preferences remain available.

Windows x64, portable, unsigned. The first update from 0.5.6 uses the previously installed updater helper. SHA-256 checksums accompany the release.
