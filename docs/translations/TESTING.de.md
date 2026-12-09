# Überprüfen Sie QuickSpace

[English](TESTING.en.md) · [普通话](TESTING.cmn.md) · [हिन्दी](TESTING.hi.md) · [Español](TESTING.es.md) · [العربية الفصحى](TESTING.ar.md) · [Français](TESTING.fr.md) · [বাংলা](TESTING.bn.md) · [Português](TESTING.pt.md) · [Bahasa Indonesia](TESTING.id.md) · [اردو](TESTING.ur.md) · [Русский](TESTING.ru.md) · [Deutsch](TESTING.de.md) · [日本語](TESTING.ja.md) · [Naijá](TESTING.pcm.md) · [مصرى](TESTING.arz.md)

[QuickSpace README](../readme/README.de.md)

### Version 1.1.2 – Symbole und Farben

Im nativen WebView2 haben wir überprüft, dass beim Öffnen des Formulars alle 20 SVG-Symbole sichtbar waren, dass es keine Systemfarbauswahl gab, dass 24 Farbfelder auf beiden Formularen übereinstimmten und dass die Vorschau aktualisiert wurde. Es wurden Ordner- und Sitekarten sowie Kategoriekarten erstellt. Nach dem Neustart wurde das Auslesen der ausgewählten Icons und Farben überprüft. Wenn Sie eine Karte und eine Kategorie mit denselben benutzerdefinierten Farben umbenennen, bleiben beide Farben erhalten. Alle 19 Rust-Tests bestanden.
### Version 1.1.0 – Programme und Websites

In WebView2 unter Windows öffnete die Schaltfläche „Verknüpfung hinzufügen“ das Formular und „EXE auswählen...“ öffnete den Dialog zur Auswahl der Systemdatei. Daraus wurde ein Testprogramm mit einem Leerzeichen und Kyrillisch im Namen ausgewählt. Durch Klicken auf die gespeicherte Karte wurde das Programm gestartet, was durch die von ihm erstellte Steuerdatei bestätigt wurde. In der zweiten Karte wurde die HTTP-Adresse manuell eingegeben. Nach dem Klick erhielt der Testserver eine Anfrage vom Browser mit dem erwarteten Pfadfall und den erwarteten Parametern. 19 Rust-Tests abgeschlossen, einschließlich der Überprüfung von Zielformaten und dem Lesen alter Karten.
## Stufe 1 – Prüfvorgang unter Windows

1. Führen Sie in einem sauberen Arbeitsverzeichnis mit Quellen `npm.cmd ci` aus. Markieren Sie `node -v`, `cargo -V`, `rustc -Vv` und `npm.cmd run tauri -- info`. Die Zielarchitektur ist x86_64 MSVC.
2. `npm.cmd run build` ausführen. Überprüfen Sie `dist/index.html` und lokales JS/CSS. Start `npm.cmd run dev` muss die gleiche Adresse wie `build.devUrl` haben.
3. `npm.cmd run tauri -- dev` ausführen. Warten Sie auf das QuickSpace-Fenster, lesen Sie die Meldung „Ihre Lieblingsordner sind immer zur Hand“ und Version 1.0.0. Die Versionszuordnung prüft den Aufruf von JS über den erlaubten IPC. Schließen Sie das Fenster und warten Sie, bis der Vite stoppt. (RU: «Ваши любимые папки всегда под рукой»)
4. `npm.cmd run tauri -- build --no-bundle` ausführen. Führen Sie `src-tauri/target/release/quickspace.exe` aus, wenn der Entwicklungsserver gestoppt ist. Überprüfen Sie den gleichen Text, das gleiche Symbol, die gleiche Version und den gleichen normalen Prozessabschluss.
5. Überprüfen Sie mithilfe von SHA-256, ob [`SPEC.md`](../../translations/SPEC.de.md) und [`docs/SPEC.md`](SPEC.de.md) übereinstimmen. Notieren Sie Versionen, Beobachtungen und Fehler im Protokoll unten.

## Matrix für die nächsten Schritte

