# Geschichte der Veränderungen

[English](CHANGELOG.en.md) · [普通话](CHANGELOG.cmn.md) · [हिन्दी](CHANGELOG.hi.md) · [Español](CHANGELOG.es.md) · [العربية الفصحى](CHANGELOG.ar.md) · [Français](CHANGELOG.fr.md) · [বাংলা](CHANGELOG.bn.md) · [Português](CHANGELOG.pt.md) · [Bahasa Indonesia](CHANGELOG.id.md) · [اردو](CHANGELOG.ur.md) · [Русский](CHANGELOG.ru.md) · [Deutsch](CHANGELOG.de.md) · [日本語](CHANGELOG.ja.md) · [Naijá](CHANGELOG.pcm.md) · [مصرى](CHANGELOG.arz.md)

[QuickSpace README](../docs/readme/README.de.md)

## 1.2.0 · 2026-12-09

Wählen Sie auf der ersten Seite des Installationsprogramms eine von 15 Sprachen. Englisch ist voreingestellt. Die Sprache lässt sich später in den Einstellungen ändern.

## Sammlung leeren

- Wählen Sie unter Einstellungen → Daten „Sammlung leeren…“ und bestätigen Sie. QuickSpace speichert zuerst einen vollständigen JSON-Export im Unterordner `exports` des Konfigurationsordners und entfernt dann Karten und Kategorien. Schlägt der Export fehl, bleibt die Sammlung erhalten. Über „JSON importieren…“ können Sie sie wiederherstellen.

## 1.1.3

- Kategorieregisterkarten werden entlang der Fensterbreite in die nächsten Zeilen verschoben. Wenn die maximale Höhe erreicht ist, scrollt die Liste zusammen mit den Karten vertikal.
## 1.1.2

- In Formularen für Ordner und Verknüpfungen sind alle 20 Symbole gleichzeitig sichtbar. Das ausgewählte Symbol und die ausgewählte Farbe werden in der Vorschau angezeigt. Karten und Kategorien verwenden einen einzigen Satz von 24 vorgefertigten Farben.
## 1.1.1

- Durch Klicken mit der rechten Maustaste auf die Hintergrund- und Launcher-Schaltflächen wird das Browsermenü nicht mehr geöffnet. Auf Karten ist ein Aktionsmenü mit einer Verknüpfung verfügbar, und in Textfeldern stehen Standardbearbeitungsbefehle zur Verfügung.

## 1.1.0

- Neben dem Hinzufügen eines Ordners gibt es jetzt eine Schaltfläche „Verknüpfung hinzufügen“ für lokale Windows-Programme und Websites. Diese Karten unterstützen Kategorien, Favoriten, Verlauf und Sammlungsübertragung über JSON.
## 1.0.2

- Im Bereich „Daten“ können Sie den Reiter „Favoriten“ separat aktivieren. Im neuen Profil sind beide Systemregisterkarten ausgeblendet und der Öffnungsverlauf deaktiviert. Beim Aktualisieren wird die gespeicherte Verlaufseinstellung verwendet.

## 1.0.1

- Die Schaltfläche „Ordner im Explorer öffnen“ und der zugehörige einmalige Befehl zum Öffnen eines Verzeichnisses wurden aus dem oberen Bereich entfernt.
## 1.0.0 – 8. Dezember 2026

### Schritt 8: Für die Verteilung erstellen

- Getestet wurden native Windows-Skalierungen von 100 %, 125 %, 150 % und 200 % auf einem physischen Monitor. Das Fenster behält seine Position in der Mitte des Arbeitsbereichs, Suche und Einstellungen sind in allen vier Maßstäben verfügbar.
- Ein russischsprachiges NSIS-Installationsprogramm für Windows x64 mit einem eigenständigen WebView2-Paket wurde kompiliert. Installations-, Entfernungs- und Montageanweisungen hinzugefügt.
- Das Durchsuchen und Wechseln der Registerkarten in großen Sammlungen wurde beschleunigt. Suchzeichenfolgen werden vorbereitet, wenn die Konfiguration geladen wird, und Karten verwenden ihre DOM-Knoten wieder.
- Start mit veralteter Registrierung der WebView2-Systemumgebung behoben. Autorun verarbeitet ein sauberes Windows-Profil korrekt und registriert sich für den aktuellen Benutzer. Wenn Sie eine Anwendung deinstallieren, löscht Windows den Startbefehl.

### Stufe 7. Einstellungen und Integration mit Windows

- Es wurden fünf Einstellungsabschnitte hinzugefügt. Das Thema, die Fenstergeometrie, die Hintergrundopazität, das Öffnungs- und Fokusverhalten, die letzte Registerkarte und die globale Kombination bleiben erhalten. Bei einem Registrierungskonflikt funktioniert die bisherige Kombination weiterhin.
- Beim ersten Start werden Sie aufgefordert, Autorun zu aktivieren. Von der Taskleiste aus können Sie das Hinzufügen-Formular öffnen, zu den Einstellungen gehen und den Start mit Windows verbinden.
- Für den Export und Import werden Systemdialoge verwendet. Vor dem Austausch prüft die Anwendung die Daten und erstellt eine Sicherungskopie. Durch das Zurücksetzen der Einstellungen werden Kategorien, Karten und Verlauf gespeichert.

