# Checking QuickSpace

[English](TESTING.en.md) · [普通话](TESTING.cmn.md) · [हिन्दी](TESTING.hi.md) · [Español](TESTING.es.md) · [العربية الفصحى](TESTING.ar.md) · [Français](TESTING.fr.md) · [বাংলা](TESTING.bn.md) · [Português](TESTING.pt.md) · [Bahasa Indonesia](TESTING.id.md) · [اردو](TESTING.ur.md) · [Русский](TESTING.ru.md) · [Deutsch](TESTING.de.md) · [日本語](TESTING.ja.md) · [Naijá](TESTING.pcm.md) · [مصرى](TESTING.arz.md)

[QuickSpace README](../readme/README.en.md)

### Version 1.1.2 - icons and colors

In native WebView2, we checked that all 20 SVG icons were visible when opening the form, that there was no system color selection, that 24 swatches matched on both forms, and that the preview was updated. Folder and site cards and category cards have been created. After the restart, reading of the selected icons and colors was checked. When you rename a card and category with the same custom colors, both colors are preserved. Passed all 19 Rust tests.
### Version 1.1.0 - programs and sites

In WebView2 on Windows, the “Add Shortcut” button opened the form, and “Select EXE...” opened the system file selection dialog. A test program with a space and Cyrillic in the name was selected from it. Clicking on the saved card launched the program, which was confirmed by the control file it created. In the second card, the HTTP address was manually entered. After the click, the test server received a request from the browser with the expected path case and parameters. Completed 19 Rust tests, including checking target formats and reading old cards.
## Stage 1 - check procedure on Windows

1. In a clean working directory with sources, execute `npm.cmd ci`. Check `node -v`, `cargo -V`, `rustc -Vv` and `npm.cmd run tauri -- info`. The target architecture is x86_64 MSVC.
2. Execute `npm.cmd run build`. Check `dist/index.html` and local JS/CSS. Launch `npm.cmd run dev` must have the same address as `build.devUrl`.
3. Execute `npm.cmd run tauri -- dev`. Wait for the QuickSpace window, read the message “Your favorite folders are always at hand” and version 1.0.0. Version mapping checks the call from JS via allowed IPC. Close the window and wait for the Vite to stop. (RU: «Ваши любимые папки всегда под рукой»)
4. Execute `npm.cmd run tauri -- build --no-bundle`. Run `src-tauri/target/release/quickspace.exe` when the dev server is stopped. Check the same text, icon, version and normal process closure.
5. Check if [`SPEC.md`](../../translations/SPEC.en.md) and [`docs/SPEC.md`](SPEC.en.md) match using SHA-256. Record versions, observations and errors in the log below.

## Matrix for next steps

| Stages | Checks |
|---|---|
| 2, 7 | First and repeated launch, one instance, showing and hiding from the tray and using the global key, handling a conflict, opening Explorer, losing focus, working with modal dialogs, explicit exit. |
| 3 | Rust autotests for models, validation, migrations, unknown version, first and second reads, competing writes, write failure, recovery from a copy, and saving a corrupted original. Check in temporary directories. |
| 4, 5 | CRUD of categories and cards, category unlinking, order on restart, internal drag and drop from explorer, field search and tab restoration. Autotests of basic operations with cards. System folder selection, manual path, duplicate, cancel, access error. Removing a shortcut preserves the contents of the test directory. |
| 5, 6 | Local folders with spaces and Cyrillic, external drive, inaccessible UNC folder, responsiveness when the device is disconnected. Favorites, three types of cards, history of up to 10 entries, clearing and disabling history. Arrows, Enter, Esc, Tab and combinations §13 inside and outside input fields. |
| 7 | Themes, opacity and readability, saving settings after restart, autorun with consent, reset. Import and export through system dialogs, backup, cancel and invalid file. |
| 8 | Windows 11 x64 without Node/Rust, installing and uninstalling NSIS, running offline, multiple monitors, scales 100%, 125%, 150% and 200%. With 500 cards, measure the appearance of an already running window (target ≤200 ms), search (target ≤50 ms), tab switching, background load and memory. |

## Test log