| Stufen | Schecks |
|---|---|
| 2, 7 | Erster und wiederholter Start, eine Instanz, Ein- und Ausblenden in der Taskleiste und Verwendung der globalen Taste, Umgang mit einem Konflikt, Öffnen des Explorers, Fokusverlust, Arbeiten mit modalen Dialogen, explizites Beenden. |
| 3 | Rust-Autotests für Modelle, Validierung, Migrationen, unbekannte Version, erste und zweite Lesevorgänge, konkurrierende Schreibvorgänge, Schreibfehler, Wiederherstellung von einer Kopie und Speichern eines beschädigten Originals. Temporäre Verzeichnisse einchecken. |
| 4, 5 | CRUD von Kategorien und Karten, Verknüpfung von Kategorien aufheben, Reihenfolge beim Neustart, internes Drag & Drop aus dem Explorer, Feldsuche und Tab-Wiederherstellung. Autotests grundlegender Operationen mit Karten. Auswahl des Systemordners, manueller Pfad, Duplikat, Abbrechen, Zugriffsfehler. Durch das Entfernen einer Verknüpfung bleibt der Inhalt des Testverzeichnisses erhalten. |
| 5, 6 | Lokale Ordner mit Leerzeichen und Kyrillisch, externes Laufwerk, unzugänglicher UNC-Ordner, Reaktionsfähigkeit, wenn das Gerät getrennt wird. Favoriten, drei Kartentypen, Verlauf von bis zu 10 Einträgen, Verlauf löschen und deaktivieren. Pfeile, Enter, Esc, Tab und Kombinationen §13 innerhalb und außerhalb von Eingabefeldern. |
| 7 | Themes, Deckkraft und Lesbarkeit, Speichern der Einstellungen nach Neustart, Autorun mit Zustimmung, Zurücksetzen. Import und Export über Systemdialoge, Sichern, Abbrechen und ungültige Datei. |
| 8 | Windows 11 x64 ohne Node/Rust, Installation und Deinstallation von NSIS, Offline-Ausführung, mehrere Monitore, Skalierung 100 %, 125 %, 150 % und 200 %. Messen Sie bei 500 Karten das Erscheinungsbild eines bereits laufenden Fensters (Ziel ≤200 ms), die Suche (Ziel ≤50 ms), den Tab-Wechsel, die Hintergrundlast und den Speicher. |

## Testprotokoll

### Version 1.1.3 – Kategorieregisterkarten verschieben

In einem nativen Windows-Fenster wurden Sammlungen mit 1, 6 und 60 Kategorien bei Breiten von 360 und 720 logischen Pixeln getestet. Bei einem Test mit 60 Kategorien belegten die Tabs 31 bzw. 14 Zeilen. Es gab keinen horizontalen Überlauf, auch nicht beim langen Titel ohne Leerzeichen. In allen sechs Fällen wurden durch Klicken auf die letzte Registerkarte die Karten herausgefiltert, sodass die untere Reihe des Fensters sichtbar blieb. Alle 19 Rust-Tests bestanden.

### Version 1.1.1 – Kontextmenüs

In einem nativen Windows-Fenster öffnete ein Rechtsklick auf den Hintergrund der Kopfzeile das Menü nicht. Ein Rechtsklick auf die Karte öffnete deren Menü, aus dem heraus das Bearbeitungsformular erfolgreich aufgerufen wurde. Im Suchfeld wurden die Befehle „Kopieren“ und „Einfügen“ über das Standardmenü von WebView2 überprüft, wobei die Zwischenablage und der endgültige Feldwert gelesen wurden. „Speichern unter“ und „Drucken“ fehlten im Menü. Im Unterpunkt „Weitere Tools“ wurde die Spracheingabe angezeigt. Alle 19 Rust-Tests bestanden.

### Version 1.0.2 – Sichtbarkeit von Systemregisterkarten

In einem separaten Windows-Profil sind beide Kontrollkästchen beim ersten Start deaktiviert. Im Abschnitt „Daten“ werden alle vier Kombinationen von Einstellungen überprüft. Wenn Sie die aktive Registerkarte „Favoriten“ ausblenden, ist die Registerkarte „Alle“ ausgewählt. Nach einem Neustart wurde die Auswahl des Benutzers wiederhergestellt. Die alte Konfiguration ohne das Feld `showFavorites` wurde geladen, die Favoriten ausgeblendet und der Wert `showRecent` gespeichert. Alle 18 Rust-Tests bestanden.

### Version 1.0.1 – oberes Bedienfeld

In einem nativen Windows-Fenster mit separatem Profil wurde die Reihenfolge der Schaltflächen in der oberen Leiste überprüft: Ordner hinzufügen, Kategorie, Einstellungen, Ausblenden. Ein Versuch, den entfernten Befehl `choose_and_open_folder` über IPC aufzurufen, wurde abgelehnt. Mithilfe des Formulars wurde eine temporäre Katalogkarte erstellt. Durch Klicken auf die Karte wurde genau dieses Verzeichnis im Explorer geöffnet und der Verlauf aktualisiert. Alle 18 Rust-Tests bestanden.

### 7.–8. Dezember 2026 – Phase 8

Die Version wurde mit dem Befehl `npm.cmd run tauri -- build --bundles nsis` auf x64 MSVC erstellt. Hat den Vite-Build mit `cargo fmt` und 18 Rust-Tests mit `--locked --offline` bestanden. Ein neuer Regressionstest prüft, ob der fehlende Autorun-Zweig in einem sauberen Windows-Profil gelesen wird.

