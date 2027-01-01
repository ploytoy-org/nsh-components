//! Basic 跨端列表拖拽排序引擎（Android / 桌面端 / Web / `basic = true`）：
//! - 右侧 `≡` 把手按下立即浮起卡片开始拖拽，无等待延迟；
//! - 卡片主体触控长按 180ms（或桌面鼠标拖动 >4pt）也可浮起拖拽，同时不影响正常单指滚动与轻点开关；
//! - 拖拽中浮动卡片渲染于滚动容器之上，原位留空，其余行通过 `translate_y` 实时让位，避免 DOM 重排打断触摸响应；
//! - 拖拽至列表上下边缘 72pt 区域时按帧平滑自动滚动；
//! - 拖拽期间支持第二根手指在列表区域直接上下滑动快速定位，松开第二根手指不中断第一根手指的拖拽。

use super::*;
use nsh_core::{PointerType, TouchEvent, TouchPhase};
use std::{cell::RefCell, collections::HashMap, rc::Rc, time::Duration};

const EDGE_SCROLL_ZONE: f32 = 72.0;
const HOLD_DELAY_MS: u64 = 180;
const HOLD_SLOP_PT: f32 = 8.0;
const MOUSE_DRAG_SLOP_PT: f32 = 4.0;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct ActiveReorder {
    pub(super) row: ListRow,
    pub(super) show_icons: bool,
    pub(super) plain: bool,
    pub(super) section_id: String,
    pub(super) from_index: usize,
    pub(super) to_index: usize,
    pub(super) pointer_id: u32,
    pub(super) start_finger_page_y: f32,
    pub(super) finger_page_y: f32,
    pub(super) start_card_y: f32,
    pub(super) card_y: f32,
    pub(super) card_x: f32,
    pub(super) card_width: f32,
    pub(super) card_height: f32,
    /// 第二根手指（`(pointer_id, last_page_y)`），用于拖拽中快速滑动列表。
    pub(super) scroll_finger: Option<(u32, f32)>,
}

#[derive(Clone, Debug)]
struct PendingDrag {
    row: ListRow,
    show_icons: bool,
    plain: bool,
    section_id: String,
    index: usize,
    pointer_id: u32,
    start_page_y: f32,
    pointer_type: PointerType,
    generation: u64,
}

#[derive(Default)]
struct LayoutMetrics {
    safe_origin: (f32, f32),
    safe_height: f32,
    body_origin: (f32, f32),
    body_height: f32,
    viewport_height: f32,
    sections: HashMap<String, (f32, f32)>,
    /// `row_id -> (x_in_card, y_in_card, width, height)`
    rows: HashMap<String, (f32, f32, f32, f32)>,
}

impl LayoutMetrics {
    fn row_content_rect(&self, section_id: &str, row_id: &str) -> Option<(f32, f32, f32, f32)> {
        let &(sx, sy) = self.sections.get(section_id)?;
        let &(rx, ry, rw, rh) = self.rows.get(row_id)?;
        let x = self.safe_origin.0 + self.body_origin.0 + sx + rx;
        let y = self.safe_origin.1 + self.body_origin.1 + sy + ry;
        Some((x, y, rw, rh))
    }

    fn max_scroll(&self) -> f32 {
        let content_height = (self.safe_origin.1 + self.safe_height)
            .max(self.safe_origin.1 + self.body_origin.1 + self.body_height);
        (content_height - self.viewport_height).max(0.0)
    }
}

#[derive(Clone, Copy)]
pub(super) struct BasicReorder {
    pub(super) active: Signal<Option<ActiveReorder>>,
    scroll_ref: ElementRef,
    scroll_y: Stored<f32>,
    metrics: Stored<Rc<RefCell<LayoutMetrics>>>,
    pending: Stored<Rc<RefCell<Option<PendingDrag>>>>,
    hold_gen: Stored<Rc<RefCell<u64>>>,
    auto_scroll_task: Stored<Rc<RefCell<Option<Spawned<()>>>>>,
    hold_task: Stored<Rc<RefCell<Option<Spawned<()>>>>>,
}

impl BasicReorder {
    pub(super) fn new(scroll_ref: ElementRef) -> Self {
        Self {
            active: signal(None),
            scroll_ref,
            scroll_y: stored(0.0),
            metrics: stored(Rc::new(RefCell::new(LayoutMetrics::default()))),
            pending: stored(Rc::new(RefCell::new(None))),
            hold_gen: stored(Rc::new(RefCell::new(0))),
            auto_scroll_task: stored(Rc::new(RefCell::new(None))),
            hold_task: stored(Rc::new(RefCell::new(None))),
        }
    }

