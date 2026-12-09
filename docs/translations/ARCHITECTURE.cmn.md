# QuickSpace架构

[English](ARCHITECTURE.en.md) · [普通话](ARCHITECTURE.cmn.md) · [हिन्दी](ARCHITECTURE.hi.md) · [Español](ARCHITECTURE.es.md) · [العربية الفصحى](ARCHITECTURE.ar.md) · [Français](ARCHITECTURE.fr.md) · [বাংলা](ARCHITECTURE.bn.md) · [Português](ARCHITECTURE.pt.md) · [Bahasa Indonesia](ARCHITECTURE.id.md) · [اردو](ARCHITECTURE.ur.md) · [Русский](ARCHITECTURE.ru.md) · [Deutsch](ARCHITECTURE.de.md) · [日本語](ARCHITECTURE.ja.md) · [Naijá](ARCHITECTURE.pcm.md) · [مصرى](ARCHITECTURE.arz.md)

[QuickSpace README](../readme/README.cmn.md)

Target v1.0 是 Windows 11 x64 的本地目录启动器。产品限制和数据格式在[项目规格说明](SPEC.cmn.md)中指定。实现的部分列于[路线图](ROADMAP.cmn.md)。

## 应用范围

| 图层 | 责任与界限 |
|---|---|
| WebView2和Vite | Vite从`src/`到`dist/`收集HTML、CSS、JS和本地资源。 WebView2 显示嵌入的程序集。仅在开发模式下，窗口才能在环回上访问 Vite。 |
| Vanilla JS 中的接口 | 布局、对话框、过滤器、选定的选项卡、焦点、可见卡。搜索基于已加载的数据进行。 JS 通过官方 Tauri API 获取版本。 |
| Rust 和 Tauri 2 | 一个进程拥有配置、本机窗口、托盘和 Windows 集成。启动代码位于`src-tauri/src/main.rs`。小模块在实现时进行分配。 |
| IPC边界 | 对于每个操作，都有明确类型的参数和结果。 Rust 检查值、关系和有效路径。该错误包含稳定的代码和清晰的俄语消息。第一步，窗口`main`只需要读取版本的权限。 |

## 数据流

启动时，窗口会收到 `{config, restored}` 到 `get_config` 的快照。恢复标志允许您通知用户。模块`src/js/library.js`显示选项卡并过滤内存中的此快照。 `src/js/categories.js` 调用 `create_category` 和 `edit_category`，然后请求当前快照。 SortableJS 向 Rust 传递 UUID 的有序列表。商店在同一笔交易中检查其完整性，从而保留订单。删除类别和删除其链接也在一次事务中执行。

## 架构存储库 v1

系统选项卡的内容是根据`favorite`和`lastOpenedAt`计算的。显示“收藏夹”设置为`settings.showFavorites`，显示“最近”和录制历史设置为`settings.showRecent`。在新的配置文件中，两个值都是`false`。当读取之前的 schema v1 时，缺失的字段 `showFavorites` 被赋予值 `false`。在资源管理器中成功打开后，`library.rs`会重新检查路径是否与快捷方式匹配，并在启用历史记录的情况下记录时间。

`availability.js`到`IntersectionObserver`对落入滚动区域的卡片进行排队。 `check_saved_folder` 命令采用 UUID 并返回经过验证的路径以及结果。存储锁释放后进行元数据验证。最多同时运行三项检查。结果会重复使用 30 秒，并在下次显示卡片时更新。没有磁盘轮询计时器。

`cards.rs` 通过`save_card` 接受可编辑的快捷方式字段。在获取存储锁之前，在工作线程上执行目录检查。路径比较和写入发生在一个事务中。前端显示警告并针对重复路径和无法访问的路径发送单独的确认。编辑时会保留现有卡片的 ID、顺序和创建时间。

