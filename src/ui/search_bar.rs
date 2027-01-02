//! 跨平台搜索栏组件（`SearchBar`）：
//! - 对标 iOS 原生搜索栏交互：圆角胶囊搜索框（前置放大镜 + 占位符 + 实心圆底白叉内联清除按钮），
//!   聚焦时右侧平滑出现独立圆形 `×` 收起按钮（可通过 [`SearchBar::show_cancel_on_focus`] 关闭；只挂载右侧按钮，不重建输入框）；
//! - 支持四种定位模式（[`SearchBarPlacement`]）：
//!   - `Inline`：常规流内联搜索栏（iOS 26+ 未聚焦采用柔和中性胶囊表面，聚焦时通过双层背景交叉淡入为液态玻璃材质，不重建输入框）；
//!   - `HeaderCollapsible`：顶部可折叠搜索栏（对标 iOS 原生顶部搜索栏）—— 初始贴合在顶栏下方且下拉过量拖拽时固定不动，
//!     上滑时按剩余滚动空间等比压缩胶囊真实高度（全程保持不透明与标准半圆端盖、不产生 Y 轴矩阵压扁变形、不顶入标题栏；
//!     开始压缩时文字与图标即迅速渐隐、半程松手自动吸附），聚焦后自动锁定为顶部悬浮液态玻璃形态，下方页面可自由穿透滚动；
//!   - `FloatingTop`：顶部悬浮玻璃胶囊，自动避让 `cx.insets().top`；
//!   - `FloatingBottom`：底部悬浮玻璃胶囊，基于 [`ui::keyboard_avoiding_bar`] 自动跟随键盘与安全区升降；
//! - 内联清除按钮采用非聚焦触控目标，避免点击时抢占输入框焦点或先收起键盘；
//! - 搜索图标（支持按内联/悬浮分别覆盖）、内联清除按钮与右侧收起图标均支持外部单独覆盖配色。

use crate::{
    theme::theme,
    ui::{self, GlassEffect, SafeAreaEdges},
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
    /// 顶部可折叠搜索栏（需搭配 [`CollapsibleSearchScroll`] 绑定页面顶层 `Scroll`）：
    /// 未聚焦时贴合顶部并随上滑等比收窄胶囊高度至消失（下拉过量拖拽不动，半程松手自动吸附），
    /// 聚焦后自动锁定为顶部悬浮态，允许下方页面自由穿透滚动。
    HeaderCollapsible,
    /// 顶部悬浮，自动避让顶部导航栏/安全区 `cx.insets().top`。
    FloatingTop,
    /// 底部悬浮，自动跟随原生键盘动画并避让底部安全区。
    FloatingBottom,
}

/// 顶部可折叠搜索栏（[`SearchBarPlacement::HeaderCollapsible`]）的滚动联动控制器。
///
/// 使用方式：
/// 1. 在页面中创建 `let collapsible = ui::collapsible_search_scroll();`；
/// 2. 将页面主 `Scroll` 传入 `collapsible.bind_scroll(scroll)`，并在滚动内容顶部预留 `collapsible.top_spacer()`；
/// 3. 在页面顶层覆盖挂载 `ui::search_bar(query, placeholder).collapsible_scroll(collapsible)`。
#[derive(Clone)]
pub struct CollapsibleSearchScroll {
    scroll_y: AnimatedValue,
    scroll_ref: ElementRef,
    focused: Signal<bool>,
    dismiss_on_outside_tap: Signal<bool>,
    clamped_scroll: Signal<f32>,
    collapsed_hit: Signal<bool>,
    active: Signal<bool>,
    last_y: Stored<f32>,
}

/// 创建顶部可折叠搜索栏的滚动联动控制器。
pub fn collapsible_search_scroll() -> CollapsibleSearchScroll {
    CollapsibleSearchScroll {
        scroll_y: animated_value(0.0_f32),
        scroll_ref: element_ref(),
        focused: signal(false),
        dismiss_on_outside_tap: signal(true),
        clamped_scroll: signal(0.0_f32),
        collapsed_hit: signal(false),
        active: signal(true),
        last_y: stored(0.0_f32),
    }
}

impl CollapsibleSearchScroll {
    /// 搜索栏完全压缩消失所需的上滑距离（与搜索胶囊自身高度 1:1 对应，挤压速度跟随手指拖动）。
    pub const COLLAPSE_DISTANCE: f32 = 46.0;

