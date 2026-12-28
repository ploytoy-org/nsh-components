use crate::{
    gallery::{note, row, section_desc},
    ui::{self, TabBarItem, TabIcon, TabLabelVisibility},
};
use nsh_core::prelude::*;

const DOC_SVG: &str = "<svg viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><path d='M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z'/><path d='M14 2v6h6'/></svg>";
const SEARCH_SVG: &str = "<svg viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><circle cx='11' cy='11' r='8'/><path d='m21 21-4.3-4.3'/></svg>";
const FOLDER_SVG: &str = "<svg viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><path d='M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z'/></svg>";
const SETTINGS_SVG: &str = "<svg viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><circle cx='12' cy='12' r='3'/><path d='M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.604.852.997 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z'/></svg>";

pub fn render() -> impl IntoElement {
    let selected = signal(0_u32);
    let show_workspaces = signal(true);
    let hide_labels = signal(false);

    view().gap_4().child(
        section_desc(
            "跨平台底部导航栏",
            "iOS/Android 自动挂载系统原生 TabBar（iOS 26 呈现 Liquid Glass），桌面与 Web 自动回退为主题胶囊底栏。",
        )
        .child(
            ui::card_content()
                .gap_3()
                .child(note(move || format!("当前选中下标：{}", selected.get())))
                .child(
                    row()
                        .child(
                            ui::button()
                                .variant(ui::ButtonVariant::Secondary)
                                .size(ui::Size::Sm)
                                .on_press(move |_: &ui::PressEvent| {
                                    show_workspaces.update(|v| *v = !*v);
                                    selected.set(0);
                                })
                                .child(text(move || {
                                    if show_workspaces.get() {
                                        "取消固定「工作区」"
                                    } else {
                                        "固定「工作区」"
                                    }
                                })),
                        )
                        .child(
                            ui::button()
                                .variant(ui::ButtonVariant::Secondary)
                                .size(ui::Size::Sm)
                                .on_press(move |_: &ui::PressEvent| {
                                    hide_labels.update(|v| *v = !*v);
                                })
                                .child(text(move || {
                                    if hide_labels.get() {
                                        "显示标签文字"
                                    } else {
                                        "仅显示图标"
                                    }
                                })),
                        ),
                )
                .child(
                    ui::tab_bar()
                        .fallback(true)
                        .items(move || {
                            let mut items = vec![
                                TabBarItem::new("笔记")
                                    .icon(TabIcon::svg_with_fallback(DOC_SVG, "doc.text")),
                            ];
                            if show_workspaces.get() {
                                items.push(
                                    TabBarItem::new("工作区")
                                        .icon(TabIcon::svg_with_fallback(FOLDER_SVG, "folder")),
                                );
                            }
                            items.push(
                                TabBarItem::new("搜索")
                                    .icon(TabIcon::svg_with_fallback(
                                        SEARCH_SVG,
                                        "magnifyingglass",
                                    ))
                                    .badge("3"),
                            );
                            items.push(
                                TabBarItem::new("设置")
                                    .icon(TabIcon::svg_with_fallback(SETTINGS_SVG, "gearshape")),
                            );
                            items
                        })
                        .selected_index(selected)
                        .label_visibility(move || {
                            if hide_labels.get() {
                                TabLabelVisibility::Hidden
                            } else {
                                TabLabelVisibility::Visible
                            }
                        })
                        .on_change(move |index: &u32| selected.set(*index)),
                ),
        ),
    )
}
