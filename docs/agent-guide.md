# nsh-components Agent 组件使用手册（v0.2.0）

本文档面向在消费端项目（如 Robin Notes、Wren Music）中编写跨平台 UI 的 AI Agent 与开发者，提供 `nsh-components` 全部 **74 项组件**（24 项原生扩展与自定义组件 + 50 项 `nsh-ui` 官方组件）、主题与触感基础设施的准确入口、核心 Builder 签名与平台避坑规范。

> **定位原则**：业务应用只依赖 `nsh-components` 一个 UI 库，通过 `nsh_components::{ui, theme, haptics, core, base, nsh_ui}` 访问所有能力；不在业务仓库内重复包装通用基础组件，不强制 Theme Provider，不在挂载时覆盖宿主主题。

---

## 一、快速选型决策表（易混组件对照）

| 需求场景 | 推荐组件 | 避坑 / 对比说明 |
| --- | --- | --- |
| 移动端一级底栏导航 | `ui::tab_bar()` | iOS 26+ 自动启用 `UITabBarController` 液态玻璃滚动收起、`UISearchTab` 与 `UITabAccessory`；iOS 15~18 用 `UITabBar`；Android 用 M3；桌面/Web 回退悬浮胶囊 |
| 移动端 / 跨端搜索框（对标 iOS 原生胶囊与折叠） | `ui::search_bar(query, placeholder)` | 支持 `Inline` / `HeaderCollapsible` / `FloatingTop` / `FloatingBottom` 四态、聚焦液态玻璃与点击空白收起；仅需极简表单输入框时用 `ui::search_field(...)` |
| 移动端分组列表 / 设置页 / 文件目录 / 卡片网格 | `ui::native_list` / `ui::native_list_with_options` | iOS 走 `UICollectionView List`（原生大标题联动、多选拖选、拖拽排序、行菜单、取色）；Android/桌面走 Basic 列表（自带卡片网格、多指浮卡拖拽、返回键退出编辑） |
| 移动端底部半屏 / 多档抽屉面板 | `ui::native_sheet()` | iOS 走系统 `PageSheet`/`FormSheet`（默认右上角按系统版本提供关闭按钮）；其他端走 `nsh_base::Sheet`；仅需轻量共享抽屉时可用 `ui::sheet()` |
| 确认框 / 危险操作菜单（ActionSheet） | `ui::show_native_dialog(ui::native_dialog()...)` | iOS `UIAlertController` / Android `AlertDialog` / macOS `NSAlert` / Windows `Task Dialog` / Web 共享弹窗；复杂表单对话框用 `ui::dialog()` |
| 操作菜单 / 下拉选择 | `ui::dropdown()` / `ui::native_select(items)` | 遵循全局 `ui::menu_defaults()`（iOS/Android/macOS 默认原生，Windows/Linux/Web 默认共享）；行内右键菜单用 `ui::native_context_menu()` |
| 水平选项卡（胶囊/下划线） | `ui::tabs()` | 自研水平分段切换，无取消选中闪烁；需纵向布局、溢出菜单或可关闭标签时改用官方 `ui::nsh_tabs()` |
| 桌面与 iPad 自由工作台分屏 | `ui::dock_area()` | VS Code 式自由拖拽/拆屏/停靠/持久化，桌面与 iPad 可复用同一套布局；传统 iPadOS 原生主从侧栏用 `ui::split_view()`；简单静态可调分栏用 `ui::resizable_panel_group()` |
| 桌面窗口顶栏与菜单条 | `ui::title_bar()` + `ui::menu_bar()` | `MenuBar` 读取全局 `set_application_menu`，在 Windows/Linux 行内显示、macOS 自动让位系统顶栏；iPad/Web 需行内下拉菜单用 `ui::title_menu_bar()` |
| 悬浮主操作按钮（新建等） | `ui::floating_action_button(...)` | iOS 26+ 默认透明 `Glass` 圆钮配主题色图标（可选 `.glass_prominent(true)`）；iOS 15~18 `Filled`；Android/桌面主题主色圆钮 |
| 移动端多选底部操作栏 | `ui::selection_toolbar(leading, trailing)` | iOS 26+ 液态玻璃圆钮，Android 幽灵按钮风格，自动避让底部与左右安全区 |
| 轻提示 / 加载 HUD | `ui::native_toast(...)` + `ui::native_toaster()` | iOS 顶部可上滑胶囊 / Android 原生浮层；带操作按钮或桌面复杂通知用 `ui::toast(...)` + `ui::toaster()` |

