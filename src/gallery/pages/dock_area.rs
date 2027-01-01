//! DockArea 示例页面：
//! - 模拟 VS Code / Robin Notes 桌面端与 iPad 端自由拖拽工作台；
//! - 支持左右/底部停靠区显隐、中央区多标签分屏拖拽拆合、布局锁定、紧凑抽屉模式预览、动态新增面板与 JSON 状态序列化。

use crate::{
    gallery::{note, page_bg, row, safe_horizontal},
    theme::theme,
    ui::{
        self, DockArea, DockAreaApi, DockAreaLayout, DockInfo, DockLayout, DockPanel,
        DockPanelOptions, DockPlacement, DockRegion, DockTab, PanelKeys, SafeAreaEdges,
    },
};
use nsh_core::prelude::*;

fn panel_title(id: &str) -> String {
    match id {
        "files" => "文件目录".to_owned(),
        "search" => "全局搜索".to_owned(),
        "architecture" => "架构设计.md".to_owned(),
        "readme" => "README.md".to_owned(),
        "preview" => "实时预览".to_owned(),
        "outline" => "文档大纲".to_owned(),
        "output" => "构建输出".to_owned(),
        other => other.to_owned(),
    }
}

fn initial_layout() -> DockAreaLayout {
    let center = DockLayout::h_split()
        .child(
            DockLayout::tabs().panel("architecture").panel("readme"),
            None,
        )
        .child(DockLayout::tabs().panel("preview"), None);
    let mut left = DockRegion::new(DockLayout::tabs().panel("files").panel("search"));
    left.size = Some(px(200.));
    left.open = Some(true);
    let mut right = DockRegion::new(DockLayout::tabs().panel("outline"));
    right.size = Some(px(190.));
    right.open = Some(false);
    let mut bottom = DockRegion::new(DockLayout::tabs().panel("output"));
    bottom.size = Some(px(140.));
    bottom.open = Some(false);
    DockAreaLayout::new(center)
        .with_dock(DockPlacement::Left, left)
        .with_dock(DockPlacement::Right, right)
        .with_dock(DockPlacement::Bottom, bottom)
}

