# Technische Spezifikationen – QuickSpace v1.0

[English](SPEC.en.md) · [普通话](SPEC.cmn.md) · [हिन्दी](SPEC.hi.md) · [Español](SPEC.es.md) · [العربية الفصحى](SPEC.ar.md) · [Français](SPEC.fr.md) · [বাংলা](SPEC.bn.md) · [Português](SPEC.pt.md) · [Bahasa Indonesia](SPEC.id.md) · [اردو](SPEC.ur.md) · [Русский](SPEC.ru.md) · [Deutsch](SPEC.de.md) · [日本語](SPEC.ja.md) · [Naijá](SPEC.pcm.md) · [مصرى](SPEC.arz.md)

[QuickSpace README](../docs/readme/README.de.md)

## 1. Allgemeine Informationen

**Name:** QuickSpace  
**Version:** 1.0.0  
**Produkttyp:** Desktop-Anwendung  
**Betriebssystem:** Windows 11, x64  
**Schnittstellensprache:** Wählen Sie auf der ersten Seite des Installationsprogramms eine von 15 Sprachen. Englisch ist voreingestellt. Die Sprache lässt sich später in den Einstellungen ändern.  
**Lizenz:** MIT. Der vollständige Text befindet sich in der Root-Datei [`LICENSE.txt`](../LICENSE.txt).

QuickSpace ist eine leichte Desktop-Anwendung zum Organisieren und schnellen Zugriff auf lokale Computerordner über einen visuellen Popup-Starter.

Mit der Anwendung können Sie Ordnerkarten erstellen, ihnen beliebige Namen zuweisen, sie in Kategorien verteilen und sie im Standard-Windows-Explorer öffnen.

QuickSpace ist kein Dateimanager und ersetzt nicht den Windows Explorer.

### Grundprinzipien

- Minimalismus.
- Hohe Geschwindigkeit.
- Benutzerfreundlichkeit.
- Moderne Schnittstelle.
- Geringer Ressourcenverbrauch.
- Komplett lokale Arbeit.
- Keine Internetverbindung erforderlich.
- Fehlende Registrierung und Autorisierung.
- Sicherheit der Benutzerdaten.
- Möglichkeit zur weiteren Erweiterung der Funktionalität.

---

## 2. Technologie-Stack

Nutzen Sie folgende Technologien:

| Technologie | Zweck |
|---|---|
| Tauri 2.x | Die Basis einer Desktop-Anwendung |
| Rust | Backend und Interaktion mit Windows |
| HTML5 | Schnittstellen-Markup |
| CSS3 | Interface-Styling |
| Vanilla JavaScript | Client-Logik |
| Vite | Entwicklungsumgebung und Frontend-Build |
| JSON | Lokale Datenspeicherung |
| Lucide Icons | Schnittstellensymbole |
| SortableJS | Elemente per Drag-and-Drop verschieben |
| WebView2 | Anzeige der Benutzeroberfläche unter Windows |

Verwenden Sie aktuelle stabile und kompatible Versionen von Abhängigkeiten.

Nicht verwenden, es sei denn, es ist erforderlich:

- React.
- Vue.
- Angular.
- TypeScript.
- Electron.
- UI-Frameworks.
- CSS-Frameworks.
- Datenbanken.
- Externe Server.
- Cloud-Dienste.
- CDN.

Alle erforderlichen Ressourcen müssen mit der Bewerbung bereitgestellt werden.

Verwenden Sie für die Systemintegration offizielle Tauri 2-Plugins, sofern diese für die Aufgabe geeignet sind.

---

## 3. Hauptanwendungsfall

1. Der Benutzer schaltet den Computer ein.
2. QuickSpace startet automatisch mit Windows.
3. Die Anwendung wird im Hintergrund ausgeführt und in der Taskleiste angezeigt.
4. Der Benutzer drückt die globale Kombination Strg + Alt + Leertaste.
5. Das QuickSpace-Fenster erscheint über der aktuellen Anwendung.
6. Der Benutzer wählt die gewünschte Kategorie aus oder nutzt die Suche.
7. Der Benutzer klickt auf eine Ordnerkarte.
8. Der Ordner wird im Standard-Windows-Explorer geöffnet.
9. QuickSpace wird automatisch ausgeblendet.
10. Die Anwendung läuft weiterhin im Hintergrund.

Der Aufruf einer Anwendung sollte, mit Ausnahme von Windows-Systemeinschränkungen, nicht davon abhängen, welches Programm gerade geöffnet ist.

---

## 4. Hauptfenster

Das Hauptfenster ist ein kompakter Popup-Starter.

### Fensteranforderungen

- Ohne Standard-Systemrahmen.
- Ohne den Standard-Windows-Header.
- Abgerundete Ecken.
- Die Standardposition ist zentriert auf dem aktiven Monitor.
- Anzeige über regulären Anwendungsfenstern.
- Fehlen einer separaten Schaltfläche in der Taskleiste.
- Möglichkeit, Größen über Einstellungen zu ändern.
- Unterstützung mehrerer Monitore.
- Korrekte Bedienung beim Skalieren von Windows.
- Automatische Begrenzung der Größe des Arbeitsbereichs des Monitors.
- Verstecken, statt den Prozess zu beenden.

Standardgrößen:

- Breite: 720 logische Pixel.
- Maximale Höhe: 600 logische Pixel.
- Die Höhe hängt von der Menge des Inhalts ab.
- Bei einer großen Anzahl von Karten erscheint vertikales Scrollen.

### Struktur des Hauptfensters

1. Obere Platte.
2. Suchfeld.
3. Kategoriebereich.
4. Kartengitter.
5. Unteres Informationsfeld.