### Version 1.1.3 - moving category tabs

In a native Windows window, collections with 1, 6, and 60 categories were tested at widths of 360 and 720 logical pixels. In a test with 60 categories, the tabs took up 31 and 14 lines, respectively. There was no horizontal overflow, including the long title without spaces. In all six cases, clicking the last tab filtered out the cards, leaving the bottom row of the window visible. Passed all 19 Rust tests.

### Version 1.1.1 - context menus

In a native Windows window, right-clicking the header background did not open the menu. Right-clicking on the card opened its menu, from which the editing form was successfully called up. In the search field, the “Copy” and “Paste” commands were checked through the standard WebView2 menu with reading the clipboard and the final field value. “Save As” and “Print” were missing from the menu. Voice input was displayed in the “Other tools” sub-item. All 19 Rust tests passed.

### Version 1.0.2 - visibility of system tabs

In a separate Windows profile, both checkboxes are unchecked upon first launch. In the “Data” section, all four combinations of settings are checked. When you hide the active Favorites tab, the All tab is selected. After a restart, the user's choice was restored. The old configuration without the field `showFavorites` loaded with Favorites hidden and the value `showRecent` saved. Passed all 18 Rust tests.

### Version 1.0.1 - top panel

In a native Windows window with a separate profile, the order of the top bar buttons was checked: add folder, category, settings, hide. An attempt to call removed command `choose_and_open_folder` via IPC was rejected. A temporary catalog card was created using the form. Clicking on the card opened that exact directory in Explorer and updated the history. All 18 Rust tests passed.

### December 7–8, 2026 – Stage 8

The release was built using the command `npm.cmd run tauri -- build --bundles nsis` on x64 MSVC. Passed the Vite build, `cargo fmt`, and 18 Rust tests with `--locked --offline`. A new regression test checks for reading the missing autorun branch in a clean Windows profile.

| Check | Measured result |
|---|---|
| Hot key for 500 cards | 15 displays of an already running window. From press to `IsWindowVisible` median 13.1 ms, maximum 28.4 ms with a target of 200 ms. |
| Search in WebView2 | 500 cards, 10 categories, 30 queries with 0, 1, 50 or 500 results. From the input event to the calculation of the layout, a maximum of 18.2 ms. Until the next frame, median 10.0 ms, 95th percentile 24.3 ms, maximum 24.8 ms with a target of 50 ms. This is the time until the callback frame, without measuring the pixel output of the monitor. Before caching nodes and search strings, a single sample reached 154.5 ms. |
| Tab switching and idle resource use | 12 switches with layout recalculation, median 11.1 ms and maximum 14.1 ms. After hiding, the seven QuickSpace and WebView2 processes combined used 285.5 MiB of private memory and 0.047 s of CPU time in 5 s. In this run, WebView2 was running the diagnostic test port. |
| Displays | On three physical displays, at 100%, a 720x600 window appeared in the center of the active application display workspace. With WebView2 coefficients of 1, 1.25, 1.5 and 2, the accessibility of the bottom line and the absence of horizontal overflow were checked. |
| Connectable drive | In isolated Windows, a separate VHDX is created with an NTFS volume and a control file. The card opened the Q: directory in Explorer. After disconnecting the volume, QuickSpace showed an unavailable message. After reconnecting, the same card opened the directory again, the contents of the control file were preserved. No physical USB media was used in the run. |

Collection and search checks were performed on a release build with a separate profile identifier. Subsequent fixes concerned WebView2 initialization and autorun. To repeat the measurement, prepare 500 shortcuts in 10 categories in a test profile, alternate the request by a common prefix, category, one name and missing text with line clearing. Separately measure the appearance of HWND and the response of WebView2.

The §30 checks for the first seven steps are given below. Stage 2 covers hotkey and system window, stage 3 - save and restore, stages 4-5 - categories, cards and drag and drop. Stage 6 includes inaccessible UNC path, stage 7 - settings, import, export and login to Windows.

