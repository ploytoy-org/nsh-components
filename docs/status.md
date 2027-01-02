# 进度与验收

## 2027-01-02 v0.2.0 发布前组件能力沉淀与 Agent 文档整理

- 新增并完善多批跨平台组件，Gallery 目录由 65 项扩展至 74 项（24 项原生扩展与自定义组件 + 50 项 NSH 官方组件）：
  - **底栏与顶栏**：`TabBar` 在 iOS / iPadOS 26+ 始终常驻单一 `UITabBarController`（原生液态玻璃滚动收起、`UISearchTab`、`UITabAccessory` 底部附属条，并在 `rebuild` 时原地复用活跃 `UITab` 与占位控制器，避免打断二级页返回手势）；`NavHeader`（`NavPageExt::tint_header`、`header_auto_hide`、`floating_back_on_legacy` 与同步隐藏状态栏）；`SafeAreaEdges` 细粒度安全区控制。
  - **搜索与移动端操作**：`SearchBar` + `CollapsibleSearchScroll` 支持 4 种摆放（`Inline` / `HeaderCollapsible` / `FloatingTop` / `FloatingBottom`）、聚焦液态玻璃切换、真实高度无变形折叠、全 iOS 版本首帧顶部安全区缓存、`show_cancel_on_focus` 与 `dismiss_on_outside_tap`；新增 `FloatingActionButton`（iOS 26+ 默认透明 `Glass` 圆钮 + 可选 `.glass_prominent(true)`）、`SelectionToolbar`、`KeyboardAvoidingBar`。
  - **NativeList 与 NativeSheet**：`NativeList` 新增卡片网格（`ListCardLayout` / `ListCardHeight`，默认 `Uniform` 全部等高）、拖拽排序（iOS 原生 `UICellAccessoryReorder` + Drag/Drop 与 Basic 浮卡/边缘滚动/双指不中断拖拽）、行配色与输入对齐、`item_padding`、响应式 `collapsing_leading_title`（iOS 26+ 显式 `animated:YES` 过渡，iOS 18 固定 `leading` 无位移淡出）、`dismiss_keyboard_on_tap`、桌面端编辑模式已选行悬停保持选中底色与 Android 返回键退出编辑；`NativeSheet` 在 iOS 默认按系统版本提供关闭按钮并同步缩档底色，非 iOS 默认自动提供栈式滚动协调器使顶部抓手随滚动变色，并通过 `ui::sheet_header_bar` / `ui::follow_sheet_header` 让桌面端与 Web 标题栏在顶部透明时同步隐藏底边分隔线、滚动后随实体底色平滑显现。
  - **桌面与媒体布局**：新增 `DockArea`、`SplitView`、`MenuBar`、`Toolbar`、`Carousel`。
- 新增 [Agent 组件使用手册](agent-guide.md)，随库包 `include` 清单一同分发，便于业务项目按 Cargo 安装路径定位查阅；同步更新 README 与项目结构文档。
- 本轮验证：默认特性、`--features gallery`、`--features full` 与 `examples/gallery` 的格式、三端严格 Clippy（macOS / `aarch64-apple-ios-sim` / `aarch64-linux-android`）、全量单元测试与集成测试、`examples/check.py` 与 `tools/release.py --check` 全部通过；结合 Robin Notes 在 iOS 27.2 模拟器实测验证了 TabBar 开关重建返回手势、搜索页点击空白收起、大标题连续往返拖拽动画、透明玻璃 FAB 与横屏四页签安全区；iOS 18 / Android 真机与桌面端 `DockArea`/`SplitView`/`MenuBar` 待真机进一步复验。

## 2026-12-31 iOS 27.2 导航返回后的大标题同步

- iPhone 18 Pro Max 模拟器上，进入文件夹或笔记再返回后，导航栏实际高度在 106 与 54 pt 之间变化，但 `sizeThatFits` 一直给出 54 pt。列表现仅用该值初始化，在顶部静止时校准展开高度。使用同一份基准跨越导航返回和字号变化，保留原有事件与菜单动画。
- iOS 27.2 的 13 个检查点修复前有 4 个失败，修复后全部通过。另测两次新建、点按和侧滑返回、折叠时切换字号及菜单点击。大字号下 UIKit 有时会在返回后直接显示小标题，菜单跟随实际栏高，回顶后重新展开。iOS 26.4.1 和 18.1 模拟器点按返回后也可正常切换。未验证实体设备。
- 默认及 Gallery 测试合计 229 项通过，格式、示例配置、full、示例和严格 Clippy 通过。Gallery 的 lists 测试链接仍有 `__eh_frame` 大小警告。

## 2026-12-31 NSH 0.12 与响应式大标题菜单

- 库与 Gallery 同步 NSH 0.12.0，固定官方 nsh-ui 0.3.0 的 Git 提交 `6f92c7b`。升级移动端工程记录，沿用模板 3、协议 2。按 NSH 0.12 的键盘松开事件修正 Slider 结束值用例。
- 原生列表在页面出现及折叠状态改变时同步信号，跳过导航转场和重复值。页面可用相同 key 声明两种按钮。iOS 26 尝试对宿主已提交的新项执行布局动画，组件不替换响应式页面的按钮。保留静态菜单兼容接口。
- Robin Notes 在 iOS 26.4.1 模拟器复测新建返回、文件夹点按及侧滑返回、取消后再返回、选择与回顶。短名 126 → 36 → 126 pt，长名 171 → 36 → 171 pt。889 帧轻滑及快慢往返录屏有四次状态切换，观察到双向玻璃过渡，也有直接收起的情况。iOS 18.1 模拟器检查短列表回弹、全选和退出。未验收真机。
- 示例配置 2 项、默认与 Gallery 两次 Rust 测试合计 229 项通过。格式、full、示例包、全特性严格 Clippy、Gallery 的 NSH 构建、iOS 模拟器及 Android arm64 调试构建通过。Gallery 列表测试链接时提示 `__eh_frame` 超出紧凑展开表大小限制。

## 2026-12-31 iOS 大标题菜单的系统过渡与重新绑定

- iOS 26 及以上由 UIKit 在图文项和图标项之间执行双向玻璃过渡，保留其他左侧项。旧系统沿用按钮宽度和文字过渡。减弱动态效果开启时直接切换。
- 详情页返回、布局和滚动时核对当前导航项。仅在折叠状态变化时触发过渡和状态事件。独立模拟器用例在已折叠时重新绑定图文项，修复前文字残留，修复后 iOS 26.4.1 和 18.1 均能校准，并保留相邻项。
- iOS 26.4.1 模拟器最终录屏 879 帧，轻滑无误切换，慢速及快速往返各折叠、展开一次。另测快速折返、减弱动态效果、顶部和中段进出编辑、详情返回后首次折叠、回顶及切换菜单。iOS 18.1 模拟器复验短列表折叠回弹、三行连选和反向取消。未验收实体设备。
- 示例配置 2 项、默认 73 项、Gallery 156 项测试通过。格式、full、示例包和全特性严格 Clippy 通过。Gallery 测试链接时有一条 `__eh_frame` 大小警告。

## 2026-12-31 iOS 分组高度与大标题菜单

- 分组标题和尾注关闭重复安全区边距，避免快速滑动时分组高度变化引发后续行的位置动画。保留系统拖选和自适应行高。
- 新增 `NativeListOptions::collapsing_leading_title`。依据导航栏实际高度判断折叠与恢复，收起和展开使用不同阈值。原按钮保留菜单和主题色，收起时临时标签随按钮淡出，展开时恢复原生文字。
- iOS 26.4.1 模拟器上使用 34 项分组列表对比。修复前录屏中同组行间空隙最大约 91 pt，最终快速滚动录屏 604 帧未检出同类空隙。菜单录屏 804 帧，轻滑未误切换，慢速和快速往返共切换四次。另测大字号、跨屏选满 34 项及回顶等待。iOS 18.1 模拟器复验短列表折叠回弹、三行拖选与反向取消。未验收实体设备。
- 示例配置 2 项、默认 73 项、Gallery 156 项测试通过。格式、full、示例包和全特性严格 Clippy 通过。

## 2026-12-31 iOS NativeList 跨屏拖选与滚动

- 移除上一轮抬手补选的手势观察器。UIKit 负责选择、取消及边缘滚动，按稳定行 ID 合并回调，在 Rust 中批量更新。关闭单元格与内容视图重复的安全区边距，消除回滚时自适应行高不断增长导致的递归布局。
- 编辑时暂停大标题折叠反馈。列表内容替换并回到顶部时恢复大标题，iOS 26 自定义图文导航按钮同步主题色。
- 示例配置 2 项、默认 73 项、Gallery 156 项测试通过，格式、full、示例包及严格 Clippy 通过。消费应用在 iOS 26.4.1 模拟器连续三轮从首行拖到末行选满 34 项并回顶等待，进程未变。折返后正文滚动保持选中数。iOS 18.1 模拟器复验了三行连选及反向取消。
- 隔离应用回写时，模拟器中 155 毫秒拖过八行并立即抬手仍可能只选中七行。按 UIKit 结果处理，未验收实体设备。

## 2026-12-30 NativeList 按钮行与 iOS 导航联动

- 新增 `ListButtonAlignment`。使用 `.button()` 或 `.button_leading()` 以主题色显示居中或起始侧对齐的按钮行，发送 Press 事件。按钮行默认不参加多选，可用 `.selectable(true)` 覆盖。Gallery 已展示两种对齐方式。
- `NativeListOptions::large_title_collapsed` 反馈 iOS 大标题折叠状态。`.tint_header()` 允许全页列表在 iOS 26 同步导航按钮与系统返回项颜色。修复编辑计数更新时的安全区跳动、快速拖选漏行和搜索行复用影响分组背景的问题。
- 示例配置 2 项、默认 73 项、Gallery 156 项测试通过，格式、full、示例包与严格 Clippy 检查通过。在消费应用中用 iOS 26.4.1 模拟器核对同组与跨组双向拖选共 24 次，并在 iOS 18.1 模拟器复验三行选择和取消。未验收 iOS 真机及其他平台。

## 2026-12-29 系统删除按钮

- 新增 `SystemButtonStyle::DestructiveGlass`，通过既有按钮 API 使用。iOS 26 起使用玻璃材质，旧版使用普通按钮，启用时文字和图标采用系统红色。
- Gallery 的 Button 页加入原生删除示例。默认与 Gallery 测试、示例配置、格式、full、示例包检查及严格 Clippy 通过。在消费应用中通过 iOS 18.1 和 26.4.1 模拟器检查启用、禁用、点击及弹窗取消，另在 26.4.1 检查深色外观。未在 iOS 真机、Android 或 macOS 原生控件上验收新样式。

## 2026-12-28 Web NativeDialog 与 ActionSheet

- Web 的 `ui::show_native_dialog` 复用 AlertDialog 面板、遮罩、主题和响应式按钮。普通确认框与输入框默认禁止点击背景及按 Esc 关闭，ActionSheet 默认允许，两项可分别覆盖。点击按钮保留原始操作 ID，背景或 Esc 关闭返回空操作。
- `ui::app_window` 自动挂载 Web 弹窗，自定义根视图可使用 `ui::native_dialog_host`。通过 Tokio 的 sync 通道返回一次性结果。未挂载宿主和直接调用 `options.show()` 时保留 NSH 后端。
- 默认和 Gallery 测试、示例配置、格式、full、示例包检查、严格 Clippy 和 NSH Web 打包通过。新增 6 项无界面测试，覆盖独立示例、输入校验、连续请求及嵌套 Sheet。Chrome 在 1200 × 720 和 390 × 844 的视口实测遮罩、横排和纵排按钮、背景关闭、Esc、分享和归档。窄屏验证使用桌面浏览器缩放视口，未在手机真机验证。

## 2026-12-27 Basic NativeList 悬停按压色阶、纯展示行与全局菜单默认偏好

