//! 移动端多选底部操作栏（`SelectionToolbar`）：
//! - iOS 26+：左右悬浮圆形液态玻璃按钮，中间区域 `PointerEvents::BoxNone` 保持列表可滚动、可点按；
//! - Android / 旧版 iOS / 桌面端 / Web：紧凑标准高度贴底操作栏，搭配 Ghost 风格按钮（破坏性操作使用红色），
//!   自动避让底部安全区，不撑高页面布局。

use crate::{
    theme::theme,
    ui::{self, SafeAreaEdges, SystemButtonStyle},
};
use nsh_core::prelude::*;
use std::rc::Rc;

/// 多选操作栏按钮的语义外观。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectionToolbarTone {
    /// 常规主色操作（例如「更多」「移动」）。
    #[default]
    Default,
    /// 破坏性操作（例如「删除」）：iOS 26+ 使用 `DestructiveGlass`，其他平台使用红色 Ghost 按钮。
    Destructive,
}

/// 多选底部操作栏容器构建器。
pub struct SelectionToolbar {
    leading: AnyElement,
    center: Option<AnyElement>,
    trailing: AnyElement,
    safe_area_edges: Reactive<SafeAreaEdges>,
}

/// 创建跨平台多选底部操作栏（传入左右两个动作槽位）。
pub fn selection_toolbar(
    leading: impl IntoElement,
    trailing: impl IntoElement,
) -> SelectionToolbar {
    SelectionToolbar {
        leading: leading.into_element(),
        center: None,
        trailing: trailing.into_element(),
        safe_area_edges: Reactive::Static(SafeAreaEdges::HORIZONTAL.with_bottom(true)),
    }
}

impl SelectionToolbar {
    /// 可选中间内容槽位（在非液态玻璃贴底栏中居中展示，例如「已选 2 项」）。
    pub fn center(mut self, center: impl IntoElement) -> Self {
        self.center = Some(center.into_element());
        self
    }

    /// 配置操作栏自动避让的安全区边（默认避让左、右、底；传入 [`SafeAreaEdges::NONE`] 可关闭自动避让）。
    pub fn safe_area_edges(mut self, edges: impl IntoReactive<SafeAreaEdges>) -> Self {
        self.safe_area_edges = edges.into_reactive();
        self
    }

