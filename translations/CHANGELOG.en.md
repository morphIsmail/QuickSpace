# History of changes

[English](CHANGELOG.en.md) · [普通话](CHANGELOG.cmn.md) · [हिन्दी](CHANGELOG.hi.md) · [Español](CHANGELOG.es.md) · [العربية الفصحى](CHANGELOG.ar.md) · [Français](CHANGELOG.fr.md) · [বাংলা](CHANGELOG.bn.md) · [Português](CHANGELOG.pt.md) · [Bahasa Indonesia](CHANGELOG.id.md) · [اردو](CHANGELOG.ur.md) · [Русский](CHANGELOG.ru.md) · [Deutsch](CHANGELOG.de.md) · [日本語](CHANGELOG.ja.md) · [Naijá](CHANGELOG.pcm.md) · [مصرى](CHANGELOG.arz.md)

[QuickSpace README](../docs/readme/README.en.md)

## 1.2.0 · 2026-12-09

Choose one of 15 languages on the first installer screen. English is selected by default. You can change the language later in Settings.

## Clearing the collection

- In Settings → Data, select “Clear collection…” and confirm. QuickSpace saves a full JSON export in the `exports` subfolder of the settings folder before removing cards and categories. If the export fails, the collection stays intact. Use “Import JSON…” to restore the saved file.

## 1.1.3

- Category tabs are moved to the next lines along the width of the window. When the maximum height is reached, the list scrolls vertically along with the cards.
## 1.1.2

- In forms for folders and shortcuts, all 20 icons are visible at once. The selected icon and color are displayed in the preview. Cards and categories use a single set of 24 pre-made colors.
## 1.1.1

- Right-clicking the background and launcher buttons no longer opens the browser menu. An action menu with a shortcut is available on cards, and standard editing commands are available in text fields.

## 1.1.0

- Next to adding a folder, there is now an “Add Shortcut” button for local Windows programs and websites. These cards support categories, favorites, history, and collection transfer via JSON.
## 1.0.2

- In the “Data” section, you can separately enable the “Favorites” tab. In the new profile, both system tabs are hidden, and the opening history is turned off. When updating, the saved history setting is used.

## 1.0.1

- The “Open folder in Explorer” button and the associated one-time directory opening command have been removed from the top panel.
## 1.0.0 - December 8, 2026

### Step 8: Build for Distribution

- Tested native Windows scales of 100%, 125%, 150% and 200% on a physical monitor. The window maintains its position in the center of the work area, search and settings are available at all four scales.
- A Russian-language NSIS installer for Windows x64 with a standalone WebView2 package has been compiled. Added installation, removal and assembly instructions.
- Searching and switching tabs on large collections has been accelerated. Search strings are prepared when the configuration is loaded, and cards reuse their DOM nodes.
- Fixed startup with outdated registration of the WebView2 system environment. Autorun correctly handles a clean Windows profile and registers for the current user. When you uninstall an application, Windows clears its startup command.

### Stage 7. Settings and integration with Windows

- Five settings sections have been added. The theme, window geometry, background opacity, open and focus behavior, last tab, and global combination are preserved. If there is a registration conflict, the previous combination continues to work.
- The first launch prompts you to enable autorun. From the tray you can open the add form, go to settings and switch the launch along with Windows.
- Export and import use system dialogs. Before replacement, the application checks the data and creates a backup copy. Resetting the settings saves categories, cards and history.

### Stage 6. Favorites, history and navigation

- Added "Favorites" and "Recent" tabs. The history stores up to ten successfully opened shortcuts. You can turn off recording and clear the saved history.
- Tile, compact mode and list with paths are available in the settings. The display mode is restored after startup.
- Visible cards receive an unavailable indicator after a background check. Arrows move focus around the actual grid, local shortcuts open search, categories, add form and settings.

### Stage 5. Card management

- Adding a shortcut from the system dialog, using the entered path and dragging it from Explorer. The form offers a folder name, category selection, 20 icons, a palette and a custom color with preview.
- The context menu allows you to open a directory, copy a path, change a card, move it to a category, or delete a shortcut. The repository distinguishes between a duplicate path, an inaccessible directory, and a regular file.
- The order of the cards is maintained after dragging. Sorting within a category preserves the positions of the remaining cards in the overall collection.

### Stage 4. Main interface

- Added search by folder name, path and category, tabs with color labels and a grid of cards. Clearing the search restores the selected tab.
- In the category editor you can change the name, color and order of the tabs. After deleting a category, its shortcuts remain in the collection.
- The card opens the saved directory in Explorer. If the path is not available, the window displays a message. The window height adjusts to the content up to 600 logical pixels, and the long grid scrolls.

### Stage 3. Data model

- Added models of settings, categories and v1 schema cards, checking UUID, connections, order and values. Loading saved cards does not require accessing the drives and network folders specified in their paths.
- When launched, the interface reads the configuration via Rust. Added a typed category creation command for the next stage.
- The JSON entry uses a temporary file, atomic replacement, and backup. Recovery preserves the damaged original.

### Stage 2. System integration

- A frameless window opens in the active monitor's work area. Tray and global key toggle visibility. Restarting will activate the existing instance.
- If Windows rejects the default combination, you can choose a different one for the current session. A new registration precedes the release of the previous one.
- The native selection dialog opens the directory in Explorer. While the user selects a folder, the launcher remains visible. The "Exit" command in the tray ends the process.

### Stage 1. Initialization

- Added Tauri 2 base window, Russian start page in HTML/CSS and Vanilla JavaScript, local logo and Lucide icon.
- Configured Vite build, reading version from Tauri and separate security policies for development and built-in frontend.
- An architecture, an eight-phase roadmap, development instructions, and a review log have been prepared.
- On December 6, 2026, on Windows 11 x64, launch via Tauri dev, independent launch of release EXE with Vite turned off, receipt of the version via IPC and regular closing of the window were tested.