    pub(super) fn is_dragging(self) -> bool {
        self.active.with_untracked(Option::is_some)
    }

    pub(super) fn set_scroll_y(self, y: f32) {
        self.scroll_y.replace(y.max(0.0));
    }

    pub(super) fn set_viewport_height(self, h: f32) {
        self.metrics.get().borrow_mut().viewport_height = h.max(0.0);
    }

    pub(super) fn set_safe_layout(self, x: f32, y: f32, height: f32) {
        let m = self.metrics.get();
        let mut m = m.borrow_mut();
        m.safe_origin = (x, y);
        m.safe_height = height;
    }

    pub(super) fn set_body_layout(self, x: f32, y: f32, height: f32) {
        let m = self.metrics.get();
        let mut m = m.borrow_mut();
        m.body_origin = (x, y);
        m.body_height = height;
    }

    pub(super) fn set_section_origin(self, section_id: &str, x: f32, y: f32) {
        self.metrics
            .get()
            .borrow_mut()
            .sections
            .insert(section_id.to_owned(), (x, y));
    }

    pub(super) fn set_row_rect(self, row_id: &str, frame: &Bounds<Points>) {
        self.metrics.get().borrow_mut().rows.insert(
            row_id.to_owned(),
            (
                frame.origin.x.0,
                frame.origin.y.0,
                frame.size.width.0,
                frame.size.height.0,
            ),
        );
    }

    fn cancel_hold(self) {
        *self.pending.get().borrow_mut() = None;
        if let Some(task) = self.hold_task.get().borrow_mut().take() {
            task.cancel();
        }
    }

    fn stop_auto_scroll(self) {
        if let Some(task) = self.auto_scroll_task.get().borrow_mut().take() {
            task.cancel();
        }
    }

    /// 立即启动拖拽（从右侧 `≡` 把手按下，或长按/鼠标拖动阈值满足后触发）。
    #[allow(clippy::too_many_arguments)]
    pub(super) fn begin_drag(
        self,
        model: Signal<ListModel>,
        section_id: String,
        index: usize,
        row: ListRow,
        show_icons: bool,
        plain: bool,
        pointer_id: u32,
        finger_page_y: f32,
    ) {
        self.cancel_hold();
        let Some((x, content_y, w, h)) = self
            .metrics
            .get()
            .borrow()
            .row_content_rect(&section_id, &row.id)
        else {
            return;
        };
        let cur_scroll = self.scroll_y.get();
        let vp_h = self.metrics.get().borrow().viewport_height;
        let start_card_y = (content_y - cur_scroll).clamp(0.0, (vp_h - h).max(0.0));
        #[cfg(any(target_os = "ios", target_os = "android"))]
        crate::haptics::selection();
        self.active.set(Some(ActiveReorder {
            row,
            show_icons,
            plain,
            section_id,
            from_index: index,
            to_index: index,
            pointer_id,
            start_finger_page_y: finger_page_y,
            finger_page_y,
            start_card_y,
            card_y: start_card_y,
            card_x: x,
            card_width: w.max(120.0),
            card_height: h.max(44.0),
            scroll_finger: None,
        }));
        self.start_auto_scroll(model);
    }

    /// 卡片主体按下时记录待激活拖拽：触屏等待 180ms 静止长按，鼠标等待 >4pt 拖动。
    #[allow(clippy::too_many_arguments)]
    pub(super) fn arm_card_drag(
        self,
        model: Signal<ListModel>,
        section_id: String,
        index: usize,
        row: ListRow,
        show_icons: bool,
        plain: bool,
        touch: &TouchEvent,
    ) {
        if touch.phase != TouchPhase::Start || self.is_dragging() {
            return;
        }
        let Some(p) = touch.points.iter().find(|p| p.changed) else {
            return;
        };
        let hold_gen = self.hold_gen.get();
        let mut gen_ref = hold_gen.borrow_mut();
        *gen_ref = gen_ref.wrapping_add(1);
        let generation = *gen_ref;
        drop(gen_ref);

        self.cancel_hold();
        let pending = PendingDrag {
            row: row.clone(),
            show_icons,
            plain,
            section_id: section_id.clone(),
            index,
            pointer_id: p.id,
            start_page_y: p.page.y.0,
            pointer_type: p.pointer_type,
            generation,
        };
        *self.pending.get().borrow_mut() = Some(pending);

        if p.pointer_type == PointerType::Touch {
            let pointer_id = p.id;
            let start_y = p.page.y.0;
            let task = spawn(async move {
                nsh_core::element::timer(Duration::from_millis(HOLD_DELAY_MS)).await;
                let matches = self
                    .pending
                    .get()
                    .borrow()
                    .as_ref()
                    .is_some_and(|pending| pending.generation == generation);
                if matches && !self.is_dragging() {
                    self.begin_drag(
                        model, section_id, index, row, show_icons, plain, pointer_id, start_y,
                    );
                }
            });
            *self.hold_task.get().borrow_mut() = Some(task);
        }
    }

