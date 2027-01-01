//! 跨平台底部导航栏与底栏附属条（如迷你播放器 / 后台任务状态条）：
//! - iOS / iPadOS 26+（启用 `minimize_on_scroll` / `search_tab_index` / `accessory` 时）
//!   走组件库封装的原生 `UITabBarController` 桥接（强制 `Compact` 底部悬浮胶囊形态，覆盖 iPhone、
//!   iPad 窄窗与 iPad 宽屏）：完整支持 `tabBarMinimizeBehavior = OnScrollDown`、`UISearchTab`
//!   （展开合入胶囊或独立圆球、滚动自动拆为左右双圆球）及 `UITabAccessory`（展开位于底栏上方、
//!   收起时自动平滑嵌入双圆球之间）；
//! - 其他移动端（iOS 15~18、Android 或未启用上述增强的 iOS 26+）默认直接使用 NSH 原生
//!   `nsh_core::mobile::TabBar`，有 `accessory` 时自动在底栏上方叠加半透明悬浮附属条；
//! - 桌面端、Web 端或显式开启 `.fallback(true)` 时，自动回退为主题化悬浮胶囊底栏与附属条。

use crate::{theme::theme, ui::SafeAreaEdges};
pub use nsh_core::mobile::{TabBarItem, TabIcon, TabLabelVisibility};
use nsh_core::{
    element::{AccessibilityRole, ImageSrc, JsObject, os},
    platform::Os,
    prelude::*,
};

/// 底部附属条右侧动作按钮（展开态最多展示 2 个，iOS 26+ 收起态自动保留首个主按钮）。
#[derive(Debug, Clone, Default, PartialEq, Eq, JsObject)]
pub struct TabBarAccessoryAction {
    /// 稳定动作标识，点击时通过 [`TabBarEvent::AccessoryAction`] 回传。
    pub id: SharedString,
    /// 无障碍名称与纯文本回退标题。
    pub label: SharedString,
    /// 按钮图标（支持 SF Symbol 与 SVG）。
    #[prop(skip_none)]
    pub icon: Option<TabIcon>,
    /// 是否禁用。
    #[prop(default)]
    pub disabled: bool,
}

