//! Basic 版使用 NSH Item 排版，行事件和平台配件共用受控模型。
use super::*;
use std::{cell::RefCell, collections::HashMap, rc::Rc};

type PulseMap = Rc<RefCell<HashMap<String, AnimatedValue>>>;

/// 按行 ID 跨结构重建复用轻点高亮动画，避免切换开关增删分组时中断当前行按压高亮。
#[derive(Clone, Copy)]
struct TapPulses(Stored<(nsh_core::element::Owner, PulseMap)>);

impl TapPulses {
    fn new() -> Self {
        Self(stored((
            nsh_core::element::Owner::current(),
            Rc::new(RefCell::new(HashMap::new())),
        )))
    }

    fn pulse_for(self, id: &str) -> AnimatedValue {
        let (owner, map) = self.0.get();
        let mut map = map.borrow_mut();
        *map.entry(id.to_owned())
            .or_insert_with(|| owner.run(|| animated_value(0.)))
    }

    fn retain_from(self, m: &ListModel) {
        let (_, map) = self.0.get();
        let mut map = map.borrow_mut();
        if map.is_empty() {
            return;
        }
        let live: BTreeSet<&str> = m
            .sections
            .iter()
            .flat_map(|s| &s.rows)
            .map(|r| r.id.as_str())
            .collect();
        map.retain(|id, _| live.contains(id.as_str()));
    }
}

fn row_pulse(id: &str) -> AnimatedValue {
    use_context::<TapPulses>().map_or_else(|| animated_value(0.), |pulses| pulses.pulse_for(id))
}

#[derive(Debug, Clone, PartialEq, Props)]
struct BasicListSafeXProps {
    extra: Prop<Points>,
    plain_bg: Prop<bool>,
    edges: Prop<ui::SafeAreaEdges>,
    children: Prop<Children>,
}

#[component]
fn BasicListSafeX(props: BasicListSafeXProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let extra = props.extra;
    let plain_bg = props.plain_bg;
    let edges = props.edges;
    view()
        .pb(move || edges.get().apply(cx.insets()).bottom + px(24.))
        .pl(move || edges.get().apply(cx.insets()).left + extra.get())
        .pr(move || edges.get().apply(cx.insets()).right + extra.get())
        .when(plain_bg.get_untracked(), |v| v.bg(|| theme().card))
        .child(props.children)
}

pub(super) struct BasicBodyOptions {
    pub(super) native_controls: Option<Reactive<bool>>,
    pub(super) separator_left: Option<Reactive<Points>>,
    pub(super) separator_right: Option<Reactive<Points>>,
    pub(super) item_padding: Option<Reactive<EdgeInsets>>,
    pub(super) card_layout: Option<Reactive<ListCardLayout>>,
    pub(super) safe_area_edges: Option<Reactive<ui::SafeAreaEdges>>,
    pub(super) feedback: RowFeedback,
    pub(super) reorder: reorder::BasicReorder,
}

