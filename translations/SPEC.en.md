# Technical specifications - QuickSpace v1.0

[English](SPEC.en.md) · [普通话](SPEC.cmn.md) · [हिन्दी](SPEC.hi.md) · [Español](SPEC.es.md) · [العربية الفصحى](SPEC.ar.md) · [Français](SPEC.fr.md) · [বাংলা](SPEC.bn.md) · [Português](SPEC.pt.md) · [Bahasa Indonesia](SPEC.id.md) · [اردو](SPEC.ur.md) · [Русский](SPEC.ru.md) · [Deutsch](SPEC.de.md) · [日本語](SPEC.ja.md) · [Naijá](SPEC.pcm.md) · [مصرى](SPEC.arz.md)

[QuickSpace README](../docs/readme/README.en.md)

## 1. General information

**Name:** QuickSpace  
**Version:** 1.0.0  
**Product Type:** Desktop Application  
**Operating system:** Windows 11, x64  
**Interface language:** Choose one of 15 languages on the first installer screen. English is selected by default. You can change the language later in Settings.  
**License:** MIT. The full text is in the root file [`LICENSE.txt`](../LICENSE.txt).

QuickSpace is a lightweight desktop application for organizing and quickly accessing local computer folders through a visual pop-up launcher.

The application allows you to create folder cards, assign them arbitrary names, distribute them into categories and open them in standard Windows Explorer.

QuickSpace is not a file manager and does not replace Windows Explorer.

### Basic principles

- Minimalism.
- High speed.
- Ease of use.
- Modern interface.
- Low resource consumption.
- Completely local work.
- No required internet connection.
- Lack of registration and authorization.
- Security of user data.
- Possibility of further expansion of functionality.

---

## 2. Technology stack

Use the following technologies:

| Technology | Purpose |
|---|---|
| Tauri 2.x | The basis of a desktop application |
| Rust | Backend and interaction with Windows |
| HTML5 | Interface markup |
| CSS3 | Interface styling |
| Vanilla JavaScript | Client logic |
| Vite | Development environment and frontend build |
| JSON | Local data storage |
| Lucide Icons | Interface icons |
| SortableJS | Drag and drop elements |
| WebView2 | Displaying the Interface on Windows |

Use current stable and compatible versions of dependencies.

Do not use unless necessary:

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

All required resources must be provided with the application.

For system integration, use official Tauri 2 plugins if they are suitable for the task.

---

## 3. Main use case

1. The user turns on the computer.
2. QuickSpace automatically starts with Windows.
3. The application runs in the background and appears in the system tray.
4. The user presses the global combination Ctrl + Alt + Space.
5. The QuickSpace window appears on top of the current application.
6. The user selects the desired category or uses the search.
7. The user clicks on a folder card.
8. The folder opens in standard Windows Explorer.
9. QuickSpace is automatically hidden.
10. The application continues to run in the background.

Calling an application should not depend on what program is currently open, with the exception of Windows system restrictions.

---

## 4. Main window

The main window is a compact pop-up launcher.

### Window requirements

- Without standard system frame.
- Without the standard Windows header.
- Rounded corners.
- The default position is centered on the active monitor.
- Display on top of regular application windows.
- Lack of a separate button on the taskbar.
- Ability to change sizes through settings.
- Multiple monitor support.
- Correct operation when scaling Windows.
- Automatic limitation of the size of the monitor's working area.
- Hiding instead of ending the process.

Default sizes:

- Width: 720 logical pixels.
- Maximum height: 600 logical pixels.
- The height depends on the amount of content.
- When there are a large number of cards, vertical scrolling appears.

### Main window structure

1. Top panel.
2. Search field.
3. Category panel.
4. Grid of cards.
5. Bottom information panel.

---

## 5. Top panel

Place in the top panel:

- QuickSpace logo.
- Application name.
- Add folder button.
- Next to it is the “Add a shortcut” button for a local Windows program or website (starting from version 1.1).
- Category management button.
- Settings button.
- Hide window button.

For buttons use Lucide icons.

When you hover over the button, display a short hint.