---

## 二、基础设施：入口、主题、启动外观与触感

### 2.1 Crate 重导出与 Feature
- 模块入口：`nsh_components::ui`（扁平重导出全部 74 项组件）、`nsh_components::theme`、`nsh_components::haptics`、`nsh_components::core`（`nsh-core`）、`nsh_components::base`（`nsh-base`）、`nsh_components::nsh_ui`。
- Features：
  - 默认：全量组件与各端原生适配，不含示例模块。
  - `gallery`：启用 `nsh_components::gallery::{home, home_with_persisted_theme, page, CATALOG}`。
  - `full`：转发开启 `nsh-base` 的 `editor`、`rich-editor`、`term`、`plot`、`highlight`、`emoji-picker`、`math`（独立于 `gallery`）。

### 2.2 根窗口与移动端防闪白（`theme` & `ui::app_window`）
```rust
use nsh_components::{core::prelude::*, theme, ui};

#[native_module("my-app")]
fn native(registry: &mut Registry) {
    // 移动端冷启动与横竖屏旋转防白底
    theme::install_launch_appearance(theme::LaunchAppearanceOptions::default());
    registry.register::<App>();
}

#[component]
pub fn App() -> impl IntoElement {
    // 桌面端创建 window() 并挂载 native_dialog_host；移动端直出内容视图避免透明外壳露白
    ui::app_window("main", "My App", || view().flex_1())
}
```
- **主题派生**：
  - `theme::PRESETS`（9 套：`mono`、`ocean`、`sakura`、`lavender`、`sunset`、`forest`、`ruby`、`golden`、`aqua`）、`theme::DEFAULT_RADIUS`（`22.0`）、`theme::RADIUS_PRESETS`。
  - `theme::default_tokens()` / `theme::default_overrides()`（设基础圆角 22pt 与 `dialog-from-press = 0` 居中缩放）。
  - `theme::from_seed(rgb_u32).over(&base)`：基于 OKLab 派生 `primary` / `accent` / `ring` 及对应 `*-foreground`，保持高对比度并保留宿主其他令牌。
  - `theme::set_appearance(Appearance::System | Light | Dark)`：同步更新应用外观与移动端启动外观。
  - `theme::animations_enabled()` / `theme::set_animations_enabled(bool)`：动画偏好读写。

### 2.3 触感反馈（`haptics`）
- 手动调用（桌面端自动为空操作，iPhone 6s/SE1 iOS 15 自动降级 AudioServices）：
  `haptics::button()`、`haptics::selection()`、`haptics::impact(HapticImpact)`、`haptics::success()`、`haptics::warning()`、`haptics::error()`、`haptics::slider()`（带分档与 50ms 限流）。
- 内置触感开关：`ui::button_with_haptics(true)`、`ui::checkbox_with_haptics(false)`、`ui::radio_group_with_haptics(false)`、`ui::toggle_with_haptics(false)`、`ui::toggle_group_with_haptics(false)`、`ui::tabs_with_haptics(false)`、`ui::nsh_tabs_with_haptics(false)`、`ui::switch_with_haptics(false)`、`ui::slider_with_haptics(SliderHaptics::Off)`。

---

## 三、24 项原生扩展与自定义组件速查

### 3.1 导航、顶栏、底栏与安全区

