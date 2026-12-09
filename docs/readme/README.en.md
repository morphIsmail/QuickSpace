# QuickSpace

[English](README.en.md) · [普通话](README.cmn.md) · [हिन्दी](README.hi.md) · [Español](README.es.md) · [العربية الفصحى](README.ar.md) · [Français](README.fr.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md) · [اردو](README.ur.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [Naijá](README.pcm.md) · [مصرى](README.arz.md)

QuickSpace gives you one place to open the folders, apps, and websites you use most on Windows 11 x64.

- Press `Ctrl+Alt+Space` to bring up the launcher, then search by name, path, or category.
- Group shortcuts by task and give them distinct colors and icons so you can spot the right card at a glance.

![Empty QuickSpace window with a button to add the first folder](../screenshots/demo-1.jpg)

![QuickSpace showing categories and four shortcut cards](../screenshots/demo-2.jpg)

README last updated December 9, 2026.

## Installation on Windows 11 x64

1. Run [QuickSpace_1.2.0_x64-setup.exe](../../src-tauri/target/release/bundle/nsis/QuickSpace_1.2.0_x64-setup.exe). The wizard installs QuickSpace for the current user. The package includes the offline Microsoft Edge WebView2 Runtime installer. QuickSpace is unsigned. Choose one of 15 languages on the first installer screen. English is selected by default. You can change the language later in Settings.
2. Open QuickSpace from Start. On first launch, choose whether to start with Windows. Click Add folder, choose a directory, and save the card. Press `Ctrl+Alt+Space` to bring it up again.
3. To uninstall, choose Exit from the tray, then go to Settings → Apps → Installed apps → QuickSpace → Uninstall. The wizard lets you remove user data separately. Export your collection to JSON first if you want to move it.

## Local data

On first launch, QuickSpace creates an empty configuration at `%LOCALAPPDATA%\app.quickspace.launcher\config.json`. Its neighbor `config.backup.json` holds the last valid state before a change. If the main file is damaged, QuickSpace saves the original bytes as `config.corrupt-<UUID>.json` and restores the working copy. A missing usable backup or an unsupported schema version produces an error in the window.

## Using the launcher

When adding a folder or shortcut, pick an icon from the grid and a color from the 24 swatches. Categories use the same palette. To keep an existing custom color when renaming an item, leave the swatches untouched.

Click Add shortcut next to Add folder to enter a program path or website address. Click Choose EXE… or type a link beginning with `https://` or `http://`. Name and save the card. Clicking it starts the program or opens the site in your default browser.

- Favorites and Recent are hidden at first. Under Settings → Data, enable Show Favorites tab to see cards marked in the context menu. Record opening history independently enables Recent and shows the ten most recently opened shortcuts. Hiding either tab preserves its data. A separate button clears history.
- Click the gear or press `Ctrl+,` to choose a card layout. List view shows full paths. Compact view places the name beside the icon. The layout survives a restart. Unreachable folders are marked Unavailable.
- `Ctrl+F` focuses search, `Ctrl+N` opens the add form, and `Ctrl+1` through `Ctrl+9` select tabs from left to right. In search, press ↓ to select a result. Use the arrows to move between cards, Enter to open one, and Tab for the next control.
- Manage categories at the top opens the editor. Set or edit a category’s name and color. Drag its left handle to reorder it. Deleting a category leaves its cards under All.
- Click Add folder and paste a path or click Choose folder…. You can also drag a directory from File Explorer into QuickSpace. Review its name, category, icon, and color, then click Save. A duplicate or unavailable path requires confirmation.
- Click a card to open its folder. Right-click to copy the path, edit the card, move it to a category, or delete the shortcut. The folder contents stay on disk.
- Drag a card to save its new position. Within a category tab, only that category’s cards move. Clear any search before reordering.
- Press `Ctrl+Alt+Space` or click QuickSpace in the notification area to show or hide the window. Windows may put the icon in the hidden-icons menu.
- If Windows cannot register the shortcut, click Change shortcut at the bottom. In Settings, enter a combination such as `Ctrl+Alt+F8` or restore `Ctrl+Alt+Space`. A working shortcut is saved across launches.
- The arrow button, Esc, and the system close action hide the window. Launching the EXE again shows the running instance. To quit, choose Exit from the tray icon’s context menu.

## Settings and data transfer

The first-launch prompt offers to start QuickSpace with Windows. Change this later in General or the tray menu. With hidden startup enabled, subsequent launches show a tray icon. Use the shortcut, the icon, or the EXE to show the window.

Appearance controls theme, card layout, width, maximum height, position, and background opacity. General also controls hiding the window, restoring the selected tab, and confirming shortcut deletion.

Under Data you can export JSON, open the configuration directory, import a file, or reset settings. Before you confirm an import, QuickSpace validates the file, creates a backup, and previews category and shortcut counts and the resulting startup setting. A reset restores defaults while keeping your collection and history.

In Settings → Data, select “Clear collection…” and confirm. QuickSpace saves a full JSON export in the `exports` subfolder of the settings folder before removing cards and categories. If the export fails, the collection stays intact. Use “Import JSON…” to restore the saved file.

## Development setup

1. Install Node.js 24 LTS with npm, or a version matching `engines.node` in `package.json`. Run `node --version` in the terminal you will build from.
2. Install Microsoft C++ Build Tools with Desktop development with C++, the x64/x86 MSVC tools, and the Windows SDK. Check that Microsoft Edge WebView2 Runtime is installed.
3. Install stable Rust 1.94 or later via rustup and select `stable-x86_64-pc-windows-msvc`. Check that `rustc -Vv` and `cargo -V` work in PowerShell. [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/).
4. From the project root, install dependencies and check the environment.

```powershell
npm.cmd ci
npm.cmd run tauri -- info
```

Downloading tools and packages for the first time requires internet access. The interface and icons are bundled.

## Running in development

```powershell
npm.cmd run tauri -- dev
```

Tauri starts Vite at `127.0.0.1:1420` and opens a native window. Free the port first if it is in use. To work on HTML and CSS alone, run `npm.cmd run dev` and open the local address it prints. Reading the version via IPC works inside the app.

## Building

```powershell
npm.cmd run build
npm.cmd run tauri -- build --no-bundle
```

The first command checks the frontend build in `dist/`. The second embeds the assets and produces `src-tauri/target/release/quickspace.exe` with x64 MSVC. Running the EXE requires Windows 11 x64 and WebView2.

Run `npm.cmd run tauri -- build --bundles nsis` to build the installer. On the first build Tauri downloads NSIS and the offline WebView2 package. The installer appears in `src-tauri/target/release/bundle/nsis/`. [Tauri Windows installer documentation](https://v2.tauri.app/distribute/windows-installer/).

<a id="support"></a>

## Support the author

If QuickSpace saves you time, you can support development with a voluntary contribution. Thank you!

For USDT, choose the network listed next to the address in the table.

| Currency | Network | Receiving address |
|---|---|---|
| USDT | TON | `UQAPT3mmPg193faFVScymcMPNTx5CLhYv63y1b8TnhgLQe54` |
| USDT | Tron (TRC-20) | `TRTkLwjxXET66bApx7ncnsBqMDtgvsR3Eh` |
| USDT | Ethereum (ERC-20) | `0xbC3C33CeA120F0Cb181fB4700C88a79e8aAA8BD9` |
| USDT | Solana | `AnySNuzgcweAEnkvpZTwrbJVh1h1xArejkpPotefeS9F` |
| BTC | Bitcoin | `bc1qq4lfzz2ndj642l4q5rmcxx6cs6f8vkpfv3upcy` |

## Documentation

QuickSpace is released under the MIT License. You may use, modify, and redistribute it, including commercially. When distributing copies or substantial portions, include the copyright notice and license text. Third-party components have their own licensing terms. [Full QuickSpace license](../../LICENSE.txt).

- [Project specification](../../translations/SPEC.en.md) and [documentation copy](../translations/SPEC.en.md).
- [Architecture and responsibilities](../translations/ARCHITECTURE.en.md).
- [Stages, tasks, and acceptance criteria](../translations/ROADMAP.en.md).
- [Test scenarios, environment, and results](../translations/TESTING.en.md).
- [Changelog](../../translations/CHANGELOG.en.md) and [development instructions](../../translations/AGENTS.en.md).
