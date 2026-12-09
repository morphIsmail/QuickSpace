# QuickSpace-Architektur

[English](ARCHITECTURE.en.md) · [普通话](ARCHITECTURE.cmn.md) · [हिन्दी](ARCHITECTURE.hi.md) · [Español](ARCHITECTURE.es.md) · [العربية الفصحى](ARCHITECTURE.ar.md) · [Français](ARCHITECTURE.fr.md) · [বাংলা](ARCHITECTURE.bn.md) · [Português](ARCHITECTURE.pt.md) · [Bahasa Indonesia](ARCHITECTURE.id.md) · [اردو](ARCHITECTURE.ur.md) · [Русский](ARCHITECTURE.ru.md) · [Deutsch](ARCHITECTURE.de.md) · [日本語](ARCHITECTURE.ja.md) · [Naijá](ARCHITECTURE.pcm.md) · [مصرى](ARCHITECTURE.arz.md)

[QuickSpace README](../readme/README.de.md)

Target v1.0 ist ein lokaler Verzeichnis-Launcher für Windows 11 x64. Produktbeschränkungen und Datenformate sind in [Projektspezifikation](SPEC.de.md) angegeben. Die implementierten Teile sind in [Straßenkarte](ROADMAP.de.md) aufgeführt.

## Anwendungsgrenzen

| Schicht | Verantwortung und Grenzen |
|---|---|
| WebView2 und Vite | Vite sammelt HTML, CSS, JS und lokale Ressourcen von `src/` bis `dist/`. WebView2 zeigt die eingebettete Assembly an. Nur im Entwicklungsmodus greift das Fenster über den Loopback auf Vite zu. |
| Schnittstelle in Vanilla JS | Layout, Dialoge, Filter, ausgewählte Registerkarte, Fokus, sichtbare Karten. Die Suche erfolgt auf Basis bereits geladener Daten. JS erhält die Version über die offizielle Tauri-API. |
| Rust und Tauri 2 | Ein Prozess besitzt die Konfiguration, das native Fenster, die Taskleiste und die Windows-Integration. Der Startcode befindet sich unter `src-tauri/src/main.rs`. Kleine Module werden bei der Implementierung zugewiesen. |
| IPC-Grenze | Für jede Operation gibt es explizite Arten von Argumenten und Ergebnissen. Rust prüft Werte, Beziehungen und gültige Pfade. Der Fehler enthält stabilen Code und eine klare russische Nachricht. Im ersten Schritt benötigt Fenster `main` lediglich die Erlaubnis, die Version zu lesen. |

## Datenfluss

Beim Start empfängt das Fenster einen Schnappschuss von `{config, restored}` bis `get_config`. Mit dem Wiederherstellungsflag können Sie den Benutzer benachrichtigen. Modul `src/js/library.js` zeigt Registerkarten an und filtert diesen Snapshot im Speicher. `src/js/categories.js` ruft `create_category` und `edit_category` auf und fragt dann nach dem aktuellen Schnappschuss. SortableJS übergibt Rust eine geordnete Liste von UUIDs. Der Shop prüft die Vollständigkeit noch in derselben Transaktion, wodurch die Ordnung gewahrt bleibt. Das Löschen einer Kategorie und das Entfernen von Links zu dieser Kategorie erfolgt ebenfalls in einer Transaktion.

## Schema-Repository v1

Die Inhalte der Systemregisterkarten werden aus `favorite` und `lastOpenedAt` berechnet. Die Anzeige von „Favoriten“ ist auf `settings.showFavorites` eingestellt, die Anzeige von „Letzte“ und der Aufnahmeverlauf ist auf `settings.showRecent` eingestellt. Im neuen Profil sind beide Werte `false`. Beim Lesen des vorherigen Schemas v1 erhält das fehlende Feld `showFavorites` den Wert `false`. Nach erfolgreichem Öffnen im Explorer überprüft `library.rs` erneut, ob der Pfad mit der Verknüpfung übereinstimmt, und zeichnet die Zeit auf, wenn der Verlauf aktiviert ist.

`availability.js` bis `IntersectionObserver` stellt Karten in die Warteschlange, die in den Scrollbereich fallen. Der Befehl `check_saved_folder` nimmt eine UUID und gibt den verifizierten Pfad zusammen mit dem Ergebnis zurück. Die Überprüfung der Metadaten erfolgt nach Aufhebung der Speichersperre. Bis zu drei Prüfungen laufen gleichzeitig. Das Ergebnis wird 30 Sekunden lang wiederverwendet und beim nächsten Anzeigen der Karte aktualisiert. Es gibt keinen Disk-Polling-Timer.

