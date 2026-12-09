# Technical requirements for QuickSpace v1.0

[English](SPEC.en.md) · [普通话](SPEC.cmn.md) · [हिन्दी](SPEC.hi.md) · [Español](SPEC.es.md) · [العربية الفصحى](SPEC.ar.md) · [Français](SPEC.fr.md) · [বাংলা](SPEC.bn.md) · [Português](SPEC.pt.md) · [Bahasa Indonesia](SPEC.id.md) · [اردو](SPEC.ur.md) · [Русский](SPEC.ru.md) · [Deutsch](SPEC.de.md) · [日本語](SPEC.ja.md) · [Naijá](SPEC.pcm.md) · [مصرى](SPEC.arz.md)

[QuickSpace README](../docs/readme/README.pcm.md)

## 1. About di app

**Name:** QuickSpace  
**Version:** 1.0.0  
**Product type:** Desktop app  
**Operating system:** Windows 11, x64  
**Interface language:** Pick one out of 15 languages for di first installer screen. English na di default. You fit change di language later for Settings.  
**Licence:** MIT. Di full text dey di [`LICENSE.txt`](../LICENSE.txt) file for di project root.

QuickSpace na small desktop app wey help you arrange and open folders for your computer fast, through one launcher wey pop up.

You fit make folder cards, give dem any name, arrange dem by category and open dem for Windows File Explorer.

QuickSpace no be file manager and e no replace Windows File Explorer.

### Principles wey guide di app

- Keep am simple.
- Make e fast.
- Make am easy to use.
- Give am modern interface.
- Use small system resources.
- Make everything work for di computer itself.
- No make internet connection compulsory.
- No require sign-up or sign-in.
- Keep di user data safe.
- Make room to add more features later.

---

## 2. Technologies wey di app use

Use these technologies:

| Technology | Wetin e do |
|---|---|
| Tauri 2.x | Foundation for di desktop app |
| Rust | Backend and communication with Windows |
| HTML5 | Mark up di interface |
| CSS3 | Style di interface |
| Vanilla JavaScript | Logic wey run for di client |
| Vite | Development environment and frontend build |
| JSON | Store data for di device |
| Lucide Icons | Icons for di interface |
| SortableJS | Drag and drop items |
| WebView2 | Show di interface for Windows |

Use stable, up-to-date versions of dependencies wey fit work together.

Only use these ones if you really need dem:

- React.
- Vue.
- Angular.
- TypeScript.
- Electron.
- UI frameworks.
- CSS frameworks.
- Databases.
- External servers.
- Cloud services.
- CDN.

Bundle all di resources wey di app need with am.

For system integration, use official Tauri 2 plugins if dem fit di work.

---

## 3. How person normally go use am

1. Di user turn di computer on.
2. QuickSpace start by itself with Windows.
3. Di app dey run for background and im icon dey system tray.
4. Di user press di global shortcut Ctrl + Alt + Space.
5. Di QuickSpace window show on top of di app wey dey open.
6. Di user choose category or use search.
7. Di user click one folder card.
8. Di folder open for Windows File Explorer.
9. QuickSpace hide by itself.
10. Di app continue to run for background.

You suppose fit call di app whichever program dey open, except where Windows itself get restrictions.

---

## 4. Main window

Di main window na small launcher wey pop up.

### Wetin di window need

- No use di normal system frame.
- No use di usual Windows title bar.
- Round di corners.
- By default, put am for middle of di active monitor.
- Make e show on top of ordinary app windows.
- No give am separate taskbar button.
- Make person fit change di size for settings.
- Support more than one monitor.
- Make e work well with Windows display scaling.
- Limit di size automatically to fit di monitor work area.
- Hide di window and leave di process running.

Default size:

- Width: 720 logical pixels.
- Maximum height: 600 logical pixels.
- Di height depend on how much content dey.
- If plenty cards dey, allow vertical scrolling.

### How di main window take dey arranged