**Installation and removal.** In Windows Sandbox with Windows 11 Enterprise x64 (build 26100), networking is disabled, Node.js, Cargo, Rust and MSVC are missing from the PATH. The final NSIS installed the application in `%LOCALAPPDATA%\QuickSpace`. Without externally setting the environment path, WebView2 158.0.4370.61 loaded. Received an empty collection and a Russian autostart offer. After clicking “Enable” the startup command was registered in HKCU. Rebooting the guest Windows and re-login launched the installed EXE with `--autostart` with the window hidden. A restart showed a working instance. After exiting via tray and silently deleting, the EXE, the uninstaller, the entry of installed programs, the autorun command, and the Start menu shortcut disappeared. The SHA-256 of the configuration file remained the same, the control file on the mounted volume was preserved.

**Corrections based on the results of the run.** In the original Sandbox image, WebView2 registration indicated a missing version 157 when there were version 158 files. Initially, the window did not open. A backup search of the system environment allowed the application to run in the re-created image. On the first attempt to enable autorun, the absence of the Run value was incorrectly interpreted as a failure. The processing of the HRESULT code was corrected and the script was repeated in a clean profile. Installing Runtime from scratch on a machine where WebView2 is completely absent is not separately confirmed. Trying to remove legacy registration in the first image resulted in Microsoft Edge Update error `0x80040902`; it was an image with pre-existing Runtime files.

**Artifact.** `QuickSpace_1.0.0_x64-setup.exe`, 300,951,473 bytes. SHA-256 `1EEEF32CBDEB6D714316A6F8B605115F3AFE2694BBF563FC426FD5D24A5638C6`. The Authenticode check result is `NotSigned`.

**Native scaling, December 8, 2026.** On the physical monitor DISPLAY1, four system scales are set sequentially. In each mode, on top of another active window, the hotkey calls up QuickSpace with an isolated collection of 500 cards. Dimensions are obtained through `GetWindowRect` in the context of Per-Monitor DPI Aware V2, DPI - through `GetDpiForWindow`.

| Windows scale | Window DPI | Window size in physical pixels | WebView2 area size in CSS pixels |
|---|---:|---:|---:|
| 100% | 96 | 720 × 600 | 720 × 600 |
| 125% | 120 | 900 × 750 | 720 × 600 |
| 150% | 144 | 1080 × 900 | 720 × 600 |
| 200% | 192 | 1440 × 1200 | 720 × 600 |

In all modes, the window opened in the center of the working area of the selected display. The entire bottom line is visible and there is no horizontal overflow. Entering “Project 123” left one card, clearing returned all 500. The settings and close dialog buttons processed the clicks. After the run, DISPLAY1 is returned to 100%. Re-reading the settings confirmed the original scale of all three displays. Stage 8 is completed. (RU: «Проект 123»)

### December 7, 2026 - stage 7

On Windows 11 x64, 17 Rust tests (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), a Vite build and a Tauri release build were completed. Two new tests check the position at the cursor and at the top of the workspace at 150% zoom, as well as the contents of the backup before import is confirmed.

| Check | Result |
|---|---|
| Changing Theme, Opacity, Width, Height and Position in WebView2 | The appearance theme changed successfully. With a width of 640 and a maximum height of 480 logical pixels, the WebView achieved the specified width and met the height constraint. The loaded JSON contained the selected values. |
| Combination registration and conflict | Set to `Ctrl+Alt+F8`. The test took `Ctrl+Alt+F9` in advance via Windows. An attempt to replace showed an error, but the saved and registered combinations remained `Ctrl+Alt+F8`. |
| Export, cancellation and import errors | The system dialogs for saving and selecting a file, deselecting and canceling replacement, failure with an unknown data schema version and with a conflict of keys for the imported configuration were checked. The hash of the working file was preserved in case of failures. |
| Reset and recovery | The reset returned the width to 720 and the standard key, preserving the UUID of the card. Reverse importing the exported JSON restored the original file byte for byte. The backup copy matched the state immediately before import. After a restart, the selected category was restored. |
| Explorer and tray | The test build data directory opens. The tray items opened the adding and setting form. The "Exit" command completed the process normally. |
| First launch and login to Windows | In a separate Windows Sandbox, the regular release EXE is checked. At first autorun was disabled. Clicking Enable created a startup entry with the path to the EXE and the argument `--autostart`. After rebooting the guest OS and logging in again, the process appeared in the user session with a hidden window. Restarting showed this window. Disabling autorun via the native tray menu removed the Windows entry. |

