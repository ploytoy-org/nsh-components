//! 键盘避让底部悬浮容器（`KeyboardAvoidingBar`）：
//! - 自动贴合原生键盘高度动画（`mb_keyboard_plus`），并在键盘收起时优雅贴齐底部安全区
//!   `max(insets.bottom - keyboard_height, 0)`，避免键盘弹出时叠出双倍安全区空白；
//! - 提供 `keyboard_visible_debounced()` 辅助函数，对 iOS 交互式下滑收起键盘做末尾延迟防抖，
//!   供底部工具栏与悬浮搜索栏复用。

use crate::ui::SafeAreaEdges;
use nsh_core::prelude::*;
use std::time::Duration;

/// 跟随原生键盘显隐的防抖状态：键盘弹出时立刻为 `true`，收起时在动画末段再切回 `false`，
/// 避免 iOS 交互式下拉收起键盘过程中工具条闪烁或提前跳变。
pub fn keyboard_visible_debounced() -> Signal<bool> {
    let visible = signal(false);
    let pending_hide = stored(None::<Spawned<()>>);
    effect(move || {
        let height = nsh_core::element::keyboard_height();
        if let Some(task) = pending_hide.replace(None) {
            task.cancel();
        }
        if height > px(0.) {
            visible.set(true);
        } else if visible.get_untracked() {
            let duration_ms = (nsh_core::element::keyboard_duration().max(0.0) * 1000.0) as u64;
            if duration_ms > 0 {
                let delay = Duration::from_millis(duration_ms.saturating_sub(40).min(260));
                pending_hide.replace(Some(set_timeout(delay, move || {
                    if nsh_core::element::keyboard_height() == px(0.) {
                        visible.set(false);
                    }
                })));
            } else {
                visible.set(false);
            }
        }
    });
    visible
}

/// [`KeyboardAvoidingBar`] 属性。
#[derive(Debug, Clone, PartialEq, Props)]
pub struct KeyboardAvoidingBarProps {
    /// 左右外边距（默认 `16pt`）。
    #[prop(default = px(16.))]
    pub horizontal_inset: Prop<Points>,
    /// 距离键盘顶边或安全区底边的额外留白（默认 `8pt`）。
    #[prop(default = px(8.))]
    pub bottom_gap: Prop<Points>,
    /// 仅在键盘弹出时显示内容（默认 `false`，键盘收起时停留在安全区上方）。
    #[prop(default)]
    pub only_when_keyboard_visible: Prop<bool>,
    /// 需要自动避让的安全区边（默认左、右、底；传入 [`SafeAreaEdges::NONE`] 可关闭自动安全区避让）。
    #[prop(default = SafeAreaEdges::HORIZONTAL.with_bottom(true))]
    pub safe_area_edges: Prop<SafeAreaEdges>,
    /// 容器内容。
    pub children: Prop<Children>,
}

/// 键盘避让底部悬浮容器：自动跟随原生键盘高度动画升降，并与底部安全区取较大值不重复叠加。
#[component]
pub fn KeyboardAvoidingBar(
    props: KeyboardAvoidingBarProps,
    cx: Scope<NoEvent>,
) -> impl IntoElement {
    let inset = props.horizontal_inset;
    let gap = props.bottom_gap;
    let only_kb = props.only_when_keyboard_visible;
    let safe_edges = props.safe_area_edges;
    let kb_visible = keyboard_visible_debounced();
    let children = props.children;

    view()
        .absolute()
        .bottom(px(0.))
        .left(move || safe_edges.get().apply(cx.insets()).left + inset.get())
        .right(move || safe_edges.get().apply(cx.insets()).right + inset.get())
        .mb_keyboard_plus(gap.get_untracked())
        .pb(move || {
            let bottom = safe_edges.get().apply(cx.insets()).bottom;
            (bottom - nsh_core::element::keyboard_height()).max(px(0.))
        })
        .pointer_events(move || {
            if only_kb.get() && !kb_visible.get() {
                PointerEvents::None
            } else {
                PointerEvents::BoxNone
            }
        })
        .child(when(
            move || !only_kb.get() || kb_visible.get(),
            move || children,
        ))
}