#### `TabBar`（`ui::tab_bar`）
- **形态**：iOS 26+ 始终常驻单一 `NSHCTabBarHost`（`UITabBarController`，Compact 悬浮胶囊形态，iPad 宽屏与横屏亦保持一致），支持原生滚动自动收起、底部附属条与 `UISearchTab`；iOS 15~18 使用 `UITabBar`；Android 使用 M3 底部导航；桌面/Web 回退悬浮胶囊。
- **核心 Props & 事件**：
  - `.items(Vec<TabBarItem>)`：`TabBarItem::new(title).icon(TabIcon).selected_icon(TabIcon).badge("3")`。推荐全端统一使用 `TabIcon::svg_with_fallback(svg_markup, sf_symbol)` 以保证描边风格一致（纯 `TabIcon::symbol` 在 iOS 18+/26+ `UITab` 中会被系统自动套用实心 `.fill` 变体）。
  - `.selected_index(u32)` / `.on_change(|idx: &u32| ...)`
  - `.hidden(bool)`（自动同步隐藏原生底栏，Android 上显式释放 80dp 占位；推入二级页时也会响应 NSH `hidesBottomBarWhenPushed`）
  - `.label_visibility(TabLabelVisibility::Visible | Hidden)`
  - `.minimize_on_scroll(bool)`（iOS 26+ 原生 `UITabBarMinimizeBehaviorOnScrollDown` / `Never`）
  - `.search_tab_index(Option<u32>)` + `.search_prominent(bool)`（iOS 26+ `UISearchTab`，通常绑定最右侧搜索页签，收起时自动分离为右下角独立搜索圆钮）
  - `.accessory(Option<TabBarAccessory>)` + `.on_accessory_press(...)` + `.on_accessory_action(|id: &SharedString| ...)`（iOS 26+ 原生 `UITabAccessory`，收起态自动内嵌在左右双圆球之间；其他平台渲染透明叠层附属条）
  - `.fallback(bool)` / `.haptics(bool)` / `.safe_area_edges(SafeAreaEdges)`
- **挂载要点**：在 iOS 多 Tab 各自承载 `nav_stack()` 时，将 `ui::tab_bar()` 放在与内容同级的 `.absolute().inset_0().flex_col().justify_end().pointer_events(PointerEvents::BoxNone)` 容器中，由 `NSHCTabBarHost` 自动收编当前活跃 `UINavigationController`；重建 Tab（排序、增删、切开关）时会自动原地复用活跃 `UITab` 与占位控制器，不打断已推入的二级页返回手势。

#### `NavHeader`（`ui::nav_header` & `NavPageExt`）
- `NavPageExt` 扩展方法（直接链在 `nsh_base::nav_page()` 上）：
  - `.tint_header()`：iOS 26+ 自动将导航页返回按钮及左右导航项同步为 `theme().primary`，iOS 26 以下校准左侧图文按钮内边距。
  - `.header_auto_hide(hidden)`：配合 `.header_transparent(true)` 在 iOS / Android 上平滑隐藏原生导航栏而不改变滚动视图高度与 `contentInset`（避免布局跳动）。
  - `.floating_back_on_legacy(on_back)`：iOS 26+ 保留系统液态玻璃返回按钮，iOS 26 以下与 Android 自动替换为半透明圆底悬浮返回按钮。
- 配套构建函数：`ui::nav_header_tint()`、`ui::nav_header_hidden(bool)`、`ui::nav_header_pill_button(icon, label, on_press)`、`ui::nav_header_title_pill(title)`（iOS 26+ 为可交互液态玻璃胶囊，文字主色）。

#### `SafeAreaEdges` & `SafeAreaBox`（`ui::safe_area`）
- 位掩码常量：`SafeAreaEdges::NONE`、`ALL`、`HORIZONTAL`、`VERTICAL`、`TOP`、`RIGHT`、`BOTTOM`、`LEFT`；支持 `.with_top/right/bottom/left(bool)`、`.or(other)`、`.apply(insets)`。
- `ui::safe_area_box().edges(SafeAreaEdges::HORIZONTAL).padding(px(16.)).child(...)`。
- `NativeListOptions`、`SearchBar`、`TabBar`、`FloatingActionButton`、`SelectionToolbar`、`KeyboardAvoidingBar` 均支持 `.safe_area_edges(...)` / `.respect_safe_area(bool)`。