The guest image contained WebView2 files, but the application initially reported that the Runtime was missing. To check, in the guest profile you explicitly indicated the directory of the installed engine via `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER`. After verification, the one-time Sandbox is completed. Tests of the main desktop were performed with a separate application ID and test collection.

### December 7, 2026 - stage 6

On Windows 11 x64 we ran 15 Rust tests (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), a Vite build and an EXE build. The new history test tested the ten-record limit, opening a saved path once, disabling recording, and clearing and saving favorite cards. The release EXE loaded the built-in interface on its own and exited normally via the tray.

Functional scripts are executed in WebView2 with a separate profile. The original collection had 14 cards, including a directory with Cyrillic and a space, a path with a missing drive letter, and a non-existent UNC resource at `127.0.0.1`.

| Scenario | Observed result |
|---|---|
| Add a card to favorites through the menu, go to the system tab, restart and uncheck it. | The tab showed the same card. The category UUID and collection size are preserved. Unchecking it returned the empty favorite state. |
| Open an inaccessible path, then select an existing directory using the Enter key. Check the tab with the previously completed history. | The opening error was displayed in the window and the opening time of the missing path was left blank. Explorer opened the selected directory. After a successful opening, its card became the first in a list of ten cards. |
| Disable history, clear it, open the card again and restart the EXE. Then enable history recording. | When disabled, the tab disappeared. Opening dates were left blank after the cleanup and reopening. After turning it on, an empty tab appeared. |
| Switch tile to compact mode and list. Restart the application. | In compact mode, the icon size was 18 logical pixels. The list line showed the saved path. After a restart the list was restored. |
| Show cards with a missing drive letter and an inaccessible network directory. | Both were marked “Unavailable”. The physical removal of a USB drive in this test was simulated by a missing drive letter. |
| Send shortcuts and navigation keys via WebView2 protocol. | Checked search focus, opening the form and settings, navigating through tabs and cards, Enter, Tab and Esc. In the open form, the combination of switching tabs did not change the context. |

The first run revealed the dependence of Enter on the standard button activation in WebView2. After explicitly processing the key, a second run verified both the opening error and the successful launch of Explorer.

### December 7, 2026 - stage 5

The team ran 14 Rust tests on Windows 11 x64, including two new CRUD tests for shortcut operations and sorting. The command `npm.cmd run tauri -- build --no-bundle` built the Vite frontend and a standalone EXE. For functional testing, a second EXE was used with a separate application identifier and directories with spaces and Cyrillic characters. The normal release build also loaded the interface into WebView2 and completed via the tray.

| Scenario | Result |
|---|---|
| Enter an existing path, select an icon and color, change the name. Re-add the same path. | The name was substituted from the path, the preview was updated. The second card appeared only after the warning was confirmed. |
| In the form, click “Select folder...”, select a subfolder in the system dialog and save. Then click on the parent directory card. | The selected path and name appear in the form. One click on the saved card opened the correct directory in Explorer and hid the launcher. |
| Show the window again and drag the folder into it with the mouse from the open Explorer. | A form opened with the actual path and name of the folder. After saving and restarting, the shortcut was present in the collection. |
| Drag the card, then repeat the gesture while searching is active. | After the first transfer, the saved order changed. The order was maintained during the search. The Rust test separately tested the permutation within the category while preserving the positions of the remaining cards. |
| Using the context menu, copy the path, move the shortcut to a category, change the path to missing, cancel and then confirm the deletion. Try adding a regular file. | The clipboard contained the exact path. The category change remained. Inaccessible path required confirmation. Cancel saved the card, confirmation deleted the shortcut. The control file remains on the disk with the original contents. For a regular file, the form showed an error. |

When rebuilding, the unpacked dependency file was missing from Cargo's temporary cache. The packages were restored from the existing `Cargo.lock` in a separate cache under `src-tauri/target/`, after which `cargo test --manifest-path src-tauri/Cargo.toml --offline --locked` passed. In the Windows system dialog test, the same AutomationId was found for a list item and a button. The check selects the button by control type and confirmed the return of the path to WebView2.