---

## 6. Search

Place the search field under the top panel.

Placeholder: "Find folder..."

### Requirements

- Automatic focus when opening the launcher.
- Search in real time.
- Case insensitive search.
- Search by card name.
- Search by folder path.
- Search by category name.
- Support for Cyrillic and Latin alphabet.
- Ignore spaces at the beginning and end of the request.
- Clear search query button.
- Display a message if there are no results.

The search should work across all categories, regardless of the selected tab.

Clearing a search query restores the previously selected category.

The search is carried out only among saved cards, and not throughout the entire file system of the computer.

---

## 7. Categories

Categories are designed to group cards.

System tab:

- All.

Custom categories are created independently.

Examples of categories:

- Personal.
- Work.
- Development.
- Documents.
- Projects.
- Content.

Do not create demo categories and folders on first launch without the user's consent.

### Category management

The user must be able to:

- Create categories.
- Rename categories.
- Delete categories.
- Change category color.
- Change the order of categories by dragging and dropping.

Categories are displayed in horizontal tabs.

Category tabs are moved to the next lines along the width of the window. If the maximum height is reached, categories and cards scroll together vertically.

Nested categories are not provided in version 1.0.

When you delete a category, its cards are not deleted, but are transferred to the “No category” state.

---

## 8. Folder cards

The card is the main element of the interface.

### Card contents

- Icon.
- Folder name.
- Custom color.
- Folder unavailable indicator if necessary.

The full path is not displayed constantly so as not to overload the interface.

When you hover over a card, show the full path in a tooltip.

### Behavior

One click opens the folder in standard Windows Explorer.

No double click required.

If a request to open a folder is successful, QuickSpace is hidden if the corresponding setting is enabled.

If there is an opening error, the window remains visible and a clear message is displayed.

### Card context menu

When you right-click, a menu appears:

- Open folder.
- Copy path.
- Edit.
- Move to category.
- Remove shortcut.

Deleting a card should not delete the actual folder or its contents.

### Drag and drop

Use SortableJS to change the order of cards.

The order is saved automatically.

Drag and drop should not result in accidental opening of a folder.

In active search mode, reordering is disabled.

---

## 9. Adding a folder

Provide three ways to add:

1. Via the “Add Folder” button.
2. Through manual path insertion.
3. By dragging a folder from Windows Explorer into the QuickSpace window.

To select a folder, use the standard Windows system dialog.

For external drag and drop, use the appropriate Tauri capabilities, and not just browser-based HTML Drag and Drop.

### Addition form

Fields:

- Title.
- Path to the folder.
- Category.
- Color.
- Icon.

Buttons:

- Select a folder.
- Save.
- Cancel.

### Form behavior

After selecting a folder, automatically substitute its actual name.

The user can change the name of the card.

The name of the card does not affect the name of the actual folder.

Provide a preview of the card.

Check that the path is correct and the folder exists.

When trying to add the same path again, show a warning, but allow the creation of a separate card when the user confirms.

If the folder is located on a temporarily unavailable drive or network resource, allow saving after a warning.

---

## 10. Editing a card

The editing form is similar to the adding form.

The user can change:

- Title.
- Path.
- Category.
- Color.
- An icon.

Changes are saved locally.

When editing a card, the actual files and folders do not change.

---

## 11. Icons and colors

Use Lucide Icons.

Provide a set of icons:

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

When adding and editing folders and shortcuts, show all 20 icons in a grid. Each icon has an accessibility label and a hover tooltip.

The general palette of cards and categories includes the following basic colors:

- Yellow.
- Orange.
- Red.
- Pink.
- Violet.
- Blue.
- Light blue.
- Green.
- Brown.
- Grey.

Complete the set with lemon, amber, coral, burgundy, raspberry, lilac, indigo, turquoise, mint, emerald, olive, lime, sand and graphite. In the forms, choose a color from these 24 samples. When editing, a previously saved custom color is saved until a new one is selected.

The default icon is Folder.

The default color is neutral gold.

---

## 12. Display modes

Provide three modes.

### Tile