---

## 5. Obere Platte

Platzieren Sie in der oberen Platte:

- QuickSpace-Logo.
- Anwendungsname.
- Schaltfläche „Ordner hinzufügen“.
- Daneben befindet sich die Schaltfläche „Verknüpfung hinzufügen“ für ein lokales Windows-Programm oder eine Website (ab Version 1.1).
- Schaltfläche zur Kategorieverwaltung.
- Schaltfläche „Einstellungen“.
- Schaltfläche „Fenster ausblenden“.

Verwenden Sie für Schaltflächen Lucide-Symbole.

Wenn Sie mit der Maus über die Schaltfläche fahren, wird ein kurzer Hinweis angezeigt.

---

## 6. Suchen

Platzieren Sie das Suchfeld unter dem oberen Bereich.

Platzhalter: „Ordner suchen…“

### Anforderungen

- Automatischer Fokus beim Öffnen des Launchers.
- Suche in Echtzeit.
- Suche ohne Berücksichtigung der Groß-/Kleinschreibung.
- Suche nach Kartenname.
- Suche nach Ordnerpfad.
- Suche nach Kategorienamen.
- Unterstützung für kyrillisches und lateinisches Alphabet.
- Ignorieren Sie Leerzeichen am Anfang und Ende der Anfrage.
- Schaltfläche „Suchanfrage löschen“.
- Zeigt eine Meldung an, wenn keine Ergebnisse vorliegen.

Die Suche sollte kategorienübergreifend funktionieren, unabhängig vom ausgewählten Tab.

Durch das Löschen einer Suchabfrage wird die zuvor ausgewählte Kategorie wiederhergestellt.

Die Suche erfolgt nur innerhalb der gespeicherten Karten und nicht im gesamten Dateisystem des Computers.

---

## 7. Kategorien

Kategorien dienen der Gruppierung von Karten.

Registerkarte „System“:

- Alle.

Benutzerdefinierte Kategorien werden unabhängig erstellt.

Beispiele für Kategorien:

- Persönlich.
- Arbeit.
- Entwicklung.
- Unterlagen.
- Projekte.
- Inhalt.

Erstellen Sie beim ersten Start keine Demokategorien und -ordner ohne die Zustimmung des Benutzers.

### Kategoriemanagement

Der Benutzer muss in der Lage sein:

- Erstellen Sie Kategorien.
- Kategorien umbenennen.
- Kategorien löschen.
- Kategoriefarbe ändern.
- Ändern Sie die Reihenfolge der Kategorien per Drag & Drop.

Kategorien werden in horizontalen Registerkarten angezeigt.

Kategorieregisterkarten werden entlang der Fensterbreite in die nächsten Zeilen verschoben. Ist die maximale Höhe erreicht, scrollen Kategorien und Karten gemeinsam vertikal.

Verschachtelte Kategorien werden in Version 1.0 nicht bereitgestellt.

Wenn Sie eine Kategorie löschen, werden ihre Karten nicht gelöscht, sondern in den Status „Keine Kategorie“ versetzt.

---

## 8. Ordnerkarten

Die Karte ist das Hauptelement der Schnittstelle.

### Karteninhalt

- Symbol.
- Ordnername.
- Benutzerdefinierte Farbe.
- Anzeige „Ordner nicht verfügbar“, falls erforderlich.

Um die Schnittstelle nicht zu überlasten, wird nicht ständig der vollständige Pfad angezeigt.

Wenn Sie mit der Maus über eine Karte fahren, wird der vollständige Pfad in einer QuickInfo angezeigt.

### Verhalten

Ein Klick öffnet den Ordner im Standard-Windows-Explorer.

Kein Doppelklick erforderlich.

Wenn eine Anfrage zum Öffnen eines Ordners erfolgreich ist, wird QuickSpace ausgeblendet, wenn die entsprechende Einstellung aktiviert ist.

Bei einem Öffnungsfehler bleibt das Fenster sichtbar und es wird eine eindeutige Meldung angezeigt.

### Kartenkontextmenü

Wenn Sie mit der rechten Maustaste klicken, erscheint ein Menü:

- Ordner öffnen.
- Pfad kopieren.
- Bearbeiten.
- Zur Kategorie wechseln.
- Verknüpfung entfernen.

Durch das Löschen einer Karte sollte nicht der eigentliche Ordner oder sein Inhalt gelöscht werden.

### Ziehen und ablegen

Verwenden Sie SortableJS, um die Reihenfolge der Karten zu ändern.

Die Bestellung wird automatisch gespeichert.

Drag-and-Drop sollte nicht zum versehentlichen Öffnen eines Ordners führen.

Im aktiven Suchmodus ist die Neuordnung deaktiviert.

---

## 9. Einen Ordner hinzufügen

Bieten Sie drei Möglichkeiten zum Hinzufügen an:

1. Über die Schaltfläche „Ordner hinzufügen“.
2. Durch manuelle Pfadeinfügung.
3. Durch Ziehen eines Ordners aus dem Windows Explorer in das QuickSpace-Fenster.

Um einen Ordner auszuwählen, verwenden Sie den Standarddialog des Windows-Systems.

Verwenden Sie für externes Drag-and-Drop die entsprechenden Tauri-Funktionen und nicht nur browserbasiertes HTML-Drag-and-Drop.

### Ergänzungsformular

Felder:

- Titel.
- Pfad zum Ordner.
- Kategorie.
- Farbe.
- Symbol.

Tasten:

- Wählen Sie einen Ordner aus.
- Speichern.
- Stornieren.

