use crate::{
    gallery::{note, section_desc},
    ui::{self, DropdownItem, TitleMenuSection},
};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let last_action = signal(SharedString::from("尚未选择菜单项"));
    let sidebar_open = signal(true);

    view().gap_4().child(
        section_desc(
            "一体化自定义标题栏与顶栏菜单",
            "桌面端自动避让原生红绿灯与 Win32 控制按钮并支持拖拽；Windows/Linux/iPad 桌面布局可在左侧内联菜单条。",
        )
        .child(
            ui::card_content()
                .gap_3()
                .child(
                    view()
                        .rounded(px(12.))
                        .overflow_hidden()
                        .border_1()
                        .border_color(|| crate::theme::theme().border)
                        .child(
                            ui::title_bar()
                                .draggable(false)
                                .leading(
                                    ui::title_menu_bar()
                                        .sections(move || {
                                            vec![
                                                TitleMenuSection::new("file", "文件").items(vec![
                                                    DropdownItem::new("new-note", "新建笔记"),
                                                    DropdownItem::new("new-window", "新建窗口"),
                                                ]),
                                                TitleMenuSection::new("view", "视图").items(vec![
                                                    DropdownItem::new(
                                                        "toggle-sidebar",
                                                        "显示主侧边栏",
                                                    )
                                                    .checked(sidebar_open.get()),
                                                ]),
                                            ]
                                        })
                                        .on_select(move |id: &SharedString| {
                                            if id.as_str() == "toggle-sidebar" {
                                                sidebar_open.update(|v| *v = !*v);
                                            }
                                            last_action.set(id.clone());
                                        }),
                                )
                                .center(
                                    text("我的笔记 — 知更笔记")
                                        .text_size(px(13.))
                                        .font_weight(FontWeight::SEMIBOLD),
                                )
                                .trailing(
                                    ui::button()
                                        .variant(ui::ButtonVariant::Ghost)
                                        .size(ui::Size::Sm)
                                        .on_press(move |_: &ui::PressEvent| {
                                            sidebar_open.update(|v| *v = !*v);
                                        })
                                        .child(text(move || {
                                            if sidebar_open.get() {
                                                "隐藏侧栏"
                                            } else {
                                                "显示侧栏"
                                            }
                                        })),
                                ),
                        ),
                )
                .child(note(move || format!("最近菜单动作：{}", last_action.get()))),
        ),
    )
}