- Large icons.
- The name is under the icon.
- Adaptive grid.
- Default mode.

### Compact

- Small icons.
- The name is to the right of the icon.
- Increased number of cards on the screen.

### List

- Icon.
- Title.
- Path to the folder.
- One card per line.

The selected mode is saved between application launches.

---

## 13. Global hotkeys

Default combination:

Ctrl + Alt + Space.

The combination must work globally through the system's hotkey registration mechanism.

Clicking again hides the window.

Provide for changing the global combination in the settings.

If there is a conflict with another program, show a message and suggest choosing a different combination.

Do not permanently disable the previous working combination until the new one is successfully registered.

### Local hotkeys

| Combination | Action |
|---|---|
| Esc | Close a menu, dialog, or hide a window |
| Enter | Open selected card |
| Arrows | Navigation between cards |
| Ctrl + N | Add folder |
| Ctrl + F | Focus on search field |
| Ctrl + 1–9 | Switch categories |
| Ctrl + , | Open settings |
| Tab | Switching interface elements |

Hotkeys should not interfere with text entry in forms.

---

## 14. System tray

The application must have its own icon in the Windows system tray.

One click on the icon shows or hides the main window.

Context menu:

- Open QuickSpace.
- Add a folder.
- Settings.
- Run with Windows.
- Exit.

Only the Exit command completely shuts down the application.

Provide protection against running multiple QuickSpace instances.

When you restart the application, activate an existing instance.

---

## 15. Window Behavior

QuickSpace must support:

- Hide after opening a folder.
- Hide when focus is lost.
- Hide by Esc.
- Hiding by pressing the global combination again.
- Restoration when called from the tray.
- Automatic focus on search.
- Clearing the search query when reopening.

When the system dialog for selecting a folder is open, editing a card, or changing settings, automatic hiding when focus is lost should be temporarily disabled.

Window position:

- Centered on the active monitor.
- At the top of the active monitor.
- Next to the mouse cursor.

The window should not extend beyond the available working area of ​​the screen.

---

## 16. Application settings

The settings are divided into several groups.

### General

- Runs with Windows.
- Run in stealth mode.
- Hide after opening a folder.
- Hide when focus is lost.
- Remember the last selected category.
- Confirm deletion of cards.

### Appearance

- Light theme.
- Dark theme.
- System theme.
- Card display mode.
- Window width.
- Maximum window height.
- Window position.
- Window background opacity.

The opacity setting should not impair the readability of the text. If system window transparency is not available, use an opaque background without error.

### Hotkeys

- Changing the global combination.
- Restoring the standard combination.
- Help on local combinations.

### Data

- Export configuration.
- Import configuration.
- Open the settings storage folder.
- Reset application settings.

### About the program

- Application name.
- Current version.
- Brief description.

Do not add fictitious author information, license, or links to a non-existent site.

---

## 17. Favorites

Provide the ability to mark a card as a favorite.

For favorite cards, use a separate system tab “Favorites”. By default, the tab is hidden. In the “Data” settings section, you can enable it by checking the “Show Favorites tab” checkbox. When you hide the tab, the card marks are saved.

The card continues to belong to its main category.

Adding to favorites does not create a duplicate card.

---

## 18. Recent folders

Provide a separate “Recent” system tab. When you first launch, history recording is turned off and the tab is hidden. The “Save opening history” checkbox enables recording of the history and display of the tab regardless of “Favorites”.

Show recent folders opened via QuickSpace.

The maximum quantity is 10.

Sorting - from the most recently opened to the oldest.

Do not track user activity in Windows Explorer or other programs.

Provide for disabling history and clearing it.

---

## 19. Checking folder availability

The application must support:

- Local disks.
- External drives.
- USB drives.
- Network folders.
- UNC paths.
- Folders with spaces and Cyrillic in the name.

If the folder is not available:

- The card is not deleted.
- The card is displayed with an unavailable indicator.
- When you try to open it, a message is displayed.
- The user can change the path.

Accessibility checks should not block the interface.

Do not continuously scan the file system.

Check paths asynchronously when necessary, limiting concurrency of checks.