### Formverhalten

Nachdem Sie einen Ordner ausgewählt haben, wird dieser automatisch durch seinen tatsächlichen Namen ersetzt.

Der Benutzer kann den Namen der Karte ändern.

Der Name der Karte hat keinen Einfluss auf den Namen des eigentlichen Ordners.

Stellen Sie eine Vorschau der Karte bereit.

Überprüfen Sie, ob der Pfad korrekt ist und der Ordner vorhanden ist.

Wenn Sie versuchen, denselben Pfad erneut hinzuzufügen, wird eine Warnung angezeigt, Sie können jedoch die Erstellung einer separaten Karte zulassen, wenn der Benutzer dies bestätigt.

Wenn sich der Ordner auf einem vorübergehend nicht verfügbaren Laufwerk oder einer Netzwerkressource befindet, erlauben Sie das Speichern nach einer Warnung.

---

## 10. Bearbeiten einer Karte

Das Bearbeitungsformular ähnelt dem Hinzufügenformular.

Der Benutzer kann Folgendes ändern:

- Titel.
- Pfad.
- Kategorie.
- Farbe.
- Eine Ikone.

Änderungen werden lokal gespeichert.

Beim Bearbeiten einer Karte ändern sich die tatsächlichen Dateien und Ordner nicht.

---

## 11. Symbole und Farben

Verwenden Sie Lucide Icons.

Stellen Sie eine Reihe von Symbolen bereit:

- Folder.
- Folder Open.
- File Text.
- Download.
- Image.
- Camera.
- Video.
- Music.
- Code.
- Briefcase.
- Archive.
- Book.
- Graduation Cap.
- Star.
- Heart.
- Hard Drive.
- Globe.
- Terminal.
- Settings.
- Package.

Beim Hinzufügen und Bearbeiten von Ordnern und Verknüpfungen werden alle 20 Symbole in einem Raster angezeigt. Jedes Symbol verfügt über eine Barrierefreiheitsbezeichnung und einen Hover-Tooltip.

Die allgemeine Karten- und Kategorienpalette umfasst die folgenden Grundfarben:

- Gelb.
- Orange.
- Rot.
- Rosa.
- Violett.
- Blau.
- Hellblau.
- Grün.
- Braun.
- Grau.

Vervollständigen Sie das Set mit Zitrone, Bernstein, Koralle, Burgund, Himbeere, Flieder, Indigo, Türkis, Minze, Smaragd, Olive, Limette, Sand und Graphit. Wählen Sie in den Formularen eine Farbe aus diesen 24 Mustern. Beim Bearbeiten wird eine zuvor gespeicherte benutzerdefinierte Farbe gespeichert, bis eine neue ausgewählt wird.

Das Standardsymbol ist Ordner.

Die Standardfarbe ist neutrales Gold.

---

## 12. Anzeigemodi

Stellen Sie drei Modi bereit.

### Fliese

- Große Symbole.
- Der Name steht unter dem Symbol.
- Adaptives Gitter.
- Standardmodus.

### Kompakt

- Kleine Symbole.
- Der Name steht rechts neben dem Symbol.
- Erhöhte Anzahl von Karten auf dem Bildschirm.

### Liste

- Symbol.
- Titel.
- Pfad zum Ordner.
- Eine Karte pro Zeile.

Der ausgewählte Modus wird zwischen Anwendungsstarts gespeichert.

---

## 13. Globale Hotkeys

Standardkombination:

Ctrl + Alt + Space.

Die Kombination muss global über den Hotkey-Registrierungsmechanismus des Systems funktionieren.

Durch erneutes Klicken wird das Fenster ausgeblendet.

Sorgen Sie dafür, dass Sie die globale Kombination in den Einstellungen ändern können.

Wenn ein Konflikt mit einem anderen Programm besteht, zeigen Sie eine Meldung an und schlagen Sie vor, eine andere Kombination auszuwählen.

Deaktivieren Sie die bisherige Arbeitskombination nicht dauerhaft, bis die neue erfolgreich registriert wurde.

### Lokale Hotkeys

| Kombination | Aktion |
|---|---|
| Esc | Schließen Sie ein Menü, einen Dialog oder blenden Sie ein Fenster aus |
| Enter | Ausgewählte Karte öffnen |
| Pfeile | Navigation zwischen Karten |
| Ctrl + N | Ordner hinzufügen |
| Ctrl + F | Konzentrieren Sie sich auf das Suchfeld |
| Ctrl + 1–9 | Kategorien wechseln |
| Ctrl + , | Einstellungen öffnen |
| Tab | Schnittstellenelemente wechseln |

Hotkeys sollten die Texteingabe in Formularen nicht beeinträchtigen.

---

## 14. Taskleiste

Die Anwendung muss über ein eigenes Symbol in der Windows-Taskleiste verfügen.

Ein Klick auf das Symbol blendet das Hauptfenster ein oder aus.

Kontextmenü:

- Öffnen Sie QuickSpace.
- Fügen Sie einen Ordner hinzu.
- Einstellungen.
- Mit Windows ausführen.
- Ausfahrt.

Nur der Exit-Befehl beendet die Anwendung vollständig.

Bieten Sie Schutz vor der Ausführung mehrerer QuickSpace-Instanzen.

Wenn Sie die Anwendung neu starten, aktivieren Sie eine vorhandene Instanz.

---

## 15. Fensterverhalten

QuickSpace muss Folgendes unterstützen:

- Nach dem Öffnen eines Ordners ausblenden.
- Ausblenden, wenn der Fokus verloren geht.
- Mit Esc ausblenden.
- Ausblenden durch erneutes Drücken der globalen Kombination.
- Wiederherstellung bei Aufruf aus dem Fach.
- Automatischer Fokus auf die Suche.
- Löschung der Suchanfrage beim erneuten Öffnen.

Wenn der Systemdialog zum Auswählen eines Ordners, Bearbeiten einer Karte oder Ändern von Einstellungen geöffnet ist, sollte das automatische Ausblenden bei Fokusverlust vorübergehend deaktiviert sein.

Fensterposition:

- Zentriert auf dem aktiven Monitor.
- Oben auf dem aktiven Monitor.
- Neben dem Mauszeiger.

Das Fenster sollte nicht über den verfügbaren Arbeitsbereich des Bildschirms hinausragen.

---

## 16. Anwendungseinstellungen

Die Einstellungen sind in mehrere Gruppen unterteilt.

### Allgemein

- Läuft mit Windows.
- Laufen Sie im Stealth-Modus.
- Nach dem Öffnen eines Ordners ausblenden.
- Ausblenden, wenn der Fokus verloren geht.
- Merken Sie sich die zuletzt ausgewählte Kategorie.
- Bestätigen Sie das Löschen der Karten.

### Aussehen

- Lichtthema.
- Dunkles Thema.
- Systemthema.
- Kartenanzeigemodus.
- Fensterbreite.
- Maximale Fensterhöhe.
- Fensterposition.
- Deckkraft des Fensterhintergrunds.

Die Einstellung der Deckkraft sollte die Lesbarkeit des Textes nicht beeinträchtigen. Wenn die Transparenz des Systemfensters nicht verfügbar ist, verwenden Sie fehlerfrei einen undurchsichtigen Hintergrund.

### Hotkeys

- Ändern der globalen Kombination.
- Wiederherstellung der Standardkombination.
- Hilfe zu lokalen Kombinationen.

### Daten

- Konfiguration exportieren.
- Konfiguration importieren.
- Öffnen Sie den Einstellungsspeicherordner.
- Anwendungseinstellungen zurücksetzen.

### Über das Programm

- Anwendungsname.
- Aktuelle Version.
- Kurze Beschreibung.

Fügen Sie keine fiktiven Autoreninformationen, Lizenzen oder Links zu einer nicht existierenden Website hinzu.

---

## 17. Favoriten

Bieten Sie die Möglichkeit, eine Karte als Favorit zu markieren.

Für Lieblingskarten nutzen Sie einen separaten Systemreiter „Favoriten“. Standardmäßig ist die Registerkarte ausgeblendet. Im Einstellungsbereich „Daten“ können Sie es aktivieren, indem Sie das Kontrollkästchen „Registerkarte Favoriten anzeigen“ aktivieren. Wenn Sie die Registerkarte ausblenden, werden die Kartenmarkierungen gespeichert.

Die Karte gehört weiterhin zu ihrer Hauptkategorie.

Durch das Hinzufügen zu Favoriten wird keine doppelte Karte erstellt.

---

## 18. Zuletzt verwendete Ordner

Stellen Sie eine separate Systemregisterkarte „Zuletzt verwendet“ bereit. Beim ersten Start ist die Verlaufsaufzeichnung deaktiviert und die Registerkarte ausgeblendet. Die Checkbox „Öffnungsverlauf speichern“ ermöglicht die Aufzeichnung des Verlaufs und die Anzeige des Tabs unabhängig von „Favoriten“.

Zuletzt über QuickSpace geöffnete Ordner anzeigen.

Die Höchstmenge beträgt 10.

Sortierung – vom zuletzt geöffneten zum ältesten.

Verfolgen Sie keine Benutzeraktivitäten im Windows Explorer oder anderen Programmen.

Sorgen Sie dafür, dass der Verlauf deaktiviert und gelöscht wird.

---

## 19. Überprüfen der Ordnerverfügbarkeit

Der Antrag muss Folgendes unterstützen:

- Lokale Festplatten.
- Externe Laufwerke.
- USB-Laufwerke.
- Netzwerkordner.
- UNC-Pfade.
- Ordner mit Leerzeichen und Kyrillisch im Namen.

Wenn der Ordner nicht verfügbar ist:

- Die Karte wird nicht gelöscht.
- Die Karte wird mit einem Nichtverfügbarkeitsindikator angezeigt.
- Wenn Sie versuchen, es zu öffnen, wird eine Meldung angezeigt.
- Der Benutzer kann den Pfad ändern.

Barrierefreiheitsprüfungen sollten die Schnittstelle nicht blockieren.

Scannen Sie das Dateisystem nicht kontinuierlich.

Überprüfen Sie Pfade bei Bedarf asynchron, um die Parallelität von Prüfungen einzuschränken.

Eine nicht verfügbare Netzwerkressource sollte nicht dazu führen, dass der Launcher einfriert.

---

## 20. Datenspeicherung

Alle Daten werden lokal im JSON-Format gespeichert.

Verwenden Sie das über die Tauri Path API erhaltene Systemanwendungsdatenverzeichnis.

Speichern Sie Benutzereinstellungen nicht im Programminstallationsverzeichnis.

Vorgeschlagener Aufbau:

```text
QuickSpace/
├── config.json
└── config.backup.json
```

Die Datei config.json enthält:

- Datenschemaversion.
- Anwendungseinstellungen.
- Kategorien.
- Ordnerkarten.
- Reihenfolge der Elemente.
- Favoriten.
- Nutzungsgeschichte.

### Beispiel einer JSON-Struktur