    /// 动态控制是否启用滚动吸附与折叠联动（例如示例页切换不同摆放模式时按需开启）。
    pub fn set_active(&self, active: bool) {
        self.active.set(active);
        if !active {
            self.collapsed_hit.set(false);
            self.clamped_scroll.set(0.0);
        }
    }

    /// 动态控制点击滚动区域空白处时是否自动收起搜索栏聚焦与软键盘（默认 `true`）。
    pub fn set_dismiss_on_outside_tap(&self, enabled: bool) {
        if self.dismiss_on_outside_tap.get_untracked() != enabled {
            self.dismiss_on_outside_tap.set(enabled);
        }
    }

    pub(crate) fn dismiss_on_outside_tap_signal(&self) -> Signal<bool> {
        self.dismiss_on_outside_tap
    }

    /// 滚动内容顶部应预留的占位高度，使搜索栏在顶部静止态视觉上自然内联在内容之前。
    pub fn top_spacer(&self) -> Points {
        px(Self::COLLAPSE_DISTANCE + 10.0)
    }

    /// 绑定页面主 `Scroll` 容器：驱动胶囊真实高度随滚动无变形收窄，并在半程松手时自动吸附到完全展开或完全隐藏。
    pub fn bind_scroll(&self, scroll: Scroll) -> Scroll {
        let this = self.clone();
        self.bind_scroll_handles(scroll)
            .on_scroll(move |event: &nsh_core::element::ScrollEvent| {
                this.on_bound_scroll_y(event.offset.y.0);
            })
    }

    /// 仅绑定 `element_ref`、`scroll_value`、`keyboard_taps` 与 `on_scroll_end`（供 `NativeList` 等需组合 `on_scroll` 的容器复用）。
    pub(crate) fn bind_scroll_handles(&self, scroll: Scroll) -> Scroll {
        let on_scroll_end_this = self.clone();
        let dismiss = self.dismiss_on_outside_tap;
        scroll
            .element_ref(&self.scroll_ref)
            .scroll_value(&self.scroll_y)
            .keyboard_taps(move || {
                if dismiss.get() {
                    KeyboardTaps::Handled
                } else {
                    KeyboardTaps::Always
                }
            })
            .on_scroll_end(move |_: &Point<Points>| {
                on_scroll_end_this.snap_bound_scroll();
            })
    }

    /// 接收已绑定 `scroll_value` 的 NSH `Scroll` 的滚动偏移（不重复写 `scroll_y`）。
    pub(crate) fn on_bound_scroll_y(&self, y: f32) {
        self.last_y.replace(y);
        if !self.active.get_untracked() {
            return;
        }
        let clamped = y.clamp(0.0, Self::COLLAPSE_DISTANCE);
        if (self.clamped_scroll.get_untracked() - clamped).abs() > 0.05 {
            self.clamped_scroll.set(clamped);
        }
        let hidden = clamped >= Self::COLLAPSE_DISTANCE * 0.85;
        if self.collapsed_hit.get_untracked() != hidden {
            self.collapsed_hit.set(hidden);
        }
    }

    /// 接收原生滚动容器（如 iOS `UICollectionView`）的滚动偏移，同步驱动 `scroll_y` 动画与胶囊高度。
    #[cfg(target_os = "ios")]
    pub(crate) fn update_scroll_y(&self, y: f32) {
        self.last_y.replace(y);
        if !self.active.get_untracked() {
            return;
        }
        let clamped = y.clamp(0.0, Self::COLLAPSE_DISTANCE);
        self.scroll_y.set(clamped);
        if (self.clamped_scroll.get_untracked() - clamped).abs() > 0.05 {
            self.clamped_scroll.set(clamped);
        }
        let hidden = clamped >= Self::COLLAPSE_DISTANCE * 0.85;
        if self.collapsed_hit.get_untracked() != hidden {
            self.collapsed_hit.set(hidden);
        }
    }

    /// 供已绑定 NSH `Scroll` 在滚动结束时执行半程吸附。
    pub(crate) fn snap_bound_scroll(&self) {
        if !self.active.get_untracked() || self.focused.get_untracked() {
            return;
        }
        let y = self.last_y.get();
        if y > 0.5 && y < Self::COLLAPSE_DISTANCE - 0.5 {
            let target = if y < Self::COLLAPSE_DISTANCE * 0.5 {
                0.0
            } else {
                Self::COLLAPSE_DISTANCE
            };
            self.scroll_ref
                .scroll_to(Point::new(px(0.), px(target)), true);
        }
    }

