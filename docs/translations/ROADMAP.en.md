# Development stages

[English](ROADMAP.en.md) · [普通话](ROADMAP.cmn.md) · [हिन्दी](ROADMAP.hi.md) · [Español](ROADMAP.es.md) · [العربية الفصحى](ROADMAP.ar.md) · [Français](ROADMAP.fr.md) · [বাংলা](ROADMAP.bn.md) · [Português](ROADMAP.pt.md) · [Bahasa Indonesia](ROADMAP.id.md) · [اردو](ROADMAP.ur.md) · [Русский](ROADMAP.ru.md) · [Deutsch](ROADMAP.de.md) · [日本語](ROADMAP.ja.md) · [Naijá](ROADMAP.pcm.md) · [مصرى](ROADMAP.arz.md)

[QuickSpace README](../readme/README.en.md)

The order corresponds to §32 [project specification](SPEC.en.md). To proceed to the next stage, a working build and the result of the checks in [test log](TESTING.en.md) are required.

| Stage | Tasks | Completion Criteria |
|---|---|---|
| 1. Initialization | Check Windows and tools, commit the architecture, build a basic Tauri 2 window with Vite, connect local resources and configure dev/release. | Dependencies are installed using lock files. Vite collects resources. Tauri launches a dev window. The assembled EXE opens a Russian page in WebView2 after stopping Vite. |
| 2. System integration | A pop-up window without a border, on top of windows, outside the taskbar. Tray, global Ctrl+Alt+Space, close to tray, activate existing instance, open directory in explorer. | Clicking on the tray and repeating the combination switches the window. Running it again will activate one process. "Exit" completes it. Selecting an existing folder opens File Explorer. The error leaves the window visible. The position and size fit into the working area of ​​the active monitor. |
| 3. Data model | Rust models, typed commands, UUIDs, validation, schema versioning and migrations, Tauri data directory, change serialization, secure replacement and JSON backup. | Autotests cover empty configuration, validation and migrations, recording, concurrent changes and recovery. The damaged file is saved. Writes are blocked for unknown future schema versions. Restarting saves the data. |
| 4. Main interface | Top bar, search with clearing, tabs, managing categories and their order, grid, bottom bar, empty states and notifications. Actions are connected as soon as the corresponding commands are ready. | First launch without examples. Categories are created and changed, deleting unlinks cards. Search by name, path and category works between tabs with Cyrillic, Latin, case and spaces. Clearing restores the tab. Focus is visible, lists are scrolled. |
| 5. Card management | Folder selection by system dialog, manual path, external drop Tauri, forms with preview, Lucide icons and palette, editing, deleting a shortcut, menu and SortableJS sorting. | All three adding methods work. Duplicate and temporarily unavailable path require confirmation. One click opens the catalog. Drag and drop maintains order without accidental opening, search disables sorting. CRUD is covered with tests. Removing a shortcut preserves the actual folder. |
| 6. Additional features | Favorites, recent, disable and clear history, three types of cards, asynchronous path checking, local hotkeys and keyboard navigation. | Favorites retain the main category. Shows up to 10 most recent successful openings. The display mode is restored. Inaccessible removable drives and UNC have an indicator, the UI remains responsive. Keys §13 work taking into account the context of the form. |
| 7. Settings | Groups §16, themes, sizes, window position and opacity, consent to autorun, changing combinations, JSON import and export, reset, program information. Complete the actions of the tray and the first launch. | The settings are valid and survive restarts. Autorun is enabled by consent and verified by logging into Windows. A combination conflict preserves the original combination. During system dialogs and editing, the window remains visible. An error or cancellation of the import saves the data. Exporting and re-importing reproduces the configuration. |
| 8. Completion | Matrix §30, error correction, measurements §26, installation and assembly documentation, tray icon, NSIS for Windows x64, distribution check. | Installer, launch without dev tools and uninstallation tested on Windows 11. Tested offline, multiple monitors and DPI 100-200%. Actual display and search times for 500 cards were recorded. The criteria of §33 have been met, known critical errors have been eliminated. |

## Status

Stage 1 completed on December 6, 2026, stages 2–7 on December 7. Stage 8 assembled the NSIS x64 installer, tested installation and removal in Windows 11 without a network, logging into Windows with autorun enabled, connecting and disconnecting volumes, three monitors and a collection of 500 cards. Targets for window display time and search response were met in a test run.

Stage 8 completed on December 8, 2026. The physical monitor confirmed native 96, 120, 144 and 192 DPI. At each scale, the window opened in the center of the work area, the search and settings buttons worked. All eight stages of version 1.0 are completed. [test log](TESTING.en.md).

## 1.2.0 · 2026-12-09

Choose one of 15 languages on the first installer screen. English is selected by default. You can change the language later in Settings.
