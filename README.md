# nsh-components

面向 [NSH](https://github.com/longbridge/nsh) 的跨平台 Rust 组件库，定位为 [nsh-ui](https://github.com/native-shell/nsh-ui) 的薄封装与平台原生扩展层：

- **样式与动效底座**：完整接入 `nsh-ui` 的全部 56 个标准组件（`Button`、`Dialog`、`Sheet`、`Select`、`DataTable`、`Command`、`Tree`、`Toaster`、`ResizablePanelGroup`、`Stepper` 等），沿用其语义令牌、交互动效与设计规范，不重复造轮子。
- **核心原生与扩展能力**：在 `nsh-ui` 之外提供自定义组件、预设和平台原生控件扩展：
  - [`Dropdown`](docs/menus.md) 支持分组、子菜单、勾选和自定义触发器，默认与触发器水平居中。菜单默认弹出方式统一由全局 `ui::menu_defaults()` 按平台控制（iOS、Android、macOS 默认优先原生，Windows、Linux、Web 默认 NSH 共享），并支持全局 API 覆盖或单组件 `.native(true/false)` 覆写。
  - `NativeList`：iOS `UICollectionView List` 分组列表（支持分组标题菜单、导航高亮联动、大标题滚动折叠 `collapsing_leading_title`、**卡片网格模式** `ListCardLayout`、**拖拽排序** `reordering`/`reorderable`、编辑多选、上下文菜单、Switch/Picker/Dropdown/Wheel/Input、行配色与对齐、**ColorPicker 颜色行**及与 `SearchBar` 滚动/点击空白收起联动），Android、桌面及显式选择 Basic 的 iOS 使用 NSH Item 分组列表（同步支持卡片网格、多指浮卡拖拽排序与 Android 返回键退出编辑）。
  - `NativeSheet` 在 iOS 使用系统 PageSheet 或 FormSheet（默认按系统版本提供右上角关闭按钮，可 `.close_button(false)` 关闭或由自定义右侧项让位），其他平台使用 `nsh_base::Sheet`。
  - `TabBar`：跨平台底部导航栏，iOS / iPadOS 26+ 始终常驻单一原生 `UITabBarController`（液态玻璃悬浮胶囊、原生滚动收起 `minimize_on_scroll`、`UISearchTab` 与 `UITabAccessory` 底部附属条），iOS 15~18 使用 `UITabBar`，Android 使用 Material 3，桌面与 Web 回退悬浮胶囊。
  - `SearchBar` & `CollapsibleSearchScroll`：对标 iOS 原生胶囊搜索栏，支持 `Inline` / `HeaderCollapsible`（真实高度无变形折叠 + 半程吸附）/ `FloatingTop` / `FloatingBottom` 四种摆放、`show_cancel_on_focus`、`dismiss_on_outside_tap` 与配色覆盖；并保留基础 `SearchField`（`nsh-ui::InputGroup` 预设）。
  - 移动端原生辅助组件：`FloatingActionButton`（iOS 26+ 默认透明 `Glass` 圆钮，可选 `.glass_prominent(true)`）、`SelectionToolbar`、`KeyboardAvoidingBar`、`NavHeader`（`NavPageExt::tint_header` / `header_auto_hide` / `floating_back_on_legacy`）与 `SafeAreaEdges`。
  - 桌面工作台与媒体布局：`DockArea`（自由拖拽拆屏/停靠工作台，桌面与 iPad 共用）、`SplitView`（iPadOS 原生 `UISplitViewController` 与跨端 2~3 栏）、`TitleBar`、`MenuBar`（Windows/Linux 读全局菜单条）、`Toolbar` 与 `Carousel`（手势/循环轮播）。
  - [`NativeDialog`](docs/dialogs.md) 通过 `ui::show_native_dialog(options)` 展示确认框和操作菜单，支持 iOS `UIAlertController`、Android `AlertDialog`、macOS `NSAlert` 和 Windows 模态 `Task Dialog`。Web 在 `ui::app_window` 中复用共享 AlertDialog，支持单独设置背景点击和 Esc 关闭。
  - `GlassEffect`：`ui::glass_available()` 检测 iOS 和 macOS 26 起的原生液态玻璃，旧版系统降级为主题卡片。
  - `ColorPicker`：基于 `nsh_base::color_picker` 与 `nsh-ui` 主题令牌构建，支持与 `NativeList` 颜色行无缝联动。
  - `Link`：基于 `nsh_base::link()` 的轻量主题超链接。
  - [Tabs](#tabs-与官方-nshtabs) 提供胶囊和下划线两种水平选项卡。
  - [NativeContextMenu](docs/menus.md#nativecontextmenu-上下文菜单) 遵循全局菜单平台默认偏好（macOS 默认系统右键菜单，Windows/Linux/Web 默认 NSH 共享菜单，Windows 可通过全局配置或 `.native(true)` 启用 Win32 系统菜单），手机上长按打开共享面板。
  - 平台原生扩展：`system_button`（含 iOS 和 macOS 26 Glass / ProminentGlass / DestructiveGlass）、`system_switch`、`system_slider`、`native_select`（iOS Dropdown/Wheel/Sheet、Android Dropdown/Dialog、macOS NSMenu，其他桌面平台回退 `nsh-ui::Select`），以及 [原生 Toast](docs/dialogs.md#原生-toast)（`native_toast` / `native_toaster`）。iOS 顶部胶囊可逐条上滑关闭，Android 在窗口底部显示最上层消息。两端短提示独立计时，支持恢复未过期的提示和居中加载提示。

启用 `gallery` 后，通过 `gallery::home()` 挂载基于 NSH 原生 `nav_stack` + `NativeList` 构建的 **74 项**组件目录（24 项原生扩展与自定义组件 + 50 项 NSH 官方组件，含调试首页、组件总览、主题切换与关于页），或用 `gallery::page("native-list")` 单独嵌入单页。独立示例 `gallery::home_with_persisted_theme()` 首次启动或读取旧「默认」主色时使用 `ocean`，保留已保存的预设和自定义颜色。嵌入式 `gallery::home()` 沿用宿主主题。主题支持 9 个预设和自定义 RGB 主色，使用 `theme::from_seed(0x2563eb).over(&base)` 保留宿主其他令牌。完整组件速查与平台避坑见 [Agent 组件使用手册](docs/agent-guide.md)，各平台验证情况见[进度与验收](docs/status.md)。TSX 接口留待 Rust API 稳定后统一设计。

## iOS 按钮与滚动触摸

iOS 上 `ui::system_button` 的 `Standard` 样式使用 UIKit 按钮，按下时变淡，松开时渐显。其他样式和禁用状态保留系统反馈。

默认沿用 iOS 的触摸延迟。若希望快速点按时原生控件更早响应，可在目标滚动容器上关闭延迟。设置支持布尔值和响应式绑定，作用于该容器内的控件。关闭后，从控件上起手拖动时控件可能优先响应。其他平台忽略此选项。

```rust
use nsh_components::{core::prelude::*, ui::{self, ScrollTouchExt}};

fn actions() -> impl IntoElement {
    scroll().delays_content_touches(false).child(
        ui::system_button("完成", ui::SystemButtonStyle::Standard, false, || {}),
    )
}
```

删除等操作可使用 `ui::SystemButtonStyle::DestructiveGlass`。iOS 26 起使用玻璃材质和系统红色，旧版 iOS 使用红色文字或图标。禁用时由 UIKit 调色。

iOS Gallery 的 Button 页面底部可切换「延迟内容触摸」，默认开启。

## 运行示例

[在线体验 Gallery](https://nsh-components.ploytoy.org/) · [Web 部署说明](docs/release.md#gallery-web)

[Gallery 示例应用](examples/gallery/src/lib.rs) 使用自有 Xcode 和 Gradle 工程，通过相对路径依赖主库，启用 `gallery` 和 `full`。可嵌入的[示例页面](src/gallery/mod.rs) 随主库发布，应用及原生工程只保留在仓库内。

准备 Rust nightly、NSH CLI、支持模板 3 和 native 协议 2 的 [nsh-build](https://github.com/ploytoy-org/nsh-build) 及平台 SDK。在仓库根目录检查环境，再选择目标平台运行：

```sh
nsh-build --project-root examples/gallery doctor
nsh-build --project-root examples/gallery dev ios
nsh-build --project-root examples/gallery dev android
nsh-build --project-root examples/gallery dev windows   # 或 macos / linux / web
```

移动端会在列表中选择设备，确认后编译、安装并启动 Debug 应用，按 `q` 取消。iPhone 真机可在 `examples/gallery/platform/ios/Local.xcconfig` 中设置 `DEVELOPMENT_TEAM = 你的团队ID`，该文件由 Git 忽略。各平台签名、桌面与 Web 打包命令见[开发指南](docs/development.md)。

## 在 Rust 应用中使用

假设应用根目录与本仓库目录相邻，在现有 NSH 应用的 `Cargo.toml` 依赖表中添加：

```toml
[dependencies]
nsh-components = { path = "../nsh-components" }
```

通过 `nsh_components::nsh_ui`、`nsh_components::base` 和 `nsh_components::core` 访问上游 API；通过 `nsh_components::ui` 统一使用全部 `nsh-ui` 组件以及本库提供的原生/扩展能力；`theme` 沿用 NSH 的全局/作用域主题设置，无需强制 Provider。

```rust
use nsh_components::{core::prelude::*, theme::theme, ui};

pub fn greeting() -> impl IntoElement {
    view()
        .gap_3()
        .child(text("你好，NSH").text_color(move || theme().primary))
        .child(ui::button().child("开始使用"))
}
```

要嵌入示例首页，给同一依赖加上 `features = ["gallery"]`，然后在已有页面里渲染 `nsh_components::gallery::home()`。

若业务 App 支持应用内独立切换深浅色，且希望移动端冷启动与屏幕旋转不闪白（宿主只需按平台规范保留自身静态启动屏底色配置，无需改动任何 Swift/ObjC/Java/Kotlin 入口代码），可直接调用纯 Rust 启动外观 API 与跨平台根窗口壳：

```rust
use nsh_components::{core::prelude::*, theme, ui};

#[native_module("my-app")]
fn native(registry: &mut Registry) {
    theme::install_launch_appearance(theme::LaunchAppearanceOptions::default());
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    ui::app_window("main", "My App", || {
        // 切换深浅色时调用 `theme::set_appearance(theme::Appearance::Dark)` 即可同步移动端启动外观
        view().flex_1()
    })
}
```

### Windows 组件动画

在 NSH 组件中用 `theme::animations_enabled()` 读取动画偏好，用 `theme::set_animations_enabled(bool)` 设置偏好。Windows 默认开启，独立 Gallery 会保存「主题切换 → 组件动画」的选择。目前这两个接口仅记录偏好，实际动画仍由 NSH 和系统控制。

### 点击触感与弹窗动效

移动端 `ui::checkbox()`、`ui::radio_group()`、`ui::toggle()`、`ui::toggle_group()` 和 `ui::tabs()` 默认在用户改变选择时反馈一次。对应的 `checkbox_with_haptics(false)`、`radio_group_with_haptics(false)`、`toggle_with_haptics(false)`、`toggle_group_with_haptics(false)` 和 `tabs_with_haptics(false)` 可关闭触感。普通按钮默认无震动，使用 `ui::button_with_haptics(true).child("确认")` 开启。以上入口保留原 Builder 和业务回调。

移动端 `ui::toast()` 和 `ui::native_toast()` 仅在成功、警告和错误时默认震动，可用 `.haptics(false)` 关闭该条提示的震动。

自定义控件可在 NSH 事件回调中调用 `nsh_components::haptics::button()`、`selection()`、`impact(...)`、`success()`、`warning()`、`error()`。自定义滑块用 `haptics::slider()` 创建独立的分档与限流记录。详见[手动触感](docs/controls.md#手动触感)。

运行 iOS 15 的 iPhone 6s、6s Plus 和第一代 SE 会尝试使用 [AudioServices 短反馈](docs/controls.md#旧款-iphone-的触感)。iPhone 7、7 Plus 和更新机型沿用系统触感。

Gallery 和 `theme::default_tokens()` 通过 `dialog-from-press = 0` 让 Dialog 和 AlertDialog 从面板中心缩放。在调用方已有的主题令牌中设置 `tokens.set_number("dialog-from-press", 1.0)`，或给局部作用域传入 `theme::ScopeTokens::new().set("dialog-from-press", 1.0)`，可恢复从按下位置展开的效果。

### Tabs 与官方 NshTabs

`ui::tabs()` 用于水平分段切换。标签文字直接切换颜色，选中指示器跟随目标滑动。默认是胶囊样式，在列表上设置 `.variant(ui::TabsVariant::Line)` 可改为下划线。移动端默认开启选择触感，在根组件上设置 `.haptics(false)` 可关闭。

```rust
ui::tabs()
    .default_value("overview")
    .child(
        ui::tabs_list()
            .accessibility_label("项目")
            .child(ui::tabs_trigger().value("overview").child("概览"))
            .child(ui::tabs_trigger().value("activity").child("动态")),
    )
    .child(ui::tabs_content().value("overview").child("项目概览"))
    .child(ui::tabs_content().value("activity").child("最近动态"))
```

受控模式使用 `.value(...)` 和 `.on_change(...)`，显示内容以外部传入值为准。Gallery 的「原生扩展与自定义组件」中可查看 [Tabs 示例](src/gallery/pages/tabs.rs)。

需要纵向布局、溢出菜单或可关闭标签时，使用「NSH 官方组件」中的 [NshTabs](src/gallery/pages/nsh_tabs.rs)。原来依赖官方实现的调用请将根组件和子组件一起改为 `ui::nsh_tabs()`、`ui::nsh_tabs_list()`、`ui::nsh_tabs_trigger()`、`ui::nsh_tabs_content()` 和 `ui::nsh_tabs_close()`，类型使用 `ui::NshTabsVariant` 等。用 `ui::nsh_tabs_with_haptics(false)` 可关闭官方版触感。两套组件可在同一页面独立使用。`nsh_components::nsh_ui` 下的上游名称保持原样。

### NativeSheet 档位

`ui::native_sheet().detents(vec![SheetDetent::Medium, SheetDetent::Large])` 支持拖动切换。iOS 由系统处理，Android 与桌面使用 NSH Base。需要受控时将 `on_detent_change` 收到的档位写回 `detent`。iOS 15 使用系统支持的档位，精确百分比和自定义高度依赖 iOS 16 及以上。

通用 Sheet 默认预留底部安全区。滚动内容已自行避让时，可用 `.edge_to_edge(true)` 将视口扩展到底部。Gallery 的 Android 目录页把安全区留在列表末尾。NativeSheet 示例包含多档、指定起始比例、嵌套和固定 85% 档位的 Stack Sheet。

### NativeList Basic 列表

`native_list(model, true, on_action)` 使用 NSH Item 排版。Basic 列表默认在支持的平台优先使用原生开关，菜单类控件遵循全局 `ui::menu_defaults()`（iOS、Android、macOS 默认优先原生，Windows、Linux、Web 默认 NSH 共享）。可通过 `native_list_with_options` 传入 `NativeListOptions::default().native_controls(false)` 单列表覆盖，或在移动端、macOS 和 Windows 示例中切换「选项 → 优先原生控件」。纯展示行使用 `ListRow::info(...)` 或 `.static_row()`（`ListKind::Static`），不触发点击也不显示悬停/按压高亮。导航行按 `ListModel::opened` 的行 ID 保持高亮，返回时由宿主清空。

Android 的 Basic 行长按菜单按整行居中，行尾选择器仍靠右展开，独立原生 Select 默认居中。系统开关默认使用胶囊样式，可用 `.android_switch_style(ui::AndroidSwitchStyle::Compact)` 切换为紧凑轨道。轨道颜色跟随滑块位置变化。

移动端共享 `ui::switch()` 与 `ui::slider()` 默认提供系统触感，可用 `ui::switch_with_haptics(false)` 和 `ui::slider_with_haptics(ui::SliderHaptics::Off)` 分别关闭。Android 原生按钮使用主题色胶囊和系统水波纹。

`ui::native_sheet()` 通过 `.open(open)` 控制显隐，关闭时保持挂载以播放退出动画。Android 内部导航的非首页可挂载 `ui::sheet_page_back().on_back(pop)`，让系统返回键先退出当前页。详见[面板示例](docs/dialogs.md#sheet)。

移动端 `system_slider` 默认按数值分档提供触感。`system_slider_with_haptics` 支持自定义档距和关闭反馈。将 `native_dialog()` 生成的选项传给 `ui::show_native_dialog(options).await` 可在 Android 使用圆角按压反馈与纵向操作菜单。查看[弹窗](docs/dialogs.md)、[开关与按钮](docs/controls.md)和[列表配置](docs/lists.md)。

### Select 色点和弹出方式

`native_select(items).swatch("ocean", 0x2563eb)` 按选项 ID 添加颜色圆点，列表行使用 `ListRow::swatch`。列表还支持 `glyph`、独立的 `trailing_menu` 和 Android 的 `dialog_picker`，详见[分组列表](docs/lists.md)。Gallery 的「主题切换」和 Select 示例可对照各平台的效果。`SelectMode::CustomSheet` 在所有平台强制使用共享 Sheet。选择面板按内容收紧，默认最高约半屏，可用 `.sheet_title(false)` 隐藏标题。Android 原生单选对话框在 `NativeSelect` 和 `ListRow` 上都可以用 `.dialog_title(false)` 隐藏标题。移动端 `SelectMode::Basic` 使用带抓手的共享面板，支持 `.searchable(true)` 和 `.on_clear(...)`。下拉对齐、宽度和面板高度见[单选组件](docs/selection.md)。

Gallery 的 Android 标题栏通过 `nav_page().header_style_with(...)` 设置背景色、标题色和按钮色，统一读取应用主题的 `background`、`foreground` 和 `primary`。GlassEffect 的「键盘」示例展示[随键盘出现和收起的工具栏](docs/feedback.md)。

### NativeList 分组标题菜单

`ListSection::header_menu` 在标题右侧显示单选菜单。iOS 原生列表使用 UIKit 的 `UIButton` 和 `UIMenu`，Basic 列表在 iOS、Android 和 macOS 默认优先使用原生选择器，关闭原生控件或在其他桌面平台使用 `DropdownMenu`。分组的 `.menu()` 仍用于行长按菜单，两者可以同时设置。

```rust
use nsh_components::ui::{ListRow, ListSection};

let workspace = ListSection::new("workspace", "工作区")
    .header_menu("排序方式", &["默认顺序", "成员优先"], "默认顺序")
    .row(ListRow::new("nav", "导航").navigation())
    .row(ListRow::new("members", "成员").navigation());
```

选择后，`native_list` 的回调收到分组 ID 和 `ListAction::HeaderMenu(选项文本)`。调用方更新该分组的 `header_menu.selected` 和行顺序。行 ID 保持不变，编辑选中状态随行保留。空选项列表隐藏菜单，禁用列表或进入编辑模式时菜单也会禁用。当前支持单选菜单，尚不支持在原生表头嵌入任意 NSH 视图。

### NativeList 下拉刷新与触摸反馈

使用 `native_list_with_options` 传入 `NativeListOptions::default().on_refresh(move || async move { /* 加载并更新模型 */ })`。异步任务完成后自动收起刷新指示器。原有 `native_list` 调用默认关闭下拉刷新。iOS 原生列表默认在确认快速点按后保留短暂高亮。设置 `.delays_content_touches(false)` 可让按下反馈更早出现，起手拖动时也可能高亮。详见[分组列表](docs/lists.md)。

### NativeList 编辑、输入和取色

纯按钮行使用 `.button()`（居中）或 `.button_leading()`（靠起始侧），文字跟随主题色，点击发送 `ListAction::Press`。搜索行使用 `.search(value)`，iOS 原生列表显示 `UISearchTextField`，Basic 使用单行输入。两者均通过 `ListAction::Input` 回写。大标题折叠和 iOS 26 导航按钮着色见[列表导航选项](docs/lists.md#导航与按钮行)。

iOS 原生列表在编辑时使用 UIKit 系统多选。可从选择圈单指拖动，也可双指拖动，跨分组连续选择或取消。调用方按行 ID 处理 `ListAction::Select(bool)` 并更新 `selected`。Basic 列表保留点按多选和方形标记。单行输入按完成收起键盘，多行输入保留换行。普通模式下输入、Picker、Dropdown 和 Wheel 行不继承列表或分组的长按菜单，如需额外操作可在该行显式调用 `.menu(...)`。

示例在编辑时提供「全选 / 取消全选」，只统计可选且未禁用的行。普通模式下，除「工作区名称」外的可用行都支持长按或右键菜单。「别名」标题提供恢复默认名称和清空操作，输入区保留文本编辑菜单。

- `.switch(true)` 默认在点按整行或直接切换 Android 原生开关时提供触觉反馈，可用 `.switch_haptics(false)` 关闭，示例中的「选项 → 行震动」还控制其他可交互行的触感。业务列表保留原有默认行为。iOS 整行点击使用轻触反馈，直接拨动 UISwitch 时由系统反馈，以上旧机型会按行设置补一次短反馈。使用完整 ListRow 结构体字面量时需补充 `switch_haptics` 字段。
- `.picker(&["浅色", "深色"], "浅色")` 和 `.wheel(&["每天", "每周"], "每天")` 都通过 `ListAction::Choose` 通知宿主更新行的 `value`。iOS 原生列表和开启原生控件的 Basic 列表的 Wheel 与独立 `SelectMode::Wheel` 共用原生滚轮，确认才提交。iOS 16 起默认高度 264 pt，旧系统使用中档高度。非 iOS 列表回退单选菜单。
- `.dropdown(&["立即同步", "查看同步记录"]).value("更多")` 用固定文案打开操作菜单，点击只发出 `ListAction::Dropdown`，不保存选择。Picker 和 Dropdown 均可点按整行。穷举匹配需补上新增的 ListKind 和 ListAction 分支。

通过 `ListModel::color_presentation` 选择颜色行的弹出方式。默认 `ListColorPresentation::Auto` 在 iOS 和 Android 使用 Sheet，在桌面使用尾端对齐的浮窗。两种列表均可显式选择 `Sheet` 或 `Popover`。Gallery 在「选项 → 取色方式」中提供切换。Sheet 并排预览原色和新色，点「完成」才发送 `ListAction::Color`，取消或下拉关闭会放弃修改。浮窗即时回传颜色。使用完整结构体字面量的调用方需补上该字段或使用 `..Default::default()`。

```rust
use nsh_components::ui::{ListColorPresentation, ListModel, ListRow, ListSection};

let model = ListModel {
    color_presentation: ListColorPresentation::Popover,
    ..ListModel::default()
}
.section(ListSection::new("appearance", "外观")
    .row(ListRow::new("accent", "强调色").color(0x2563eb)));
```


| Cargo feature | 作用 |
| --- | --- |
| 默认 | 导出全部 `nsh-ui` 组件与平台原生扩展，关闭示例模块 |
| `gallery` | 编译可嵌入的 74 项组件示例目录与页面 |
| `full` | 开启下列 7 项上游能力，独立于 `gallery` |
| `editor`、`rich-editor`、`term`、`plot`、`highlight`、`emoji-picker`、`math` | 按需转发至 `nsh-base` |

只发布一个库包。可选示例源码随库分发，默认不编译。独立应用和协作工具不进入库包。

## 开发

- [Agent 组件使用手册](docs/agent-guide.md) 汇总全部 74 项组件的选型决策、公开 API 速查与跨平台避坑清单（面向业务仓 AI Agent 与开发者）。
- [项目结构](docs/structure.md) 介绍模块职责、依赖方向和发布范围。
- [Gallery 发布指南](docs/release.md) 说明 GitHub Actions 五平台打包、签名配置和版本发布。
- [开发指南](docs/development.md) 提供构建命令、测试方法和新增组件的步骤。
- [进度与验收](docs/status.md) 区分已经能用的入口、平台验证结果与后续组件任务。
- [完整设计](docs/superpowers/specs/2026-12-17-nsh-components-design.md) 记录主题、组件范围、原生适配和 TSX 路线。
- [协作规范](AGENTS.md) 和 [设计与计划索引](docs/superpowers/README.md) 供维护者查阅。

## 许可

[MIT](LICENSE)。仓库内的 Superpowers-ZH 使用[独立的 MIT 许可](.agents/skills/LICENSE.superpowers-zh)。