    fn start_auto_scroll(self, model: Signal<ListModel>) {
        self.stop_auto_scroll();
        let task = spawn(async move {
            loop {
                next_frame().await;
                let Some(drag) = self.active.get_untracked() else {
                    break;
                };
                // 第二根手指正在手动快滚时，不叠加边缘自动滚动。
                if drag.scroll_finger.is_some() {
                    continue;
                }
                let (vp_h, max_scroll) = {
                    let m = self.metrics.get();
                    let m = m.borrow();
                    (m.viewport_height, m.max_scroll())
                };
                if vp_h <= EDGE_SCROLL_ZONE * 2.0 || max_scroll <= 0.5 {
                    continue;
                }
                let center_y = drag.card_y + drag.card_height * 0.5;
                let delta = if center_y < EDGE_SCROLL_ZONE {
                    let ratio = ((EDGE_SCROLL_ZONE - center_y) / EDGE_SCROLL_ZONE).clamp(0.0, 1.0);
                    -(2.0 + 12.0 * ratio * ratio)
                } else if center_y > vp_h - EDGE_SCROLL_ZONE {
                    let ratio =
                        ((center_y - (vp_h - EDGE_SCROLL_ZONE)) / EDGE_SCROLL_ZONE).clamp(0.0, 1.0);
                    2.0 + 12.0 * ratio * ratio
                } else {
                    0.0
                };
                if delta == 0.0 {
                    continue;
                }
                let cur = self.scroll_y.get();
                let next = (cur + delta).clamp(0.0, max_scroll);
                if (next - cur).abs() > 0.1 {
                    self.scroll_y.replace(next);
                    self.scroll_ref.scroll_to(point(px(0.), px(next)), false);
                    self.recompute_target(model);
                }
            }
        });
        *self.auto_scroll_task.get().borrow_mut() = Some(task);
    }

    fn recompute_target(self, model: Signal<ListModel>) {
        let Some(drag) = self.active.get_untracked() else {
            return;
        };
        let cur_scroll = self.scroll_y.get();
        let center_content_y = drag.card_y + cur_scroll + drag.card_height * 0.5;

        let next_to = model.with_untracked(|m| {
            let section = m.sections.iter().find(|s| s.id == drag.section_id)?;
            let metrics = self.metrics.get();
            let metrics = metrics.borrow();

            let mut best = drag.to_index;
            let mut closest_dist = f32::INFINITY;
            for (idx, r) in section.rows.iter().enumerate() {
                if !m.can_reorder_row(r) {
                    continue;
                }
                let Some((_, top, _, h)) = metrics.row_content_rect(&section.id, &r.id) else {
                    continue;
                };
                let slot_center = top + h * 0.5;
                let dist = (center_content_y - slot_center).abs();
                if dist < closest_dist {
                    closest_dist = dist;
                    best = idx;
                }
            }
            Some(best)
        });

        if let Some(target) = next_to
            && target != drag.to_index
        {
            #[cfg(any(target_os = "ios", target_os = "android"))]
            crate::haptics::selection();
            self.active.update(|slot| {
                if let Some(d) = slot.as_mut() {
                    d.to_index = target;
                }
            });
        }
    }

