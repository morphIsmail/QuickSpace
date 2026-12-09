# QuickSpace Architecture

[English](ARCHITECTURE.en.md) · [普通话](ARCHITECTURE.cmn.md) · [हिन्दी](ARCHITECTURE.hi.md) · [Español](ARCHITECTURE.es.md) · [العربية الفصحى](ARCHITECTURE.ar.md) · [Français](ARCHITECTURE.fr.md) · [বাংলা](ARCHITECTURE.bn.md) · [Português](ARCHITECTURE.pt.md) · [Bahasa Indonesia](ARCHITECTURE.id.md) · [اردو](ARCHITECTURE.ur.md) · [Русский](ARCHITECTURE.ru.md) · [Deutsch](ARCHITECTURE.de.md) · [日本語](ARCHITECTURE.ja.md) · [Naijá](ARCHITECTURE.pcm.md) · [مصرى](ARCHITECTURE.arz.md)

[QuickSpace README](../readme/README.en.md)

Target v1.0 is a local directory launcher for Windows 11 x64. Product restrictions and data formats are specified in [project specification](SPEC.en.md). The implemented parts are listed in [road map](ROADMAP.en.md).

## Application Boundaries

| Layer | Responsibility and boundaries |
|---|---|
| WebView2 and Vite | Vite collects HTML, CSS, JS and local resources from `src/` to `dist/`. WebView2 displays the embedded assembly. Only in development mode the window accesses Vite on the loopback. |
| Interface in Vanilla JS | Layout, dialogs, filter, selected tab, focus, visible cards. The search works based on already loaded data. JS gets the version via the official Tauri API. |
| Rust and Tauri 2 | One process owns the configuration, native window, tray and Windows integration. The launch code is located at `src-tauri/src/main.rs`. Small modules are allocated as they are implemented. |
| IPC Boundary | For each operation there are explicit types of arguments and results. Rust checks values, relationships, and valid paths. The error contains a stable error code and a clear Russian message. In the first step, window `main` only needs permission to read the version. |

## Data flow

When launched, the window receives a snapshot of `{config, restored}` through `get_config`. The recovery flag allows you to notify the user. Module `src/js/library.js` displays tabs and filters this snapshot in memory. `src/js/categories.js` calls `create_category` and `edit_category`, then asks for the current snapshot. SortableJS passes Rust an ordered list of UUIDs. The store checks its completeness in the same transaction, which preserves order. Deleting a category and removing links to it are also performed in one transaction.

## Schema repository v1

The contents of the system tabs are calculated from `favorite` and `lastOpenedAt`. Showing “Favorites” is set to `settings.showFavorites`, showing “Recents” and recording history is set to `settings.showRecent`. In the new profile, both values ​​are `false`. When reading the previous schema v1, the missing field `showFavorites` is given the value `false`. After successfully opening in Explorer, `library.rs` re-checks that the path matches the shortcut and records the time if history is enabled.

`availability.js` through `IntersectionObserver` queues cards that fall into the scrolling area. The `check_saved_folder` command takes a UUID and returns the verified path along with the result. Metadata verification is performed after the storage lock is released. Up to three checks run simultaneously. The result is reused for 30 seconds and updated the next time the card is shown. There is no disk polling timer.

`cards.rs` accepts editable shortcut fields through `save_card`. Directory checks are performed on the worker thread before the storage lock is acquired. Path comparison and writing occur in one transaction. Frontend displays a warning and sends a separate confirmation for the duplicate and for the unreachable path. The ID, order and creation time of an existing card are preserved when edited.