| Überprüfen | Gemessenes Ergebnis |
|---|---|
| Hotkey für 500 Karten | 15 Anzeigen eines bereits laufenden Fensters. Vom Drücken bis `IsWindowVisible` durchschnittlich 13,1 ms, maximal 28,4 ms mit einem Ziel von 200 ms. |
| Suche in WebView2 | 500 Karten, 10 Kategorien, 30 Abfragen mit 0, 1, 50 oder 500 Ergebnissen. Vom Eingabeereignis bis zur Berechnung des Layouts maximal 18,2 ms. Bis zum nächsten Frame, Median 10,0 ms, 95. Perzentil 24,3 ms, Maximum 24,8 ms mit einem Ziel von 50 ms. Dies ist die Zeit bis zum Callback-Frame, ohne die Pixelausgabe des Monitors zu messen. Vor dem Zwischenspeichern von Knoten und Suchzeichenfolgen erreichte eine einzelne Stichprobe 154,5 ms. |
| Tabwechsel und Ressourcenverbrauch im Leerlauf | 12 Schalter mit Layout-Neuberechnung, mittlere 11,1 ms und maximale 14,1 ms. Nach dem Ausblenden verbrauchten die sieben QuickSpace- und WebView2-Prozesse zusammen 285,5 MiB privaten Speicher und 0,047 s CPU-Zeit in 5 s. In diesem Lauf führte WebView2 den Diagnosetestport aus. |
| Zeigt an | Auf drei physischen Displays erschien bei 100 % ein 720 x 600 großes Fenster in der Mitte des aktiven Anzeigearbeitsbereichs der Anwendung. Mit WebView2-Koeffizienten von 1, 1,25, 1,5 und 2 wurden die Zugänglichkeit der unteren Zeile und das Fehlen eines horizontalen Überlaufs überprüft. |
| Anschließbarer Antrieb | Bei isoliertem Windows wird eine separate VHDX mit einem NTFS-Volume und einer Steuerdatei erstellt. Die Karte öffnete das Verzeichnis Q: im Explorer. Nach dem Trennen des Volumes zeigte QuickSpace die Meldung „Nicht verfügbar“ an. Nach dem erneuten Verbinden öffnete dieselbe Karte das Verzeichnis erneut, der Inhalt der Steuerdatei blieb erhalten. Bei dem Lauf wurden keine physischen USB-Medien verwendet. |

Sammlungs- und Suchprüfungen wurden für einen Release-Build mit einer separaten Profil-ID durchgeführt. Nachfolgende Korrekturen betrafen die Initialisierung und Autorun von WebView2. Um die Messung zu wiederholen, bereiten Sie 500 Verknüpfungen in 10 Kategorien in einem Testprofil vor, wechseln Sie die Anforderung durch ein gemeinsames Präfix, eine Kategorie, einen Namen und fehlenden Text mit Zeilenlöschung ab. Messen Sie getrennt das Erscheinungsbild von HWND und die Reaktion von WebView2.

Die §30-Prüfungen für die ersten sieben Schritte sind unten aufgeführt. Stufe 2 umfasst Hotkeys und Systemfenster, Stufe 3 – Speichern und Wiederherstellen, Stufen 4–5 – Kategorien, Karten und Drag & Drop. Stufe 6 umfasst den unzugänglichen UNC-Pfad, Stufe 7 – Einstellungen, Import, Export und Anmeldung bei Windows.

**Installation und Entfernung.** In Windows Sandbox mit Windows 11 Enterprise x64 (Build 26100) ist das Netzwerk deaktiviert, Node.js, Cargo, Rust und MSVC fehlen im PATH. Der endgültige NSIS hat die Anwendung in `%LOCALAPPDATA%\QuickSpace` installiert. Ohne den Umgebungspfad extern festzulegen, wird WebView2 158.0.4370.61 geladen. Habe eine leere Sammlung und ein russisches Autostart-Angebot erhalten. Nach dem Klicken auf „Aktivieren“ wurde der Startbefehl in HKCU registriert. Durch einen Neustart des Gast-Windows und eine erneute Anmeldung wurde die installierte EXE-Datei mit `--autostart` gestartet, wobei das Fenster ausgeblendet war. Ein Neustart zeigte eine funktionierende Instanz. Nach dem Verlassen über die Taskleiste und dem stillen Löschen verschwanden die EXE-Datei, das Deinstallationsprogramm, der Eintrag der installierten Programme, der Autorun-Befehl und die Startmenüverknüpfung. Der SHA-256 der Konfigurationsdatei blieb gleich, die Steuerdatei auf dem gemounteten Volume blieb erhalten.

**Korrekturen basierend auf den Ergebnissen des Laufs.** Im ursprünglichen Sandbox-Bild wies die WebView2-Registrierung darauf hin, dass Version 157 fehlte, obwohl Dateien der Version 158 vorhanden waren. Das Fenster öffnete sich zunächst nicht. Eine Backup-Suche der Systemumgebung ermöglichte die Ausführung der Anwendung im neu erstellten Image. Beim ersten Versuch, Autorun zu aktivieren, wurde das Fehlen des Run-Werts fälschlicherweise als Fehler interpretiert. Die Verarbeitung des HRESULT-Codes wurde korrigiert und das Skript wurde in einem sauberen Profil wiederholt. Die Neuinstallation von Runtime auf einem Computer, auf dem WebView2 vollständig fehlt, wird nicht gesondert bestätigt. Der Versuch, die Legacy-Registrierung im ersten Image zu entfernen, führte zum Microsoft Edge Update-Fehler `0x80040902`; Es handelte sich um ein Image mit bereits vorhandenen Runtime-Dateien.

**Artefakt.** `QuickSpace_1.0.0_x64-setup.exe`, 300.951.473 Bytes. SHA-256 `1EEEF32CBDEB6D714316A6F8B605115F3AFE2694BBF563FC426FD5D24A5638C6`. Das Ergebnis der Authenticode-Prüfung ist `NotSigned`.