```json
{
  "schemaVersion": 1,
  "settings": {
    "theme": "system",
    "language": "en",
    "globalShortcut": "Ctrl+Alt+Space",
    "autostart": false,
    "startMinimized": true,
    "hideAfterOpen": true,
    "hideOnBlur": true,
    "rememberCategory": true,
    "confirmDelete": true,
    "showRecent": false,
    "showFavorites": false,
    "viewMode": "grid",
    "windowWidth": 720,
    "windowMaxHeight": 600,
    "windowPosition": "center",
    "backgroundOpacity": 100,
    "lastCategoryId": null
  },
  "categories": [
    {
      "id": "category-uuid",
      "name": "Разработка",
      "color": "#82A9F3",
      "order": 0
    }
  ],
  "folders": [
    {
      "id": "folder-uuid",
      "name": "Мои проекты",
      "path": "D:\\Projects",
      "categoryId": "category-uuid",
      "icon": "folder",
      "color": "#DCB264",
      "order": 0,
      "favorite": false,
      "createdAt": "2026-01-01T12:00:00Z",
      "updatedAt": "2026-01-01T12:00:00Z",
      "lastOpenedAt": null
    }
  ]
}
```

Verwenden Sie UUID für Bezeichner.

Für Karten ohne Kategorie verwenden Sie „categoryId“ mit dem Wert „null“.

Systemkategorien werden nicht wie normale Benutzerkategorien gespeichert.

Der Verlauf der letzten Ordner wird basierend auf lastOpenedAt generiert.

Bei den angegebenen Daten handelt es sich um ein Beispiel für die Struktur und nicht um den Inhalt der Konfiguration beim ersten Start.

### Voraussetzungen zum Speichern

- Automatisches Speichern nach Änderungen.
- Atomares oder gleichwertiges sicheres Schreiben von Dateien.
- Schutz gegen gleichzeitige Aufnahme.
- Eine Sicherungskopie der letzten korrekten Konfiguration.
- Validierung der Daten beim Laden.
- Wiederherstellung aus einem Backup, wenn die Hauptdatei beschädigt ist.
- Unterstützung für zukünftige Datenschemamigrationen.

Überschreiben Sie beschädigte Benutzerdaten nicht, ohne eine Sicherungskopie zu erstellen.

---

## 21. Import und Export

Der Benutzer kann die Konfiguration über den Systemspeicherdialog in eine JSON-Datei exportieren.

Der Import erfolgt über den Systemdateiauswahldialog.

Vor dem Import:

1. Dateiformat prüfen.
2. Überprüfen Sie die Schaltplanversion.
3. Überprüfen Sie die Richtigkeit der Struktur.
4. Erstellen Sie eine Sicherungskopie der aktuellen Konfiguration.
5. Fordern Sie eine Bestätigung des Datenaustauschs an.

Wenn der Import fehlschlägt, sollte die aktuelle Konfiguration unverändert bleiben.

Das Zusammenführen mehrerer Konfigurationen ist in Version 1.0 nicht erforderlich.

---

Wählen Sie unter Einstellungen → Daten „Sammlung leeren…“ und bestätigen Sie. QuickSpace speichert zuerst einen vollständigen JSON-Export im Unterordner `exports` des Konfigurationsordners und entfernt dann Karten und Kategorien. Schlägt der Export fehl, bleibt die Sammlung erhalten. Über „JSON importieren…“ können Sie sie wiederherstellen.

## 22. Schnittstellendesign

Visueller Stil:

- Moderner Minimalismus.
- Fließende Designelemente.
- Visuelle Leichtigkeit von Spotlight.
- Ordentliche Typografie.
- Einfache visuelle Hierarchie.
- Fehlen dekorativer Elemente ohne funktionalen Zweck.

### Grundvoraussetzungen

- Elementverrundungen: 8–12 px.
- Abrundung des Hauptfensters: ca. 16 px.
- Einheitliches Einrückungssystem.
- Weiche Schatten.
- Neutrale Farbpalette.
- Das Überfahren eines Bedienelements mit dem Mauszeiger deutlich anzeigen.
- Sichtbare Fokuszustände.
- Flüssige Animationen mit einer Dauer von 100–180 ms.
- Unterstützung für Systemeinstellungen zur Reduzierung von Animationen.

### Schriftart

Systemstack verwenden:

```css
font-family: "Segoe UI Variable", "Segoe UI", sans-serif;
```

### Farbthemen

Licht:

- Hintergrund: #F7F8FA.
- Karten: #FFFFFF.
- Haupttext: #202124.
- Sekundärtext: #6B7280.
- Grenzen: #E5E7EB.
- Akzent: #6366F1.

Dunkel:

- Hintergrund: #18181B.
- Karten: #242428.
- Haupttext: #F4F4F5.
- Sekundärtext: #A1A1AA.
- Grenzen: #34343A.
- Akzent: #818CF8.

Fügen Sie alle Primärfarben, -größen und -füllungen zu den benutzerdefinierten CSS-Eigenschaften hinzu.

Verwenden Sie keine Bilder und Emojis anstelle von Systemschnittstellensymbolen.

---

## 23. Projektarchitektur

Teilen Sie die Anwendung in unabhängige logische Module auf.

Frontend ist verantwortlich für:

- Schnittstellenanzeige.
- Formulare.
- Suchen.
- Filtration.
- Navigation.
- Kontextmenüs.
- Schnittstellenstatusverwaltung.

Das Backend ist verantwortlich für:

- Arbeiten mit dem Dateisystem.
- Ordner öffnen.
- Überprüfung der Pfade.
- Konfiguration lesen und schreiben.
- Datenvalidierung.
- Globale Hotkeys.
- Taskleiste.
- Autostart.
- Fensterverwaltung.

