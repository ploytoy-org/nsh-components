//! `NativeSheet`：iOS 使用原生 `UISheetPresentationController`，非 iOS 自动回退通用 `nsh_base::Sheet`。
//! 通用跨平台 Sheet 请直接使用 `ui::sheet`。

use nsh_core::{
    element::{StyleRefinement, os, safe_area, window},
    platform::Os,
    prelude::*,
};

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[cfg(target_os = "ios")]
pub(crate) fn register_ios(components: &nsh_platform_ios::Components) {
    use nsh_platform_ios::ComponentContext;
    use objc2::{MainThreadMarker, rc::Retained};
    use objc2_ui_kit::UIView;
    use std::ffi::c_void;

    unsafe extern "C" {
        fn NSHSheetAnchor(ctx: *mut c_void, emit: extern "C" fn(*mut c_void)) -> *mut UIView;
        fn NSHSheetAnchorUpdate(view: &UIView, bytes: *const u8, len: usize);
        fn NSHSheetAnchorDetach(view: &UIView);
    }

    // UIKit 仅在主线程触发按钮回调；Drop 时先调用 detach 清除回调再释放 Box。
    extern "C" fn emit_close(ctx: *mut c_void) {
        unsafe { &*ctx.cast::<ComponentContext>() }.emit("close", nsh_core::JsonValue::Null);
    }

    struct Anchor {
        view: Retained<UIView>,
        _context: Box<ComponentContext>,
    }

    impl Drop for Anchor {
        fn drop(&mut self) {
            unsafe { NSHSheetAnchorDetach(&self.view) }
        }
    }

    impl nsh_platform_ios::NativeComponent for Anchor {
        fn view(&self) -> &UIView {
            &self.view
        }
        fn set_prop(&mut self, name: &str, value: Option<&nsh_core::JsonValue>) {
            if name == "config"
                && let Some(v) = value
            {
                let data = v.to_string();
                unsafe { NSHSheetAnchorUpdate(&self.view, data.as_ptr(), data.len()) }
            }
        }
    }
    components.register(
        "nsh-components/sheet-anchor",
        Rc::new(|ctx| {
            MainThreadMarker::new().expect("UIKit 主线程");
            let mut context = Box::new(ctx);
            // 工厂按 NS_RETURNS_RETAINED 返回，由 Anchor 接管所有权。
            let view = unsafe {
                Retained::from_raw(NSHSheetAnchor(
                    std::ptr::from_mut(&mut *context).cast(),
                    emit_close,
                ))
            }
            .expect("创建 Sheet 锚点");
            Box::new(Anchor {
                view,
                _context: context,
            })
        }),
    );
}

#[cfg(target_os = "android")]
mod android;
#[cfg(any(target_os = "android", test))]
mod back;
#[cfg(target_os = "android")]
pub(crate) use android::register_android;

#[derive(Clone)]
struct SheetBackHandlers {
    actions: Rc<RefCell<Vec<BackAction>>>,
    page: Signal<bool>,
}
type BackAction = Rc<dyn Fn()>;

impl SheetBackHandlers {
    fn pop_page(&self) -> bool {
        let last = self.actions.borrow().last().cloned();
        if let Some(back) = last {
            back();
            return true;
        }
        false
    }
}

#[derive(Clone, Debug, PartialEq, Event)]
pub enum SheetPageEvent {
    Back,
}

/// 放在 Sheet 的子页面中，在 Android 系统返回时执行该页面的退出动作。
#[component]
pub fn SheetPageBack(cx: Scope<SheetPageEvent>) -> impl IntoElement {
    on_sheet_back(move || cx.emit(SheetPageEvent::Back));
    view().absolute().size(px(0.))
}

/// 页面卸载时自动移除。在 Sheet 外或其他平台调用无效果。
fn on_sheet_back(back: impl Fn() + 'static) {
    let Some(handlers) = use_context::<SheetBackHandlers>() else {
        return;
    };
    let back: Rc<dyn Fn()> = Rc::new(back);
    handlers.actions.borrow_mut().push(back.clone());
    handlers.page.set(true);
    nsh_core::element::cleanup(move || {
        handlers
            .actions
            .borrow_mut()
            .retain(|f| !Rc::ptr_eq(f, &back));
        handlers.page.try_set(!handlers.actions.borrow().is_empty());
    });
}