**Native Skalierung, 8. Dezember 2026.** Auf dem physischen Monitor DISPLAY1 werden nacheinander vier Systemskalen eingestellt. In jedem Modus ruft der Hotkey über einem anderen aktiven Fenster QuickSpace mit einer isolierten Sammlung von 500 Karten auf. Abmessungen werden durch `GetWindowRect` im Kontext von Per-Monitor DPI Aware V2, DPI – bis `GetDpiForWindow` ermittelt.

| Windows-Skalierung | Fenster-DPI | Fenstergröße in physischen Pixeln | WebView2-Bereichsgröße in CSS-Pixeln |
|---|---:|---:|---:|
| 100% | 96 | 720 × 600 | 720 × 600 |
| 125% | 120 | 900 × 750 | 720 × 600 |
| 150% | 144 | 1080 × 900 | 720 × 600 |
| 200% | 192 | 1440 × 1200 | 720 × 600 |

In allen Modi öffnete sich das Fenster in der Mitte des Arbeitsbereichs der ausgewählten Anzeige. Die gesamte untere Zeile ist sichtbar und es gibt keinen horizontalen Überlauf. Bei der Eingabe von „Projekt 123“ blieb eine Karte übrig, beim Löschen wurden alle 500 zurückgegeben. Die Schaltflächen „Einstellungen“ und „Dialog schließen“ verarbeiteten die Klicks. Nach dem Durchlauf wird DISPLAY1 wieder auf 100 % gesetzt. Durch erneutes Ablesen der Einstellungen wurde der Originalmaßstab aller drei Anzeigen bestätigt. Stufe 8 ist abgeschlossen. (RU: «Проект 123»)

### 7. Dezember 2026 – Stufe 7

Unter Windows 11 x64 wurden 17 Rust-Tests (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), ein Vite-Build und ein Tauri-Release-Build abgeschlossen. Zwei neue Tests überprüfen die Position am Cursor und am oberen Rand des Arbeitsbereichs bei 150 % Zoom sowie den Inhalt des Backups, bevor der Import bestätigt wird.

| Überprüfen | Ergebnis |
|---|---|
| Ändern von Thema, Deckkraft, Breite, Höhe und Position in WebView2 | Das Erscheinungsbild-Thema wurde erfolgreich geändert. Mit einer Breite von 640 und einer maximalen Höhe von 480 logischen Pixeln erreichte WebView die angegebene Breite und erfüllte die Höhenbeschränkung. Der geladene JSON enthielt die ausgewählten Werte. |
| Kombinationsregistrierung und Konflikt | Auf `Ctrl+Alt+F8` einstellen. Der Test dauerte `Ctrl+Alt+F9` vorab über Windows. Ein Ersetzungsversuch ergab einen Fehler, aber die gespeicherten und registrierten Kombinationen blieben bestehen `Ctrl+Alt+F8`. |
| Export-, Stornierungs- und Importfehler | Die Systemdialoge zum Speichern und Auswählen einer Datei, Abwählen und Abbrechen des Ersetzens, Fehler bei unbekannter Datenschemaversion und bei einem Schlüsselkonflikt für die importierte Konfiguration wurden überprüft. Der Hash der Arbeitsdatei blieb bei Fehlern erhalten. |
| Zurücksetzen und Wiederherstellen | Durch das Zurücksetzen wurden die Breite auf 720 und der Standardschlüssel zurückgesetzt, wobei die UUID der Karte erhalten blieb. Durch den umgekehrten Import des exportierten JSON wurde die ursprüngliche Datei Byte für Byte wiederhergestellt. Die Sicherungskopie entsprach dem Zustand unmittelbar vor dem Import. Nach einem Neustart wurde die ausgewählte Kategorie wiederhergestellt. |
| Explorer und Tablett | Das Test-Build-Datenverzeichnis wird geöffnet. Die Fachelemente öffneten das Formular zum Hinzufügen und Festlegen. Der Befehl „Exit“ schloss den Vorgang normal ab. |
| Starten Sie zuerst Windows und melden Sie sich an | In einer separaten Windows-Sandbox wird die reguläre Release-EXE überprüft. Zuerst war Autorun deaktiviert. Durch Klicken auf „Aktivieren“ wurde ein Starteintrag mit dem Pfad zur EXE-Datei und dem Argument `--autostart` erstellt. Nach dem Neustart des Gastbetriebssystems und der erneuten Anmeldung erschien der Prozess in der Benutzersitzung mit einem ausgeblendeten Fenster. Beim Neustart wurde dieses Fenster angezeigt. Durch Deaktivieren der automatischen Ausführung über das native Taskleistenmenü wurde der Windows-Eintrag entfernt. |

Das Gast-Image enthielt WebView2-Dateien, die Anwendung meldete jedoch zunächst, dass die Runtime fehlte. Zur Kontrolle haben Sie im Gastprofil explizit über `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` das Verzeichnis der installierten Engine angegeben. Nach der Überprüfung ist die einmalige Sandbox abgeschlossen. Tests des Hauptdesktops wurden mit einer separaten Anwendungs-ID und Testsammlung durchgeführt.

