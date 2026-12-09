# How QuickSpace dey put together

[English](ARCHITECTURE.en.md) · [普通话](ARCHITECTURE.cmn.md) · [हिन्दी](ARCHITECTURE.hi.md) · [Español](ARCHITECTURE.es.md) · [العربية الفصحى](ARCHITECTURE.ar.md) · [Français](ARCHITECTURE.fr.md) · [বাংলা](ARCHITECTURE.bn.md) · [Português](ARCHITECTURE.pt.md) · [Bahasa Indonesia](ARCHITECTURE.id.md) · [اردو](ARCHITECTURE.ur.md) · [Русский](ARCHITECTURE.ru.md) · [Deutsch](ARCHITECTURE.de.md) · [日本語](ARCHITECTURE.ja.md) · [Naijá](ARCHITECTURE.pcm.md) · [مصرى](ARCHITECTURE.arz.md)

[QuickSpace README](../readme/README.pcm.md)

For v1.0, di goal na local folder launcher for Windows 11 x64. [project specification](SPEC.pcm.md) describe product limits and data formats. [roadmap](ROADMAP.pcm.md) list di parts wey don dey work.

## Boundaries of di app

| Layer | Wetin e handle and where im work stop |
|---|---|
| WebView2 and Vite | Vite build HTML, CSS, JS and local assets from `src/` into `dist/`. WebView2 show di bundled build. Na only during development di window reach Vite through loopback. |
| Interface with Vanilla JS | Layout, dialogs, filter, selected tab, focus and visible cards. Search use data wey don load. JS read di version through official Tauri API. |
| Rust and Tauri 2 | One process own configuration, native window, tray and Windows integration. Startup code dey `src-tauri/src/main.rs`. Create small modules as each feature dey implemented. |
| IPC boundary | Each operation get explicit argument and result types. Rust check values, references and allowed paths. Errors get stable code and clear Russian message. For stage one, `main` window only need permission to read version. |

## How data dey flow

At startup di window get `{config, restored}` snapshot through `get_config`. Recovery flag let di app notify person. `src/js/library.js` show tabs and filter di snapshot in memory. `src/js/categories.js` call `create_category` and `edit_category` then request fresh snapshot. SortableJS give Rust an ordered UUID list. Storage check say di list complete inside di same transaction wey save di order. Category deletion and removal of references to am also happen for one transaction.

## Storage for schema v1

System tab contents come from `favorite` and `lastOpenedAt`. `settings.showFavorites` control “Favourites”. `settings.showRecent` control “Recent” and history recording. Both start as `false` for new profile. Wen di app read older schema v1, missing field `showFavorites` get `false`. After Explorer open successfully, `library.rs` check again say di path still match di shortcut and record di time if history dey on.

Through `IntersectionObserver`, `availability.js` queue di cards wey enter di scroll area. `check_saved_folder` accept UUID and return di checked path with di result. Metadata check run after storage lock release. Up to three checks fit run at once. Di app reuse result for 30 seconds and refresh am next time di card show. No timer dey poll di disk.

`cards.rs` accept editable shortcut fields through `save_card`. Worker thread check directory before e take storage lock. Path comparison and writing happen for one transaction. Frontend show warning and send separate confirmation for duplicate and unreachable path. Editing keep di existing card ID, order and creation time.