    /// 快捷开关是否自动避让安全区（`false` 等价于 `.safe_area_edges(SafeAreaEdges::NONE)`）。
    pub fn respect_safe_area(mut self, enabled: bool) -> Self {
        self.safe_area_edges = Reactive::Static(if enabled {
            SafeAreaEdges::HORIZONTAL.with_bottom(true)
        } else {
            SafeAreaEdges::NONE
        });
        self
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
struct SelectionToolbarGlassHostProps {
    edges: Prop<SafeAreaEdges>,
    children: Prop<Children>,
}

#[component]
fn SelectionToolbarGlassHost(
    props: SelectionToolbarGlassHostProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let edges = props.edges;
    // iOS 26+ 左右圆钮独立悬浮，中间区域穿透触摸以保留列表滚动与点选，横屏自动避让左右安全区。
    view()
        .absolute()
        .left(px(0.))
        .right(px(0.))
        .bottom(move || edges.get().apply(cx.insets()).bottom + px(12.))
        .pl(move || edges.get().apply(cx.insets()).left + px(20.))
        .pr(move || edges.get().apply(cx.insets()).right + px(20.))
        .h(px(48.))
        .flex_row()
        .items_center()
        .justify_between()
        .pointer_events(PointerEvents::BoxNone)
        .child(props.children)
}

#[derive(Debug, Clone, PartialEq, Props)]
struct SelectionToolbarBarHostProps {
    edges: Prop<SafeAreaEdges>,
    children: Prop<Children>,
}

#[component]
fn SelectionToolbarBarHost(
    props: SelectionToolbarBarHostProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let edges = props.edges;
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .min_h(px(48.))
        .pl(move || edges.get().apply(cx.insets()).left + px(16.))
        .pr(move || edges.get().apply(cx.insets()).right + px(16.))
        .pt_1()
        .pb(move || edges.get().apply(cx.insets()).bottom + px(4.))
        .bg(|| theme().card)
        .border_t_1()
        .border_color(|| theme().border)
        .child(props.children)
}

impl IntoElement for SelectionToolbar {
    fn into_element(self) -> AnyElement {
        if ui::ios_glass_available() {
            selection_toolbar_glass_host()
                .edges(self.safe_area_edges)
                .child(self.leading)
                .child(self.trailing)
                .into_element()
        } else {
            let mut bar = selection_toolbar_bar_host()
                .edges(self.safe_area_edges)
                .child(self.leading);
            if let Some(center) = self.center {
                bar = bar.child(center);
            }
            bar.child(self.trailing).into_element()
        }
    }
}

/// 与 [`selection_toolbar`] 配套的跨平台动作按钮：
/// - iOS 26+：渲染 `48×48` 圆形液态玻璃符号按钮（`Glass` / `DestructiveGlass`）；
/// - Android / 旧版 iOS / 桌面端 / Web：渲染紧凑 Ghost 文字按钮（支持图标前缀与破坏性红色），
///   避免 Android 渲染为大号实心蓝圆球。
pub struct SelectionToolbarButton {
    label: SharedString,
    icon: Option<nsh_ui::IconName>,
    symbol: Option<&'static str>,
    tone: SelectionToolbarTone,
    disabled: Reactive<bool>,
    on_press: Rc<dyn Fn()>,
}

/// 创建配套多选底栏按钮。
pub fn selection_toolbar_button(
    label: impl Into<SharedString>,
    on_press: impl Fn() + 'static,
) -> SelectionToolbarButton {
    SelectionToolbarButton {
        label: label.into(),
        icon: None,
        symbol: None,
        tone: SelectionToolbarTone::Default,
        disabled: Reactive::Static(false),
        on_press: Rc::new(on_press),
    }
}

impl SelectionToolbarButton {
    /// 设置非 iOS 26 平台可选矢量图标。
    pub fn icon(mut self, icon: nsh_ui::IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// 设置 iOS 26+ 原生按钮使用的 SF Symbol（例如 `"ellipsis"`、`"trash"`）。
    pub fn symbol(mut self, symbol: &'static str) -> Self {
        self.symbol = Some(symbol);
        self
    }

    /// 设置按钮语义（常规主色 / 破坏性红色）。
    pub fn tone(mut self, tone: SelectionToolbarTone) -> Self {
        self.tone = tone;
        self
    }

    /// 设置是否禁用（支持静态 `bool` 或响应式闭包）。
    pub fn disabled(mut self, disabled: impl IntoReactive<bool>) -> Self {
        self.disabled = disabled.into_reactive();
        self
    }
}

impl IntoElement for SelectionToolbarButton {
    fn into_element(self) -> AnyElement {
        let on_press = self.on_press;
        let destructive = self.tone == SelectionToolbarTone::Destructive;
        let disabled = self.disabled;

        if ui::ios_glass_available() {
            let style = if destructive {
                SystemButtonStyle::DestructiveGlass
            } else {
                SystemButtonStyle::Glass
            };
            let symbol = self.symbol;
            return dynamic(move || {
                let press = on_press.clone();
                ui::system_button_with_size(
                    "",
                    style,
                    disabled.get(),
                    (48., 48.),
                    symbol,
                    move || press(),
                )
            })
            .into_element();
        }

        let fg = move || {
            if destructive {
                theme().destructive
            } else {
                theme().primary
            }
        };
        let label = self.label;
        let icon = self.icon;
        let press = on_press.clone();

        nsh_ui::button()
            .variant(nsh_ui::ButtonVariant::Ghost)
            .size(nsh_ui::Size::Md)
            .disabled(disabled)
            .accessibility_label(label.clone())
            .on_press(move |_: &_| press())
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(6.))
                    .when_some(icon, |v, name| {
                        v.child(
                            nsh_ui::icon()
                                .name(name)
                                .w(px(18.))
                                .h(px(18.))
                                .text_color(fg),
                        )
                    })
                    .child(
                        text(label)
                            .text_size(px(16.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(fg),
                    ),
            )
            .into_element()
    }
}
