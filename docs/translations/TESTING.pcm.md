# Testing QuickSpace

[English](TESTING.en.md) · [普通话](TESTING.cmn.md) · [हिन्दी](TESTING.hi.md) · [Español](TESTING.es.md) · [العربية الفصحى](TESTING.ar.md) · [Français](TESTING.fr.md) · [বাংলা](TESTING.bn.md) · [Português](TESTING.pt.md) · [Bahasa Indonesia](TESTING.id.md) · [اردو](TESTING.ur.md) · [Русский](TESTING.ru.md) · [Deutsch](TESTING.de.md) · [日本語](TESTING.ja.md) · [Naijá](TESTING.pcm.md) · [مصرى](TESTING.arz.md)

[QuickSpace README](../readme/README.pcm.md)

### Version 1.1.2 — icons and colours

For native WebView2, dem check say all 20 SVG icons show wen form open, system colour picker no dey, both forms get di same 24 colours and preview update. Dem create folder card, website card and category. After restart dem check saved icons and colours. Renaming card and category wey get old custom colours keep both colours. All 19 Rust tests pass.
### Version 1.1.0 — programs and websites

For WebView2 on Windows, “Add shortcut” open di form and “Choose EXE…” open di system picker. Dem choose test program wey get space and Cyrillic letters for im name. Clicking saved card start am, as di control file wey e create confirm. Dem enter HTTP address by hand for second card. After click, test server receive browser request with expected path case and parameters. All 19 Rust tests pass, including target formats and reading old cards.
## Stage 1 — how to check for Windows

1. For clean working folder with sources, run `npm.cmd ci`. Check `node -v`, `cargo -V`, `rustc -Vv` and `npm.cmd run tauri -- info`. Target architecture na x86_64 MSVC.
2. Run `npm.cmd run build`. Inspect `dist/index.html` and local JS/CSS. `npm.cmd run dev` must use same address as `build.devUrl`.
3. Run `npm.cmd run tauri -- dev`. Wait for QuickSpace window. Check Russian message “Ваши любимые папки всегда под рукой” and version 1.0.0. Seeing di version confirm JS call through allowed IPC. Close window and wait until Vite stop.
4. Run `npm.cmd run tauri -- build --no-bundle`. With dev server off, run `src-tauri/target/release/quickspace.exe`. Check di same text, icon and version and make sure process close normally.
5. Compare [`SPEC.md`](../../translations/SPEC.pcm.md) and [`docs/SPEC.md`](SPEC.pcm.md) by SHA-256. Record versions, observations and errors for di log below.

## Test matrix for di next stages

| Stages | Checks |
|---|---|
| 2, 7 | First and repeat startup, single instance, show/hide from tray and global shortcut, conflict handling, Explorer launch, losing focus, modal dialogs and explicit exit. |
| 3 | Rust automated tests for models, validation, migration, unknown version, first and second read, concurrent writes, write failure, restore from backup and keep damaged original. Run for temporary folders. |
| 4, 5 | CRUD for categories and cards, unlink category, order after restart, internal drag and drop from Explorer, field search and tab restoration. Automated tests for basic card actions. System folder picker, manual path, duplicate, cancel and access error. Deleting shortcut keep test folder contents. |
| 5, 6 | Local folders with spaces and Cyrillic, external drive, unreachable UNC folder and response wen device disconnect. Favourites, three card views, history up to 10, clearing and disabling history. Arrow keys, Enter, Esc, Tab and §13 shortcuts inside and outside text fields. |
| 7 | Themes, opacity, text readability, persistence after restart, automatic startup with consent and reset. Import/export with system dialogs, backup, cancel and invalid file. |
| 8 | Windows 11 x64 without Node/Rust, NSIS installation and removal, offline startup, multiple monitors and 100%, 125%, 150%, 200% scales. With 500 cards measure time to show running window (goal ≤200 ms), search (≤50 ms), tab switching, background CPU and memory. |

## Test log

### Version 1.1.3 — category tabs wey wrap

For native Windows window dem test 1, 6 and 60 categories at widths of 360 and 720 logical pixels. With 60 categories, tabs take 31 and 14 rows respectively. No horizontal overflow even with long name without spaces. For all six cases clicking last tab filter cards and di window bottom row stay visible. All 19 Rust tests pass.

### Version 1.1.1 — right-click menus