- Basic `NativeList` 行悬停与按压色阶对齐 `nsh-ui` `Tree`：悬停统一为 `theme().accent.opacity(0.5)`，按下、轻点脉冲反馈与导航打开高亮统一为 `theme().accent`。为 Picker、Dropdown、Wheel 和 ColorPicker 行（浮窗与 Sheet）补齐悬停背景，移除带行菜单选择行标题区的实心背景遮挡，并将 ColorPicker 与 Wheel 行的轻点脉冲背景层置于行内容之前。
- 新增不可点击的纯展示行 `ListKind::Static`（`ListRow::info(...)` / `.static_row()`），Basic 列表不包裹按钮且无悬停高亮，iOS `table.m` 同步禁止高亮；Gallery「关于」页与 `NativeList` 示例已接入。
- `NativeList` 分组标题/尾部菜单、`Dropdown::native_trigger(true)` 与 `NativeSelect::native_trigger(true)` 统一增加悬停 `0.75`、按下 `0.5` 透明度反馈；`Dropdown` 与 `NativeSelect`（含 `Basic` 与 `Sheet` 等模式）的普通触发器补齐悬停 `accent.opacity(0.5)` 与按下 `accent` 背景反馈。
- 新增全局可配置的各平台菜单默认偏好 API（`ui::MenuStyle`、`ui::MenuPlatformDefaults`、`ui::menu_defaults`、`ui::prefer_native_menu`、`ui::set_menu_defaults`、`ui::set_menu_style`、`ui::set_platform_menu_style`）：默认 iOS / Android / macOS 为 `Native`，Windows / Linux / Web 为 `Shared`。`Dropdown`、`NativeContextMenu`、`NativeSelect`（`Auto`）与 `NativeList` 统一接入且保留单组件覆盖能力。Gallery「主题切换 → 菜单弹出方式」提供 6 平台独立开关与恢复默认操作。
- 修复 Android 切换 `NativeList` 开关时其他开关重播动画的问题：Android 原生 `Switch` 首次接收 `"value"` 后调用 `jumpDrawablesToCurrentState()` 直接落到终态并同步轨道色（后续切换仍保留滑动动画）；Basic `NativeList` 将 `Action`/`Static`/`Navigation` 行的 `value` 改为响应式绑定并按需订阅 `ui::prefer_native_menu()`，避免无菜单列表或纯展示文本更新时整表重建。
- 默认 63 项、Gallery 144 项测试全部通过（新增 Android/Windows 切开关时其他开关实例零重建断言），`aarch64-linux-android` 目标编译检查、示例配置、格式、`full`、示例包与严格 Clippy 检查全部通过。待在 Android 真机复验滑块动画效果。

## 2026-12-27 桌面与 Web 普通导航栏

- Gallery 首页、分区和普通详情页的标题栏在顶部使用页面底色，滚动后用 150 ms 过渡到主题背景色。每页独立记录滚动状态，返回时保留目录配色。NativeList、ResizablePanelGroup 等自管布局页面保留固定标题栏。
- Chromium 实测普通目录和 Dropdown 详情的浅色标题栏由 `#F2F2F7` 变为 `#FFFFFF`，返回目录后仍为白色，滚回顶部恢复浅灰。无界面测试覆盖 macOS、Windows、Linux 和 Web 桌面及手机布局的普通导航、分区面板与深色切换。Gallery 135 项测试、格式、严格 Clippy 与 Web 打包通过。

## 2026-12-27 Gallery Web 部署与 Sheet 标题栏

