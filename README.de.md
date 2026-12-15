<div align="center">

<img src="assets/readme-banner.svg" alt="WallpaperXar — by RendoXar" width="100%">

**Unabhängige Wallpaper-Diashows für jeden Monitor.**

**Verfügbar** · Windows x64 · Rust · GPL-3.0-only

[Downloads](https://github.com/RendoXar/WallpaperXar/releases/latest) · [Quellcode](https://github.com/RendoXar/WallpaperXar) · [Fehler melden](https://github.com/RendoXar/WallpaperXar/issues) · [Xar-Familie](https://github.com/RendoXar#02--xar-utility-family)

[English](README.md) · [Deutsch](README.de.md)

</div>

<img src="https://raw.githubusercontent.com/RendoXar/RendoXar/cc385fab7f50333fc9a7cc13e6bb49c7e1f57584/assets/section-divider.svg" alt="" width="100%">

<a name="überblick"></a>

## 01 / Überblick

WallpaperXar ist ein portables Windows-Werkzeug für Desktophintergrund-Diashows auf mehreren Monitoren. Jeder Bildschirm kann einen eigenen Bilderordner und ein eigenes Wechselintervall erhalten. Die Diashow läuft auch im Infobereich weiter.

Die Oberfläche folgt dem XAR DESIGN MASTER 1.0 mit kompaktem Header und direkter Multi-Monitor-Arbeitsfläche. Nicht ganzzahlige Minuten-/Stundenintervalle werden exakt als M:SS oder H:MM:SS angezeigt; ganze Einheiten und Dezimaleingaben bleiben möglich.

<a name="funktionen"></a>

## 02 / Funktionen

| Bereich | Möglichkeiten |
| --- | --- |
| 🖥️ **Monitore** | Automatische Erkennung, eigener Ordner und Aktiv-Schalter je Monitor |
| ▶️ **Wiedergabe** | Intervalle in Sekunden, Minuten oder Stunden oder Manuell je Monitor; sortierte oder zufällige Reihenfolge |
| 🖼️ **Formate** | JPEG, PNG, BMP und WebP |
| 🎛️ **Bedienung** | Start, Stopp, nächstes Bild, Tray-Menü und optionaler Start im Tray |
| 🚀 **Autostart** | Optional mit Windows starten und Diashow beim Programmstart beginnen |
| ⚙️ **Einstellungen** | Lokale Speicherung, deutsche und englische Oberfläche, ausdrücklicher Reset |

Die Diashow läuft unabhängig vom sichtbaren Fenster. WallpaperXar übergibt die Bilder direkt an die Windows-Hintergrundschnittstelle und behält die vorhandene Windows-Bildpositionierung bei. Die direkte WebP-Wiedergabe wurde auf dem ersten Windows-11-Testsystem bestätigt; auf Systemen ohne native WebP-Hintergrundunterstützung kann PNG oder JPEG erforderlich sein.

<img src="https://raw.githubusercontent.com/RendoXar/RendoXar/cc385fab7f50333fc9a7cc13e6bb49c7e1f57584/assets/section-divider.svg" alt="" width="100%">

<a name="download-und-bedienung"></a>

## 03 / Download und Bedienung

1. Windows-x64-ZIP aus dem [aktuellen Release](https://github.com/RendoXar/WallpaperXar/releases/latest) herunterladen.
2. ZIP mit der veröffentlichten SHA-256-Prüfsumme vergleichen, an einem dauerhaften Ort entpacken und `WallpaperXar.exe` starten.
3. Bilderordner und Intervall für jeden aktiven Monitor festlegen oder Manuell wählen, um den Hintergrund bis zum ausdrücklichen nächsten Bildwechsel beizubehalten. Das bisherige Intervall bleibt gespeichert.
4. Diashow über den Schalter im Footer starten. Autostart und Tray-Optionen nach Bedarf aktivieren.

Kein Installer, keine Rust-Installation und keine separate Laufzeitumgebung erforderlich. Die EXE ist nicht digital signiert; Windows kann deshalb eine Sicherheitswarnung anzeigen. Nur Software aus vertrauenswürdigen Quellen ausführen.

Prüfsumme mit PowerShell ermitteln:

```powershell
Get-FileHash -LiteralPath '.\YOUR-DOWNLOADED-FILE.zip' -Algorithm SHA256
```

`YOUR-DOWNLOADED-FILE.zip` durch den tatsächlichen Namen der heruntergeladenen ZIP ersetzen.

<a name="tray-und-windows-autostart"></a>

## 04 / Tray und Windows-Autostart

Über das Tray-Menü lässt sich das Fenster öffnen, die Wiedergabe starten oder stoppen und das Programm vollständig beenden. Ist die entsprechende Einstellung aktiv, wird das Fenster beim Schließen ausgeblendet.

Der Windows-Autostart ist freiwillig. WallpaperXar legt eine Verknüpfung im Autostartordner des aktuellen Benutzers an, keinen Windows-Dienst und keinen anwendungseigenen Registry-Eintrag. Vor dem Verschieben oder Löschen der EXE den Autostart deaktivieren und bei Bedarf am neuen Ort erneut aktivieren. Der Einstellungsreset entfernt auch die eigene Autostartverknüpfung.

<a name="aktualisierungen"></a>

## 05 / Aktualisierungen

Über das **Zahnrad (Einstellungen)** im Footer öffnen: Allgemein enthält Sprache, Autostart und Tray-Verhalten; Updates enthält optionale Updateprüfungen; Wartung enthält den bestätigungspflichtigen Reset. Änderungen werden automatisch gespeichert. Nach veröffentlichten Releases suchen, die neue EXE herunterladen und prüfen, dann die Installation ausdrücklich starten. WallpaperXar wird für den Austausch vollständig beendet; Monitoreinstellungen und Autostartverknüpfung bleiben erhalten. Die Diashow startet entsprechend den gespeicherten Startoptionen. Standarddateiname und beschreibbarer Programmordner sind erforderlich. Ein temporärer Helfer behält eine Wiederherstellungskopie bis zum bestätigten Start. Bei Updates, die diese Version startet, führen Startfehler, vorzeitiges Prozessende oder eine nach 40 Sekunden fehlende Startbestätigung zur automatischen Wiederherstellung. Falls nötig, wird ausschließlich der gestartete Ersatzprozess beendet; die Sicherung bleibt bis zur Startbestätigung der wiederhergestellten Anwendung erhalten. Kann die Wiederherstellung nicht bestätigt werden, den Sicherungsordner für die manuelle Wiederherstellung behalten. Bekannte temporäre Dateien werden nach bestätigtem Erfolg oder Rollback bereinigt; bei Unterbrechungen können Reste verbleiben. Das erste Update von einer älteren Version verwendet noch deren Helfer. Unsignierte Releases werden über HTTPS und SHA-256 geprüft, nicht über eine Herausgebersignatur.

<a name="lokale-daten-und-datenschutz"></a>

## 06 / Lokale Daten und Datenschutz

Einstellungen werden unter `%APPDATA%\RendoXar\WallpaperXar\settings.json` gespeichert. Der Wiedergabestatus bleibt im Arbeitsspeicher. WallpaperXar verändert die Originalbilder nicht absichtlich und erstellt keinen dauerhaften eigenen Wallpaper-Cache. Windows kann selbst Hintergrundbilddateien verwalten.

Keine Benutzerkonten, Telemetrie, Cloud-Verarbeitung oder permanenten Protokolle. Optionale Updateprüfungen kontaktieren GitHub; Bilder werden nicht übertragen. Siehe [Xar Clean Storage Standard](https://github.com/RendoXar/WallpaperXar/blob/main/docs/XAR-CLEAN-STORAGE.md).

<img src="https://raw.githubusercontent.com/RendoXar/RendoXar/cc385fab7f50333fc9a7cc13e6bb49c7e1f57584/assets/section-divider.svg" alt="" width="100%">

<a name="aus-dem-quellcode-bauen"></a>

## 07 / Aus dem Quellcode bauen

Voraussetzungen: Rust stable mit Windows-MSVC-Toolchain und Visual Studio C++ Build Tools einschließlich Windows SDK.

```powershell
cargo test
cargo build --release
```

Programmdatei: `target/release/wallpaperxar.exe`. Der [Windows-Workflow](https://github.com/RendoXar/WallpaperXar/actions/workflows/windows-build.yml) führt Tests aus, baut die EXE und erstellt bei Änderungen der Versionsdatei auf Main automatisch einen Release-Entwurf. Manuelle Builds bleiben möglich, die Veröffentlichung erfolgt ausdrücklich.

Entwickelt mit Rust, Slint mit Software-Rendering, windows-rs und tray-icon. Versionshistorie und Downloads unter [Releases](https://github.com/RendoXar/WallpaperXar/releases).

<a name="lizenz"></a>

## 08 / Lizenz

WallpaperXar ist freie Open-Source-Software unter der [GNU General Public License v3.0 only](LICENSE).

<img src="https://raw.githubusercontent.com/RendoXar/RendoXar/cc385fab7f50333fc9a7cc13e6bb49c7e1f57584/assets/section-divider.svg" alt="" width="100%">

<div align="center">

**Xar utility family · by RendoXar**

**Professional Software. Unprofessional Developers.**

*Compact. Consistent. Focused.*

Eigenständig. Lokal. Auf das Wesentliche konzentriert.

<img src="https://raw.githubusercontent.com/RendoXar/RendoXar/cc385fab7f50333fc9a7cc13e6bb49c7e1f57584/assets/section-divider.svg" alt="" width="66%">

Quality Assurance by **IG Stein.**

[RENDOXAR HQ](https://rendoxar.de/) · [GitHub](https://github.com/RendoXar)

</div>
