# How to develop QuickSpace

[English](AGENTS.en.md) · [普通话](AGENTS.cmn.md) · [हिन्दी](AGENTS.hi.md) · [Español](AGENTS.es.md) · [العربية الفصحى](AGENTS.ar.md) · [Français](AGENTS.fr.md) · [বাংলা](AGENTS.bn.md) · [Português](AGENTS.pt.md) · [Bahasa Indonesia](AGENTS.id.md) · [اردو](AGENTS.ur.md) · [Русский](AGENTS.ru.md) · [Deutsch](AGENTS.de.md) · [日本語](AGENTS.ja.md) · [Naijá](AGENTS.pcm.md) · [مصرى](AGENTS.arz.md)

[QuickSpace README](../docs/readme/README.pcm.md)

1. Start from [`SPEC.md`](SPEC.pcm.md) for di project root, di current stage for [`docs/ROADMAP.md`](../docs/translations/ROADMAP.pcm.md) and di latest results for [`docs/TESTING.md`](../docs/translations/TESTING.pcm.md). Work on one stage from §32 at a time. Agree major requirement changes with di user. Wen di specification change, keep di exact copy for [`docs/SPEC.md`](../docs/translations/SPEC.pcm.md) in sync.
2. Target Windows 11 x64 with WebView2. Use Tauri 2, stable Rust MSVC, Vite, HTML, CSS and Vanilla JavaScript. Keep di installer, interface and user messages up to date for all 15 languages. Use English as di default. Ship assets locally. Check official Tauri 2 docs before integrations.
3. Rust handle saved state, paths and system operations. Keep display state for frontend. Use typed commands and validate dem for Rust. Grant capability only for di specific window and operation wey need am. Keep CSP and load content locally.
4. Work on shortcuts only. Di real folders and their contents belong to di user. Open verified folders through di system API. For v1.1, only wen person open card, run di chosen local EXE without arguments or send di verified HTTP/HTTPS link to di default browser. Show user text with safe DOM APIs. No run shell commands from user input.
5. Create modules wen their features dey ready to work. Avoid demo data, dummy buttons and duplicate stores. Run disk and network work outside di UI thread. Ask for user consent before automatic startup.
6. Lock app dependencies for `package-lock.json` and `src-tauri/Cargo.lock`. Check CLI, crates, JS API and plugin compatibility against their registries and an actual build. Separate dev tools from wetin di installed app need.
7. Before you close one stage, meet im criteria and run di relevant checks for [`docs/TESTING.md`](../docs/translations/TESTING.pcm.md). Test system behaviour for Windows. Record wetin you test, failures, fixes and limits wey remain. Update README, CHANGELOG, ROADMAP and architecture wen di related behaviour change. If something block you, record steps to reproduce am and leave di stage open.