For native Windows window, right-click for header background no open menu. Right-click on card open im menu and di edit form open from am. For search field, dem test “Copy” and “Paste” through WebView2 menu by reading clipboard and final field value. “Save as” and “Print” no dey. Voice input show under “Other tools”. All 19 Rust tests pass.

### Version 1.0.2 — showing system tabs

For separate Windows profile, both boxes start unticked. Dem test all four setting combinations for “Data”. Hiding active Favourites select All. Restart restore user choice. Old config without `showFavorites` load with Favourites hidden and saved `showRecent` value. All 18 Rust tests pass.

### Version 1.0.1 — top bar

For native Windows window with separate profile dem check top buttons in order: add folder, categories, settings, hide. IPC reject attempt to call removed command `choose_and_open_folder`. Dem create temporary folder card with form. Clicking am open exactly dat folder for Explorer and update history. All 18 Rust tests pass.

### 7–8 December 2026 — stage 8

Command `npm.cmd run tauri -- build --bundles nsis` build release with x64 MSVC. Vite build, `cargo fmt` and 18 Rust tests with `--locked --offline` pass. New regression test check reading missing automatic startup key for clean Windows profile.

| Check | Measured result |
|---|---|
| Global shortcut with 500 cards | 15 times dem show window wey don dey run. From keypress to `IsWindowVisible` median na 13.1 ms, maximum 28.4 ms, target 200 ms. |
| Search for WebView2 | 500 cards, 10 categories, 30 searches with 0, 1, 50 or 500 results. From input to layout calculation maximum na 18.2 ms. To next frame: median 10.0 ms, 95th percentile 24.3 ms, maximum 24.8 ms against target 50 ms. Na time to frame callback, no measurement of pixels reaching monitor. Before caching nodes and search strings, one sample reach 154.5 ms. |
| Tab switching and idle use | 12 switches with layout recalculation: median 11.1 ms, maximum 14.1 ms. After hiding, di seven QuickSpace and WebView2 processes together use 285.5 MiB private memory and 0.047 seconds CPU over 5 seconds. WebView2 use di diagnostic test port for dis run. |
| Displays | For three physical displays at 100%, 720×600 window show for centre of work area on di active app monitor. WebView2 factors 1, 1.25, 1.5 and 2 confirm say bottom row dey reachable and no horizontal overflow dey. |
| Removable drive | For isolated Windows dem create separate VHDX with NTFS volume and control file. Card open Q: folder for Explorer. After dem disconnect volume, QuickSpace show unavailable message. Reconnect am and same card open folder again, control file contents intact. No physical USB drive dey for dis run. |

Dem test collection and search on release build with separate profile ID. Later fixes concern WebView2 startup and automatic startup. To repeat, prepare 500 shortcuts in 10 categories for test profile. Alternate common prefix, category, one name and missing text, clearing between searches. Measure HWND appearance and WebView2 response separately.

§30 checks for first seven stages dey below. Stage 2 cover shortcut and system window, 3 saving and recovery, 4–5 categories, cards and dragging. Stage 6 include unreachable UNC path, stage 7 settings, import, export and Windows sign-in.

**Install and uninstall.** Windows Sandbox with Windows 11 Enterprise x64 (build 26100) get network off and no Node.js, Cargo, Rust or MSVC for PATH. Final NSIS install app for `%LOCALAPPDATA%\QuickSpace`. WebView2 158.0.4370.61 load without setting runtime path externally. Blank collection and Russian automatic startup prompt show. Clicking “Enable” register command for HKCU. Guest reboot and fresh sign-in start installed EXE with `--autostart` and hidden window. Another launch show running instance. After tray exit and silent uninstall, EXE, uninstaller, installed-app entry, startup command and Start shortcut disappear. Configuration SHA-256 stay di same and control file for mounted volume survive.

**Fixes after di run.** Original Sandbox image get WebView2 registration for missing version 157 while version 158 files dey. At first window no open. Fallback lookup for system runtime let app run for fresh image. First attempt to enable startup wrongly treat absent Run value as failure. Dem fix HRESULT handling and repeat scenario for clean profile. Installing runtime from scratch with no WebView2 at all never get separate confirmation. Removing stale registration for first image produce Microsoft Edge Update error `0x80040902`; dat image already get runtime files.

**Build artifact.** `QuickSpace_1.0.0_x64-setup.exe`, 300,951,473 bytes. SHA-256 `1EEEF32CBDEB6D714316A6F8B605115F3AFE2694BBF563FC426FD5D24A5638C6`. Authenticode result na `NotSigned`.