1. Top bar.
2. Search box.
3. Category bar.
4. Grid of cards.
5. Information bar for bottom.

---

## 5. Top bar

Put these things for di top bar:

- QuickSpace logo.
- Di app name.
- Button to add folder.
- Put “Add shortcut” beside am for local Windows programs or websites (from version 1.1).
- Button to manage categories.
- Settings button.
- Button to hide di window.

Use Lucide icons for di buttons.

Show short hint wen person hover on top one button.

---

## 6. Search

Put di search box under di top bar.

Placeholder: “Find folder…”

### Wetin e need

- Focus di search box automatically wen di launcher open.
- Show results as person dey type.
- Ignore capital and small letters for search.
- Search by card name.
- Search by folder path.
- Search by category name.
- Support Cyrillic and Latin letters.
- Ignore spaces for beginning and end of di search.
- Give person button to clear di search.
- Show message if no result dey.

Search all categories no matter which tab person select.

Wen person clear search, go back to di category wey dem select before.

Search only di saved cards, no search di computer whole file system.

---

## 7. Categories

Use categories to group cards.

System tab:

- All.

Di user fit create im own categories.

Examples of categories:

- Personal.
- Work.
- Development.
- Documents.
- Projects.
- Content.

No create example folders or categories for first launch unless di user agree.

### How to manage categories

Make di user fit:

- Create categories.
- Rename categories.
- Delete categories.
- Change di colour of one category.
- Drag and drop categories to change their order.

Show categories as horizontal tabs.

Make tabs wrap as di window fill up. Wen dem reach di height limit, make categories and cards scroll up and down together.

Version 1.0 no get categories inside categories.

Wen person delete one category, keep im cards and mark dem “No category”.

---

## 8. Folder cards

Di card na di main item for di interface.

### Wetin dey inside one card

- Icon.
- Folder name.
- Colour wey di user choose.
- Mark if di folder no dey available, wen e necessary.

No leave di full path on screen all di time, so di interface no go too full.

Show di full path as hint wen di pointer dey on di card.

### How e behave

One click open di folder for Windows File Explorer.

Person no need double-click.

If di folder open well, hide QuickSpace if di user turn on dat setting.

If e no open, keep di window visible and show message wey person fit understand.

### Card right-click menu

Wen person right-click, show menu with these actions:

- Open folder.
- Copy path.
- Edit.
- Move to category.
- Delete shortcut.

Wen person delete card, keep di real folder and everything inside am.

### Drag and drop

Use SortableJS to change di order of cards.

Save di order automatically.

No let drag and drop open folder by mistake.

Turn off reordering while search dey active.

---

## 9. How to add folder

Give person three ways to add folder:

1. Use di “Add folder” button.
2. Paste di folder path by hand.
3. Drag folder from Windows File Explorer enter di QuickSpace window.

Use di standard Windows dialog to choose folder.

For drag and drop wey come from outside, use Tauri capabilities wey fit am. Browser HTML Drag and Drop alone no do.

### Form to add folder

Fields:

- Name.
- Path to di folder.
- Category.
- Colour.
- Icon.

Buttons:

- Choose folder.
- Save.
- Cancel.

### How di form work

Wen person select folder, fill in im real name automatically.

Di user fit change di card name.

Di card name no change di real folder name.

Show preview of di card.

Check say di path correct and di folder dey there.

If dem try add di same path again, warn dem, but allow another card if dem confirm.

If di folder dey drive or network share wey no dey available for now, warn di user and let am save.

---

## 10. How to edit card

Di form to edit card resemble di one for adding am.

Di user fit change:

- Name.
- Path.
- Category.
- Colour.
- Icon.

Save di changes for di device.

Editing di card no change di real files or folders.

---

## 11. Icons and colours

Use Lucide Icons.

Provide one set of icons:

- Folder.
- Folder Open.
- File Text.
- Download.
- Image.
- Camera.
- Video.
- Music.
- Code.
- Briefcase.
- Archive.
- Book.
- Graduation Cap.
- Star.
- Heart.
- Hard Drive.
- Globe.
- Terminal.
- Settings.
- Package.

Wen person add or edit folder or shortcut, show all 20 icons for one grid. Give each icon accessibility label and hover hint.

Di cards and categories share one palette wey get these base colours:

- Yellow.
- Orange.
- Red.
- Pink.
- Purple.
- Blue.
- Light blue.
- Green.
- Brown.
- Grey.

Add lemon, amber, coral, burgundy, raspberry, lilac, indigo, turquoise, mint, emerald, olive, lime, sand and graphite colours. For di forms, choose from these 24 colours. Wen you edit, keep any old custom colour until you pick another one.

Di default icon na Folder.

Di default colour na neutral gold.

---

## 12. How cards fit show

Provide three views.

### Tiles

- Big icons.
- Put di name under di icon.
- Make di grid adjust to di space.
- Use dis view by default.

### Compact

- Small icons.
- Put di name for di right of di icon.
- Show more cards for di screen.

### List

- Icon.
- Name.
- Path to di folder.
- One card for each row.

Keep di selected view wen person open di app again.

---

## 13. Global keyboard shortcuts

Default key combination:

Ctrl + Alt + Space.

Register di shortcut with di system so e go work everywhere.

Press am again to hide di window.

Make person fit change di global shortcut for settings.

If another program dey use di keys, show message and ask person to choose another combination.

Keep di old working shortcut until registration of di new one succeed.

### Local keyboard shortcuts

| Keys | Action |
|---|---|
| Esc | Close menu or dialog, or hide di window |
| Enter | Open di card wey person select |
| Arrow keys | Move between cards |
| Ctrl + N | Add folder |
| Ctrl + F | Focus di search box |
| Ctrl + 1–9 | Switch category |
| Ctrl + , | Open settings |
| Tab | Move between interface controls |

No let shortcuts disturb person wen e dey type inside form.

---

## 14. System tray

Di app need im own icon for Windows system tray.

One click on di icon show or hide di main window.

Right-click menu:

- Open QuickSpace.
- Add folder.
- Settings.
- Start with Windows.
- Exit.

Na only “Exit” go shut down di whole app.

Stop more than one copy of QuickSpace from running at di same time.

If person start di app again, activate di copy wey dey run already.

---

## 15. How di window behave

Make QuickSpace support these actions:

- Hide after folder open.
- Hide wen di window lose focus.
- Hide wen person press Esc.
- Hide wen person press di global shortcut again.
- Show am again from di tray.
- Focus search automatically.
- Clear search wen di window reopen.

Pause hiding on focus loss while di folder picker dey open, person dey edit card or change settings.

Window position:

- Middle of di active monitor.
- Top of di active monitor.
- Beside di mouse pointer.

Make di window stay inside di screen work area.

---

## 16. App settings

Divide di settings into groups.

### General

- Start with Windows.
- Start hidden.
- Hide after folder open.
- Hide wen di window lose focus.
- Remember di last category wey person choose.
- Ask before deleting cards.

### Appearance

- Light theme.
- Dark theme.
- Follow system theme.
- Card view.
- Window width.
- Maximum window height.
- Window position.
- Window background opacity.

Make sure person still fit read text wen opacity change. If di system no support transparent window, use solid background without error.

### Keyboard shortcuts

- Change di global shortcut.
- Restore di default shortcut.
- Help about local shortcuts.

### Data

- Export configuration.
- Import configuration.
- Open di folder wey hold di settings.
- Reset app settings.

### About di app

- Di app name.
- Current version.
- Short description.

No invent author details, licence or links to website wey no exist.

---

## 17. Favourites

Make person fit mark card as favourite.

Give favourite cards their own “Favourites” system tab. Hide am by default. For “Data”, tick “Show Favourites tab” to show am. If person hide am again, keep di marks.

Di card still belong to im main category.

