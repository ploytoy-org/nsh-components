//! 跨平台自由停靠工作台组件（`DockArea`）：
//! - 封装 `nsh_base::dock::DockArea` 并预置 `nsh-components` 语义主题样式；
//! - 支持中央区任意嵌套 `Split` / `Tabs` 树 + 可折叠 `Left` / `Right` / `Bottom` 三个停靠区、
//!   拖拽 Tab 跨组合并或边缘拆屏、落点高亮预览、拖拽缩放分割线、面板最大化与 `DockAreaState` 序列化持久化；
//! - 在桌面端（macOS / Windows / Linux）支持鼠标即拖与跨窗拖出（`on_panel_drop_outside`）；
//!   在 iPad / 触控屏支持长按拖拽并在宽度低于 `600pt`（或显式 `compact(true)`）时自动切换为单组 + 抽屉/底部面板布局，
//!   同时保留原布局数据与各面板运行状态。

use crate::{theme::theme, ui::SafeAreaEdges};
pub use nsh_base::dock::{
    Dock, DockArea, DockAreaApi, DockAreaElement, DockAreaEvent, DockAreaLayout, DockAreaProps,
    DockAreaState, DockDropIndicator, DockInfo, DockLayout, DockNode, DockPanel, DockPanelOptions,
    DockPlacement, DockRegion, DockSizing, DockState, DockTab, DockTarget, DropPlaceholderBounds,
    NodeId, PaneTree, PanelBuilder, PanelId, PanelInfo, PanelKeys, PanelSource, PanelState,
};
use nsh_core::prelude::*;

fn node_contains_panel(node: &DockNode, panel_id: &str) -> bool {
    match node {
        DockNode::Tabs { panels, .. } => panels.iter().any(|p| p.as_str() == panel_id),
        DockNode::Split { children, .. } => children
            .iter()
            .any(|child| node_contains_panel(child, panel_id)),
    }
}

/// 查询指定面板当前所在的停靠区域（`Left` / `Right` / `Bottom` / `Center`）。
///
/// 适合在 `DockArea` 满宽全出血布局时，仅让左侧栏/右侧栏/底栏内部内容避让屏幕对应边缘的安全区，
/// 而保持停靠栏背景与分割线直达屏幕边缘。
pub fn dock_panel_placement(layout: &DockAreaLayout, panel_id: &str) -> DockPlacement {
    if layout
        .left
        .as_ref()
        .is_some_and(|r| node_contains_panel(&r.layout, panel_id))
    {
        return DockPlacement::Left;
    }
    if layout
        .right
        .as_ref()
        .is_some_and(|r| node_contains_panel(&r.layout, panel_id))
    {
        return DockPlacement::Right;
    }
    if layout
        .bottom
        .as_ref()
        .is_some_and(|r| node_contains_panel(&r.layout, panel_id))
    {
        return DockPlacement::Bottom;
    }
    DockPlacement::Center
}

/// 返回指定停靠区域面向屏幕外侧边缘的安全区配置：
/// - `Left` → 仅左侧（[`SafeAreaEdges::LEFT`]）
/// - `Right` → 仅右侧（[`SafeAreaEdges::RIGHT`]）
/// - `Bottom` → 仅底部（[`SafeAreaEdges::BOTTOM`]）
/// - `Center` → 不避让（[`SafeAreaEdges::NONE`]）
pub const fn dock_placement_safe_edges(placement: DockPlacement) -> SafeAreaEdges {
    match placement {
        DockPlacement::Left => SafeAreaEdges::LEFT,
        DockPlacement::Right => SafeAreaEdges::RIGHT,
        DockPlacement::Bottom => SafeAreaEdges::BOTTOM,
        DockPlacement::Center => SafeAreaEdges::NONE,
    }
}

/// 创建预置 `nsh-components` 主题样式的自由停靠工作台 [`DockAreaElement`]。
///
/// 返回完整的 `nsh_base::dock::DockAreaElement`，可直接链式配置 `layout` / `default_layout`、
/// `locked`、`compact`、`panels`、`render_panel`、`render_tab`、`render_toolbar`、`render_dock`、
/// `component_ref(&dock_ref)` 与所有事件回调，并可按需覆盖任意部件的 `*_class` / `*_style`。
pub fn dock_area() -> DockAreaElement {
    nsh_base::dock::dock_area()
        .flex_1()
        .w_full()
        .h_full()
        .bg(|| theme().background)
        .text_color(|| theme().foreground)
        .group_class("bg-background overflow-hidden")
        .tab_bar_class("h-9 bg-sidebar border-b border-border px-1 items-center gap-0.5")
        .tab_class(
            "px-2.5 py-1.5 rounded-md text-xs font-medium text-muted-foreground hover:text-foreground hover:bg-accent/60 selected:bg-background selected:text-foreground",
        )
        .content_class("flex-1 bg-background")
        .handle_class("bg-border group-hover:bg-primary/60 group-active:bg-primary")
        .handle_thumb_class("w-1 h-5 rounded-full bg-muted-foreground/30 group-hover:bg-primary")
        .dock_class("bg-sidebar border-border")
        .drawer_class("bg-sidebar border-border")
        .sheet_class("bg-card border-t border-border rounded-t-xl")
        .backdrop_class("bg-black/35")
        .render_drop_indicator(|_: &DockDropIndicator| {
            view()
                .w_full()
                .h_full()
                .rounded(px(6.))
                .bg(|| theme().primary.opacity(0.16))
                .border_2()
                .border_color(|| theme().primary.opacity(0.8))
        })
        .render_drag_preview(|tab: &DockTab| {
            view()
                .px_3()
                .py(px(6.))
                .rounded(px(8.))
                .bg(|| theme().card)
                .border_1()
                .border_color(|| theme().primary.opacity(0.75))
                .child(
                    text(tab.panel.as_str().to_owned())
                        .text_size(px(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(|| theme().foreground),
                )
        })
}