impl TabBarAccessoryAction {
    /// 创建一个附属条右侧动作按钮。
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            disabled: false,
        }
    }

    /// 设置按钮图标（SF Symbol 名称或 [`TabIcon`]）。
    pub fn icon(mut self, icon: impl Into<TabIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 设置禁用状态。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// 跨平台底栏附属条配置（如 Apple Music 迷你播放器 / 同步进度条）：
/// - iOS 26+（iPhone 启用原生控制器模式时）挂载为 `UITabBarController.bottomAccessory`（`UITabAccessory`），
///   随底栏滚动收起自动从 `Regular`（底栏上方宽条）形变为 `Inline`（左右双圆球中间紧凑条）；
/// - 其他平台自动渲染为底栏上方的悬浮胶囊条，交互与回调完全一致。
#[derive(Debug, Clone, Default, PartialEq, Eq, JsObject)]
pub struct TabBarAccessory {
    /// 主标题（单行截断）。
    pub title: SharedString,
    /// 可选副标题（展开态显示；iOS 26+ `Inline` 紧凑态自动隐藏以留足主标题空间）。
    #[prop(skip_none)]
    pub subtitle: Option<SharedString>,
    /// 可选左侧图标（支持 SF Symbol 与 SVG）。
    #[prop(skip_none)]
    pub icon: Option<TabIcon>,
    /// 可选左侧图标颜色覆盖（24 位 RGB，如 `0x2563eb`；`None` 时跟随主题主色）。
    #[prop(skip_none)]
    pub icon_tint: Option<u32>,
    /// 右侧动作按钮列表（按顺序最多展示 2 个）。
    #[prop(default)]
    pub actions: Vec<TabBarAccessoryAction>,
}

impl TabBarAccessory {
    /// 创建一个带主标题的底栏附属条。
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            icon: None,
            icon_tint: None,
            actions: Vec::new(),
        }
    }

    /// 设置副标题。
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// 设置左侧图标（SF Symbol 名称或 [`TabIcon`]）。
    pub fn icon(mut self, icon: impl Into<TabIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 覆盖左侧图标颜色（24 位 RGB）。
    pub fn icon_tint(mut self, rgb: u32) -> Self {
        self.icon_tint = Some(rgb & 0x00ff_ffff);
        self
    }

    /// 追加一个右侧动作按钮。
    pub fn action(mut self, action: TabBarAccessoryAction) -> Self {
        self.actions.push(action);
        self
    }

    /// 批量设置右侧动作按钮列表。
    pub fn actions(mut self, actions: impl IntoIterator<Item = TabBarAccessoryAction>) -> Self {
        self.actions = actions.into_iter().collect();
        self
    }
}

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
    /// 向下滚动时自动最小化收起底栏（iOS 26+ iPhone 启用原生 `UITabBarController.tabBarMinimizeBehavior`）。
    #[prop(default)]
    pub minimize_on_scroll: Prop<bool>,
    /// 可选：指定某下标标签作为 iOS 26+ 原生 `UISearchTab`（收起态自动分离为右侧独立搜索圆球）。
    #[prop(default)]
    pub search_tab_index: Prop<Option<u32>>,
    /// 当配置 `search_tab_index` 时，展开态是否默认将搜索抽离为右侧独立圆球
    /// （`false`：展开合入同一胶囊，滚动时拆成左右双圆球；`true`：展开即右侧独立圆球）。
    #[prop(default)]
    pub search_prominent: Prop<bool>,
    /// 可选底部附属条（如迷你播放器 / 状态条）。
    #[prop(default)]
    pub accessory: Prop<Option<TabBarAccessory>>,
    /// 强制使用跨平台自绘胶囊回退样式（默认 `false`，移动端优先走系统原生 `TabBar`）。
    #[prop(default)]
    pub fallback: Prop<bool>,
    /// 回退胶囊底栏与回退附属条自动避让的安全区边（默认仅左右 [`SafeAreaEdges::HORIZONTAL`]；传入 [`SafeAreaEdges::NONE`] 可关闭）。
    #[prop(default = SafeAreaEdges::HORIZONTAL)]
    pub safe_area_edges: Prop<SafeAreaEdges>,
}

/// [`TabBar`] 事件。
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabBarEvent {
    /// 用户切换至目标标签下标。
    #[args(index)]
    Change(u32),
    /// 用户点击底部附属条主体区域（例如展开完整播放器面板）。
    AccessoryPress,
    /// 用户点击底部附属条右侧动作按钮。
    #[args(id)]
    AccessoryAction(SharedString),
}

#[cfg(target_os = "ios")]
mod ios_controller {
    use super::*;
    use nsh_core::JsonValue;
    use nsh_platform_ios::{ComponentContext, Components, NativeComponent};
    use objc2::rc::Retained;
    use objc2_ui_kit::UIView;
    use serde_json::json;
    use std::{ffi::c_void, rc::Rc};

    type SvgRasterizeFn = extern "C" fn(
        svg: *const u8,
        len: usize,
        max_px: u32,
        out_w: *mut u32,
        out_h: *mut u32,
        out_len: *mut usize,
    ) -> *mut u8;
    type FreeRgbaFn = extern "C" fn(ptr: *mut u8, len: usize);

    unsafe extern "C" {
        fn nsh_tab_bar_create(
            ctx: *mut c_void,
            emit: extern "C" fn(*mut c_void, *const u8, usize),
            rasterize: SvgRasterizeFn,
            free_rgba: FreeRgbaFn,
        ) -> *mut UIView;
        fn nsh_tab_bar_update(view: &UIView, data: *const u8, len: usize);
        fn nsh_tab_bar_detach(view: &UIView);
    }

    struct IosTabBar {
        view: Retained<UIView>,
        _context: Box<ComponentContext>,
    }

