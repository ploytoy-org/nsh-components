use crate::gallery::section_desc;
use crate::theme::theme;
use crate::ui::{self, DropdownItem, MenuItemVariant};
use nsh_core::prelude::*;

fn area(id: &'static str, label: &'static str) -> View {
    view()
        .test_id(id)
        .p_6()
        .items_center()
        .justify_center()
        .rounded(px(12.))
        .border_1()
        .border_color(|| theme().border)
        .bg(|| theme().muted)
        .child(text(label))
}

pub fn render() -> impl IntoElement {
    let last = signal("尚未选择");
    let show_meta = signal(true);

    view().gap_4().child(
        section_desc(
            "ContextMenu 右键 / 长按菜单",
            "桌面端右键、移动端长按唤出上下文菜单。",
        )
        .child(
            ui::card_content()
                .gap_3()
                .child(
                    ui::native_context_menu()
                        .trigger(area("native-touch", "NativeContextMenu · 优先系统菜单"))
                        .items(move || {
                            vec![
                                DropdownItem::new("rename", "重命名"),
                                DropdownItem::submenu(
                                    "移动到",
                                    [
                                        DropdownItem::new("archive", "归档"),
                                        DropdownItem::new("trash", "废纸篓").disabled(true),
                                    ],
                                ),
                                DropdownItem::section(
                                    "",
                                    [DropdownItem::new("meta", "显示详细信息")
                                        .checked(show_meta.get())],
                                ),
                                DropdownItem::new("delete", "删除").destructive(true),
                            ]
                        })
                        .on_select(move |id: &SharedString| match id.as_str() {
                            "rename" => last.set("重命名"),
                            "archive" => last.set("归档"),
                            "meta" => show_meta.update(|value| *value = !*value),
                            "delete" => last.set("删除"),
                            _ => {}
                        }),
                )
                .child(
                    ui::context_menu()
                        .trigger(area("touch", "ContextMenu · 共享菜单"))
                        .child(
                            ui::dropdown_menu_item()
                                .on_select(move || last.set("重命名"))
                                .child("重命名"),
                        )
                        .child(
                            ui::dropdown_menu_item()
                                .on_select(move || last.set("归档"))
                                .child("移动到归档"),
                        )
                        .child(
                            ui::dropdown_menu_checkbox_item()
                                .checked(show_meta)
                                .on_change(move |v: &bool| show_meta.set(*v))
                                .child("显示详细信息"),
                        )
                        .child(ui::dropdown_menu_separator())
                        .child(
                            ui::dropdown_menu_item()
                                .variant(MenuItemVariant::Destructive)
                                .on_select(move || last.set("删除"))
                                .child("删除"),
                        ),
                )
                .child(text(move || {
                    format!(
                        "最近动作：{} · 详细信息：{}",
                        last.get(),
                        if show_meta.get() { "显示" } else { "隐藏" }
                    )
                })),
        ),
    )
}
