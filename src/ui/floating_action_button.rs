//! 移动端悬浮主操作按钮（FAB）：
//! - iOS 26+：默认使用系统原生透明 `Glass` 液态玻璃圆形按钮（与顶栏按钮及悬浮胶囊 `UITabBar` 视觉一体，可通过 [`FloatingActionButton::glass_prominent`] 切换为强调态 `ProminentGlass`）；
//! - iOS 15~18：自动回退为系统原生 `Filled` 主题色圆形按钮并叠加底部安全区；
//! - Android / 桌面端 / Web：渲染主题主色圆形按钮并内置白色矢量图标（避免 `system_button` 在 Android 忽略 SF Symbol 导致无图标）。

use crate::{
    theme::theme,
    ui::{self, SafeAreaEdges, SystemButtonStyle},
};
use nsh_core::{element::ImageSrc, prelude::*};
use std::rc::Rc;

/// 跨平台 FAB 图标来源（供 Android / 桌面端 / Web 渲染；iOS 原生优先使用 `.symbol(...)`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FabIcon {
    /// 使用 `nsh-ui` 内置 Lucide 图标名。
    Icon(nsh_ui::IconName),
    /// 使用自定义单色 SVG 源码（`currentColor` 跟随 `primary_foreground` 着色）。
    Svg(&'static str),
}

impl From<nsh_ui::IconName> for FabIcon {
    fn from(icon: nsh_ui::IconName) -> Self {
        Self::Icon(icon)
    }
}

/// 跨平台悬浮主操作按钮构建器。
pub struct FloatingActionButton {
    icon: FabIcon,
    symbol: Option<&'static str>,
    accessibility_label: SharedString,
    size: Points,
    icon_size: Points,
    right: Points,
    above_tab_bar: bool,
    glass_prominent: bool,
    disabled: bool,
    positioned: bool,
    safe_area_edges: Reactive<SafeAreaEdges>,
    on_press: Rc<dyn Fn()>,
}

/// 创建悬浮主操作按钮，默认绝对定位于父容器右下角并避让底部 `TabBar`。
pub fn floating_action_button(
    icon: impl Into<FabIcon>,
    accessibility_label: impl Into<SharedString>,
    on_press: impl Fn() + 'static,
) -> FloatingActionButton {
    FloatingActionButton {
        icon: icon.into(),
        symbol: None,
        accessibility_label: accessibility_label.into(),
        size: px(52.),
        icon_size: px(22.),
        right: px(20.),
        above_tab_bar: true,
        glass_prominent: false,
        disabled: false,
        positioned: true,
        safe_area_edges: Reactive::Static(SafeAreaEdges::RIGHT.with_bottom(true)),
        on_press: Rc::new(on_press),
    }
}

impl FloatingActionButton {
    /// 设置 iOS / macOS 原生按钮使用的 SF Symbol 名称（例如 `"square.and.pencil"`、`"plus"`）。
    pub fn symbol(mut self, symbol: &'static str) -> Self {
        self.symbol = Some(symbol);
        self
    }

    /// 设置按钮直径（默认 `52pt`）。
    pub fn size(mut self, size: Points) -> Self {
        self.size = size;
        self
    }

    /// 设置非 iOS 平台矢量图标尺寸（默认 `22pt`）。
    pub fn icon_size(mut self, size: Points) -> Self {
        self.icon_size = size;
        self
    }

    /// 设置距右侧边缘的距离（默认 `20pt`）。
    pub fn right(mut self, right: Points) -> Self {
        self.right = right;
        self
    }

    /// 指示页面底部是否存在常驻 `TabBar`（默认 `true`）。
    /// - `true`：iOS 26+ 距底 `74pt + 窗口底部安全区`（竖屏 `108pt` / 横屏 `95pt`）；iOS 15~18 距底 `65pt + safe_area`；Android / 桌面端位于内容区底部上方 `18pt`；
    /// - `false`：各端统一距底 `18pt + safe_area`。
    pub fn above_tab_bar(mut self, above_tab_bar: bool) -> Self {
        self.above_tab_bar = above_tab_bar;
        self
    }

    /// iOS 26+ 是否使用强调底色液态玻璃（`ProminentGlass`）；默认 `false`，使用透明液态玻璃圆钮（`Glass`）配主题色图标。
    pub fn glass_prominent(mut self, prominent: bool) -> Self {
        self.glass_prominent = prominent;
        self
    }

    /// 设置是否禁用点击。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 设为 `false` 时仅渲染按钮本体，不附带右下角绝对定位（适合嵌入自定义容器或组件预览）。
    pub fn positioned(mut self, positioned: bool) -> Self {
        self.positioned = positioned;
        self
    }

