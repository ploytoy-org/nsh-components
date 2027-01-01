//! 跨平台底部导航栏：
//! - iOS / Android 默认直接使用 NSH 原生系统 `nsh_core::mobile::TabBar`
//!   （iOS 26+ 自动呈现 Liquid Glass 悬浮胶囊 `UITabBar`，iOS 15~18 呈现系统毛玻璃 `UITabBar`，
//!   Android 呈现 Material 3 Expressive Navigation Bar，并自动联动 `nav_stack` push 隐藏）；
//! - 桌面端、Web 端或显式开启 `.fallback(true)` 时，自动回退为主题化悬浮胶囊底栏，
//!   确保桌面窄窗运行移动布局与 Web 预览均完整可用。

use crate::{theme::theme, ui::SafeAreaEdges};
pub use nsh_core::mobile::{TabBarItem, TabIcon, TabLabelVisibility};
use nsh_core::{
    element::{AccessibilityRole, ImageSrc, os},
    platform::Os,
    prelude::*,
};

/// [`TabBar`] 属性。
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabBarProps {
    /// 按显示顺序排列的导航标签项。
    #[prop(default)]
    pub items: Prop<Vec<TabBarItem>>,
    /// 当前选中标签的下标（受控，越界表示无选中项）。
    #[prop(default)]
    pub selected_index: Prop<u32>,
    /// 是否隐藏底栏（隐藏时不占位也不拦截点击）。
    #[prop(default)]
    pub hidden: Prop<bool>,
    /// 是否在图标下方显示文字标题（默认显示）。
    #[prop(default)]
    pub label_visibility: Prop<TabLabelVisibility>,
    /// 移动端切换标签时是否触发选择触感（默认开启）。
    #[prop(default = true)]
    pub haptics: Prop<bool>,
    /// 预留配置：向下滚动时自动最小化收起底栏。
    ///
    /// 说明：iOS 26 的自动滚动收起依赖控制器级 `UITabBarController.tabBarMinimizeBehavior`，
    /// 当前 NSH `0.12.0` 内置 `mobile::TabBar` 封装的是独立 `UITabBar` 视图，暂不原生支持该行为。
    /// 此配置位提前保留，待上游或平台桥接支持后调用方可零改动开启。
    #[prop(default)]
    pub minimize_on_scroll: Prop<bool>,
    /// 强制使用跨平台自绘胶囊回退样式（默认 `false`，移动端优先走系统原生 `TabBar`）。
    #[prop(default)]
    pub fallback: Prop<bool>,
    /// 回退胶囊底栏自动避让的安全区边（默认仅左右 [`SafeAreaEdges::HORIZONTAL`]；传入 [`SafeAreaEdges::NONE`] 可关闭）。
    #[prop(default = SafeAreaEdges::HORIZONTAL)]
    pub safe_area_edges: Prop<SafeAreaEdges>,
}

/// [`TabBar`] 事件。
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabBarEvent {
    /// 用户切换至目标标签下标。
    #[args(index)]
    Change(u32),
}

/// 当前环境是否应挂载系统原生 `TabBar`。
pub fn uses_native_tab_bar() -> bool {
    matches!(os(), Os::Ios | Os::Android)
}

fn tab_svg_markup(item: &TabBarItem, selected: bool) -> Option<&SharedString> {
    let icon = if selected {
        item.selected_icon.as_ref().or(item.icon.as_ref())
    } else {
        item.icon.as_ref()
    };
    match icon {
        Some(TabIcon::Svg(markup)) | Some(TabIcon::SvgWithFallback { markup, .. }) => Some(markup),
        _ => None,
    }
}

