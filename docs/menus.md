# 菜单、浮层与提示

## 全局菜单默认偏好

`Dropdown`、`NativeContextMenu`、`NativeSelect`（`SelectMode::Auto`）与 `NativeList` 在未显式指定单组件选项时，统一遵循全局平台默认偏好（`ui::menu_defaults()`）：

- **默认策略**：`iOS`、`Android`、`macOS` 默认 `MenuStyle::Native`（优先原生菜单）；`Windows`、`Linux`、`Web` 默认 `MenuStyle::Shared`（NSH 共享菜单）。
- **无原生实现自动回退**：即使将当前无原生实现的平台（如 Linux、Web）设为 `MenuStyle::Native`，组件仍安全回退为 NSH 共享菜单。
- **修改方式**（在应用启动阶段或组件事件回调中调用均可，组件作用域内实时响应）：

```rust
use nsh_components::{core::platform::Os, ui::{self, MenuPlatformDefaults, MenuStyle}};

// 单独让 Windows 默认启用 Win32 系统菜单
ui::set_platform_menu_style(Os::Windows, MenuStyle::Native);

// 或一键统一全部平台，或整体配置
ui::set_menu_style(MenuStyle::Shared);
ui::set_menu_defaults(MenuPlatformDefaults::default().windows(MenuStyle::Native));
```

Gallery 的「主题切换 → 菜单弹出方式」提供 6 个平台的独立开关与「恢复默认设置」，方便直接实测切换效果。

## Dropdown 操作菜单

`ui::dropdown()` 接受菜单数据，点击后通过 `on_select` 返回动作 ID。触发器文案由调用方设置，同一动作可以重复执行。需要持续展示选中值时可使用 `ui::native_select()` 的选择器接口。

```rust
use nsh_components::{core::prelude::*, ui::{self, DropdownItem}};

fn actions() -> impl IntoElement {
    let last = signal(SharedString::from("尚未选择"));
    view()
        .child(
            ui::dropdown()
                .label("更多")
                .native_trigger(true)
                .items(vec![
                    DropdownItem::new("copy", "复制链接"),
                    DropdownItem::new("remove", "移除").destructive(true),
                ])
                .on_select(move |id: &SharedString| last.set(id.clone())),
        )
        .child(text(move || last.get()))
}
```

`DropdownItem` 沿用 `nsh_base::MenuButtonItem`。每个动作要有唯一且非空的 ID。用 `section` 原地分组，用 `submenu` 嵌套子菜单。勾选项通过 `.checked(bool)` 表示当前状态。分组或子菜单可设置 `.single_selection(true)`，由宿主管理该组的单选值。用 `.items(move || ...)` 绑定最新状态。取消、禁用项和分组标题不派发动作。

`.native_trigger(true)` 使用主色文字与双箭头（带悬停 `0.75`、按下 `0.5` 透明度反馈），普通触发器提供悬停与按压底色反馈，`.trigger_arrow(false)` 隐藏箭头。也可通过 `.trigger(...)` 提供自己的内容，保留 `.label(...)` 作为原生按钮的无障碍名称。菜单渲染方式默认遵循全局 `ui::menu_defaults()`，也可通过 `.native(true)` / `.native(false)` 单组件覆盖。

独立 Dropdown 默认与触发器水平居中对齐。可用 `.align(Align::Start)`、`.align(Align::Center)` 或 `.align(Align::End)` 覆盖，空间不足时会避让。Basic 菜单仅纵向滚动，iOS 保留系统回弹，Android 在内容可滚动时启用系统边缘反馈（Android 12 起通常为拉伸）。NativeList 行尾菜单保留自己的锚点。

