//! 跨平台搜索栏组件（`SearchBar`）：
//! - 对标 VidHub / iOS 26 液态玻璃搜索交互：大圆角胶囊搜索框（前置放大镜 + 占位符 + 非空清除按钮），
//!   聚焦时右侧动态出现独立圆形 `×` 收起按钮（只挂载右侧按钮，不重建输入框、不丢失光标与输入状态）；
//! - 支持三种定位模式（[`SearchBarPlacement`]）：
//!   - `Inline`：常规流内联搜索栏（适合页面顶部、列表上方）；
//!   - `FloatingTop`：顶部悬浮玻璃胶囊，自动避让 `cx.insets().top`；
//!   - `FloatingBottom`：底部悬浮玻璃胶囊，基于 [`ui::keyboard_avoiding_bar`] 自动跟随键盘与安全区升降；
//! - iOS 26+ 自动使用 `GlassEffect::Regular` 液态玻璃，旧 iOS / Android / 桌面端 / Web 自动回退为圆角卡片表面。

use crate::{
    theme::theme,
    ui::{self, GlassEffect},
};
use nsh_core::{ReturnKeyType, prelude::*};
use std::rc::Rc;

/// 搜索栏的摆放与定位方式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SearchBarPlacement {
    /// 常规文档流内联（默认，适合页面顶部或列表上方）。
    #[default]
    Inline,
    /// 顶部悬浮，自动避让顶部导航栏/安全区 `cx.insets().top`。
    FloatingTop,
    /// 底部悬浮，自动跟随原生键盘动画并避让底部安全区。
    FloatingBottom,
}

/// 跨平台搜索栏构建器。
pub struct SearchBar {
    query: Signal<String>,
    placeholder: SharedString,
    placement: SearchBarPlacement,
    glass: bool,
    show_cancel_on_focus: bool,
    disabled: bool,
    on_submit: Option<Rc<dyn Fn(String)>>,
    on_clear: Option<Rc<dyn Fn()>>,
    on_cancel: Option<Rc<dyn Fn()>>,
}

/// 创建跨平台搜索栏（默认 `Inline` 内联胶囊形态，聚焦时右侧出现圆形 `×` 收起按钮）。
pub fn search_bar(query: Signal<String>, placeholder: impl Into<SharedString>) -> SearchBar {
    SearchBar {
        query,
        placeholder: placeholder.into(),
        placement: SearchBarPlacement::Inline,
        glass: true,
        show_cancel_on_focus: true,
        disabled: false,
        on_submit: None,
        on_clear: None,
        on_cancel: None,
    }
}