### December 7, 2026 - stage 4

On Windows 11 x64 passed 12 Rust tests (`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked`), Vite build and EXE build through `tauri build --no-bundle`. The normal release EXE loaded the interface and configuration into WebView2 and exited normally through the tray.

Functional tests were performed on an assembly with a separate application ID. For repetition, use a separate vault with a v1 outline, two categories, and two cards, one in each.

| Action | Observed result |
|---|---|
| From the “Work” tab, find “Archive” by name, path fragment `Photos` and category “Rest”, changing case and adding spaces. Enter a string with no matches, then clear the search. (RU: «Архив», «Работа», «Отдых») | For each of the three fields, a card from a different category was found. If there are no matches, “No folders found” is displayed. After cleaning, the “Reports” card from “Work” is visible again. (RU: «Отчёты», «Папки не найдены») |
| Create a category, change its name and color, drag the existing category by the marker, then delete the “Work” category with confirmation. Restart the application. (RU: «Работа») | The saved color and order are checked. For “Reports” the value `categoryId` became `null`. After a restart, both cards are visible in “All”, and the empty category shows its message. |
| Open a card with a missing local path. | A message appears in the window indicating that the directory is unavailable. |
| Open a configuration with 80 cards and 20 categories. | When showing focus in search, the height of the window is 600 logical pixels. The list of cards scrolls vertically, the tabs scroll horizontally. |

### December 7, 2026 - stage 3

`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked` completed 11 tests. All passed, including seven new storage tests. File corruption, concurrent write, and blocking operations were performed in separate temporary directories.

| Scenario | Result |
|---|---|
| Restart | After the category was created, the new storage instance read the same UUID and name. The backup contained the previous configuration. |
| Models and versions | A saved card with an inaccessible UNC path went through a cycle of reading and serialization. Invalid fields, links, and duplicate UUIDs are rejected. The dispatcher reads v1 and rejects unknown versions, including versions above the u32 range. |
| Recovery | After the main file was damaged, the original bytes were saved separately, and the working data was restored from a copy. Recovery in the absence of the main file has also been tested. If there are two damaged files and an unsupported version, the recording is blocked. |
| Conflict and write failure | After 12 simultaneous queries, all categories were preserved with different serial numbers. Blocking file replacement using Windows tools resulted in a structured error. The original JSON was preserved, the replay took place after the lock was removed. |
| Release EXE | Vite and Tauri put together the application. With two consecutive launches, WebView2 received a v1 schema with zero folders and categories via IPC. The backup copy was present, the SHA-256 of the main file matched when restarted. Both processes exited from the tray with code 0. |

### December 6–7, 2026 – stage 2

Checks were performed on Windows 11 x64 with WebView2. The test copy of the final assembly was terminated from the tray with the “Exit” command, exit code 0.

On December 7, we re-passed `cargo fmt --check`, four unit tests and the release build of Tauri. For the resulting EXE, the start window, receiving the version via IPC, hiding with the button, showing with the global key and exiting the tray were separately checked. The SHA-256 of the scanned file is `45E549F5281520947956DD04A1EC0BE2D1A958B52CEB0543369B3D4714038256`.

| Scenario | Observation |
|---|---|
| Global key | Windows rejected Ctrl+Alt+Space registration even when QuickSpace was stopped. Ctrl+Alt+Shift+Space is selected in the interface. That shortcut showed and hid the window. A repeated attempt to select a busy combination saved the working one. |
| Tray and focus | Tested two consecutive clicks on the real icon in the notification area, the "Open QuickSpace" and "Exit" commands. When I moved focus to the context menu, the launcher disappeared. There is no separate QuickSpace button among the taskbar buttons. |
| Life cycle | Checked hiding with the button, Esc and the system close request. The second EXE exited with code 0 and showed the first process window. |
| Explorer and dialogue | The "Check QuickSpace - Folder" directory is selected in the system dialog. The match of the open path was checked via Windows Shell. After opening, the launcher disappeared. Checked cancel and global key during selection. When entering a missing path, Windows showed a message, the launcher remained visible. (RU: «Проверка QuickSpace — папка») |
| Geometry | On three physical displays at 100%, the 720x360 window appeared in the center of the 1920x1032, 2560x1392 and 1080x2512 workspaces, including negative coordinates. Scales 125%, 150% and 200% are verified by calculation test. Verification of WebView2 at these system scales remains in the Stage 8 matrix. |
| Rust Autotests | The four tests cover centering, size limits, invalid paths, and distinguishing between directory, file, and missing path. The retry command is `cargo test --manifest-path src-tauri/Cargo.toml --locked --offline` when the cache is full. |