### 7. Dezember 2026 – Stufe 6

Unter Windows 11 x64 haben wir 15 Rust-Tests (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), einen Vite-Build und einen EXE-Build ausgeführt. Der neue Verlaufstest testete das Limit von zehn Datensätzen, indem er einen gespeicherten Pfad einmal öffnete, die Aufzeichnung deaktivierte und Lieblingskarten löschte und speicherte. Die Release-EXE-Datei hat die integrierte Schnittstelle selbstständig geladen und normal über die Taskleiste beendet.

Funktionale Skripte werden in WebView2 mit einem separaten Profil ausgeführt. Die ursprüngliche Sammlung umfasste 14 Karten, darunter ein Verzeichnis mit Kyrillisch und einem Leerzeichen, einen Pfad mit fehlendem Laufwerksbuchstaben und eine nicht vorhandene UNC-Ressource bei `127.0.0.1`.

| Szenario | Beobachtetes Ergebnis |
|---|---|
| Fügen Sie über das Menü eine Karte zu Ihren Favoriten hinzu, gehen Sie zur Registerkarte „System“, starten Sie neu und deaktivieren Sie sie. | Auf der Registerkarte wurde dieselbe Karte angezeigt. Die Kategorie-UUID und die Sammlungsgröße bleiben erhalten. Durch Deaktivieren des Kontrollkästchens wurden die Favoriten in einen leeren Zustand zurückversetzt. |
| Öffnen Sie einen unzugänglichen Pfad und wählen Sie dann mit der Eingabetaste ein vorhandenes Verzeichnis aus. Überprüfen Sie die Registerkarte mit dem zuvor ausgefüllten Verlauf. | Der Öffnungsfehler wurde im Fenster angezeigt und die Öffnungszeit des fehlenden Pfads wurde leer gelassen. Der Explorer hat das ausgewählte Verzeichnis geöffnet. Nach einer erfolgreichen Eröffnung wurde seine Karte die erste in einer Liste von zehn Karten. |
| Deaktivieren Sie den Verlauf, löschen Sie ihn, öffnen Sie die Karte erneut und starten Sie die EXE-Datei neu. Aktivieren Sie dann die Verlaufsaufzeichnung. | Bei Deaktivierung verschwand die Registerkarte. Nach den Aufräumarbeiten und der Wiedereröffnung blieben die Öffnungstermine leer. Nach dem Einschalten erschien eine leere Registerkarte. |
| Schalten Sie die Kachel in den Kompaktmodus und listen Sie sie auf. Starten Sie die Anwendung neu. | Im Kompaktmodus betrug die Symbolgröße 18 logische Pixel. In der Listenzeile wurde der gespeicherte Pfad angezeigt. Nach einem Neustart wurde die Liste wiederhergestellt. |
| Zeigen Sie Karten mit fehlendem Laufwerksbuchstaben und einem nicht zugänglichen Netzwerkverzeichnis an. | Beide waren mit „Nicht verfügbar“ gekennzeichnet. Das physische Entfernen eines USB-Laufwerks wurde in diesem Test durch einen fehlenden Laufwerksbuchstaben simuliert. |
| Senden Sie Verknüpfungen und Navigationstasten über das WebView2-Protokoll. | Suchfokus überprüft, Formular und Einstellungen öffnen, durch Tabs und Karten navigieren, Enter, Tab und Esc. Im geöffneten Formular hat die Kombination der Tabulatorwechsel den Kontext nicht verändert. |

Der erste Durchlauf zeigte die Abhängigkeit von Enter von der Standardschaltflächenaktivierung in WebView2. Nach der expliziten Verarbeitung des Schlüssels wurden in einem zweiten Durchlauf sowohl der Öffnungsfehler als auch der erfolgreiche Start des Explorers überprüft.

### 7. Dezember 2026 – Stufe 5

Das Team führte 14 Rust-Tests unter Windows 11 x64 durch, darunter zwei neue CRUD-Tests für Verknüpfungsoperationen und Sortierung. Der Befehl `npm.cmd run tauri -- build --no-bundle` erstellte das Vite-Frontend und eine eigenständige EXE-Datei. Für Funktionstests wurde eine zweite EXE-Datei mit separater Anwendungskennung und Verzeichnissen mit Leerzeichen und kyrillischen Zeichen verwendet. Der normale Release-Build hat auch die Schnittstelle in WebView2 geladen und über das Tray abgeschlossen.

