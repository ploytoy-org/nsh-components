//! 跨平台主从多栏导航视图（`SplitView`）：
//! - 在 iOS / iPadOS / Mac Catalyst 上底层直接挂载系统原生 `UISplitViewController`
//!   （iPadOS 26 原生侧栏液态玻璃与边缘滑出，窄屏自动折叠为单栈导航推进与返回）；
//!   注意：iPadOS 26+ 原生侧栏以悬浮浮层盖在邻列左侧，并通过邻列容器的 `cx.insets().left`
//!   上报遮挡宽度；邻列页面背景可全宽铺满，内容区应配合 `ui::safe_area_box().edges(SafeAreaEdges::HORIZONTAL)`
//!   避让侧栏并在侧栏收起时自动复位。
//! - 在桌面端、Android 与 Web 端自动退化为可调宽度的 2～3 栏分栏布局，并在宽度 `< 600pt` 时自动切换为单栏紧凑态；
//! - 各栏接收 `nsh_base::nav_stack()`，保持各栏页面栈与状态独立。

use crate::theme::theme;
pub use nsh_base::{
    ColumnVisibility, SplitColumnWidth, SplitView, SplitViewElement, SplitViewEvent, SplitViewProps,
};
use nsh_core::prelude::*;

/// 创建跨平台 2～3 栏自适应 [`SplitViewElement`]。
pub fn split_view() -> SplitViewElement {
    nsh_base::split_view()
        .flex_1()
        .w_full()
        .h_full()
        .bg(|| theme().background)
        .text_color(|| theme().foreground)
}