    #[cfg(target_os = "ios")]
    pub(crate) fn focused_signal(&self) -> Signal<bool> {
        self.focused
    }
}

/// 跨平台搜索栏构建器。
pub struct SearchBar {
    query: Signal<String>,
    placeholder: SharedString,
    placement: SearchBarPlacement,
    collapsible: Option<CollapsibleSearchScroll>,
    glass: bool,
    show_cancel_on_focus: Reactive<bool>,
    dismiss_on_outside_tap: Reactive<bool>,
    disabled: bool,
    safe_area_edges: Reactive<SafeAreaEdges>,
    search_icon_color: Option<Reactive<AdaptiveColor>>,
    inline_search_icon_color: Option<Reactive<AdaptiveColor>>,
    floating_search_icon_color: Option<Reactive<AdaptiveColor>>,
    clear_button_bg: Option<Reactive<AdaptiveColor>>,
    clear_icon_color: Option<Reactive<AdaptiveColor>>,
    cancel_icon_color: Option<Reactive<AdaptiveColor>>,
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
        collapsible: None,
        glass: true,
        show_cancel_on_focus: Reactive::Static(true),
        dismiss_on_outside_tap: Reactive::Static(true),
        disabled: false,
        safe_area_edges: Reactive::Static(SafeAreaEdges::ALL),
        search_icon_color: None,
        inline_search_icon_color: None,
        floating_search_icon_color: None,
        clear_button_bg: None,
        clear_icon_color: None,
        cancel_icon_color: None,
        on_submit: None,
        on_clear: None,
        on_cancel: None,
    }
}