| Szenario | Ergebnis |
|---|---|
| Geben Sie einen vorhandenen Pfad ein, wählen Sie ein Symbol und eine Farbe aus und ändern Sie den Namen. Fügen Sie denselben Pfad erneut hinzu. | Der Name wurde aus dem Pfad ersetzt, die Vorschau wurde aktualisiert. Die zweite Karte erschien erst, nachdem die Warnung bestätigt wurde. |
| Klicken Sie im Formular auf „Ordner auswählen...“, wählen Sie im Systemdialog einen Unterordner aus und speichern Sie. Klicken Sie dann auf die übergeordnete Verzeichniskarte. | Der ausgewählte Pfad und Name werden im Formular angezeigt. Ein Klick auf die gespeicherte Karte öffnete das richtige Verzeichnis im Explorer und versteckte den Launcher. |
| Zeigen Sie das Fenster erneut an und ziehen Sie den Ordner mit der Maus aus dem geöffneten Explorer hinein. | Es öffnet sich ein Formular mit dem tatsächlichen Pfad und Namen des Ordners. Nach dem Speichern und Neustart war die Verknüpfung in der Sammlung vorhanden. |
| Ziehen Sie die Karte und wiederholen Sie dann die Geste, während die Suche aktiv ist. | Nach der ersten Übertragung änderte sich die gespeicherte Bestellung. Die Reihenfolge wurde während der Durchsuchung aufrechterhalten. Der Rust-Test testete separat die Permutation innerhalb der Kategorie, während die Positionen der verbleibenden Karten erhalten blieben. |
| Kopieren Sie über das Kontextmenü den Pfad, verschieben Sie die Verknüpfung in eine Kategorie, ändern Sie den Pfad in „fehlend“, brechen Sie den Löschvorgang ab und bestätigen Sie ihn. Versuchen Sie, eine reguläre Datei hinzuzufügen. | Die Zwischenablage enthielt den genauen Pfad. Der Kategoriewechsel blieb bestehen. Unzugänglicher Pfad erfordert Bestätigung. Abbrechen hat die Karte gespeichert, Bestätigung hat das Etikett gelöscht. Die Steuerdatei verbleibt mit dem ursprünglichen Inhalt auf der Festplatte. Bei einer regulären Datei zeigte das Formular einen Fehler an. |

Beim Neuaufbau fehlte die entpackte Abhängigkeitsdatei im temporären Cache von Cargo. Die Pakete wurden aus dem vorhandenen `Cargo.lock` in einem separaten Cache unter `src-tauri/target/` wiederhergestellt, danach wurde `cargo test --manifest-path src-tauri/Cargo.toml --offline --locked` übergeben. Im Windows-Systemdialogtest wurde für ein Listenelement und eine Schaltfläche dieselbe AutomationId gefunden. Die Prüfung wählt die Schaltfläche nach Steuerelementtyp aus und bestätigt die Rückgabe des Pfads zu WebView2.

### 7. Dezember 2026 – Stufe 4

Unter Windows 11 x64 bestanden 12 Rust-Tests (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), Vite-Build und EXE-Build bis `tauri build --no-bundle`. Die normale Release-EXE-Datei hat die Schnittstelle und Konfiguration in WebView2 geladen und wurde normal über die Taskleiste beendet.

Funktionstests wurden an einer Baugruppe mit einer separaten Anwendungs-ID durchgeführt. Verwenden Sie zur Wiederholung einen separaten Tresor mit einer v1-Gliederung, zwei Kategorien und zwei Karten, jeweils eine.

| Aktion | Beobachtetes Ergebnis |
|---|---|
| Suchen Sie auf der Registerkarte „Arbeit“ nach „Archiv“ nach Name, Pfadfragment `Photos` und Kategorie „Rest“, ändern Sie die Groß-/Kleinschreibung und fügen Sie Leerzeichen hinzu. Geben Sie eine Zeichenfolge ohne Übereinstimmungen ein und löschen Sie dann die Suche. (RU: «Архив», «Работа», «Отдых») | Für jedes der drei Felder wurde eine Karte aus einer anderen Kategorie gefunden. Wenn es keine Übereinstimmungen gibt, wird „Keine Ordner gefunden“ angezeigt. Nach der Reinigung ist die Karte „Berichte“ aus „Arbeit“ wieder sichtbar. (RU: «Отчёты», «Папки не найдены») |
| Erstellen Sie eine Kategorie, ändern Sie ihren Namen und ihre Farbe, ziehen Sie die vorhandene Kategorie an der Markierung und löschen Sie dann die Kategorie „Arbeit“ mit Bestätigung. Starten Sie die Anwendung neu. (RU: «Работа») | Die gespeicherte Farbe und Reihenfolge werden überprüft. Für „Berichte“ wurde der Wert `categoryId` zu `null`. Nach einem Neustart sind beide Karten unter „Alle“ sichtbar und die leere Kategorie zeigt ihre Meldung an. |
| Öffnen Sie eine Karte mit einem fehlenden lokalen Pfad. | Im Fenster wird eine Meldung angezeigt, dass das Verzeichnis nicht verfügbar ist. |
| Öffnen Sie eine Konfiguration mit 80 Karten und 20 Kategorien. | Wenn der Fokus in der Suche angezeigt wird, beträgt die Höhe des Fensters 600 logische Pixel. Die Liste der Karten scrollt vertikal, die Tabs scrollen horizontal. |

### 7. Dezember 2026 – Stufe 3

`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked` hat 11 Tests abgeschlossen. Alle bestanden, einschließlich sieben neuer Speichertests. Dateibeschädigung, gleichzeitige Schreibvorgänge und Blockierungsvorgänge wurden in separaten temporären Verzeichnissen ausgeführt.

