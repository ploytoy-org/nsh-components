//! 跨平台搜索栏组件（`SearchBar`）：
//! - 对标 VidHub / iOS 26 搜索交互：圆角胶囊搜索框（前置放大镜 + 占位符 + 实心圆底白叉内联清除按钮），
//!   聚焦时右侧平滑出现独立圆形 `×` 收起按钮（可通过 [`SearchBar::show_cancel_on_focus`] 关闭；只挂载右侧按钮，不重建输入框）；
//! - 支持三种定位模式（[`SearchBarPlacement`]）：
//!   - `Inline`：常规流内联搜索栏（iOS 26+ 未聚焦采用柔和中性胶囊表面，聚焦时通过双层背景交叉淡入为液态玻璃材质，不重建输入框）；
//!   - `FloatingTop`：顶部悬浮玻璃胶囊，自动避让 `cx.insets().top`；
//!   - `FloatingBottom`：底部悬浮玻璃胶囊，基于 [`ui::keyboard_avoiding_bar`] 自动跟随键盘与安全区升降；
//! - 内联清除按钮采用非聚焦触控目标，避免点击时抢占输入框焦点或先收起键盘。

use crate::{
    theme::theme,
    ui::{self, GlassEffect},
};
use nsh_core::{
    AccessibilityRole, LayoutAnimation, LayoutCurve, LayoutTransition, ReturnKeyType,
    element::color, prelude::*,
};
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
    show_cancel_on_focus: Reactive<bool>,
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
        show_cancel_on_focus: Reactive::Static(true),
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

    /// 在 iOS 26+ 上是否使用系统液态玻璃表面（默认 `true`：`Inline` 聚焦时渐变为玻璃，`FloatingTop`/`FloatingBottom` 常驻玻璃）。
    pub fn glass(mut self, enabled: bool) -> Self {
        self.glass = enabled;
        self
    }

    /// 聚焦或键盘展开时是否在右侧显示独立的圆形 `×` 收起按钮（默认 `true`，支持静态 `bool` 或响应式信号）。
    pub fn show_cancel_on_focus(mut self, show: impl IntoReactive<bool>) -> Self {
        self.show_cancel_on_focus = show.into_reactive();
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

fn ios26_unfocused_fill() -> Hsla {
    color(AdaptiveColor::new(rgb(0xededf0), rgb(0x1f1f22)))
}

fn cancel_pill_surface(use_glass: bool, ios26: bool) -> View {
    if use_glass && ios26 {
        // 右侧收起按钮仅在聚焦态出现，iOS 26+ 统一采用液态玻璃圆钮（对标 VidHub）。
        ui::glass_effect(GlassEffect::Regular, true)
            .rounded_full()
            .items_center()
            .justify_center()
    } else {
        view()
            .rounded_full()
            .bg(|| theme().card)
            .border_1()
            .border_color(|| theme().border.opacity(0.75))
            .items_center()
            .justify_center()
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
        let ios26 = ui::ios_glass_available();

        let focused = signal(false);
        let kb_visible = ui::keyboard_visible_debounced();
        let show_cancel = computed(move || {
            show_cancel_on_focus.get()
                && (focused.get()
                    || (placement == SearchBarPlacement::FloatingBottom && kb_visible.get()))
        });

        // 首次挂载不触发动画；后续聚焦/失焦时平滑伸缩搜索胶囊并配合圆形 × 缩放淡入。
        let mounted = stored(false);
        let cancel_anim = animated_value(0.0_f32);
        effect(move || {
            let visible = show_cancel.get();
            if !mounted.get() {
                mounted.replace(true);
                cancel_anim.set(if visible { 1.0 } else { 0.0 });
                return;
            }
            if ios26 {
                let spring = Spring::new(260.0);
                nsh_core::element::animate_layout(LayoutAnimation::all(LayoutTransition::spring(
                    spring,
                )));
                cancel_anim.spring(if visible { 1.0 } else { 0.0 }, spring);
            } else {
                nsh_core::element::animate_layout(LayoutAnimation::all(LayoutTransition::new(
                    LayoutCurve::EaseInEaseOut,
                    180.0,
                )));
                cancel_anim.timing(if visible { 1.0 } else { 0.0 }, 180.0, Easing::EaseOut);
            }
        });

        // iOS 26+ 内联形态聚焦时，底层双背景平滑从柔和浅灰切换为液态玻璃，绝不重建输入框。
        let focus_mounted = stored(false);
        let focus_anim = animated_value(0.0_f32);
        effect(move || {
            let is_focused = focused.get();
            if !focus_mounted.get() {
                focus_mounted.replace(true);
                focus_anim.set(if is_focused { 1.0 } else { 0.0 });
                return;
            }
            if ios26 {
                focus_anim.spring(if is_focused { 1.0 } else { 0.0 }, Spring::new(260.0));
            } else {
                focus_anim.set(if is_focused { 1.0 } else { 0.0 });
            }
        });

        // 内联清除按钮出现/消失的轻柔缩放淡入动画（对标 VidHub）。
        let has_clear = computed(move || !disabled && !query.get().is_empty());
        let clear_mounted = stored(false);
        let clear_anim = animated_value(if has_clear.get_untracked() { 1.0 } else { 0.0 });
        effect(move || {
            let visible = has_clear.get();
            if !clear_mounted.get() {
                clear_mounted.replace(true);
                clear_anim.set(if visible { 1.0 } else { 0.0 });
                return;
            }
            clear_anim.timing(if visible { 1.0 } else { 0.0 }, 150.0, Easing::EaseOut);
        });

        // iOS 26+ 对齐原生 44pt 液态玻璃按钮与 VidHub 搜索框体量（46pt 高 + 17pt 字体 + 19pt 图标），
        // 避免液态玻璃内收边让搜索栏显得偏瘦；iOS 26 以下与 Android 保持现有 44pt 比例。
        let pill_height = if ios26 { px(46.) } else { px(44.) };
        let input_height = px(36.);
        let text_size = if ios26 { px(17.) } else { px(16.) };
        let search_icon_size = if ios26 { px(19.) } else { px(18.) };
        let cancel_icon_size = px(20.);
        let clear_hit_size = if ios26 { px(30.) } else { px(28.) };
        let clear_badge_size = if ios26 { px(20.) } else { px(18.) };
        let clear_icon_size = if ios26 { px(12.) } else { px(11.) };

        let input_el = nsh_core::element::input()
            .flex_1()
            .min_w(px(0.))
            .h(input_height)
            .text_size(text_size)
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

        // 对标 VidHub / iOS 原生清除键：深色实心小圆底 + 白色 ×，使用非聚焦触控目标，
        // 保证软键盘展开时首击即可清除文本而不抢占输入框焦点。
        let clear_btn = {
            let on_clear = on_clear.clone();
            view()
                .w(clear_hit_size)
                .h(clear_hit_size)
                .mr(px(-4.))
                .items_center()
                .justify_center()
                .focusable(false)
                .role(AccessibilityRole::Button)
                .label("清除搜索内容")
                .pointer_events(move || {
                    if has_clear.get() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .bind_opacity(&clear_anim)
                .bind_scale(&clear_anim.interpolate(&[0.0, 1.0], &[0.55, 1.0]))
                .on_press(move || {
                    if !has_clear.get_untracked() {
                        return;
                    }
                    query.set(String::new());
                    if let Some(cb) = &on_clear {
                        cb();
                    }
                })
                .child(
                    view()
                        .size(clear_badge_size)
                        .rounded_full()
                        .bg(|| theme().foreground.opacity(0.75))
                        .items_center()
                        .justify_center()
                        .child(
                            nsh_ui::icon()
                                .name(nsh_ui::IconName::X)
                                .w(clear_icon_size)
                                .h(clear_icon_size)
                                .text_color(|| theme().background),
                        ),
                )
        };

        let pill_inner = view()
            .w_full()
            .h_full()
            .px(if ios26 { px(16.) } else { px(14.) })
            .flex_row()
            .items_center()
            .gap(if ios26 { px(9.) } else { px(8.) })
            .child(
                nsh_ui::icon()
                    .name(nsh_ui::IconName::Search)
                    .w(search_icon_size)
                    .h(search_icon_size)
                    .text_color(|| theme().muted_foreground),
            )
            .child(input_el)
            .child(clear_btn);

        let pill = if ios26 && use_glass && placement == SearchBarPlacement::Inline {
            // 内联形态：未聚焦柔和中性实底，聚焦后交叉淡入液态玻璃背景，输入框保持挂载不丢焦点。
            view()
                .relative()
                .flex_1()
                .min_w(px(0.))
                .h(pill_height)
                .rounded_full()
                .when(disabled, |v| v.opacity(0.5_f32))
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .rounded_full()
                        .bg(ios26_unfocused_fill)
                        .border_1()
                        .border_color(|| theme().border.opacity(0.25))
                        .pointer_events(PointerEvents::None)
                        .bind_opacity(&focus_anim.interpolate(&[0.0, 1.0], &[1.0, 0.0])),
                )
                .child(
                    ui::glass_effect(GlassEffect::Regular, true)
                        .absolute()
                        .inset_0()
                        .rounded_full()
                        .pointer_events(PointerEvents::None)
                        .bind_opacity(&focus_anim),
                )
                .child(pill_inner)
        } else if ios26 && use_glass {
            ui::glass_effect(GlassEffect::Regular, true)
                .flex_1()
                .min_w(px(0.))
                .h(pill_height)
                .rounded_full()
                .when(disabled, |v| v.opacity(0.5_f32))
                .child(pill_inner)
        } else if ios26 {
            view()
                .flex_1()
                .min_w(px(0.))
                .h(pill_height)
                .rounded_full()
                .bg(ios26_unfocused_fill)
                .border_1()
                .border_color(|| theme().border.opacity(0.35))
                .when(disabled, |v| v.opacity(0.5_f32))
                .child(pill_inner)
        } else {
            view()
                .flex_1()
                .min_w(px(0.))
                .h(pill_height)
                .rounded_full()
                .bg(|| theme().card)
                .border_1()
                .border_color(|| theme().border.opacity(0.75))
                .when(disabled, |v| v.opacity(0.5_f32))
                .child(pill_inner)
        };

        let cancel_btn = when(show_cancel, move || {
            let on_cancel = on_cancel.clone();
            cancel_pill_surface(use_glass, ios26)
                .ml_2()
                .size(pill_height)
                .bind_opacity(&cancel_anim)
                .bind_scale(&cancel_anim.interpolate(&[0.0, 1.0], &[0.76, 1.0]))
                .child(
                    view()
                        .w_full()
                        .h_full()
                        .rounded_full()
                        .items_center()
                        .justify_center()
                        .focusable(false)
                        .role(AccessibilityRole::Button)
                        .label("收起搜索")
                        .on_press(move || {
                            focused.set(false);
                            nsh_core::element::dismiss_keyboard();
                            if let Some(cb) = &on_cancel {
                                cb();
                            }
                        })
                        .child(
                            nsh_ui::icon()
                                .name(nsh_ui::IconName::X)
                                .w(cancel_icon_size)
                                .h(cancel_icon_size)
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