    /// 外层容器统一处理所有手指事件：
    /// - 卡片待机状态下的长按取消 / 鼠标启动；
    /// - 第一根手指驱动浮动卡片跟随与最终落位；
    /// - 第二根手指在列表上直接滑动快速滚动并同步更新落点。
    pub(super) fn handle_touch(
        self,
        touch: &TouchEvent,
        model: Signal<ListModel>,
        send: impl Fn(&str, ListAction),
    ) {
        // 1. 若尚未浮起，处理卡片主体待激活状态（滑动取消长按 / 鼠标超阈值启动）。
        if !self.is_dragging() {
            let pending_snapshot = self.pending.get().borrow().clone();
            if let Some(pending) = pending_snapshot {
                let finger = touch.points.iter().find(|p| p.id == pending.pointer_id);
                match (touch.phase, finger) {
                    (TouchPhase::Cancel, _) => self.cancel_hold(),
                    (TouchPhase::End, Some(p)) if p.changed => self.cancel_hold(),
                    (TouchPhase::End, None) => self.cancel_hold(),
                    (TouchPhase::Move, Some(p)) => {
                        let dist = (p.page.y.0 - pending.start_page_y).abs();
                        if pending.pointer_type == PointerType::Touch {
                            if dist > HOLD_SLOP_PT {
                                self.cancel_hold();
                            }
                        } else if dist > MOUSE_DRAG_SLOP_PT {
                            self.begin_drag(
                                model,
                                pending.section_id,
                                pending.index,
                                pending.row,
                                pending.show_icons,
                                pending.plain,
                                pending.pointer_id,
                                p.page.y.0,
                            );
                        }
                    }
                    _ => {}
                }
            }
            return;
        }

        let Some(mut drag) = self.active.get_untracked() else {
            return;
        };

        // 2. 检查第一根手指是否抬起或取消 -> 提交排序结果；
        //    第二根手指抬起/取消时绝不打断第一根手指的拖拽。
        let primary_point = touch.points.iter().find(|p| p.id == drag.pointer_id);
        let other_changed = touch
            .points
            .iter()
            .any(|p| p.id != drag.pointer_id && p.changed);
        let primary_ended = match (touch.phase, primary_point) {
            (TouchPhase::Cancel, Some(p)) => p.changed,
            (TouchPhase::Cancel, None) => !other_changed,
            (TouchPhase::End, Some(p)) => p.changed,
            (TouchPhase::End, None) => !other_changed,
            _ => false,
        };
        if primary_ended {
            self.finish_drag(send, touch.phase == TouchPhase::Cancel);
            return;
        }

        let mut needs_recompute = false;
        let (vp_h, max_scroll) = {
            let m = self.metrics.get();
            let m = m.borrow();
            (m.viewport_height, m.max_scroll())
        };

        // 3. 更新第一根手指位置与浮动卡片 Y 坐标。
        if let Some(p) = primary_point {
            let page_y = p.page.y.0;
            if (page_y - drag.finger_page_y).abs() > 0.1 {
                drag.finger_page_y = page_y;
                let max_y = (vp_h - drag.card_height).max(0.0);
                drag.card_y =
                    (drag.start_card_y + (page_y - drag.start_finger_page_y)).clamp(0.0, max_y);
                needs_recompute = true;
            }
        }

        // 4. 第二根手指快速滑动列表（忽略当前已抬起的点）。
        let second_finger = touch.points.iter().find(|p| {
            p.id != drag.pointer_id
                && !(matches!(touch.phase, TouchPhase::End | TouchPhase::Cancel) && p.changed)
        });
        if let Some(sf) = second_finger {
            let sy = sf.page.y.0;
            if let Some((prev_id, prev_y)) = drag.scroll_finger
                && prev_id == sf.id
            {
                let dy = prev_y - sy;
                if dy.abs() > 0.1 && max_scroll > 0.5 {
                    let cur = self.scroll_y.get();
                    let next = (cur + dy).clamp(0.0, max_scroll);
                    if (next - cur).abs() > 0.1 {
                        self.scroll_y.replace(next);
                        self.scroll_ref.scroll_to(point(px(0.), px(next)), false);
                        needs_recompute = true;
                    }
                }
            }
            drag.scroll_finger = Some((sf.id, sy));
        } else {
            drag.scroll_finger = None;
        }

        self.active.set(Some(drag));
        if needs_recompute {
            self.recompute_target(model);
        }
    }

    pub(super) fn finish_drag(self, send: impl Fn(&str, ListAction), cancelled: bool) {
        self.stop_auto_scroll();
        self.cancel_hold();
        let Some(drag) = self.active.get_untracked() else {
            return;
        };
        nsh_core::element::batch(|| {
            self.active.set(None);
            if !cancelled && drag.from_index != drag.to_index {
                send(
                    &drag.row.id,
                    ListAction::Reorder {
                        section: drag.section_id,
                        from: drag.from_index,
                        to: drag.to_index,
                    },
                );
            }
        });
    }