**Native scaling, 8 December 2026.** Dem set four system scales one after another for physical monitor DISPLAY1. For each one, dem press shortcut over another active window to show QuickSpace with isolated collection of 500 cards. Dem get size through `GetWindowRect` in Per-Monitor DPI Aware V2 context and DPI through `GetDpiForWindow`.

| Windows scale | Window DPI | Window size in physical pixels | WebView2 area in CSS pixels |
|---|---:|---:|---:|
| 100% | 96 | 720 × 600 | 720 × 600 |
| 125% | 120 | 900 × 750 | 720 × 600 |
| 150% | 144 | 1080 × 900 | 720 × 600 |
| 200% | 192 | 1440 × 1200 | 720 × 600 |

For every scale window open for centre of selected display work area. Bottom row fully visible and no horizontal overflow. Typing “Проект 123” leave one card, clearing bring all 500 back. Settings and close-dialog buttons respond to clicks. Dem return DISPLAY1 to 100% after run and re-read settings to confirm original scales for all three displays. Stage 8 don finish.

### 7 December 2026 — stage 7

For Windows 11 x64, 17 Rust tests (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), Vite build and Tauri release build pass. Two new tests check cursor and top-of-work-area positions at 150% scaling, plus backup contents before import confirmation.

| Check | Result |
|---|---|
| Change theme, opacity, width, height and position for WebView2 | Themes switch. With width 640 and maximum height 480 logical pixels, WebView reach specified width and stay within height limit. Loaded JSON contain di selected values. |
| Shortcut registration and conflict | Dem set `Ctrl+Alt+F8`. Test reserve `Ctrl+Alt+F9` through Windows first. Trying to switch show error, but both saved and registered shortcuts remain `Ctrl+Alt+F8`. |
| Export, cancellation and import errors | Dem test system save and open dialogs, cancelling selection and replacement, and failures for unknown schema version and imported shortcut conflict. Working file hash stay same after failures. |
| Reset and restore | Reset bring width back to 720 and shortcut to default, keeping card UUID. Importing exported JSON again restore original file byte for byte. Backup match state just before import. Restart restore selected category. |
| Explorer and tray | Test build data folder open. Tray menu open add form and settings. “Exit” end di process normally. |
| First launch and Windows sign-in | Dem test ordinary release EXE inside separate Windows Sandbox. Automatic startup initially dey off. Clicking “Enable” create entry with EXE path and `--autostart` argument. After guest restart and sign-in, process show for user session with hidden window. Another launch show di window. Turning startup off from native tray menu remove Windows entry. |

Guest image already get WebView2 files but app first report runtime missing. For di check, dem explicitly set installed engine folder through `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` for guest profile. Dem close di disposable Sandbox after verification. Main-desktop checks use separate app ID and test collection.

### 7 December 2026 — stage 6

For Windows 11 x64 dem run 15 Rust tests (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), Vite build and EXE build. New history test check ten-entry limit, one open of saved path, turning off recording, clearing history and keeping favourite cards. Release EXE load bundled interface by itself and exit normally from tray.

Dem run functional scenarios for WebView2 with separate profile. Original collection get 14 cards including folder with Cyrillic and space, path with missing drive letter and nonexistent UNC share at `127.0.0.1`.

| Scenario | Wetin dem observe |
|---|---|
| Mark card as favourite from menu, open system tab, restart and remove mark. | Tab show same card. Category UUID and collection size stay same. Removing mark bring back empty favourites view. |
| Open unreachable path, then choose existing folder with Enter. Check tab wey already get history. | Window show open error and missing path get no opening time. Explorer open selected folder. After success e become first of ten cards. |
| Turn off history, clear am, open card again and restart EXE. Then turn history on. | Tab disappear wen history turn off. Opening dates stay empty after clearing and reopening. Turning am on show empty tab. |
| Switch tiles to compact view then list. Restart app. | Compact icon measure 18 logical pixels. List row show saved path. List view return after restart. |
| Show cards for missing drive letter and unreachable network folder. | Both get “Unavailable” mark. Test use missing drive letter to simulate pulling out USB drive. |
| Send shortcuts and navigation keys through WebView2 protocol. | Dem check search focus, opening form and settings, moving between tabs and cards, Enter, Tab and Esc. With form open, tab-switch shortcut no change context. |

First run show say Enter depend on default WebView2 button activation. After explicit key handling, repeat run confirm both open failure and successful Explorer launch.