An unavailable network resource should not cause the launcher to freeze.

---

## 20. Data storage

All data is stored locally in JSON format.

Use the system application data directory obtained through the Tauri Path API.

Do not store user settings in the program installation directory.

Suggested structure:

```text
QuickSpace/
├── config.json
└── config.backup.json
```

The config.json file contains:

- Data schema version.
- Application settings.
- Categories.
- Folder cards.
- Order of elements.
- Favorites.
- History of use.

### Example JSON structure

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

For cards without a category, use categoryId with the value null.

System categories are not stored like regular user categories.

The history of recent folders is generated based on lastOpenedAt.

The data given is an example of the structure, and not the contents of the configuration when first launched.

### Requirements for saving

- Automatic saving after changes.
- Atomic or equivalent secure file writing.
- Protection against simultaneous recording.
- A backup copy of the last correct configuration.
- Validation of data upon loading.
- Restoring from a backup if the main file is damaged.
- Support for future data schema migrations.

Do not overwrite damaged user data without creating a backup copy.

---

## 21. Import and export

The user can export the configuration to a JSON file through the system save dialog.

Import is carried out through the system file selection dialog.

Before import:

1. Check file format.
2. Check the schema version.
3. Check the correctness of the structure.
4. Create a backup copy of the current configuration.
5. Request confirmation of data replacement.

If the import fails, the current configuration should remain unchanged.

Merging multiple configurations is not required in version 1.0.

---

In Settings → Data, select “Clear collection…” and confirm. QuickSpace saves a full JSON export in the `exports` subfolder of the settings folder before removing cards and categories. If the export fails, the collection stays intact. Use “Import JSON…” to restore the saved file.

## 22. Interface design

Visual style:

- Modern minimalism.
- Fluent Design Elements.
- Visual ease of Spotlight.
- Neat typography.
- Simple visual hierarchy.
- Lack of decorative elements without functional purpose.

### Basic Requirements

- Element fillets: 8–12 px.
- Main window rounding: about 16 px.
- Unified indentation system.
- Soft shadows.
- Neutral color palette.
- Clearly indicate when the pointer hovers over a control.
- Visible focus states.
- Smooth animations lasting 100–180 ms.
- Support for system settings for reducing animations.

### Font

Use system stack:

```css
font-family: "Segoe UI Variable", "Segoe UI", sans-serif;
```

### Color themes

Light:

- Background: #F7F8FA.
- Cards: #FFFFFF.
- Main text: #202124.
- Secondary text: #6B7280.
- Borders: #E5E7EB.
- Accent: #6366F1.

Dark:

- Background: #18181B.
- Cards: #242428.
- Main text: #F4F4F5.
- Secondary text: #A1A1AA.
- Borders: #34343A.
- Accent: #818CF8.

Add all primary colors, sizes and paddings to CSS Custom Properties.

Do not use images and emojis instead of system interface icons.

---

## 23. Project architecture

Divide the application into independent logical modules.

Frontend is responsible for:

- Interface display.
- Forms.
- Search.
- Filtration.
- Navigation.
- Context menus.
- Interface state management.

Backend is responsible for:

- Working with the file system.
- Opening folders.
- Checking the paths.
- Read and write configuration.
- Data validation.
- Global hotkeys.
- System tray.
- Autostart.
- Window management.

The backend is the source of the trusted saved state.

Do not create several independent mechanisms for storing the same data.

### Proposed project structure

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

The structure is recommended. It may be adjusted if there is a technical justification.

Do not create empty modules that are not used.

---

## 24. Backend API

Provide a limited set of typed Tauri Commands.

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

Command names may be adjusted during development.

All commands must return a predictable result or a structured error.

Validate input data on the Rust side.

Don't trust data just because it comes from the local frontend.

---

## 25. Security

QuickSpace should not:

- Delete real folders.
- Rename real folders.
- Move files.
- Change the contents of user files.
- Send user data to the Internet.
- Collect telemetry.
- Execute arbitrary operating system commands.
- Request administrator rights unnecessarily.