    /// 计算分组内指定下标行在当前拖拽预览态下的视觉位移（正值下移、负值上移）。
    pub(super) fn row_offset_y(self, section_id: &str, index: usize) -> Points {
        self.active.with(|slot| {
            let Some(d) = slot.as_ref() else {
                return px(0.);
            };
            if d.section_id != section_id {
                return px(0.);
            }
            if d.from_index < d.to_index && index > d.from_index && index <= d.to_index {
                px(-d.card_height)
            } else if d.to_index < d.from_index && index >= d.to_index && index < d.from_index {
                px(d.card_height)
            } else {
                px(0.)
            }
        })
    }

    /// 判断某行是否正是当前被拎起浮动的原位占位行。
    pub(super) fn is_lifted(self, section_id: &str, index: usize) -> bool {
        self.active.with(|slot| {
            slot.as_ref()
                .is_some_and(|d| d.section_id == section_id && d.from_index == index)
        })
    }
}

/// 仿 iOS `UICellAccessoryReorder` 的三横线排序把手图标。
fn reorder_grip_glyph(alpha: f32) -> impl IntoElement {
    view()
        .w(px(16.))
        .flex_col()
        .gap(px(3.))
        .children((0..3).map(move |_| {
            view()
                .w_full()
                .h(px(1.5))
                .rounded_full()
                .bg(move || theme().muted_foreground.opacity(alpha))
        }))
}

/// 排序把手图标（右侧 `≡` 三横线，命中区域 36×40pt，按下立即启动拖拽）。
pub(super) fn reorder_handle(
    reorder: BasicReorder,
    model: Signal<ListModel>,
    section_id: String,
    index: usize,
    row: ListRow,
    show_icons: bool,
    plain: bool,
) -> impl IntoElement {
    view()
        .w(px(36.))
        .h(px(40.))
        .mr(px(-6.))
        .items_center()
        .justify_center()
        .cursor(Cursor::Grab)
        .accessible(true)
        .label(format!("拖动排序 {}", row.title))
        .claim_touches(TouchClaim::on_start())
        .on_touch(move |e: &TouchEvent| {
            if e.phase == TouchPhase::Start
                && !reorder.is_dragging()
                && let Some(p) = e.points.iter().find(|p| p.changed)
            {
                reorder.begin_drag(
                    model,
                    section_id.clone(),
                    index,
                    row.clone(),
                    show_icons,
                    plain,
                    p.id,
                    p.page.y.0,
                );
            }
        })
        .child(reorder_grip_glyph(0.55))
}

