//! SearchField 与 SearchBar 示例页面：
//! - 展示对标 iOS 原生搜索交互的 `ui::search_bar` 四种摆放形态（内联 / 顶部折叠 / 顶部悬浮 / 底部悬浮键盘避让）；
//! - 保留基础 `ui::search_field`（`nsh-ui::InputGroup` 预设）对照演示。

use crate::gallery::{note, page_bg, safe_horizontal, section, section_desc};
use crate::{
    theme::theme,
    ui::{self, SearchBarPlacement},
};
use nsh_core::prelude::*;

const SAMPLE_NOTES: &[(&str, &str)] = &[
    ("架构设计.md", "跨平台 NSH 组件边界与状态流"),
    ("iOS 验收记录.md", "Liquid Glass、大标题折叠与 Sheet 多档"),
    ("Android 适配清单.md", "Material 3 顶栏、菜单水波纹与返回键"),
    ("搜索与替换方案.md", "正则匹配、大小写与批量替换确认"),
    ("周报模板.md", "本周进展、下周计划与阻塞项"),
    ("工作区同步说明.md", "本地托管目录、外部目录与扫描登记"),
    (
        "编辑器渲染管线.md",
        "Markdown 语法高亮、图片预览与选区工具栏",
    ),
    ("快捷指令与菜单栏.md", "桌面端 MenuBar 与全局快捷键映射"),
    (
        "主题色与圆角规范.md",
        "Accent 语义色、暗色画布对比度与无障碍",
    ),
    ("历史快照与回滚.md", "增量快照存储、冲突检测与恢复流程"),
    (
        "多端构建脚本手册.md",
        "macOS / Windows / Linux / iOS / Android 打包",
    ),
    ("性能压测报告.md", "万篇笔记检索延迟与首屏启动耗时"),
];

