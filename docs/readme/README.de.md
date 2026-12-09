# QuickSpace

[English](README.en.md) · [普通话](README.cmn.md) · [हिन्दी](README.hi.md) · [Español](README.es.md) · [العربية الفصحى](README.ar.md) · [Français](README.fr.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md) · [اردو](README.ur.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [Naijá](README.pcm.md) · [مصرى](README.arz.md)

Mit QuickSpace öffnen Sie häufig genutzte Ordner, Programme und Websites in Windows 11 x64 über ein einziges Fenster.

- Rufen Sie QuickSpace mit `Ctrl+Alt+Space` auf und suchen Sie nach Name, Pfad oder Kategorie.
- Gruppieren Sie Verknüpfungen nach Aufgabe. An Farben und Symbolen erkennen Sie die passende Karte auf einen Blick.

![Leeres QuickSpace-Fenster mit Schaltfläche zum Hinzufügen des ersten Ordners](../screenshots/demo-1.jpg)

![QuickSpace mit Kategorien und vier Verknüpfungskarten](../screenshots/demo-2.jpg)

README zuletzt aktualisiert am 9. Dezember 2026.

## Installation unter Windows 11 x64

1. Starten Sie [QuickSpace_1.2.0_x64-setup.exe](../../src-tauri/target/release/bundle/nsis/QuickSpace_1.2.0_x64-setup.exe). Der Assistent installiert die Anwendung für den aktuellen Benutzer. Das Paket enthält das Offlineinstallationsprogramm für Microsoft Edge WebView2 Runtime. QuickSpace ist nicht digital signiert. Wählen Sie auf der ersten Seite des Installationsprogramms eine von 15 Sprachen. Englisch ist voreingestellt. Die Sprache lässt sich später in den Einstellungen ändern.
2. Öffnen Sie QuickSpace über das Startmenü und wählen Sie, ob es mit Windows starten soll. Klicken Sie auf „Ordner hinzufügen“, wählen Sie ein Verzeichnis und speichern Sie die Karte. Später lässt sich das Fenster mit `Ctrl+Alt+Space` aufrufen.
3. Zum Deinstallieren wählen Sie im Infobereich „Beenden“ und öffnen Einstellungen → Apps → Installierte Apps → QuickSpace → Deinstallieren. Ob auch die Benutzerdaten entfernt werden, lässt sich gesondert wählen. Exportieren Sie die Sammlung als JSON, wenn Sie sie übertragen möchten.

## Lokale Daten

Beim ersten Start legt QuickSpace unter `%LOCALAPPDATA%\app.quickspace.launcher\config.json` eine leere Konfiguration an. Daneben enthält `config.backup.json` den letzten gültigen Stand vor einer Änderung. Bei einer beschädigten Hauptdatei sichert QuickSpace deren ursprüngliche Bytes unter `config.corrupt-<UUID>.json` und stellt die gültige Kopie wieder her. Fehlt eine gültige Sicherung oder wird die Schemaversion nicht unterstützt, erscheint eine Fehlermeldung.

## Bedienung

Beim Anlegen eines Ordners oder einer Verknüpfung stehen ein Symbolraster und 24 Farbfelder zur Auswahl. Kategorien verwenden dieselben Farben. Um beim Umbenennen eine frühere benutzerdefinierte Farbe zu behalten, wählen Sie kein Farbfeld aus.

„Verknüpfung hinzufügen“ neben „Ordner hinzufügen“ akzeptiert einen Programmpfad oder eine Webadresse. Klicken Sie auf „EXE auswählen…“ oder geben Sie einen Link mit `https://` oder `http://` ein. Benennen und speichern Sie die Karte. Ein Klick startet das Programm oder öffnet die Website im Standardbrowser.

- „Favoriten“ und „Zuletzt geöffnet“ sind anfangs ausgeblendet. Unter Einstellungen → Daten zeigt „Favoritenreiter anzeigen“ die per Kontextmenü markierten Karten. „Öffnungsverlauf speichern“ aktiviert unabhängig davon den Reiter mit den zehn zuletzt geöffneten Verknüpfungen. Beim Ausblenden bleiben Markierungen und Verlauf erhalten. Eine eigene Schaltfläche löscht den Verlauf.
- Über das Zahnrad oder `Ctrl+,` wählen Sie die Kartenansicht. Die Liste zeigt den vollständigen Pfad, die Kompaktansicht den Namen neben dem Symbol. Die Auswahl bleibt nach dem Neustart erhalten. Unerreichbare Ordner tragen den Hinweis „Nicht verfügbar“.
- `Ctrl+F` aktiviert die Suche, `Ctrl+N` öffnet das Formular zum Hinzufügen und `Ctrl+1` bis `Ctrl+9` wählen Reiter von links nach rechts. Drücken Sie im Suchfeld ↓, um einen Treffer auszuwählen. Die Pfeiltasten wechseln zwischen Karten, Enter öffnet die Auswahl und Tab wechselt zum nächsten Bedienelement.
- Über „Kategorien verwalten“ oben können Sie Namen und Farben festlegen oder bearbeiten. Ziehen Sie am linken Griff, um Kategorien umzusortieren. Beim Löschen einer Kategorie bleiben ihre Karten unter „Alle“ erhalten.
- Klicken Sie auf „Ordner hinzufügen“. Fügen Sie den Pfad ein, klicken Sie auf „Ordner auswählen…“ oder ziehen Sie das Verzeichnis aus dem Explorer ins Fenster. Prüfen Sie Name, Kategorie, Symbol und Farbe und speichern Sie. Doppelte oder unerreichbare Pfade erfordern eine zusätzliche Bestätigung.
- Ein Klick auf die Karte öffnet den Ordner. Per Rechtsklick können Sie den Pfad kopieren, die Karte bearbeiten, die Kategorie wechseln oder die Verknüpfung löschen. Der Ordnerinhalt auf dem Datenträger bleibt erhalten.
- Ziehen Sie eine Karte an die gewünschte Position. In einem Kategoriereiter ändert sich nur die Reihenfolge seiner Karten. Leeren Sie vor dem Sortieren das Suchfeld.
- `Ctrl+Alt+Space` oder ein Klick auf das QuickSpace-Symbol im Infobereich blendet das Fenster ein oder aus. Windows kann das Symbol unter den ausgeblendeten Symbolen ablegen.
- Kann Windows die Tastenkombination nicht registrieren, klicken Sie unten auf „Tastenkombination ändern“. Legen Sie etwa `Ctrl+Alt+F8` fest oder stellen Sie `Ctrl+Alt+Space` wieder her. Eine funktionierende Kombination bleibt gespeichert.
- Die Pfeilschaltfläche, Esc und der Schließen-Befehl blenden das Fenster aus. Ein erneuter EXE-Start zeigt die laufende Instanz. Zum Beenden wählen Sie „Beenden“ im Kontextmenü des Symbols.

## Einstellungen und Datenübertragung

Beim ersten Start können Sie den Autostart mit Windows aktivieren. Später ändern Sie ihn unter „Allgemein“ oder im Kontextmenü des Infobereichs. Bei aktiviertem verborgenem Start erscheint nach dem ersten Start nur das Symbol. Tastenkombination, Symbol oder erneuter EXE-Start öffnen das Fenster.

Unter „Darstellung“ stellen Sie Thema, Kartenansicht, Breite, maximale Höhe, Position und Deckkraft des Hintergrunds ein. „Allgemein“ regelt außerdem das Ausblenden, die Wiederherstellung des Reiters und die Bestätigung beim Löschen von Verknüpfungen.

Unter „Daten“ können Sie JSON exportieren, den Konfigurationsordner öffnen, eine Datei importieren oder die Einstellungen zurücksetzen. Vor der Importbestätigung prüft QuickSpace die Datei, erstellt eine Sicherung und zeigt die Anzahl der Kategorien und Verknüpfungen sowie den künftigen Autostartstatus. Beim Zurücksetzen bleiben Sammlung und Verlauf erhalten.

Wählen Sie unter Einstellungen → Daten „Sammlung leeren…“ und bestätigen Sie. QuickSpace speichert zuerst einen vollständigen JSON-Export im Unterordner `exports` des Konfigurationsordners und entfernt dann Karten und Kategorien. Schlägt der Export fehl, bleibt die Sammlung erhalten. Über „JSON importieren…“ können Sie sie wiederherstellen.

## Entwicklungsumgebung einrichten

1. Installieren Sie Node.js 24 LTS mit npm oder eine Version, die `engines.node` in `package.json` erfüllt. Prüfen Sie `node --version` im selben Terminal, in dem Sie später bauen.
2. Installieren Sie Microsoft C++ Build Tools mit „Desktopentwicklung mit C++“, MSVC x64/x86 und dem Windows SDK. Prüfen Sie, ob Microsoft Edge WebView2 Runtime installiert ist.
3. Installieren Sie über rustup eine stabile Rust-Version ab 1.94 und wählen Sie `stable-x86_64-pc-windows-msvc`. `rustc -Vv` und `cargo -V` müssen in PowerShell funktionieren. [Tauri-Voraussetzungen für Windows](https://v2.tauri.app/start/prerequisites/).
4. Installieren Sie im Projektstamm die Abhängigkeiten und prüfen Sie die Umgebung.

```powershell
npm.cmd ci
npm.cmd run tauri -- info
```

Der erste Download der Werkzeuge und Pakete erfordert Internetzugang. Oberfläche und Symbole sind in der Anwendung enthalten.

## Entwicklungsstart

```powershell
npm.cmd run tauri -- dev
```

Tauri startet Vite auf `127.0.0.1:1420` und öffnet ein natives Fenster. Geben Sie einen belegten Port vor dem Start frei. Für reine HTML- und CSS-Arbeiten führen Sie `npm.cmd run dev` aus und öffnen die angezeigte lokale Adresse. Innerhalb der Anwendung lässt sich die Version per IPC auslesen.

## Build erstellen

```powershell
npm.cmd run build
npm.cmd run tauri -- build --no-bundle
```

Der erste Befehl prüft den Frontend-Build in `dist/`. Der zweite bettet die Ressourcen ein und erzeugt mit x64 MSVC die Datei `src-tauri/target/release/quickspace.exe`. Zum Ausführen genügen Windows 11 x64 und WebView2.

Mit `npm.cmd run tauri -- build --bundles nsis` erstellen Sie das Installationsprogramm. Beim ersten Durchlauf lädt Tauri NSIS und das WebView2-Offlinepaket herunter. Das Ergebnis liegt in `src-tauri/target/release/bundle/nsis/`. [Tauri-Dokumentation zur Verteilung unter Windows](https://v2.tauri.app/distribute/windows-installer/).

<a id="support"></a>

## Den Autor unterstützen

Wenn QuickSpace Ihnen Zeit spart, können Sie die Entwicklung mit einer freiwilligen Spende unterstützen. Vielen Dank!

Wählen Sie für USDT in Ihrer Wallet dasselbe Netzwerk wie in der Zeile der Empfangsadresse.

| Währung | Netzwerk | Empfangsadresse |
|---|---|---|
| USDT | TON | `UQAPT3mmPg193faFVScymcMPNTx5CLhYv63y1b8TnhgLQe54` |
| USDT | Tron (TRC-20) | `TRTkLwjxXET66bApx7ncnsBqMDtgvsR3Eh` |
| USDT | Ethereum (ERC-20) | `0xbC3C33CeA120F0Cb181fB4700C88a79e8aAA8BD9` |
| USDT | Solana | `AnySNuzgcweAEnkvpZTwrbJVh1h1xArejkpPotefeS9F` |
| BTC | Bitcoin | `bc1qq4lfzz2ndj642l4q5rmcxx6cs6f8vkpfv3upcy` |

## Dokumentation

QuickSpace steht unter der MIT-Lizenz. Sie erlaubt Nutzung, Änderung und Weitergabe, auch zu kommerziellen Zwecken. Bewahren Sie den Urheberrechtsvermerk und den Lizenztext in Kopien oder wesentlichen Teilen der Software. Für Drittkomponenten gelten die Bedingungen ihrer Rechteinhaber. [Vollständige QuickSpace-Lizenz](../../LICENSE.txt).

- [Projektspezifikation](../../translations/SPEC.de.md) und [Kopie in der Dokumentation](../translations/SPEC.de.md).
- [Architektur und Zuständigkeiten](../translations/ARCHITECTURE.de.md).
- [Etappen, Aufgaben und Abnahmekriterien](../translations/ROADMAP.de.md).
- [Testszenarien, Umgebung und tatsächliche Ergebnisse](../translations/TESTING.de.md).
- [Änderungsprotokoll](../../translations/CHANGELOG.de.md) und [Entwicklungsanleitung](../../translations/AGENTS.de.md).