#### `TitleBar` / `TitleMenuBar` / `MenuBar` / `Toolbar`
- `ui::title_bar()`：桌面自定义窗口标题栏（`.leading(...)`、`.center(...)`、`.trailing(...)`、`.height(...)`，自动避让 macOS 红绿灯与 Windows/Linux 窗口控制按钮）。
- `ui::menu_bar()`：封装 `nsh_base::MenuBar`，自动读取全局 `nsh_core::desktop::set_application_menu`，仅在 Windows/Linux 行内渲染，macOS 自动隐藏交由系统顶栏。
- `ui::title_menu_bar()`：自定义行内下拉菜单条（`TitleMenuSection::new(id, label).items(Vec<DropdownItem>)`），适合 iPad/Web 或非原生菜单场景。
- `ui::toolbar()` + `ui::toolbar_group()` + `ui::toolbar_separator()`：工具条容器，支持 `ToolbarVariant::Default | Glass | Floating`。

---

### 3.2 列表与数据展示

#### `NativeList`（`ui::native_list` / `ui::native_list_with_options`）
- **数据模型**：`ListModel` → `ListSection` → `ListRow`。
  - `ListModel` 核心字段：`sections`、`opened: Option<String>`（导航高亮行 ID，返回时由宿主清空）、`editing: bool`、`selected: BTreeSet<String>`、`reordering: bool`（拖拽排序开关）、`cards: bool`（卡片网格模式）、`plain: bool`、`disabled: bool`、`bottom_clearance: u32`、`color_presentation: ListColorPresentation`（`Auto` / `Sheet` / `Popover`）。辅助方法：`model.reorder_row(section_id, from, to)`。
  - `ListSection`：`ListSection::new(id, title).row(r).footer(s).header_menu(title, items, selected).header_menu_arrow(bool).menu(items)`。
  - `ListRow` 类型：
    - 导航与动作：`.navigation()`（`ListAction::Open`）、默认动作行（`ListAction::Press`）、`.button()` / `.button_leading()`（主题色按钮行）、`ListRow::info(id, title, value)` / `.static_row()`（纯展示不可点）。
    - 控件行：`.switch(bool)`（可配 `.switch_haptics(bool)`、`.android_switch_style(AndroidSwitchStyle::Pill | Compact)`）、`.picker(items, value)` / `.wheel(items, value)` / `.dialog_picker(items, value)`（`ListAction::Choose`）、`.dropdown(items)`（`ListAction::Dropdown`）、`.input(val, multiline)` + `.input_align(ListInputAlign::Leading | Center | Trailing)`（默认 `Trailing`）、`.color(hex)`（`ListAction::Color`）。
    - 视觉与交互修饰：`.subtitle(s)`、`.value(s)`、`.symbol(sf)`、`.glyph(str, rgb)`、`.swatch(key, rgb)`、`.trailing_menu(glyph, items)`、`.checked(bool)`（卡片模式下单选激活态）、`.selectable(bool)`、`.reorderable(bool)`、`.disabled(bool)`、`.title_color/subtitle_color/value_color/chevron_color(ListColor::Default | Primary | Muted | Rgb(u32))`。
