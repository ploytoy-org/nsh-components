//! 跨平台一体化自定义标题栏与顶栏菜单条：
//! - 桌面端（macOS / Windows / Linux）底层委托 `nsh_base::TitleBar`，配合
//!   `TitleBarStyle::Hidden` + `TitleBarControls::System` 自动避让系统原生窗口控制按钮
//!   （macOS 左上角红绿灯、Windows 右上角 `— □ ✕` 含 Win11 悬停分屏、Linux GTK 按钮），
//!   空白区域天然支持窗口拖拽与双击最大化；
//! - 移动端（如 iPad 桌面工作台布局）与 Web 端平滑退化为水平三段式顶栏容器；
//! - [`TitleMenuBar`] 面向 Windows / Linux 与 iPad 桌面模式，用统一的 [`TitleMenuSection`]
//!   渲染纯 Rust 顶栏菜单条（点击后按平台默认或显式设置弹出原生/共享下拉菜单）。

use crate::{
    theme::theme,
    ui::{self, DropdownItem},
};
use nsh_core::{element::os, overlay::Align, prelude::*};

/// [`TitleBar`] 属性。
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TitleBarProps {
    /// 顶栏最小高度（默认 `36pt`）。
    #[prop(default = px(36.))]
    pub height: Prop<Points>,
    /// 左侧插槽（Windows/Linux/iPad 放置应用图标与标题菜单条，macOS 自动在红绿灯右侧展开）。
    pub leading: Prop<Option<Slot>>,
    /// 正中插槽（通常放置居中的窗口标题）。
    pub center: Prop<Option<Slot>>,
    /// 右侧插槽（放置主/辅侧栏显隐开关、窗口置顶按钮等；Windows 自动避让系统控制按钮）。
    pub trailing: Prop<Option<Slot>>,
    /// 是否显示底部分割线（默认 `true`）。
    #[prop(default = true)]
    pub bordered: Prop<bool>,
    /// 桌面端是否启用原生标题栏避让与窗口拖拽（默认 `true`）。
    #[prop(default = true)]
    pub draggable: Prop<bool>,
}

/// 跨平台三段式一体化顶栏组件。
#[component]
pub fn TitleBar(props: TitleBarProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let height = props.height;
    let bordered = props.bordered;
    let leading = props.leading;
    let center = props.center;
    let trailing = props.trailing;

    let inner = view()
        .flex_1()
        .flex_row()
        .items_center()
        .px_3()
        .gap_2()
        .min_w(px(0.))
        .child(
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .justify_start()
                .gap_2()
                .min_w(px(0.))
                .child(leading.place(|slot| slot)),
        )
        .child(
            view()
                .flex_shrink_0()
                .flex_row()
                .items_center()
                .justify_center()
                .px_2()
                .child(center.place(|slot| slot)),
        )
        .child(
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .justify_end()
                .gap_1()
                .min_w(px(0.))
                .child(trailing.place(|slot| slot)),
        );

    let use_desktop_bar = os().is_desktop() && props.draggable.get_untracked();
    if use_desktop_bar {
        nsh_base::title_bar()
            .w_full()
            .min_h(move || Length::from(height.get()))
            .bg(|| theme().sidebar)
            .text_color(|| theme().foreground)
            .when(bordered.get_untracked(), |v| {
                v.border_b_1().border_color(|| theme().border)
            })
            .child(inner)
            .into_element()
    } else {
        view()
            .w_full()
            .flex_row()
            .items_center()
            .flex_shrink(0.0)
            .min_h(move || Length::from(height.get()))
            .bg(|| theme().sidebar)
            .text_color(|| theme().foreground)
            .when(bordered.get_untracked(), |v| {
                v.border_b_1().border_color(|| theme().border)
            })
            .child(inner)
            .into_element()
    }
}

/// 顶栏内联菜单条的单个一级菜单分组（如「文件」「编辑」「视图」）。
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct TitleMenuSection {
    /// 稳定分组标识。
    pub id: SharedString,
    /// 一级菜单标题。
    pub label: SharedString,
    /// 展开后的菜单项列表（空列表会自动隐藏该分组）。
    #[prop(default)]
    pub items: Vec<DropdownItem>,
    /// 是否禁用该分组触发器。
    #[prop(default)]
    pub disabled: bool,
}

impl TitleMenuSection {
    /// 创建一个新的一级菜单分组。
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: Vec::new(),
            disabled: false,
        }
    }

    /// 设置该分组下的下拉菜单项。
    pub fn items(mut self, items: Vec<DropdownItem>) -> Self {
        self.items = items;
        self
    }

    /// 设置是否禁用该分组。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// [`TitleMenuBar`] 属性。
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TitleMenuBarProps {
    /// 一级菜单分组列表。
    #[prop(default)]
    pub sections: Prop<Vec<TitleMenuSection>>,
    /// 是否强制使用原生弹出菜单；省略时遵循全局 `ui::menu_defaults()`。
    #[prop(default)]
    pub native: Prop<Option<bool>>,
}

/// [`TitleMenuBar`] 事件。
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TitleMenuBarEvent {
    /// 用户选中某个菜单项，返回对应 [`DropdownItem::id`]。
    #[args(id)]
    Select(SharedString),
}

/// 顶栏内联菜单条（用于 Windows / Linux 一体化标题栏以及 iPad / 平板桌面布局）。
#[component]
pub fn TitleMenuBar(props: TitleMenuBarProps, cx: Scope<TitleMenuBarEvent>) -> impl IntoElement {
    let sections = props.sections;
    let native = props.native;

    dynamic(move || {
        let items = sections.get();
        let mut bar = view().flex_row().items_center().gap(px(2.));
        for section in items {
            if section.items.is_empty() {
                continue;
            }
            let label = section.label.clone();
            let disabled = section.disabled;
            let trigger = view()
                .px_2()
                .py(px(4.))
                .rounded(px(6.))
                .cursor(if disabled {
                    Cursor::Default
                } else {
                    Cursor::Pointer
                })
                .child(
                    text(label.clone())
                        .text_size(px(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || {
                            if disabled {
                                theme().muted_foreground
                            } else {
                                theme().foreground
                            }
                        }),
                );

            bar = bar.child(
                ui::dropdown()
                    .label(label)
                    .items(section.items)
                    .native(native)
                    .disabled(disabled)
                    .trigger_arrow(false)
                    .placement(Placement::Bottom)
                    .align(Align::Start)
                    .check_start(true)
                    .trigger(trigger)
                    .on_select(move |id: &SharedString| {
                        cx.emit(TitleMenuBarEvent::Select(id.clone()));
                    }),
            );
        }
        bar.into_element()
    })
}