pub(super) fn body(
    model: Signal<ListModel>,
    options: BasicBodyOptions,
    send: impl Fn(&str, ListAction) + Copy + 'static,
) -> impl IntoElement {
    let BasicBodyOptions {
        native_controls,
        separator_left,
        separator_right,
        item_padding,
        card_layout,
        safe_area_edges,
        feedback,
        reorder,
    } = options;
    let grid_width = signal(390.0_f32);
    let uniform_card_height = signal(64.0_f32);
    let tap_pulses = TapPulses::new();
    // 导航、编辑选中、对勾、输入、开关和取色只更新绑定，保留滚动位置、焦点和控件实例。
    let structure = computed(move || {
        let mut m = model.get();
        m.validate();
        m.opened = None;
        m.selected.clear();
        for r in m.sections.iter_mut().flat_map(|s| &mut s.rows) {
            if r.kind == ListKind::Action {
                r.checked = false;
            }
            match &mut r.kind {
                ListKind::Action | ListKind::Static | ListKind::Navigation | ListKind::Input(_) => {
                    r.value.clear()
                }
                ListKind::Color(hex) => {
                    *hex = 0;
                    r.value.clear();
                }
                ListKind::Switch(v) => *v = false,
                _ => {}
            }
        }
        m
    });
    dynamic(move || {
        provide_context(feedback);
        provide_context(tap_pulses);
        let m = structure.get();
        tap_pulses.retain_from(&m);
        let prefer_native_controls = native_controls.as_ref().is_none_or(Reactive::get);
        let has_menus = !m.editing
            && !m.disabled
            && m.sections.iter().any(|s| {
                s.header_menu.is_some()
                    || s.rows.iter().any(|r| {
                        !r.disabled
                            && (matches!(
                                r.kind,
                                ListKind::Picker(_) | ListKind::Dropdown(_) | ListKind::Wheel(_)
                            ) || r.trailing_menu.is_some()
                                || !m.actions(s, r).is_empty())
                    })
            });
        let prefer_native_menu = if has_menus {
            native_controls
                .as_ref()
                .map_or_else(ui::prefer_native_menu, Reactive::get)
        } else {
            false
        };
        let native_switch = prefer_native_controls && ui::system_controls::available();
        let native_menu = prefer_native_menu && ui::system_controls::available();
        let system_menu = prefer_native_menu
            && matches!(
                nsh_core::element::os(),
                nsh_core::platform::Os::Ios
                    | nsh_core::platform::Os::Android
                    | nsh_core::platform::Os::MacOs
                    | nsh_core::platform::Os::Windows
            );
        let mut body = view().on_layout(move |frame: &Bounds<Points>| {
            reorder.set_body_layout(frame.origin.x.0, frame.origin.y.0, frame.size.height.0);
            if m.cards {
                let w = frame.size.width.0;
                if w > 0. && (grid_width.get_untracked() - w).abs() > 1. {
                    grid_width.set(w);
                }
            }
        });
        for s in &m.sections {
            if !s.title.is_empty() || s.header_menu.is_some() {
                body = body.child(header(s, m.disabled || m.editing, native_menu, send));
            }
            // 全组均指定图标时，缺少对应 NSH 图标就统一省略，保持目录文字对齐。
            let show_icons = !s.rows.iter().all(|r| !r.symbol.is_empty())
                || s.rows.iter().all(|r| symbol(&r.symbol).is_some());
            if m.cards {
                let layout_src = card_layout.clone();
                let resolved_layout = computed(move || {
                    layout_src
                        .as_ref()
                        .map_or_else(ListCardLayout::default, Reactive::get)
                });
                let columns = computed(move || {
                    let layout = resolved_layout.get();
                    layout.columns_for_width(grid_width.get())
                });
                effect(move || {
                    let _ = columns.get();
                    let _ = resolved_layout.get();
                    uniform_card_height.set(64.0);
                });
                let section = s.clone();
                let list_model = m.clone();
                let item_padding_grid = item_padding.clone();
                let grid = dynamic(move || {
                    let layout = resolved_layout.get();
                    let cols = columns.get().max(1);
                    let spacing = layout.spacing.max(px(0.));
                    let height_mode = layout.height;
                    let mut container = view().gap(spacing).when(
                        section.title.is_empty() && section.header_menu.is_none(),
                        |v| v.mt_4(),
                    );
                    for chunk in section.rows.chunks(cols) {
                        let mut line = view()
                            .flex_row()
                            .gap(spacing)
                            .when(height_mode == ListCardHeight::Intrinsic, |v| {
                                v.items_start()
                            });
                        for r in chunk {
                            let actions = list_model.actions(&section, r);
                            let has_menu = !list_model.editing
                                && !list_model.disabled
                                && !r.disabled
                                && !actions.is_empty();
                            let menu = if has_menu {
                                Some(RowMenu {
                                    actions,
                                    system: system_menu,
                                    #[cfg(target_os = "android")]
                                    anchor: element_ref(),
                                    #[cfg(target_os = "android")]
                                    shared_open: signal(false),
                                })
                            } else {
                                None
                            };
                            let mut tile = card_item(
                                model,
                                &list_model,
                                r,
                                show_icons,
                                item_padding_grid.clone(),
                                height_mode,
                                uniform_card_height,
                                send,
                            );
                            if let Some(menu) = menu {
                                #[cfg(target_os = "ios")]
                                if system_menu {
                                    tile = view()
                                        .flex_1()
                                        .min_w_0()
                                        .when(height_mode != ListCardHeight::Intrinsic, |v| {
                                            v.h_full()
                                        })
                                        .rounded(px(20.))
                                        .overflow_hidden()
                                        .child(tile)
                                        .child(ios::row_menu(actions, r.id.clone(), send))
                                        .into_element();
                                } else {
                                    tile = context_menu(tile, menu, &r.id, send);
                                }
                                #[cfg(not(target_os = "ios"))]
                                {
                                    tile = context_menu(tile, menu, &r.id, send);
                                }
                                #[cfg(target_os = "android")]
                                {
                                    tile = view()
                                        .flex_1()
                                        .min_w_0()
                                        .when(height_mode != ListCardHeight::Intrinsic, |v| {
                                            v.h_full()
                                        })
                                        .child(tile)
                                        .child(menu.android_anchor(r.id.clone(), send))
                                        .into_element();
                                }
                            }
                            line = line.child(
                                view()
                                    .flex_1()
                                    .min_w_0()
                                    .when(height_mode != ListCardHeight::Intrinsic, |v| v.h_full())
                                    .child(tile),
                            );
                        }
                        for _ in chunk.len()..cols {
                            line = line.child(view().flex_1().min_w_0());
                        }
                        container = container.child(line);
                    }
                    container
                });
                body = body.child(grid);
                if !s.footer.is_empty() {
                    body = body.child(
                        text(s.footer.clone())
                            .px_4()
                            .pt_2()
                            .pb_1()
                            .text_size(px(13.))
                            .line_height(px(18.))
                            .text_color(|| theme().muted_foreground),
                    );
                }
                continue;
            }
            let section_id_layout = s.id.clone();
            let mut card = ui::item_group()
                .bg(|| theme().card)
                .text_color(|| theme().card_foreground)
                .when(!m.plain, |v| v.rounded(|| theme().radius).overflow_hidden())
                .on_layout(move |frame: &Bounds<Points>| {
                    reorder.set_section_origin(
                        &section_id_layout,
                        frame.origin.x.0,
                        frame.origin.y.0,
                    );
                });
            if s.title.is_empty() && s.header_menu.is_none() {
                card = card.mt_4();
            }
            for (index, r) in s.rows.iter().enumerate() {
                if index > 0 {
                    let previous = &s.rows[index - 1];
                    let icon = previous.glyph.is_some()
                        || (show_icons && symbol(&previous.symbol).is_some());
                    let marker =
                        m.editing && !m.disabled && !previous.disabled && previous.selectable;
                    let left = separator_left.clone();
                    let right = separator_right.clone();
                    let divider = view()
                        .h(|| {
                            // 约半个逻辑点，取整后再布局，避免 3 倍屏交替出现 1、2 像素。
                            let scale = nsh_core::element::pixel_ratio().max(1.);
                            px((0.5 * scale).round().max(1.) / scale)
                        })
                        .ml(move || {
                            let title =
                                16. + if icon { 40. } else { 0. } + if marker { 32. } else { 0. };
                            left.as_ref().map_or(px(title), Reactive::get).max(px(0.))
                        })
                        .mr(move || right.as_ref().map_or(px(16.), Reactive::get).max(px(0.)))
                        .bg(|| theme().muted_foreground.opacity(0.30));
                    // 相邻已选行的底色贯穿分割线两端的留白。
                    card = if marker && !r.disabled && r.selectable {
                        let above = previous.id.clone();
                        let below = r.id.clone();
                        card.child(
                            view()
                                .bg(move || {
                                    edit_background(model.with(|m| {
                                        m.selected.contains(&above) && m.selected.contains(&below)
                                    }))
                                })
                                .child(divider),
                        )
                    } else {
                        card.child(divider)
                    };
                }
                let actions = m.actions(s, r);
                let has_menu = !m.editing && !m.disabled && !r.disabled && !actions.is_empty();
                let full_preview = system_menu && cfg!(target_os = "ios");
                let label_menu = has_menu
                    && !full_preview
                    && matches!(
                        r.kind,
                        ListKind::Input(_)
                            | ListKind::Picker(_)
                            | ListKind::Dropdown(_)
                            | ListKind::Wheel(_)
                    );
                let menu = if has_menu {
                    Some(RowMenu {
                        actions,
                        system: system_menu,
                        #[cfg(target_os = "android")]
                        anchor: element_ref(),
                        #[cfg(target_os = "android")]
                        shared_open: signal(false),
                    })
                } else {
                    None
                };
                let reorder_slot = m.can_reorder_row(r).then(|| RowReorderSlot {
                    reorder,
                    section_id: s.id.clone(),
                    index,
                    show_icons,
                    plain: m.plain,
                });
                let mut content = row(
                    model,
                    &m,
                    r,
                    RowRenderFlags {
                        native_switch,
                        native_menu,
                        show_icons,
                    },
                    item_padding.clone(),
                    menu.filter(|_| label_menu),
                    reorder_slot.clone(),
                    send,
                );
                if let Some(menu) = menu.filter(|_| !label_menu) {
                    #[cfg(target_os = "ios")]
                    if full_preview {
                        // 用真实的行做菜单预览。只有分组外侧圆角，分割线留在原位。
                        let wrapper = view()
                            .bg(|| theme().card)
                            .when(!m.plain && index == 0, |v| v.rounded_t(|| theme().radius))
                            .when(!m.plain && index + 1 == s.rows.len(), |v| {
                                v.rounded_b(|| theme().radius)
                            })
                            .child(content)
                            .child(ios::row_menu(actions, r.id.clone(), send));
                        card = card.child(wrapper);
                        continue;
                    }
                    content = context_menu(content, menu, &r.id, send);
                }
                #[cfg(target_os = "android")]
                if let Some(menu) = menu {
                    content = view()
                        .child(content)
                        .child(menu.android_anchor(r.id.clone(), send))
                        .into_element();
                }
                if let Some(slot) = reorder_slot {
                    let id_rect = r.id.clone();
                    let sec_off = slot.section_id.clone();
                    let sec_op = slot.section_id.clone();
                    let sec_arm = slot.section_id.clone();
                    let row_arm = r.clone();
                    content = view()
                        .on_layout(move |frame: &Bounds<Points>| {
                            slot.reorder.set_row_rect(&id_rect, frame);
                        })
                        .translate_y(move || slot.reorder.row_offset_y(&sec_off, slot.index))
                        .opacity(move || {
                            if slot.reorder.is_lifted(&sec_op, slot.index) {
                                0.0_f32
                            } else {
                                1.0_f32
                            }
                        })
                        .on_touch(move |e: &nsh_core::TouchEvent| {
                            slot.reorder.arm_card_drag(
                                model,
                                sec_arm.clone(),
                                slot.index,
                                row_arm.clone(),
                                slot.show_icons,
                                slot.plain,
                                e,
                            );
                        })
                        .child(content)
                        .into_element();
                }
                card = card.child(content);
            }
            body = body.child(card);
            if !s.footer.is_empty() {
                body = body.child(
                    text(s.footer.clone())
                        .px_4()
                        .pt_2()
                        .pb_1()
                        .text_size(px(13.))
                        .line_height(px(18.))
                        .text_color(|| theme().muted_foreground),
                );
            }
        }
        let edges = safe_area_edges.clone();
        view()
            .on_layout(move |frame: &Bounds<Points>| {
                reorder.set_safe_layout(frame.origin.x.0, frame.origin.y.0, frame.size.height.0);
            })
            .child(
                basic_list_safe_x()
                    .extra(if !m.cards && m.plain { px(0.) } else { px(16.) })
                    .plain_bg(!m.cards && m.plain)
                    .edges(move || {
                        edges.as_ref().map_or(
                            ui::SafeAreaEdges::HORIZONTAL.with_bottom(true),
                            Reactive::get,
                        )
                    })
                    .child(body),
            )
    })
}