Adding card to favourites no create another copy.

---

## 18. Recent folders

Give “Recent” im own system tab. For first launch, turn off history and hide di tab. “Save opening history” turn on recording and show di tab, whether “Favourites” dey on or off.

Show recent folders wey person open through QuickSpace.

Show up to 10.

Arrange from last one wey open to oldest.

No track wetin di user dey do for Windows File Explorer or other programs.

Make person fit turn off history and clear am.

---

## 19. How to check whether folder dey available

Di app must support:

- Local drives.
- External drives.
- USB drives.
- Network folders.
- UNC paths.
- Folders wey get spaces or Cyrillic letters for their name.

If di app no fit reach di folder:

- Keep di card.
- Mark di card to show say di folder no dey available.
- Show message if person try open am.
- Let di user change di path.

Checking whether folder dey available no suppose block di interface.

No scan di file system all di time.

Check paths asynchronously wen necessary and limit how many checks fit run at once.

If one network share no dey available, di launcher no suppose hang.

---

## 20. How to store data

Keep all data locally as JSON.

Use di system app-data folder wey Tauri Path API return.

No store user settings inside di folder wey di app install.

Suggested layout:

```text
QuickSpace/
├── config.json
└── config.backup.json
```

Wetin dey inside config.json:

- Data schema version.
- App settings.
- Categories.
- Folder cards.
- Item order.
- Favourites.
- Usage history.

### Example of di JSON structure

```json
{
  "schemaVersion": 1,
  "settings": {
    "theme": "system",
    "language": "en",
    "globalShortcut": "Ctrl+Alt+Space",
    "autostart": false,
    "startMinimized": true,
    "hideAfterOpen": true,
    "hideOnBlur": true,
    "rememberCategory": true,
    "confirmDelete": true,
    "showRecent": false,
    "showFavorites": false,
    "viewMode": "grid",
    "windowWidth": 720,
    "windowMaxHeight": 600,
    "windowPosition": "center",
    "backgroundOpacity": 100,
    "lastCategoryId": null
  },
  "categories": [
    {
      "id": "category-uuid",
      "name": "Разработка",
      "color": "#82A9F3",
      "order": 0
    }
  ],
  "folders": [
    {
      "id": "folder-uuid",
      "name": "Мои проекты",
      "path": "D:\\Projects",
      "categoryId": "category-uuid",
      "icon": "folder",
      "color": "#DCB264",
      "order": 0,
      "favorite": false,
      "createdAt": "2026-01-01T12:00:00Z",
      "updatedAt": "2026-01-01T12:00:00Z",
      "lastOpenedAt": null
    }
  ]
}
```

Use UUID for identifiers.

For cards wey no get category, set categoryId to null.

No store system categories like categories wey di user create.

Build recent-folder history from lastOpenedAt.

Dis data na example of di structure. No put am inside di configuration for first launch.

### Wetin saving data require

- Save automatically after changes.
- Write files atomically or with another method wey safe reach dat level.
- Guard against two writes at di same time.
- Keep backup of di last good configuration.
- Validate di data wen you load am.
- Restore from backup if di main file spoil.
- Allow future migrations of di data schema.

No overwrite damaged user data until you don make backup.

---

## 21. Import and export

Let person export di configuration as JSON through di system save dialog.

Use di system file picker for import.

Before import:

1. Check di file format.
2. Check di schema version.
3. Check say di structure correct.
4. Back up di current configuration.
5. Ask before you replace di data.

If import fail, leave di current configuration as e dey.

Version 1.0 no need to merge different configurations.

---

For Settings → Data, choose “Clear collection…” and confirm. QuickSpace save full JSON for di `exports` subfolder inside di settings folder before e remove cards and categories. If export fail, your collection still dey. Choose “Import JSON…” to bring am back.

## 22. Interface design

Visual style:

- Modern, simple design.
- Elements from Fluent Design.
- Di light look of Spotlight.
- Neat typography.
- Clear visual hierarchy.
- No add decoration wey no get work to do.