### December 6, 2026 - stage 1

Source environment - Windows 11 Education x64, build 26300, WebView2 Runtime 158.0.4370.61, system Node.js 21.7.3 and npm 10.5.0. Vite 8.4.1 requires Node.js `^20.19.0 || >=22.12.0`. Node.js 24.22.3 is available for development from the local runtime Codex. When I initially checked, Rust, MSVC, and the Windows SDK libraries were missing from the standard paths.

| Check | Result |
|---|---|
| Integrity of technical specifications | Both files have SHA-256 `2B0D7F014BA366ECFE475F8580B09BBC4CC27033C65B2759C6C07BAB3E082764`. |
| Frontend dependencies | `npm ci` under Node.js 24.22.3 is executed using a lock file. The first run of the system `npm.cmd` selected Node 21 from its directory and returned `EBADENGINE`. For pure testing, npm CLI is run through a compatible Node 24. |
| Build and dev server | Vite 8.4.1 brought together HTML, CSS, JS and SVG. Requests to `/`, `/main.js`, `/styles/base.css`, and `/assets/logo.svg` returned HTTP 200 on `127.0.0.1:1420`. |
| Browser rendering | A separate Edge profile tested the Russian header, the appearance of SVG from Lucide, and the browser mode without IPC. |
| Native environment | Installed Visual Studio Build Tools 2022 (17.14.37906.3), MSVC 14.44 and Windows SDK 10.0.26100.0. x64 `kernel32.lib` and `rc.exe` tested. The final `tauri info` confirmed MSVC, WebView2, rustup 1.29.3, Rust/Cargo 1.100.1, x64 MSVC target and Tauri reconciled versions. |
| Release EXE | `tauri build --no-bundle` exited with code 0. Received AMD64 PE of size 8,901,120 bytes. When Vite is turned off, the QuickSpace window is open. WebView2 loaded `http://tauri.localhost`, showed Russian title, local logo, Lucide icon and “Version 1.0.0” via IPC. Closing the window terminated the process with code 0. |
| Development mode | `tauri dev` launched Vite and debug EXE automatically. In the native window, the source `http://127.0.0.1:1420`, the same text, icon and version are checked. After a normal shutdown, the CLI exited with code 0. The Vite port and temporary WebView2 inspection ports became free. |
| Rust test target | `cargo test --locked --offline --manifest-path src-tauri/Cargo.toml` collected a test target. There are 0 unit tests in the initialization phase. Tests of models and operations will appear along with the implementation in stages 3 and 5. |

JS API and CLI Tauri 2.13.0 and Lucide 1.88.0 installed. SortableJS will be needed for step 5. Tauri 2.13.0 and tauri-build 2.8.0 are fixed in Cargo.lock. Both crates indicate a minimum of Rust 1.92. Rust and Cargo 1.100.1 are installed with the minimal profile in a temporary directory. `cargo metadata --offline --locked --no-deps` confirmed the version, binary target and manifest of the application.

Stage 1 criteria have been met. Testing the installation on clean Windows and the resulting matrix of system scenarios are planned for stage 8.

### Repeat test with temporary tools

On this machine, in the Codex terminal, you can reselect the same environment for the current PowerShell process. When cleaning out the system temporary directory, use a normal Rust installation of [README](../readme/README.en.md).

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

Verified on Windows 11: the installer initially selects English. All 15 languages were tested in the app, including persistence after restart.
