# QuickSpace

[English](README.en.md) · [普通话](README.cmn.md) · [हिन्दी](README.hi.md) · [Español](README.es.md) · [العربية الفصحى](README.ar.md) · [Français](README.fr.md) · [বাংলা](README.bn.md) · [Português](README.pt.md) · [Bahasa Indonesia](README.id.md) · [اردو](README.ur.md) · [Русский](README.ru.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [Naijá](README.pcm.md) · [مصرى](README.arz.md)

QuickSpace 将常用的文件夹、应用和网站集中在一个窗口中，方便你在 Windows 11 x64 上随时打开。

- 按 `Ctrl+Alt+Space` 调出启动器，然后按名称、路径或类别搜索快捷方式。
- 按任务整理快捷方式，为卡片设置不同的颜色和图标，一眼就能找到需要的那张。

![QuickSpace 空窗口，中央是添加第一个文件夹的按钮](../screenshots/demo-1.jpg)

![QuickSpace 中的分类标签和四张快捷方式卡片](../screenshots/demo-2.jpg)

README 最后更新于 2026 年 12 月 9 日。

## 在 Windows 11 x64 上安装

1. 运行 [QuickSpace_1.2.0_x64-setup.exe](../../src-tauri/target/release/bundle/nsis/QuickSpace_1.2.0_x64-setup.exe)。安装向导会为当前用户安装程序。安装包内含 Microsoft Edge WebView2 Runtime 离线安装程序。QuickSpace 没有数字签名。在安装程序的首屏可选择 15 种语言之一，默认为英语。安装后可在设置中更改语言。
2. 从“开始”菜单打开 QuickSpace，首次启动时选择是否随 Windows 启动。点击“添加文件夹”，选择目录并保存卡片。下次按 `Ctrl+Alt+Space` 即可调出窗口。
3. 卸载前请在系统托盘中选择“退出”，然后打开“设置 → 应用 → 已安装的应用 → QuickSpace → 卸载”。可单独选择是否删除用户数据。如需迁移收藏，请先导出 JSON。

## 本地数据

首次启动时，QuickSpace 会在 `%LOCALAPPDATA%\app.quickspace.launcher\config.json` 创建空配置。旁边的 `config.backup.json` 保存修改前最近一次有效的状态。如果主文件损坏，程序会将原始字节保存在 `config.corrupt-<UUID>.json` 中，然后恢复可用副本。没有可用备份或配置架构版本不受支持时，窗口会显示错误。

## 使用启动器

添加文件夹或快捷方式时，可从网格中选择图标，并从 24 个色块中选择颜色。类别编辑器使用同一组颜色。重命名时，如需保留原有的自定义颜色，请勿选择色块。

“添加文件夹”旁边的“添加快捷方式”支持程序路径和网址。点击“选择 EXE…”或输入以 `https://` 或 `http://` 开头的网址，填写名称后保存。点击卡片即可启动程序或在默认浏览器中打开网站。

- 首次启动时，“收藏”和“最近”标签页均隐藏。在“设置 → 数据”中启用“显示收藏标签页”，即可查看通过右键菜单标记的卡片。单独启用“记录打开历史”可显示“最近”标签页，其中包含最近打开的十个快捷方式。隐藏标签页会保留标记和历史记录。另有按钮可清空历史记录。
- 点击齿轮或按 `Ctrl+,` 可选择卡片视图。列表显示完整路径，紧凑视图在图标旁显示名称。重启后保留所选视图。无法访问的文件夹会标为“不可用”。
- `Ctrl+F` 将焦点移至搜索框，`Ctrl+N` 打开添加表单，`Ctrl+1` 至 `Ctrl+9` 从左到右切换标签页。在搜索框中按 ↓ 选中结果，使用方向键在卡片间移动，按 Enter 打开，按 Tab 移至下一个控件。
- 点击顶部的“管理类别”可设置或修改名称与颜色。拖动左侧手柄可调整顺序。删除类别后，其中的卡片仍在“全部”标签页中。
- 点击“添加文件夹”，粘贴路径、点击“选择文件夹…”或从文件资源管理器拖入目录。确认名称、类别、图标和颜色后点击“保存”。重复项或无法访问的路径需要再次确认。
- 点击卡片打开文件夹。右键菜单可复制路径、编辑卡片、更改类别或删除快捷方式。磁盘上的文件夹内容会保留。
- 拖动卡片即可保存新顺序。在类别标签页中只能调整该类别的卡片。搜索后请先清空查询再排序。
- 按 `Ctrl+Alt+Space` 或点击通知区域的 QuickSpace 图标可显示或隐藏窗口。Windows 可能会将图标放在隐藏图标菜单中。
- 如果 Windows 无法注册快捷键，请点击窗口底部的“更改快捷键”。在设置中可指定例如 `Ctrl+Alt+F8`，或恢复 `Ctrl+Alt+Space`。可用的组合会保留到下次启动。
- 点击箭头按钮、按 Esc 或使用系统关闭按钮均会隐藏窗口。再次运行 EXE 会显示已运行的实例。如需退出程序，右键点击托盘图标并选择“退出”。

## 设置与数据迁移

首次启动时可启用随 Windows 启动。之后可在“常规”或托盘菜单中更改。启用隐藏启动后，从第二次启动起只显示托盘图标。可通过快捷键、托盘图标或再次运行 EXE 调出窗口。

“外观”可设置主题、卡片视图、宽度、最大高度、位置和背景不透明度。“常规”还可设置隐藏窗口、恢复标签页及删除快捷方式前确认。

在“数据”中可导出 JSON、打开配置目录、导入文件或重置设置。在确认导入前，QuickSpace 会验证文件、创建备份，并显示类别数、快捷方式数和导入后的自启动状态。重置会恢复默认设置，同时保留收藏内容和历史记录。

在“设置 → 数据”中选择“清空集合…”并确认。QuickSpace 会先在设置目录的 `exports` 子目录保存完整的 JSON，再删除卡片和类别。导出失败时会保留集合。使用“导入 JSON…”即可恢复。

## 配置开发环境

1. 安装带 npm 的 Node.js 24 LTS，或使用满足 `package.json` 中 `engines.node` 要求的版本。在将用于构建的终端中运行 `node --version` 检查版本。
2. 安装 Microsoft C++ Build Tools，选择“使用 C++ 的桌面开发”、MSVC x64/x86 和 Windows SDK。确认已安装 Microsoft Edge WebView2 Runtime。
3. 通过 rustup 安装 Rust 1.94 或更高稳定版，选择 `stable-x86_64-pc-windows-msvc`。在 PowerShell 中应能运行 `rustc -Vv` 和 `cargo -V`。[Tauri 的 Windows 环境配置指南](https://v2.tauri.app/start/prerequisites/)。
4. 在项目根目录安装依赖并检查环境。

```powershell
npm.cmd ci
npm.cmd run tauri -- info
```

首次下载工具和软件包需要联网。界面和图标已内置于程序。

## 开发模式

```powershell
npm.cmd run tauri -- dev
```

Tauri 会在 `127.0.0.1:1420` 启动 Vite 并打开原生窗口。如端口已被占用，请先释放端口。仅修改 HTML 和 CSS 时，可运行 `npm.cmd run dev` 并打开终端输出的本地地址。在应用内可通过 IPC 读取版本号。

## 构建

```powershell
npm.cmd run build
npm.cmd run tauri -- build --no-bundle
```

第一条命令检查前端能否构建到 `dist/`。第二条命令嵌入资源，使用 x64 MSVC 生成 `src-tauri/target/release/quickspace.exe`。运行此 EXE 只需 Windows 11 x64 和 WebView2。

运行 `npm.cmd run tauri -- build --bundles nsis` 构建安装包。首次构建时 Tauri 会下载 NSIS 和 WebView2 离线安装包。生成的安装程序位于 `src-tauri/target/release/bundle/nsis/`。[Tauri 的 Windows 分发文档](https://v2.tauri.app/distribute/windows-installer/)。

<a id="support"></a>

## 支持作者

如果 QuickSpace 为您节省了时间，欢迎自愿捐助项目开发。感谢支持！

转账 USDT 时，请在钱包中选择与收款地址所在行相同的网络。

| 币种 | 网络 | 收款地址 |
|---|---|---|
| USDT | TON | `UQAPT3mmPg193faFVScymcMPNTx5CLhYv63y1b8TnhgLQe54` |
| USDT | Tron (TRC-20) | `TRTkLwjxXET66bApx7ncnsBqMDtgvsR3Eh` |
| USDT | Ethereum (ERC-20) | `0xbC3C33CeA120F0Cb181fB4700C88a79e8aAA8BD9` |
| USDT | Solana | `AnySNuzgcweAEnkvpZTwrbJVh1h1xArejkpPotefeS9F` |
| BTC | Bitcoin | `bc1qq4lfzz2ndj642l4q5rmcxx6cs6f8vkpfv3upcy` |

## 文档

QuickSpace 采用 MIT 许可证，允许使用、修改和分发程序，包括商业用途。分发副本或程序的重要部分时，请保留版权声明和许可证文本。第三方组件适用各自权利人的许可条款。[QuickSpace 许可证全文](../../LICENSE.txt)。

- [项目规格说明](../../translations/SPEC.cmn.md)及[文档目录中的副本](../translations/SPEC.cmn.md)。
- [架构与职责划分](../translations/ARCHITECTURE.cmn.md)。
- [开发阶段、任务与验收标准](../translations/ROADMAP.cmn.md)。
- [测试场景、环境与实际结果](../translations/TESTING.cmn.md)。
- [更新日志](../../translations/CHANGELOG.cmn.md)及[开发指南](../../translations/AGENTS.cmn.md)。
