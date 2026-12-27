//! 全局菜单与上下文菜单的平台默认偏好。
//! 统一控制 `Dropdown`、`NativeContextMenu`、`NativeSelect`（`Auto`）与 `NativeList`
//! 在未显式指定单组件选项时优先使用平台原生菜单还是 NSH 共享菜单。

use nsh_core::{
    element::{global, try_os},
    platform::Os,
};
use std::sync::RwLock;

/// 菜单与上下文菜单的默认弹出方式。
/// 当目标平台尚未提供原生菜单实现时，即使设为 `Native` 也会自动回退为 NSH 共享菜单。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuStyle {
    /// 优先使用平台原生菜单（目标平台暂无原生实现时自动回退为共享菜单）。
    Native,
    /// 使用 NSH 共享菜单。
    Shared,
}

impl MenuStyle {
    pub const fn is_native(self) -> bool {
        matches!(self, Self::Native)
    }
}

/// 各平台的全局菜单默认偏好。
/// 默认值：iOS、Android、macOS 为 [`MenuStyle::Native`]；
/// Windows、Linux、Web 为 [`MenuStyle::Shared`]。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuPlatformDefaults {
    pub ios: MenuStyle,
    pub android: MenuStyle,
    pub macos: MenuStyle,
    pub windows: MenuStyle,
    pub linux: MenuStyle,
    pub web: MenuStyle,
}

impl Default for MenuPlatformDefaults {
    fn default() -> Self {
        Self {
            ios: MenuStyle::Native,
            android: MenuStyle::Native,
            macos: MenuStyle::Native,
            windows: MenuStyle::Shared,
            linux: MenuStyle::Shared,
            web: MenuStyle::Shared,
        }
    }
}

impl MenuPlatformDefaults {
    /// 将全部平台设为同一种默认风格。
    pub const fn all(style: MenuStyle) -> Self {
        Self {
            ios: style,
            android: style,
            macos: style,
            windows: style,
            linux: style,
            web: style,
        }
    }

    pub const fn ios(mut self, style: MenuStyle) -> Self {
        self.ios = style;
        self
    }

    pub const fn android(mut self, style: MenuStyle) -> Self {
        self.android = style;
        self
    }

    pub const fn macos(mut self, style: MenuStyle) -> Self {
        self.macos = style;
        self
    }

    pub const fn windows(mut self, style: MenuStyle) -> Self {
        self.windows = style;
        self
    }

    pub const fn linux(mut self, style: MenuStyle) -> Self {
        self.linux = style;
        self
    }

    pub const fn web(mut self, style: MenuStyle) -> Self {
        self.web = style;
        self
    }

    /// 读取指定平台的菜单偏好。
    pub const fn for_os(self, os: Os) -> MenuStyle {
        match os {
            Os::Ios => self.ios,
            Os::Android => self.android,
            Os::MacOs => self.macos,
            Os::Windows => self.windows,
            Os::Linux => self.linux,
            Os::Web => self.web,
        }
    }

    /// 设置指定平台的菜单偏好。
    pub fn set_for_os(&mut self, os: Os, style: MenuStyle) {
        match os {
            Os::Ios => self.ios = style,
            Os::Android => self.android = style,
            Os::MacOs => self.macos = style,
            Os::Windows => self.windows = style,
            Os::Linux => self.linux = style,
            Os::Web => self.web = style,
        }
    }
}

// 启动阶段（尚未进入 NSH 引擎作用域时）写入的初始默认值，供新建引擎实例继承。
// 进入 NSH 引擎作用域后读写隔离在各自的 `global::<GlobalMenuDefaults>()` 内，避免并发测试串味。
static SEED_DEFAULTS: RwLock<MenuPlatformDefaults> = RwLock::new(MenuPlatformDefaults {
    ios: MenuStyle::Native,
    android: MenuStyle::Native,
    macos: MenuStyle::Native,
    windows: MenuStyle::Shared,
    linux: MenuStyle::Shared,
    web: MenuStyle::Shared,
});

fn read_seed() -> MenuPlatformDefaults {
    *SEED_DEFAULTS.read().unwrap_or_else(|e| e.into_inner())
}

#[derive(Clone, Copy)]
struct GlobalMenuDefaults(MenuPlatformDefaults);

impl Default for GlobalMenuDefaults {
    fn default() -> Self {
        Self(read_seed())
    }
}

fn compile_target_os() -> Os {
    if cfg!(target_os = "ios") {
        Os::Ios
    } else if cfg!(target_os = "android") {
        Os::Android
    } else if cfg!(target_os = "macos") {
        Os::MacOs
    } else if cfg!(target_os = "windows") {
        Os::Windows
    } else if cfg!(target_os = "linux") {
        Os::Linux
    } else if cfg!(target_arch = "wasm32") {
        Os::Web
    } else {
        Os::Linux
    }
}

/// 读取当前全局各平台的菜单默认偏好（在 NSH 视图作用域内为响应式）。
pub fn menu_defaults() -> MenuPlatformDefaults {
    if try_os().is_some() {
        global::<GlobalMenuDefaults>().get().0
    } else {
        read_seed()
    }
}

/// 解析指定平台当前是否优先使用原生菜单（在 NSH 视图作用域内为响应式）。
pub fn prefer_native_menu_for(os: Os) -> bool {
    menu_defaults().for_os(os).is_native()
}

/// 解析当前运行平台是否优先使用原生菜单（在 NSH 视图作用域内为响应式）。
/// 在无 NSH 运行时上下文的纯单元测试中按编译目标平台回退。
pub fn prefer_native_menu() -> bool {
    let os = try_os().unwrap_or_else(compile_target_os);
    prefer_native_menu_for(os)
}

/// 整体设置全局各平台的菜单默认偏好。
/// 可在应用启动阶段或组件事件回调中调用，组件作用域内调用后立即响应更新。
pub fn set_menu_defaults(defaults: MenuPlatformDefaults) {
    if try_os().is_some() {
        global::<GlobalMenuDefaults>().set(GlobalMenuDefaults(defaults));
    } else {
        *SEED_DEFAULTS.write().unwrap_or_else(|e| e.into_inner()) = defaults;
    }
}

/// 将所有平台的全局菜单默认偏好统一设为 `style`。
pub fn set_menu_style(style: MenuStyle) {
    set_menu_defaults(MenuPlatformDefaults::all(style));
}

/// 单独修改指定平台的全局菜单默认偏好，保留其他平台配置。
pub fn set_platform_menu_style(os: Os, style: MenuStyle) {
    if try_os().is_some() {
        global::<GlobalMenuDefaults>().update(|state| state.0.set_for_os(os, style));
    } else {
        SEED_DEFAULTS
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .set_for_os(os, style);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_platform_matrix_matches_expectation() {
        let d = MenuPlatformDefaults::default();
        assert_eq!(d.for_os(Os::Ios), MenuStyle::Native);
        assert_eq!(d.for_os(Os::Android), MenuStyle::Native);
        assert_eq!(d.for_os(Os::MacOs), MenuStyle::Native);
        assert_eq!(d.for_os(Os::Windows), MenuStyle::Shared);
        assert_eq!(d.for_os(Os::Linux), MenuStyle::Shared);
        assert_eq!(d.for_os(Os::Web), MenuStyle::Shared);

        let custom = d.windows(MenuStyle::Native).macos(MenuStyle::Shared);
        assert_eq!(custom.for_os(Os::Windows), MenuStyle::Native);
        assert_eq!(custom.for_os(Os::MacOs), MenuStyle::Shared);
        assert_eq!(custom.for_os(Os::Ios), MenuStyle::Native);
    }
}