| Szenario | Ergebnis |
|---|---|
| Neustart | Nachdem die Kategorie erstellt wurde, las die neue Speicherinstanz dieselbe UUID und denselben Namen. Das Backup enthielt die vorherige Konfiguration. |
| Modelle und Versionen | Eine gespeicherte Karte mit einem unzugänglichen UNC-Pfad durchlief einen Lese- und Serialisierungszyklus. Ungültige Felder, Links und doppelte UUIDs werden abgelehnt. Der Dispatcher liest v1 und lehnt unbekannte Versionen ab, einschließlich Versionen oberhalb des u32-Bereichs. |
| Erholung | Nachdem die Hauptdatei beschädigt wurde, wurden die ursprünglichen Bytes separat gespeichert und die Arbeitsdaten aus einer Kopie wiederhergestellt. Die Wiederherstellung ohne die Hauptdatei wurde ebenfalls getestet. Bei zwei beschädigten Dateien und einer nicht unterstützten Version wird die Aufzeichnung blockiert. |
| Konflikt und Schreibfehler | Nach 12 gleichzeitigen Abfragen blieben alle Kategorien mit unterschiedlichen Seriennummern erhalten. Das Blockieren der Dateiersetzung mit Windows-Tools führte zu einem strukturierten Fehler. Der ursprüngliche JSON blieb erhalten, die Wiedergabe erfolgte nach Aufhebung der Sperre. |
| Release EXE | Vite und Tauri haben den Antrag zusammengestellt. Bei zwei aufeinanderfolgenden Starts erhielt WebView2 über IPC ein v1-Schema ohne Ordner und Kategorien. Die Sicherungskopie war vorhanden, der SHA-256 der Hauptdatei stimmte beim Neustart überein. Beide Prozesse wurden mit dem Code 0 aus der Taskleiste beendet. |

### 6.–7. Dezember 2026 – Stufe 2

Die Prüfungen wurden unter Windows 11 x64 mit WebView2 durchgeführt. Das Testexemplar der Endmontage wurde mit dem „Exit“-Befehl, Exit-Code 0, aus dem Tray beendet.

Am 7. Dezember haben wir `cargo fmt --check`, vier Unit-Tests und den Release-Build von Tauri erneut bestanden. Für die resultierende EXE-Datei wurden das Startfenster, das Empfangen der Version über IPC, das Ausblenden mit dem Button, das Einblenden mit dem globalen Schlüssel und das Verlassen der Taskleiste separat überprüft. Der SHA-256 der gescannten Datei ist `45E549F5281520947956DD04A1EC0BE2D1A958B52CEB0543369B3D4714038256`.

| Szenario | Beobachtung |
|---|---|
| Globaler Schlüssel | Windows hat die Ctrl+Alt+Space-Registrierung abgelehnt, auch wenn QuickSpace gestoppt wurde. Ctrl+Alt+Shift+Space ist in der Schnittstelle ausgewählt. Mit dieser Verknüpfung wurde das Fenster angezeigt und ausgeblendet. Ein wiederholter Versuch, eine besetzte Kombination auszuwählen, rettete die funktionierende. |
| Tablett und Fokus | Getestet wurden zwei aufeinanderfolgende Klicks auf das echte Symbol im Benachrichtigungsbereich, die Befehle „QuickSpace öffnen“ und „Beenden“. Als ich den Fokus auf das Kontextmenü verlagerte, verschwand der Launcher. Unter den Taskleistenschaltflächen gibt es keine separate QuickSpace-Schaltfläche. |
| Lebenszyklus | Versteckt mit der Taste, Esc und der Systemschließanforderung überprüft. Die zweite EXE-Datei wurde mit Code 0 beendet und zeigte das erste Prozessfenster. |
| Entdecker und Dialog | Im Systemdialog wird das Verzeichnis „QuickSpace – Ordner prüfen“ ausgewählt. Die Übereinstimmung des offenen Pfades wurde über Windows Shell überprüft. Nach dem Öffnen verschwand der Launcher. Abbrechen und Globalschlüssel bei der Auswahl überprüft. Bei der Eingabe eines fehlenden Pfades zeigte Windows eine Meldung an, der Launcher blieb sichtbar. (RU: «Проверка QuickSpace — папка») |
| Geometrie | Auf drei physischen Displays erschien bei 100 % das 720x360-Fenster in der Mitte der 1920x1032-, 2560x1392- und 1080x2512-Arbeitsbereiche, einschließlich negativer Koordinaten. Die Skalen 125 %, 150 % und 200 % werden durch einen Berechnungstest überprüft. Die Überprüfung von WebView2 auf diesen Systemskalen bleibt in der Matrix der Stufe 8. |
| Autotests Rust | Die vier Tests umfassen Zentrierung, Größenbeschränkungen, ungültige Pfade und die Unterscheidung zwischen Verzeichnis, Datei und fehlendem Pfad. Der Wiederholungsbefehl lautet `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline`, wenn der Cache voll ist. |

### 6. Dezember 2026 – Stufe 1