`cards.rs` akzeptiert bearbeitbare Verknüpfungsfelder bis `save_card`. Verzeichnisprüfungen werden im Arbeitsthread durchgeführt, bevor die Speichersperre erworben wird. Pfadvergleich und Schreiben erfolgen in einer Transaktion. Das Frontend zeigt eine Warnung an und sendet eine separate Bestätigung für das Duplikat und für den nicht erreichbaren Pfad. Die ID, Reihenfolge und Erstellungszeit einer bestehenden Karte bleiben bei der Bearbeitung erhalten.

`change_cards` akzeptiert Löschungen, Kategorieänderungen und UUID-Tausch. Beim Sortieren innerhalb einer Kategorie ordnet Rust nur die Positionen neu, die es in der Gesamtreihenfolge einnimmt. Die Übertragung eines externen Verzeichnisses an WebView öffnet dasselbe Formular wie die manuelle Eingabe und Systemauswahl. Die Sortierung innerhalb des Rasters wird von SortableJS im Modus `forceFallback` gesteuert. [Tauri-Drag-Events](https://v2.tauri.app/reference/javascript/api/namespacewebview/#ondragdropevent).

`models.rs` liest Header `schemaVersion` vor dem Parsen von Feldern und prüft dann Typen, Werte und Referenzen. Version 1 ist das erste veröffentlichte Datenschema. Wenn die nächste Version verfügbar ist, wird die Konvertierung von v1 mit einem Test zum `decode`-Manager hinzugefügt, um sicherzustellen, dass die Daten der vorherigen Version erhalten bleiben. Derzeit wird das Laden und Wiederherstellen einer unbekannten numerischen Version über dieser Datei gestoppt.

`config.rs` ruft das Verzeichnis von der Tauri Path API ab. Jede Anfrage liest Daten in einem Arbeitsthread. Ein Mutex einer einzelnen Anwendungsinstanz deckt den Lese-, Änderungs-, Prüf- und Schreibzyklus ab. Nach der Validierung schreibt Rust die vorherige Konfiguration in ein Backup und ersetzt dann die Hauptdatei. Für jede Ersetzung wird eine temporäre Datei im selben Verzeichnis erstellt, `sync_all` wird aufgerufen, dann `persist`. Der Fehler wird an den aufrufenden Code zurückgegeben, bevor der Vorgang festgeschrieben wird. Wenn beide Dateien beschädigt sind, werden sie zur manuellen Wiederherstellung gespeichert.

## Stufe 2 Systemintegration

`main.rs` verbindet zuerst eine einzelne Instanz. Bei erneuter Ausführung greifen die Menüelemente in `tray.rs` und der Key-Handler in `shortcuts.rs` auf denselben Controller in `window.rs` zu. Dabei werden der Arbeitsbereich, die DPI und die gespeicherte Platzierungsmethode berücksichtigt. Im Near-Cursor-Modus wird der Monitor durch den Zeiger bestimmt. Die gespeicherte Kombination wird aus der Konfiguration gelesen und das Ergebnis der Registrierung in Windows ist über `current_shortcut` verfügbar.

In `folders.rs` gibt der Befehl `pick_card_path` das im Systemdialog ausgewählte Verzeichnis oder den EXE-Pfad in Kartenform zurück. Beim Öffnen einer gespeicherten Karte erhält `open_saved_folder` seinen Pfad aus dem Speicher per UUID. Modul `targets.rs` prüft den Zieltyp im Worker-Thread. Das Verzeichnis wird mit der Windows-Aktion `explore` geöffnet, der HTTP/HTTPS-Link mit der Aktion `open`, das lokale Programm mit `Command::new` mit dem vollständigen Pfad zur EXE und ohne Argumente. Die Verfügbarkeit der Site wird nicht durch eine Netzwerkanfrage überprüft. Der Systemdialog und der Kategorieneditor halten das Ausblenden des Fensters an, wenn der Fokus verloren geht. Wenn das Fenster angezeigt wird, gibt das Ereignis `launcher-shown` den Fokus wieder auf die Suche zurück. Änderungen der Inhaltshöhe werden von `ResizeObserver` bis `window.rs` weitergegeben, wobei die Größe auf den aktiven Bereich des Monitors beschränkt ist.

## Lösungen für die nächsten Schritte

- **Einstellungen und Systemänderungen.** `settings.rs` serialisiert Einstellungsänderungen zusammen mit der Kombinationsregistrierung und der Autorun-Umschaltung. Wenn ein Speichervorgang fehlschlägt, werden die vorherigen Systemwerte wiederhergestellt. `autostart.rs` setzt `auto-launch` auf den `CurrentUser`-Modus. Der Run-Eintrag gehört auch in einem Prozess mit erhöhten Rechten dem aktuellen Benutzer. Beim Lesen wird das Herunterfahren über den Task-Manager berücksichtigt. Das NSIS-Deinstallationsprogramm entfernt den Eintrag von derselben HKCU-Partition.
- **Konfigurationsaustausch.** `data.rs` akzeptiert den Vorgang und der Pfad wird im Systemdialog ausgewählt. Bevor der Import bestätigt wird, validiert Rust die Datei und speichert den aktuellen Status in einer Sicherungskopie. Vor dem Austausch wird der Zustand unter dem Schloss erneut überprüft. Der letzte Tab-Parameter akzeptiert die Benutzerkategorie-UUID, die berechnete Tabulatortaste oder `null`.
- **Fenster.** Der residente Prozess trennt das Anzeigen, Ausblenden und explizite Beenden. Die Position wird im Arbeitsbereich des aktiven Monitors unter Berücksichtigung von DPI berechnet. Wenn es angezeigt wird, kehrt der Fokus zur Suche zurück. Während der Dialog oder die Bearbeitung geöffnet ist, ist das Ausblenden aufgrund von Fokusverlust blockiert. Wir sehen beim ersten Start, dass der versteckte Autorun entsprechend den Einstellungen angewendet wird.
- **Storage.** Rust erhält das Datenverzeichnis über die Tauri Path API. `config.json` enthält `schemaVersion`, Einstellungen, Kategorien und Karten mit stabiler UUID und Reihenfolge. Karten ohne Kategorie haben `categoryId: null`. Alle, Favoriten und Letzte sind berechnete Ansichten. Die Öffnungshistorie wird ab `lastOpenedAt` nach einer erfolgreichen Öffnung abgeleitet.
- **Integrität.** Änderungen erfolgen über einen Datensatzeigentümer. Der validierte Status wird in einer temporären Datei neben der Hauptdatei gespeichert. Anschließend wird die Zieldatei unter Berücksichtigung der Ersetzungssemantik unter Windows ersetzt. Der letzte gültige `config.backup.json` wird gespeichert. Beschädigte Bytes werden vor der Wiederherstellung separat gespeichert. Eine zukünftige Schemaversion muss Schreibvorgänge explizit blockieren. Die Importe werden überprüft und eine Kopie wird erstellt, bevor der Austausch bestätigt wird.
- **Geschwindigkeit.** Verfügbarkeit auf Anfrage prüfen, Anzahl gleichzeitiger Prüfungen begrenzen, veraltete Ergebnisse verwerfen. Beim Ziehen und Ablegen von Elementen über SortableJS wird die interne Reihenfolge der Karten verwendet. Externe Ordner kommen über das Tauri-Event. Unter Windows werden beide Eingabepfade gemeinsam überprüft.
- **Ressourcen und Verteilung.** Lucide ist im lokalen Build mit separaten Symbolen enthalten. Die Systemschriftart ist Segoe UI. Das Zielpaket ist NSIS EXE x64, der Endbenutzer benötigt WebView2. In v1.0 fehlen der Serverteil, externe Seiten, Telemetrie und automatische Updates.

Die Suche verwendet vorbereitete Titel-, Pfad- und Kategoriezeichenfolgen. Die Karte behält ihren DOM-Knoten zwischen Anfragen. Wenn sich die Konfiguration ändert, aktualisiert die Schnittstelle den Index und setzt den Knoten-Cache zurück.

Das NSIS-Installationsprogramm für den aktuellen Benutzer enthält das eigenständige WebView2-Paket. Beim Start überprüft `runtime.rs` zunächst die Standarderkennung von WebView2. Wenn der Bootloader keine installierte Umgebung findet und der Pfad nicht explizit angegeben wird, überprüft QuickSpace das Microsoft EdgeWebView-Systemverzeichnis in den Programmdateien (x86) und gibt die neueste gefundene Version für seinen Prozess an. [WebView2-Loader-Optionen](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/webview2-idl).

Referenzmaterialien für die Entwicklung. [Vite-Setup](https://v2.tauri.app/start/frontend/vite/) · [Capabilities](https://v2.tauri.app/security/capabilities/) · [Windows-Anforderungen](https://v2.tauri.app/start/prerequisites/).

## 1.2.0 · 2026-12-09

Rust und die Oberfläche verwenden denselben lokalen Übersetzungskatalog. Die gewählte Sprache steht in `settings.language`.