pub fn render() -> impl IntoElement {
    let query = signal(String::new());
    let legacy_query = signal(String::new());
    let legacy_submitted = signal("尚未提交".to_owned());
    let legacy_cleared = signal(0u32);
    let mode = signal(SharedString::from("inline"));
    let show_cancel_on_focus = signal(true);
    let dismiss_on_outside_tap = signal(true);
    let submitted = signal("尚未提交".to_owned());
    let cancel_count = signal(0u32);
    let clear_count = signal(0u32);
    let collapsible = ui::collapsible_search_scroll();
    let top_spacer = collapsible.top_spacer();
    let collapsible_effect = collapsible.clone();
    effect(move || {
        collapsible_effect.set_active(mode.get().as_ref() == "collapsible");
    });
    let collapsible_dismiss = collapsible.clone();
    effect(move || {
        collapsible_dismiss.set_dismiss_on_outside_tap(dismiss_on_outside_tap.get());
    });

    let filter_cards = dynamic(move || {
        let kw = query.get().trim().to_lowercase();
        let mut list = view().gap_2();
        let mut matched = 0usize;
        for &(title, desc) in SAMPLE_NOTES {
            if !kw.is_empty()
                && !title.to_lowercase().contains(&kw)
                && !desc.to_lowercase().contains(&kw)
            {
                continue;
            }
            matched += 1;
            list = list.child(
                view()
                    .p_3()
                    .rounded(px(12.))
                    .bg(|| theme().card)
                    .border_1()
                    .border_color(|| theme().border.opacity(0.6))
                    .gap(px(2.))
                    .child(
                        text(title)
                            .font_weight(FontWeight::MEDIUM)
                            .text_size(px(15.)),
                    )
                    .child(
                        text(desc)
                            .text_size(px(12.))
                            .text_color(|| theme().muted_foreground),
                    ),
            );
        }
        if matched == 0 {
            list = list.child(note("未找到匹配的示例条目"));
        }
        list.into_element()
    });

    view()
        .relative()
        .flex_1()
        .bg(page_bg)
        .child(
            collapsible.bind_scroll(ui::page_scroll(scroll())).flex_1().child(
                safe_horizontal().padding(px(16.)).bottom_safe(true).child(
                    view()
                        .pt(move || match mode.get().as_ref() {
                            "top" => px(72.),
                            "collapsible" => top_spacer + px(12.),
                            _ => px(16.),
                        })
                        .pb(px(120.))
                        .gap_4()
                    .child(
                        section_desc(
                            "SearchBar 摆放模式",
                            "对标 iOS 原生搜索交互的圆角胶囊搜索栏：支持内联、顶部折叠（上滑等比收窄隐藏、半程吸附、下拉不动、聚焦变悬浮穿透滚动）、顶部悬浮与底部悬浮四种形态。",
                        )
                        .child(
                            ui::card_content()
                                .gap_3()
                                .child(
                                    ui::tabs()
                                        .value(move || Some(mode.get()))
                                        .on_change(move |v: &SharedString| mode.set(v.clone()))
                                        .child(
                                            ui::tabs_list()
                                                .size(ui::Size::Sm)
                                                .accessibility_label("搜索栏位置")
                                                .child(ui::tabs_trigger().value("inline").child("内联"))
                                                .child(
                                                    ui::tabs_trigger()
                                                        .value("collapsible")
                                                        .child("顶部折叠"),
                                                )
                                                .child(
                                                    ui::tabs_trigger()
                                                        .value("top")
                                                        .child("顶部悬浮"),
                                                )
                                                .child(
                                                    ui::tabs_trigger()
                                                        .value("bottom")
                                                        .child("底部悬浮"),
                                                ),
                                        ),
                                )
                                .child(
                                    view()
                                        .flex_row()
                                        .flex_wrap()
                                        .gap_2()
                                        .child(
                                            ui::button()
                                                .variant(move || {
                                                    if show_cancel_on_focus.get() {
                                                        ui::ButtonVariant::Secondary
                                                    } else {
                                                        ui::ButtonVariant::Outline
                                                    }
                                                })
                                                .size(ui::Size::Sm)
                                                .on_press(move |_: &_| {
                                                    show_cancel_on_focus.update(|v| *v = !*v);
                                                })
                                                .child(text(move || {
                                                    if show_cancel_on_focus.get() {
                                                        "聚焦时显示右侧 ×"
                                                    } else {
                                                        "聚焦时隐藏右侧 ×"
                                                    }
                                                })),
                                        )
                                        .child(
                                            ui::button()
                                                .variant(move || {
                                                    if dismiss_on_outside_tap.get() {
                                                        ui::ButtonVariant::Secondary
                                                    } else {
                                                        ui::ButtonVariant::Outline
                                                    }
                                                })
                                                .size(ui::Size::Sm)
                                                .on_press(move |_: &_| {
                                                    dismiss_on_outside_tap.update(|v| *v = !*v);
                                                })
                                                .child(text(move || {
                                                    if dismiss_on_outside_tap.get() {
                                                        "点空白收起键盘：开"
                                                    } else {
                                                        "点空白收起键盘：关"
                                                    }
                                                })),
                                        ),
                                )
                                .child(note(move || {
                                    format!(
                                        "当前输入：{} · 最近提交：{} · 清除 {} 次 · 收起 {} 次",
                                        if query.get().is_empty() {
                                            "空".to_owned()
                                        } else {
                                            query.get()
                                        },
                                        submitted.get(),
                                        clear_count.get(),
                                        cancel_count.get(),
                                    )
                                })),
                        ),
                    )
                    .child(when(
                        move || mode.get().as_ref() == "inline",
                        move || {
                            ui::search_bar(query, "搜索笔记、标签或关键词…")
                                .placement(SearchBarPlacement::Inline)
                                .show_cancel_on_focus(show_cancel_on_focus)
                                .dismiss_on_outside_tap(dismiss_on_outside_tap)
                                .on_submit(move |v| submitted.set(v))
                                .on_clear(move || clear_count.update(|n| *n += 1))
                                .on_cancel(move || cancel_count.update(|n| *n += 1))
                        },
                    ))
                    .child(section("实时筛选结果").child(ui::card_content().child(filter_cards)))
                    .child(
                        section("SearchField（基础 InputGroup 预设）").child(
                            ui::card_content()
                                .gap_3()
                                .child(note("由 `nsh-ui::InputGroup` 组合前置搜索图标与清除按钮。"))
                                .child(ui::search_field(
                                    legacy_query,
                                    "搜索组件或文章…",
                                    move |v| legacy_submitted.set(v),
                                    move || legacy_cleared.update(|n| *n += 1),
                                ))
                                .child(text(move || {
                                    format!(
                                        "当前输入：{} · 最近提交：{} · 已清除 {} 次",
                                        legacy_query.get(),
                                        legacy_submitted.get(),
                                        legacy_cleared.get()
                                    )
                                })),
                        ),
                    ),
                ),
            ),
        )
        .child(when(
            move || mode.get().as_ref() == "collapsible",
            {
                let collapsible = collapsible.clone();
                move || {
                    ui::search_bar(query, "顶部折叠搜索（聚焦自动悬浮）…")
                        .collapsible_scroll(collapsible.clone())
                        .show_cancel_on_focus(show_cancel_on_focus)
                        .dismiss_on_outside_tap(dismiss_on_outside_tap)
                        .on_submit(move |v| submitted.set(v))
                        .on_clear(move || clear_count.update(|n| *n += 1))
                        .on_cancel(move || cancel_count.update(|n| *n += 1))
                }
            },
        ))
        .child(when(
            move || mode.get().as_ref() == "top",
            move || {
                ui::search_bar(query, "顶部悬浮搜索…")
                    .placement(SearchBarPlacement::FloatingTop)
                    .show_cancel_on_focus(show_cancel_on_focus)
                    .dismiss_on_outside_tap(dismiss_on_outside_tap)
                    .on_submit(move |v| submitted.set(v))
                    .on_clear(move || clear_count.update(|n| *n += 1))
                    .on_cancel(move || cancel_count.update(|n| *n += 1))
            },
        ))
        .child(when(
            move || mode.get().as_ref() == "bottom",
            move || {
                ui::search_bar(query, "底部悬浮搜索（自动避让键盘）…")
                    .placement(SearchBarPlacement::FloatingBottom)
                    .show_cancel_on_focus(show_cancel_on_focus)
                    .dismiss_on_outside_tap(dismiss_on_outside_tap)
                    .on_submit(move |v| submitted.set(v))
                    .on_clear(move || clear_count.update(|n| *n += 1))
                    .on_cancel(move || cancel_count.update(|n| *n += 1))
            },
        ))
}

/// 嵌入在「组件总览」中的内联预览。
pub fn render_inline() -> impl IntoElement {
    let query = signal(String::new());
    let submitted = signal("尚未提交".to_owned());
    section_desc(
        "SearchBar / SearchField",
        "跨平台胶囊搜索栏与基础搜索框预设。",
    )
    .child(
        ui::card_content()
            .gap_3()
            .child(
                ui::search_bar(query, "搜索笔记内容…")
                    .placement(SearchBarPlacement::Inline)
                    .on_submit(move |v| submitted.set(v)),
            )
            .child(note(move || format!("最近提交：{}", submitted.get()))),
    )
}
