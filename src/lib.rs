//! 基于 NSH 与 `nsh-ui` 的跨平台 Rust 组件库。启用 `gallery` 可嵌入示例内容。

use nsh_core::prelude::{Registry, native_module};

pub use nsh_base as base;
pub use nsh_core as core;
pub use nsh_ui;

pub mod theme;
pub mod ui;
pub use ui::haptics;

#[cfg(feature = "gallery")]
pub mod gallery;

// NSH CLI 从 crate 根部发现模块。原生控件按编译目标注册。
#[native_module("nsh-components")]
fn native(_registry: &mut Registry) {}

#[nsh_core::element::native_components(macos)]
fn macos_components(c: &nsh_platform_macos::Components) {
    ui::macos::register(c);
}

#[nsh_core::element::native_components(ios)]
fn ios_components(c: &nsh_platform_ios::Components) {
    ui::system_controls::register_ios(c);
    ui::nav_header::register_ios(c);
    ui::native_toast::register_ios(c);
    ui::native_sheet::register_ios(c);
    ui::native_select::register_ios(c);
    ui::native_list::register_ios(c);
    ui::tab_bar::register_ios(c);
}

#[nsh_core::element::native_components(android)]
fn android_components(c: &nsh::Components) {
    ui::system_controls::register_android(c);
    ui::nav_header::register_android(c);
    ui::native_toast::register_android(c);
    ui::native_sheet::register_android(c);
    ui::native_select::register_android(c);
}