`change_cards` accepts deletions, category changes, and UUID swaps. When sorting within a category, Rust rearranges only the positions it occupies in the overall order. External directory transfer to WebView opens the same form as manual entry and system selection. Sorting within the grid is controlled by SortableJS in mode `forceFallback`. [Tauri drag events](https://v2.tauri.app/reference/javascript/api/namespacewebview/#ondragdropevent).

`models.rs` reads header `schemaVersion` before parsing fields, then checks types, values, and references. Version 1 is the first data schema released. When the next version is available, the conversion from v1 is added to the `decode` manager with a test to ensure that the data from the previous version is preserved. Currently, an unknown numeric version stops loading and restoring on top of this file.

`config.rs` gets the directory from the Tauri Path API. Each request reads data in a worker thread. A mutex of a single application instance covers the read, modify, check, and write cycle. After validation, Rust writes the previous configuration to a backup, then replaces the main file. For each replacement, a temporary file is created in the same directory, `sync_all` is called, then `persist`. The error is returned to the calling code before the operation is committed. If both files are damaged, they are saved for manual recovery.

## Stage 2 System Integration

`main.rs` connects single-instance first. Rerunning, the menu items in `tray.rs` and the key handler in `shortcuts.rs` access the same controller in `window.rs`. It takes into account the workspace, DPI and saved placement method. For the Near Cursor mode, the monitor is determined by the pointer. The saved combination is read from the configuration, and the result of its registration in Windows is available via `current_shortcut`.

In `folders.rs`, the `pick_card_path` command returns the directory or EXE path selected in the system dialog to card form. When opening a saved card, `open_saved_folder` gets its path from the storage by UUID. Module `targets.rs` checks the target type in the worker thread. The directory is opened with the Windows action `explore`, the HTTP/HTTPS link with the action `open`, the local program with `Command::new` with the full path to the EXE and no arguments. Site availability is not checked by a network request. The system dialog and category editor pause hiding the window when focus is lost. When the window is shown, the `launcher-shown` event returns focus to the search. Content height changes are passed from `ResizeObserver` to `window.rs`, where the size is limited to the monitor's active area.

## Solutions for the next steps

- **Settings and system changes.** `settings.rs` serializes settings changes along with combination registration and autorun toggle. If a save fails, it restores the previous system values. `autostart.rs` sets `auto-launch` to `CurrentUser` mode. The Run entry is owned by the current user even in an elevated process. When reading, shutdown through the task manager is taken into account. The NSIS uninstaller removes the entry from the same HKCU partition.
- **Configuration exchange.** `data.rs` accepts the operation and the path is selected in the system dialog. Before confirming the import, Rust validates the file and saves the current state to a backup copy. Before replacement, the condition under the lock is re-checked. The last tab parameter accepts the user category UUID, calculated tab key, or `null`.
- **Window.** The resident process separates showing, hiding and explicitly exiting. The position is calculated in the working area of ​​the active monitor, taking into account DPI. When shown, focus returns to search. While the dialog or editing is open, hiding due to loss of focus is blocked. We see the first launch, hidden autorun is applied according to the settings.
- **Storage.** Rust gets the data directory via the Tauri Path API. `config.json` contains `schemaVersion`, settings, categories and cards with stable UUID and order. Cards without a category have `categoryId: null`. All, Favorites, and Recents are calculated views. The opening history is derived from `lastOpenedAt` after a successful opening.
- **Integrity.** Changes go through one record owner. The validated state is saved to a temporary file next to the main one, then the target file is replaced, taking into account the semantics of replacement on Windows. The last valid `config.backup.json` is stored. Damaged bytes are stored separately before being restored. A future schema version must explicitly block writes. Imports are verified and a copy is prepared before replacement is confirmed.
- **Speed.** Check availability on request, limit the number of simultaneous checks, discard outdated results. Drag and drop elements through SortableJS uses the internal order of the cards. External folders come through the Tauri event. Both input paths are checked together on Windows.
- **Resources and distribution.** Lucide is included in the local build with separate icons. The system font is Segoe UI. The target package is NSIS EXE x64, the end user needs WebView2. v1.0 lacks the server part, external pages, telemetry and auto-updates.

The search uses prepared title, path, and category strings. The card retains its DOM node between requests. When the configuration changes, the interface updates the index and resets the node cache.

The NSIS installer for the current user includes the standalone WebView2 package. On startup, `runtime.rs` first checks the default detection of WebView2. If the bootloader does not find an installed environment and the path is not explicitly specified, QuickSpace checks the Microsoft EdgeWebView system directory in Program Files (x86) and specifies the newest version found for its process. [WebView2 Loader Options](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/webview2-idl).

Reference materials for development. [Vite setup](https://v2.tauri.app/start/frontend/vite/) · [Capabilities](https://v2.tauri.app/security/capabilities/) · [Windows Requirements](https://v2.tauri.app/start/prerequisites/).

## 1.2.0 · 2026-12-09

Rust and the frontend share a bundled translation catalog. The selected language is stored in `settings.language`.