- **`NativeListOptions` 关键选项**：
  - `.navigation_page()`：透明导航页主列表（Android 首帧顶栏避让缓存 + 桌面/Web Sheet 顶栏变色联动）。
  - `.tint_header()`：iOS 26+ 同步导航栏按钮主题色。
  - `.collapsing_leading_title(impl IntoReactive<String>)`：**iOS 推荐方式**，在 UIKit 主线程以显式 `setLeftBarButtonItems:animated:YES`（iOS 18 保持 `leading` 不动平滑淡出文字）驱动左上角图文按钮随大标题折叠/展开，避免 Rust 侧重建无动画跳变。
  - `.large_title_collapsed(Signal<bool>)` + `.large_title_collapse_platforms(LargeTitleCollapsePlatforms)`（默认仅 iOS 开启，Android/桌面保持折叠仅图标）。
  - `.collapsible_search(CollapsibleSearchScroll)`：与顶部 `SearchBar` 联动，自动预留顶距、同步滚动折叠与松手半程吸附。
  - `.dismiss_keyboard_on_tap(impl IntoReactive<bool>)`：点击空白区或行时是否收起窗口内软键盘（含兄弟 `SearchBar`，未显式设置时跟随 `collapsible_search`，否则默认 `true`）。
  - `.card_layout(ListCardLayout)`：`.min_width(px(164.))`、`.max_columns(4)`、`.spacing(px(12.))`、`.height(ListCardHeight::Uniform | EqualRow | Intrinsic)`（默认 `Uniform` 全部等高）。
  - `.item_padding(EdgeInsets)`：自定义普通列表行或网格卡片内边距。
  - `.on_refresh(|| async { ... })`：下拉刷新。
  - `.on_exit_edit(|| ...)`：Android 系统返回键优先退出编辑多选。
  - `.native_controls(bool)` / `.delays_content_touches(bool)` / `.separator_inset_left/right(Points)` / `.safe_area_edges(SafeAreaEdges)`。
- **拖拽排序**：置 `model.reordering = true` 且目标行 `.reorderable(true)`，监听 `ListAction::Reorder { section, from, to }` 并调用 `model.reorder_row(&section, from, to)`。iOS 走 `UICollectionView` 原生重排手势，Basic 端支持单指长按/拖拽浮卡 + 边缘自动滚动 + 第二根手指滑动列表不中断拖拽。

---

### 3.3 搜索与输入

#### `SearchBar` & `CollapsibleSearchScroll`（`ui::search_bar`）
- **四种定位模式（`SearchBarPlacement`）**：
  - `Inline`（默认）：常规流内联；iOS 26+ 未聚焦呈系统中性浅灰（`tertiarySystemFill`），聚焦双层淡入液态玻璃，不重建输入框。
  - `HeaderCollapsible`（`.collapsible_scroll(ctrl)`）：贴合顶栏下方，下拉过量固定不动，上滑按剩余空间压缩胶囊真实高度（无 Y 轴压扁变形、文字尽早淡隐、半程松手吸附），聚焦后锁定顶部悬浮玻璃态并允许下方穿透滚动；内置 iOS 18 & 26 首帧顶部安全区缓存防闪跳。
  - `FloatingTop` / `FloatingBottom`：顶部或底部（经 `KeyboardAvoidingBar` 自动避让键盘）常驻悬浮玻璃胶囊。
- **常用 Builder**：
  - `.show_cancel_on_focus(impl IntoReactive<bool>)`（默认 `true`，聚焦右侧弹出圆形 `×` 收起按钮）
  - `.dismiss_on_outside_tap(impl IntoReactive<bool>)`（默认 `true`，同步到绑定的 `Scroll` 或 `NativeList`）
  - `.glass(bool)`（默认 `true`）、`.disabled(bool)`、`.safe_area_edges(...)`
  - 配色覆盖：`.search_icon_color(...)`、`.inline_search_icon_color(...)`、`.floating_search_icon_color(...)`、`.clear_button_bg(...)`、`.clear_icon_color(...)`、`.cancel_icon_color(...)`
  - 回调：`.on_submit(|q| ...)`、`.on_clear(|| ...)`、`.on_cancel(|| ...)`

