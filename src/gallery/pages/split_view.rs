//! SplitView 示例页面：
//! - 演示 2 栏 / 3 栏自适应主从导航视图；
//! - iPadOS / iOS 上底层直接挂载原生 `UISplitViewController`，桌面端与 Android 自动使用可调宽分栏并在窄屏折叠。

use crate::{
    gallery::{note, page_bg, row, safe_horizontal},
    theme::theme,
    ui::{self, ColumnVisibility, SplitColumnWidth},
};
use nsh_core::prelude::*;

const WORKSPACES: &[(&str, &str)] = &[
    ("my-notes", "我的笔记"),
    ("engineering", "研发文档"),
    ("archive", "项目归档"),
];

const NOTES: &[(&str, &str, &str)] = &[
    (
        "n1",
        "架构设计.md",
        "跨平台 NSH 组件库与桌面/平板双态布局方案",
    ),
    (
        "n2",
        "iOS 验收记录.md",
        "液态玻璃导航栏、原生分栏与手势交互核对",
    ),
    ("n3", "发布检查清单.md", "多端构建、自动化测试与签名校验"),
];

pub fn render() -> impl IntoElement {
    let triple = signal(false);
    let visibility = signal(ColumnVisibility::Automatic);
    let active_ws = signal(SharedString::from("my-notes"));
    let active_note = signal(SharedString::from("n1"));
    // iOS / iPadOS 上保留各列原生导航栏，以便 UISplitViewController 自动放置系统侧栏显隐按钮
    // （iPadOS 26 三栏模式下原生侧栏以悬浮液态玻璃浮层呈现，可点击顶栏按钮或边缘滑出/收起）。
    let show_col_header = cfg!(target_os = "ios");
    let ios_glass = ui::ios_glass_available();

    let sidebar_col = nsh_base::nav_stack().flex_1().child(
        nsh_base::nav_page()
            .key("split-sidebar")
            .title("工作区")
            .header_visible(show_col_header)
            .child(
                view()
                    .flex_1()
                    .when(!ios_glass, |v| v.bg(|| theme().sidebar))
                    .child(
                        ui::safe_area_box()
                            .fill(true)
                            .edges(ui::SafeAreaEdges::HORIZONTAL)
                            .padding(EdgeInsets::all(px(12.)))
                            .child(
                                view()
                                    .flex_1()
                                    .gap_2()
                                    .when(!show_col_header, |v| {
                                        v.child(
                                            text("工作区")
                                                .text_size(px(12.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(|| theme().muted_foreground),
                                        )
                                    })
                                    .children(WORKSPACES.iter().map(|&(id, title)| {
                                        let id_s = SharedString::from(id);
                                        ui::button()
                                            .variant(move || {
                                                if active_ws.get().as_ref() == id {
                                                    ui::ButtonVariant::Secondary
                                                } else {
                                                    ui::ButtonVariant::Ghost
                                                }
                                            })
                                            .size(ui::Size::Sm)
                                            .justify_start()
                                            .on_press(move |_: &_| active_ws.set(id_s.clone()))
                                            .child(title)
                                    })),
                            ),
                    ),
            ),
    );

    let content_col = nsh_base::nav_stack().flex_1().child(
        nsh_base::nav_page()
            .key("split-content")
            .title("笔记列表")
            .header_visible(show_col_header)
            .child(
                view().flex_1().bg(page_bg).child(
                    // iPadOS 26+ 原生 UISplitViewController 侧栏以悬浮浮层盖在邻列左侧，
                    // 通过容器 safeAreaInsets.left 传达遮挡宽度；背景铺满全列、内容按安全区让位。
                    ui::safe_area_box()
                        .fill(true)
                        .edges(ui::SafeAreaEdges::HORIZONTAL)
                        .padding(EdgeInsets::all(px(12.)))
                        .child(
                            view()
                                .flex_1()
                                .gap_2()
                                .child(
                                    text(move || {
                                        let ws = WORKSPACES
                                            .iter()
                                            .find(|&&(id, _)| id == active_ws.get().as_ref())
                                            .map(|&(_, name)| name)
                                            .unwrap_or("工作区");
                                        format!("{ws} · 笔记列表")
                                    })
                                    .text_size(px(12.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(|| theme().muted_foreground),
                                )
                                .children(NOTES.iter().map(|&(id, title, summary)| {
                                    let id_s = SharedString::from(id);
                                    view()
                                        .p_3()
                                        .rounded(px(10.))
                                        .bg(move || {
                                            if active_note.get().as_ref() == id {
                                                theme().secondary
                                            } else {
                                                theme().card
                                            }
                                        })
                                        .border_1()
                                        .border_color(move || {
                                            if active_note.get().as_ref() == id {
                                                theme().primary.opacity(0.6)
                                            } else {
                                                theme().border.opacity(0.6)
                                            }
                                        })
                                        .gap(px(2.))
                                        .cursor(Cursor::Pointer)
                                        .on_press(move || active_note.set(id_s.clone()))
                                        .child(
                                            text(title)
                                                .text_size(px(14.))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(|| theme().foreground),
                                        )
                                        .child(
                                            text(summary)
                                                .text_size(px(12.))
                                                .text_color(|| theme().muted_foreground),
                                        )
                                })),
                        ),
                ),
            ),
    );

    let detail_col = nsh_base::nav_stack().flex_1().child(
        nsh_base::nav_page()
            .key("split-detail")
            .title("详情")
            .header_visible(show_col_header)
            .child(
                view().flex_1().bg(|| theme().background).child(
                    // 双栏模式下 iPadOS 26+ 悬浮侧栏会盖住详情列左侧，通过 HORIZONTAL 安全区自动避让并在收起侧栏后复位。
                    ui::safe_area_box()
                        .fill(true)
                        .edges(ui::SafeAreaEdges::HORIZONTAL)
                        .padding(EdgeInsets::all(px(16.)))
                        .child(
                            view()
                                .flex_1()
                                .gap_3()
                                .child(
                                    text(move || {
                                        NOTES
                                            .iter()
                                            .find(|&&(id, _, _)| id == active_note.get().as_ref())
                                            .map(|&(_, title, _)| title)
                                            .unwrap_or("未选择")
                                    })
                                    .text_size(px(18.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(|| theme().foreground),
                                )
                                .child(note(move || {
                                    let ws = WORKSPACES
                                        .iter()
                                        .find(|&&(id, _)| id == active_ws.get().as_ref())
                                        .map(|&(_, name)| name)
                                        .unwrap_or("工作区");
                                    format!("所属工作区：{ws} · 当前可见性：{:?}", visibility.get())
                                }))
                                .child(
                                    text(move || {
                                        NOTES
                                            .iter()
                                            .find(|&&(id, _, _)| id == active_note.get().as_ref())
                                            .map(|&(_, _, summary)| summary)
                                            .unwrap_or("")
                                    })
                                    .text_size(px(14.))
                                    .text_color(|| theme().foreground),
                                ),
                        ),
                ),
            ),
    );

    view()
        .flex_1()
        .flex_col()
        .bg(page_bg)
        .text_color(|| theme().foreground)
        .child(
            view()
                .bg(|| theme().card)
                .border_b_1()
                .border_color(|| theme().border)
                .child(
                    safe_horizontal().padding(px(12.)).child(
                        view()
                            .py_3()
                            .gap_2()
                            .child(
                                row()
                        .child(
                            ui::tabs()
                                .value(move || {
                                    Some(if triple.get() { "triple" } else { "double" }.into())
                                })
                                .on_change(move |v: &SharedString| {
                                    triple.set(v.as_str() == "triple");
                                })
                                .child(
                                    ui::tabs_list()
                                        .size(ui::Size::Sm)
                                        .accessibility_label("分栏数量")
                                        .child(ui::tabs_trigger().value("double").child("双栏"))
                                        .child(ui::tabs_trigger().value("triple").child("三栏")),
                                ),
                        )
                        .child(
                            ui::button()
                                .variant(move || {
                                    if visibility.get() == ColumnVisibility::All {
                                        ui::ButtonVariant::Default
                                    } else {
                                        ui::ButtonVariant::Outline
                                    }
                                })
                                .size(ui::Size::Sm)
                                .on_press(move |_: &_| visibility.set(ColumnVisibility::All))
                                .child("全部展开"),
                        )
                        .child(when(triple, move || {
                            ui::button()
                                .variant(move || {
                                    if visibility.get() == ColumnVisibility::DoubleColumn {
                                        ui::ButtonVariant::Default
                                    } else {
                                        ui::ButtonVariant::Outline
                                    }
                                })
                                .size(ui::Size::Sm)
                                .on_press(move |_: &_| {
                                    visibility.set(ColumnVisibility::DoubleColumn)
                                })
                                .child("双栏展开")
                        }))
                        .child(
                            ui::button()
                                .variant(move || {
                                    if visibility.get() == ColumnVisibility::DetailOnly {
                                        ui::ButtonVariant::Default
                                    } else {
                                        ui::ButtonVariant::Outline
                                    }
                                })
                                .size(ui::Size::Sm)
                                .on_press(move |_: &_| visibility.set(ColumnVisibility::DetailOnly))
                                .child("仅详情"),
                        )
                        .child(
                            ui::button()
                                .variant(move || {
                                    if visibility.get() == ColumnVisibility::Automatic {
                                        ui::ButtonVariant::Default
                                    } else {
                                        ui::ButtonVariant::Outline
                                    }
                                })
                                .size(ui::Size::Sm)
                                .on_press(move |_: &_| visibility.set(ColumnVisibility::Automatic))
                                .child("自动"),
                        ),
                )
                .child(note(
                    "iPadOS / iOS 底层使用原生 UISplitViewController（默认双栏平铺；切至三栏后 iPadOS 26 原生侧栏以液态玻璃悬浮层呈现，可通过列顶栏系统按钮或「双栏展开」收起）。",
                )),
                    ),
                ),
        )
        .child(
            safe_horizontal()
                .padding(px(0.))
                .fill(true)
                .bottom_safe(true)
                .child(dynamic(move || {
            let mut split = ui::split_view()
                .column_visibility(move || Some(visibility.get()))
                .sidebar_width(
                    SplitColumnWidth::new()
                        .min(px(160.))
                        .ideal(px(200.))
                        .max(px(280.)),
                )
                .content_width(
                    SplitColumnWidth::new()
                        .min(px(200.))
                        .ideal(px(260.))
                        .max(px(360.)),
                )
                .sidebar(sidebar_col.clone())
                .detail(detail_col.clone())
                .on_column_visibility_change(move |next: &ColumnVisibility| {
                    visibility.set(*next);
                });
            if triple.get() {
                split = split.content(content_col.clone());
            }
            split.into_element()
        })))
}