/// 浮起拖拽卡片浮层：位于滚动容器之上，视觉上还原行内容并带有阴影与轻微放大效果。
pub(super) fn floating_card_overlay(reorder: BasicReorder) -> impl IntoElement {
    view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None)
        .child(dynamic(move || {
            let Some(drag) = reorder.active.get() else {
                return view().hidden().into_element();
            };
            let r = &drag.row;
            let mut label = view().flex_1().min_w_0().gap(px(2.)).child(
                text(r.title.clone())
                    .text_size(px(17.))
                    .line_height(px(22.))
                    .text_color(|| theme().card_foreground),
            );
            if !r.subtitle.is_empty() {
                label = label.child(
                    text(r.subtitle.clone())
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .text_color(|| theme().muted_foreground),
                );
            }
            let mut row_view = view()
                .flex_row()
                .items_center()
                .gap_3()
                .px_4()
                .min_h(px(drag.card_height))
                .py(px(10.));
            if let Some((glyph, color)) = &r.glyph {
                row_view = row_view.child(
                    view().w(px(24.)).items_center().justify_center().child(
                        text(glyph.clone())
                            .text_size(px(22.))
                            .text_color(rgb(*color)),
                    ),
                );
            } else if drag.show_icons
                && let Some(icon) = basic::symbol(&r.symbol)
            {
                row_view = row_view.child(
                    view().w(px(24.)).items_center().justify_center().child(
                        ui::icon()
                            .name(icon)
                            .text_color(|| theme().primary)
                            .w(px(22.))
                            .h(px(22.)),
                    ),
                );
            }
            row_view = row_view.child(label).child(
                view()
                    .w(px(36.))
                    .items_center()
                    .justify_center()
                    .child(reorder_grip_glyph(0.75)),
            );

            view()
                .absolute()
                .left(px(drag.card_x))
                .top(px(drag.card_y))
                .w(px(drag.card_width))
                .bg(|| theme().card)
                .rounded(move || if drag.plain { px(12.) } else { theme().radius })
                .border_1()
                .border_color(|| theme().border.opacity(0.65))
                .shadow_xl()
                .scale(1.02)
                .child(row_view)
                .into_element()
        }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::TouchPoint;

    fn touch_point(id: u32, y: f32, changed: bool) -> TouchPoint {
        TouchPoint {
            id,
            target: nsh_core::NodeId::default(),
            path: Vec::new(),
            page: point(px(200.), px(y)),
            location: point(px(200.), px(y)),
            changed,
            pointer_type: PointerType::Touch,
            pressure: 0.5,
            tilt_x: 0.0,
            tilt_y: 0.0,
            coalesced: Vec::new(),
            eraser: false,
            barrel: false,
        }
    }

    fn touch_event(phase: TouchPhase, points: Vec<TouchPoint>) -> TouchEvent {
        TouchEvent {
            phase,
            timestamp: 0.0,
            points,
            activated: None,
            modifiers: Default::default(),
        }
    }

    #[test]
    fn second_finger_scrolls_without_interrupting_primary_drag() {
        #[component]
        fn Harness() -> impl IntoElement {
            let mut sec = ListSection::new("s", "排序");
            for i in 0..12 {
                sec = sec.row(ListRow::new(format!("r{i}"), format!("行 {i}")));
            }
            let m = ListModel {
                reordering: true,
                sections: vec![sec],
                ..ListModel::default()
            };
            let events = Rc::new(RefCell::new(Vec::<(String, ListAction)>::new()));
            let events_out = events.clone();

            let model = signal(m.clone());
            let scroll_ref = element_ref();
            let reorder = BasicReorder::new(scroll_ref);
            reorder.set_viewport_height(400.0);
            reorder.set_safe_layout(0.0, 0.0, 840.0);
            reorder.set_body_layout(0.0, 0.0, 840.0);
            reorder.set_section_origin("s", 0.0, 0.0);
            for i in 0..12 {
                reorder.set_row_rect(
                    &format!("r{i}"),
                    &Bounds::new(
                        point(px(0.), px(i as f32 * 70.0)),
                        Size::new(px(360.), px(70.)),
                    ),
                );
            }

            let send = move |id: &str, action: ListAction| {
                events_out.borrow_mut().push((id.to_owned(), action));
            };

            // 第一根手指（id=1）拎起第 0 行
            reorder.begin_drag(
                model,
                "s".into(),
                0,
                m.sections[0].rows[0].clone(),
                false,
                true,
                1,
                35.0,
            );
            assert!(reorder.is_dragging());

            // 第二根手指（id=2）按下并向上滑动 280pt（列表向下滚 280pt），第一根手指不动
            reorder.handle_touch(
                &touch_event(
                    TouchPhase::Start,
                    vec![touch_point(1, 35.0, false), touch_point(2, 350.0, true)],
                ),
                model,
                &send,
            );
            reorder.handle_touch(
                &touch_event(
                    TouchPhase::Move,
                    vec![touch_point(1, 35.0, false), touch_point(2, 70.0, true)],
                ),
                model,
                &send,
            );
            assert!(reorder.is_dragging());
            assert!(reorder.scroll_y.get() >= 279.0);
            assert!(reorder.active.get_untracked().unwrap().to_index >= 3);

            // 第二根手指抬起（即使事件只携带 changed 的第二根手指），第一根手指拖拽仍不被打断
            reorder.handle_touch(
                &touch_event(TouchPhase::End, vec![touch_point(2, 70.0, true)]),
                model,
                &send,
            );
            assert!(reorder.is_dragging());
            assert!(events.borrow().is_empty());

            // 第一根手指抬起 -> 正式提交排序事件
            reorder.handle_touch(
                &touch_event(TouchPhase::End, vec![touch_point(1, 35.0, true)]),
                model,
                &send,
            );
            assert!(!reorder.is_dragging());

            let fired = events.borrow();
            assert_eq!(fired.len(), 1);
            assert_eq!(fired[0].0, "r0");
            match &fired[0].1 {
                ListAction::Reorder { section, from, to } => {
                    assert_eq!(section, "s");
                    assert_eq!(*from, 0);
                    assert!(*to >= 3);
                }
                other => panic!("unexpected action: {other:?}"),
            }
            text("ok")
        }

        let cfg = nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Harness>());
        let mut app = nsh_testing::Headless::start(cfg).unwrap();
        app.wait_for("text:ok").unwrap();
    }
}