    impl Drop for IosTabBar {
        fn drop(&mut self) {
            unsafe { nsh_tab_bar_detach(&self.view) }
        }
    }

    impl NativeComponent for IosTabBar {
        fn view(&self) -> &UIView {
            &self.view
        }

        fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
            if name == "model"
                && let Some(v) = value
            {
                let data = v.to_string();
                unsafe { nsh_tab_bar_update(&self.view, data.as_ptr(), data.len()) }
            }
        }
    }

    extern "C" fn emit(ctx: *mut c_void, data: *const u8, len: usize) {
        let bytes = unsafe { std::slice::from_raw_parts(data, len) };
        if let Ok(event) = serde_json::from_slice(bytes) {
            unsafe { &*ctx.cast::<ComponentContext>() }.emit("action", event)
        }
    }

    extern "C" fn rasterize_svg(
        svg: *const u8,
        len: usize,
        max_px: u32,
        out_w: *mut u32,
        out_h: *mut u32,
        out_len: *mut usize,
    ) -> *mut u8 {
        if svg.is_null() || len == 0 || out_w.is_null() || out_h.is_null() || out_len.is_null() {
            return std::ptr::null_mut();
        }
        let bytes = unsafe { std::slice::from_raw_parts(svg, len) };
        let Ok(raster) = nsh_core::svg::rasterize(bytes, max_px.max(16)) else {
            return std::ptr::null_mut();
        };
        let boxed = raster.pixels.into_boxed_slice();
        let byte_len = boxed.len();
        let ptr = Box::into_raw(boxed) as *mut u8;
        unsafe {
            *out_w = raster.width;
            *out_h = raster.height;
            *out_len = byte_len;
        }
        ptr
    }

    extern "C" fn free_rgba(ptr: *mut u8, len: usize) {
        if ptr.is_null() || len == 0 {
            return;
        }
        unsafe {
            let slice = std::ptr::slice_from_raw_parts_mut(ptr, len);
            drop(Box::from_raw(slice));
        }
    }

    pub(crate) fn register_ios(c: &Components) {
        c.register(
            "nsh-components/tab-bar",
            Rc::new(|ctx| {
                let mut context = Box::new(ctx);
                let view = unsafe {
                    Retained::from_raw(nsh_tab_bar_create(
                        std::ptr::from_mut(&mut *context).cast(),
                        emit,
                        rasterize_svg,
                        free_rgba,
                    ))
                }
                .unwrap();
                Box::new(IosTabBar {
                    view,
                    _context: context,
                })
            }),
        );
    }

    fn encode_icon(icon: Option<&TabIcon>) -> JsonValue {
        match icon {
            Some(TabIcon::Symbol(symbol)) => json!({ "symbol": symbol.as_str() }),
            Some(TabIcon::Svg(markup)) => json!({ "svg": markup.as_str() }),
            Some(TabIcon::SvgWithFallback { markup, symbol }) => json!({
                "svg": markup.as_str(),
                "symbol": symbol.as_str(),
            }),
            _ => JsonValue::Null,
        }
    }

    fn encode_accessory(acc: Option<&TabBarAccessory>) -> JsonValue {
        let Some(acc) = acc else {
            return JsonValue::Null;
        };
        let actions: Vec<JsonValue> = acc
            .actions
            .iter()
            .take(2)
            .map(|act| {
                json!({
                    "id": act.id.as_str(),
                    "label": act.label.as_str(),
                    "icon": encode_icon(act.icon.as_ref()),
                    "disabled": act.disabled,
                })
            })
            .collect();
        json!({
            "title": acc.title.as_str(),
            "subtitle": acc.subtitle.as_ref().map(|s| s.as_str()),
            "icon": encode_icon(acc.icon.as_ref()),
            "iconTint": acc.icon_tint,
            "actions": actions,
        })
    }

    pub(super) fn render_controller_tab_bar(
        props: TabBarProps,
        cx: Scope<TabBarEvent>,
    ) -> AnyElement {
        let items = props.items;
        let selected_index = props.selected_index;
        let hidden = props.hidden;
        let label_visibility = props.label_visibility;
        let haptics = props.haptics;
        let minimize_on_scroll = props.minimize_on_scroll;
        let search_tab_index = props.search_tab_index;
        let search_prominent = props.search_prominent;
        let accessory = props.accessory;

        let snapshot = move || {
            let encoded_items: Vec<JsonValue> = items
                .get()
                .into_iter()
                .map(|item| {
                    let badge = item.badge.as_ref().map(|b| b.as_str().to_owned());
                    json!({
                        "title": item.title.as_str(),
                        "icon": encode_icon(item.icon.as_ref()),
                        "selectedIcon": encode_icon(item.selected_icon.as_ref()),
                        "badge": badge,
                    })
                })
                .collect();
            let current_acc = accessory.get();
            json!({
                "items": encoded_items,
                "selectedIndex": selected_index.get(),
                "hidden": hidden.get(),
                "labelsHidden": label_visibility.get() == TabLabelVisibility::Hidden,
                "minimizeOnScroll": minimize_on_scroll.get(),
                "searchTabIndex": search_tab_index.get(),
                "searchProminent": search_prominent.get(),
                "accessory": encode_accessory(current_acc.as_ref()),
                "dark": nsh_core::element::dark(),
                "color": nsh_core::Color::from(nsh_core::element::color(theme().primary)).0,
            })
        };

        native("nsh-components/tab-bar")
            .w_full()
            .flex_1()
            .min_h(move || {
                // 存在底部附属条时扩大宿主命中区域以覆盖上方 UITabAccessory（含 iPad 底部边距）；
                // 当外层采用全屏 `inset_0()` 挂载并托管同级 `nav_stack()` 时，`flex_1()` 自动铺满全屏。
                if accessory.get().is_some() {
                    px(164.)
                } else {
                    px(96.)
                }
            })
            .prop("model", snapshot)
            .on_native_event(move |e: &nsh_core::element::NativeEvent| {
                match e.data["kind"].as_str() {
                    Some("change") => {
                        if let Some(idx) = e.data["index"].as_u64() {
                            let idx = idx as u32;
                            if selected_index.get_untracked() == idx {
                                return;
                            }
                            if haptics.get_untracked() {
                                crate::haptics::selection();
                            }
                            cx.emit(TabBarEvent::Change(idx));
                        }
                    }
                    Some("accessoryPress") => {
                        cx.emit(TabBarEvent::AccessoryPress);
                    }
                    Some("accessoryAction") => {
                        if let Some(id) = e.data["id"].as_str()
                            && !id.is_empty()
                        {
                            if haptics.get_untracked() {
                                crate::haptics::selection();
                            }
                            cx.emit(TabBarEvent::AccessoryAction(SharedString::from(
                                id.to_owned(),
                            )));
                        }
                    }
                    _ => {}
                }
            })
            .into_element()
    }
}