### 7 December 2026 — stage 5

Dem run 14 Rust tests for Windows 11 x64, including two new tests for CRUD and shortcut ordering. `npm.cmd run tauri -- build --no-bundle` build Vite and standalone EXE. Functional check use second EXE with separate app ID and folders with spaces and Cyrillic. Regular release also load interface for WebView2 and exit through tray.

| Scenario | Result |
|---|---|
| Enter existing path, choose icon and colour, change name. Add same path again. | Name come from path and preview update. Second card show only after person confirm warning. |
| For form click “Choose folder…”, pick subfolder with system dialog and save. Then click parent folder card. | Selected path and name show for form. One click on saved card open di correct directory in Explorer and hide launcher. |
| Show window again and drag folder into am from open Explorer with mouse. | Form open with actual folder path and name. After save and restart di shortcut dey collection. |
| Drag card, then try same gesture while search dey active. | First drag change saved order. During search di order stay same. Separate Rust test check reordering within category while keeping di positions of all other cards. |
| From right-click menu copy path, move shortcut to category, change path to nonexistent one, cancel deletion then confirm am. Try adding regular file. | Clipboard get exact path. Category change stay saved. Unreachable path need confirmation. Cancel keep card; confirm delete shortcut. Control file stay on disk with original contents. Form show error for regular file. |

During rebuild one unpacked dependency file no dey Cargo temp cache. Dem restore packages from existing `Cargo.lock` in separate cache under `src-tauri/target/`, then `cargo test --manifest-path src-tauri/Cargo.toml --offline --locked` pass. For Windows dialog test one list item and button get same AutomationId. Check select button by control type and confirm path return to WebView2.

### 7 December 2026 — stage 4

For Windows 11 x64, 12 Rust tests (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), Vite build and EXE build through `tauri build --no-bundle` pass. Regular release EXE load interface and configuration in WebView2 and exit normally through tray.

Functional tests use build with separate app ID. To repeat, use separate store with v1 schema, two categories and two cards, one for each category.

| Action | Wetin dem observe |
|---|---|
| From “Work” tab, find “Archive” by name, path fragment `Photos` and “Rest” category, changing case and adding spaces. Type query wey no get match, then clear am. (RU: «Архив», «Работа», «Отдых») | Each of di three fields find card from another category. With no matches, “No folders found” show. After clearing, “Reports” card from “Work” show again. (RU: «Отчёты», «Папки не найдены») |
| Create category, change name and colour, drag existing category by im handle, then confirm removal of “Work”. Restart app. (RU: «Работа») | Dem check saved colour and order. For “Reports”, `categoryId` become `null`. After restart both cards show under “All”, and empty category show im message. |
| Open card with local path wey no exist. | Window show message say directory no dey available. |
| Open config wey get 80 cards and 20 categories. | Wen window show, focus dey search and height na 600 logical pixels. Card list scroll vertically and tabs scroll horizontally. |

### 7 December 2026 — stage 3

`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked` run 11 tests. All pass, including seven new storage tests. Dem test corruption, concurrent writes and blocking in separate temporary folders.

| Scenario | Result |
|---|---|
| Restart | After category creation, new store instance read same UUID and name. Backup contain previous configuration. |
| Models and versions | Saved card with unreachable UNC path survive read and serialise cycle. Dem reject invalid fields, references and duplicate UUIDs. Dispatcher read v1 and reject unknown versions, even those above u32 range. |
| Recovery | Wen main file spoil, dem save original bytes separately and restore working data from backup. Dem test recovery wen main file missing too. Write dey blocked for two damaged files or unsupported version. |
| Conflict and write failure | After 12 concurrent requests all categories remain with different order numbers. Windows block file replacement and app return structured error. Original JSON stay intact. Retry pass after lock release. |
| Release EXE | Vite and Tauri build di app. For two successive launches WebView2 receive v1 schema with zero folders and categories through IPC. Backup present and main file SHA-256 match after restart. Both processes exit through tray with code 0. |

### 6–7 December 2026 — stage 2

Dem test on Windows 11 x64 with WebView2. Di copy of final build wey dem test exit from tray with “Exit”, code 0.

On 7 December, `cargo fmt --check`, four unit tests and Tauri release build pass again. Dem separately test EXE startup window, version through IPC, hide button, show by global shortcut and tray exit. Di EXE SHA-256 na `45E549F5281520947956DD04A1EC0BE2D1A958B52CEB0543369B3D4714038256`.