Open folders through a secure system API or a suitable limited Tauri mechanism.

Do not form shell commands by concatenating user input.

Don't use eval.

Don't insert custom names and paths into HTML without safe handling.

For Tauri Capabilities, use the minimum required permissions.

Configure Content Security Policy.

Do not load remote web pages into the main application window.

---

## 26. Performance

The application must remain responsive when there are several hundred cards.

Target indicators:

- Appearance of an already running launcher: up to 200 ms.
- Search response: up to 50 ms with 500 cards.
- No constant background load on the processor.
- No blocking file system operations in the UI.
- No noticeable delays when switching categories.
- Minimum RAM consumption taking into account WebView2.

The metrics are optimization targets, not guaranteed values.

Actual indicators should be measured at the testing stage.

---

## 27. Error handling

Provide for handling the following situations:

- The folder does not exist.
- The disk is disconnected.
- The network resource is unavailable.
- No access rights.
- Failed to open File Explorer.
- Failed to save configuration.
- The JSON file is corrupted.
- Incorrect import.
- Global hotkey conflict.
- Failed to enable autorun.
- Application initialization error.

For non-critical errors, use small notifications inside the interface.

For critical errors, use clear dialog messages.

Don't show unhandled exceptions or technical traces to the user instead of a clear message.

---

## 28. First launch

When first launched, display an empty interface.

Main message:

"Your favorite folders are always at hand."

Additional text:

"Add the first folder to quickly access it."

Button:

"Add folder".

Also show a tooltip with a global hotkey.

Suggest to enable autorun along with Windows.

Do not enable autorun without the user's consent.

Do not create demo paths to non-existent folders.

---

## 29. Assembly and distribution

Prepare:

- Development mode.
- Production assembly.
- Installer for Windows x64.
- Application icon.
- System tray icon.
- Installation instructions.
- Self-assembly instructions.

Use standard Tauri assembly capabilities.

The preferred installer format is NSIS EXE.

Consider the presence of Microsoft Edge WebView2 Runtime.

The application after installation should work without Node.js, Rust and development environment.

Does not require an internet connection for normal use.

Don't add automatic updates in the first version.

Do not treat the application as signed by a digital certificate if there is no actual signature.

---

## 30. Testing

Check the following scenarios:

- First launch.
- Relaunch the application.
- Creating a card.
- Editing a card.
- Removing a card.
- Creating and deleting a category.
- Drag and drop cards.
- Drag a folder from Explorer.
- Search by name and path.
- Opening a local folder.
- Opening a folder with Cyrillic on the way.
- Opening a folder with spaces in the path.
- Working with an external drive.
- Working with an inaccessible network folder.
- Global hotkey operation.
- Hotkey conflict.
- System tray operation.
- Autostart.
- Hide a window when focus is lost.
- Operation of the system folder selection dialog.
- Saving settings after restart.
- Switch between appearance themes.
- Import and export.
- Restoring a damaged configuration.
- Work on multiple monitors.
- Windows scaling 100%, 125%, 150% and 200%.
- Working with 500 cards.
- Installing and uninstalling an application.

Add automatic tests for data models, validation, migrations, configuration saving and basic card operations.

System scenarios that require real Windows should be checked separately.

---

## Shortcuts to programs and sites in version 1.1

The Add Shortcut form accepts the full path to the local EXE or an HTTP/HTTPS address. The “Select EXE...” button opens a system dialog. When you click on a saved card, QuickSpace launches the EXE with no arguments or passes the address to the default browser. Selecting a file, saving, checking availability, and importing do not by themselves trigger the target. Shortcuts support editing, categories, search, favorites, and history just like folders.

The `kind` field in the `folders` element accepts `folder`, `program`, or `website`. The absence of a field indicates a folder of the previous format. For a website, field `path` stores the full address along with parameters and a fragment.

## 31. Limitations of version 1.0

Do not implement in the first version:

- Cloud synchronization.
- User registration.
- Launch arbitrary programs.
- Opening sites.
- Opening individual files.
- Workspaces from multiple resources.
- Nested categories.
- A complete file manager.
- Integration into the Explorer context menu.
- Search the entire file system.
- Plugins.
- Automatic update.
- Telemetry.
- Artificial intelligence.

