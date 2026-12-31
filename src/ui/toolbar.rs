//! 主题化工具栏组件（`Toolbar` / `ToolbarGroup` / `ToolbarSeparator`）：
//! - 基于官方 `nsh_base::Toolbar` 体系，完整保留 WAI-ARIA 方向键焦点漫游（水平左右键 / 垂直上下键 / Home / End）；
//! - 提供 `Surface`（卡片描边）、`Glass`（iOS 26+ 液态玻璃 / 其他平台半透明卡片）与 `Ghost`（无边框透明）三种外观。

use crate::{
    theme::theme,
    ui::{self, GlassEffect},
};
use nsh_core::{geometry::Axis, prelude::*};

/// 工具栏外观变体。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum ToolbarVariant {
    /// 带描边的卡片表面（默认，适合桌面与常规面板工具栏）。
    #[default]
    Surface,
    /// iOS 26+ 使用液态玻璃胶囊表面，其他平台回退为带阴影卡片表面。
    Glass,
    /// 透明无边框容器，仅提供布局与方向键漫游。
    Ghost,
}

/// [`Toolbar`] 属性。
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarProps {
    /// 排列与方向键漫游方向（默认水平 `Axis::Horizontal`）。
    #[prop(default = Axis::Horizontal)]
    pub axis: Prop<Axis>,
    /// 外观变体（默认 `ToolbarVariant::Surface`）。
    #[prop(default)]
    pub variant: Prop<ToolbarVariant>,
    /// 是否禁用整组工具栏。
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// 辅助功能标签（例如 `"编辑格式"`）。
    pub accessibility_label: Prop<Option<SharedString>>,
    /// 工具栏子项。
    pub children: Prop<Children>,
}

/// 主题化工具栏（内置 `nsh_base::Toolbar` WAI-ARIA 方向键焦点漫游）。
#[component]
pub fn Toolbar(props: ToolbarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let axis = props.axis.get_untracked();
    let variant = props.variant;
    let disabled = props.disabled;
    let inner = nsh_base::toolbar()
        .axis(axis)
        .disabled(disabled)
        .accessibility_label(props.accessibility_label)
        .gap_1()
        .items_center()
        .when(axis == Axis::Horizontal, |v| v.flex_row())
        .when(axis == Axis::Vertical, |v| v.flex_col())
        .when(disabled.get_untracked(), |v| v.opacity(0.5_f32))
        .child(props.children);

    let v = variant.get_untracked();
    match v {
        ToolbarVariant::Glass if ui::ios_glass_available() => {
            ui::glass_effect(GlassEffect::Regular, true)
                .rounded_full()
                .px_2()
                .py_1()
                .child(inner)
                .into_element()
        }
        ToolbarVariant::Glass => view()
            .rounded_full()
            .px_2()
            .py_1()
            .bg(|| theme().card)
            .border_1()
            .border_color(|| theme().border)
            .shadow_sm()
            .child(inner)
            .into_element(),
        ToolbarVariant::Surface => view()
            .rounded(|| theme().radius)
            .px_2()
            .py_1()
            .bg(|| theme().card)
            .border_1()
            .border_color(|| theme().border)
            .child(inner)
            .into_element(),
        ToolbarVariant::Ghost => inner.into_element(),
    }
}

/// [`ToolbarGroup`] 属性。
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarGroupProps {
    /// 是否禁用本分组。
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// 分组辅助功能标签（例如 `"对齐方式"`）。
    pub accessibility_label: Prop<Option<SharedString>>,
    /// 分组内子控件。
    pub children: Prop<Children>,
}

/// 工具栏内的一组相关动作（复用 `nsh_base::ToolbarGroup`）。
#[component]
pub fn ToolbarGroup(props: ToolbarGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    nsh_base::toolbar_group()
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .items_center()
        .gap_1()
        .child(props.children)
}

/// [`ToolbarSeparator`] 属性。
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolbarSeparatorProps {
    /// 是否为垂直工具栏中的横向分割线（默认 `false`，即水平工具栏中的竖线）。
    #[prop(default)]
    pub vertical_toolbar: Prop<bool>,
}

/// 工具栏分组之间的细分割线（复用 `nsh_base::ToolbarSeparator`，不参与焦点漫游）。
#[component]
pub fn ToolbarSeparator(props: ToolbarSeparatorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let horizontal_rule = props.vertical_toolbar.get_untracked();
    nsh_base::toolbar_separator()
        .when(horizontal_rule, |v| v.w(px(20.)).h(px(1.)).my_1())
        .when(!horizontal_rule, |v| v.w(px(1.)).h(px(18.)).mx_1())
        .bg(|| theme().border)
}