#[derive(Clone, Copy)]
struct RowMenu<'a> {
    actions: &'a [String],
    system: bool,
    #[cfg(target_os = "android")]
    anchor: nsh_core::element::ElementRef,
    #[cfg(target_os = "android")]
    shared_open: Signal<bool>,
}

#[cfg(target_os = "android")]
impl RowMenu<'_> {
    fn android_anchor(self, key: String, send: impl Fn(&str, ListAction) + 'static) -> AnyElement {
        if !self.system {
            let open = self.shared_open;
            let mut menu = ui::dropdown_menu()
                .open(move || Some(open.get()))
                .align(nsh_core::overlay::Align::Center)
                .trigger(view().w_full().h(px(0.)))
                .on_open_change(move |e: &nsh_ui::DropdownMenuEvent| {
                    if let nsh_ui::DropdownMenuEvent::OpenChange(next, _) = e {
                        open.set(*next);
                    }
                });
            let send = std::rc::Rc::new(send);
            for action in self.actions {
                let key = key.clone();
                let value = action.clone();
                let send = send.clone();
                menu = menu.child(
                    ui::dropdown_menu_item()
                        .on_select(move || send(&key, ListAction::Menu(value.clone())))
                        .child(action.clone()),
                );
            }
            return crate::theme::theme_scope()
                .tokens(crate::theme::ScopeTokens::new().set("menu-presentation", 1))
                .absolute()
                .bottom(px(0.))
                .left(px(0.))
                .right(px(0.))
                .child(menu)
                .into_element();
        }
        let items: Vec<_> = self
            .actions
            .iter()
            .map(|action| serde_json::json!({"id":action,"label":action}))
            .collect();
        // 不接管触摸，只提供整行宽度与底边坐标。输入框仍有自己的文本编辑菜单。
        native("nsh-components/select")
            .absolute()
            .inset_0()
            .accessibility_elements_hidden(true)
            .pointer_events(PointerEvents::None)
            .element_ref(&self.anchor)
            .prop("state", move || {
                let rgba = |color| nsh_core::Color::from(nsh_core::element::color(color)).0;
                serde_json::json!({
                    "items": items, "actionsOnly": true, "mode": "Context",
                    "background": rgba(theme().card),
                    "foreground": rgba(theme().card_foreground),
                    "color": rgba(theme().primary),
                })
            })
            .on_native_event(move |e: &nsh_core::element::NativeEvent| {
                if e.name.as_ref() == "change"
                    && let Some(id) = e.data.as_str()
                {
                    send(&key, ListAction::Menu(id.into()));
                }
            })
            .into_element()
    }
}

fn context_menu(
    content: AnyElement,
    menu: RowMenu<'_>,
    key: &str,
    send: impl Fn(&str, ListAction) + Copy + 'static,
) -> AnyElement {
    #[cfg(target_os = "android")]
    {
        let _ = (send, key);
        // NSH 识别长按和滚动取消，实际菜单使用整行底部的独立锚点。
        let anchor = menu.anchor;
        let system = menu.system;
        let open = menu.shared_open;
        nsh_base::context_menu()
            .trigger(content)
            .open(Some(false))
            .on_open_change(move |event: &nsh_base::ContextMenuEvents| {
                if matches!(event, nsh_base::ContextMenuEvents::OpenChange(true, _)) {
                    if system {
                        anchor.command("open", nsh_core::JsonValue::Null);
                    } else {
                        open.set(true);
                    }
                }
            })
            .into_element()
    }
    #[cfg(not(target_os = "android"))]
    {
        let key = key.to_owned();
        let actions = menu.actions;
        if menu.system {
            let items = actions
                .iter()
                .map(|action| nsh_base::MenuButtonItem::new(action.clone(), action.clone()))
                .collect::<Vec<_>>();
            if matches!(
                nsh_core::element::os(),
                nsh_core::platform::Os::MacOs | nsh_core::platform::Os::Windows
            ) {
                return ui::native_context_menu()
                    .trigger(content)
                    .native(true)
                    .items(items)
                    .on_select(move |id: &SharedString| {
                        send(&key, ListAction::Menu(id.to_string()))
                    })
                    .into_element();
            }
            return nsh_base::context_menu()
                .trigger(content)
                .items(items)
                .on_select(move |id: &SharedString| send(&key, ListAction::Menu(id.to_string())))
                .into_element();
        }
        let mut menu = ui::context_menu().trigger(content);
        for action in actions {
            let value = action.clone();
            let key = key.clone();
            menu = menu.child(
                ui::dropdown_menu_item()
                    .on_select(move || send(&key, ListAction::Menu(value.clone())))
                    .child(action.clone()),
            );
        }
        menu.into_element()
    }
}

fn resolve_list_color(color: ListColor, default: impl FnOnce() -> AdaptiveColor) -> AdaptiveColor {
    match color {
        ListColor::Default => default(),
        ListColor::Primary => theme().primary,
        ListColor::Muted => theme().muted_foreground,
        ListColor::Rgb(hex) => AdaptiveColor::from(rgb(hex & 0xffffff)),
    }
}

#[derive(Clone, Copy)]
struct RowRenderFlags {
    native_switch: bool,
    native_menu: bool,
    show_icons: bool,
}

#[derive(Clone)]
struct RowReorderSlot {
    reorder: reorder::BasicReorder,
    section_id: String,
    index: usize,
    show_icons: bool,
    plain: bool,
}