| 平台 | 默认行为 |
| --- | --- |
| iOS | 使用 NativeSelect 的原生 UIButton 展开 UIMenu，先结束窗口编辑。iOS 15–18 向下展开时贴触发器下边缘，向上时贴上边缘。iOS 26 及以上由 UIKit 隐藏触发器并使用系统预览动画，关闭后恢复。支持 SF Symbols 的 `.icon(...)` 和副标题。iOS 16 起固定从上往下的条目顺序。 |
| Android | 统一使用 NativeSelect 的原生 PopupWindow，支持主题色勾选、SVG 图标和分组，子菜单在当前窗口内切换。 |
| macOS | 使用 AppKit NSMenu，支持分组、子菜单、勾选、禁用、危险操作和 SF Symbols。macOS 14 起可显示分组标题，14.4 起支持副标题。 |
| Windows | 全局默认使用 Basic DropdownMenu；通过 `ui::set_platform_menu_style(Os::Windows, MenuStyle::Native)` 或单组件 `.native(true)` 可启用 Win32 `TrackPopupMenuEx`（支持居中与左右对齐、分隔线、子菜单、勾选、禁用项和 SVG）。 |
| 其他桌面平台、Web 或显式 `.native(false)` | 使用 Basic DropdownMenu。支持 `.placement(...)`、`.align(...)`、`.max_height(px(280.))`、`.check_start(true)` 和 `.close_on_check(false)`。普通操作的 `.subtitle(...)` 显示在右侧，可作快捷键提示。 |

Android、Windows 和 Basic 可使用 `.svg(ui::IconName::Download.markup())`。原生菜单的位置、关闭时机和动画遵循系统。快捷键文案不注册按键事件。

在 Windows 交互桌面运行 `cargo test --locked --test windows_dropdown -- --ignored --nocapture`，可检查普通和文字触发器的居中效果以及显式左、右对齐。测试自动打开并关闭系统菜单，输出实际边界。

## NativeContextMenu 上下文菜单

`ui::native_context_menu()` 复用 `DropdownItem` 和 `.on_select(...)`。未显式设置 `.native(...)` 时遵循全局 `ui::menu_defaults()`：macOS 默认通过 NSH 的 `popup_menu_at` 在右键位置打开系统菜单；Windows 默认使用共享菜单，可通过全局偏好或 `.native(true)` 切为系统菜单。内联分组之间使用分隔线，支持子菜单、SVG 图标、禁用项和受控勾选。系统决定危险操作的颜色和副标题的可见性。

```rust
use nsh_components::{core::prelude::*, ui::{self, DropdownItem}};

fn file_menu() -> impl IntoElement {
    let pinned = signal(false);
    ui::native_context_menu()
        .trigger(view().p_4().child("项目笔记"))
        .items(move || vec![DropdownItem::new("pin", "置顶").checked(pinned.get())])
        .on_select(move |id: &SharedString| {
            if id.as_str() == "pin" {
                pinned.update(|value| *value = !*value);
            }
        })
}
```

Linux 以及显式设置 `.native(false)` 的桌面应用使用共享菜单。手机上长按打开共享 Sheet，滚动取消长按。只需要长按事件时可直接使用 `view().on_long_press(move || { /* 处理长按 */ })`。需要自行组合菜单内容或控制开关状态时继续使用 `ui::context_menu()`。

## 示例与回归

- `gallery::page("dropdown")` 位于「原生扩展与自定义组件」，展示两种触发器、原生项目菜单、分组、单选与多选、40 项滚动菜单、弹出方向、勾选位置和禁用状态。
- `gallery::page("dropdown-menu")` 保留官方组合式 `ui::dropdown_menu()` 示例，适合逐项构造菜单内容。
- 「原生扩展与自定义组件」中的 `context-menu` 对照系统优先和共享两种右键、长按菜单，`popover` 演示编辑宽度，`tooltip` 演示悬停提示。

运行 `cargo test --locked --features gallery --test menus --test catalog` 检查目录、动作回传、同名禁用项、自定义触发器和连续勾选。系统菜单的布局、手势与软键盘需要另在对应平台验证。
