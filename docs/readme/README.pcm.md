# QuickSpace

[English](README.en.md) · [普通话](README.cmn.md) · [हिन्दी](README.hi.md) · [Español](README.es.md) · [العربية الفصحى](README.ar.md) · [Français](README.fr.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md) · [اردو](README.ur.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [Naijá](README.pcm.md) · [مصرى](README.arz.md)

With QuickSpace, you fit open di folders, apps and websites wey you dey use well well from one window for Windows 11 x64.

- Press `Ctrl+Alt+Space` to bring up di launcher, then use name, path or category to find di shortcut wey you want.
- Put shortcuts for di same task together. Give dem different colours and icons so you fit spot di right card quick.

![Empty QuickSpace window with button to add di first folder](../screenshots/demo-1.jpg)

![QuickSpace dey show categories and four shortcut cards](../screenshots/demo-2.jpg)

Dem last update dis README on 9 December 2026.

## How to install am for Windows 11 x64

1. Run [QuickSpace_1.2.0_x64-setup.exe](../../src-tauri/target/release/bundle/nsis/QuickSpace_1.2.0_x64-setup.exe). Di installer go install di app for di current user. Di package carry offline installer for Microsoft Edge WebView2 Runtime. QuickSpace no get digital signature. Pick one out of 15 languages for di first installer screen. English na di default. You fit change di language later for Settings.
2. Open QuickSpace from di Start menu. Di first time, choose whether e go start with Windows. Click “Add folder”, choose di folder and save di card. Next time, press `Ctrl+Alt+Space` to show di window.
3. To uninstall am, choose “Exit” from di tray, then open Settings → Apps → Installed apps → QuickSpace → Uninstall. You fit choose separately whether to delete your user data. If you wan move your collection, export am as JSON first.

## Data wey dey your computer

Di first time QuickSpace start, e create empty settings for `%LOCALAPPDATA%\app.quickspace.launcher\config.json`. Di `config.backup.json` file beside am keep di last good settings from before di change. If di main file spoil, di app save di original bytes as `config.corrupt-<UUID>.json` and bring back di good copy. If no good backup dey, or di app no support di schema version, you go see error for di window.

## How to use di launcher

Wen you dey add folder or shortcut, pick one icon from di grid and one of di 24 colours. Di category editor get di same colours. If you wan change name but keep one custom colour wey you choose before, leave di colour samples as dem dey.

“Add shortcut” dey beside “Add folder”. E accept program path or website address. Click “Choose EXE…” or type link wey start with `https://` or `http://`. Give di card name and save am. Click am to start di program or open di site for your default browser.

- “Favourites” and “Recent” tabs hide at first. For Settings → Data, turn on “Show Favourites tab” to see cards wey you mark from di right-click menu. “Save opening history” get im own switch. E show di “Recent” tab with di last ten shortcuts wey you open. If you hide di tabs, your marks and history still dey. Another button fit clear di history.
- Click di gear or press `Ctrl+,` to choose how cards go look. List view show di full path. Compact view put di name beside di icon. Your choice stay even after restart. Folder wey di app no fit reach go show “Unavailable”.
- `Ctrl+F` take you go search, `Ctrl+N` open di form to add item, and `Ctrl+1` to `Ctrl+9` pick tabs from left to right. Inside search, press ↓ to select one result. Arrow keys move between cards, Enter open di one wey you pick and Tab move to di next control.
- “Manage categories” for di top let you set or change name and colour. Drag di handle for di left to change di order. If you delete one category, im cards still dey di “All” tab.
- Click “Add folder”. Paste di path, click “Choose folder…” or drag di folder from File Explorer enter di window. Check di name, category, icon and colour, then save. If di path don dey there before or di app no fit reach am, e go ask you to confirm again.
- Click one card to open di folder. Right-click to copy di path, edit di card, move am to another category or delete di shortcut. Di files inside di folder stay for your disk.
- Drag one card to save im new position. Inside one category tab, na only cards for dat category go change order. Clear di search before you arrange cards.
- Press `Ctrl+Alt+Space` or click di QuickSpace icon for di notification area to show or hide di window. Windows fit put di icon inside di hidden-icons menu.
- If Windows no fit register di key combination, click “Change shortcut” for di bottom of di window. For settings, you fit choose something like `Ctrl+Alt+F8` or bring back `Ctrl+Alt+Space`. Di combination wey work go still dey next time.
- Di arrow button, Esc and di normal close button hide di window. If you run di EXE again, e go show di one wey don dey run. To stop di app, choose “Exit” from di icon right-click menu.

## Settings and how to move your data

Di first time you open di app, you fit set am to start with Windows. Later, change am under “General” or from di tray menu. If hidden startup dey on, after di first run na di tray icon you go see. Use di keys, click di icon or run di EXE again to show di window.

For “Appearance”, set di theme, card view, width, maximum height, position and how solid di background look. “General” also control how di window hide, whether e remember di tab and whether e ask before e delete shortcut.

For “Data”, you fit export JSON, open di settings folder, import file or reset settings. Before you confirm import, QuickSpace check di file, make backup and show how many categories and shortcuts dey and whether automatic startup go dey on. Reset bring back default settings and keep your collection and history.

For Settings → Data, choose “Clear collection…” and confirm. QuickSpace save full JSON for di `exports` subfolder inside di settings folder before e remove cards and categories. If export fail, your collection still dey. Choose “Import JSON…” to bring am back.

## How to set up di development environment

1. Install Node.js 24 LTS with npm, or another version wey meet `engines.node` for `package.json`. Check `node --version` for di same terminal wey you go use to build.
2. Install Microsoft C++ Build Tools with “Desktop development with C++”, MSVC x64/x86 and Windows SDK. Check say Microsoft Edge WebView2 Runtime dey installed.
3. Use rustup to install stable Rust 1.94 or newer and choose `stable-x86_64-pc-windows-msvc`. Make sure `rustc -Vv` and `cargo -V` work for PowerShell. [Tauri setup guide for Windows](https://v2.tauri.app/start/prerequisites/).
4. From di project root, install di dependencies and check di environment.

```powershell
npm.cmd ci
npm.cmd run tauri -- info
```

You need internet di first time you download di tools and packages. Di interface and icons dey inside di app.

## How to run am for development

```powershell
npm.cmd run tauri -- dev
```

Tauri start Vite for `127.0.0.1:1420` and open native window. If something dey use di port, free am first. To work on only HTML and CSS, run `npm.cmd run dev` and open di local address wey show. Inside di app, you fit read di version through IPC.

## How to build am

```powershell
npm.cmd run build
npm.cmd run tauri -- build --no-bundle
```

Di first command check say di frontend build for `dist/`. Di second one pack di assets inside and build `src-tauri/target/release/quickspace.exe` with x64 MSVC. To run di EXE, Windows 11 x64 and WebView2 do.

Run `npm.cmd run tauri -- build --bundles nsis` to build di installer. Di first time, Tauri go download NSIS and di offline WebView2 package. You go find di installer for `src-tauri/target/release/bundle/nsis/`. [Tauri guide for sharing Windows apps](https://v2.tauri.app/distribute/windows-installer/).

<a id="support"></a>

## Support di developer

If QuickSpace dey save you time, you fit support di work with any donation wey you wan give. Thank you!

If you dey send USDT, choose di same network for your wallet as di one wey dey di address row.

| Currency | Network | Address to send am to |
|---|---|---|
| USDT | TON | `UQAPT3mmPg193faFVScymcMPNTx5CLhYv63y1b8TnhgLQe54` |
| USDT | Tron (TRC-20) | `TRTkLwjxXET66bApx7ncnsBqMDtgvsR3Eh` |
| USDT | Ethereum (ERC-20) | `0xbC3C33CeA120F0Cb181fB4700C88a79e8aAA8BD9` |
| USDT | Solana | `AnySNuzgcweAEnkvpZTwrbJVh1h1xArejkpPotefeS9F` |
| BTC | Bitcoin | `bc1qq4lfzz2ndj642l4q5rmcxx6cs6f8vkpfv3upcy` |

## Project documents

QuickSpace dey under di MIT licence. You fit use, change and share di program, even for business. Keep di copyright notice and licence text for copies or substantial parts of di program. Components wey come from other people follow di terms wey their rights holders set. [Full QuickSpace licence](../../LICENSE.txt).

- [Wetín di project suppose do](../../translations/SPEC.pcm.md) and [di copy for di docs](../translations/SPEC.pcm.md).
- [How di app dey put together and wetín each part dey handle](../translations/ARCHITECTURE.pcm.md).
- [Di stages, tasks and how to know say each stage don finish](../translations/ROADMAP.pcm.md).
- [Test cases, environment and di results wey dem get](../translations/TESTING.pcm.md).
- [Record of changes](../../translations/CHANGELOG.pcm.md) and [instructions for developers](../../translations/AGENTS.pcm.md).
