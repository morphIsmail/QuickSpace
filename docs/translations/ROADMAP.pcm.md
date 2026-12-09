# Stages of development

[English](ROADMAP.en.md) · [普通话](ROADMAP.cmn.md) · [हिन्दी](ROADMAP.hi.md) · [Español](ROADMAP.es.md) · [العربية الفصحى](ROADMAP.ar.md) · [Français](ROADMAP.fr.md) · [বাংলা](ROADMAP.bn.md) · [Português](ROADMAP.pt.md) · [Bahasa Indonesia](ROADMAP.id.md) · [اردو](ROADMAP.ur.md) · [Русский](ROADMAP.ru.md) · [Deutsch](ROADMAP.de.md) · [日本語](ROADMAP.ja.md) · [Naijá](ROADMAP.pcm.md) · [مصرى](ROADMAP.arz.md)

[QuickSpace README](../readme/README.pcm.md)

Di order follow §32 of [project specification](SPEC.pcm.md). Before moving to next stage, get working build and record check results for [test log](TESTING.pcm.md).

| Stage | Tasks | How to know say stage don finish |
|---|---|---|
| 1. Set up di project | Check Windows and tools, document architecture, build basic Tauri 2 window with Vite, bundle local assets and set up dev/release. | Install dependencies from lock files. Vite build assets, Tauri open dev window, and release EXE show Russian page for WebView2 after Vite stop. |
| 2. System integration | Frameless popup above windows, outside taskbar. Tray, global Ctrl+Alt+Space, close to tray, activate existing instance and open folder for Explorer. | Tray click and repeat shortcut toggle window. Another launch activate one process, and “Exit” end am. Choosing existing folder open Explorer. Error leave window visible. Size and position fit active monitor work area. |
| 3. Data model | Rust models, typed commands, UUIDs, validation, schema versions and migrations, Tauri data folder, serialised changes, safe JSON replacement and backup. | Automated tests cover empty config, validation, migration, writes, concurrent changes and recovery. Keep damaged file. Protect unknown future schema against writes. Data survive restart. |
| 4. Main interface | Top bar, search with clear button, tabs, category management and ordering, grid, bottom bar, empty states and notices. Connect actions as their commands become ready. | No examples for first launch. Create or edit categories. Delete category to unlink im cards. Search across tabs by name, path or category with Cyrillic, Latin, case and spaces. Clear search to restore tab. Focus visible and lists scroll. |
| 5. Manage cards | System folder picker, manual path, external Tauri drop, forms with preview, Lucide icons and colour samples, edit, delete shortcut, menu and SortableJS ordering. | All three add methods work. Duplicate or temporarily unreachable paths need confirmation. One click open folder. Dragging save order without accidental open. Search turn sorting off. Tests cover CRUD. Deleting shortcut keep real folder. |
| 6. Extra features | Favourites, recent items, history off/clear, three card views, asynchronous path checks, local shortcuts and keyboard navigation. | Favourite cards keep main category. Show last 10 successful opens at most. Restore view. Mark unreachable removable drives and UNC while UI stay responsive. Keys for §13 respect form context. |
| 7. Settings | Groups in §16, themes, window size, position, opacity, consent for startup, change shortcut, JSON import/export, reset and about. Finish tray and first-start actions. | Settings work after restart. Enable automatic startup with consent and test Windows sign-in. Shortcut clash keep old combination. Window stay visible during system dialogs and edits. Failed or cancelled import keep data. Export then import reproduce config. |
| 8. Finish di release | Run §30 matrix, fix errors, measure §26, document installation and build, tray icon, NSIS for Windows x64 and distribution check. | Test installer, running without dev tools and uninstall for Windows 11. Test offline use, multiple monitors and 100–200% DPI. Record actual display and search times for 500 cards. Meet §33 and fix known critical errors. |

## Status

Stage 1 finish on 6 December 2026, stages 2–7 on 7 December. For stage 8 dem build NSIS x64 installer and test offline install/uninstall on Windows 11, sign-in with automatic startup on, volume connect/disconnect, three monitors and 500 cards. Di test meet window display and search time targets.

Stage 8 finish on 8 December 2026. Physical monitor confirm native 96, 120, 144 and 192 DPI. For each scale di window open for centre of work area, search and settings buttons work. All eight stages for v1.0 don finish. [test log](TESTING.pcm.md).

## 1.2.0 · 2026-12-09

Pick one out of 15 languages for di first installer screen. English na di default. You fit change di language later for Settings.