### Stufe 6. Favoriten, Verlauf und Navigation

- Die Registerkarten „Favoriten“ und „Zuletzt verwendet“ wurden hinzugefügt. Der Verlauf speichert bis zu zehn erfolgreich geöffnete Verknüpfungen. Sie können die Aufzeichnung deaktivieren und den gespeicherten Verlauf löschen.
- In den Einstellungen stehen Kachel, Kompaktmodus und Liste mit Pfaden zur Verfügung. Der Anzeigemodus wird nach dem Start wiederhergestellt.
- Sichtbare Karten erhalten nach einer Hintergrundüberprüfung eine Nichtverfügbarkeitsanzeige. Pfeile bewegen den Fokus um das eigentliche Raster herum, lokale Verknüpfungen öffnen die Suche, Kategorien, fügen Formulare und Einstellungen hinzu.

### Stufe 5. Kartenverwaltung

- Fügen Sie eine Verknüpfung aus dem Systemdialog hinzu, indem Sie den eingegebenen Pfad verwenden und ihn aus dem Explorer ziehen. Das Formular bietet einen Ordnernamen, eine Kategorieauswahl, 20 Symbole, eine Palette und eine benutzerdefinierte Farbe mit Vorschau.
- Über das Kontextmenü können Sie ein Verzeichnis öffnen, einen Pfad kopieren, eine Karte ändern, sie in eine Kategorie verschieben oder eine Verknüpfung löschen. Das Repository unterscheidet zwischen einem doppelten Pfad, einem unzugänglichen Verzeichnis und einer regulären Datei.
- Die Reihenfolge der Karten bleibt nach dem Ziehen erhalten. Beim Sortieren innerhalb einer Kategorie bleiben die Positionen der verbleibenden Karten in der Gesamtsammlung erhalten.

### Stufe 4. Hauptschnittstelle

- Suche nach Ordnername, Pfad und Kategorie, Registerkarten mit Farbbeschriftungen und einem Kartenraster hinzugefügt. Durch das Löschen der Suche wird die ausgewählte Registerkarte wiederhergestellt.
- Im Kategorieneditor können Sie den Namen, die Farbe und die Reihenfolge der Registerkarten ändern. Nach dem Löschen einer Kategorie bleiben deren Verknüpfungen in der Sammlung erhalten.
- Die Karte öffnet das gespeicherte Verzeichnis im Explorer. Wenn der Pfad nicht verfügbar ist, wird im Fenster eine Meldung angezeigt. Die Fensterhöhe passt sich bis zu 600 logischen Pixeln dem Inhalt an und das lange Raster scrollt.

### Stufe 3. Datenmodell

- Modelle von Einstellungen, Kategorien und v1-Schemakarten hinzugefügt, die UUID, Verbindungen, Reihenfolge und Werte überprüfen. Das Laden gespeicherter Karten erfordert keinen Zugriff auf die in ihren Pfaden angegebenen Laufwerke und Netzwerkordner.
- Beim Start liest die Schnittstelle die Konfiguration über Rust. Für die nächste Stufe wurde ein typisierter Befehl zur Kategorieerstellung hinzugefügt.
- Der JSON-Eintrag verwendet eine temporäre Datei, eine atomare Ersetzung und ein Backup. Bei der Wiederherstellung bleibt das beschädigte Original erhalten.

### Stufe 2. Systemintegration

- Im Arbeitsbereich des aktiven Monitors öffnet sich ein rahmenloses Fenster. Sichtbarkeit der Taskleiste und der globalen Tasten umschalten. Durch einen Neustart wird die vorhandene Instanz aktiviert.
- Wenn Windows die Standardkombination ablehnt, können Sie für die aktuelle Sitzung eine andere auswählen. Eine neue Registrierung geht der Veröffentlichung der vorherigen voraus.
- Der native Auswahldialog öffnet das Verzeichnis im Explorer. Während der Benutzer einen Ordner auswählt, bleibt der Launcher sichtbar. Der Befehl „Beenden“ in der Taskleiste beendet den Vorgang.

### Stufe 1. Initialisierung

- Tauri 2-Basisfenster, russische Startseite in HTML/CSS und Vanilla-JavaScript, lokales Logo und Lucide-Symbol hinzugefügt.
- Konfigurierter Vite-Build, Leseversion von Tauri und separate Sicherheitsrichtlinien für Entwicklung und integriertes Frontend.
- Es wurden eine Architektur, eine Acht-Phasen-Roadmap, Entwicklungsanweisungen und ein Überprüfungsprotokoll erstellt.
- Am 6. Dezember 2026 wurden unter Windows 11 x64 der Start über Tauri Dev, der unabhängige Start der Release-EXE bei ausgeschaltetem Vite, der Empfang der Version über IPC und das regelmäßige Schließen des Fensters getestet.