#[cfg(target_os = "ios")]
pub(crate) use ios_controller::register_ios;

/// 当前环境是否应挂载系统原生 `TabBar`。
pub fn uses_native_tab_bar() -> bool {
    matches!(os(), Os::Ios | Os::Android)
}

/// 当前环境是否支持 iOS / iPadOS 26+ 原生 `UITabBarController` 滚动收起与原生 `UITabAccessory`。
pub fn supports_native_tab_bar_controller() -> bool {
    cfg!(target_os = "ios") && crate::ui::glass_available()
}

fn icon_svg_markup(icon: Option<&TabIcon>) -> Option<&SharedString> {
    match icon {
        Some(TabIcon::Svg(markup)) | Some(TabIcon::SvgWithFallback { markup, .. }) => Some(markup),
        _ => None,
    }
}

fn tab_svg_markup(item: &TabBarItem, selected: bool) -> Option<&SharedString> {
    let icon = if selected {
        item.selected_icon.as_ref().or(item.icon.as_ref())
    } else {
        item.icon.as_ref()
    };
    icon_svg_markup(icon)
}

fn fallback_accessory_bar(
    acc: TabBarAccessory,
    haptics: Prop<bool>,
    safe_edges: Prop<SafeAreaEdges>,
    cx: Scope<TabBarEvent>,
) -> AnyElement {
    let icon_tint = acc.icon_tint;
    let lead_svg = icon_svg_markup(acc.icon.as_ref()).cloned();
    let title = acc.title;
    let subtitle = acc.subtitle;
    let actions = acc.actions;

    let body = view()
        .flex_1()
        .min_w(px(0.))
        .flex_row()
        .items_center()
        .gap(px(10.))
        .cursor(Cursor::Pointer)
        .on_press(move || {
            cx.emit(TabBarEvent::AccessoryPress);
        })
        .when_some(lead_svg, |v, markup| {
            v.child(
                view()
                    .size(px(30.))
                    .rounded(px(8.))
                    .items_center()
                    .justify_center()
                    .bg(move || {
                        if let Some(rgb) = icon_tint {
                            AdaptiveColor::from(rgba((rgb << 8) | 0x24))
                        } else {
                            theme().primary.opacity(0.14)
                        }
                    })
                    .child(
                        svg(ImageSrc::svg_markup(markup.as_ref()))
                            .size(px(16.))
                            .text_color(move || {
                                if let Some(rgb) = icon_tint {
                                    AdaptiveColor::from(rgba((rgb << 8) | 0xff))
                                } else {
                                    theme().primary
                                }
                            })
                            .accessibility_elements_hidden(true),
                    ),
            )
        })
        .child(
            view()
                .flex_1()
                .min_w(px(0.))
                .flex_col()
                .gap(px(1.))
                .child(
                    text(title)
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(|| theme().foreground),
                )
                .when_some(subtitle, |v, sub| {
                    v.child(
                        text(sub)
                            .text_size(px(11.5))
                            .text_color(|| theme().muted_foreground),
                    )
                }),
        );

    let action_row =
        view()
            .flex_row()
            .items_center()
            .gap(px(4.))
            .children(actions.into_iter().take(2).map(|act| {
                let act_id = act.id;
                let act_label = act.label;
                let disabled = act.disabled;
                let act_svg = icon_svg_markup(act.icon.as_ref()).cloned();
                let mut btn = view()
                    .min_w(px(32.))
                    .h(px(32.))
                    .px(px(6.))
                    .rounded_full()
                    .items_center()
                    .justify_center()
                    .role(AccessibilityRole::Button)
                    .label(act_label.clone());
                if !disabled {
                    btn = btn.cursor(Cursor::Pointer).on_press(move || {
                        if cfg!(any(target_os = "ios", target_os = "android"))
                            && haptics.get_untracked()
                        {
                            crate::haptics::selection();
                        }
                        cx.emit(TabBarEvent::AccessoryAction(act_id.clone()));
                    });
                }
                if let Some(markup) = act_svg {
                    btn.child(
                        svg(ImageSrc::svg_markup(markup.as_ref()))
                            .size(px(16.))
                            .text_color(move || {
                                if disabled {
                                    theme().muted_foreground
                                } else {
                                    theme().primary
                                }
                            })
                            .accessibility_elements_hidden(true),
                    )
                    .into_element()
                } else {
                    btn.child(
                        text(act_label)
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || {
                                if disabled {
                                    theme().muted_foreground
                                } else {
                                    theme().primary
                                }
                            }),
                    )
                    .into_element()
                }
            }));

    let pill = if crate::ui::glass_available() {
        crate::ui::glass_effect(crate::ui::GlassEffect::Regular, true)
    } else {
        view()
            .bg(|| nsh_core::element::color(theme().card).opacity(0.80))
            .text_color(|| theme().card_foreground)
            .border_1()
            .border_color(|| theme().border.opacity(0.75))
    }
    .w_full()
    .min_h(px(46.))
    .rounded_full()
    .flex_row()
    .items_center()
    .px(px(12.))
    .py(px(6.))
    .gap(px(8.))
    .child(body)
    .child(action_row);

    view()
        .w_full()
        .pointer_events(PointerEvents::BoxNone)
        .pl(move || {
            if safe_edges.get().left {
                cx.insets().left + px(16.)
            } else {
                px(16.)
            }
        })
        .pr(move || {
            if safe_edges.get().right {
                cx.insets().right + px(16.)
            } else {
                px(16.)
            }
        })
        .pb(px(8.))
        .child(pill)
        .into_element()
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
    let use_native = !props.fallback.get_untracked() && uses_native_tab_bar();

    #[cfg(target_os = "ios")]
    if use_native && supports_native_tab_bar_controller() {
        let minimize_on_scroll = props.minimize_on_scroll;
        let search_tab_index = props.search_tab_index;
        let accessory = props.accessory;
        let items = props.items;
        let selected_index = props.selected_index;
        let hidden = props.hidden;
        let label_visibility = props.label_visibility;
        let haptics = props.haptics;
        return dynamic(move || {
            let wants_controller = minimize_on_scroll.get()
                || search_tab_index.get().is_some()
                || accessory.get().is_some();
            if wants_controller {
                ios_controller::render_controller_tab_bar(props.clone(), cx)
            } else {
                nsh_core::mobile::tab_bar()
                    .items(items)
                    .selected_index(selected_index)
                    .hidden(hidden)
                    .label_visibility(label_visibility)
                    .on_change(move |index: &u32| {
                        if selected_index.get_untracked() == *index {
                            return;
                        }
                        if haptics.get_untracked() {
                            crate::haptics::selection();
                        }
                        cx.emit(TabBarEvent::Change(*index));
                    })
                    .into_element()
            }
        })
        .into_element();
    }

    let _minimize_hint = props.minimize_on_scroll;
    let _search_idx = props.search_tab_index;
    let _search_prominent = props.search_prominent;

    if use_native {
        let haptics = props.haptics;
        let selected_index = props.selected_index;
        let items = props.items;
        let hidden = props.hidden;
        let label_visibility = props.label_visibility;
        let accessory = props.accessory;
        let safe_edges = props.safe_area_edges;

        let native_bar = if os() == Os::Android {
            // Android 上 `nsh_core::mobile::tab_bar().hidden(true)` 仅隐藏原生视图内容，
            // 仍会保留约 80dp 的 Taffy 布局占位；显式切到 `view().hidden()` 让多选底栏或编辑页真正贴底。
            dynamic(move || {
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
            .into_element()
        } else {
            nsh_core::mobile::tab_bar()
                .items(items)
                .selected_index(selected_index)
                .hidden(hidden)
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
        };

        return view()
            .w_full()
            .flex_col()
            .pointer_events(PointerEvents::BoxNone)
            .child(dynamic(move || {
                if hidden.get() {
                    return view().hidden().into_element();
                }
                if let Some(acc) = accessory.get() {
                    fallback_accessory_bar(acc, haptics, safe_edges, cx)
                } else {
                    view().hidden().into_element()
                }
            }))
            .child(native_bar)
            .into_element();
    }

    let items = props.items;
    let selected_index = props.selected_index;
    let hidden = props.hidden;
    let label_visibility = props.label_visibility;
    let haptics = props.haptics;
    let accessory = props.accessory;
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

        let accessory_row = accessory
            .get()
            .map(|acc| fallback_accessory_bar(acc, haptics, safe_edges, cx));

        view()
            .w_full()
            .flex_col()
            .when_some(accessory_row, |v, acc| v.child(acc))
            .child(
                view()
                    .w_full()
                    .pl(move || {
                        if safe_edges.get().left {
                            cx.insets().left + px(16.)
                        } else {
                            px(16.)
                        }
                    })
                    .pr(move || {
                        if safe_edges.get().right {
                            cx.insets().right + px(16.)
                        } else {
                            px(16.)
                        }
                    })
                    .pb(px(12.))
                    .child(bar),
            )
            .into_element()
    })
    .into_element()
}