impl SearchBar {
    /// 设置搜索栏摆放模式（`Inline` / `HeaderCollapsible` / `FloatingTop` / `FloatingBottom`）。
    pub fn placement(mut self, placement: SearchBarPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// 绑定顶部可折叠滚动控制器，并自动切换到 [`SearchBarPlacement::HeaderCollapsible`] 模式。
    pub fn collapsible_scroll(mut self, controller: CollapsibleSearchScroll) -> Self {
        self.placement = SearchBarPlacement::HeaderCollapsible;
        self.collapsible = Some(controller);
        self
    }

    /// 在 iOS 26+ 上是否使用系统液态玻璃表面（默认 `true`：`Inline`/`HeaderCollapsible` 聚焦时渐变为玻璃，`FloatingTop`/`FloatingBottom` 常驻玻璃）。
    pub fn glass(mut self, enabled: bool) -> Self {
        self.glass = enabled;
        self
    }

    /// 聚焦或键盘展开时是否在右侧显示独立的圆形 `×` 收起按钮（默认 `true`，支持静态 `bool` 或响应式信号）。
    pub fn show_cancel_on_focus(mut self, show: impl IntoReactive<bool>) -> Self {
        self.show_cancel_on_focus = show.into_reactive();
        self
    }

    /// 聚焦搜索栏后，点击页面其他非输入区域时是否自动收起聚焦与软键盘（默认 `true`，支持静态 `bool` 或响应式信号）。
    ///
    /// 在搭配 [`Self::collapsible_scroll`]（驱动 `Scroll` 或 `NativeList`）时会自动同步到对应列表/滚动容器的触摸收起策略。
    pub fn dismiss_on_outside_tap(mut self, enabled: impl IntoReactive<bool>) -> Self {
        self.dismiss_on_outside_tap = enabled.into_reactive();
        self
    }

    /// 统一覆盖搜索图标颜色（优先级低于 [`Self::inline_search_icon_color`] 与 [`Self::floating_search_icon_color`]）。
    pub fn search_icon_color(mut self, color: impl IntoReactive<AdaptiveColor>) -> Self {
        self.search_icon_color = Some(color.into_reactive());
        self
    }

    /// 仅覆盖内联态（含未聚焦的 `Inline` / `HeaderCollapsible`）下的搜索图标颜色。
    pub fn inline_search_icon_color(mut self, color: impl IntoReactive<AdaptiveColor>) -> Self {
        self.inline_search_icon_color = Some(color.into_reactive());
        self
    }

    /// 仅覆盖悬浮态（`FloatingTop` / `FloatingBottom` 或聚焦后的液态玻璃态）下的搜索图标颜色。
    pub fn floating_search_icon_color(mut self, color: impl IntoReactive<AdaptiveColor>) -> Self {
        self.floating_search_icon_color = Some(color.into_reactive());
        self
    }

    /// 覆盖内联清除按钮的圆形底色（默认使用 `theme().primary`）。
    pub fn clear_button_bg(mut self, color: impl IntoReactive<AdaptiveColor>) -> Self {
        self.clear_button_bg = Some(color.into_reactive());
        self
    }

    /// 覆盖内联清除按钮内部 `×` 图标颜色（默认使用 `theme().primary_foreground`）。
    pub fn clear_icon_color(mut self, color: impl IntoReactive<AdaptiveColor>) -> Self {
        self.clear_icon_color = Some(color.into_reactive());
        self
    }

    /// 覆盖右侧外部圆形收起按钮 `×` 图标颜色（默认使用 `theme().primary`）。
    pub fn cancel_icon_color(mut self, color: impl IntoReactive<AdaptiveColor>) -> Self {
        self.cancel_icon_color = Some(color.into_reactive());
        self
    }

    /// 设置是否禁用输入。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 配置悬浮定位模式（`HeaderCollapsible` / `FloatingTop` / `FloatingBottom`）自动避让的安全区边
    /// （默认 [`SafeAreaEdges::ALL`]；传入 [`SafeAreaEdges::NONE`] 可关闭自动安全区避让）。
    pub fn safe_area_edges(mut self, edges: impl IntoReactive<SafeAreaEdges>) -> Self {
        self.safe_area_edges = edges.into_reactive();
        self
    }

    /// 快捷开关悬浮搜索栏是否自动避让安全区（`false` 等价于 `.safe_area_edges(SafeAreaEdges::NONE)`）。
    pub fn respect_safe_area(mut self, enabled: bool) -> Self {
        self.safe_area_edges = Reactive::Static(if enabled {
            SafeAreaEdges::ALL
        } else {
            SafeAreaEdges::NONE
        });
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
    // 严格对标 Apple UIKit `tertiarySystemFill`（浅色 rgba(118,118,128,0.12) / 深色 rgba(118,118,128,0.24)）：
    // 在纯白底（#ffffff）上自然呈 #eeeef0，在分组灰底（#f2f2f7）上自然呈 #e3e3e8，无论哪种背景都有清晰对比度。
    let dark = nsh_core::element::dark();
    if dark {
        color(rgb(0x767680)).opacity(0.24)
    } else {
        color(rgb(0x767680)).opacity(0.12)
    }
}

fn ios26_placeholder_color() -> Hsla {
    // 对标 Apple UIKit `secondaryLabel`（浅色 rgba(60,60,67,0.6) / 深色 rgba(235,235,245,0.6)），提升浅灰底上的可读性。
    let dark = nsh_core::element::dark();
    if dark {
        color(rgb(0xebebf5)).opacity(0.6)
    } else {
        color(rgb(0x3c3c43)).opacity(0.6)
    }
}

fn cancel_pill_surface(use_glass: bool, ios26: bool) -> View {
    if use_glass && ios26 {
        // 右侧收起按钮仅在聚焦态出现，iOS 26+ 统一采用液态玻璃圆钮。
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
    edges: Prop<SafeAreaEdges>,
    children: Prop<Children>,
}

// 缓存 iOS 导航栏实测的顶部安全区高度（按 safe_area().top 分桶，避免横竖屏切换串值）：
// NSH 切 Tab 新建 NavPage 的首 1~2 帧尚未收到 UIKit 实测值时，cx.insets().top 会短暂为 0
// （iOS 15/18 与 iOS 26+ 均可能出现）或估算值 safe_top + 44pt（iOS 26+ 实际液态玻璃导航栏约 54pt）；
// 缓存实测值并在冷启动首帧按系统默认导航栏高度兜底，彻底消除切换瞬间的顶部闪跳。
static LAST_IOS_FLOATING_SAFE_TOP: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(0);
static LAST_IOS_FLOATING_NAV_TOP: std::sync::atomic::AtomicU32 =
    std::sync::atomic::AtomicU32::new(0);

fn resolve_floating_top_inset(
    insets_top: Points,
    safe_top: Points,
    is_ios: bool,
    ios26: bool,
) -> Points {
    if !is_ios {
        return insets_top;
    }
    let cached_safe =
        f32::from_bits(LAST_IOS_FLOATING_SAFE_TOP.load(std::sync::atomic::Ordering::Relaxed));
    let cached_nav =
        f32::from_bits(LAST_IOS_FLOATING_NAV_TOP.load(std::sync::atomic::Ordering::Relaxed));
    let same_bucket = cached_nav > safe_top.0 + 30.0 && (cached_safe - safe_top.0).abs() <= 1.0;

    // 收到真实导航栏顶部安全区后写入缓存：
    // - iOS 26+ 需大于 safe_top + 46pt（过滤掉 44pt 临时估算值）；
    // - iOS 26 以下标准导航栏为 44pt（横屏 32pt），大于 safe_top + 30pt 即为有效实测值。
    let measured_nav = if ios26 {
        insets_top.0 > safe_top.0 + 46.0
    } else {
        insets_top.0 > safe_top.0 + 30.0
    };
    if measured_nav {
        LAST_IOS_FLOATING_SAFE_TOP
            .store(safe_top.0.to_bits(), std::sync::atomic::Ordering::Relaxed);
        LAST_IOS_FLOATING_NAV_TOP
            .store(insets_top.0.to_bits(), std::sync::atomic::Ordering::Relaxed);
        return insets_top;
    }

    // 首帧未就绪占位值：
    // - `<= 0.5`：NavPage 尚未回报安全区，优先命中同桶实测缓存；冷启动首次进入竖屏刘海/灵动岛页时
    //   按 safe_top + 默认导航栏高度（iOS 26+ 54pt / 旧版 44pt）兜底，避免闪在状态栏上；
    // - iOS 26+ 导航页首帧常见估算值 `safe_top + 44pt`：优先命中缓存，否则对齐到 `safe_top + 54pt`。
    // 不拦截 `insets_top == safe_top` 的无导航栏页面，避免误加导航栏高度。
    if insets_top.0 <= 0.5 {
        if same_bucket {
            return px(cached_nav);
        }
        if safe_top.0 > 0.5 {
            return px(safe_top.0 + if ios26 { 54.0 } else { 44.0 });
        }
    }
    if ios26 && (insets_top.0 - (safe_top.0 + 44.0)).abs() <= 2.0 {
        return if same_bucket {
            px(cached_nav)
        } else {
            px(safe_top.0 + 54.0)
        };
    }
    insets_top
}

#[component]
fn TopFloatingSearchHost(
    props: TopFloatingSearchHostProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let edges = props.edges;
    let is_ios = cfg!(target_os = "ios");
    let ios26 = ui::ios_glass_available();
    view()
        .absolute()
        .top(move || {
            let applied = edges.get().apply(cx.insets());
            let top = if edges.get().top {
                resolve_floating_top_inset(
                    applied.top,
                    nsh_core::element::safe_area().top,
                    is_ios,
                    ios26,
                )
            } else {
                applied.top
            };
            top + px(8.)
        })
        .left(move || edges.get().apply(cx.insets()).left + px(16.))
        .right(move || edges.get().apply(cx.insets()).right + px(16.))
        .child(props.children)
}

impl IntoElement for SearchBar {
    fn into_element(self) -> AnyElement {
        let query = self.query;
        let placeholder = self.placeholder;
        let use_glass = self.glass;
        let show_cancel_on_focus = self.show_cancel_on_focus;
        let dismiss_on_outside_tap = self.dismiss_on_outside_tap;
        let disabled = self.disabled;
        let safe_area_edges = self.safe_area_edges;
        let search_icon_color = self.search_icon_color;
        let inline_search_icon_color = self.inline_search_icon_color;
        let floating_search_icon_color = self.floating_search_icon_color;
        let clear_button_bg = self.clear_button_bg;
        let clear_icon_color = self.clear_icon_color;
        let cancel_icon_color = self.cancel_icon_color.map(Rc::new);
        let on_submit = self.on_submit;
        let on_clear = self.on_clear;
        let on_cancel = self.on_cancel;
        let placement = self.placement;
        let collapsible = self.collapsible;
        let ios26 = ui::ios_glass_available();

        let focused = collapsible
            .as_ref()
            .map(|c| c.focused)
            .unwrap_or_else(|| signal(false));
        if let Some(ctrl) = collapsible.clone() {
            effect(move || {
                ctrl.set_dismiss_on_outside_tap(dismiss_on_outside_tap.get());
            });
        }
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

        // 内联/顶部可折叠形态聚焦时，底层双背景平滑从柔和浅灰切换为液态玻璃（或聚焦悬浮态），绝不重建输入框。
        let focus_mounted = stored(false);
        let focus_anim = animated_value(0.0_f32);
        effect(move || {
            let is_focused = focused.get();
            if !focus_mounted.get() {
                focus_mounted.replace(true);
                focus_anim.set(if is_focused { 1.0 } else { 0.0 });
                return;
            }
            if ios26 || placement == SearchBarPlacement::HeaderCollapsible {
                focus_anim.spring(if is_focused { 1.0 } else { 0.0 }, Spring::new(260.0));
            } else {
                focus_anim.set(if is_focused { 1.0 } else { 0.0 });
            }
        });

        // 内联清除按钮出现/消失的轻柔缩放淡入动画。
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

        // iOS 26+ 对齐原生 44pt 液态玻璃按钮体量（46pt 高 + 17pt 字体 + 19pt 图标），
        // 避免液态玻璃内收边让搜索栏显得偏瘦；iOS 26 以下与 Android 保持现有 44pt 比例。
        let pill_height_pt = if ios26 { 46.0_f32 } else { 44.0_f32 };
        let pill_height = px(pill_height_pt);
        let input_height = px(36.);
        let text_size = if ios26 { px(17.) } else { px(16.) };
        let search_icon_size = if ios26 { px(19.) } else { px(18.) };
        let cancel_icon_size = px(20.);
        let clear_hit_size = if ios26 { px(30.) } else { px(28.) };
        let clear_badge_size = if ios26 { px(20.) } else { px(18.) };
        let clear_icon_size = if ios26 { px(12.) } else { px(11.) };

        // HeaderCollapsible 模式的压缩进度（0 = 完全展开，1 = 完全收起）：
        // - 下拉过量拖拽（y < 0）在 0 处钳位，搜索栏固定不动；
        // - 聚焦时 unfocused_weight 弹簧降至 0，锁定为满高悬浮态，允许下方页面自由滚动。
        let effective_collapse = if placement == SearchBarPlacement::HeaderCollapsible {
            collapsible.as_ref().map(|ctrl| {
                let scroll_progress = ctrl.scroll_y.interpolate(
                    &[0.0, CollapsibleSearchScroll::COLLAPSE_DISTANCE],
                    &[0.0, 1.0],
                );
                let unfocused_weight = focus_anim.interpolate(&[0.0, 1.0], &[1.0, 0.0]);
                scroll_progress.mul(&unfocused_weight)
            })
        } else {
            None
        };

        let input_el = nsh_core::element::input()
            .flex_1()
            .min_w(px(0.))
            .h(input_height)
            .text_size(text_size)
            .text_color(|| theme().foreground)
            .when(ios26, |el| el.placeholder_color(ios26_placeholder_color))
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

        // 内联清除按钮：默认主题色实心小圆底 + primary_foreground 白叉，支持外部单独覆盖；
        // 采用非聚焦触控目标，保证软键盘展开时首击即可清除文本而不抢占输入框焦点。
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
                        .bg(move || {
                            clear_button_bg
                                .as_ref()
                                .map(Reactive::get)
                                .unwrap_or_else(|| theme().primary)
                        })
                        .items_center()
                        .justify_center()
                        .child(
                            nsh_ui::icon()
                                .name(nsh_ui::IconName::X)
                                .w(clear_icon_size)
                                .h(clear_icon_size)
                                .text_color(move || {
                                    clear_icon_color
                                        .as_ref()
                                        .map(Reactive::get)
                                        .unwrap_or_else(|| theme().primary_foreground)
                                }),
                        ),
                )
        };

        // 搜索图标配色解析：
        // - 悬浮态（FloatingTop / FloatingBottom，或 Inline / HeaderCollapsible 聚焦切换为液态玻璃后）：
        //   优先使用 floating_search_icon_color -> search_icon_color -> theme().primary；
        // - 内联态（未聚焦的 Inline / HeaderCollapsible）：
        //   优先使用 inline_search_icon_color -> search_icon_color -> iOS 26+ 中性灰 muted_foreground / 其他平台 theme().primary。
        let resolved_search_icon_color = move || {
            let is_floating = matches!(
                placement,
                SearchBarPlacement::FloatingTop | SearchBarPlacement::FloatingBottom
            ) || (ios26 && use_glass && focused.get());
            if is_floating {
                floating_search_icon_color
                    .as_ref()
                    .or(search_icon_color.as_ref())
                    .map(Reactive::get)
                    .unwrap_or_else(|| theme().primary)
            } else {
                inline_search_icon_color
                    .as_ref()
                    .or(search_icon_color.as_ref())
                    .map(Reactive::get)
                    .unwrap_or_else(|| {
                        if ios26 {
                            theme().muted_foreground
                        } else {
                            theme().primary
                        }
                    })
            }
        };

        let mut pill_inner = view()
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
                    .text_color(resolved_search_icon_color),
            )
            .child(input_el)
            .child(clear_btn);

        // 顶部折叠刚开始压缩（0..0.24，约前 11pt 滚动）就立刻平滑淡隐文字与图标，
        // 避免在高度不足的窄胶囊内露出局促或裁切的文字。
        if let Some(collapse) = &effective_collapse {
            pill_inner = pill_inner
                .bind_translate_y(&collapse.interpolate(&[0.0, 0.28, 1.0], &[0.0, -6.0, -6.0]))
                .bind_opacity(&collapse.interpolate(&[0.0, 0.24, 1.0], &[1.0, 0.0, 0.0]));
        }

        let transitions_to_glass = matches!(
            placement,
            SearchBarPlacement::Inline | SearchBarPlacement::HeaderCollapsible
        );
        let pill_bg_base = if ios26 && use_glass && transitions_to_glass {
            // 未聚焦柔和中性实底，聚焦后交叉淡入液态玻璃背景，输入框保持挂载不丢焦点。
            view()
                .absolute()
                .top(px(0.))
                .left(px(0.))
                .right(px(0.))
                .rounded_full()
                .overflow_hidden()
                .pointer_events(PointerEvents::None)
                .child(
                    view()
                        .absolute()
                        .inset_0()
                        .rounded_full()
                        .bg(ios26_unfocused_fill)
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
        } else if ios26 && use_glass {
            ui::glass_effect(GlassEffect::Regular, true)
                .absolute()
                .top(px(0.))
                .left(px(0.))
                .right(px(0.))
                .rounded_full()
                .pointer_events(PointerEvents::None)
        } else if ios26 {
            view()
                .absolute()
                .top(px(0.))
                .left(px(0.))
                .right(px(0.))
                .rounded_full()
                .bg(ios26_unfocused_fill)
                .pointer_events(PointerEvents::None)
        } else {
            view()
                .absolute()
                .top(px(0.))
                .left(px(0.))
                .right(px(0.))
                .rounded_full()
                .bg(|| theme().card)
                .border_1()
                .border_color(|| theme().border.opacity(0.75))
                .pointer_events(PointerEvents::None)
        };

        // 顶部折叠模式下动态更新胶囊的真实高度而非做 Y 轴矩阵压扁：
        // rounded_full() 会按当前高度自动计算 radius = current_h / 2，
        // 即使缩窄到 8pt/4pt 左右两侧仍保持完美正半圆端盖、零椭圆变形，且全程不降低透明度。
        let pill_bg = if placement == SearchBarPlacement::HeaderCollapsible
            && let Some(ctrl) = collapsible.as_ref()
        {
            let clamped = ctrl.clamped_scroll;
            let height_signal = computed(move || {
                if focused.get() {
                    pill_height_pt
                } else {
                    let ratio = (clamped.get() / CollapsibleSearchScroll::COLLAPSE_DISTANCE)
                        .clamp(0.0, 1.0);
                    (pill_height_pt * (1.0 - ratio)).max(0.0)
                }
            });
            pill_bg_base
                .h(move || px(height_signal.get()))
                .opacity(move || {
                    if height_signal.get() <= 0.5 {
                        0.0_f32
                    } else {
                        1.0_f32
                    }
                })
        } else {
            pill_bg_base.h_full()
        };

        let pill = view()
            .relative()
            .flex_1()
            .min_w(px(0.))
            .h(pill_height)
            .when(disabled, |v| v.opacity(0.5_f32))
            .child(pill_bg)
            .child(pill_inner);

        let cancel_btn = when(show_cancel, move || {
            let on_cancel = on_cancel.clone();
            let cancel_icon_color = cancel_icon_color.clone();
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
                                .text_color(move || {
                                    cancel_icon_color
                                        .as_deref()
                                        .map(Reactive::get)
                                        .unwrap_or_else(|| theme().primary)
                                }),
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
            SearchBarPlacement::HeaderCollapsible => {
                let row = if let Some(ctrl) = collapsible {
                    bar_row.pointer_events(move || {
                        if !focused.get() && ctrl.collapsed_hit.get() {
                            PointerEvents::None
                        } else {
                            PointerEvents::BoxNone
                        }
                    })
                } else {
                    bar_row
                };
                top_floating_search_host()
                    .edges(safe_area_edges)
                    .child(row)
                    .into_element()
            }
            SearchBarPlacement::FloatingTop => top_floating_search_host()
                .edges(safe_area_edges)
                .child(bar_row)
                .into_element(),
            SearchBarPlacement::FloatingBottom => ui::keyboard_avoiding_bar()
                .safe_area_edges(safe_area_edges)
                .child(bar_row)
                .into_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ios26_floating_top_inset_caches_measured_nav_height_without_affecting_plain_pages() {
        LAST_IOS_FLOATING_SAFE_TOP.store(0, std::sync::atomic::Ordering::Relaxed);
        LAST_IOS_FLOATING_NAV_TOP.store(0, std::sync::atomic::Ordering::Relaxed);

        let portrait_safe = px(59.);
        // 非 iOS 原样透传
        assert_eq!(
            resolve_floating_top_inset(px(103.), portrait_safe, false, true),
            px(103.)
        );
        // 无导航栏页面（仅状态栏 safe_top）原样透传
        assert_eq!(
            resolve_floating_top_inset(portrait_safe, portrait_safe, true, true),
            portrait_safe
        );
        // 冷启动 iOS 26 导航页首帧估算值 safe_top + 44 -> 自动对齐到 safe_top + 54
        assert_eq!(
            resolve_floating_top_inset(px(103.), portrait_safe, true, true),
            px(113.)
        );
        // 收到 UIKit 实测值（如 115pt）后写入缓存
        assert_eq!(
            resolve_floating_top_inset(px(115.), portrait_safe, true, true),
            px(115.)
        );
        // 再次切 Tab 出现 44pt 首帧占位或 0 占位时直接命中缓存 115pt，无闪跳
        assert_eq!(
            resolve_floating_top_inset(px(103.), portrait_safe, true, true),
            px(115.)
        );
        assert_eq!(
            resolve_floating_top_inset(px(0.), portrait_safe, true, true),
            px(115.)
        );
        // 横屏 safe_top 变化后不复用竖屏缓存
        assert_eq!(
            resolve_floating_top_inset(px(44.), px(0.), true, true),
            px(54.)
        );
    }

    #[test]
    fn ios18_floating_top_inset_prevents_zero_frame_flash_on_cold_and_tab_switch() {
        LAST_IOS_FLOATING_SAFE_TOP.store(0, std::sync::atomic::Ordering::Relaxed);
        LAST_IOS_FLOATING_NAV_TOP.store(0, std::sync::atomic::Ordering::Relaxed);

        let ios18_safe = px(47.);
        // 无导航栏页面（insets_top == safe_top）原样透传
        assert_eq!(
            resolve_floating_top_inset(ios18_safe, ios18_safe, true, false),
            ios18_safe
        );
        // 冷启动首帧 insets_top == 0 -> 直接兜底到 safe_top + 44pt，不闪在状态栏上
        assert_eq!(
            resolve_floating_top_inset(px(0.), ios18_safe, true, false),
            px(91.)
        );
        // 收到 iOS 18 实测导航栏顶部（91pt）并缓存
        assert_eq!(
            resolve_floating_top_inset(px(91.), ios18_safe, true, false),
            px(91.)
        );
        // 再次切 Tab 出现 insets_top == 0 瞬态时直接命中缓存 91pt
        assert_eq!(
            resolve_floating_top_inset(px(0.), ios18_safe, true, false),
            px(91.)
        );
        // 横屏 32pt 导航栏同样能缓存并命中
        assert_eq!(
            resolve_floating_top_inset(px(32.), px(0.), true, false),
            px(32.)
        );
        assert_eq!(
            resolve_floating_top_inset(px(0.), px(0.), true, false),
            px(32.)
        );
    }
}
