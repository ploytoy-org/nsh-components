//! 数据驱动的上下文菜单，桌面原生菜单与共享菜单使用相同的动作 ID。
use crate::ui::{self, DropdownItem, dropdown};
use nsh_core::{
    element::{
        ContextMenuEvent, ImageSrc,
        desktop::{MenuItem, popup_menu_at},
    },
    platform::Os,
    prelude::*,
};

#[derive(Clone, Debug, PartialEq, Props)]
pub struct NativeContextMenuProps {
    pub trigger: Prop<Option<Slot>>,
    #[prop(default)]
    pub items: Prop<Vec<DropdownItem>>,
    /// 是否使用系统菜单。省略时遵循全局 `ui::menu_defaults()`；
    /// 显式传入 `true` / `false` 可单组件覆盖。
    #[prop(default)]
    pub native: Prop<Option<bool>>,
    #[prop(default)]
    pub disabled: Prop<bool>,
}

#[derive(Clone, Debug, PartialEq, Event)]
pub enum NativeContextMenuEvent {
    #[args(id)]
    Select(SharedString),
}

pub(super) fn desktop_items(
    items: &[DropdownItem],
    parent_disabled: bool,
    select: impl Fn(SharedString) + Copy + 'static,
) -> Vec<MenuItem> {
    let mut result = Vec::new();
    let mut after_group = false;
    for item in items {
        let disabled = parent_disabled || item.disabled;
        let group = item.inline && !item.items.is_empty();
        if (group || after_group) && !result.is_empty() {
            result.push(MenuItem::separator());
        }
        after_group = group;
        if group {
            result.extend(desktop_items(&item.items, disabled, select));
            continue;
        }
        let mut entry = if item.items.is_empty() {
            let id = item.id.clone();
            let mut action =
                MenuItem::new(item.label.to_string()).on_select(move || select(id.clone()));
            if let Some(checked) = item.checked {
                action = action.checked(checked);
            }
            if let Some(subtitle) = &item.subtitle {
                action = action.subtitle(subtitle.to_string());
            }
            action
        } else {
            MenuItem::submenu(
                item.label.to_string(),
                desktop_items(&item.items, disabled, select),
            )
        };
        if let Some(svg) = &item.svg {
            entry = entry.icon(ImageSrc::svg_markup(svg));
        }
        result.push(entry.disabled(disabled));
    }
    result
}

/// 桌面右键或键盘唤起。手机长按由共享 ContextMenu 识别，滚动时取消。
#[component]
pub fn NativeContextMenu(
    props: NativeContextMenuProps,
    cx: Scope<NativeContextMenuEvent>,
) -> impl IntoElement {
    let items = props.items;
    let disabled = computed(move || props.disabled.get() || items.with(Vec::is_empty));
    let select = move |id: SharedString| {
        if !disabled.get_untracked() && items.with_untracked(|list| dropdown::available(list, &id))
        {
            cx.emit(NativeContextMenuEvent::Select(id));
        }
    };
    dynamic(move || {
        let use_native = props.native.get().unwrap_or_else(ui::prefer_native_menu);
        if use_native && matches!(nsh_core::element::os(), Os::MacOs | Os::Windows) {
            return props
                .trigger
                .place(move |trigger| {
                    trigger.on_context_menu(move |event: &ContextMenuEvent| {
                        if !disabled.get_untracked() {
                            let menu =
                                items.with_untracked(|list| desktop_items(list, false, select));
                            drop(popup_menu_at(menu, event.page_position));
                        }
                    })
                })
                .into_element();
        }
        ui::context_menu()
            .trigger(props.trigger.place(|slot| slot))
            .disabled(disabled)
            .child(dynamic(move || {
                dropdown::entries(&items.get(), false, false, true, select)
            }))
            .into_element()
    })
}
