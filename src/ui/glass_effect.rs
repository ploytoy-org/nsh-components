//! 平台专属反馈容器：iOS 和 macOS 液态玻璃与跨平台表面降级。
//! Progress、Skeleton、Shimmer、Spinner 均直接复用 `nsh-ui`。

use crate::theme::theme;
pub use nsh_core::GlassEffect;
use nsh_core::{element::View, prelude::*};

/// 查询当前运行环境是否提供 UIKit `UIGlassEffect`（iOS 26+）。其他平台返回 `false`。
pub fn ios_glass_available() -> bool {
    #[cfg(target_os = "ios")]
    {
        objc2::runtime::AnyClass::get(c"UIGlassEffect").is_some()
    }
    #[cfg(not(target_os = "ios"))]
    {
        false
    }
}

/// 当前 Apple 系统能否提供原生玻璃材质。
pub fn glass_available() -> bool {
    #[cfg(target_os = "macos")]
    {
        nsh_platform_macos::objc2::runtime::AnyClass::get(c"NSGlassEffectView").is_some()
    }
    #[cfg(not(target_os = "macos"))]
    ios_glass_available()
}

/// 液态玻璃材质容器：iOS 和 macOS 26+ 使用 NSH 原生 `glass_effect`，其余平台按 `nsh-ui` 卡片表面降级。
pub fn glass_effect(style: GlassEffect, interactive: bool) -> View {
    let root = view().rounded(px(24.)).overflow_hidden();
    if style == GlassEffect::None {
        return root;
    }
    if glass_available() {
        root.glass_effect(if interactive {
            style.interactive()
        } else {
            style.into()
        })
    } else {
        root.bg(|| theme().card)
            .text_color(|| theme().card_foreground)
            .border_1()
            .border_color(|| theme().border)
    }
}
