//! Toolbar 示例页面：基于官方 `nsh-base::Toolbar` 封装的主题化工具栏、分组与方向键漫游演示。

use crate::gallery::{note, row, section_desc};
use crate::ui::{self, ToolbarVariant};
use nsh_core::{geometry::Axis, prelude::*};

pub fn render() -> impl IntoElement {
    let last = signal("点击工具栏项，或在桌面端用方向键切换焦点".to_owned());
    let bold = signal(true);
    let italic = signal(false);
    let align = signal(SharedString::from("left"));
    let disable_edit = signal(false);

    view()
        .gap_4()
        .child(
            section_desc(
                "Surface 工具栏与分组",
                "完整保留 `nsh-base::Toolbar` 的 WAI-ARIA 方向键焦点漫游（左右键、Home/End），分组间使用 `ToolbarSeparator` 隔开。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::toolbar()
                            .variant(ToolbarVariant::Surface)
                            .accessibility_label(Some(SharedString::from("编辑格式")))
                            .child(
                                ui::toolbar_group()
                                    .disabled(disable_edit)
                                    .accessibility_label(Some(SharedString::from("字形")))
                                    .child(
                                        ui::button()
                                            .size(ui::Size::Sm)
                                            .variant(move || {
                                                if bold.get() {
                                                    ui::ButtonVariant::Secondary
                                                } else {
                                                    ui::ButtonVariant::Ghost
                                                }
                                            })
                                            .on_press(move |_: &_| {
                                                bold.update(|v| *v = !*v);
                                                last.set(format!(
                                                    "加粗：{}",
                                                    if bold.get_untracked() { "开" } else { "关" }
                                                ));
                                            })
                                            .child("B"),
                                    )
                                    .child(
                                        ui::button()
                                            .size(ui::Size::Sm)
                                            .variant(move || {
                                                if italic.get() {
                                                    ui::ButtonVariant::Secondary
                                                } else {
                                                    ui::ButtonVariant::Ghost
                                                }
                                            })
                                            .on_press(move |_: &_| {
                                                italic.update(|v| *v = !*v);
                                                last.set(format!(
                                                    "斜体：{}",
                                                    if italic.get_untracked() { "开" } else { "关" }
                                                ));
                                            })
                                            .child("I"),
                                    ),
                            )
                            .child(ui::toolbar_separator())
                            .child(
                                ui::toolbar_group()
                                    .accessibility_label(Some(SharedString::from("对齐")))
                                    .child(
                                        ui::button()
                                            .size(ui::Size::Sm)
                                            .variant(move || {
                                                if align.get().as_ref() == "left" {
                                                    ui::ButtonVariant::Secondary
                                                } else {
                                                    ui::ButtonVariant::Ghost
                                                }
                                            })
                                            .on_press(move |_: &_| {
                                                align.set("left".into());
                                                last.set("对齐：左对齐".into());
                                            })
                                            .child("左"),
                                    )
                                    .child(
                                        ui::button()
                                            .size(ui::Size::Sm)
                                            .variant(move || {
                                                if align.get().as_ref() == "center" {
                                                    ui::ButtonVariant::Secondary
                                                } else {
                                                    ui::ButtonVariant::Ghost
                                                }
                                            })
                                            .on_press(move |_: &_| {
                                                align.set("center".into());
                                                last.set("对齐：居中".into());
                                            })
                                            .child("中"),
                                    )
                                    .child(
                                        ui::button()
                                            .size(ui::Size::Sm)
                                            .variant(move || {
                                                if align.get().as_ref() == "right" {
                                                    ui::ButtonVariant::Secondary
                                                } else {
                                                    ui::ButtonVariant::Ghost
                                                }
                                            })
                                            .on_press(move |_: &_| {
                                                align.set("right".into());
                                                last.set("对齐：右对齐".into());
                                            })
                                            .child("右"),
                                    ),
                            ),
                    )
                    .child(
                        row()
                            .child(
                                ui::button()
                                    .size(ui::Size::Sm)
                                    .variant(ui::ButtonVariant::Outline)
                                    .on_press(move |_: &_| disable_edit.update(|v| *v = !*v))
                                    .child(text(move || {
                                        if disable_edit.get() {
                                            "恢复「字形」分组"
                                        } else {
                                            "禁用「字形」分组"
                                        }
                                    })),
                            )
                            .child(note(move || last.get())),
                    ),
            ),
        )
        .child(
            section_desc(
                "Glass 胶囊与垂直工具栏",
                "Glass 变体在 iOS 26+ 呈现系统液态玻璃胶囊；垂直工具栏使用上下方向键漫游焦点。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        ui::toolbar()
                            .variant(ToolbarVariant::Glass)
                            .accessibility_label(Some(SharedString::from("快捷操作")))
                            .child(
                                ui::button()
                                    .size(ui::Size::Sm)
                                    .variant(ui::ButtonVariant::Ghost)
                                    .on_press(move |_: &_| last.set("点击了复制".into()))
                                    .child(ui::icon().name(ui::IconName::Copy).w(px(16.)).h(px(16.))),
                            )
                            .child(
                                ui::button()
                                    .size(ui::Size::Sm)
                                    .variant(ui::ButtonVariant::Ghost)
                                    .on_press(move |_: &_| last.set("点击了归档".into()))
                                    .child(
                                        ui::icon()
                                            .name(ui::IconName::Archive)
                                            .w(px(16.))
                                            .h(px(16.)),
                                    ),
                            )
                            .child(ui::toolbar_separator())
                            .child(
                                ui::button()
                                    .size(ui::Size::Sm)
                                    .variant(ui::ButtonVariant::Ghost)
                                    .on_press(move |_: &_| last.set("点击了删除".into()))
                                    .child(
                                        ui::icon()
                                            .name(ui::IconName::Trash2)
                                            .w(px(16.))
                                            .h(px(16.)),
                                    ),
                            ),
                    )
                    .child(
                        ui::toolbar()
                            .axis(Axis::Vertical)
                            .variant(ToolbarVariant::Surface)
                            .accessibility_label(Some(SharedString::from("垂直工具面板")))
                            .child(
                                ui::button()
                                    .size(ui::Size::Sm)
                                    .variant(ui::ButtonVariant::Ghost)
                                    .on_press(move |_: &_| last.set("垂直工具：搜索".into()))
                                    .child("搜索"),
                            )
                            .child(ui::toolbar_separator().vertical_toolbar(true))
                            .child(
                                ui::button()
                                    .size(ui::Size::Sm)
                                    .variant(ui::ButtonVariant::Ghost)
                                    .on_press(move |_: &_| last.set("垂直工具：设置".into()))
                                    .child("设置"),
                            ),
                    ),
            ),
        )
}