| Scenario | Wetin dem observe |
|---|---|
| Global shortcut | Windows reject registration of Ctrl+Alt+Space even wen QuickSpace no dey run. Dem choose Ctrl+Alt+Shift+Space for interface. E show and hide window. Trying busy combination again keep di working one. |
| Tray and focus | Dem test two clicks one after another on di real notification-area icon and commands “Open QuickSpace” and “Exit”. Moving focus to context menu hide launcher. No separate QuickSpace button dey taskbar. |
| App life cycle | Dem check hide button, Esc and system close request. Second EXE exit with code 0 and show first process window. |
| Explorer and folder dialog | Dem select test folder with Russian name for system dialog. Windows Shell confirm say open path match. Launcher hide after opening. Dem test cancel and global shortcut during selection. For nonexistent path Windows show message and launcher stay visible. (RU: «Проверка QuickSpace — папка») |
| Window geometry | On three physical displays at 100%, 720×360 window show for centre of 1920×1032, 2560×1392 and 1080×2512 work areas, including negative coordinates. Calculation test check 125%, 150% and 200%. Native WebView2 checks at these system scales remain for stage 8 matrix. |
| Rust automated tests | Four tests cover centring, size limits, invalid path and telling a directory, file and missing path apart. Run `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline` to repeat wen cache get di packages. |

### 6 December 2026 — stage 1

Starting environment: Windows 11 Education x64 build 26300, WebView2 Runtime 158.0.4370.61, system Node.js 21.7.3 and npm 10.5.0. Vite 8.4.1 need Node.js `^20.19.0 || >=22.12.0`. Local Codex runtime provide Node.js 24.22.3 for development. Initial check no find Rust, MSVC or Windows SDK libraries for standard paths.

| Check | Result |
|---|---|
| Specification integrity | Both files get SHA-256 `2B0D7F014BA366ECFE475F8580B09BBC4CC27033C65B2759C6C07BAB3E082764`. |
| Frontend dependencies | `npm ci` run under Node.js 24.22.3 using lock file. First run of system `npm.cmd` pick Node 21 from im folder and return `EBADENGINE`. For clean check dem run npm CLI with compatible Node 24. |
| Build and dev server | Vite 8.4.1 build HTML, CSS, JS and SVG. Requests to `/`, `/main.js`, `/styles/base.css` and `/assets/logo.svg` return HTTP 200 on `127.0.0.1:1420`. |
| Browser rendering | For separate Edge profile dem check Russian heading, Lucide SVG and browser mode without IPC. |
| Native environment | Dem install Visual Studio Build Tools 2022 (17.14.37906.3), MSVC 14.44 and Windows SDK 10.0.26100.0. Dem check x64 `kernel32.lib` and `rc.exe`. Final `tauri info` confirm MSVC, WebView2, rustup 1.29.3, Rust/Cargo 1.100.1, x64 MSVC target and matching Tauri versions. |
| Release EXE | `tauri build --no-bundle` exit with code 0 and produce 8,901,120-byte AMD64 PE. With Vite off, QuickSpace window open. WebView2 load `http://tauri.localhost`, show Russian title, local logo, Lucide icon and “Версия 1.0.0” through IPC. Closing window end process with code 0. |
| Development mode | `tauri dev` start Vite and debug EXE automatically. For native window dem check origin `http://127.0.0.1:1420` and same text, icon and version. After normal close CLI exit with code 0. Vite port and temporary WebView2 inspection ports become free. |
| Rust test target | `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml` build test target. For initial stage, zero unit tests dey. Model and operation tests go come with implementations for stages 3 and 5. |

Dem install Tauri JS API and CLI 2.13.0 and Lucide 1.88.0. SortableJS go dey needed for stage 5. Cargo.lock pin Tauri 2.13.0 and tauri-build 2.8.0. Both crates require Rust 1.92 minimum. Rust and Cargo 1.100.1 use minimal profile for temporary folder. `cargo metadata --offline --locked --no-deps` confirm app version, binary target and manifest.

Stage 1 meet im criteria. Clean Windows installation test and final matrix of system scenarios dey planned for stage 8.

### How to repeat checks with temporary tools

For dis machine, use Codex terminal to select di same environment again for current PowerShell process. If system temp folder don clear, follow normal Rust installation in [README](../readme/README.pcm.md).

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

We test am for Windows 11. English na di default for di installer. We switch through all 15 languages for di app and check say di choice still dey after restart.