### Basic requirements

- Round item corners by 8–12 px.
- Round di main window corners by about 16 px.
- Use consistent spacing.
- Use soft shadows.
- Use neutral colours.
- Make hover states clear.
- Show focus clearly.
- Use smooth animations wey last 100–180 ms.
- Respect di system setting for reduced motion.

### Font

Use di system font stack:

```css
font-family: "Segoe UI Variable", "Segoe UI", sans-serif;
```

### Colour themes

Light theme:

- Background: #F7F8FA.
- Cards: #FFFFFF.
- Main text: #202124.
- Secondary text: #6B7280.
- Borders: #E5E7EB.
- Accent: #6366F1.

Dark theme:

- Background: #18181B.
- Cards: #242428.
- Main text: #F4F4F5.
- Secondary text: #A1A1AA.
- Borders: #34343A.
- Accent: #818CF8.

Put all main colours, sizes and spacing for CSS Custom Properties.

No use pictures or emoji in place of interface icons.

---

## 23. Project architecture

Split di app into logical modules wey fit work independently.

Wetin frontend dey handle:

- Show di interface.
- Forms.
- Search.
- Filtering.
- Navigation.
- Right-click menus.
- Manage di state of di interface.

Wetin backend dey handle:

- Work with di file system.
- Open folders.
- Check paths.
- Read and write configuration.
- Validate data.
- Global keyboard shortcuts.
- System tray.
- Automatic startup.
- Manage windows.

Di backend na di source of truth for di state wey dem save.

No create different independent ways to store di same data.

### Suggested project layout

```text
quickspace/
├── src/
│   ├── index.html
│   ├── main.js
│   ├── assets/
│   │   ├── icons/
│   │   └── logo.svg
│   ├── styles/
│   │   ├── variables.css
│   │   ├── reset.css
│   │   ├── base.css
│   │   ├── layout.css
│   │   ├── components.css
│   │   └── themes.css
│   └── js/
│       ├── app.js
│       ├── state.js
│       ├── api.js
│       ├── folders.js
│       ├── categories.js
│       ├── search.js
│       ├── settings.js
│       ├── shortcuts.js
│       ├── context-menu.js
│       ├── drag-drop.js
│       ├── dialogs.js
│       ├── notifications.js
│       └── utils.js
├── src-tauri/
│   ├── capabilities/
│   ├── icons/
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── commands.rs
│   │   ├── config.rs
│   │   ├── models.rs
│   │   ├── folders.rs
│   │   ├── tray.rs
│   │   ├── shortcuts.rs
│   │   └── window.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── tests/
├── docs/
├── package.json
├── vite.config.js
├── README.md
├── CHANGELOG.md
└── .gitignore
```

Dis layout na recommendation. You fit change am if you get technical reason.

No create empty modules wey nothing dey use.

---

## 24. Backend API

Provide small set of typed Tauri Commands.

Example commands:

- get_config
- create_folder
- update_folder
- delete_folder
- reorder_folders
- create_category
- update_category
- delete_category
- reorder_categories
- open_folder
- check_folder_exists
- toggle_favorite
- clear_recent
- update_settings
- import_config
- export_config
- reset_settings
- register_global_shortcut
- show_launcher
- hide_launcher
- quit_app

You fit adjust command names during development.

Every command must return predictable result or structured error.

Validate input for di Rust side.

No trust data just because e come from di local frontend.

---

## 25. Security

QuickSpace must not do these things:

- Delete real folders.
- Rename real folders.
- Move files.
- Change wetin dey inside di user files.
- Send user data go internet.
- Collect telemetry.
- Run arbitrary operating-system commands.
- Ask for administrator rights wen e no need dem.

Open folders through safe system API or suitable restricted Tauri mechanism.

No join user input together to form shell commands.

No use eval.

Handle user names and paths safely before you put dem for HTML.