pub fn render() -> impl IntoElement {
    let dock_ref = component_ref::<DockArea>();
    let layout = signal(initial_layout());
    let locked = signal(false);
    let compact_mode = signal(SharedString::from("auto"));
    let safe_mode = signal(SharedString::from("inner"));
    let left_open = signal(true);
    let right_open = signal(false);
    let bottom_open = signal(false);
    let next_note = signal(1_u32);
    let last_event =
        signal("拖拽标签可跨组合并或拖到边缘拆屏，iPad 触摸长按标签即可拖动".to_owned());

    let panel_options = vec![
        DockPanelOptions::new("files"),
        DockPanelOptions::new("search"),
        DockPanelOptions::new("architecture"),
        DockPanelOptions::new("readme"),
        DockPanelOptions::new("preview"),
        DockPanelOptions::new("outline"),
        DockPanelOptions::new("output"),
    ];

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
                            ui::button()
                                .variant(move || {
                                    if left_open.get() {
                                        ui::ButtonVariant::Default
                                    } else {
                                        ui::ButtonVariant::Outline
                                    }
                                })
                                .size(ui::Size::Sm)
                                .on_press(move |_: &_| {
                                    if let Some(api) = dock_ref.api::<DockAreaApi>() {
                                        api.toggle_dock(DockPlacement::Left);
                                    }
                                })
                                .child("左栏"),
                        )
                        .child(
                            ui::button()
                                .variant(move || {
                                    if right_open.get() {
                                        ui::ButtonVariant::Default
                                    } else {
                                        ui::ButtonVariant::Outline
                                    }
                                })
                                .size(ui::Size::Sm)
                                .on_press(move |_: &_| {
                                    if let Some(api) = dock_ref.api::<DockAreaApi>() {
                                        api.toggle_dock(DockPlacement::Right);
                                    }
                                })
                                .child("右栏"),
                        )
                        .child(
                            ui::button()
                                .variant(move || {
                                    if bottom_open.get() {
                                        ui::ButtonVariant::Default
                                    } else {
                                        ui::ButtonVariant::Outline
                                    }
                                })
                                .size(ui::Size::Sm)
                                .on_press(move |_: &_| {
                                    if let Some(api) = dock_ref.api::<DockAreaApi>() {
                                        api.toggle_dock(DockPlacement::Bottom);
                                    }
                                })
                                .child("底栏"),
                        )
                        .child(
                            ui::button()
                                .variant(ui::ButtonVariant::Secondary)
                                .size(ui::Size::Sm)
                                .on_press(move |_: &_| {
                                    let n = next_note.get_untracked();
                                    next_note.set(n + 1);
                                    let id = format!("新建笔记-{n}.md");
                                    if let Some(api) = dock_ref.api::<DockAreaApi>() {
                                        api.add_panel(id.clone().into(), None, None);
                                    }
                                    last_event.set(format!("已新增面板：{id}"));
                                })
                                .child("新增笔记"),
                        )
                        .child(
                            ui::button()
                                .variant(move || {
                                    if locked.get() {
                                        ui::ButtonVariant::Destructive
                                    } else {
                                        ui::ButtonVariant::Outline
                                    }
                                })
                                .size(ui::Size::Sm)
                                .on_press(move |_: &_| locked.update(|v| *v = !*v))
                                .child(text(move || {
                                    if locked.get() {
                                        "已锁定布局"
                                    } else {
                                        "锁定布局"
                                    }
                                })),
                        )
                        .child(
                            ui::button()
                                .variant(ui::ButtonVariant::Ghost)
                                .size(ui::Size::Sm)
                                .on_press(move |_: &_| {
                                    layout.set(initial_layout());
                                    left_open.set(true);
                                    right_open.set(false);
                                    bottom_open.set(false);
                                    last_event.set("已重置默认工作台布局".to_owned());
                                })
                                .child("重置布局"),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            ui::tabs()
                                .value(move || Some(compact_mode.get()))
                                .on_change(move |v: &SharedString| compact_mode.set(v.clone()))
                                .child(
                                    ui::tabs_list()
                                        .size(ui::Size::Sm)
                                        .accessibility_label("呈现形态")
                                        .child(ui::tabs_trigger().value("auto").child("自适应"))
                                        .child(ui::tabs_trigger().value("full").child("多栏展开"))
                                        .child(
                                            ui::tabs_trigger().value("compact").child("紧凑抽屉"),
                                        ),
                                ),
                        )
                        .child(
                            ui::tabs()
                                .value(move || Some(safe_mode.get()))
                                .on_change(move |v: &SharedString| safe_mode.set(v.clone()))
                                .child(
                                    ui::tabs_list()
                                        .size(ui::Size::Sm)
                                        .accessibility_label("安全区策略")
                                        .child(ui::tabs_trigger().value("inner").child("侧栏内避让"))
                                        .child(ui::tabs_trigger().value("outer").child("整体避让"))
                                        .child(ui::tabs_trigger().value("none").child("不避让")),
                                ),
                        )
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(note(move || last_event.get()))
                                .child(note(move || {
                                    let state = layout.with(|l| l.to_state(&PanelKeys));
                                    let bytes = serde_json::to_string(&state)
                                        .map(|s| s.len())
                                        .unwrap_or(0);
                                    format!("序列化状态 {bytes} B")
                                })),
                        ),
                ),
                    ),
                ),
        )
        .child(
            ui::safe_area_box()
                .fill(true)
                .edges(move || {
                    if safe_mode.get().as_ref() == "outer" {
                        SafeAreaEdges::HORIZONTAL.with_bottom(true)
                    } else {
                        SafeAreaEdges::NONE
                    }
                })
                .child(
                    ui::dock_area()
                    .component_ref(&dock_ref)
                    .layout(move || Some(layout.get()))
                    .locked(locked)
                    .compact(move || match compact_mode.get().as_ref() {
                        "full" => Some(false),
                        "compact" => Some(true),
                        _ => None,
                    })
                    .panels(panel_options)
                    .render_panel(move |panel: &DockPanel| {
                        let id = panel.id.as_str().to_owned();
                        let panel_id = id.clone();
                        let title = panel_title(&id);
                        let body = match id.as_str() {
                            "files" => {
                                "左侧停靠面板：可拖动「文件目录」标签到右侧栏或底部停靠区，也可拖回主区域。"
                            }
                            "search" => "全局搜索面板：跨工作区实时检索笔记正文与标签。",
                            "architecture" => {
                                "# 架构设计\n\nDockArea 使用纯树形布局数据（DockAreaLayout），拖拽搬动面板时组件状态不重建。"
                            }
                            "readme" => {
                                "# Robin Notes\n\n跨平台 Markdown 笔记，桌面与 iPad 端支持自由拖拽分屏工作台。"
                            }
                            "preview" => {
                                "实时预览面板：尝试把此标签拖到左侧编辑器标签栏合并，或拖到底部边缘上下分屏。"
                            }
                            "outline" => "1. 项目结构\n2. 布局树模型\n3. 持久化恢复",
                            "output" => "[03:50] cargo test --workspace: ok\n[03:51] 布局状态已就绪",
                            _ => "动态新增的笔记面板：可自由拖拽到任意分屏或关闭。",
                        };
                        view()
                            .flex_1()
                            .bg(|| theme().background)
                            .child(
                                ui::safe_area_box()
                                    .fill(true)
                                    .edges(move || {
                                        if safe_mode.get().as_ref() != "inner" {
                                            return SafeAreaEdges::NONE;
                                        }
                                        let placement =
                                            layout.with(|l| ui::dock_panel_placement(l, &panel_id));
                                        ui::dock_placement_safe_edges(placement)
                                    })
                                    .child(
                                        view()
                                            .flex_1()
                                            .p_3()
                                            .gap_2()
                                            .child(
                                                text(title)
                                                    .text_size(px(14.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(|| theme().foreground),
                                            )
                                            .child(
                                                text(body)
                                                    .text_size(px(13.))
                                                    .text_color(|| theme().muted_foreground),
                                            ),
                                    ),
                            )
                    })
                    .render_tab_bar_prefix(move |tab: &DockTab| {
                        let panel_id = tab.panel.as_str().to_owned();
                        ui::safe_area_box().edges(move || {
                            if safe_mode.get().as_ref() != "inner" {
                                return SafeAreaEdges::NONE;
                            }
                            let placement =
                                layout.with(|l| ui::dock_panel_placement(l, &panel_id));
                            if placement == DockPlacement::Left {
                                SafeAreaEdges::LEFT
                            } else {
                                SafeAreaEdges::NONE
                            }
                        })
                    })
                    .render_toolbar(move |tab: &DockTab| {
                        let panel_id = tab.panel.as_str().to_owned();
                        ui::safe_area_box().edges(move || {
                            if safe_mode.get().as_ref() != "inner" {
                                return SafeAreaEdges::NONE;
                            }
                            let placement =
                                layout.with(|l| ui::dock_panel_placement(l, &panel_id));
                            if placement == DockPlacement::Right {
                                SafeAreaEdges::RIGHT
                            } else {
                                SafeAreaEdges::NONE
                            }
                        })
                    })
                    .render_tab(move |tab: &DockTab| {
                        let label = panel_title(tab.panel.as_str());
                        let closable = tab.closable;
                        let active = tab.active;
                        let panel_id = tab.panel.clone();
                        view()
                            .flex_row()
                            .items_center()
                            .gap_1()
                            .child(
                                text(label)
                                    .text_size(px(12.))
                                    .font_weight(if active {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .text_color(move || {
                                        if active {
                                            theme().foreground
                                        } else {
                                            theme().muted_foreground
                                        }
                                    }),
                            )
                            .when(closable, |v| {
                                v.child(
                                    view()
                                        .size(px(16.))
                                        .rounded_full()
                                        .items_center()
                                        .justify_center()
                                        .cursor(Cursor::Pointer)
                                        .on_press(move || {
                                            if let Some(api) = dock_ref.api::<DockAreaApi>() {
                                                api.close_panel(panel_id.clone());
                                            }
                                        })
                                        .child(
                                            nsh_ui::icon()
                                                .name(nsh_ui::IconName::X)
                                                .w(px(11.))
                                                .h(px(11.))
                                                .text_color(|| theme().muted_foreground),
                                        ),
                                )
                            })
                    })
                    .render_dock(move |info: &DockInfo| {
                        let placement = info.placement;
                        let name = match placement {
                            DockPlacement::Left => "左侧停靠区",
                            DockPlacement::Right => "右侧停靠区",
                            DockPlacement::Bottom => "底部面板",
                            DockPlacement::Center => "主工作区",
                        };
                        view()
                            .border_b_1()
                            .border_color(|| theme().border)
                            .bg(|| theme().sidebar)
                            .child(
                                ui::safe_area_box()
                                    .edges(move || {
                                        if safe_mode.get().as_ref() == "inner" {
                                            ui::dock_placement_safe_edges(placement)
                                        } else {
                                            SafeAreaEdges::NONE
                                        }
                                    })
                                    .child(
                                        view().px_2().py(px(4.)).child(
                                            text(name)
                                                .text_size(px(11.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(|| theme().muted_foreground),
                                        ),
                                    ),
                            )
                    })
                    .render_empty(|_: &DockPlacement| {
                        view()
                            .flex_1()
                            .items_center()
                            .justify_center()
                            .p_4()
                            .child(note(
                                "所有主工作区标签已关闭，点击上方「新增笔记」或「重置布局」恢复。",
                            ))
                    })
                    .on_layout_change(move |next: &DockAreaLayout| {
                        layout.set(next.clone());
                    })
                    .on_dock_open_change(move |ev: &ui::DockAreaEvent| {
                        let ui::DockAreaEvent::DockOpenChange(placement, open) = ev else {
                            return;
                        };
                        match placement {
                            DockPlacement::Left => left_open.set(*open),
                            DockPlacement::Right => right_open.set(*open),
                            DockPlacement::Bottom => bottom_open.set(*open),
                            DockPlacement::Center => {}
                        }
                        last_event.set(format!(
                            "{:?} 停靠区{}",
                            placement,
                            if *open { "已打开" } else { "已收起" }
                        ));
                    })
                    .on_panel_remove(move |panel: &ui::PanelId| {
                        last_event.set(format!("已关闭面板：{}", panel_title(panel.as_str())));
                    }),
            ),
        )
}

/// 嵌入在「组件总览」中的内联预览（不挂载全屏 `DockArea`，避免其标签栏初始化 `reveal()` 带动外层总览页滚动）。
pub fn render_inline() -> impl IntoElement {
    let show_left = signal(true);
    let show_right = signal(false);
    let show_bottom = signal(false);

    crate::gallery::section_desc(
        "DockArea 自由停靠工作台",
        "支持左/右/底停靠区、中央区多标签分屏拖拽拆合与 JSON 状态持久化；完整拖拽工作台请前往「组件示例 → DockArea」。",
    )
    .child(
        ui::card_content()
            .gap_3()
            .child(
                row()
                    .child(
                        ui::button()
                            .variant(move || {
                                if show_left.get() {
                                    ui::ButtonVariant::Default
                                } else {
                                    ui::ButtonVariant::Outline
                                }
                            })
                            .size(ui::Size::Sm)
                            .on_press(move |_: &_| show_left.update(|v| *v = !*v))
                            .child("左栏"),
                    )
                    .child(
                        ui::button()
                            .variant(move || {
                                if show_right.get() {
                                    ui::ButtonVariant::Default
                                } else {
                                    ui::ButtonVariant::Outline
                                }
                            })
                            .size(ui::Size::Sm)
                            .on_press(move |_: &_| show_right.update(|v| *v = !*v))
                            .child("右栏"),
                    )
                    .child(
                        ui::button()
                            .variant(move || {
                                if show_bottom.get() {
                                    ui::ButtonVariant::Default
                                } else {
                                    ui::ButtonVariant::Outline
                                }
                            })
                            .size(ui::Size::Sm)
                            .on_press(move |_: &_| show_bottom.update(|v| *v = !*v))
                            .child("底栏"),
                    ),
            )
            .child(
                view()
                    .h(px(140.))
                    .rounded(px(10.))
                    .overflow_hidden()
                    .border_1()
                    .border_color(|| theme().border)
                    .bg(|| theme().background)
                    .child(
                        view()
                            .flex_1()
                            .flex_row()
                            .child(when(show_left, || {
                                view()
                                    .w(px(84.))
                                    .p_2()
                                    .bg(|| theme().sidebar)
                                    .border_r_1()
                                    .border_color(|| theme().border)
                                    .child(note("文件目录"))
                            }))
                            .child(
                                view()
                                    .flex_1()
                                    .p_2()
                                    .gap_1()
                                    .child(
                                        text("架构设计.md | 实时预览")
                                            .text_size(px(12.))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(note("中央区自由分屏与拖拽标签组")),
                            )
                            .child(when(show_right, || {
                                view()
                                    .w(px(76.))
                                    .p_2()
                                    .bg(|| theme().sidebar)
                                    .border_l_1()
                                    .border_color(|| theme().border)
                                    .child(note("文档大纲"))
                            })),
                    )
                    .child(when(show_bottom, || {
                        view()
                            .h(px(36.))
                            .px_2()
                            .justify_center()
                            .bg(|| theme().sidebar)
                            .border_t_1()
                            .border_color(|| theme().border)
                            .child(note("底部停靠区 · 构建输出"))
                    })),
            ),
    )
}