#[allow(clippy::too_many_arguments)]
fn row(
    model: Signal<ListModel>,
    m: &ListModel,
    r: &ListRow,
    flags: RowRenderFlags,
    item_padding: Option<Reactive<EdgeInsets>>,
    label_menu: Option<RowMenu<'_>>,
    reorder_slot: Option<RowReorderSlot>,
    send: impl Fn(&str, ListAction) + Copy + 'static,
) -> AnyElement {
    let RowRenderFlags {
        native_switch,
        native_menu,
        show_icons,
    } = flags;
    #[cfg(not(any(target_os = "ios", target_os = "android", target_os = "macos")))]
    let _ = native_switch;
    let feedback = use_context::<RowFeedback>().unwrap_or_default();
    let disabled = m.disabled || r.disabled || (m.editing && !r.selectable);
    let alignment = r
        .button_alignment
        .filter(|_| !m.editing && r.kind == ListKind::Action);
    let title_color = r.title_color;
    let subtitle_color = r.subtitle_color;
    let value_color = r.value_color;
    let chevron_color = r.chevron_color;
    let mut label = ui::item_content().gap(px(3.)).child(
        text(r.title.clone())
            .text_color(move || {
                if alignment.is_some() {
                    theme().primary
                } else {
                    resolve_list_color(title_color, || theme().card_foreground)
                }
            })
            .when(alignment == Some(ListButtonAlignment::Center), |v| {
                v.text_center()
            })
            .text_size(px(17.))
            .line_height(px(22.)),
    );
    if !r.subtitle.is_empty() {
        label = label.child(
            text(r.subtitle.clone())
                .text_color(move || resolve_list_color(subtitle_color, || theme().muted_foreground))
                .text_size(px(13.))
                .line_height(px(17.)),
        );
    }
    // Item 默认允许换行，只有 items_center 会让整条 flex 行贴在上沿。
    // 编辑时隐藏输入框，仍为它保留与普通模式相同的高度。
    let input_height = match r.kind {
        ListKind::Input(true) => 94.,
        ListKind::Input(false) => 38.,
        _ => 0.,
    };
    let minimum: f32 = if r.subtitle.is_empty() { 52. } else { 69. };
    let choice_menu = label_menu.is_some() && input_height == 0.;
    let default_py = if choice_menu {
        0.
    } else if matches!(r.kind, ListKind::Input(_) | ListKind::Switch(_)) {
        8.
    } else {
        12.
    };
    let mut row = ui::item()
        .content_center()
        .border(px(0.))
        .rounded_none()
        .gap_3()
        .min_h(px(minimum.max(input_height + 16.)))
        .when(disabled, |v| v.opacity(0.45_f32));
    if let Some(padding) = item_padding {
        let top = padding.clone();
        let right = padding.clone();
        let bottom = padding.clone();
        let left = padding;
        row = row
            .pt(move || if choice_menu { px(0.) } else { top.get().top })
            .pr(move || right.get().right)
            .pb(move || {
                if choice_menu {
                    px(0.)
                } else {
                    bottom.get().bottom
                }
            })
            .pl(move || left.get().left);
    } else {
        row = row.px_4().py(px(default_py));
    }
    let edit_selected = (m.editing && !disabled).then(|| {
        let key = r.id.clone();
        computed(move || model.with(|m| m.selected.contains(&key)))
    });
    if let Some(selected) = edit_selected {
        row = row.child(selection(selected, m.square_selection));
    }
    if let Some((glyph, color)) = &r.glyph {
        row = row.child(
            ui::item_media().w(px(28.)).justify_center().child(
                text(glyph.clone())
                    .text_size(px(26.))
                    .text_color(rgb(*color)),
            ),
        );
    } else if show_icons && let Some(icon) = symbol(&r.symbol) {
        row = row.child(
            ui::item_media().w(px(28.)).child(
                ui::icon()
                    .name(icon)
                    .text_color(|| theme().primary)
                    .w(px(22.))
                    .h(px(22.)),
            ),
        );
    }
    // 行菜单与右侧控件分区，让输入框和选择器各自处理长按。
    if let Some(menu) = label_menu {
        let title = view()
            .flex_row()
            .items_center()
            .when(!choice_menu, |v| {
                v.min_h(px(minimum.max(input_height + 16.))).px_4()
            })
            .when(choice_menu, |v| v.min_h(px(minimum)).py(px(12.)).px_3())
            .child(label);
        row = row.child(
            view()
                .flex_1()
                .min_w_0()
                .when(!choice_menu, |v| v.mx(px(-16.)).my(px(-8.)))
                .when(choice_menu, |v| v.mx(px(-12.)))
                .child(context_menu(title.into_element(), menu, &r.id, send)),
        );
    } else {
        row = row.child(label);
    }
    let id = r.id.clone();
    if !m.editing {
        match &r.kind {
            ListKind::Input(multi) => {
                let key = id.clone();
                let align = if r.search {
                    ListInputAlign::Leading
                } else {
                    r.input_align
                };
                row = row.child(
                    nsh_core::element::input()
                        .w(relative(0.54))
                        .max_w(px(220.))
                        .min_w(px(0.))
                        .h(px(input_height))
                        .multiline(*multi)
                        .when(*multi, |v| {
                            v.submit_behavior(nsh_core::SubmitBehavior::Newline)
                        })
                        .when(align == ListInputAlign::Leading, |v| v.text_left())
                        .when(align == ListInputAlign::Center, |v| v.text_center())
                        .when(align == ListInputAlign::Trailing, |v| v.text_right())
                        .text_size(px(17.))
                        .text_color(|| theme().card_foreground)
                        .label(r.title.clone())
                        .disabled(disabled)
                        .readonly(disabled)
                        .value(move || {
                            model.with(|m| {
                                m.find(&key)
                                    .map(|(_, r)| r.value.clone())
                                    .unwrap_or_default()
                            })
                        })
                        .on_change(move |v: &str| send(&id, ListAction::Input(v.into()))),
                );
            }
            ListKind::Switch(_) => {
                let key = id.clone();
                let checked = move || {
                    model.with(|m| {
                        m.find(&key)
                            .is_some_and(|(_, r)| r.kind == ListKind::Switch(true))
                    })
                };
                #[cfg(any(target_os = "ios", target_os = "android", target_os = "macos"))]
                if native_switch {
                    row = row.child(ui::system_controls::switch_control(
                        &r.title,
                        checked,
                        disabled,
                        r.android_switch_style,
                        move |v| {
                            #[cfg(target_os = "ios")]
                            if ui::haptics::legacy_ios() {
                                switch_feedback(model, &id);
                            }
                            #[cfg(target_os = "android")]
                            switch_feedback(model, &id);
                            send(&id, ListAction::Switch(v));
                        },
                    ));
                } else {
                    row = row.child(basic_switch(r, checked, disabled, send));
                }
                #[cfg(not(any(target_os = "ios", target_os = "android", target_os = "macos")))]
                {
                    row = row.child(basic_switch(r, checked, disabled, send));
                }
            }
            ListKind::Color(_) => {
                let key_bg = id.clone();
                let key_text = id.clone();
                row = row.child(
                    ui::item_actions()
                        .child(
                            view()
                                .size(px(18.))
                                .rounded_full()
                                .border_1()
                                .border_color(|| theme().border)
                                .bg(move || AdaptiveColor::from(rgb(color::hex(model, &key_bg)))),
                        )
                        .child(
                            text(move || format!("#{:06x}", color::hex(model, &key_text)))
                                .text_size(px(14.))
                                .text_color(move || {
                                    resolve_list_color(value_color, || theme().primary)
                                }),
                        ),
                );
                if disabled {
                    return row.into_element();
                }
                let open = signal(false);
                let sheet = m.color_presentation.sheet(nsh_core::element::os());
                let title = r.title.clone();
                let panel = color::picker(
                    model,
                    id,
                    title,
                    sheet,
                    move || open.get(),
                    move || open.set(false),
                    send,
                );
                let pulse = animated_value(0.);
                return if sheet {
                    let trigger = view().child(tap_layer(pulse)).child(row);
                    view()
                        .child(
                            nsh_base::button()
                                .hover(|v| v.bg(row_hover_bg))
                                .focus_visible(|v| v.border_2().border_color(|| theme().ring))
                                .on_press(move || {
                                    play_tap(pulse);
                                    feedback.tick();
                                    open.set(true);
                                })
                                .child(trigger),
                        )
                        .child(panel)
                        .into_element()
                } else {
                    let trigger = view()
                        .hover(|v| v.bg(row_hover_bg))
                        .child(tap_layer(pulse))
                        .child(row);
                    ui::popover()
                        .align(nsh_core::overlay::Align::End)
                        .trigger(trigger)
                        .on_open(move || {
                            feedback.tick();
                            play_tap(pulse);
                        })
                        .child(panel)
                        .into_element()
                };
            }
            ListKind::Picker(items) | ListKind::Dropdown(items) | ListKind::Wheel(items) => {
                return choice_row(row, r, items, disabled, native_menu, send);
            }
            _ => {
                let key_has_val = id.clone();
                let has_value = computed(move || {
                    model.with(|m| {
                        m.find(&key_has_val)
                            .is_some_and(|(_, r)| !r.value.is_empty())
                    })
                });
                let key_val = id.clone();
                row = row.child(when(has_value, move || {
                    let key_val = key_val.clone();
                    text(move || {
                        model.with(|m| {
                            m.find(&key_val)
                                .map(|(_, r)| r.value.clone())
                                .unwrap_or_default()
                        })
                    })
                    .max_w(relative(0.5))
                    .text_size(px(16.))
                    .text_color(move || {
                        resolve_list_color(value_color, || theme().muted_foreground)
                    })
                }));
                if r.kind == ListKind::Action {
                    row = row.child(when(
                        move || model.with(|m| m.find(&id).is_some_and(|(_, r)| r.checked)),
                        checkmark,
                    ));
                } else if r.checked {
                    row = row.child(checkmark());
                } else if r.kind == ListKind::Navigation && reorder_slot.is_none() {
                    row = row.child(ui::icon().name(ui::IconName::ChevronRight).text_color(
                        move || {
                            resolve_list_color(chevron_color, || {
                                theme().muted_foreground.opacity(0.6)
                            })
                        },
                    ));
                }
            }
        }
    }
    let reorder_guard = reorder_slot.as_ref().map(|s| s.reorder);
    if let Some(slot) = reorder_slot {
        row = row.child(reorder::reorder_handle(
            slot.reorder,
            model,
            slot.section_id,
            slot.index,
            r.clone(),
            slot.show_icons,
            slot.plain,
        ));
    }
    let trailing = r
        .trailing_menu
        .as_ref()
        .filter(|_| !m.editing && r.kind == ListKind::Action);
    if m.press(&r.id).is_none() && trailing.is_none() {
        return row.into_element();
    }
    let key = r.id.clone();
    // 仅确认整行轻点后补足反馈，拖动、长按菜单和直接操作开关都不走这里。
    let pulse = (!m.editing && matches!(r.kind, ListKind::Action | ListKind::Switch(_)))
        .then(|| row_pulse(&r.id));
    #[cfg(target_os = "android")]
    let navigation_pulse =
        (!m.editing && r.kind == ListKind::Navigation).then(|| (animated_value(0.), signal(false)));
    let mut button = nsh_base::button()
        .when(edit_selected.is_none(), |b| b.hover(|v| v.bg(row_hover_bg)))
        .when_some(edit_selected, |b, selected| {
            b.hover(move |v| {
                v.bg(move || {
                    if selected.get() {
                        edit_background(true)
                    } else {
                        row_hover_bg()
                    }
                })
            })
        })
        .when(
            !(cfg!(target_os = "android") && !m.editing && r.kind == ListKind::Navigation),
            |b| {
                if let Some(selected) = edit_selected {
                    b.active(move |v| {
                        v.bg(move || {
                            if selected.get() {
                                theme().card_foreground.opacity(0.24)
                            } else {
                                row_active_bg()
                            }
                        })
                    })
                } else {
                    b.active(|v| v.bg(row_active_bg))
                }
            },
        )
        .focus_visible(|v| v.border_2().border_color(|| theme().ring))
        .on_press(move || {
            if reorder_guard.is_some_and(|r| r.is_dragging()) {
                return;
            }
            if let Some(action) = model.with_untracked(|m| m.press(&key)) {
                if let Some(pulse) = pulse {
                    play_tap(pulse);
                }
                if matches!(action, ListAction::Switch(_)) {
                    switch_feedback(model, &key);
                }
                send(&key, action);
                // 打开分区面板等操作不写入导航栈，补齐短按反馈。
                #[cfg(target_os = "android")]
                if let Some((pulse, pressed)) = navigation_pulse
                    && model.with_untracked(|m| m.opened.is_none())
                {
                    pressed.set(false);
                    play_tap(pulse);
                }
            }
        });
    if let Some(pulse) = pulse {
        button = button.child(tap_layer(pulse));
    }
    if let Some(selected) = edit_selected {
        button = button
            .accessibility_label(r.title.clone())
            .selected(selected)
            .bg(move || edit_background(selected.get()));
    } else if r.kind == ListKind::Navigation {
        let key = r.id.clone();
        let selected = computed(move || model.with(|m| m.opened.as_ref() == Some(&key)));
        button = button
            .accessibility_label(r.title.clone())
            .selected(selected);
        #[cfg(target_os = "ios")]
        {
            button = button.child(ios::selection(move || selected.get()));
        }
        #[cfg(not(target_os = "ios"))]
        {
            // Android 的 active 会先于导航模型回写被移除。按下与 opened 共用一层背景，
            // 短暂延后释放按压态，滚动取消或宿主没有导航时也能自行复位。
            #[cfg(target_os = "android")]
            if let Some((pulse, pressed)) = navigation_pulse {
                let anchor = element_ref();
                let highlighted = android::highlight(anchor, selected);
                let release = stored(None::<Spawned<()>>);
                let clear = move || {
                    if let Some(timer) = release.replace(None) {
                        timer.cancel();
                    }
                    release.replace(Some(set_timeout(
                        std::time::Duration::from_millis(40),
                        move || pressed.set(false),
                    )));
                };
                button = button
                    .on_press_down(move || {
                        if let Some(timer) = release.replace(None) {
                            timer.cancel();
                        }
                        pulse.set(0.);
                        pressed.set(true);
                    })
                    .on_press_up(clear);
                // 长按菜单会取消 press，NSH 不再分发 PressUp，仍可观察原始触摸序列结束。
                return view()
                    .element_ref(&anchor)
                    .on_touch(move |event: &nsh_core::TouchEvent| match event.phase {
                        nsh_core::TouchPhase::End => clear(),
                        nsh_core::TouchPhase::Cancel => pressed.set(false),
                        _ => {}
                    })
                    .child(
                        button
                            .bg(move || nav_background(highlighted.get() || pressed.get()))
                            .child(tap_layer(pulse))
                            .child(row),
                    )
                    .into_element();
            }
            #[cfg(not(target_os = "android"))]
            {
                button = button.bg(move || nav_background(selected.get()));
            }
        }
    }
    if let Some((glyph, items)) = trailing {
        let icon = view().size(px(44.)).justify_center().items_center().child(
            text(glyph.clone())
                .text_size(px(22.))
                .text_color(|| theme().primary),
        );
        let key = r.id.clone();
        let accessory = if disabled || items.is_empty() {
            icon.opacity(0.45_f32).into_element()
        } else {
            choice(
                ChoiceTrigger {
                    row: None,
                    swatches: Default::default(),
                    content: icon.into_element(),
                    label: glyph.clone(),
                    arrow: false,
                    dialog_title: true,
                },
                items,
                None,
                "更多操作",
                native_menu,
                ui::SelectMode::Auto,
                move |v| send(&key, ListAction::Dropdown(v)),
            )
        };
        // 正文按钮铺满整行，尾部菜单独立命中，按下和松开后的高亮共用普通行逻辑。
        return view()
            .child(button.disabled(disabled).pr(px(52.)).child(row))
            .child(
                view()
                    .absolute()
                    .top(px(0.))
                    .bottom(px(0.))
                    .right(px(8.))
                    .justify_center()
                    .child(accessory),
            )
            .into_element();
    }
    button.child(row).into_element()
}