Give Tauri Capabilities only di permissions wey dem need.

Set up Content Security Policy.

No load remote web pages inside di main app window.

---

## 26. Performance

Make di app respond well even if several hundred cards dey.

Performance targets:

- Show launcher wey don dey run within 200 ms.
- Make search respond within 50 ms for 500 cards.
- No keep di processor busy for background all di time.
- No run blocking file-system operations for di UI thread.
- No noticeable delay wen person switch category.
- Keep RAM use low, bearing WebView2 in mind.

Use these figures as targets for tuning. Dem no be guaranteed timings.

Measure actual performance during testing.

---

## 27. How to handle errors

Handle these situations:

- Di folder no exist.
- Di drive don disconnect.
- Di network share no dey available.
- Di user no get permission.
- File Explorer no gree open.
- Di app no fit save configuration.
- Di JSON file don spoil.
- Di import no valid.
- Global keyboard shortcut clash.
- Di app no fit turn on automatic startup.
- Di app no fit initialise.

For minor errors, show small notices inside di interface.

For critical errors, show clear messages inside dialogs.

Show person message wey e fit understand. No show raw exceptions or technical traces instead.

---

## 28. First launch

Show empty interface di first time di app start.

Main message:

“Your favourite folders dey close to hand.”

Extra text:

“Add your first folder so you fit reach am fast.”

Button:

“Add folder”.

Also show hint with di global keyboard shortcut.

Offer to start di app with Windows.

No turn on automatic startup unless di user agree.

No create example paths to folders wey no exist.

---

## 29. How to build and share di app

Prepare these things:

- Development mode.
- Production build.
- Installer for Windows x64.
- App icon.
- System tray icon.
- Installation instructions.
- Instructions for person wey wan build am.

Use di standard Tauri build tools.

NSIS EXE na di preferred installer format.

Take Microsoft Edge WebView2 Runtime availability into account.

After installation, make di app work without Node.js, Rust or development environment.

Person no need internet for normal use.

No add automatic updates for di first version.

No call di app digitally signed unless e really get digital signature.

---

## 30. Testing

Test these scenarios:

- First launch.
- Start di app again.
- Create card.
- Edit card.
- Delete card.
- Create and delete category.
- Drag and drop cards.
- Drag folder from File Explorer.
- Search by name and path.
- Open local folder.
- Open folder wey get Cyrillic letters for im path.
- Open folder wey get spaces for im path.
- Use external drive.
- Use network folder wey no dey available.
- Check di global keyboard shortcut.
- Test shortcut clash.
- Check di system tray.
- Automatic startup.
- Hide window wen focus leave am.
- Use di system folder picker.
- Keep settings after restart.
- Switch themes.
- Import and export.
- Recover from damaged configuration.
- Work with more than one monitor.
- Test Windows display scaling at 100%, 125%, 150% and 200%.
- Work with 500 cards.
- Install and uninstall di app.

Add automated tests for data models, validation, migrations, saving configuration and basic card operations.

Test system scenarios wey need real Windows separately.

---

## Program and website shortcuts for version 1.1

“Add shortcut” take full path to local EXE or HTTP/HTTPS address. “Choose EXE…” open di system file picker. Wen person click saved card, QuickSpace run di EXE without arguments or send di address to di default browser. Picking file, saving, checking availability or importing no launch di target. Like folder cards, shortcuts support editing, categories, search, favourites and history.

Field `kind` for item `folders` accept `folder`, `program` or `website`. If di field no dey, na folder for di old format. For website, `path` hold di complete address, including parameters and fragment.

## 31. Limits for version 1.0

No implement these things for di first version:

- Cloud sync.
- User registration.
- Run arbitrary programs.
- Open websites.
- Open individual files.
- Workspaces wey join different resources.
- Categories inside categories.
- Full file manager.
- Integration with File Explorer right-click menu.
- Search di whole file system.
- Plugins.
- Automatic updates.
- Telemetry.
- Artificial intelligence.