- [Gallery Web](release.md#gallery-web) 支持正式版本标签和手动部署到 Cloudflare Pages。工作流通过 actionlint。模拟验证了生产分支选择、缺少 Secret、标签校验及上传参数。未触发 GitHub Actions 或向 Cloudflare 上传。
- 用 nsh-build `17cd57f` 在 macOS 打包并在 Chromium 验证「主题切换」与目录面板。抓手与标题栏在顶部使用页面底色，滚动后同步过渡到主题背景，回到顶部恢复。无界面测试覆盖 Web 桌面和手机布局、进入详情和返回、切换深色模式。
- 默认 59 项、Gallery 134 项测试通过。格式、示例配置、full、示例包、严格 Clippy 和发布文件清单检查通过。

## 2026-12-27 macOS 发布链接与 Gallery Web 打包

- 本机复现 AppKit 按钮和菜单的 `@available` 在 macOS 14.0 部署目标下缺少 `___isPlatformVersionAtLeast`。构建脚本通过编译 AppKit 的 Clang 定位并链接 `libclang_rt.osx.a`，保留原有版本判断。按发布流程打包的 arm64 应用通过签名和 DMG 校验，最低系统仍为 macOS 14.0。未重跑 GitHub Actions。
- 默认 59 项、Gallery 134 项测试通过。格式、示例配置、full、示例包、严格 Clippy 和发布文件清单检查通过。
- NSH 0.11.1 使用 nightly 的 `wasm32-unknown-unknown` 目标和 Android NDK 的 `llvm-ar` 完成 Gallery Web 打包。通过本地 HTTP 服务在 Chromium 加载 Wasm 并确认首页显示「组件示例」。[开发指南](development.md#web-运行与打包)已补充命令。未验证热更新和各组件的浏览器交互。

## 2026-12-27 Windows 原生 Dropdown 水平居中

- Windows 独立 Dropdown 改用 Win32 `TrackPopupMenuEx`，默认沿触发器下边缘居中，支持显式 `Align::Start` 和 `Align::End`。右键菜单保持原有定位。
- 真实 NSH 窗口在 100% 缩放下测得普通和文字触发器的中心均为 200，菜单中心从 109 移到 200。左右对齐分别贴合触发器的 40 和 360 两条边。未实测跨屏及其他 DPI。
- 默认 59 项、Gallery 134 项测试通过，另单独运行真实菜单对齐测试。Win32 菜单项测试覆盖 SVG 位图、分隔线、子菜单、勾选、禁用和 ID 映射。格式、严格 Clippy、Gallery NSH 构建和 Windows Debug 链接通过。

## 2026-12-27 Windows 原生弹窗与 Dropdown

- Windows 的 `ui::show_native_dialog` 使用 Win32 Task Dialog。确认框和 ActionSheet 共用所属窗口的模态对话框，危险操作显示系统警告图标。输入框及直接调用 `options.show()` 仍由 NSH 处理。
- Dropdown 默认与 NativeContextMenu 共用系统菜单，从触发器左下角展开。`.native(false)` 保留 Basic 和自定义对齐。无界面测试覆盖禁用项、取消、重新展开、子菜单选择和切回 Basic。
- Windows 交互桌面实测三按钮横排、取消焦点、关闭与按钮返回值。独立 NSH 测试窗口确认所属窗口禁用和恢复、异步结果回传，以及 100% 缩放下菜单落点与按钮左下角一致。未覆盖多屏和不同缩放比例。
- 默认 58 项、Gallery 133 项测试通过，真实弹窗测试单独运行通过。示例配置、格式、full、示例包、工作区严格 Clippy、Gallery NSH 构建和 Windows Debug 链接通过。

## 2026-12-27 iOS 18 原生文字触发器的菜单对齐

- 移除旧版 iOS 独立 NativeTrigger 默认靠尾端的例外。iOS 26 以前的居中原生文字按钮按实际标题位置计算横向锚点，保留纵向定位、列表配件和显式对齐行为。
- iPhone 16 Pro 模拟器（iOS 18.1）实测通栏 NativeTrigger 的菜单中心从 269 pt 移至 201 pt，与触发器对齐，首项纵坐标仍为 444 pt。滚动后普通触发器和 NativeTrigger 的菜单中心均为 201 pt，点外部关闭后触发器恢复。未做真机验证。
- iOS 模拟器 Debug 构建、格式检查、工作区严格 Clippy、默认 58 项及 Gallery 132 项测试通过。

## 2026-12-27 iOS 26+ 独立 Select 菜单水平居中

- 普通、自定义和原生文字触发器默认以自身水平中心为菜单锚点，保留 UIKit 的纵向定位和触发器隐藏动画。NativeList 行尾和分组标题仍默认靠尾端，显式 `dropdown_align` 优先。
- iPhone 17 Pro 模拟器（iOS 26.4.1）实测两种通栏触发器，普通样式和 NativeTrigger 的菜单与触发器水平中心均为 201 pt，点菜单外部后触发器恢复。旧系统与列表对齐由单元测试覆盖，未在真机复测。
- iOS 模拟器 Debug 构建、格式检查、工作区严格 Clippy、默认 58 项及 Gallery 132 项测试通过。

## 2026-12-27 桌面 Select 对齐与 Gallery 面板配色

- ContextMenu 移至「原生扩展与自定义组件」，保留原生优先和共享两组示例。扩展组 15 项，官方组 50 项。
- 桌面独立 Select 默认水平居中，保留显式对齐、Basic 的 `.cover(...)` 和 NativeList 尾端锚点。Gallery 分区面板的抓手与标题栏跟随当前页滚动，同步在页面底色和主题背景间过渡。
- macOS 实际窗口验证了通栏原生菜单居中、主题切换面板、目录和详情滚动、回顶与返回。无界面测试覆盖 macOS、Windows、Linux 的面板配色和外观切换。Windows 和 Linux 未做原生构建或实机验证。
- 默认配置 57 项、Gallery 131 项测试通过。示例配置、格式、full、示例包、工作区严格 Clippy 和发布清单检查通过。

## 2026-12-27 桌面右键菜单、iOS Select 与横屏面板

- 新增 `ui::native_context_menu()`，使用 DropdownItem 数据。macOS 和 Windows 走桌面系统菜单，Linux 使用共享菜单，手机长按打开共享面板。原有 `ui::context_menu()` 保留。Basic NativeList 行右键跟随原生控件偏好。
- macOS 27.2.1 的 Gallery 实际窗口验证了 ContextMenu 示例和 NativeList 行右键，截图确认 NSMenu 的分隔线、勾选和子菜单。无界面测试覆盖 macOS、Windows 的菜单选择与取消、Linux 右键和两种手机平台的长按。未在 Windows 上构建或实测。
- iOS 18.1 模拟器验证普通触发器搭配原生 Select 菜单向上和向下展开的位置。横屏 NativeSheet 直接打开后从 40% 拖至 60%，旋转后保持档位，可下拉关闭。横屏嵌套 FormSheet 的系统中档原本会失效，改用半高档后已验证逐层下拉关闭。原生 Select 面板旋转后仍保持半高。iOS 15 的大档回退仅做逻辑测试，未做真机验证。
- 默认测试 56 项、Gallery 测试 129 项通过。示例配置、格式、full、示例包、工作区严格 Clippy、发布清单和 iOS 模拟器 Debug 构建通过。

## 2026-12-27 Windows 动画偏好

- 保留 `theme::animations_enabled()` 和 `theme::set_animations_enabled(bool)`，Windows 默认开启。独立 Gallery 保存「主题切换 → 组件动画」的选择，嵌入式 Gallery 不写入存储。使用官方 NSH 后端，开关暂不影响实际动画。
- Windows x64 上通过默认与 Gallery 测试、格式、示例配置、full 与示例包编译、严格 Clippy、NSH 构建和官方 Windows Debug runner 链接。Headless 覆盖偏好读写、主题切换和重启恢复。

## 2026-12-26 iOS 分区嵌套 NativeSheet 下拉关闭

- iOS Gallery 开启「分区嵌套 NativeSheet」后，「组件示例」目录所在面板使用和调试首页入口相同的单档高度，保留抓手，取消中间停靠档。iOS 16 起为 85%，iOS 15 由 NSH 映射到系统大档。其他分区、其他平台与多档示例不变。
- iPhone 17 Pro 模拟器（iOS 26.4.1）对比两个入口。原多档目录在顶部下拉时可复现列表单独回弹，改成单档后相同手势带动面板。已验证短拉取消、列表滚动及回顶、快速下拉关闭与重新进入。未在真机复测下拉手势。

## 2026-12-26 原生按钮圆角跟随主题

- iOS 实心按钮与 macOS 实心、玻璃按钮按共享按钮的规则解析主题圆角，未显式设置 `button-radius` 时也能跟随基础圆角。macOS 实心按钮使用可填满控件高度的 FlexiblePush。iOS 26+ 的 Glass / ProminentGlass 按钮继续使用系统形状。
- 在 macOS 27.2.1 的 Gallery Button 页截图并检查原生层，默认主题的 Filled、Glass 和「收藏」均为 20 pt。另用 AppKit 控件窗口对比 8、20、0 pt，自动化测试验证同一按钮的主题属性依次为 20、12、0 pt。
- 在 iOS 18.1、26.4.1 模拟器和 iOS 27.2.1 真机上检查 Gallery Button 页截图，确认实心按钮圆角与玻璃样式的系统版本差异。iOS 18.1 和真机使用临时测试入口调用列表选择回调进入页面。默认测试 55 项、Gallery 测试 126 项、格式检查和严格 Clippy 通过。

## 2026-12-26 macOS 原生控件与桌面弹层

- macOS 增加 AppKit 按钮、开关、滑块及 Dropdown 和 Select 共用的 NSMenu。Basic 列表可切换原生控件，GlassEffect 在 macOS 26 起使用 NSGlassEffectView。独立 Dropdown 各平台默认居中，桌面 Basic Select 可通过 `.cover(false)` 避开触发器。
- 桌面 NativeSheet 在最高档上拉时延伸面板底色。macOS 的 `show_native_dialog` 在挂载事务后打开普通 NSAlert 和操作菜单，输入弹窗和直接调用 `options.show()` 的路径保持不变。
- 本机默认 55 项、Gallery 126 项测试通过。示例配置、格式、full、示例包、严格 Clippy、发布清单、iOS 和 Android arm64 检查通过。Gallery 完成 NSH 构建、macOS 链接及启动检查。独立 AppKit 测试覆盖控件事件、菜单定位与取消，窗口采样确认 NSAlert 出现缩放和淡入中间帧。尚未逐页人工验收 Gallery 外观及鼠标上拉回弹，未在 Windows 和 Linux 真机测试。

## 2026-12-26 Gallery 发布说明

- Gallery Release 按正式标签范围提取 `feat`、`fix` 和 `perf` 提交，按描述去重并保留各平台安装说明。可用 `tools/release.py --notes vX.Y.Z` 在本地预览，见[发布指南](release.md#发布说明)。
- 本机发布脚本测试、示例配置和工作流语法检查通过。临时仓库验证了首次发布、版本范围、分组去重及无匹配提交的情况。尚未用新流程发布 GitHub Release。

## 2026-12-26 Gallery 发布环境修复

- v0.1.0 的 Apple 任务在创建 nsh 链接时缺少 Cargo 的 bin 目录，Windows 两个任务缺少 unzip。安装脚本现会先创建目录并加入后续步骤的 PATH，Windows 使用系统目录中的 tar.exe 解压。
- 本机使用官方 NSH 0.11.1 安装包验证 macOS 默认及自定义 Cargo 目录首次安装。两种 Windows ZIP 在 macOS 上通过 SHA-256、bsdtar 解压和 PE 架构检查。发布脚本测试和工作流语法检查通过。用户已确认 Gallery Release 手动试跑的五个平台均编译通过。

## 2026-12-26 NSH 0.11.1

- 组件库、Gallery 和工作区锁文件升级到 NSH 0.11.1。保留现有 nsh-ui 提交。发布脚本更新四种宿主的 CLI 下载地址和 SHA-256，本机验证了 macOS arm64 安装脚本。
- 使用现有 nsh-build 同步 iOS 和 Android 工程的版本记录。两端沿用模板 3 和 native 协议 2，受管脚本不变。重复升级预览、doctor 和两端 arm64 的 inspect 均通过，生成的 Debug 工程已使用 NSH 0.11.1。
- 默认 53 项、Gallery 124 项测试通过。格式、示例配置、full、示例包、工作区严格 Clippy、iOS 和 Android arm64 的 Cargo 检查、发布清单、发布脚本测试及工作流语法检查通过。未做真机交互或五平台打包验证。

## 2026-12-26 Gallery 五平台自动发布

- Gallery 推送标签时默认沿用构建机的临时开发签名，无需维护密钥。支持按需配置固定签名，配置不完整时终止 Android 打包。
- 新增[发布流程](release.md)。正式标签触发五个构建任务，macOS 和 iOS 共用一台 Apple Silicon runner。九个包统一校验后附带 SHA256SUMS 发布，手动试跑只生成 Actions 产物。
- `tools/release.py X.Y.Z` 同步六个版本文件并提交 `release: vX.Y.Z`，创建本地附注标签。支持 `--retag X.Y.Z` 将当前版本标签指向 HEAD，两种模式均只打印推送命令。临时仓库已验证提交范围、标签冲突、工作区保护和失败恢复。
- 本机在同一台 Mac 上顺序生成并检查 arm64 DMG 和未签名的真机 IPA。已有四个 Android Release APK 通过 ABI 和签名验证。发布脚本测试、工作流语法和版本检查通过。
- 尚未在 GitHub 执行完整工作流，未使用正式 Android 签名，Windows 双架构和 Linux 仍需验证实际构建。未创建标签或发布 Release。

## 2026-12-26 Android 多档 Sheet 整体预览

- NSH 0.11 会为同时使用圆角裁剪和回弹补色的面板增加内容层。预测返回在挂载时核对节点号，让多档面板和 Stack 根页的背景、圆角与内容一起移动。普通 Select 保持原来的预览位置。
- 默认 53 项、Gallery 124 项测试通过，含面板定位、子页返回和确认关闭的回归测试。格式、示例配置、doctor、full、示例包、工作区和 Android arm64 严格 Clippy、发布清单及 Android arm64 Debug 构建通过。已核对 APK 中的节点接口和预测返回开关。未安装到真机，仍需在 Android 14 及以上复测多档面板和 Stack 根页的返回预览、取消和确认。

## 2026-12-26 Android Sheet 预测返回与 Release 分包

- Android 14 及以上的 NativeSheet 和 Select 共享面板按弹窗注册返回回调。Stack 子页返回时保持面板原位，根页确认关闭时保留最后的预览位移、缩放和淡出，直到退出结束。取消或拒绝关闭时恢复原位。
- 通过新版 nsh-build 的 upgrade android 更新 Gallery 接入脚本，重复升级预览无需更新。实际 package android 生成 104.89 MB 通用 APK 和 arm64-v8a、armeabi-v7a、x86_64 三个独立 APK，分别为 39.10、25.30、42.60 MB。四份 APK 的签名、包名和版本一致，各原生库与 AAB 和独立调试符号的 Build ID 一致。使用本地开发签名，未发布。
- 移动端 build 已分别验证默认剥离、--keep-symbols 和再次剥离。iOS 核对主程序签名与 dSYM UUID，Android 核对 arm64 库调试信息和 Build ID。
- 默认 52 项、Gallery 123 项测试通过。示例配置、doctor、格式、full、示例包、工作区和双端严格 Clippy、发布清单检查通过。未安装到真机。Android 模拟器缺少系统镜像，仍需在 Android 14 及以上复测子页返回、根页关闭、取消手势、Select 和软键盘。


## 2026-12-26 Android 预测性返回与 iOS 15 Toast 触感

- Gallery 通过 `nsh-build --project-root examples/gallery upgrade android` 补齐预测性返回配置。NSH 0.11.0 版本不变，保留启动主题，重复升级没有写入。已核对 Android arm64 Debug APK 中的 `android:enableOnBackInvokedCallback` 为真。
- iOS 15 的 iPhone 6s Plus 上，原生和 Basic Toast 的成功、警告和错误反馈改用轻档 `1519`，通用通知与其他机型保持原有行为。
- 默认 50 项、Gallery 121 项测试通过，示例配置、doctor、格式、工作区和移动端严格 Clippy、Android arm64 与 iOS 无签名 Debug 构建通过。新包尚未在真机复测返回手势和旧机型震感。

## 2026-12-26 组织名称与 Gallery 应用标识更新

- MIT 许可证的版权署名更新为 `ploytoy-org`，与仓库所属组织一致。
- Gallery 的 NSH、Android 和 iOS 应用标识统一为 `com.ploytoyorg.nshcomponents.example`，Debug 保留 `.nshdebug` 后缀。
- 示例配置检查和 `nsh-build doctor` 通过。Android arm64-v8a Debug APK 与 iOS arm64 无签名 Debug 应用构建通过，已核对两端产物中的应用标识。未安装应用或验证真机签名。

## 2026-12-26 Basic Toast 通知触感

- Basic 与原生 Toast 共用通知触感。移动端仅成功、警告和错误默认反馈，支持按条设置 `.haptics(false)`。同 ID 从加载更新为成功时仅在成功时反馈。桌面端统一使用 `ui::ToastBuilder`，保留上游显示和手势，不发送震动。
- 默认 49 项、Gallery 120 项测试通过，覆盖六种提示、静音、同 ID 更新和横滑关闭。示例配置、格式、full、示例包、工作区与移动端严格 Clippy、打包清单、差异检查通过。Android arm64 和 iOS 无签名真机 Debug 构建通过，未实测设备震感。

## 2026-12-26 公开触感接口

- 公开 [haptics](../src/ui/haptics.rs)，提供按钮、选择、指定力度、成功、警告、错误与通用反馈，沿用 iOS 15 旧机型策略。自定义滑块与 Basic Slider 共享分档和限流逻辑，记录按控件独立。Button 示例增加「原生点击震动」。
- 默认 48 项、Gallery 119 项测试通过，包含文档示例、桌面空操作、滑块独立限流与重置、自定义滑块键盘调节。示例配置、格式、full、示例包、工作区与移动端严格 Clippy、打包清单及差异检查通过。
- Xcode arm64 模拟器和无签名真机 Debug 构建通过。本轮未实测设备震感。

## 2026-12-26 iOS 15 旧机型触感

- iPhone 6s、6s Plus 和第一代 SE 在 iOS 15 上使用 AudioServices 尝试提供两档反馈。系统开关、标签、原生和 Basic 列表、滑块及原生 Toast 沿用组件的触感设置。iPhone 7 系列和更新机型保留系统路径。
- 默认 45 项、Gallery 115 项测试通过，包含机型分流与反馈映射。示例配置、格式、full、示例包、工作区及 iOS 和 Android 严格 Clippy、打包清单和差异检查通过。
- Xcode arm64 模拟器和无签名真机 Debug 构建通过，确认最终产物链接 AudioToolbox，最低系统版本为 iOS 15.0。未实测旧设备震感，需在真机核对开关本体与标签、行震动开关、滑块连续拖动和三种通知。

## 2026-12-26 移动端原生 Toast 叠加与描边动画

- 短提示独立计时。iOS 保留同位置的多层胶囊，支持逐条上滑。Android 单窗口恢复未到期的下层提示。新增 `.icon_spacing(20)` 和 `ui::dismiss_all_native_toasts()`。Toaster 示例增加「长提示 · 8 秒」与「关闭最上层」。
- iOS 成功、错误图标按笔画入场，短文案优先居中。iPhone 17 Pro 模拟器（iOS 26.4.1）在 NativeSheet 内验证连续覆盖、两次上滑、图标描边和超时恢复。Android 15 模拟器在 NativeSheet 内验证超时与手动关闭后恢复、原时长到期。未覆盖真机和旧版 iOS。
- 默认 43 项、Gallery 113 项测试通过。示例检查、格式、full、示例包、工作区和两端 Clippy、打包清单、差异检查、Xcode 模拟器和 Android Debug 构建通过。

## 2026-12-26 原生 Toast 与 Basic 横滑退场

- 增加 `ui::native_toast`、`ui::native_toaster` 和 `ui::dismiss_native_toast`。iOS 使用可上滑关闭的 UIKit 顶部胶囊，Android 使用当前窗口的原生 PopupWindow，即时替换消息。加载使用居中的原生进度控件。Gallery 可切换 Native 和 Basic，操作按钮仍走 Basic。
- Basic 的横向滑出动画结束后才通知上游关闭。无界面测试覆盖同 ID 更新后旧手势失效、原生句柄替换与取消、桌面回退和示例异步操作。
- iPhone 17 Pro 模拟器（iOS 26.4.1）和 Android 15 模拟器覆盖普通页面、分区 NativeSheet、连续替换、加载转成功、返回后清理和 Basic 左右横滑。iOS 另验证顶部上滑关闭。未验证真机触感及 iOS 15–18 的实际外观。
- 默认 41 项、Gallery 111 项测试通过。示例配置、格式、full、示例包、工作区与两端 Clippy、打包清单和差异检查通过，Xcode 模拟器和 Android Debug 构建成功。

## Toast 加载图标跟随主色

- 加载圆环使用主题的 `primary`，保留原有动画。无界面测试检查加载时切换主色后的圆环描边，以及同 ID 更新为信息、成功、警告和错误时的图标颜色。

## 2026-12-26 Toast 倒计时与移动端横滑

- iOS 修复操作提示倒计时条缩放时的漂移。横向拖动与上游退场动画分开处理，松手后从最后显示的位置继续滑出。在 iPhone 17 Pro 模拟器（iOS 26.4.1）录屏检查倒计时、双向横滑和短滑回弹。
- Android 为 `ui::toast()` 增加左右滑动关闭。Android 15 模拟器覆盖普通页面和 NativeSheet，检查横滑、短滑回弹、下滑、操作按钮、堆叠及同 ID 更新。两端均未实测真机。
- Android 通过 NSH 0.11 的 `Box.mounter`、`Mounter.a11y` 和 `A11y.testId` 定位独立窗口内的卡片。升级 NSH 或启用 Java 混淆时需复验横滑。索引不可用时保留上游提示与纵向手势。
- 默认 40 项、Gallery 110 项测试通过。示例配置、格式、full、示例包、工作区及双端严格 Clippy、打包清单、iOS 模拟器和 Android arm64 Debug 构建通过。

## 2026-12-26 Toast 图标和 iOS 滑动关闭

- `ui::toaster()` 按主题为信息、成功、警告和错误图标配色。无界面测试验证同 ID 更新时的实际 SVG 描边色、指定卡片关闭和过期清理。
- iOS 的 `ui::toast()` 支持左右轻扫，保留原有纵向关闭。NativeSheet 对从卡片起手的拖动做手势隔离。在 iPhone 17 Pro 模拟器（iOS 26.4.1）的分区面板验证左右滑、短滑回弹、下滑、堆叠、操作按钮、加载完成后立即横滑和抓手关闭面板。未验证真机单手模式及其他 iOS 版本。
- 默认 38 项、Gallery 108 项测试通过。示例配置、格式、full、示例包、工作区及双端严格 Clippy、打包清单、iOS 模拟器 Debug 构建通过。

## 2026-12-26 NativeSheet 回弹底色、提示层和 iOS Dropdown 定位

- Android 支持用 `.stretch_background(...)` 单独指定回弹区域颜色，默认跟随面板。Gallery 的完整调试首页与分区面板共用页面底色。无界面测试覆盖两个入口的明暗模式以及运行时覆盖和恢复。
- iOS 15–18 的独立 Dropdown 按展开方向贴触发器上、下边缘，已在 iOS 18.1 模拟器验证，用户反馈 iOS 18 真机通过。iOS 26 及以上恢复原有中心锚点和完整触发器预览，移除额外预览偏移。iPhone 17 Pro 模拟器（26.4.1）验证了打开、取消、再次打开和选项回调。iOS 27.2.1 真机的原崩溃报告显示菜单展示动画在 AnimationKit 触发断言，修正后尚未在该版本复验。
- NativeSheet 通过 nsh-ui 的 ToasterOutlet 显示根部提示。双端无界面测试验证只显示一份、归属面板、关闭后回到页面。在 iOS 26.4.1 模拟器的分区面板验证成功提示。Android 真机锁屏，本轮未实测底部回弹与提示显示。
- 默认 35 项、Gallery 105 项测试通过。示例配置、格式、full、示例包、工作区及双端严格 Clippy、打包清单、Android arm64 Debug 和 iOS 模拟器 Debug 构建通过。

## 2026-12-26 Android 原生 Slider 与 NativeSheet 上拉回弹

- 在 M2102J2SC（Android 15）复现原生滑块斜拖中断和面板露底。SeekBar 从按下起阻止父容器拦截，松手或取消时释放。真机验证连续和步进滑块斜拖、禁用区滚动、抓手切档与下滑关闭。
- 配置停靠档位的 Android NativeSheet 用同色无模糊外阴影向下延伸 48 dp。实际抓手上拉时，面板上移 65 个物理像素，屏幕底边仍为面板底色。无界面测试覆盖已打开面板切换底色。升级 nsh-base 时复查 Sheet 的 STRETCH 上限（0.11.0 为 41.9 dp）。
- 默认 34 项、Gallery 103 项测试通过。示例配置、格式、full、示例包、工作区及双端严格 Clippy、打包清单和 Android arm64 Debug 构建通过。未在其他 Android 版本复验。

## 2026-12-26 iOS NativeSheet 控件拖动与 Tabs 下划线

- 在 iPhone 17 Pro 模拟器（iOS 26.4.1）复现 Slider、ColorPicker 与 Sheet 同时拖动。NativeSheet 按触摸起点识别可用调节柄及所在轨道，在面板离开窗口时移除识别器。已验证横向、区间、竖向和系统滑块、内嵌与 Popover 色区及色相条。禁用滑块处滚动、抓手切档、标题下拉关闭正常。未在其他 iOS 版本或真机复验。升级 NSH 时需核对调节柄的无障碍特征与轨道层级。
- 自研 Tabs 的下划线跟随主题主色。模拟器确认 ocean 下的选中项切换，无界面测试验证粉色与蓝色切换时复用原指示器。胶囊和官方 Tabs 保持原样。
- 默认 33 项、Gallery 102 项测试通过。示例配置、格式、full、示例包、工作区及双端严格 Clippy、打包清单和 iOS 模拟器 Debug 构建通过。

## 2026-12-26 GlassEffect 搜索与 Sheet 内选择按钮

- GlassEffect 的「搜索」示例随软键盘显示独立圆形按钮。点击收起键盘并保留查询，框内清除按钮仍负责清空。回归测试覆盖键盘与安全区、输入框身份、宽度恢复和筛选结果。
- iPhone 17 Pro 模拟器（iOS 26.4.1）复现分区 NativeSheet 内的选择文字和箭头变黑。原生 Select 与 NativeList 明确设置按钮配置的前景色，主题变化时原位更新行和分组按钮。已验证 sakura 切换到 ocean、原生与 Basic 列表、深色模式下的原生列表，以及普通导航和 Sheet 内的搜索输入与收起。未在 iOS 27 或真机验证。
- 默认 32 项和 Gallery 101 项测试通过。示例配置、格式、full、示例包、工作区与双端严格 Clippy、打包清单和 iOS 模拟器 Debug 构建通过。

## 2026-12-26 iOS Sheet 状态栏与 Gallery 默认主色

- iOS 15–18 的 NativeSheet 和原生 Select 面板展示期间，在所属窗口的页面后方放置黑色衬底，不改窗口主题或系统手势。iPhone 16 Pro 模拟器（iOS 18.1）复现了浅色模式的白底白字。修复后验证 Select 半屏、全高、下拉回半屏和关闭，另验证 NativeSheet 从 40% 到全高、切换深色和关闭后衬底移除。未在 iOS 15–17 或真机复验。
- 独立 Gallery 首次启动和读取旧「默认」或未知主色时使用 ocean。保留已保存的 mono、其他预设与自定义颜色。嵌入时仍沿用宿主主题。普通导航页和 Stack Sheet 的右侧插槽共用 NavPage，见[右上角菜单示例](dialogs.md#普通导航页的右上角菜单)。
- 默认 32 项和 Gallery 101 项测试通过。格式、示例配置、full、示例包、工作区及双端严格 Clippy、打包清单、导航栏菜单示例类型检查和 iOS 模拟器 Debug 构建通过。

## 2026-12-26 Tabs 默认入口与 iOS 15 导航栏

- 自研水平选项卡使用 `ui::tabs()` 与 `ui::tabs_*`，官方版本使用 `ui::nsh_tabs()` 与 `ui::nsh_tabs_*`。两套类型分别以 Tabs、NshTabs 开头。Gallery 新增独立的官方示例 `nsh-tabs`，自研 `tabs` 归入「原生扩展与自定义组件」，共 65 页。
- Gallery 在 iOS 15 仅为小标题页面（含 Sheet 内导航）常驻 UIKit 默认材质。调试首页和「组件示例」目录的大标题保留顶部透明、滚动时显示材质的行为。iOS 16 及以上与 Android 的导航栏策略保持不变。
- 默认 32 项和 Gallery 101 项测试通过，包含 iOS 15 大标题和小标题的滚动策略回归测试。示例检查、格式、full、示例包、工作区及双端严格 Clippy、打包清单、iOS 模拟器和 Android arm64 Debug 构建通过。iPhone 17 Pro 模拟器（iOS 26.4.1）验证两个入口、水平和纵向切换、返回目录。构建产物最低版本为 iOS 15.0，未在 iOS 15 运行，未复验 Android 真机。

## 2026-12-26 Basic Tabs 与官方 Tabs 对照

- [Basic Tabs](../src/ui/tabs.rs) 使用 nsh-base 的选中项跟踪、键盘导航和无障碍语义，复用 nsh-ui 的主题令牌。指示器独立滑动，文字直接切换颜色。支持水平胶囊、下划线、受控和非受控模式、禁用项及移动端可关闭的选择触感。
- Tabs 示例同页保留官方版本，NativeList 和 GlassEffect 示例使用 Basic Tabs。iPhone 17 Pro 模拟器（iOS 26.4.1）逐帧对照，官方标签取消选中后短暂变浅再恢复，Basic Tabs 未出现该变化。验证胶囊往返、下划线切换、禁用项和页面内明暗切换。
- 默认 32 项、Gallery 100 项测试通过。示例配置、格式、full、示例包、工作区及移动端严格 Clippy、打包清单、Android arm64 和 iOS 模拟器 Debug 构建通过。Android 无界面测试通过，未验证 Android 实际渲染、实体机触感或 iOS 15 运行时。

## 2026-12-25 切换到官方 nsh-ui 和同步原生工程版本

- 移除本地兼容副本与交互补丁，锁定 [nsh-ui 0.2.0 官方提交](https://github.com/native-shell/nsh-ui/commit/a76fd460eb052afaca003ace4aa7ac48a66b3372)。上游组件统一通过 `nsh_components::nsh_ui` 导出，移除旧兼容别名。工作区、应用描述和两端 Debug 入口均使用同一套 NSH 0.11.0。
- 使用 `nsh-build --project-root examples/gallery upgrade` 核对两端脚本，只有两份清单的 NSH 版本从 0.10.1 更新至 0.11.0。重复执行无需更新，doctor 无版本差异提示。
- 默认 29 项、Gallery 96 项测试通过，覆盖默认主题的 Dialog 居中与 Tabs 双向切换。示例配置、格式、full、示例包、工作区与双端严格 Clippy、打包清单、Android arm64 和 iOS 模拟器 Debug 构建通过。未安装到设备，未复验 Tabs 动画闪烁。

## 2026-12-25 Select 外观与 Stack Sheet 导航栏

- Basic 和搜索触发器跟随主题背景。iOS Gallery 的通用详情页把背景放到滚动视图外层，保留系统导航栏渐变。在 iPhone 17 Pro 模拟器（iOS 26.4.1）上复现原问题，修复后停留在 Select 底部从浅色切到深色再切回，标题与背景均同步，滚动位置保持。
- 移动端调试首页面板、分区面板和 Stack Sheet 取消右上角默认关闭按钮，桌面保留。自定义内容使用 [导航页右侧插槽](dialogs.md#自定义-stack-sheet-右上角)。iOS 模拟器已验证从首页面板标题下拉关闭。Android 无界面测试覆盖颜色跟随、栈内逐级返回和关闭。
- 默认 29 项、Gallery 96 项测试通过。示例配置、格式、full、示例包、工作区及双端严格 Clippy、打包清单、Android arm64 和 iOS 模拟器 Debug 构建通过。本轮未做 Android 图形界面、iOS 15 运行时或实体机验证。

## 2026-12-25 分区 Sheet 抓手背景与主题切换后的列表滚动

- Android 分区 Sheet 的抓手区域使用 `grabber_background`，顶部透出面板底色，滚动后跟随标题栏底色。API 35 模拟器验证明暗模式、进入 Select 后滚动、返回已滚动目录、关闭重开及 NativeList 常驻标题。两处的稳定颜色一致，独立动画的中间帧有轻微差异。
- iPhone 17 Pro 模拟器（iOS 26.4.1）复现主题切换后上推提前回弹。导航栏重配后，原生列表恢复 UIKit 自动安全区调整，手动 inset 只补键盘遮挡。对照测试中，上推期间内容高度从原先的 246 至 362 pt 变化恢复为恒定 246 pt。复测慢推、快推、下拉、重进页面及长列表底部备注输入。
- 默认 28 项、Gallery 95 项测试通过。示例配置、格式、full、示例包、工作区和移动端严格 Clippy、打包清单、Android arm64 和 iOS 模拟器 Debug 构建通过。未测实体机和 iOS 15 运行时。

## 2026-12-25 移动端主题、滚动条和菜单回弹

- iOS 原生 Wheel 的取消和完成按钮跟随主色，原生 Select Sheet 与 Wheel 使用系统外圆角。Basic 选择面板仅将滚动条向内移 5 pt。NativeList 的选择按钮继承列表主色，单独改变选值时原地更新按钮和菜单。
- Android Gallery 的滚动条避让标题栏，Android 10 及以上根据应用明暗模式调整滑块颜色，旧版保留系统颜色。Basic NativeList 直接对点击层的背景色做动画。分区 NativeSheet 的抓手和内容共用页面底色，Select Dialog 的标题和列表共用窗口底色。NativeDialog 示例增加点背景取消的对照。
- Android Basic Dropdown 恢复系统纵向边缘反馈。API 35 模拟器对照验证，仅开启回弹时外层滚动容器仍接收边缘位移。关闭菜单内层的嵌套滚动后能看到拉伸和复位，长菜单可滚到末项。
- iPhone 17 Pro 模拟器（iOS 26.4.1）复现并修复切换主题后触发器残留旧色，复测连续切换、拖动和三种选择面板。Android API 35 模拟器复测明暗滚动条、分区面板、选择对话框、背景取消和深色列表轻点反馈。修改前未稳定复现 iOS 拖动争抢和 Android 随机浅色行，这两项仍需真机复验。未测 iOS 15 运行时。
- 默认测试 28 项、Gallery 95 项通过。示例配置、格式、full、示例包、工作区与移动端严格 Clippy、打包清单、Android arm64 和 iOS 模拟器 Debug 构建通过。

## 2026-12-25 浮层定位、Stack Sheet 和触感复测

- Android Gallery 详情页把顶部避让计入内容布局。API 35 模拟器复现并复测 Popover、HoverCard、Dropdown 和滚动后的多选菜单。Stack Sheet 两页都使用应用主题背景。单选和多选 ToggleGroup 各点按一次，系统各记录一次 TOUCH。
- Stack 示例移除循环测量，保留 85% 档位。iPhone 17 Pro 模拟器（iOS 26.4.1）上首页、进入详情和返回后抓手位置一致。Basic Dropdown 恢复纵向回弹，横拖无横向位移。普通与静默标签均能切换原生开关，禁用标签不响应。未验证真机震感和 iOS 15 运行时。
- 默认测试 28 项、Gallery 94 项通过。示例配置、格式、full、示例包、工作区与移动端严格 Clippy、打包清单、Android arm64 和 iOS 模拟器 Debug 构建通过。使用 e5a0b3e 未打交互补丁的源码和 0.11 兼容清单复跑 Gallery，94 项通过。该测试不判断 Tabs 逐帧闪烁。

## 2026-12-25 Dropdown 定位与旧版 iOS 取色按钮

- 独立 Dropdown 在 iOS 和 Android 默认按触发器居中，桌面和 Web 默认尾部对齐。Basic 收回分隔线的负边距，保留纵向滚动与高度上限。Android 图标、子菜单和分组勾选共用原生 PopupWindow。
- iOS 26 以下 Glass 回退时沿用 Standard 的文字按压动画。iPhone 16 Pro 模拟器（18.1）验证取色取消与完成的按压和颜色回写，iPhone 17 Pro 模拟器（26.4.1）确认玻璃外观。两个版本均验证原生与 Basic 菜单居中和 Basic 横拖后内容位置。
- Android API 35 模拟器验证菜单定位、子菜单切换和回写、返回键、列表选项与纵向滚动到第 40 项。默认 28 项、Gallery 93 项通过。双端 Debug 构建、工作区及移动端严格 Clippy 通过。桌面定位使用 macOS 无界面测试，未测真机和 iOS 15 运行时。

## 2026-12-25 导航栏、NativeSheet 与控件交互

- Android Gallery 的滚动页面启用透明标题栏和滚动背景，目录视口延伸到底部。NativeSheet 接入 NSH Base 多档拖动与档位事件，示例分为多档、百分比、嵌套和导航栈，Stack 支持固定和按内容测量两种高度。
- Checkbox、RadioGroup、Toggle、Tabs 在移动端默认提供选择触感，普通按钮可显式开启。NativeList 单行和多行输入获焦不再触发示例震动。Progress 示例显式启用循环动画。Dialog 和 AlertDialog 默认居中展开。Tabs 统一选择指示器目标，取消标签文字的全属性过渡。重建兼容副本时参见[开发指南](development.md)。
- Android API 35 模拟器验证普通与 Sheet 目录的标题栏、首行和底部，拖动 40% → 60% → 全高、指定 65% 起始档、嵌套与自动高度、Progress 循环。逐帧对照 Tabs 切换，核对三次切换、重复点按、禁用项和输入获焦的触感记录。iPhone 17 Pro 模拟器（iOS 26.4.1）验证系统背景材质、嵌套 FormSheet 与自动高度导航。
- 默认 28 项、Gallery 92 项通过。示例配置、格式、full、示例包、工作区与双移动端严格 Clippy、打包清单、Android arm64 和 iOS 模拟器 Debug 构建通过。未测 iOS 15 运行时或真机震感。

## 2026-12-25 Dropdown 与 NativeList 交互

- 新增 `ui::dropdown()`、`DropdownItem` 和 Gallery 的 `dropdown` 示例。原生扩展 13 项，官方示例 51 项，保留 `dropdown-menu`。NativeList 示例顶部选项复用 Dropdown，行震动开关仅扩展示例的反馈范围。
- Android API 35 模拟器验证主题色复选框、拖动取色标题取消并重新打开、色区与两条滑块独立拖动、完成提交。对照系统触感记录检查开关、输入、操作菜单、普通行和取色行。验证 Basic 和原生子菜单、连续勾选、长按、禁用和滚动至第 40 项。
- iPhone 17 Pro 模拟器（iOS 26.4.1）复现系统菜单附带软键盘，改用 NativeSelect 的原生按钮后复测普通与简洁触发器、子菜单回写及列表选项开关，未再弹出键盘。
- 默认 28 项与 Gallery 89 项测试通过。示例配置、格式、full、示例包、工作区及移动双端严格 Clippy、打包清单、Android arm64 和 iOS 模拟器 Debug 构建通过。Select.m 和 table.m 通过 iOS 15 真机及模拟器目标编译检查。未验证 iOS 15 运行时和真机触感。

## 2026-12-25 Android 操作菜单、单选标题与列表行反馈

- ActionSheet 取消按钮移除常驻底色。Android 原生单选对话框在标题下增加 12 dp 留白，NativeSelect 和 ListRow 支持 `.dialog_title(false)`。NativeList 示例隐藏对话框标题，Select 示例保留标题。
- Android API 35 模拟器验证取消按钮静止、按压和回调，首项选中时的标题间距、无标题选色回写，以及歌单行按下和轻点释放后的整行高亮、独立尾部操作、长按菜单和编辑多选。
- 默认 28 项和 Gallery 86 项测试通过。示例配置、格式、full、示例包、工作区和移动端严格 Clippy、打包清单、Android arm64 和 iOS 模拟器 Debug 构建通过。本轮未复测真机和 iOS 交互。

## 2026-12-25 Select 滚动范围与 NativeList 示例菜单

- UIKit 选择面板显式设置表尾并按实际内容和导航栏高度校正停靠高度，保留长列表滚动和可选大档。共享面板把底部安全区留白移到滚动内容末尾。移动端 Basic 复用可下滑关闭的共享面板，补充搜索、清空和已选项定位。
- NativeList 示例的顶部选项使用分组开关菜单，移动端由系统显示。取色方式移到外观与同步分组，末行增删移到底栏。
- iPhone 17 Pro 模拟器（iOS 26.4.1）验证有无标题的短列表、半屏上拉展开、共享列表底部选值、Basic 下滑关闭、搜索和清除、选中末项定位、原生选项菜单横拖后重开、取色菜单及末行增删。
- 默认 27 项和 Gallery 84 项测试通过，示例配置、格式、full、示例包、工作区和移动端严格 Clippy、打包清单、iOS 模拟器和 Android arm64 Debug 构建通过。Select.m 通过 iOS 15 模拟器及真机目标编译检查。本轮未验证 iOS 15 运行时、Android 设备交互及实体机手势。

## 2026-12-25 NativeList 菜单、Select 触发器与自适应面板

- NativeList 增加可着色字符图标、独立尾部操作菜单、Android 单选对话框及分组菜单箭头开关。下拉刷新跟随主色。Android 未进入导航栈的轻点在释放后保留短暂反馈。
- Select 示例按色点、简单选择、分组和表单状态组织。共享 Sheet 和 iOS 16 以上原生 Sheet 默认按内容收紧并限高约半屏，可隐藏标题和分组名。iOS 可选额外大档，iOS 15 从系统中档开始。
- Android API 35 模拟器验证歌单正文与尾部操作分开响应、Dialog 选色回写、主题色刷新、原生菜单、短列表与分组面板。录屏复查分区行高亮、短面板下滑退出。iPhone 17 Pro 模拟器（iOS 26.4.1）验证原生歌单菜单、原生和 Basic 主题色刷新、长短面板、分组标题显隐、260 pt 上限和拖到大档。
- 默认测试 26 项和 Gallery 测试 83 项通过。示例配置、格式、full、示例包、工作区及移动端严格 Clippy、发布清单、Android arm64 和 iOS 模拟器 Debug 构建通过。未覆盖 iOS 15 运行时和 Android 真机手势。

## 2026-12-25 共享控件触感、Android 按钮与 NativeSheet

- 移动端共享 Switch、Slider 默认使用系统选择触感，可分别关闭。共享滑块按变化分档，同一次拖动在组件侧间隔至少 50 毫秒。Android 原生 Button 使用主题色胶囊与圆角水波纹。
- 主题等分区和 NativeList 取色面板改用受控显隐，退出动画结束后卸载内容。Android 的 NativeSheet 通过 `sheet_page_back` 优先处理内部页面返回，遮罩和下滑仍关闭面板。
- Android API 35 模拟器录屏检查主题分区的关闭按钮、遮罩、下滑和取色面板取消、确认、重开。验证系统返回先退二级页面再关闭面板、按钮按压和系统触感日志。实体设备震感与 iOS 运行时未复测。
- 默认测试 24 项、Gallery 测试 81 项通过。示例配置、格式、full、示例包、工作区及移动端严格 Clippy、发布清单、Android arm64 和 iOS 模拟器 Debug 构建通过。

## 2026-12-24 Android 原生开关触感

- 独立开关、标签和 NativeList 行内原生开关切换时默认使用系统选择触感。列表沿用 `switch_haptics` 设置，受控值回写不重复触发。实体设备震感待验收。

## 2026-12-24 Android 原生交互与移动端取色、滑块

- Android Basic 导航按返回位移清除背景。独立原生 Select 默认居中，行尾菜单保持尾端对齐。原生选择器与行菜单补齐水波纹遮罩。Switch 轨道随滑块位置变色。新增 `show_native_dialog`，普通弹窗使用圆角按压反馈，操作菜单纵向排列。
- NativeList 取色默认移动端 Sheet，桌面和显式浮窗沿尾端展开。系统滑块按数值跨档提供触感，支持关闭和自定义档距。Android 保留 SeekBar。
- Android API 35 模拟器录屏检查返回和开关拖动，截图检查菜单按住状态、弹窗按钮、ActionSheet 排列及操作 ID。Android 与 iPhone 17 Pro 模拟器（iOS 26.4.1）验证 Basic 取色 Sheet、浮窗右对齐、两种系统滑块和快捷更新。未验证实体设备触感、厂商系统差异和 iOS 15 运行时。
- 默认测试 23 项，Gallery 测试 78 项。检查包括示例配置、格式、full、示例包、工作区与两端严格 Clippy、发布清单、Android arm64 和 iOS 模拟器 Debug 构建。

## 2026-12-24 Android Basic 列表与跨平台选择器

- Android 导航行合并按压和导航选中背景，行菜单按整行居中，输入行标题支持长按。标题栏使用应用主题，Basic 行首图标使用主色。示例编辑操作与列表取色面板只在 iOS 使用系统按钮。
- Android 开关提供 Capsule 和 Compact。单选菜单用主色背景标记，保留禁用项。Select 和列表支持按值设置色点，新增 CustomSheet 和下拉定位配置。GlassEffect 增加「键盘」示例。
- Android API 35 模拟器录屏检查导航高亮，验证两种行菜单、输入行长按、排序、取色按钮、开关外观、分组单选、Dialog 与键盘工具栏。iPhone 17 Pro 模拟器（iOS 26.4.1）验证主题色菜单、分组 Sheet、滚轮、共享选择器及工具栏显隐。
- 默认测试 21 项、Gallery 测试 75 项。检查包括示例配置、格式、full、示例包、工作区与两端严格 Clippy、发布清单、Android arm64 和 iOS 模拟器 Debug 构建。尚未覆盖真机、其他 Android 厂商系统及 iOS 15 运行时。

## 2026-12-24 NativeList 示例 Tabs 与 Basic 编辑高亮

- iOS 示例用小号 Tabs 切换「原生 / Basic」，编辑时仍在同一位置显示「全选 / 取消全选」。
- Basic 编辑模式按行 ID 同步更新整行背景、勾选标记和无障碍选中状态。相邻选中行的底色覆盖分割线两端留白，保留分组圆角。选择变化无需重建列表。
- iPhone 17 Pro 模拟器（iOS 26.4.1）验证双向切换、浅色及深色连选、取消单行、全选 14 项、取消全选和带选择退出编辑。禁用和不可选行保持原底色。
- 默认 20 项、Gallery 73 项、示例配置、格式、full、示例包、发布清单、工作区与移动端严格 Clippy、iOS 模拟器 Debug 构建通过。未覆盖 Android 交互、iOS 15 运行时及真机。

## 2026-12-24 升级 NSH 0.11.0

- 主库和 Gallery 的 NSH 依赖统一到 0.11.0。官方 `nsh-platform-ios` 已包含 [#6855 的修复](https://github.com/longbridge/nsh/issues/6855)，移除了临时 Git 补丁。工作区、CLI 描述工程及两端入口均只解析到一套来自 crates.io 的 NSH 框架包。
- `nsh-longbridge` 上游仍依赖 NSH 0.10。当时暂用原锁定提交的源码，只调整构建清单，保留原组件和图标。工作区外的路径依赖示例编译通过，发布到 crates.io 前需换回支持 0.11 的正式依赖。
- 默认 20 项、Gallery 73 项、示例配置和格式检查通过。`full`、示例应用、iOS 真机目标编译检查、工作区与移动端严格 Clippy、发布文件清单检查均通过。
- `nsh-build` 在 CLI 0.11.0 下通过两端预检与自有工程 Debug 构建。iOS 模拟器 arm64 产物最低版本为 15.0，Android arm64-v8a APK 含原生库和 NSH 资源。未安装到设备，未复测 iOS 18 真机侧滑返回。

## 2026-12-22 NativeList Basic 快速点击与分割线留白

- 普通操作、带对勾的操作、Wheel 和取色行沿用开关行的轻点反馈，保持 65 毫秒后用 160 毫秒淡出。切换对勾按行 ID 局部更新。导航、编辑、输入、Picker 和 Dropdown 保留原交互。
- Basic 新增 `NativeListOptions::separator_inset_left` 与 `separator_inset_right`，默认左端与上一行标题对齐，右侧留 16 pt。Gallery 新增「分割线右侧贴边」。使用主题次要文字色的 30% 不透明度，按屏幕倍率将 0.5 pt 取整到至少一个物理像素。
- iPhone 17 Pro 模拟器（iOS 26.4.1）对照原生列表，检查浅色、深色及右侧贴边，自动备份四条分割线均为 2 个物理像素。录屏确认切换及重复点击备份项、动态行、原生与 Basic 选择器的 Wheel 正文和右侧触发器、浮窗与 Sheet 取色行均有轻点反馈。长按备份行可正常打开整行菜单。
- 默认 20 项、Gallery 73 项通过。示例配置、格式、full、示例包、工作区及移动端严格 Clippy、发布清单和双端 Debug 构建通过。Select.m 通过 iOS 15 模拟器与真机目标编译。未覆盖 iOS 15 运行时、Android 交互与真机。

## 2026-12-22 NativeList Basic 行反馈与整行预览

- iOS Basic 在系统确认返回且详情页移出约 80% 后隐藏导航行背景，仍由宿主在返回完成时清空 `opened`。长按正文使用真实整行预览，右侧选择器和输入区保留自身手势。Basic 开关行确认点击后保持高亮 65 毫秒，再用 160 毫秒淡出。分割线统一为一个物理像素。
- iPhone 17 Pro 模拟器（iOS 26.4.1）录屏验证侧滑取消、再次侧滑返回、返回按钮、快速点按开关行与直接拨动开关。确认别名、备注、选择器和取色行预览及菜单操作，自动备份四条线由 1、2、1、2 像素变为全部 1 像素。
- 默认 20 项、Gallery 71 项通过，示例配置、格式、full、示例包、工作区与移动端严格 Clippy、发布清单和双端 Debug 构建通过。basic.m 通过 iOS 15 模拟器与真机目标编译。未覆盖 iOS 15 运行时、Android 交互和真机。

## 2026-12-22 NativeList 选择器手势与 Basic 对齐

- 选择行轻点整行打开选项，长按右侧触发器展开，长按正文保留显式配置的行菜单。Basic 下拉菜单打开时仅当前行变淡。编辑前后保留输入行高度，普通单选对勾增大至 22 pt。NativeSelect 与 Gallery 的标准选择器示例支持长按。
- iPhone 17 Pro 模拟器（iOS 26.4.1）通过触摸验证 Basic 和 UIKit 的行菜单与选择器分区、滚轮、Basic 排序、选值与取消、编辑前后对齐和自动备份对勾。关闭优先原生控件后检查了长按和滑动。独立 Auto、Wheel、Sheet 和标准 Select 示例在松手前展开，禁用的 NativeSelect 无响应。
- 默认 20 项和 Gallery 69 项测试通过，示例配置、格式、full、示例包、工作区与移动端严格 Clippy、发布清单和双端 Debug 构建通过。列表和选择器 Objective-C 源码通过 iOS 15 模拟器与真机目标编译。未验证 iOS 15 运行时、Android 触摸或实体设备。

## 2026-12-22 Basic 行菜单、Select 与玻璃搜索栏

- Basic 的整行轻点从右侧配件展开选择器。独立 NativeSelect 的 iOS 默认下拉使用右对齐的 UIKit 文本按钮。移动端 Basic 默认用 NSH 的系统上下文菜单，关闭「优先原生控件」可回退。编辑或禁用时移除下拉刷新监听。
- iPhone 17 Pro 模拟器（iOS 26.4.1）确认主题、同步操作、排序和独立 Auto 菜单靠右展开，取消与选值后文字恢复。当时长按选择行只打开系统行菜单，本轮已按触摸区域拆分。别名标题与输入区分别显示行操作和文本编辑菜单。编辑或禁用下拉无刷新图标，退出编辑后可再次刷新。GlassEffect 的「搜索」可随键盘升降，按搜索键收起后保留文字。
- 默认 18 项和 Gallery 65 项通过。示例配置、格式、full、示例包、工作区和双移动端严格 Clippy、发布清单、两端 Debug 构建通过。Select.m 通过 iOS 15 模拟器和真机目标编译。Android 本轮只验证构建和模拟环境下的菜单挂载。未覆盖实体设备、iOS 15 运行时及自定义 trigger 的动画。

## 2026-12-22 NativeList Basic 布局与 Android 导航

- Basic 列表改用 NSH Item 分组排版，按 `opened` 保持导航高亮。移动端默认使用原生开关、选择器和分组菜单，可从「选项 → 优先原生控件」切换。取色方式独立设置。Android Gallery 由导航栏正常占位。
- Android 15 模拟器复现旧版标题遮挡首行，修改后从「组件示例」进入 NativeList、系统返回和再次进入通过。iPhone 17 Pro 模拟器（iOS 26.4.1）确认侧滑中保留导航高亮，取消后再次侧滑仍在原行，完成返回或按返回按钮后清除。两端均检查了开关、原生选择菜单与长按行菜单分离、切换 Basic 控件后保留选值。
- 默认 18 项、Gallery 63 项测试通过。示例配置、格式、full、示例包、工作区和移动端目标严格 Clippy、发布清单及两端 Gallery Debug 构建通过。列表与选择器 Objective-C 源码通过 iOS 15.0 模拟器和真机目标编译。未覆盖 iOS 15 运行时或实体设备。

## 2026-12-21 NativeList 输入行键盘避让

- iOS 原生列表根据键盘与列表的重叠区域调整底部滚动空间。单行和多行输入获焦或键盘升高时，按需滚动到当前行，拖动收起时不强制回滚。
- 在 Gallery 将「工作区备注」滚动到列表下部，点按右侧输入区。iPhone 17 Pro（iOS 26.4.1）模拟器修复前整行被遮住，修复后圆角分组和通栏都能显示完整输入行。输入两行、下拖收键盘、切换顶部两个输入框和按完成收键盘通过。iPhone 15 Pro（iOS 17.5）模拟器确认备注行位于中文候选栏上方，点空白可收起键盘。
- 默认 18 项、Gallery 61 项测试通过，格式、示例配置、full、示例包、严格 Clippy、iOS 模拟器 Clippy 及 Gallery Debug 构建通过。列表源码通过最低 iOS 15.0 的模拟器与真机目标编译，未在 iOS 15 运行时或真机上验证。

## 2026-12-21 NativeList 快速点按、输入行和刷新图标

- iOS 原生列表沿用默认触摸延迟。普通行确认点按后，在发送事件的同时保留系统选中态 65 毫秒，再由 UIKit 淡出。iPhone 17 Pro 模拟器（iOS 26.4.1）录屏确认自动同步、自动备份行在 50、80、240 毫秒点按下均有反馈，从自动同步行直接起手滚动未见高亮。
- 输入行只变更文本时原地同步，避免重载打断菜单预览收起。录屏确认「清空名称」「恢复默认名称」期间别名行持续可见。手动输入的内容同步到两行，进入详情再侧滑返回后仍保留。
- 重新挂载 UIRefreshControl 时将其移到列表前层。依次在初始状态、编辑中、退出编辑、再次进入并退出编辑后下拉，刷新次数为 1、1、2、3，仅编辑时无指示器。跨组单指拖选、反向取消和双指拖选的选中数为 5、0、5。
- 默认测试 18 项、Gallery 测试 61 项、格式、示例配置、full、示例包、严格 Clippy、iOS 模拟器 Clippy 和 Gallery Debug 构建通过。列表原生源码通过 iOS 15.0 模拟器与真机目标编译。本轮未在旧版 iOS 或真机上验证交互。

## 2026-12-21 NativeList 触摸延迟和下拉刷新

- 新增 `native_list_with_options` 和 `NativeListOptions`。原入口保留默认行为。iOS 示例「选项 → 延迟触摸反馈」默认开启，关闭后原生和共享列表使用 `delaysContentTouches = false`。
- iPhone 17 Pro 模拟器（iOS 26.4.1）对自动同步行和自动备份行录屏抽样。默认 50、80 毫秒点按未见灰底，240 毫秒可见。关闭延迟后三档均可见，仍使用 UIKit 淡出。工作区名称保留无行菜单对照，别名标题长按可恢复或清空名称。
- 原生列表用 UIRefreshControl，共享列表接入 NSH Scroll。模拟器录屏确认两种模式均显示刷新指示器，异步任务结束后收起并回到顶部。示例用 1.2 秒模拟加载并显示次数。原生编辑时下拉未触发刷新。无头测试覆盖短拉、任务期间重复下拉和完成后重新刷新。
- 默认测试 18 项、Gallery 测试 61 项、示例配置、格式、full、示例包、严格 Clippy、iOS 模拟器 Clippy、Gallery Debug 构建通过。列表源码通过最低 iOS 15.0 的模拟器和真机目标编译。本轮未在旧版 iOS、真机或 Android 设备验证。

## 2026-12-21 NativeList 迁移至 UICollectionView List

- iOS 原生列表使用 UICollectionViewDiffableDataSource 和系统多选配件，保留 Rust 接口与共享列表。按行 ID 同步选择，拖选由 UIKit 处理。通栏标题吸顶，页脚随内容滚动，避免多组说明重叠。
- iPhone 15 Pro（iOS 17.5）与 iPhone 17 Pro（iOS 26.4.1）模拟器均在 Gallery 编辑模式从「成员」拖至「同步频率」，单指和双指均跨组选中 5 项，跳过不可选和禁用行。单指反向取消至 0 项，全选 14 项，取消全选清零。两版均检查通栏布局。
- iOS 26.4.1 另验证通栏跨组拖选、排序、侧滑取消后再返回、单行输入点空白收键盘、开关两种点按、备份勾选、菜单及滚轮和取色 Sheet 的打开。修正输入框和色块宽度、多行输入最小行高。
- 最低版本维持 iOS 15.0。使用 SDK 27.0 以真机和模拟器目标分别编译列表源码并严格检查 API 可用性，Gallery Debug 模拟器构建的最低版本为 15.0。未在 iOS 15 运行时或真机验证手势。默认测试 18 项、Gallery 测试 60 项通过，示例配置、格式、full、示例包、严格 Clippy、iOS 模拟器 Clippy、发布清单及差异检查通过。

## 2026-12-21 iOS 按钮按压反馈与分组拖选对照

- 可用的 `Standard` 按钮由 UIKit 跟踪高亮，按下时透明度为 0.2，松开后用 0.42 秒恢复。其他样式和禁用态保留 UIKit 配置。
- `ui::ScrollTouchExt` 为 `scroll()` 提供 `.delays_content_touches(bool 或响应式绑定)`。未设置时保留原行为。iOS Gallery 的 Button 页面底部增加默认开启的开关。
- iPhone 17 Pro 模拟器（iOS 26.4.1）验证 Gallery 的 80 毫秒点按、长按、连点、拖出、禁用和重新进入。关闭延迟后短按出现高亮，重新开启后恢复默认。向左移出约 37 pt 松手仍触发，向上远离后取消。事件仍由 UIButton 判断。
- 独立 UIKit 分组列表对照中，UITableView 的 plain、grouped、insetGrouped 拖选停留在起始分组。UICollectionView 的 insetGrouped 列表使用系统多选配件，可单指或双指跨组拖选，单指反向选择和取消也通过。对照时 NativeList 使用 UITableView，未引入自定义手势。
- 默认测试 17 项、Gallery 测试 59 项通过。示例配置、格式、full、示例包、严格 Clippy、iOS 模拟器构建、发布清单与差异检查通过。本轮未在真机或旧版 iOS 验证。

## 2026-12-21 NativeList 第四轮 iOS 验收

- Gallery 普通模式下，除「工作区名称」外的可用行都提供长按或右键菜单。恢复默认名称和清空名称移到「别名」标题，输入区保留文本编辑菜单。Picker 和 Dropdown 配置行菜单后区分短按与长按。iOS 17.4 起短按使用按钮菜单，更早版本回退系统操作表。
- 修复 iOS 26 列表回写相同 `onTintColor` 打断 UISwitch 玻璃动画的问题。修改 `switch_haptics` 不再重载行。iOS 开关行点按使用一次轻触反馈，直接拨动仍由系统处理。独立原生开关按系统宽度预留空间，与标签间隔 12 pt。
- iOS 18.1 和 26.4.1 模拟器均验证 Picker 和 Dropdown 的短按与长按、关闭行震动后保持位置、点行与拨开关切换、标签间距。iOS 26.4.1 另对比修复前后录屏，并检查名称、别名、备注、取色、滚轮、开关与动态行菜单。未在真机验证震感，未实测 iOS 17.4 之前的操作表和 Android 设备交互。
- 默认测试 16 项、Gallery 测试 58 项通过。格式、示例配置、full、示例包、严格 Clippy、iOS 模拟器与 Android 目标编译、发布文件清单及差异检查通过。

## 2026-12-21 NativeList 第三轮 iOS 验收

- Gallery 为「工作区名称」增加恢复默认名称和清空名称的行菜单。编辑工具栏可全选和取消全选，排除禁用和不可选行。Switch 行默认提供触觉反馈，可通过 `switch_haptics(false)` 或示例的「开关行震动」关闭。直接拨动 UISwitch 的触感由系统控制。
- Picker 和新增的 Dropdown 都支持点按整行，菜单打开时标题透明度降至 60%。Dropdown 仅发送操作事件。新增 Wheel 行，iOS 两种列表与独立 Select 共用原生滚轮，iOS 16 起默认高度 264 pt，其他平台的列表回退单选菜单。
- 取色 Sheet 增加原色与新色预览、亮度滑块、居中标题和取消及完成按钮。iOS 26 使用 Glass，旧版回退文字按钮。仅完成时提交修改，浮窗继续即时回传。
- iOS 18.1 和 26.4.1 模拟器均验证长按输入行标题、全选 14 项与反选、从标题打开两个菜单、滚轮及取色弹层。iOS 26.4.1 另验证共享列表的两类菜单、滚轮和开关，以及原生取色拖动、取消与提交。iOS 18.1 另核对独立 Select 的低位滚轮和普通 Sheet 高度。未在真机验证震感，未在 Android 设备上交互测试。
- 默认测试 16 项、Gallery 测试 58 项通过。格式、示例配置、full、示例包、严格 Clippy、iOS 模拟器与 Android 目标编译、发布文件清单及差异检查通过。

## 2026-12-21 NativeList 第二轮 iOS 验收

- 原生列表改用 UITableView 编辑多选，支持从选择圈单指连续拖选和取消。示例的编辑和完成使用系统按钮。两种列表在编辑时均禁用分组标题菜单，并拒绝过期事件。
- 单行输入按完成或点列表空白收键盘，多行保留换行。输入和 Picker 行默认不继承长按菜单，仍可显式设置行菜单。原生表格不再高亮这些表单行，多行输入背景透明。
- 勾选、开关和颜色配件在原单元格更新。iOS 26.4.1 模拟器录屏抽样显示，轻点自动备份、自动同步行和动态行后，灰底均在约 0.4 秒内淡出。导航行继续跟随返回转场。
- 新增 `ListModel::color_presentation`，支持 `Auto`、`Sheet` 和 `Popover`。示例通过「选项 → 取色方式」切换。iOS 26.4.1 模拟器验证两种列表的两种弹层，录屏确认色区纵向拖动时 Sheet 保持原位，顶部抓手仍可下拉关闭。
- 通过 nsh-build 构建 Gallery Debug。iPhone 16 Pro（iOS 18.1）与 iPhone 17 Pro（iOS 26.4.1）模拟器均验证原生列表的单行键盘、编辑禁用排序、单指拖选 3 项并反向取消、导航进入和点按返回、Sheet 拖动取色及浮窗选择预设。两版取色前后颜色行位置均未变化。
- 默认测试 15 项、gallery 测试 56 项通过。格式、示例配置、full、示例包、严格 Clippy、iOS 模拟器与 Android 目标编译、发布文件清单及差异检查通过。本轮未在 iOS 真机或 Android 设备上验证。

## 2026-12-21 NativeList 第一轮 iOS 验收

- Gallery 将原生与共享模式切换、编辑和选项放在一行。底部显示当前状态、已选数量或最近动作，并避开底部安全区。普通目录和 Sheet 目录将工作区详情推入当前导航栈，单独调用 `gallery::page("native-list")` 时自带导航栈。
- 新增 `ListSection::header_menu` 和 `ListAction::HeaderMenu`，支持由分组 ID 定位的标题尾部单选菜单。工作区示例按稳定行 ID 调整顺序。原有 `.menu()` 仍控制行长按菜单。原生表头暂不承载任意 NSH 子树。使用结构体字面量创建 `ListSection` 或穷举匹配 `ListAction` 的调用方需补上新增字段或分支。
- 修正 iOS 编辑多选时把布尔值序列化为数字的问题。iPhone 17 Pro 模拟器（iOS 26.4.1）验证了禁用和恢复排序菜单、通栏切换及选中两行后取消一行，计数依次为 1、2、1。
- Gallery Debug 通过 `nsh-build` 构建。iPhone 16 Pro（iOS 18.1）和 iPhone 17 Pro（iOS 26.4.1）模拟器均验证了排序后打开成员、点按返回保留顺序、详情单导航栏、侧滑取消与完成。iOS 18.1 使用 XCTest 拖动复测，另验证了半屏 Sheet 内从详情逐级退回列表和目录。两版录屏抽查未见原先的双栏和转场末尾下跳。
- 默认测试 14 项、gallery 测试 55 项通过。格式、示例配置、full、示例包、严格 Clippy、iOS 模拟器与 Android 目标编译检查通过。本轮未在 iOS 18 / 27 真机或 Android 设备上验证，其他 NativeList 场景待后续验收。

## 2026-12-20 主题配色、默认圆角与移动端纯 Rust 启动外观同步

- **组件示例分组重构**：将 63 项组件示例整理为两组并按字母排序（「原生扩展与自定义组件」12 项与「NSH 官方组件」51 项），补充单元测试校验。
- **主题派生与原生按钮染色**：
  - 修复 `theme::from_seed()` 中 `Hsla::mix_oklab` 权重方向反置导致的彩色种子退化问题，使全部 9 套预设色与自定义色正常驱动 `nsh-longbridge` 与扩展组件。
  - 修复 iOS 原生 `system_button`（含 iOS 26 `Glass` / `ProminentGlass`）文字与 SF Symbol 图标主色染色，并为 `nav_page()` 统一设置导航栏主色。
  - 将组件库默认基础圆角设为 `22pt`（`theme::DEFAULT_RADIUS`、`theme::default_overrides()`、`theme::default_tokens()`），在示例主题页提供「全局圆角」切换与本地主题持久化（`gallery::home_with_persisted_theme()`）。
- **纯 Rust 移动端启动外观同步与跨平台根窗口**：
  - 在 `nsh_components::theme` 新增 `LaunchAppearanceOptions`、`install_launch_appearance()`、`set_appearance()` 与 `sync_launch_appearance()`：
    - iOS 通过 `build.rs` 静态编译 `src/theme/launch.m`（仅依赖 `UIKit` / `Foundation`，零额外框架链接），在 `UIApplication::main` 前注册首帧 `UIWindow` 外观预应用与 `Library/SplashBoard/Snapshots` 静态启动快照覆写，示例 `main.swift` 保持原始 4 行入口。
    - Android 12+（API 31+）通过纯 Rust JNI（`nsh_platform_android::with_env` + `ndk_context`）调用官方 `UiModeManager.setApplicationNightMode`，系统级持久化单应用夜间模式。
  - 在 `nsh_components::ui` 新增跨平台根窗口辅助函数 `app_window()`：桌面端使用 `desktop::window()`，移动端直接渲染内容视图，避免透明外层包装导致 iOS `UIWindow` 在旋转/转场时露白底。
  - 示例宿主 `examples/gallery` 简写显示名为 `nsh-comp`（Debug 为 `nsh-comp-dev`），并补齐自身静态启动屏底色配置（iOS `LaunchBackground.colorset` + `Info.plist`、Android `values`/`values-night/nsh_launch.xml`）。

## 2026-12-19 升级 NSH 0.10.1 并重构为 `nsh-longbridge` 薄封装

- **底座升级与薄封装重构**：依赖升级至 `nsh-core`/`nsh-base`/`nsh-platform-*` 0.10.1（本机 CLI `nsh 0.10.1 (b799cb0)`），引入 `nsh-longbridge`（锁定 `e5a0b3eb`）作为标准样式与动效底座，通过 `nsh_components::longbridge` 与 `nsh_components::ui` 完整重导出全部 56 个标准组件（包含原有 50 项未覆盖的 `DataTable`、`Command`、`Tree`、`Calendar`、`DatePicker`、`Combobox`、`FileUpload`、`NumberInput`、`TimeField`、`DescriptionList`、`Empty`、`FilterChip`、`HoverCard`、`Kbd`、`Pagination`、`SelectionBar`、`Shimmer`、`Stepper`、`Table`、`ButtonGroup` 等）。
- **精简并增强自有原生与扩展能力**：
  - 删除已由 `nsh-longbridge` 或 NSH 0.10 原生覆盖的重复实现（`close-button`、`tag-group`、`text`、`surface`、`pressable-feedback`、`scroll-shadow`、`input-otp`、`menubar`），净精简代码超过 4,400 行。
  - 保留并精炼 6 项专属能力：`NativeList`（新增 `ListKind::Color` / `ListRow::color` / `ListAction::Color` 与 `ColorPicker` 联动，iOS `table.m` 新增色点与 Hex 右侧配件，修复输入框硬编码宽度）、`NativeDialog`、`GlassEffect`、`ColorPicker`（改用 `nsh-longbridge` 令牌并移除 144-View 色环 hack）、`Link`、`SearchField`（`InputGroup` 预设函数）。
  - 保留移动端原生扩展：`system_button`（含 iOS 26 `Glass` / `ProminentGlass`）、`system_switch`、`system_slider`、`native_select`（修复 `Select.m` `UITableViewCell` 复用，桌面端自动回退 `nsh-longbridge::Select`）、独立 `NativeSheet` / `native_sheet()`（iOS 原生 `PageSheet`/`FormSheet`，非 iOS 平台自动回退通用 `nsh-longbridge::Sheet`），并保留原生 Toast 扩展口子（`ui::native_toast_banner` / `nsh-components/toast`）供后续对标 Burnt，自绘 Toast 完全改用 `nsh-longbridge::Toaster`。
- **Gallery 重构（63 项）**：对标 `rn-ui-kit` 调试首页结构，提供「组件示例 / 组件总览 / 关于 / 主题切换 / 分区嵌套 NativeSheet / 以 NativeSheet 打开调试首页」，全部使用原生 `nav_stack` + `NativeList` + 顶部滚动边缘透明导航栏 + 全局 `ui::toaster()`。
- **本轮验证结果**：
  - 工作区配置与格式：`python3 examples/check.py`（2 项通过）、`cargo fmt --all --check` 通过、`nsh-build --project-root examples/gallery doctor` 通过（识别 NSH 0.10.1 与两端模板 3 / 协议 2）。
  - 单元与 Headless 集成测试：默认特性 10 项测试全部通过；开启 `gallery` 共 47 项测试全部通过（覆盖 63 项路由、桌面 `nav_stack` 与 `NativeSheet` 跨平台回退/iOS 原生通道、主题对比度、`NativeList` 推入/拒绝/编辑/`ColorPicker` 行联动、表单/弹层/菜单/原生弹窗请求等）。
  - 编译与静态分析：`--features full`、`nsh-components-example`、全工作区严格 `clippy --all-targets --all-features -- -D warnings`、iOS 模拟器目标（`aarch64-apple-ios-sim`）与 Android 目标（`aarch64-linux-android`）均零告警通过。
- **iOS 18 交互返回临时补丁与真机核对**：针对 iOS 18.7.8 真机（iPhone 13 Pro）上 `headerLargeTitle` 页面滚动折叠后交互侧滑返回时大标题提前弹出与导航栏失透的问题（已提交上游 [longbridge/nsh#6855](https://github.com/longbridge/nsh/issues/6855)），当时在 `nsh` 的临时补丁仓中基于 `v0.10.1` 维护极简补丁分支 `patch/v0.10.1-ios18-nav`（仅将 `RootView::observe_keyboard` 对 `keyboardLayoutGuide` 的访问限定在 iOS 26+，并保持内部 `nsh-*` 依赖指向 crates.io `0.10.1` 避免重复 crate），根 `Cargo.toml` 通过 `[patch.crates-io]` 引用，且 `nsh-build` 会透传至移动端生成的 `Cargo.toml`。此前同份 `surface.rs` 补丁已在 iPhone 13 Pro（iOS 18.7.8）真机验证修复有效；切换为远程 git 补丁后已验证 `cargo check`（`aarch64-apple-ios-sim` / `aarch64-apple-ios`）、`nsh-build inspect ios`（生成 `Cargo.lock` 中所有 `nsh-*` 零重复且解析至 `#b5c32b9f`）、`python3 examples/check.py`、`cargo fmt --all --check`、默认与 `gallery` 测试、全工作区严格 `clippy` 均通过。
- **组织迁移与标识更新**　本仓库、`nsh-build`、`app-scripts` 与临时 `nsh` 补丁仓当时迁至同一组织，并同步更新了 Gallery 应用标识、受管脚本和 `LICENSE`。
- **未覆盖范围**：切换为远程 git 补丁与新应用标识后本轮未重新向 iOS 真机/模拟器安装运行，亦未在 Android 真机及桌面真实窗口中启动运行态 UI。

---

[首批计划](superpowers/plans/2026-12-17-wave1.md)对应 50 个 key。首版实现与示例已接入，页面可达、交互和视觉对标分别验收。

## 组件分组

[controls](controls.md) · [lists](lists.md) · [inputs](inputs.md) · [choices](choices.md) · [display](display.md) · [layout](layout.md) · [feedback](feedback.md) · [menus](menus.md) · [dialogs](dialogs.md) · [selection](selection.md)

## 首版集成

- iOS 通过 WDA 触摸依次打开 50 页并检查返回入口，另点按 NativeList 的导航行进入详情，点击返回列表后重新出现导航行。WDA 从左边缘横滑到 64 点后仍在详情页，再滑至 399 点后回到列表。另用模拟器录屏以每秒 8 帧抽查，导航行由白变灰，返回转场中逐渐恢复白色。

- 开启 gallery 的 61 项测试通过。全工作区 Clippy 严格检查通过。三种桌面环境采用 Headless，仍需真实窗口检查。
- iOS 模拟器和 Android arm64 Debug 构建、安装、启动成功。Android 真机锁屏，未确认交互。iOS 26.4.1 使用 WDA 16.15.3，设备 4ECC28CC-9EF9-4A24-8C0F-E2660D2EE168，应用 com.luoluoqixi.nshcomponents.example.nshdebug。
- 主色采用 OKLab 混色，测试检查明暗文字对比度及保留宿主扩展令牌。原生色彩、触感、侧滑取消后的选中颜色、读屏和输入法仍需逐项核对。
- NativeList 部分示例以菜单替代选色与滚轮，缺少下拉刷新等场景。玻璃组合未实现融合，按压涟漪从中心开始。具体差异见各组文档。

## 2026-12-17 统一示例入口

仓库只保留 `examples/gallery` 自有工程示例。主库的可嵌入页面仍在 `src/gallery`，默认关闭。迁移后通过工作区配置检查、两端 doctor 和 inspect、iOS arm64 模拟器 Debug 无签名构建及 Android arm64-v8a Debug 构建。两端应用资源中的标识均为 `com.luoluoqixi.nshcomponents.example.nshdebug`。本轮未安装应用或验证真机签名。

## 2026-12-17 自有工程升级

示例应用两端已升级到模板 3、native 协议 2。doctor 和 inspect 均通过。使用共享 Scheme 构建了 arm64 模拟器 Debug 应用，使用 Gradle 离线构建了 arm64-v8a Debug APK。两端均保留 `com.luoluoqixi.nshcomponents.example.nshdebug` 与版本 0.1.0 (1)。本轮未安装应用，未验证签名分发。示例没有触发重定向声明恢复，该场景由 nsh-build 的依赖图测试单独覆盖。

## 2026-12-17 初始自有工程核对

- 对照 rn_ui_kit 8446d11，设计中的 50 个 key 与 catalog.ts 一致，9 个预设名称和颜色与 accent_theme.ts 一致。参考清单只代表覆盖目标。实际页面按分组、状态、操作反馈及平台差异逐页验收。
- 默认库和 gallery 的公开接口测试分别通过 1 项和 2 项。full、自有工程示例、格式和全功能 Clippy 检查通过。主包发布清单为 11 项，包含可选 gallery 源码，排除示例及其平台工程。
- nsh-build 0.1.0 的 doctor 识别两端模板 2、协议 1。iOS 选择器已列出真机和模拟器，选择取消后未向真机安装应用。两端生成的 Rust 入口均含主包注册调用。
- 官方 `nsh build` 生成示例描述成功。Xcode 和 Gradle 通过 nsh-build 的 native 回调完成 Debug 构建。iOS 模拟器、iPhone 均已验证 arm64 无签名链接和应用标识。Android arm64-v8a APK 含 libnsh.so、classes.dex 和匹配应用标识的 assets/nsh/app.json。
- 在 iPhone 15 Pro 模拟器（iOS 18.1）运行上述 Debug 应用，连续触摸两次计数从 0 到 1 再到 2。切换深色外观后背景、文字和按钮同步变化，计数仍为 2。iOS 26.4 临时模拟器首次启动时系统迁移未完成，未验证该版本的运行效果。
- 未覆盖 iPhone 签名及真机运行、Android 交互、桌面交互和 Release。现有首页只验证共享按钮、状态与主题绑定，不代表原生控件已完成。
- 当前示例不需要额外打包字段。官方 metadata、最终链接参数、Android 库与配置合并由 nsh-build 仓库的 `docs/mobile-requirements.md` 跟踪。

## 下一步验收

用最小原生控件证明单依赖接入能传递事件和释放资源，再验证 UIKit 分组列表的导航高亮。检查推入、完整返回、取消侧滑再返回、异步拒绝、滚动复用和 Sheet 内导航。Android 和桌面验证共享分组布局与相同的 Rust 回调。原生分支无法满足行为时记录缺口，保留共享路径供其他页面继续开发。