Das Backend ist die Quelle des vertrauenswürdigen gespeicherten Status.

Erstellen Sie nicht mehrere unabhängige Mechanismen zum Speichern derselben Daten.

### Vorgeschlagene Projektstruktur

```text
quickspace/
├── src/
│   ├── index.html
│   ├── main.js
│   ├── assets/
│   │   ├── icons/
│   │   └── logo.svg
│   ├── styles/
│   │   ├── variables.css
│   │   ├── reset.css
│   │   ├── base.css
│   │   ├── layout.css
│   │   ├── components.css
│   │   └── themes.css
│   └── js/
│       ├── app.js
│       ├── state.js
│       ├── api.js
│       ├── folders.js
│       ├── categories.js
│       ├── search.js
│       ├── settings.js
│       ├── shortcuts.js
│       ├── context-menu.js
│       ├── drag-drop.js
│       ├── dialogs.js
│       ├── notifications.js
│       └── utils.js
├── src-tauri/
│   ├── capabilities/
│   ├── icons/
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── commands.rs
│   │   ├── config.rs
│   │   ├── models.rs
│   │   ├── folders.rs
│   │   ├── tray.rs
│   │   ├── shortcuts.rs
│   │   └── window.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── tests/
├── docs/
├── package.json
├── vite.config.js
├── README.md
├── CHANGELOG.md
└── .gitignore
```

Der Aufbau ist empfehlenswert. Es kann angepasst werden, wenn eine technische Begründung vorliegt.

Erstellen Sie keine leeren Module, die nicht verwendet werden.

---

## 24. Backend API

Stellen Sie einen begrenzten Satz getippter Tauri-Befehle bereit.

Beispielbefehle:

- get_config
- create_folder
- update_folder
- delete_folder
- reorder_folders
- create_category
- update_category
- delete_category
- reorder_categories
- open_folder
- check_folder_exists
- toggle_favorite
- clear_recent
- update_settings
- import_config
- export_config
- reset_settings
- register_global_shortcut
- show_launcher
- hide_launcher
- quit_app

Befehlsnamen können während der Entwicklung angepasst werden.

Alle Befehle müssen ein vorhersehbares Ergebnis oder einen strukturierten Fehler zurückgeben.

Validieren Sie Eingabedaten auf der Rust-Seite.

Vertrauen Sie Daten nicht, nur weil sie vom lokalen Frontend stammen.

---

## 25. Sicherheit

QuickSpace sollte nicht:

- Löschen Sie echte Ordner.
- Benennen Sie echte Ordner um.
- Dateien verschieben.
- Ändern Sie den Inhalt von Benutzerdateien.
- Benutzerdaten an das Internet senden.
- Telemetrie sammeln.
- Führen Sie beliebige Betriebssystembefehle aus.
- Fordern Sie unnötigerweise Administratorrechte an.

Öffnen Sie Ordner über eine sichere System-API oder einen geeigneten eingeschränkten Tauri-Mechanismus.

Bilden Sie Shell-Befehle nicht durch Verketten von Benutzereingaben.

Verwenden Sie nicht eval.

Fügen Sie ohne sichere Handhabung keine benutzerdefinierten Namen und Pfade in HTML ein.

Verwenden Sie für Tauri-Funktionen die erforderlichen Mindestberechtigungen.

Konfigurieren Sie die Inhaltssicherheitsrichtlinie.

Laden Sie keine Remote-Webseiten in das Hauptanwendungsfenster.

---

## 26. Leistung

Bei mehreren hundert Karten muss die Anwendung reaktionsfähig bleiben.

Zielindikatoren:

- Darstellung eines bereits laufenden Launchers: bis zu 200 ms.
- Suchantwort: bis zu 50 ms bei 500 Karten.
- Keine ständige Hintergrundbelastung des Prozessors.
- Keine blockierenden Dateisystemvorgänge in UI.
- Keine spürbaren Verzögerungen beim Kategorienwechsel.
- Minimaler RAM-Verbrauch unter Berücksichtigung von WebView2.

Bei den Kennzahlen handelt es sich um Optimierungsziele, nicht um garantierte Werte.

Tatsächliche Indikatoren sollten in der Testphase gemessen werden.

---

## 27. Fehlerbehandlung

Sorgen Sie für den Umgang mit folgenden Situationen:

- Der Ordner existiert nicht.
- Die Festplatte ist nicht angeschlossen.
- Die Netzwerkressource ist nicht verfügbar.
- Keine Zugriffsrechte.
- Der Datei-Explorer konnte nicht geöffnet werden.
- Die Konfiguration konnte nicht gespeichert werden.
- Die JSON-Datei ist beschädigt.
- Falscher Import.
- Globaler Hotkey-Konflikt.
- Autorun konnte nicht aktiviert werden.
- Fehler bei der Anwendungsinitialisierung.

Verwenden Sie für unkritische Fehler kleine Benachrichtigungen innerhalb der Benutzeroberfläche.

Bei kritischen Fehlern verwenden Sie klare Dialogmeldungen.

Zeigen Sie dem Benutzer keine unbehandelten Ausnahmen oder technischen Spuren anstelle einer klaren Nachricht an.

---

## 28. Erster Start

Beim ersten Start wird eine leere Benutzeroberfläche angezeigt.

Hauptbotschaft:

„Ihre Lieblingsordner sind immer griffbereit.“

Zusätzlicher Text:

„Fügen Sie den ersten Ordner hinzu, um schnell darauf zugreifen zu können.“

Schaltfläche:

„Ordner hinzufügen“.