impl SearchBar {
    /// 设置搜索栏摆放模式（`Inline` / `FloatingTop` / `FloatingBottom`）。
    pub fn placement(mut self, placement: SearchBarPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// 在 iOS 26+ 上是否使用系统液态玻璃表面（默认 `true`；其他平台自动回退为卡片表面）。
    pub fn glass(mut self, enabled: bool) -> Self {
        self.glass = enabled;
        self
    }

    /// 聚焦或键盘展开时是否在右侧显示独立的圆形 `×` 收起按钮（默认 `true`）。
    pub fn show_cancel_on_focus(mut self, show: bool) -> Self {
        self.show_cancel_on_focus = show;
        self
    }

    /// 设置是否禁用输入。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 提交搜索回调（按下键盘搜索键/回车时触发）。
    pub fn on_submit(mut self, f: impl Fn(String) + 'static) -> Self {
        self.on_submit = Some(Rc::new(f));
        self
    }

    /// 点击输入框内部清除按钮回调。
    pub fn on_clear(mut self, f: impl Fn() + 'static) -> Self {
        self.on_clear = Some(Rc::new(f));
        self
    }

    /// 点击右侧圆形 `×` 收起按钮回调（组件会同步收起软键盘）。
    pub fn on_cancel(mut self, f: impl Fn() + 'static) -> Self {
        self.on_cancel = Some(Rc::new(f));
        self
    }
}

fn pill_surface(use_glass: bool, circular: bool) -> View {
    if use_glass && ui::ios_glass_available() {
        let v = ui::glass_effect(GlassEffect::Regular, true).rounded_full();
        if circular {
            v.items_center().justify_center()
        } else {
            v
        }
    } else {
        view()
            .rounded_full()
            .bg(|| theme().card)
            .border_1()
            .border_color(|| theme().border.opacity(0.75))
            .when(circular, |v| v.items_center().justify_center())
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
struct TopFloatingSearchHostProps {
    children: Prop<Children>,
}

#[component]
fn TopFloatingSearchHost(
    props: TopFloatingSearchHostProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    view()
        .absolute()
        .top(move || cx.insets().top + px(8.))
        .left(px(16.))
        .right(px(16.))
        .child(props.children)
}

impl IntoElement for SearchBar {
    fn into_element(self) -> AnyElement {
        let query = self.query;
        let placeholder = self.placeholder;
        let use_glass = self.glass;
        let show_cancel_on_focus = self.show_cancel_on_focus;
        let disabled = self.disabled;
        let on_submit = self.on_submit;
        let on_clear = self.on_clear;
        let on_cancel = self.on_cancel;
        let placement = self.placement;

        let focused = signal(false);
        let kb_visible = ui::keyboard_visible_debounced();
        let show_cancel = computed(move || {
            show_cancel_on_focus
                && (focused.get()
                    || (placement == SearchBarPlacement::FloatingBottom && kb_visible.get()))
        });

        let input_el = nsh_core::element::input()
            .flex_1()
            .min_w(px(0.))
            .h(px(36.))
            .text_size(px(16.))
            .text_color(|| theme().foreground)
            .placeholder(placeholder.to_string())
            .label(placeholder)
            .return_key_type(ReturnKeyType::Search)
            .disabled(disabled)
            .readonly(disabled)
            .value(move || query.get())
            .on_focus(move || focused.set(true))
            .on_blur(move || focused.set(false))
            .on_change(move |value: &str| query.set(value.to_owned()))
            .on_submit(move |value: &str| {
                nsh_core::element::dismiss_keyboard();
                if let Some(submit) = &on_submit {
                    submit(value.to_owned());
                }
            });

        let clear_btn = when(
            move || !disabled && !query.get().is_empty(),
            move || {
                let on_clear = on_clear.clone();
                nsh_ui::button()
                    .variant(nsh_ui::ButtonVariant::Ghost)
                    .size(nsh_ui::Size::Sm)
                    .icon_only(true)
                    .w(px(28.))
                    .h(px(28.))
                    .rounded_full()
                    .accessibility_label("清除搜索内容")
                    .on_press(move |_: &_| {
                        query.set(String::new());
                        if let Some(cb) = &on_clear {
                            cb();
                        }
                    })
                    .child(
                        nsh_ui::icon()
                            .name(nsh_ui::IconName::X)
                            .w(px(15.))
                            .h(px(15.))
                            .text_color(|| theme().muted_foreground),
                    )
            },
        );

        let pill = pill_surface(use_glass, false)
            .flex_1()
            .min_w(px(0.))
            .min_h(px(44.))
            .px(px(14.))
            .py(px(4.))
            .flex_row()
            .items_center()
            .gap(px(8.))
            .when(disabled, |v| v.opacity(0.5_f32))
            .child(
                nsh_ui::icon()
                    .name(nsh_ui::IconName::Search)
                    .w(px(18.))
                    .h(px(18.))
                    .text_color(|| theme().muted_foreground),
            )
            .child(input_el)
            .child(clear_btn);

        let cancel_btn = when(show_cancel, move || {
            let on_cancel = on_cancel.clone();
            pill_surface(use_glass, true).ml_2().size(px(44.)).child(
                nsh_ui::button()
                    .variant(nsh_ui::ButtonVariant::Ghost)
                    .icon_only(true)
                    .w_full()
                    .h_full()
                    .rounded_full()
                    .accessibility_label("收起搜索")
                    .on_press(move |_: &_| {
                        focused.set(false);
                        nsh_core::element::dismiss_keyboard();
                        if let Some(cb) = &on_cancel {
                            cb();
                        }
                    })
                    .child(
                        nsh_ui::icon()
                            .name(nsh_ui::IconName::X)
                            .w(px(20.))
                            .h(px(20.))
                            .text_color(|| theme().foreground),
                    ),
            )
        });

        let bar_row = view()
            .w_full()
            .flex_row()
            .items_center()
            .child(pill)
            .child(cancel_btn);

        match placement {
            SearchBarPlacement::Inline => bar_row.into_element(),
            SearchBarPlacement::FloatingTop => {
                top_floating_search_host().child(bar_row).into_element()
            }
            SearchBarPlacement::FloatingBottom => {
                ui::keyboard_avoiding_bar().child(bar_row).into_element()
            }
        }
    }
}