#### `SearchField` / `KeyboardAvoidingBar` / `ColorPicker`
- `ui::search_field(query, placeholder, on_submit, on_clear)`：基于 `nsh-ui::InputGroup` 的轻量搜索框预设。
- `ui::keyboard_avoiding_bar()`：底部跟随软键盘平滑升降容器；`ui::keyboard_visible_debounced()` 提供防抖键盘显隐信号。
- `ui::color_picker(...)`：跨平台取色器，支持主题预设与自定义 RGB，与 `NativeList` 颜色行无缝联动。

---

### 3.4 浮层、弹窗、菜单与操作栏

#### `NativeSheet`（`ui::native_sheet`）
- Props：`.open(bool)`（保持挂载以播关闭动画）、`.on_open_change(|open| ...)`、`.on_cancel(|| ...)`、`.on_detent_change(|d| ...)`、`.detents(Vec<SheetDetent>)`、`.detent(Option<SheetDetent>)`、`.default_detent(...)`、`.largest_undimmed_detent(...)`、`.form(bool)`（iPad `FormSheet`）、`.grabber(bool)`、`.close_button(bool)`（iOS 默认 `true`：iOS 26+ 透明主题色玻璃 `×`、iOS 15~18 主题色「关闭」；Android 默认关闭；页面自行提供右侧按钮时自动让位）、`.close_label(Option<SharedString>)`、`.close_on_swipe(bool)`、`.edge_to_edge(bool)`、`.panel_background(...)`、`.stretch_background(...)`、`.grabber_background(...)`（非 iOS 省略时默认自动跟随内部 `NativeList.navigation_page()` / `ui::follow_sheet_header` 的滚动状态，在 `panel_background` 与 `theme().background` 间平滑切换，并支持 `nav_stack` 多页自动入栈/出栈）。
- 桌面端/Web 自定义滚动标题栏辅助：`ui::sheet_header_bar(bar, fallback_unscrolled_bg)` 自动在顶部融入面板/画布底色并隐藏底边分隔线，滚动后平滑显现实体背景与底边线；自定义滚动区可配 `ui::follow_sheet_header(scroll)` 同步。
- 内部导航返回键：`ui::sheet_page_back().on_back(pop)`（Android 预测性返回与二级页先退栈）。

#### `NativeDialog`（`ui::native_dialog` & `ui::show_native_dialog`）
- 构建：`ui::native_dialog().title(...).description(...).cancel(id, label).action(id, label).destructive(id, label)`（支持 ActionSheet 与确认框，Web 需由 `ui::app_window` 或 `ui::native_dialog_host` 承载）。
- 异步弹出：`let answer = ui::show_native_dialog(dialog).await?;`（取消/点背景/Esc 返回 `answer.action == None`）。

#### `Dropdown` / `NativeSelect` / `NativeContextMenu` & `menu_defaults`
- 全局菜单偏好：`ui::menu_defaults()`、`ui::prefer_native_menu()`、`ui::set_menu_defaults(...)`、`ui::set_menu_style(MenuStyle::Native | Shared)`、`ui::set_platform_menu_style(os, style)`；单组件可用 `.native(Some(true/false))` 覆写。
- `ui::dropdown()`：支持分组、勾选、子菜单、图标、自定义触发器、`.native_trigger(bool)`，默认水平居中对齐。
- `ui::native_select(items)`：支持 `SelectMode::{Auto, Dropdown, Wheel, Sheet, Dialog, Basic, CustomSheet}`、`.swatch(id, rgb)`、`.searchable(true)`、`.sheet_title(bool)`、`.dialog_title(bool)`、`.bind(get, set)`。
- `ui::native_context_menu()`：桌面原生右键菜单（macOS/Windows），移动端长按共享菜单。
- `ui::dropdown_menu_separator()`：本库覆盖 `nsh-ui` 分隔线移除负水平外边距，避免 iOS 弹出菜单内出现横向位移。