Zeigen Sie auch einen Tooltip mit einem globalen Hotkey an.

Schlagen Sie vor, Autorun zusammen mit Windows zu aktivieren.

Aktivieren Sie Autorun nicht ohne die Zustimmung des Benutzers.

Erstellen Sie keine Demopfade zu nicht vorhandenen Ordnern.

---

## 29. Montage und Vertrieb

Bereiten Sie vor:

- Entwicklungsmodus.
- Produktionsmontage.
- Installationsprogramm für Windows x64.
- Anwendungssymbol.
- Symbol in der Taskleiste.
- Installationsanleitung.
- Anleitung zur Selbstmontage.

Nutzen Sie die Standard-Montagefunktionen von Tauri.

Das bevorzugte Installationsformat ist NSIS EXE.

Erwägen Sie das Vorhandensein von Microsoft Edge WebView2 Runtime.

Die Anwendung sollte nach der Installation ohne Node.js, Rust und Entwicklungsumgebung funktionieren.

Für den normalen Gebrauch ist keine Internetverbindung erforderlich.

Fügen Sie in der ersten Version keine automatischen Updates hinzu.

Behandeln Sie den Antrag nicht als mit einem digitalen Zertifikat signiert, wenn keine tatsächliche Signatur vorhanden ist.

---

## 30. Testen

Überprüfen Sie die folgenden Szenarien:

- Erster Start.
- Starten Sie die Anwendung neu.
- Eine Karte erstellen.
- Bearbeiten einer Karte.
- Entfernen einer Karte.
- Erstellen und Löschen einer Kategorie.
- Ziehen Sie Karten per Drag-and-Drop.
- Ziehen Sie einen Ordner aus dem Explorer.
- Suche nach Name und Pfad.
- Öffnen eines lokalen Ordners.
- Unterwegs einen Ordner mit Kyrillisch öffnen.
- Öffnen eines Ordners mit Leerzeichen im Pfad.
- Arbeiten mit einem externen Laufwerk.
- Arbeiten mit einem unzugänglichen Netzwerkordner.
- Globale Hotkey-Bedienung.
- Hotkey-Konflikt.
- Bedienung der Taskleiste.
- Autostart.
- Blenden Sie ein Fenster aus, wenn der Fokus verloren geht.
- Bedienung des Systemordner-Auswahldialogs.
- Speichern der Einstellungen nach dem Neustart.
- Das Erscheinungsbild durch einen Themenwechsel ändern.
- Import und Export.
- Wiederherstellen einer beschädigten Konfiguration.
- Arbeiten Sie auf mehreren Monitoren.
- Windows-Skalierung 100 %, 125 %, 150 % und 200 %.
- Arbeiten mit 500 Karten.
- Installieren und Deinstallieren einer Anwendung.

Fügen Sie automatische Tests für Datenmodelle, Validierung, Migrationen, Konfigurationsspeicherung und grundlegende Kartenvorgänge hinzu.

Systemszenarien, die echtes Windows erfordern, sollten gesondert geprüft werden.

---

## Verknüpfungen zu Programmen und Websites in Version 1.1

Das Formular „Verknüpfung hinzufügen“ akzeptiert den vollständigen Pfad zur lokalen EXE-Datei oder eine HTTP/HTTPS-Adresse. Die Schaltfläche „EXE auswählen...“ öffnet einen Systemdialog. Wenn Sie auf eine gespeicherte Karte klicken, startet QuickSpace die EXE-Datei ohne Argumente oder übergibt die Adresse an den Standardbrowser. Das Auswählen einer Datei, das Speichern, die Verfügbarkeitsprüfung und das Importieren allein lösen das Ziel nicht aus. Verknüpfungen unterstützen Bearbeitung, Kategorien, Suche, Favoriten und Verlauf genau wie Ordner.

Das Feld `kind` im Element `folders` akzeptiert `folder`, `program` oder `website`. Das Fehlen eines Feldes weist auf einen Ordner im vorherigen Format hin. Für eine Website speichert das Feld `path` die vollständige Adresse zusammen mit Parametern und einem Fragment.

## 31. Einschränkungen der Version 1.0

In der ersten Version nicht implementieren:

- Cloud-Synchronisierung.
- Benutzerregistrierung.
- Starten Sie beliebige Programme.
- Eröffnungsseiten.
- Einzelne Dateien öffnen.
- Arbeitsbereiche aus mehreren Ressourcen.
- Verschachtelte Kategorien.
- Ein kompletter Dateimanager.
- Integration in das Explorer-Kontextmenü.
- Durchsuchen Sie das gesamte Dateisystem.
- Plugins.
- Automatisches Update.
- Telemetrie.
- Künstliche Intelligenz.

Die Architektur sollte es ermöglichen, diese Funktionen später hinzuzufügen, ohne die Anwendung komplett zu überarbeiten.

---

## 32. Entwicklungsstadien

### Stufe 1. Initialisierung

- Erstellen Sie das Tauri 2-Projekt.
- Richten Sie Vite- und Vanilla-JavaScript ein.
- Bereiten Sie die Projektstruktur vor.
- Richten Sie den Build ein.
- Überprüfen Sie den Anwendungsstart.

### Stufe 2. Systemintegration

- Erstellen Sie ein Popup-Fenster.
- Implementieren Sie eine Taskleiste.
- Registrieren Sie einen globalen Hotkey.
- Implementieren Sie das Ein- und Ausblenden des Fensters.
- Implementieren Sie das Öffnen von Ordnern.
- Fügen Sie Schutz gegen mehrere Instanzen hinzu.

### Stufe 3. Datenmodell