/// 对齐 `nsh-ui` `Tree` 的行交互层级：悬停取 `accent` 半透明，按下与导航打开高亮取 `accent`。
fn row_hover_bg() -> AdaptiveColor {
    theme().accent.opacity(0.5)
}

pub(super) fn row_active_bg() -> AdaptiveColor {
    theme().accent
}

#[cfg(not(target_os = "ios"))]
fn nav_background(on: bool) -> AdaptiveColor {
    if on {
        row_active_bg()
    } else {
        AdaptiveColor::TRANSPARENT
    }
}

fn checkmark() -> impl IntoElement {
    ui::icon()
        .name(ui::IconName::Check)
        .w(px(22.))
        .h(px(22.))
        .text_color(|| theme().primary)
}

fn tap_layer(pulse: AnimatedValue) -> View {
    let layer = view()
        .absolute()
        .inset_0()
        .pointer_events(PointerEvents::None);
    // Android 离屏视图重新绘制时可能重置 View.alpha。直接动画背景色，
    // 静止时背景本身透明，不依赖另一条透明度绑定来隐藏整行的浅色层。
    #[cfg(target_os = "android")]
    {
        let ink = row_active_bg();
        layer.bind_background(&pulse.interpolate_colors(&[0., 1.], &[ink.opacity(0.), ink]))
    }
    #[cfg(not(target_os = "android"))]
    {
        layer.bg(row_active_bg).bind_opacity(&pulse)
    }
}