/// 当前运行平台是否支持系统原生 Sheet（iOS `UISheetPresentationController`）。
/// 返回 `false` 时，[`NativeSheet`] 会自动调用通用的 `nsh_base::Sheet` 底部抽屉实现。
pub fn native_sheet_uses_platform_modal() -> bool {
    os() == Os::Ios
}

/// [`NativeSheet`] 组件属性。
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NativeSheetProps {
    /// 是否打开（受控状态）。
    #[prop(default)]
    pub open: Prop<bool>,
    /// iOS 模态形态：`false` 为 `PageSheet`（默认），`true` 为 `FormSheet`（iPad 居中表单）。
    #[prop(default)]
    pub form: Prop<bool>,
    /// 可拖动切换的停靠高度档位。未指定初始档位时从最小档开始。
    #[prop(default)]
    pub detents: Prop<Vec<SheetDetent>>,
    /// 当前受控停靠档位（可选）。
    pub detent: Prop<Option<SheetDetent>>,
    /// 初始默认停靠档位（可选）。
    pub default_detent: Prop<Option<SheetDetent>>,
    /// 允许在此档位及以下保持背后页面不变暗（仅 iOS 生效）。
    pub largest_undimmed_detent: Prop<Option<SheetDetent>>,
    /// 是否显示顶部抓手（默认 `true`）。
    #[prop(default = true)]
    pub grabber: Prop<bool>,
    /// 是否在 iOS 导航面板右上角自动提供默认关闭按钮（默认 `true`）。
    /// 页面已自行设置右上角按钮时自动让位，不覆盖自定义项。
    #[prop(default = true)]
    pub close_button: Prop<bool>,
    /// 默认关闭按钮文案（iOS 26+ 作为无障碍标签，iOS 26 以下作为按钮文字；默认「关闭」）。
    pub close_label: Prop<Option<SharedString>>,
    /// 非 iOS 回退通用 `Sheet` 时是否允许下滑手势关闭（默认 `true`）。
    #[prop(default = true)]
    pub close_on_swipe: Prop<bool>,
    /// 通用 Sheet 由滚动内容自行处理底部安全区，让视口延伸至屏幕底部。
    #[prop(default)]
    pub edge_to_edge: Prop<bool>,
    /// 通用面板的背景色，覆盖抓手和安全区。iOS 原生 Sheet 沿用系统材质。
    pub panel_background: Prop<Option<Hsla>>,
    /// Android 和桌面面板上拉回弹时底边延展的颜色。省略时跟随面板背景。
    pub stretch_background: Prop<Option<Hsla>>,
    /// 通用面板顶部抓手区域的背景色。
    /// 省略时默认自动跟随面板滚动状态：顶部与 `panel_background` 一致，内容滚动后平滑过渡至 `theme().background`；iOS 原生 Sheet 忽略此项。
    pub grabber_background: Prop<Option<Hsla>>,
    /// 无障碍名称。
    pub accessibility_label: Prop<Option<SharedString>>,
    /// 面板内容。
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// [`NativeSheet`] 组件事件。
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NativeSheetEvent {
    /// 打开状态变化请求（用户下拉关闭、点击遮罩、按 Escape / 返回键关闭）。
    OpenChange(bool),
    /// 用户取消关闭。
    Cancel,
    /// 用户拖动或操作抓手切换了停靠档位。
    DetentChange(SheetDetent),
}

type ScrollStack = Rc<RefCell<Vec<(u64, Signal<bool>)>>>;

/// 跨页面/Sheet 标题栏与抓手滚动状态协调器（非 iOS 平台使用）。
///
/// 支持 `nav_stack` 多页自动入栈/出栈：新推入页面挂载主滚动区时自动接管顶部状态，
/// 返回卸载时自动恢复上一页的实际滚动状态；`NativeSheet` 会默认自动提供并驱动抓手背景色。
#[derive(Clone)]
pub(crate) struct SheetHeaderScroll {
    active: Signal<bool>,
    attached: Signal<bool>,
    stack: ScrollStack,
    next_id: Rc<Cell<u64>>,
    unscrolled_bg: Option<Rc<dyn Fn() -> Hsla>>,
}

impl SheetHeaderScroll {
    pub(crate) fn with_unscrolled_bg(
        initial: bool,
        unscrolled_bg: impl Fn() -> Hsla + 'static,
    ) -> Self {
        Self {
            active: signal(initial),
            attached: signal(false),
            stack: Rc::new(RefCell::new(Vec::new())),
            next_id: Rc::new(Cell::new(1)),
            unscrolled_bg: Some(Rc::new(unscrolled_bg)),
        }
    }

    pub(crate) fn is_scrolled(&self) -> bool {
        self.active.get()
    }

    pub(crate) fn has_entries(&self) -> bool {
        self.attached.get()
    }

    fn sync_active(&self) {
        let stack = self.stack.borrow();
        let top = stack
            .last()
            .map(|(_, state)| state.get_untracked())
            .unwrap_or(false);
        self.attached.try_set(!stack.is_empty());
        self.active.try_set(top);
    }

    pub(crate) fn push_scoped(&self, initial: bool) -> u64 {
        let id = self.next_id.get();
        self.next_id.set(id.wrapping_add(1));
        let state = signal(initial);
        self.stack.borrow_mut().push((id, state));
        self.sync_active();
        let this = self.clone();
        nsh_core::element::cleanup(move || {
            this.stack
                .borrow_mut()
                .retain(|(entry_id, _)| *entry_id != id);
            this.sync_active();
        });
        id
    }

    pub(crate) fn set_entry(&self, id: u64, scrolled: bool) {
        let stack = self.stack.borrow();
        if let Some((_, state)) = stack.iter().find(|(entry_id, _)| *entry_id == id) {
            state.try_set(scrolled);
        }
        if stack.last().is_some_and(|(entry_id, _)| *entry_id == id) {
            self.active.try_set(scrolled);
        }
    }

    pub(crate) fn header_bg(&self, fallback_unscrolled: impl FnOnce() -> Hsla) -> Hsla {
        if self.is_scrolled() {
            nsh_core::element::color(crate::theme::theme().background)
        } else {
            self.unscrolled_bg
                .as_ref()
                .map_or_else(fallback_unscrolled, |bg| bg())
        }
    }

    pub(crate) fn header_border_color(&self) -> Hsla {
        let border = nsh_core::element::color(crate::theme::theme().border);
        if self.is_scrolled() {
            border
        } else {
            border.opacity(0.)
        }
    }
}

// 抓手与桌面、Web 标题栏使用同一条曲线，与 Android 导航栏的过渡时长一致。
pub(crate) fn sheet_header_transition(bar: View) -> View {
    bar.transition_colors()
        .duration(150.)
        .ease_bezier(0.42, 0., 0.58, 1.)
}

#[derive(Clone, Debug, PartialEq, Props)]
struct SheetHeaderBindProps {
    scrolled: Prop<bool>,
}

#[component]
fn SheetHeaderBind(props: SheetHeaderBindProps) -> impl IntoElement {
    if let Some(header_scroll) = use_context::<SheetHeaderScroll>() {
        let scrolled = props.scrolled;
        let id = header_scroll.push_scoped(scrolled.get_untracked());
        effect(move || {
            header_scroll.set_entry(id, scrolled.get());
        });
    }
    view().hidden()
}

#[component]
fn PinSheetHeaderAnchor() -> impl IntoElement {
    if let Some(header_scroll) = use_context::<SheetHeaderScroll>() {
        let _ = header_scroll.push_scoped(true);
    }
    view().hidden()
}

/// 为主滚动区绑定标题栏与 `NativeSheet` 抓手滚动状态：
/// 位于顶部时保持透明/画布底色并隐藏底边分隔线，离开顶部后平滑切换为实体背景与分隔线。
pub fn follow_sheet_header(scroll: Scroll) -> Scroll {
    follow_sheet_header_initial(scroll, false)
}

pub(crate) fn follow_sheet_header_initial(scroll: Scroll, initial: bool) -> Scroll {
    let local_scrolled = signal(initial);
    // 与 Android HeaderScroll.isScrolled 的判定一致；通过子组件在挂载时查找最近的 SheetHeaderScroll，
    // 确保即便在 NativeSheet::child(...) 构造期提前构建，也能正确绑定到所属 NativeSheet 的滚动上下文。
    scroll
        .on_scroll(move |event: &nsh_core::element::ScrollEvent| {
            local_scrolled.set(event.offset.y > px(0.));
        })
        .child(sheet_header_bind().scrolled(local_scrolled))
}

/// 标记当前页面使用常驻不透明导航栏（例如自管布局的固定页），使所在 `NativeSheet` 抓手与桌面端标题栏同步保持实体底色与分隔线。
pub fn pin_sheet_header() -> AnyElement {
    pin_sheet_header_anchor().into_element()
}

#[derive(Clone, Debug, PartialEq, Props)]
struct SheetHeaderSurfaceProps {
    fallback_bg: Prop<Hsla>,
    children: Prop<Children>,
}

#[component]
fn SheetHeaderSurface(props: SheetHeaderSurfaceProps) -> impl IntoElement {
    let fallback_bg = props.fallback_bg;
    let current_os = os();
    if (current_os.is_desktop() || current_os == Os::Web)
        && let Some(header_scroll) = use_context::<SheetHeaderScroll>()
    {
        let bg_scroll = header_scroll.clone();
        return sheet_header_transition(
            view()
                .border_b_1()
                .bg(move || bg_scroll.header_bg(|| fallback_bg.get()))
                .border_color(move || header_scroll.header_border_color())
                .child(props.children),
        );
    }
    view()
        .border_b_1()
        .border_color(|| crate::theme::theme().border)
        .bg(|| crate::theme::theme().background)
        .child(props.children)
}

/// 为桌面端 / Web 自定义 `NavPage::header` 自动附加滚动配色与底部边框显隐过渡：
/// - 处于 `NativeSheet` 或支持滚动标题栏的导航栈内时，顶部自动与面板/页面底色融为一体并隐藏底部边框线，滚动后平滑过渡为 `theme().background` 与 `theme().border`；
/// - 未处于滚动标题上下文时使用默认的实体背景与底边线。
pub fn sheet_header_bar(
    content: impl IntoElement,
    fallback_unscrolled_bg: impl IntoReactive<Hsla>,
) -> AnyElement {
    let fallback_bg = fallback_unscrolled_bg.into_reactive();
    sheet_header_surface()
        .fallback_bg(move || fallback_bg.get())
        .child(content)
        .into_element()
}

// 共用 Base 的手势位移和退出时间线，松手后从当前偏移继续退出。
pub(super) fn bottom_sheet() -> nsh_base::SheetElement {
    nsh_base::sheet()
        .side(Placement::Bottom)
        .close_on_swipe(true)
        .backdrop_style(|s| s.bg(rgba(0x00000060)))
}

#[cfg(target_os = "android")]
pub(super) fn back_anchor(
    open: impl Fn() -> bool + Copy + 'static,
    page: impl Fn() -> bool + 'static,
    on_back: impl Fn() + 'static,
) -> impl IntoElement {
    let anchor = element_ref();
    native("nsh-components/sheet-back")
        .absolute()
        .size(px(0.))
        .element_ref(&anchor)
        .prop("page", move || nsh_core::JsonValue::Bool(page()))
        .prop("open", move || nsh_core::JsonValue::Bool(open()))
        .on_native_event(move |e: &nsh_core::element::NativeEvent| {
            if e.name.as_ref() == "back" && open() {
                on_back();
                // 受控面板可以拒绝关闭。等上层处理完请求，再决定是否复位。
                nsh_core::element::request_animation_frame(move |_| {
                    if open() {
                        anchor.command("restore", nsh_core::JsonValue::Null);
                    }
                });
            }
        })
}

pub(super) fn panel_style(s: StyleRefinement) -> StyleRefinement {
    let safe = safe_area();
    let theme = crate::theme::theme();
    s.bg(theme.background)
        .text_color(theme.foreground)
        .rounded_t(theme.radius)
        .overflow_hidden()
        .pl(safe.left)
        .pr(safe.right)
        .pb(safe.bottom)
}

pub(super) fn handle() -> View {
    view()
        .h(px(24.))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .child(
            view()
                .w(px(48.))
                .h(px(5.))
                .rounded_full()
                .bg(|| crate::theme::theme().muted_foreground.opacity(0.52)),
        )
}

// UIKit 在紧凑高度停用系统 Medium。呈现前保证至少有一个可用档位，
// 同时让受控值、初始值、背板与事件使用同一套标识。
#[derive(Clone, Copy)]
struct IosDetents {
    custom: bool,
}

impl IosDetents {
    fn resolve(self, stop: SheetDetent) -> SheetDetent {
        if self.custom && stop == SheetDetent::Medium {
            SheetDetent::Fraction(Percentage(0.5))
        } else {
            stop
        }
    }

    fn stops(self, mut stops: Vec<SheetDetent>) -> Vec<SheetDetent> {
        if self.custom {
            for stop in &mut stops {
                *stop = self.resolve(*stop);
            }
        } else if !stops.is_empty() && !stops.contains(&SheetDetent::Large) {
            // iOS 15 也会把较小的比例和固定高度折算为 Medium。
            stops.push(SheetDetent::Large);
        }
        stops
    }

    fn requested(self, stops: &[SheetDetent], next: SheetDetent) -> SheetDetent {
        stops
            .iter()
            .copied()
            .find(|stop| self.resolve(*stop) == next)
            .unwrap_or(next)
    }
}

#[test]
fn compact_sheet_keeps_active_stops_and_reports_the_requested_detent() {
    use SheetDetent::{Fraction, Large, Medium};
    let current = IosDetents { custom: true };
    let half = Fraction(Percentage(0.5));
    assert_eq!(current.stops(vec![Medium, Large]), [half, Large]);
    assert_eq!(current.requested(&[Medium, Large], half), Medium);
    assert_eq!(current.requested(&[half], half), half);
    let legacy = IosDetents { custom: false };
    assert_eq!(legacy.stops(vec![Medium]), [Medium, Large]);
    assert_eq!(legacy.stops(vec![half, Large]), [half, Large]);
    assert!(legacy.stops(vec![]).is_empty());
}

/// 跨平台原生底部表单组件：
/// - **iOS**：使用系统原生 `UISheetPresentationController`（`PageSheet` / `FormSheet`），支持 `detents`、系统抓手、手势缩放与内部 `nav_stack`。
/// - **Android / 桌面端 / Web**：自动回退为通用的 `nsh_base::Sheet`（底部弹出、背景遮罩、抓手与下滑关闭，支持拖动切换 `detents`）。
#[component]
pub fn NativeSheet(props: NativeSheetProps, cx: Scope<NativeSheetEvent>) -> impl IntoElement {
    let open = props.open;
    let form = props.form;
    let detents = props.detents;
    let detent = props.detent;
    let default_detent = props.default_detent;
    let largest_undimmed = props.largest_undimmed_detent;
    let grabber = props.grabber;
    let close_button = props.close_button;
    let close_label = props.close_label;
    #[cfg(not(target_os = "ios"))]
    let _ = (close_button, close_label);
    let close_on_swipe = props.close_on_swipe;
    let accessibility_label = props.accessibility_label;
    let children = props.children;

    if native_sheet_uses_platform_modal() {
        when(
            move || open.get(),
            move || {
                let ios = IosDetents {
                    #[cfg(target_os = "ios")]
                    custom: objc2::available!(ios = 16.0),
                    #[cfg(not(target_os = "ios"))]
                    custom: true,
                };
                let map = move |stop| ios.resolve(stop);
                let mut modal = nsh_base::dialog()
                    .presentation(move || {
                        if form.get() {
                            ModalPresentation::FormSheet
                        } else {
                            ModalPresentation::PageSheet
                        }
                    })
                    .grabber(move || grabber.get())
                    .detents(move || ios.stops(detents.get()))
                    .detent(move || detent.get().map(map))
                    .default_detent(move || default_detent.get().map(map))
                    .largest_undimmed_detent(move || largest_undimmed.get().map(map))
                    .on_detent_change(move |next: &SheetDetent| {
                        let requested = detents.with_untracked(|stops| ios.requested(stops, *next));
                        cx.emit(NativeSheetEvent::DetentChange(requested));
                    })
                    .on_cancel(move || {
                        cx.emit(NativeSheetEvent::Cancel);
                        cx.emit(NativeSheetEvent::OpenChange(false));
                    })
                    .on_close(move || {
                        cx.emit(NativeSheetEvent::OpenChange(false));
                    })
                    .child(children)
                    .child(nsh_ui::toaster_outlet());
                #[cfg(target_os = "ios")]
                {
                    modal = modal.child(
                        native("nsh-components/sheet-anchor")
                            .absolute()
                            .size(px(0.))
                            .prop("config", move || {
                                let label = close_label
                                    .get()
                                    .map(|s| s.to_string())
                                    .filter(|s| !s.is_empty())
                                    .unwrap_or_else(|| "关闭".to_owned());
                                let tint = nsh_core::Color::from(nsh_core::element::color(
                                    crate::theme::theme().primary,
                                ))
                                .0;
                                serde_json::json!({
                                    "form": form.get(),
                                    "showClose": close_button.get(),
                                    "closeLabel": label,
                                    "tintColor": tint,
                                })
                            })
                            .on_native_event(move |e: &nsh_core::element::NativeEvent| {
                                if e.name.as_ref() == "close" {
                                    cx.emit(NativeSheetEvent::OpenChange(false));
                                }
                            }),
                    );
                }
                if let Some(label) = accessibility_label.get_untracked() {
                    modal = modal.label(label);
                }
                modal
            },
        )
        .into_element()
    } else {
        let handlers = SheetBackHandlers {
            actions: Default::default(),
            page: signal(false),
        };
        if os() == Os::Android {
            provide_context(handlers.clone());
        }
        let panel_background = props.panel_background;
        let resolved_panel_bg = move || {
            panel_background
                .get()
                .unwrap_or_else(|| nsh_core::element::color(crate::theme::theme().background))
        };
        let sheet_scroll = SheetHeaderScroll::with_unscrolled_bg(false, resolved_panel_bg);
        provide_context(sheet_scroll.clone());
        #[cfg(target_os = "android")]
        let back = {
            let page = handlers.page;
            let handlers = handlers.clone();
            back_anchor(
                move || open.get(),
                move || page.get(),
                move || {
                    if !handlers.pop_page() {
                        cx.emit(NativeSheetEvent::Cancel);
                        cx.emit(NativeSheetEvent::OpenChange(false));
                    }
                },
            )
        };
        let sheet = bottom_sheet();
        #[cfg(target_os = "android")]
        let sheet = sheet.child(back);
        sheet
            .open(move || Some(open.get()))
            .close_on_swipe(move || close_on_swipe.get())
            .detents(move || detents.get())
            .detent(move || detent.get())
            .default_detent(move || default_detent.get())
            .on_detent_change(move |next: &SheetDetent| {
                cx.emit(NativeSheetEvent::DetentChange(*next));
            })
            .grabber(move || {
                grabber.get() && (close_on_swipe.get() || detents.with(|d| d.len() > 1))
            })
            .grabber_content(sheet_header_transition(handle().bg(move || {
                if let Some(custom) = props.grabber_background.get() {
                    custom
                } else if !sheet_scroll.has_entries() {
                    Hsla::transparent_black()
                } else if sheet_scroll.is_scrolled() {
                    nsh_core::element::color(crate::theme::theme().background)
                } else {
                    resolved_panel_bg()
                }
            })))
            .grabber_accessibility_label("调节面板高度")
            .accessibility_label(move || accessibility_label.get())
            .on_open_change(move |e: &nsh_base::SheetEvent| {
                if let nsh_base::SheetEvent::OpenChange(next, reason) = *e {
                    use nsh_base::OpenChangeReason;
                    // 通用 Sheet 关闭按钮已隐藏，Cancel 只来自系统返回键或 Escape。
                    if !next && reason == OpenChangeReason::Cancel && handlers.pop_page() {
                        return;
                    }
                    if !next
                        && matches!(
                            reason,
                            OpenChangeReason::Cancel
                                | OpenChangeReason::BackdropPress
                                | OpenChangeReason::Swipe
                        )
                    {
                        cx.emit(NativeSheetEvent::Cancel);
                    }
                    cx.emit(NativeSheetEvent::OpenChange(next));
                }
            })
            .popup_style(move |s| {
                let s = panel_style(s).gap_0().style_with(move |s| {
                    let background = props.panel_background.get().unwrap_or_else(|| {
                        nsh_core::element::color(crate::theme::theme().background)
                    });
                    let s = s.bg(background);
                    if (os() == Os::Android || os().is_desktop()) && !detents.with(Vec::is_empty) {
                        // nsh-base 0.11 在最高档上拉时整张面板最多上移 41.9 dp。
                        // 无模糊的外阴影只延长底边，不占布局空间，也不参与触摸。
                        s.shadow([nsh_core::BoxShadow {
                            offset_y: px(48.),
                            color: props.stretch_background.get().unwrap_or(background).into(),
                            ..Default::default()
                        }])
                    } else {
                        s
                    }
                });
                let s = if props.edge_to_edge.get() {
                    s.pb_0()
                } else {
                    s
                };
                if detents.with(Vec::is_empty) {
                    s.max_h((window().height - safe_area().top) * 0.85)
                } else {
                    s
                }
            })
            .child(children)
            // 只在弹层内容挂载期间接管全局提示，嵌套时由最上层面板显示。
            .child(nsh_ui::toaster_outlet())
            .child(super::native_toaster())
            .into_element()
    }
}
