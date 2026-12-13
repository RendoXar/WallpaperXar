<div align="center">

<img src="assets/readme-banner.svg" alt="WallpaperXar — Multi-monitor wallpaper slideshows by RendoXar" width="100%">

</div>

# WallpaperXar

Lokale Wallpaper-Diashows pro Monitor. Rust · Windows x64 · GPL-3.0-only.

Prüfstand 0.2.1, noch keine fertige Veröffentlichung. Pro Monitor eigener Ordner, Intervall und Zufallsreihenfolge. Start, Stopp und nächstes Bild. JPG, PNG, BMP und WebP werden berücksichtigt; die direkte WebP-Wiedergabe wurde auf dem ersten Windows-11-Testsystem bestätigt. Andere Windows-Versionen können abweichen.

Portable EXE, keine dauerhaften Bildcaches. Einstellungen unter `%APPDATA%\RendoXar\WallpaperXar\settings.json`. Optionaler Autostart über eine benutzerspezifische Verknüpfung, Tray-Menü, Diashow beim Start und Start im Tray. Die Wiedergabe läuft in einem eigenen Thread auch bei ausgeblendetem Fenster weiter. Über das Tray-Menü lässt sich das Programm vollständig beenden. Autostart vor dem Verschieben oder Löschen der portablen EXE deaktivieren und nach dem Verschieben neu aktivieren. Einstellungsreset entfernt auch die eigene Autostartverknüpfung.

[English](README.md) · [Lizenz](LICENSE) · by RendoXar