#### `FloatingActionButton` / `SelectionToolbar` / `NativeToast` / `Toaster`
- `ui::floating_action_button(icon, label, on_press)`:
  - `icon`: `FabIcon::Icon(IconName)` 或 `FabIcon::Svg(markup)`（供非 iOS 渲染）。
  - `.symbol("square.and.pencil")`（iOS 原生 SF Symbol）。
  - `.glass_prominent(bool)`（默认 `false` → iOS 26+ 透明 `Glass` 圆钮配主题色图标；`true` → `ProminentGlass`）。
  - `.above_tab_bar(bool)`（默认 `true`，iOS 26+ 使用 `74pt + 窗口底部安全区`，横竖屏稳定且不受底栏折叠波动影响）、`.size(Points)`、`.icon_size(Points)`、`.right(Points)`、`.positioned(bool)`、`.disabled(bool)`、`.safe_area_edges(...)`。
- `ui::selection_toolbar(leading, trailing).center(optional).safe_area_edges(...)` + `ui::selection_toolbar_button(label, on_press).icon(...).symbol(...).tone(SelectionToolbarTone::Default | Destructive).disabled(...)`。
- `ui::native_toast(...)` / `ui::native_toaster()` / `ui::dismiss_native_toast(id)` / `ui::dismiss_all_native_toasts()`：原生胶囊与 HUD，支持独立计时、叠加恢复与 `.haptics(bool)`。

---

### 3.5 布局、媒体与系统基础控件

- **`DockArea`**（`ui::dock_area`）：完整重导出 `nsh_base::dock::*`（`DockAreaLayout`、`DockNode::{Split, Tabs}`、`DockPlacement`、`DockAreaState` 等），提供 `dock_panel_placement(layout, panel_id)` 与 `dock_placement_safe_edges(placement)` 便于全出血横屏/iPad 布局下仅让靠边侧栏内容避让对应安全区。
- **`SplitView`**（`ui::split_view`）：iOS/iPadOS 原生 `UISplitViewController`（iPadOS 26 悬浮侧栏通过 `cx.insets().left` 上报宽度，邻列配合 `SafeAreaBox(HORIZONTAL)` 避让），桌面/Android/Web 自动回退 2~3 栏可调分栏。
- **`Carousel`**（`ui::carousel`）：配套 `carousel_content()`、`carousel_item()`、`carousel_previous()`、`carousel_next()`、`carousel_pagination()`、`carousel_pagination_item(index)`，支持手势吸附、循环与键盘导航。
- **`Tabs`**（`ui::tabs`）：水平分段切换（`TabsVariant::Pill | Line`），`tabs_list`、`tabs_trigger`、`tabs_content`；纵向或可关闭标签用 `ui::nsh_tabs*`。
- **`GlassEffect`**（`ui::glass_effect(GlassEffect::Regular | Clear, interactive)`）：`ui::glass_available()` / `ui::ios_glass_available()` 检测 iOS/macOS 26+ 原生液态玻璃，旧系统自动降级主题卡片。
- **`SystemControls`**：`ui::system_button` / `ui::system_button_with_size`（`SystemButtonStyle::{Standard, Filled, Glass, ProminentGlass, DestructiveGlass}`）、`ui::system_switch`、`ui::system_slider`、`ScrollTouchExt::delays_content_touches(bool)`、`ui::page_scroll(scroll())`（自动配置 `KeyboardTaps::Handled` 与主题滚动条）。
- **`Link`**（`ui::link`）：主题化轻量超链接。

---

## 四、50 项 NSH 官方组件索引（`ui::*` 直接可用）

所有 `nsh-ui` 官方组件均已在 `nsh_components::ui` 下平铺导出，无需再直接依赖 `nsh-ui`：