Make di architecture allow these features later without rebuilding di whole app from scratch.

---

## 32. Development stages

### Stage 1. Set up di project

- Create di Tauri 2 project.
- Set up Vite and Vanilla JavaScript.
- Prepare di project layout.
- Set up di build.
- Check say di app fit start.

### Stage 2. Connect di app to di system

- Create pop-up window.
- Implement di system tray icon.
- Register global keyboard shortcut.
- Implement how to show and hide di window.
- Implement how to open folders.
- Prevent multiple running instances.

### Stage 3. Data model

- Create Rust models.
- Implement JSON storage.
- Add data validation.
- Implement backup.
- Prepare how to migrate di data.

### Stage 4. Main interface

- Top bar.
- Search.
- Categories.
- Grid of cards.
- Empty states.
- Notifications.

### Stage 5. Manage cards

- Add cards.
- Edit cards.
- Delete cards.
- Right-click menu.
- Choose icons and colours.
- Drag and drop.

### Stage 6. Extra features

- Favourites.
- Recent items.
- Card views.
- Check whether folders dey available.
- Keyboard navigation.

### Stage 7. Settings

- Themes.
- Automatic startup.
- How di window behave.
- Keyboard shortcuts.
- Import and export.

### Stage 8. Finish di release

- Testing.
- Fix bugs.
- Tune performance.
- Documentation.
- Build installer.

Make sure di project dey work at di end of every stage.

---

## 33. How to know say di app ready

QuickSpace 1.0 ready if:

- Di app install for Windows 11.
- Di app run without development environment.
- Di global keyboard shortcut bring up di launcher.
- Di system tray work well.
- Person fit create, edit and delete cards.
- Categories work well.
- Folders open for standard File Explorer.
- Search work without noticeable delay.
- Settings stay saved between runs.
- Automatic startup work after di user enable am.
- Import and export work well.
- Folders wey no dey available no cause hanging.
- Di app work without internet.
- Di user real files and folders stay as dem dey.
- No known critical error dey.
- Documentation and installer dey ready.

---

## 34. Instructions for Codex

You be experienced desktop app developer wey specialise in Tauri 2, Rust, JavaScript and Windows.

Develop QuickSpace according to these technical requirements.

Before you start implementation:

1. Read all di requirements.
2. Check wetin dey di project already.
3. Check di installed tools and dependencies.
4. Identify any technical limits.
5. Prepare plan with stages in order.
6. Record di architecture decisions for di docs.

While you dey develop am:

- Follow KISS, DRY and YAGNI.
- Use simple modular architecture.
- No complicate code for nothing.
- No add features wey di specification no ask for.
- Give variables and functions names wey clear.
- Give each module im own responsibility.
- Check say dependencies fit work together.
- Use di official Tauri 2 documentation.
- No use old Tauri 1 APIs.
- No replace working features with placeholders.
- No hide build or test errors.
- No change existing user files unless e necessary.
- No run destructive commands.
- Run di available checks after every stage.
- Update di docs as development dey go.

Create these documents:

- [README.md](../docs/readme/README.pcm.md) — description, installation, how to run and build am.
- [CHANGELOG.md](CHANGELOG.pcm.md) — record of changes.
- [docs/SPEC.md](../docs/translations/SPEC.pcm.md) — technical specification.
- [docs/ARCHITECTURE.md](../docs/translations/ARCHITECTURE.pcm.md) — how di app dey put together.
- [docs/ROADMAP.md](../docs/translations/ROADMAP.pcm.md) — development stages.
- [docs/TESTING.md](../docs/translations/TESTING.pcm.md) — test scenarios and results.
- [AGENTS.md](AGENTS.pcm.md) — standing instructions for coding agents.

If di tools wey you choose no fit meet one requirement, explain why and suggest another way. Agree with di user before changing major requirements.

No claim say tests or build pass if you no actually run dem.

Start by studying di specification and preparing di plan. Then implement stage one.