`change_cards` 接受删除、类别更改和 UUID 交换。在类别内排序时，Rust 仅重新排列它在整体顺序中占据的位置。外部目录传输到 WebView 将打开与手动输入和系统选择相同的表单。网格内的排序由 SortableJS 以模式 `forceFallback` 控制。 [拖动事件Tauri](https://v2.tauri.app/reference/javascript/api/namespacewebview/#ondragdropevent)。

`models.rs` 在解析字段之前读取标头 `schemaVersion`，然后检查类型、值和引用。版本 1 是第一个发布的数据模式。当下一个版本可用时，v1 的转换将添加到 `decode` 管理器中并进行测试，以确保保留上一个版本的数据。目前，未知的数字版本停止在此文件之上加载和恢复。

`config.rs` 从 Tauri Path API 获取目录。每个请求都会读取工作线程中的数据。单个应用程序实例的互斥体涵盖读、修改、检查和写周期。验证后，Rust 将之前的配置写入备份，然后替换主文件。对于每次替换，都会在同一目录中创建一个临时文件，调用`sync_all`，然后调用`persist`。在提交操作之前，错误将返回到调用代码。如果两个文件都损坏，则会保存它们以供手动恢复。

## 第二阶段系统集成

`main.rs` 首先连接单实例。重新运行，`tray.rs`中的菜单项和`shortcuts.rs`中的按键处理程序访问`window.rs`中的相同控制器。它考虑了工作空间、DPI 和保存的放置方法。对于近光标模式，显示器由指针确定。保存的组合是从配置中读取的，其在 Windows 中的注册结果可通过 `current_shortcut` 获得。

在`folders.rs`中，`pick_card_path`命令将系统对话框中选择的目录或EXE路径以卡片形式返回。当打开保存的卡片时，`open_saved_folder`通过UUID从存储中获取其路径。模块`targets.rs`检查工作线程中的目标类型。使用 Windows 操作 `explore` 打开该目录，使用操作 `open` 打开 HTTP/HTTPS 链接，使用 `Command::new` 打开本地程序，其中包含 EXE 的完整路径且不带任何参数。站点可用性不通过网络请求进行检查。当焦点丢失时，系统对话框和类别编辑器会暂停隐藏窗口。显示窗口时，`launcher-shown` 事件将焦点返回到搜索。内容高度变化从 `ResizeObserver` 到 `window.rs`，其中大小仅限于显示器的活动区域。

## 后续步骤的解决方案

- **设置和系统更改。**`settings.rs`序列化设置更改以及组合注册和自动运行切换。如果保存失败，它会恢复以前的系统值。 `autostart.rs` 将`auto-launch` 设置为`CurrentUser` 模式。即使在提升的进程中，运行条目也归当前用户所有。读取时，会考虑通过任务管理器关闭。 NSIS 卸载程序从同一 HKCU 分区中删除该条目。
- **配置交换。**`data.rs`接受操作并在系统对话框中选择路径。在确认导入之前，Rust 会验证文件并将当前状态保存到备份副本。更换前，需重新检查锁下的状况。最后一个选项卡参数接受用户类别 UUID、计算的选项卡键或 `null`。
- **Window.** 常驻进程分离显示、隐藏和显式退出。该位置是在活动显示器的工作区域中计算的，并考虑了 DPI。显示后，焦点将返回到搜索。当对话框或编辑打开时，由于失去焦点而导致的隐藏被阻止。我们看到第一次启动时，根据设置应用了隐藏的自动运行。
- **Storage。** Rust 通过 Tauri Path API 获取数据目录。 `config.json`包含`schemaVersion`，设置，类别和卡片，具有稳定的UUID和顺序。没有类别的卡片有 `categoryId: null`。 “全部”、“收藏夹”和“最近”是计算的视图。开仓历史源自开仓成功后的`lastOpenedAt`。
- **完整性。** 更改通过一位记录所有者。已验证的状态将保存到主文件旁边的临时文件中，然后替换目标文件，同时考虑到 Windows 上替换的语义。存储最后一个有效的`config.backup.json`。损坏的字节在恢复之前单独存储。未来的模式版本必须显式阻止写入。在确认更换之前，会验证进口并准备一份副本。
- **速度。** 根据请求检查可用性，限制同时检查的数量，丢弃过时的结果。通过 SortableJS 拖放元素使用卡片的内部顺序。外部文件夹来自 Tauri 事件。在 Windows 上，两个输入路径都会一起检查。
- **资源和分发。** Lucide 包含在本地版本中，并带有单独的图标。系统字体是Segoe UI。目标包是NSIS EXE x64，最终用户需要WebView2。 v1.0 缺少服务器部分、外部页面、遥测和自动更新。

搜索使用准备好的标题、路径和类别字符串。该卡在请求之间保留其 DOM 节点。当配置更改时，接口会更新索引并重置节点缓存。

当前用户的 NSIS 安装程序包含独立的 WebView2 包。启动时，`runtime.rs`首先检查WebView2的默认检测。如果引导加载程序未找到已安装的环境并且未明确指定路径，QuickSpace 会检查 Program Files (x86) 中的 Microsoft EdgeWebView 系统目录，并指定为其进程找到的最新版本。 [WebView2 加载器选项](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/webview2-idl)。

开发参考资料。 [设置Vite](https://v2.tauri.app/start/frontend/vite/)·[Capabilities](https://v2.tauri.app/security/capabilities/)·[Windows 要求](https://v2.tauri.app/start/prerequisites/)。

## 1.2.0 · 2026-12-09

Rust 和前端共用本地翻译文件。所选语言保存在 `settings.language`.
