# QuickSpace的开发

[English](AGENTS.en.md) · [普通话](AGENTS.cmn.md) · [हिन्दी](AGENTS.hi.md) · [Español](AGENTS.es.md) · [العربية الفصحى](AGENTS.ar.md) · [Français](AGENTS.fr.md) · [বাংলা](AGENTS.bn.md) · [Português](AGENTS.pt.md) · [Bahasa Indonesia](AGENTS.id.md) · [اردو](AGENTS.ur.md) · [Русский](AGENTS.ru.md) · [Deutsch](AGENTS.de.md) · [日本語](AGENTS.ja.md) · [Naijá](AGENTS.pcm.md) · [مصرى](AGENTS.arz.md)

[QuickSpace README](../docs/readme/README.cmn.md)

1. 从根[`SPEC.md`](SPEC.cmn.md)开始，当前阶段在[`docs/ROADMAP.md`](../docs/translations/ROADMAP.cmn.md)，最新结果在[`docs/TESTING.md`](../docs/translations/TESTING.cmn.md)。从 §32 开始，一次开发一个阶段。对要求的重大变更必须征得用户的同意。当您更改 TK 时，请在 [`docs/SPEC.md`](../docs/translations/SPEC.cmn.md) 中同步其精确副本。
2. 目标平台是带有 WebView2 的 Windows 11 x64。使用 Tauri 2、稳定的 Rust MSVC、Vite、HTML、CSS 和 Vanilla JavaScript。为安装程序、界面和用户消息维护全部 15 种语言的翻译，默认使用英语。本地提供资源。对于集成，请首先查看 Tauri 2 官方文档。
3. Rust 拥有存储的状态、路径和系统操作。在前端，保留演示状态。通过键入命令执行操作，并在 Rust 端进行验证。仅添加针对特定窗口和操作的功能。保持 CSP 和本地内容加载。
4. 仅使用快捷方式工作。真正的目录及其内容属于用户。使用系统 API 打开经过验证的目录。对于版本 1.1 快捷方式，仅在打开卡时运行选定的本地 EXE（不带参数）或将经过验证的 HTTP/HTTPS 链接传递到默认浏览器。通过安全 DOM API 输出自定义文本。不要根据用户输入执行 shell 命令。
5. 当工作功能可用时创建模块。避免演示数据、占位符按钮和重复存储。在接口线程之外执行磁盘和网络操作。自动运行需要用户同意。
6. 在`package-lock.json`和`src-tauri/Cargo.lock`中记录应用程序依赖关系。使用其注册表和实际构建检查 CLI、板条箱、JS API 和插件的兼容性。将开发工具与已安装应用程序的要求分开。
7. 在完成步骤之前，请完成其标准并从[`docs/TESTING.md`](../docs/translations/TESTING.cmn.md)开始进行适当的检查。在 Windows 检查系统行为。请注意已完成的检查、错误、更正和剩余限制。根据适当的行为变化更新 README、CHANGELOG、ROADMAP 和架构。阻塞时，保存可重复的步骤并保持舞台打开。
