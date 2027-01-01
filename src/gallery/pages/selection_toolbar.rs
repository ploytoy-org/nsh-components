//! SelectionToolbar 示例页面：展示移动端多选底部操作栏与 Ghost/液态玻璃动作按钮。

use crate::gallery::{note, page_bg, row, safe_horizontal, section_desc};
use crate::ui::{self, ListAction, ListModel, ListRow, ListSection, SelectionToolbarTone};
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    let model = signal({
        let mut m = ListModel {
            editing: true,
            bottom_clearance: 100,
            ..ListModel::default()
        };
        m.selected.insert("doc-1".into());
        m.selected.insert("doc-2".into());
        m.section(
            ListSection::new("files", "已选文件列表（可点击勾选或取消）")
                .row(
                    ListRow::new("doc-1", "架构设计.md")
                        .subtitle("今天 · 4.2 KB")
                        .symbol("doc.text"),
                )
                .row(
                    ListRow::new("doc-2", "周报草稿.md")
                        .subtitle("今天 · 1.8 KB")
                        .symbol("doc.text"),
                )
                .row(
                    ListRow::new("doc-3", "会议纪要.md")
                        .subtitle("昨天 · 3.1 KB")
                        .symbol("doc.text"),
                )
                .row(
                    ListRow::new("doc-4", "发布清单.md")
                        .subtitle("过去 7 天 · 2.4 KB")
                        .symbol("doc.text"),
                ),
        )
    });
    let last = signal("点击下方操作栏体验多选交互".to_owned());

    let selected_count = computed(move || model.with(|m| m.selected.len()));
    let editing = computed(move || model.with(|m| m.editing));

    let exit_edit = move || {
        model.update(|m| {
            m.editing = false;
            m.selected.clear();
        });
        last.set("已退出多选模式".into());
    };

    view()
        .relative()
        .flex_1()
        .bg(page_bg)
        .child(
            safe_horizontal().padding(px(16.)).child(
                view()
                    .pt_3()
                    .pb_2()
                    .gap_2()
                    .child(
                        row()
                            .child(
                                ui::button()
                                    .size(ui::Size::Sm)
                                    .variant(ui::ButtonVariant::Outline)
                                    .on_press(move |_: &_| {
                                        model.update(|m| {
                                            m.editing = !m.editing;
                                            if !m.editing {
                                                m.selected.clear();
                                            }
                                        });
                                    })
                                    .child(text(move || {
                                        if editing.get() {
                                            "退出编辑"
                                        } else {
                                            "进入编辑"
                                        }
                                    })),
                            )
                            .child(
                                ui::badge().variant(ui::BadgeVariant::Secondary).child(text(
                                    move || format!("已选 {} 项", selected_count.get()),
                                )),
                            ),
                    )
                    .child(note(move || last.get())),
            ),
        )
        .child(ui::native_list_with_options(
            model,
            false,
            ui::NativeListOptions::default().on_exit_edit(exit_edit),
            move |id, action| {
                if let ListAction::Select(checked) = action {
                    model.update(|m| {
                        if checked {
                            m.selected.insert(id.to_owned());
                        } else {
                            m.selected.remove(id);
                        }
                    });
                }
            },
        ))
        .child(when(editing, move || {
            let leading = dynamic(move || {
                let disabled = selected_count.get() != 1;
                ui::dropdown()
                    .label("更多操作")
                    .disabled(disabled)
                    .trigger(
                        ui::selection_toolbar_button("更多", || {})
                            .icon(ui::IconName::Ellipsis)
                            .symbol("ellipsis")
                            .disabled(disabled),
                    )
                    .items(vec![
                        ui::DropdownItem::new("rename", "重命名"),
                        ui::DropdownItem::new("details", "查看详情"),
                    ])
                    .on_select(move |action: &SharedString| {
                        last.set(format!("触发更多操作：{action}"));
                    })
            });

            let trailing = ui::selection_toolbar_button("删除", move || {
                let removed = model.with_untracked(|m| m.selected.len());
                model.update(|m| {
                    let chosen = m.selected.clone();
                    for section in &mut m.sections {
                        section.rows.retain(|r| !chosen.contains(&r.id));
                    }
                    m.selected.clear();
                });
                last.set(format!("已删除 {removed} 项"));
            })
            .icon(ui::IconName::Trash2)
            .symbol("trash")
            .tone(SelectionToolbarTone::Destructive)
            .disabled(move || selected_count.get() == 0);

            ui::selection_toolbar(leading, trailing)
                .center(note(move || format!("已选 {} 项", selected_count.get())))
        }))
}

/// 嵌入在「组件总览」中的内联预览。
pub fn render_inline() -> impl IntoElement {
    let last = signal("尚未点击".to_owned());
    section_desc(
        "SelectionToolbar",
        "移动端多选底栏：iOS 26+ 为左右悬浮液态玻璃圆钮，Android / 旧 iOS / 桌面端为紧凑 Ghost 底栏。",
    )
    .child(
        ui::card_content()
            .gap_3()
            .child(
                view().rounded(px(12.)).overflow_hidden().child(
                    ui::selection_toolbar(
                        ui::selection_toolbar_button("更多", move || last.set("点击了更多".into()))
                            .icon(ui::IconName::Ellipsis)
                            .symbol("ellipsis"),
                        ui::selection_toolbar_button("删除", move || last.set("点击了删除".into()))
                            .icon(ui::IconName::Trash2)
                            .symbol("trash")
                            .tone(SelectionToolbarTone::Destructive),
                    )
                    .center(note("已选 2 项")),
                ),
            )
            .child(note(move || format!("最近动作：{}", last.get()))),
    )
}