fn fallback_tab_item(
    index: u32,
    item: TabBarItem,
    selected_index: Prop<u32>,
    label_visibility: Prop<TabLabelVisibility>,
    haptics: Prop<bool>,
    cx: Scope<TabBarEvent>,
) -> impl IntoElement {
    let title = item.title.clone();
    let badge = item.badge.clone();
    let is_selected = move || selected_index.get() == index;

    let mut content = view()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(2.))
        .min_w(px(56.))
        .px_3()
        .py(px(6.))
        .rounded_full()
        .bg(move || {
            if is_selected() {
                theme().secondary
            } else {
                AdaptiveColor::from(rgba(0x00000000))
            }
        });

    let icon_row = view()
        .relative()
        .flex_row()
        .items_center()
        .justify_center()
        .child(dynamic(move || {
            let selected = is_selected();
            if let Some(markup) = tab_svg_markup(&item, selected) {
                svg(ImageSrc::svg_markup(markup.as_ref()))
                    .size(px(18.))
                    .text_color(move || {
                        if selected {
                            theme().primary
                        } else {
                            theme().muted_foreground
                        }
                    })
                    .accessibility_elements_hidden(true)
                    .into_element()
            } else {
                view().hidden().into_element()
            }
        }))
        .when_some(badge, |v, badge_text| {
            if badge_text.is_empty() {
                v.child(
                    view()
                        .size(px(6.))
                        .rounded_full()
                        .bg(|| theme().destructive)
                        .ml(px(2.)),
                )
            } else {
                v.child(
                    view()
                        .px(px(5.))
                        .py(px(1.))
                        .ml(px(3.))
                        .rounded_full()
                        .bg(|| theme().destructive)
                        .child(
                            text(badge_text)
                                .text_size(px(10.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(|| theme().primary_foreground),
                        ),
                )
            }
        });

    content = content.child(icon_row).child(when(
        move || label_visibility.get() == TabLabelVisibility::Visible,
        {
            let title = title.clone();
            move || {
                text(title.clone())
                    .text_size(px(11.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || {
                        if is_selected() {
                            theme().primary
                        } else {
                            theme().muted_foreground
                        }
                    })
            }
        },
    ));

    view()
        .role(AccessibilityRole::Tab)
        .label(title)
        .accessibility_state(move || AccessibilityState {
            selected: is_selected(),
            ..Default::default()
        })
        .cursor(Cursor::Pointer)
        .on_press(move || {
            if selected_index.get_untracked() == index {
                return;
            }
            if cfg!(any(target_os = "ios", target_os = "android")) && haptics.get_untracked() {
                crate::haptics::selection();
            }
            cx.emit(TabBarEvent::Change(index));
        })
        .child(content)
}

/// 跨平台底部导航栏组件。
#[component]
pub fn TabBar(props: TabBarProps, cx: Scope<TabBarEvent>) -> impl IntoElement {
    let _minimize_hint = props.minimize_on_scroll;
    let use_native = !props.fallback.get_untracked() && uses_native_tab_bar();

    if use_native {
        let haptics = props.haptics;
        let selected_index = props.selected_index;
        if os() == Os::Android {
            // Android 上 `nsh_core::mobile::tab_bar().hidden(true)` 仅隐藏原生视图内容，
            // 仍会保留约 80dp 的 Taffy 布局占位；显式切到 `view().hidden()` 让多选底栏或编辑页真正贴底。
            let items = props.items;
            let hidden = props.hidden;
            let label_visibility = props.label_visibility;
            return dynamic(move || {
                if hidden.get() {
                    return view().hidden().into_element();
                }
                nsh_core::mobile::tab_bar()
                    .items(items)
                    .selected_index(selected_index)
                    .hidden(false)
                    .label_visibility(label_visibility)
                    .on_change(move |index: &u32| {
                        if selected_index.get_untracked() == *index {
                            return;
                        }
                        if cfg!(any(target_os = "ios", target_os = "android"))
                            && haptics.get_untracked()
                        {
                            crate::haptics::selection();
                        }
                        cx.emit(TabBarEvent::Change(*index));
                    })
                    .into_element()
            })
            .into_element();
        }
        return nsh_core::mobile::tab_bar()
            .items(props.items)
            .selected_index(selected_index)
            .hidden(props.hidden)
            .label_visibility(props.label_visibility)
            .on_change(move |index: &u32| {
                if selected_index.get_untracked() == *index {
                    return;
                }
                if cfg!(any(target_os = "ios", target_os = "android")) && haptics.get_untracked() {
                    crate::haptics::selection();
                }
                cx.emit(TabBarEvent::Change(*index));
            })
            .into_element();
    }

    let items = props.items;
    let selected_index = props.selected_index;
    let hidden = props.hidden;
    let label_visibility = props.label_visibility;
    let haptics = props.haptics;
    let safe_edges = props.safe_area_edges;

    dynamic(move || {
        if hidden.get() {
            return view().hidden().into_element();
        }
        let entries = items.get();
        if entries.is_empty() {
            return view().hidden().into_element();
        }

        let bar = if crate::ui::glass_available() {
            crate::ui::glass_effect(crate::ui::GlassEffect::Regular, true)
        } else {
            // 非液态玻璃平台（Android / 旧 iOS / 桌面 / Web）采用高可读半透明胶囊表面，
            // 叠加在滚动视图上方时可轻微透出底层滚动内容，视觉上与悬浮胶囊形态统一。
            view()
                .bg(|| nsh_core::element::color(theme().card).opacity(0.88))
                .text_color(|| theme().card_foreground)
                .border_1()
                .border_color(|| theme().border.opacity(0.75))
        }
        .rounded_full()
        .flex_row()
        .items_center()
        .justify_around()
        .px_2()
        .py(px(6.))
        .gap_1()
        // 阻止推入导航页中的横向拖动手势穿透到 iOS 26 全屏内容侧滑返回。
        .when(cfg!(target_os = "ios"), |v| {
            v.claim_touches(TouchClaim::on_pan(
                nsh_core::PanActivation::default().active_offset_x(px(2.)),
            ))
        })
        .children(entries.into_iter().enumerate().map(|(i, item)| {
            fallback_tab_item(
                i as u32,
                item,
                selected_index,
                label_visibility,
                haptics,
                cx,
            )
        }));

        view()
            .w_full()
            .pl(move || safe_edges.get().apply(cx.insets()).left + px(16.))
            .pr(move || safe_edges.get().apply(cx.insets()).right + px(16.))
            .pb(move || safe_edges.get().apply(cx.insets()).bottom + px(12.))
            .pt_1()
            .items_center()
            .pointer_events(PointerEvents::BoxNone)
            .child(bar)
            .into_element()
    })
    .into_element()
}