    /// 配置绝对定位时自动避让的安全区边（默认避让右侧与底部；传入 [`SafeAreaEdges::NONE`] 可关闭自动避让）。
    pub fn safe_area_edges(mut self, edges: impl IntoReactive<SafeAreaEdges>) -> Self {
        self.safe_area_edges = edges.into_reactive();
        self
    }

    /// 快捷开关是否自动避让安全区（`false` 等价于 `.safe_area_edges(SafeAreaEdges::NONE)`）。
    pub fn respect_safe_area(mut self, enabled: bool) -> Self {
        self.safe_area_edges = Reactive::Static(if enabled {
            SafeAreaEdges::RIGHT.with_bottom(true)
        } else {
            SafeAreaEdges::NONE
        });
        self
    }
}

#[derive(Debug, Clone, PartialEq, Props)]
struct PositionedFabHostProps {
    right: Prop<Points>,
    bottom: Prop<Points>,
    add_bottom_safe_area: Prop<bool>,
    use_window_bottom_safe_area: Prop<bool>,
    edges: Prop<SafeAreaEdges>,
    children: Prop<Children>,
}

#[component]
fn PositionedFabHost(props: PositionedFabHostProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let right = props.right;
    let bottom = props.bottom;
    let add_bottom = props.add_bottom_safe_area;
    let use_window_bottom = props.use_window_bottom_safe_area;
    let edges = props.edges;
    view()
        .absolute()
        .right(move || {
            let extra = if edges.get().right {
                cx.insets().right
            } else {
                px(0.)
            };
            extra + right.get()
        })
        .bottom(move || {
            let extra = if !edges.get().bottom {
                px(0.)
            } else if use_window_bottom.get() {
                // 使用窗口级底部安全区（竖屏 34pt / 横屏 21pt），避免受 UITabBarController 折叠态安全区波动影响。
                nsh_core::element::safe_area().bottom
            } else if add_bottom.get() {
                cx.insets().bottom
            } else {
                px(0.)
            };
            extra + bottom.get()
        })
        .child(props.children)
}

impl IntoElement for FloatingActionButton {
    fn into_element(self) -> AnyElement {
        let on_press = self.on_press;
        let diameter = self.size.0.max(36.);
        let legacy_ios = cfg!(target_os = "ios") && !ui::ios_glass_available();

        let button: AnyElement = if cfg!(target_os = "ios") {
            let style = if legacy_ios {
                SystemButtonStyle::Filled
            } else if self.glass_prominent {
                SystemButtonStyle::ProminentGlass
            } else {
                SystemButtonStyle::Glass
            };
            let press = on_press.clone();
            ui::system_button_with_size(
                "",
                style,
                self.disabled,
                (diameter, diameter),
                self.symbol,
                move || press(),
            )
            .into_element()
        } else {
            let icon_el: AnyElement = match self.icon {
                FabIcon::Icon(name) => nsh_ui::icon()
                    .name(name)
                    .w(self.icon_size)
                    .h(self.icon_size)
                    .text_color(|| theme().primary_foreground)
                    .into_element(),
                FabIcon::Svg(markup) => svg(ImageSrc::svg_markup(markup))
                    .w(self.icon_size)
                    .h(self.icon_size)
                    .text_color(|| theme().primary_foreground)
                    .into_element(),
            };
            let press = on_press.clone();
            nsh_ui::button()
                .variant(nsh_ui::ButtonVariant::Default)
                .icon_only(true)
                .w(px(diameter))
                .h(px(diameter))
                .rounded_full()
                .shadow_md()
                .disabled(self.disabled)
                .accessibility_label(self.accessibility_label)
                .on_press(move |_: &_| press())
                .child(icon_el)
                .into_element()
        };

        if !self.positioned {
            return button;
        }

        let (bottom, add_safe_area, use_window_bottom) = if !self.above_tab_bar {
            (18., true, false)
        } else if legacy_ios {
            // 传统 UITabBar 高 49pt，按钮下方留 16pt，另加底部安全区。
            (49. + 16., true, false)
        } else if cfg!(target_os = "ios") {
            // iOS 26+ 悬浮胶囊底栏上方留白，叠加窗口级底部安全区（竖屏 108pt / 横屏 95pt）。
            (74., false, true)
        } else {
            (18., false, false)
        };

        positioned_fab_host()
            .right(self.right)
            .bottom(px(bottom))
            .add_bottom_safe_area(add_safe_area)
            .use_window_bottom_safe_area(use_window_bottom)
            .edges(self.safe_area_edges)
            .child(button)
            .into_element()
    }
}