The architecture should allow these features to be added later without completely reworking the application.

---

## 32. Development stages

### Stage 1. Initialization

- Create the Tauri 2 project.
- Set up Vite and Vanilla JavaScript.
- Prepare the project structure.
- Set up the build.
- Check application launch.

### Stage 2. System integration

- Create a pop-up window.
- Implement a system tray.
- Register a global hotkey.
- Implement showing and hiding the window.
- Implement opening folders.
- Add protection against multiple instances.

### Stage 3. Data model

- Create Rust models.
- Implement JSON storage.
- Add validation.
- Implement backup.
- Prepare a migration mechanism.

### Stage 4. Main interface

- Top panel.
- Search.
- Categories.
- Grid of cards.
- Empty states.
- Notifications.

### Stage 5. Card management

- Addition.
- Editing.
- Delete.
- Context menu.
- Select icons and colors.
- Drag and drop.

### Stage 6. Additional features

- Favorites.
- Recent.
- Display modes.
- Checking folder availability.
- Keyboard navigation.

### Stage 7. Settings

- Interface themes.
- Autostart.
- Window behavior.
- Hotkeys.
- Import and export.

### Stage 8. Completion

- Testing.
- Bug fixes.
- Optimization.
- Documentation.
- Building the installer.

Each stage should end in a working state of the project.

---

## 33. Readiness criteria

QuickSpace 1.0 is considered ready if:

- The application is installed on Windows 11.
- The application runs without a development environment.
- The launcher is called by the global hotkey.
- The system tray works correctly.
- Cards are created, edited and deleted.
- Categories work correctly.
- Folders open in standard Explorer.
- Search works without noticeable delays.
- Settings are saved between runs.
- Autorun works after it is turned on by the user.
- Import and export work correctly.
- Inaccessible folders do not cause hangs.
- The application works without the Internet.
- The user's actual files and folders are not changed.
- There are no known critical errors.
- Documentation and installer prepared.

---

## 34. Codex Instructions

You are an experienced desktop application developer specializing in Tauri 2, Rust, JavaScript and Windows.

It is necessary to develop the QuickSpace application in accordance with this technical specification.

Before implementation:

1. Study the terms of reference in full.
2. Check the existing project content.
3. Check installed tools and dependencies.
4. Identify possible technical limitations.
5. Prepare a coherent implementation plan.
6. Record architectural decisions in documentation.

During development:

- Stick to the principles of KISS, DRY and YAGNI.
- Use a simple modular architecture.
- Don't complicate your code unnecessarily.
- Do not add functionality that is not in the technical specifications.
- Use clear names for variables and functions.
- Share the responsibility of modules.
- Check dependency compatibility.
- Use the official Tauri 2 documentation.
- Don't use outdated Tauri 1 APIs.
- Do not replace working functionality with stubs.
- Don't hide build and testing errors.
- Don't change existing user files unless necessary.
- Do not carry out destructive commands.
- After each stage, run available checks.
- Update documentation as development progresses.

Create the following documents:

- [README.md](../docs/readme/README.en.md) - description, installation, launch and assembly.
- [CHANGELOG.md](CHANGELOG.en.md) — history of changes.
- [docs/SPEC.md](../docs/translations/SPEC.en.md)—technical specification.
- [docs/ARCHITECTURE.md](../docs/translations/ARCHITECTURE.en.md)—application architecture.
- [docs/ROADMAP.md](../docs/translations/ROADMAP.en.md) — development stages.
- [docs/TESTING.md](../docs/translations/TESTING.en.md) — test scenarios and results.
- [AGENTS.md](AGENTS.en.md) — permanent instructions for coding agents.

If the requirement cannot be implemented by the chosen means, describe the reason and offer an alternative. Do not change essential requirements without approval.

Don't claim tests or builds were successful if they weren't actually executed.

Start by analyzing the terms of reference and preparing a plan. Then proceed to the implementation of the first stage.