`change_cards` handle removal, category changes and reordering UUIDs. Inside one category, Rust rearrange only di positions dat category occupy in di overall order. Dragging external folder into WebView open di same form as manual entry and system picker. SortableJS handle grid sorting in `forceFallback` mode. [Tauri drag events](https://v2.tauri.app/reference/javascript/api/namespacewebview/#ondragdropevent).

`models.rs` read `schemaVersion` header before parsing fields, then check types, values and references. Version 1 na di first released data schema. Wen next version come, add v1 conversion for `decode` dispatcher and test say data from previous version stay intact. For now, unknown numeric version stop loading and prevent restoration over dat file.

`config.rs` get di folder from Tauri Path API. Each request read data on worker thread. One mutex for di running instance cover read, change, validate and write. After validation, Rust back up previous configuration, then replace di main file. For each replacement, create temp file for same folder, call `sync_all` then `persist`. Return errors before di operation commit. If both files spoil, keep dem for manual recovery.

## Stage 2 system integration

`main.rs` load single-instance first. Repeat startup, menu actions for `tray.rs` and keyboard handler for `shortcuts.rs` use di same controller in `window.rs`. E consider work area, DPI and saved position setting. For “Near cursor”, di pointer decide which monitor to use. Di configuration supply di saved shortcut. `current_shortcut` give di result of registering am with Windows.

For `folders.rs`, `pick_card_path` send di folder or EXE path wey person pick for system dialog back to di card form. Wen saved card open, `open_saved_folder` get di path from storage by UUID. Worker thread for `targets.rs` check di target type. Windows action `explore` open folder, `open` open HTTP/HTTPS link, and `Command::new` run local program with full EXE path and no arguments. No network request dey test website availability. System dialog and category editor pause hiding on focus loss. Wen window show, event `launcher-shown` return focus to search. Content height go from `ResizeObserver` to `window.rs`, wey limit di size to monitor work area.

## Decisions for di stages wey follow

- **Settings and system changes.** `settings.rs` handle setting changes one after another together with shortcut registration and automatic startup. If save fail, e restore di previous system values. `autostart.rs` configure `auto-launch` in `CurrentUser` mode. Di current user own di Run entry even wen process get higher privileges. Reading take Task Manager disablement into account. NSIS uninstaller remove di entry from di same HKCU key.
- **Configuration transfer.** `data.rs` receive di operation and person choose path through system dialog. Before import confirmation, Rust validate file and back up current state. E check di condition again under lock before replacement. Last-tab setting accept user category UUID, computed tab key or `null`.
- **Window.** Di resident process handle show, hide and explicit exit separately. Calculate position inside active monitor work area with DPI. Show return focus to search. Dialogs and editing block hiding on focus loss. First launch show di window. Hidden startup follow settings.
- **Storage.** Rust get di data directory through Tauri Path API. `config.json` hold `schemaVersion`, settings, categories and cards with stable UUID and order. Cards without category get `categoryId: null`. All, Favourites and Recent na calculated views. History come from `lastOpenedAt` after successful open.
- **Integrity.** All changes pass through one writer. Save validated state for temp file beside main file, then replace target according to Windows replacement rules. Keep last valid `config.backup.json`. Save damaged bytes separately before recovery. Explicitly refuse write for future schema version. Validate import and prepare backup before person confirm replacement.
- **Speed.** Check availability on request, limit concurrent checks and drop stale results. SortableJS use internal card order during drag. External folders enter through Tauri event. Test both input paths together for Windows.
- **Assets and distribution.** Bundle individual Lucide icons locally. System font na Segoe UI. Ship NSIS EXE x64. End user need WebView2. v1.0 no get server, external pages, telemetry or automatic updates.

Search use prepared name, path and category strings. Card reuse im DOM node between queries. Wen configuration change, di interface update index and clear node cache.

NSIS installer for current user include offline WebView2 package. On startup, `runtime.rs` first try normal WebView2 detection. If loader no find installed runtime and no explicit path dey, QuickSpace check Microsoft EdgeWebView system folder for Program Files (x86) and set di newest version wey e find for im own process. [WebView2 loader settings](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/webview2-idl).

References for development. [Vite setup](https://v2.tauri.app/start/frontend/vite/) · [Capabilities](https://v2.tauri.app/security/capabilities/) · [Windows requirements](https://v2.tauri.app/start/prerequisites/).

## 1.2.0 · 2026-12-09

Rust and di interface dey use di same local translation file. Di app dey save di language wey you pick for `settings.language`.