fn play_tap(pulse: AnimatedValue) {
    pulse.set(1.);
    pulse.timing_with(
        0.,
        Timing {
            delay_ms: 65.,
            ..Timing::new(160., Easing::EaseOut)
        },
    );
}

pub(super) fn switch_feedback(model: Signal<ListModel>, id: &str) {
    if model.with_untracked(|m| m.find(id).is_some_and(|(_, r)| r.switch_haptics)) {
        #[cfg(target_os = "ios")]
        crate::haptics::impact(HapticImpact::Light);
        #[cfg(not(target_os = "ios"))]
        crate::haptics::selection();
    }
}

fn basic_switch(
    r: &ListRow,
    checked: impl Fn() -> bool + 'static,
    disabled: bool,
    send: impl Fn(&str, ListAction) + 'static,
) -> impl IntoElement {
    let id = r.id.clone();
    ui::switch_with_haptics(r.switch_haptics)
        .checked(checked)
        .disabled(disabled)
        .accessibility_label(r.title.clone())
        .on_change(move |v: &bool| send(&id, ListAction::Switch(*v)))
}

fn edit_background(selected: bool) -> AdaptiveColor {
    if selected {
        theme().card_foreground.opacity(0.19)
    } else {
        AdaptiveColor::TRANSPARENT
    }
}

fn selection(selected: Memo<bool>, square: bool) -> impl IntoElement {
    view()
        .size(px(20.))
        .items_center()
        .justify_center()
        .border_1()
        .when(square, |v| v.rounded(px(5.)))
        .when(!square, |v| v.rounded_full())
        .border_color(move || {
            if selected.get() {
                theme().primary
            } else {
                theme().input
            }
        })
        .bg(move || {
            if selected.get() {
                theme().primary
            } else {
                AdaptiveColor::TRANSPARENT
            }
        })
        .child(when(
            move || selected.get(),
            move || {
                ui::icon()
                    .name(ui::IconName::Check)
                    .size(ui::Size::Xs)
                    .text_color(|| theme().primary_foreground)
            },
        ))
}