Quellumgebung – Windows 11 Education x64, Build 26300, WebView2 Runtime 158.0.4370.61, System Node.js 21.7.3 und npm 10.5.0. Vite 8.4.1 erfordert Node.js `^20.19.0 || >=22.12.0`. Node.js 24.22.3 ist für die Entwicklung über den lokalen Laufzeitcodex verfügbar. Als ich zum ersten Mal nachschaute, fehlten Rust, MSVC und die Windows SDK-Bibliotheken in den Standardpfaden.

| Überprüfen | Ergebnis |
|---|---|
| Integrität der technischen Spezifikationen | Beide Dateien haben SHA-256 `2B0D7F014BA366ECFE475F8580B09BBC4CC27033C65B2759C6C07BAB3E082764`. |
| Frontend-Abhängigkeiten | `npm ci` unter Node.js 24.22.3 wird über eine Sperrdatei ausgeführt. Beim ersten Durchlauf des Systems `npm.cmd` wurde Knoten 21 aus seinem Verzeichnis ausgewählt und `EBADENGINE` zurückgegeben. Für reine Tests wird die npm-CLI über einen kompatiblen Node 24 ausgeführt. |
| Build- und Entwicklungsserver | Vite 8.4.1 vereinte HTML, CSS, JS und SVG. Anfragen an `/`, `/main.js`, `/styles/base.css` und `/assets/logo.svg` gaben HTTP 200 auf `127.0.0.1:1420` zurück. |
| Browser-Rendering | Ein separates Edge-Profil testete den russischen Header, das Erscheinungsbild von SVG von Lucide und den Browsermodus ohne IPC. |
| Native Umgebung | Visual Studio Build Tools 2022 (17.14.37906.3), MSVC 14.44 und Windows SDK 10.0.26100.0 installiert. Getestet x64 `kernel32.lib` und `rc.exe`. Endgültige `tauri info` bestätigte MSVC, WebView2, rustup 1.29.3, Rust/Cargo 1.100.1, Ziel x64 MSVC und vereinbarte Versionen Tauri. |
| Release EXE | `tauri build --no-bundle` mit Code 0 beendet. AMD64 PE mit einer Größe von 8.901.120 Bytes empfangen. Wenn Vite ausgeschaltet ist, ist das QuickSpace-Fenster geöffnet. WebView2 geladen `http://tauri.localhost`, zeigte russischen Titel, lokales Logo, Lucide-Symbol und „Version 1.0.0“ über IPC. Das Schließen des Fensters beendete den Vorgang mit Code 0. |
| Entwicklungsmodus | `tauri dev` habe Vite gestartet und EXE selbst debuggt. Im nativen Fenster, der Quelle `http://127.0.0.1:1420`, werden der gleiche Text, das gleiche Symbol und die gleiche Version überprüft. Nach einem normalen Herunterfahren wurde die CLI mit Code 0 beendet. Der Vite-Port und die temporären WebView2-Inspektionsports wurden frei. |
| Testziel Rust | `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml` hat ein Testziel gesammelt. In der Initialisierungsphase gibt es 0 Unit-Tests. Tests von Modellen und Operationen werden zusammen mit der Implementierung in den Phasen 3 und 5 erscheinen. |

JS API und CLI Tauri 2.13.0 und Lucide 1.88.0 installiert. Für Schritt 5 wird SortableJS benötigt. Tauri 2.13.0 und Tauri-Build 2.8.0 sind in Cargo.lock behoben. Beide Kisten weisen einen Rostgrad von mindestens 1,92 auf. Rust und Cargo 1.100.1 werden mit dem Minimalprofil in einem temporären Verzeichnis installiert. `cargo metadata --offline --locked --no-deps` bestätigte die Version, das Binärziel und das Manifest der Anwendung.

Die Kriterien der Stufe 1 wurden erfüllt. Für Stufe 8 sind Tests der Installation unter sauberem Windows und der daraus resultierenden Matrix von Systemszenarien geplant.

### Wiederholen Sie den Test mit provisorischen Werkzeugen

Auf diesem Computer können Sie im Codex-Terminal dieselbe Umgebung für den aktuellen PowerShell-Prozess erneut auswählen. Verwenden Sie beim Bereinigen des temporären Systemverzeichnisses eine normale Rust-Installation von [README](../readme/README.de.md).

```powershell
$node24 = (Get-Command node.exe -All | Where-Object Source -like '*CodexPrimaryRuntime*' | Select-Object -First 1).Source
$rustTools = Join-Path $env:TEMP 'quickspace-stage1-rust-01a24c98'
$env:CARGO_HOME = Join-Path $rustTools 'cargo'
$env:RUSTUP_HOME = Join-Path $rustTools 'rustup'
$env:Path = (Join-Path $env:CARGO_HOME 'bin') + ';' + (Split-Path $node24) + ';' + $env:Path
$npmCli = Join-Path (Split-Path (Get-Command npm.cmd).Source) 'node_modules/npm/bin/npm-cli.js'
& $node24 $npmCli ci
& $node24 $npmCli run tauri -- dev
```

## 1.2.0 · 2026-12-09

Unter Windows 11 geprüft. Im Installationsprogramm ist Englisch voreingestellt. Der Wechsel zwischen allen 15 Sprachen und die Beibehaltung der Auswahl nach einem Neustart wurden getestet.