- **表单与输入**：`input`、`input_group`（`input_group_addon` / `input_group_button` / `input_group_password_toggle`）、`textarea`、`number_input`、`checkbox`、`radio_group`（`radio_group_item`）、`switch`、`slider`、`select`、`combobox`、`auto_complete`（`AutoComplete`）、`date_picker`、`time_field`、`calendar`、`file_upload`、`field`（`field_group` / `field_label` / `field_description` / `field_error` / `field_set`）、`label`。
- **操作与导航**：`button`、`button_group`、`toggle`、`toggle_group`、`filter_chip`、`nsh_tabs`（`nsh_tabs_list` / `nsh_tabs_trigger` / `nsh_tabs_content` / `nsh_tabs_close`）、`breadcrumb`、`pagination`、`stepper`、`command`（`command_dialog`）、`selection_bar`、`dropdown_menu`、`context_menu`。
- **数据展示**：`accordion`、`avatar`（`avatar_group` / `avatar_badge`）、`badge`、`card`（`card_header` / `card_title` / `card_description` / `card_content` / `card_footer` / `card_action`）、`data_table`、`description_list`、`empty`、`icon`（`IconName`）、`item`（`item_group`）、`kbd`（`kbd_group`）、`table`、`tree`。
- **反馈与浮层**：`alert`、`alert_dialog`、`dialog`、`hover_card`、`popover`、`progress`、`sheet`、`shimmer`、`skeleton`、`spinner`、`toaster` / `toaster_outlet`、`tooltip`。
- **布局**：`resizable_panel_group`（`resizable_panel`）、`scroll_area`、`separator`。

---

## 五、跨平台开发避坑清单（工程实践沉淀）

1. **移动端根外壳禁止加 `.px_safe_area()`**：托管全幅 `nav_stack()` + `NativeList` + `TabBar` 的根视图必须横向全出血铺底；左右安全区由各原生导航栏、`NativeList`、`SearchBar`、`FAB` 与非列表编辑页自行对称避让，否则横屏会在屏幕边缘露出白条并挤压导航栈。
2. **iOS 大标题左栏按钮动画走 `collapsing_leading_title`**：不要在 iOS 上通过 `large_title_collapsed` 信号在 Rust 侧反复切换 `HeaderItem::symbol_title` ↔ `HeaderItem::symbol`（NSH 重建左栏项无动画，连续拖拽易丢动画）；iOS 保持 `symbol_title` 不变并把标题传给 `NativeListOptions::collapsing_leading_title`，Android/桌面继续用 `large_title_collapsed`。
3. **iOS 26+ `TabBar` 不要在业务侧按开关条件销毁重建**：`ui::tab_bar()` 内部已在 iOS 26+ 常驻单一 `UITabBarController`，把 `minimize_on_scroll`、`search_tab_index`、`accessory`、`items` 直接作为响应式闭包/信号传入即可，切勿包在外层 `dynamic(...)` 里按条件重新构造 `ui::tab_bar()`，以免导致活跃导航栈重挂与手势异常。
4. **底栏图标风格统一**：同一 `TabBar` 中建议统一使用 `TabIcon::svg_with_fallback(svg, symbol)`（或全部使用纯 `TabIcon::symbol`），避免混用导致 iOS `UITab` 仅把单个 SF Symbol 自动填充为实心 `.fill`。
5. **移动端搜索页键盘收起**：`SearchBar` 搭配 `CollapsibleSearchScroll` 与 `NativeList` 时，默认 `dismiss_on_outside_tap(true)` 会自动通过窗口级 `endEditing:YES`（iOS）与 `KeyboardTaps::Handled`（Android/Basic）实现点击空白收起；如需保持键盘不收起，显式传 `.dismiss_on_outside_tap(false)`。
6. **iOS 透明导航页主列表务必加 `.navigation_page().tint_header()`**：前者保证 Android 透明顶栏首帧不跳动与桌面 Sheet 顶栏滚动变色，后者保证 iOS 26+ 导航按钮与返回键同步应用主题主色。
7. **不要手改生成物与受管脚本**：严禁修改 `target/`、`.nsh/` 与 `platform/*/nsh/` 下由 `nsh-build` 维护的脚本及清单；不在代码中硬编码平台尺寸常量替代 `cx.insets()` / `safe_area()`。