#[allow(clippy::too_many_arguments)]
fn card_item(
    model: Signal<ListModel>,
    m: &ListModel,
    r: &ListRow,
    show_icons: bool,
    item_padding: Option<Reactive<EdgeInsets>>,
    height_mode: ListCardHeight,
    uniform_height: Signal<f32>,
    send: impl Fn(&str, ListAction) + Copy + 'static,
) -> AnyElement {
    let disabled = m.disabled || r.disabled || (m.editing && !r.selectable);
    let key_active = r.id.clone();
    let is_active = computed(move || {
        model.with(|m| {
            !m.editing
                && m.find(&key_active)
                    .is_some_and(|(_, row)| row.kind == ListKind::Action && row.checked)
        })
    });
    let edit_selected = (m.editing && !disabled).then(|| {
        let key = r.id.clone();
        computed(move || model.with(|m| m.selected.contains(&key)))
    });

    let title_color = r.title_color;
    let subtitle_color = r.subtitle_color;
    let chevron_color = r.chevron_color;
    let mut label = view().flex_1().min_w_0().gap(px(3.)).child(
        text(r.title.clone())
            .text_size(px(16.))
            .line_height(px(21.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(move || resolve_list_color(title_color, || theme().card_foreground))
            .number_of_lines(2u32),
    );
    if !r.subtitle.is_empty() {
        label = label.child(
            text(r.subtitle.clone())
                .text_size(px(12.))
                .line_height(px(16.))
                .text_color(move || resolve_list_color(subtitle_color, || theme().muted_foreground))
                .number_of_lines(2u32),
        );
    }

    let mut inner = view()
        .flex_row()
        .items_center()
        .gap_3()
        .when(height_mode == ListCardHeight::Uniform, |v| {
            v.min_h(move || px(uniform_height.get()))
        })
        .when(height_mode == ListCardHeight::EqualRow, |v| {
            v.min_h(px(64.)).h_full()
        })
        .when(height_mode == ListCardHeight::Intrinsic, |v| {
            v.min_h(px(64.))
        })
        .when(disabled, |v| v.opacity(0.45_f32));
    if let Some(padding) = item_padding.clone() {
        let top = padding.clone();
        let right = padding.clone();
        let bottom = padding.clone();
        let left = padding;
        inner = inner
            .pt(move || top.get().top)
            .pr(move || right.get().right)
            .pb(move || bottom.get().bottom)
            .pl(move || left.get().left);
    } else {
        inner = inner.px_4().py(px(14.));
    }
    let measured_pad = item_padding;
    if height_mode == ListCardHeight::Uniform {
        label = label.on_layout(move |frame: &Bounds<Points>| {
            let extra = measured_pad.as_ref().map_or(28.0, |p| {
                let e = p.get();
                e.top.0 + e.bottom.0
            });
            let needed = (frame.size.height.0 + extra).ceil().max(64.0);
            if needed > uniform_height.get_untracked() + 0.5 {
                uniform_height.set(needed);
            }
        });
    }
    if let Some(selected) = edit_selected {
        inner = inner.child(selection(selected, m.square_selection));
    }
    if let Some((glyph, color)) = &r.glyph {
        inner = inner.child(
            view().w(px(24.)).items_center().justify_center().child(
                text(glyph.clone())
                    .text_size(px(22.))
                    .text_color(rgb(*color)),
            ),
        );
    } else if show_icons && let Some(icon) = symbol(&r.symbol) {
        inner = inner.child(
            view().w(px(24.)).items_center().justify_center().child(
                ui::icon()
                    .name(icon)
                    .text_color(|| theme().primary)
                    .w(px(22.))
                    .h(px(22.)),
            ),
        );
    }
    inner = inner.child(label);
    if !m.editing && r.kind == ListKind::Action {
        inner = inner.child(when(is_active, checkmark));
    } else if !m.editing && r.kind == ListKind::Navigation {
        inner = inner.child(
            ui::icon()
                .name(ui::IconName::ChevronRight)
                .text_color(move || {
                    resolve_list_color(chevron_color, || theme().muted_foreground.opacity(0.6))
                }),
        );
    }

    let key = r.id.clone();
    let pulse = (!m.editing && matches!(r.kind, ListKind::Action | ListKind::Switch(_)))
        .then(|| row_pulse(&r.id));
    let surface = view()
        .relative()
        .w_full()
        .when(height_mode != ListCardHeight::Intrinsic, |v| v.h_full())
        .rounded(px(20.))
        .overflow_hidden()
        .bg(|| theme().card)
        .border(px(1.5))
        .border_color(move || {
            if is_active.get() {
                theme().primary
            } else {
                AdaptiveColor::TRANSPARENT
            }
        })
        .child(
            view()
                .absolute()
                .inset_0()
                .pointer_events(PointerEvents::None)
                .bg(move || {
                    if let Some(selected) = edit_selected {
                        edit_background(selected.get())
                    } else if is_active.get() {
                        theme().primary.opacity(0.08)
                    } else {
                        AdaptiveColor::TRANSPARENT
                    }
                }),
        )
        .when_some(pulse, |v, p| v.child(tap_layer(p)))
        .child(inner);

    if m.press(&r.id).is_none() {
        return surface.into_element();
    }
    let mut btn = nsh_base::button()
        .w_full()
        .when(height_mode != ListCardHeight::Intrinsic, |v| v.h_full())
        .rounded(px(20.))
        .when(edit_selected.is_none(), |b| {
            b.hover(|v| v.bg(row_hover_bg))
                .active(|v| v.bg(row_active_bg))
        })
        .when_some(edit_selected, |b, selected| {
            b.hover(move |v| {
                v.bg(move || {
                    if selected.get() {
                        AdaptiveColor::TRANSPARENT
                    } else {
                        row_hover_bg()
                    }
                })
            })
            .active(move |v| {
                v.bg(move || {
                    if selected.get() {
                        AdaptiveColor::TRANSPARENT
                    } else {
                        row_active_bg()
                    }
                })
            })
        })
        .focus_visible(|v| v.border_2().border_color(|| theme().ring))
        .accessibility_label(r.title.clone())
        .on_press(move || {
            if let Some(action) = model.with_untracked(|m| m.press(&key)) {
                let was_active = is_active.get_untracked();
                send(&key, action);
                let became_active = !was_active && is_active.get_untracked();
                if let Some(pulse) = pulse
                    && !became_active
                {
                    play_tap(pulse);
                }
            }
        })
        .child(surface);
    if let Some(selected) = edit_selected {
        btn = btn.selected(selected);
    } else if r.kind == ListKind::Action {
        btn = btn.selected(is_active);
    }
    btn.into_element()
}

// 仅使用有对应含义的 NSH 图标，无法映射的 SF Symbol 留空。
pub(super) fn symbol(name: &str) -> Option<ui::IconName> {
    use ui::IconName::*;
    Some(match name {
        "square.grid.2x2" | "rectangle.3.group" | "map" => LayoutDashboard,
        "rectangle.stack" | "macwindow.on.rectangle" => Copy,
        "info.circle" => Info,
        "person.2" | "person.crop.circle" => User,
        "slider.horizontal.3" => Settings,
        "calendar" => Calendar,
        "nosign" => X,
        "tag" | "paintpalette" => Tag,
        "magnifyingglass" => Search,
        "chevron.up.chevron.down" => ChevronsUpDown,
        "exclamationmark.triangle" => TriangleAlert,
        "checkmark.square" => Check,
        "trash" => Trash2,
        "externaldrive" | "internaldrive" | "folder" => Folder,
        "folder.badge.plus" => Plus,
        "doc.text" | "doc.richtext" | "doc" => File,
        "archivebox" => Archive,
        "sparkles" | "textformat.size" => Activity,
        _ => return None,
    })
}

fn header(
    s: &ListSection,
    disabled: bool,
    native: bool,
    send: impl Fn(&str, ListAction) + Copy + 'static,
) -> View {
    let mut header = view()
        .flex_row()
        .items_center()
        .px_4()
        .min_h(px(41.))
        .child(
            text(s.title.clone())
                .flex_1()
                .min_w(px(0.))
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(|| theme().muted_foreground),
        );
    if let Some(menu) = &s.header_menu {
        let id = s.id.clone();
        let trigger = view()
            .flex_row()
            .items_center()
            .gap_1()
            .h(px(41.))
            .when(disabled, |v| v.opacity(0.45_f32))
            .child(
                text(menu.title.clone())
                    .text_size(px(15.))
                    .text_color(|| theme().primary),
            )
            .when(!s.hide_header_arrow, |v| {
                v.child(
                    ui::icon()
                        .name(ui::IconName::ChevronsUpDown)
                        .size(ui::Size::Sm)
                        .text_color(|| theme().primary),
                )
            });
        header = header.child(if disabled {
            trigger.into_element()
        } else {
            choice(
                ChoiceTrigger {
                    row: None,
                    swatches: Default::default(),
                    content: trigger.into_element(),
                    label: menu.title.clone(),
                    arrow: !s.hide_header_arrow,
                    dialog_title: true,
                },
                &menu.items,
                Some(&menu.selected),
                &menu.title,
                native,
                ui::SelectMode::Auto,
                move |v| send(&id, ListAction::HeaderMenu(v)),
            )
        });
    }
    header
}

fn choice_row(
    row: ui::ItemElement,
    r: &ListRow,
    items: &[String],
    disabled: bool,
    native: bool,
    send: impl Fn(&str, ListAction) + Copy + 'static,
) -> AnyElement {
    let trigger = ui::item_actions()
        .when_some(r.swatches.get(&r.value), |v, hex| {
            v.child(ui::native_select::swatch(*hex))
        })
        .gap_1()
        .child(
            text(r.value.clone())
                .flex_shrink(1.)
                .truncate()
                .text_size(px(17.))
                .text_color(|| theme().primary),
        )
        .child(
            ui::icon()
                .name(ui::IconName::ChevronsUpDown)
                .size(ui::Size::Sm)
                .text_color(|| theme().primary),
        );
    if disabled || items.is_empty() {
        return row.child(trigger.max_w(relative(0.55))).into_element();
    }
    let id = r.id.clone();
    let dropdown = matches!(r.kind, ListKind::Dropdown(_));
    let mode = if r.picker_dialog && cfg!(target_os = "android") {
        ui::SelectMode::Dialog
    } else if matches!(r.kind, ListKind::Wheel(_)) && cfg!(target_os = "ios") {
        ui::SelectMode::Wheel
    } else {
        ui::SelectMode::Auto
    };
    choice(
        ChoiceTrigger {
            row: Some(row),
            swatches: r.swatches.clone(),
            content: trigger.into_element(),
            label: r.value.clone(),
            arrow: true,
            dialog_title: r.dialog_title,
        },
        items,
        (!dropdown).then_some(&r.value),
        &r.title,
        native,
        mode,
        move |v| {
            send(
                &id,
                if dropdown {
                    ListAction::Dropdown(v)
                } else {
                    ListAction::Choose(v)
                },
            )
        },
    )
}

struct ChoiceTrigger {
    row: Option<ui::ItemElement>,
    swatches: std::collections::BTreeMap<String, u32>,
    content: AnyElement,
    label: String,
    arrow: bool,
    dialog_title: bool,
}

fn choice(
    trigger: ChoiceTrigger,
    items: &[String],
    value: Option<&String>,
    title: &str,
    native: bool,
    mode: ui::SelectMode,
    choose: impl Fn(String) + 'static,
) -> AnyElement {
    let selected = value.map(|s| SharedString::from(s.clone()));
    let open = signal(false);
    let header = trigger.row.is_none();
    let feedback = use_context::<RowFeedback>().unwrap_or_default();
    // 标题菜单有选中值，独立尾部操作则只有动作。
    if feedback.0.is_some() && (!header || value.is_none()) {
        effect(move || {
            if open.get() {
                feedback.tick();
            }
        });
    }
    let pulse = (mode == ui::SelectMode::Wheel).then(|| animated_value(0.));
    let tap = move || {
        if let Some(pulse) = pulse {
            play_tap(pulse);
        }
    };
    let wrap = |content: AnyElement, hover: bool| match trigger.row {
        Some(row) => view()
            .when(hover, |v| v.hover(|s| s.bg(row_hover_bg)))
            .when_some(pulse, |v, pulse| v.child(tap_layer(pulse)))
            .child(
                row.opacity(move || if open.get() { 0.6_f32 } else { 1. })
                    .child(view().max_w(relative(0.55)).child(content)),
            )
            .into_element(),
        None => view()
            .opacity(move || if open.get() { 0.6_f32 } else { 1. })
            .child(
                view()
                    .hover(|s| s.opacity(0.75_f32))
                    .active(|s| s.opacity(0.5_f32))
                    .child(content),
            )
            .into_element(),
    };
    if native {
        let current = signal(selected);
        let target = element_ref();
        let mut select = ui::native_select(
            items
                .iter()
                .map(|s| ui::SelectItem::new(s.clone(), s.clone()))
                .collect(),
        );
        for (key, hex) in trigger.swatches {
            select = select.swatch(key, hex);
        }
        let accessory = select
            .actions_only(value.is_none())
            .mode(mode)
            .trigger_arrow(trigger.arrow)
            .dialog_title(trigger.dialog_title)
            .placeholder(title.to_owned())
            .bind_content(
                #[cfg(any(target_os = "ios", target_os = "android", target_os = "macos"))]
                Some(ui::native_select::ListSelectTrigger {
                    #[cfg(any(target_os = "android", target_os = "macos"))]
                    content: trigger.content,
                    target,
                    open,
                    on_tap: pulse.map(|_| Box::new(tap) as Box<dyn Fn()>),
                    label: trigger.label.clone(),
                    header,
                }),
                move || current.get(),
                move |v| choose(v.to_string()),
            );
        if header {
            return wrap(accessory, false);
        }
        // 右侧原生按钮直接接收手势，正文轻点再请求同一按钮展开。
        return nsh_base::button()
            .hover(|v| v.bg(row_hover_bg))
            .focus_visible(|v| v.border_2().border_color(|| theme().ring))
            .accessibility_label(title.to_owned())
            .accessibility_value(Some(nsh_core::AccessibilityValue {
                text: Some(trigger.label.into()),
                ..Default::default()
            }))
            .child(wrap(accessory, false))
            .on_press(move || {
                if !open.get_untracked() {
                    target.command("open", nsh_core::JsonValue::Null);
                }
            })
            .into_element();
    }
    let swatches = trigger.swatches;
    let trigger = wrap(
        view()
            .on_long_press(move || open.set(true))
            .on_press(move || {
                if !open.get_untracked() {
                    tap();
                    open.set(true);
                }
            })
            .child(trigger.content)
            .into_element(),
        true,
    );
    let mut menu = ui::dropdown_menu()
        .align(nsh_core::overlay::Align::End)
        .open(move || Some(open.get()))
        .trigger(trigger)
        .on_open_change(move |event: &nsh_ui::DropdownMenuEvent| {
            if let nsh_ui::DropdownMenuEvent::OpenChange(next, reason) = event {
                if *next
                    && !open.get_untracked()
                    && *reason == nsh_base::OpenChangeReason::TriggerPress
                {
                    tap();
                }
                open.set(*next);
            }
        });
    if let Some(value) = selected {
        let mut group = ui::dropdown_menu_radio_group()
            .value(Some(value.clone()))
            .on_change(move |v: &SharedString| choose(v.to_string()));
        for item in items {
            group = group.child(
                ui::dropdown_menu_radio_item()
                    .value(item.clone())
                    .when(cfg!(target_os = "android"), |v| {
                        v.indicator_class("hidden")
                            .when(item.as_str() == value.as_str(), |v| {
                                v.bg(|| theme().primary.opacity(0.18))
                            })
                    })
                    .when_some(swatches.get(item), |v, hex| {
                        v.child(ui::native_select::swatch(*hex))
                    })
                    .child(item.clone()),
            );
        }
        menu = menu.child(group);
    } else {
        let choose = std::rc::Rc::new(choose);
        for item in items {
            let action = item.clone();
            let choose = choose.clone();
            menu = menu.child(
                ui::dropdown_menu_item()
                    .on_select(move || choose(action.clone()))
                    .child(item.clone()),
            );
        }
    }
    #[cfg(target_os = "android")]
    return crate::theme::theme_scope()
        .tokens(crate::theme::ScopeTokens::new().set("menu-presentation", 1))
        .child(menu)
        .into_element();
    #[cfg(not(target_os = "android"))]
    menu.into_element()
}
