# Record of changes

[English](CHANGELOG.en.md) · [普通话](CHANGELOG.cmn.md) · [हिन्दी](CHANGELOG.hi.md) · [Español](CHANGELOG.es.md) · [العربية الفصحى](CHANGELOG.ar.md) · [Français](CHANGELOG.fr.md) · [বাংলা](CHANGELOG.bn.md) · [Português](CHANGELOG.pt.md) · [Bahasa Indonesia](CHANGELOG.id.md) · [اردو](CHANGELOG.ur.md) · [Русский](CHANGELOG.ru.md) · [Deutsch](CHANGELOG.de.md) · [日本語](CHANGELOG.ja.md) · [Naijá](CHANGELOG.pcm.md) · [مصرى](CHANGELOG.arz.md)

[QuickSpace README](../docs/readme/README.pcm.md)

## 1.2.0 · 2026-12-09

Pick one out of 15 languages for di first installer screen. English na di default. You fit change di language later for Settings.

## How to clear di collection

- For Settings → Data, choose “Clear collection…” and confirm. QuickSpace save full JSON for di `exports` subfolder inside di settings folder before e remove cards and categories. If export fail, your collection still dey. Choose “Import JSON…” to bring am back.

## 1.1.3

- Category tabs now wrap to new lines to fit di window width. Wen dem reach di height limit, di list scroll up and down together with di cards.
## 1.1.2

- Di folder and shortcut forms now show all 20 icons at once. Preview show di selected icon and colour. Cards and categories share 24 preset colours.
## 1.1.1

- Right-click for di background or launcher buttons no open browser menu again. Cards still get shortcut actions and text fields get normal editing commands.

## 1.1.0

- “Add shortcut” now dey beside “Add folder” for local Windows programs and websites. These cards support categories, favourites, history and collection transfer through JSON.
## 1.0.2

- For “Data”, you fit turn on “Favourites” separately. Both system tabs hide for new profile and opening history dey off. Update keep di saved history setting.

## 1.0.1

- Dem remove “Open folder in Explorer” from di top bar and remove di command wey open directory just once.
## 1.0.0 — 8 December 2026

### Stage 8. Build for distribution

- Dem test native Windows scales 100%, 125%, 150% and 200% for physical monitor. Window stay for centre of work area, and search and settings work at all four scales.
- Dem build Russian-language NSIS installer for Windows x64 with offline WebView2 package and add instructions for installation, removal and building.
- Search and tab switching dey faster for large collections. Di app prepare search strings wen e load configuration and reuse DOM nodes for di cards.
- Dem fix startup wen di system WebView2 registration stale. Automatic startup handle clean Windows profile and register for di current user. Windows remove di startup command wen person uninstall di app.

### Stage 7. Settings and Windows integration

- Dem add five settings sections. Theme, window geometry, background opacity, open/focus behaviour, last tab and global shortcut stay saved. If new shortcut registration clash, di previous one still work.
- For first launch, di app offer automatic startup. From di tray, you fit open di add form, open settings and switch startup with Windows on or off.
- Export and import use system dialogs. Before replacement, di app check data and make backup. Reset keep categories, cards and history.

### Stage 6. Favourites, history and navigation

- Dem add “Favourites” and “Recent”. History keep up to ten shortcuts wey open successfully. You fit turn off recording or clear di saved history.
- Settings get tile view, compact view and list with paths. Di app restore di selected view wen e start.
- Background check mark visible cards wey no dey available. Arrow keys move focus through di actual grid. Local shortcuts open search, categories, add form and settings.

### Stage 5. Manage cards

- You fit add shortcut through system dialog, by typing path or by dragging folder from Explorer. Di form suggest folder name and give category choice, 20 icons, colour samples and custom colour with preview.
- From di right-click menu, open folder, copy path, edit card, move am to category or delete shortcut. Storage tell duplicate path, unreachable folder and regular file apart.
- Di order stay saved after dragging cards. Sorting within one category keep di other cards for their positions in di full collection.

### Stage 4. Main interface

- Dem add search by folder name, path and category, tabs with colour marks and card grid. Clearing search bring back di selected tab.
- For category editor, you fit change tab name, colour and order. Wen person remove category, im shortcuts stay for collection.
- Di card open di saved folder for Explorer. If path no dey available, window show message. Window height adjust to content up to 600 logical pixels, and long grid scroll.

### Stage 3. Data model

- Dem add models for settings, categories and cards for schema v1 and check UUID, references, order and values. Loading saved cards no need to access di drives and network folders wey di paths point to.
- Wen di app start, di interface read configuration through Rust. Dem add typed command to create categories for di next stage.
- Writing JSON use temporary file, atomic replacement and backup. Recovery keep di damaged original.

### Stage 2. Connect di app to di system

- Frameless window open inside work area of active monitor. Tray icon and global shortcut show or hide am. Another launch activate di existing instance.
- If Windows reject di default shortcut, you fit choose another one for dis session. Register di new one before releasing di old one.
- Di native folder picker open di selected directory for Explorer. Launcher stay visible while person choose folder. “Exit” for tray end di process.

### Stage 1. Set up di project

- Dem add basic Tauri 2 window, Russian start page in HTML/CSS and Vanilla JavaScript, local logo and Lucide icon.
- Dem set up Vite build, version reading from Tauri and separate security policies for development and di bundled frontend.
- Dem prepare architecture, roadmap of eight stages, instructions for developers and test log.
- On 6 December 2026, dem test Tauri dev startup on Windows 11 x64, standalone release EXE with Vite off, version reading through IPC and normal window close.
