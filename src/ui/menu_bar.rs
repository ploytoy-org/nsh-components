//! 桌面端应用菜单条（`MenuBar`）：
//! - 封装 `nsh_base::MenuBar` 并预置 `nsh-components` 语义主题样式；
//! - 自动读取应用通过 `nsh_core::desktop::set_application_menu` 注册的全局菜单结构，
//!   在 **Windows 与 Linux** 上渲染为可嵌入 `ui::title_bar()` 左侧的行内菜单栏；
//! - 在 **macOS**（由系统顶部菜单栏接管）与移动端 / Web 端自动不渲染任何元素，
//!   让桌面端只需维护一套应用菜单定义即可覆盖三端。

pub use nsh_base::{MenuBar, MenuBarElement, MenuBarProps};

/// 创建预置 `nsh-components` 主题样式的桌面端应用菜单条 [`MenuBarElement`]。
///
/// 推荐放在 `ui::title_bar().leading(...)` 中与自定义标题栏配合使用；
/// 若需在 iPad / Web 等非 Windows/Linux 环境展示自定义行内下拉菜单，请使用 `ui::title_menu_bar()`。
pub fn menu_bar() -> MenuBarElement {
    nsh_base::menu_bar()
        .title_class(
            "px-2 py-1 rounded-md text-[13px] font-medium text-foreground hover:bg-accent aria-expanded:bg-accent",
        )
        .popup_class("min-w-48 p-1 rounded-lg bg-popover text-popover-foreground border border-border")
        .item_class(
            "px-2.5 py-1.5 rounded-md text-[13px] text-foreground hover:bg-accent focus:bg-accent disabled:opacity-45",
        )
        .shortcut_class("text-xs text-muted-foreground ml-4")
}