- Erstellen Sie Rust-Modelle.
- Implementieren Sie JSON-Speicher.
- Validierung hinzufügen.
- Implementieren Sie ein Backup.
- Bereiten Sie einen Migrationsmechanismus vor.

### Stufe 4. Hauptschnittstelle

- Obere Platte.
- Suchen.
- Kategorien.
- Kartengitter.
- Leere Staaten.
- Benachrichtigungen.

### Stufe 5. Kartenverwaltung

- Ergänzung.
- Bearbeitung.
- Löschen.
- Kontextmenü.
- Wählen Sie Symbole und Farben aus.
- Ziehen und ablegen.

### Stufe 6. Zusätzliche Funktionen

- Favoriten.
- Neu.
- Anzeigemodi.
- Überprüfen der Ordnerverfügbarkeit.
- Tastaturnavigation.

### Stufe 7. Einstellungen

- Oberflächendesigns.
- Autostart.
- Fensterverhalten.
- Hotkeys.
- Import und Export.

### Stufe 8. Fertigstellung

- Testen.
- Fehlerbehebungen.
- Optimierung.
- Dokumentation.
- Installationsmontage.

Jede Phase sollte in einem funktionierenden Zustand des Projekts enden.

---

## 33. Bereitschaftskriterien

QuickSpace 1.0 gilt als bereit, wenn:

- Die Anwendung ist unter Windows 11 installiert.
- Die Anwendung läuft ohne Entwicklungsumgebung.
- Der Launcher wird über den globalen Hotkey aufgerufen.
- Die Taskleiste funktioniert ordnungsgemäß.
- Karten werden erstellt, bearbeitet und gelöscht.
- Kategorien funktionieren korrekt.
- Ordner werden im Standard-Explorer geöffnet.
- Die Suche funktioniert ohne spürbare Verzögerungen.
- Die Einstellungen werden zwischen den Läufen gespeichert.
- Autorun funktioniert, nachdem es vom Benutzer aktiviert wurde.
- Import und Export funktionieren korrekt.
- Ordner, auf die nicht zugegriffen werden kann, verursachen keine Abstürze.
- Die Anwendung funktioniert ohne Internet.
- Die tatsächlichen Dateien und Ordner des Benutzers werden nicht geändert.
- Es sind keine kritischen Fehler bekannt.
- Dokumentation und Installationsprogramm vorbereitet.

---

## 34. Codex-Anweisungen

Sie sind ein erfahrener Desktop-Anwendungsentwickler, spezialisiert auf Tauri 2, Rust, JavaScript und Windows.

Es ist notwendig, die QuickSpace-Anwendung gemäß dieser technischen Spezifikation zu entwickeln.

Vor der Implementierung:

1. Studieren Sie die Leistungsbeschreibung vollständig.
2. Überprüfen Sie den vorhandenen Projektinhalt.
3. Überprüfen Sie installierte Tools und Abhängigkeiten.
4. Identifizieren Sie mögliche technische Einschränkungen.
5. Bereiten Sie einen kohärenten Umsetzungsplan vor.
6. Zeichnen Sie Architekturentscheidungen in der Dokumentation auf.

Während der Entwicklung:

- Halten Sie sich an die Prinzipien von KISS, DRY und YAGNI.
- Verwenden Sie eine einfache modulare Architektur.
- Machen Sie Ihren Code nicht unnötig kompliziert.
- Fügen Sie keine Funktionen hinzu, die nicht in den technischen Spezifikationen enthalten sind.
- Verwenden Sie klare Namen für Variablen und Funktionen.
- Teilen Sie die Verantwortung der Module.
- Überprüfen Sie die Abhängigkeitskompatibilität.
- Verwenden Sie die offizielle Tauri 2-Dokumentation.
- Verwenden Sie keine veralteten Tauri 1-APIs.
- Ersetzen Sie die Arbeitsfunktionalität nicht durch Stubs.
- Verstecken Sie keine Build- und Testfehler.
- Ändern Sie vorhandene Benutzerdateien nur, wenn dies erforderlich ist.
- Führen Sie keine destruktiven Befehle aus.
- Führen Sie nach jeder Phase verfügbare Prüfungen durch.
- Aktualisieren Sie die Dokumentation im Verlauf der Entwicklung.

Erstellen Sie folgende Dokumente:

- [README.md](../docs/readme/README.de.md) - Beschreibung, Installation, Einführung und Montage.
- [CHANGELOG.md](CHANGELOG.de.md) – Änderungsverlauf.
- [docs/SPEC.md](../docs/translations/SPEC.de.md) – technische Spezifikation.
- [docs/ARCHITECTURE.md](../docs/translations/ARCHITECTURE.de.md) – Anwendungsarchitektur.
- [docs/ROADMAP.md](../docs/translations/ROADMAP.de.md) – Entwicklungsstadien.
- [docs/TESTING.md](../docs/translations/TESTING.de.md) – Testszenarien und Ergebnisse.
- [AGENTS.md](AGENTS.de.md) – permanente Anweisungen für Codierungsagenten.

Wenn die Anforderung mit den gewählten Mitteln nicht umgesetzt werden kann, beschreiben Sie den Grund und bieten Sie eine Alternative an. Ändern Sie wesentliche Anforderungen nicht ohne Genehmigung.

Behaupten Sie nicht, dass Tests oder Builds erfolgreich waren, wenn sie nicht tatsächlich ausgeführt wurden.

Beginnen Sie mit der Analyse der Leistungsbeschreibung und der Erstellung eines Plans. Fahren Sie dann mit der Umsetzung der ersten Stufe fort.
