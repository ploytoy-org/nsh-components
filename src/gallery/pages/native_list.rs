use crate::gallery::{desktop_nav_header, page_bg, safe_horizontal};
use crate::theme::theme;
use crate::ui::{self, ListAction, ListModel, ListRow as Row, ListSection as Section};
use nsh_core::{
    element::{desktop::MenuItem as Menu, header::HeaderItem},
    prelude::*,
};
use ui::DropdownItem as OptionItem;
use ui::ListColorPresentation::{Auto, Popover, Sheet};

fn initial_list_model() -> ListModel {
    let mut backup = Section::new("backup", "自动备份").footer("选择一项作为备份间隔。");
    for (name, symbol) in [
        ("30 分钟", "timer"),
        ("1 小时", "clock"),
        ("4 小时", "clock.badge"),
        ("每天", "calendar"),
        ("从不", "nosign"),
    ] {
        let mut row = Row::new(name, name).symbol(symbol);
        row.checked = name == "4 小时";
        backup.rows.push(row);
    }
    let modes = ["浅色", "深色", "跟随系统"];
    let actions = &["复制标题", "共享", "删除"];
    let model = ListModel::default()
        .menu(actions)
        .section(
            Section::new("showcase", "专题演示")
                .row(
                    Row::new("cards-demo", "卡片网格")
                        .subtitle("自适应多列圆角卡片，支持编辑多选与操作菜单")
                        .symbol("square.grid.2x2")
                        .navigation()
                        .selectable(false),
                )
                .row(
                    Row::new("large-title-demo", "大标题折叠联动")
                        .subtitle("滚动折叠大标题时自动收起左上角工作区菜单")
                        .symbol("textformat.size")
                        .navigation()
                        .selectable(false),
                )
                .row(
                    Row::new("reorder-demo", "拖拽排序")
                        .subtitle("右侧排序把手、浮起卡片、边缘自动滚动与双指快速滑动")
                        .symbol("line.3.horizontal")
                        .navigation()
                        .selectable(false),
                ),
        )
        .section(
            Section::new("name", "名称")
                .row(Row::new("input", "工作区名称").input("nsh-components", false))
                .row(
                    Row::new("alias", "别名")
                        .subtitle("与上方名称双向联动")
                        .input("nsh-components", false)
                        .menu(&["恢复默认名称", "清空名称"]),
                ),
        )
        .section(
            Section::new("workspace", "工作区")
                .header_menu(
                    "排序方式",
                    &["默认顺序", "成员优先", "详情优先"],
                    "默认顺序",
                )
                .menu(&["工作区菜单"])
                .footer("打开详情后保留导航行高亮，返回时取消。")
                .row(
                    Row::new("nav", "导航")
                        .navigation()
                        .subtitle("带有 chevron 的导航行")
                        .menu(&["导航专属菜单"])
                        .symbol("slider.horizontal.3"),
                )
                .row(
                    Row::new("detail", "详情")
                        .navigation()
                        .subtitle("带有 chevron 的导航行")
                        .menu(&["详情专属菜单"])
                        .symbol("info.circle"),
                )
                .row(
                    Row::new("members", "成员")
                        .navigation()
                        .subtitle("邀请、角色与访问权限")
                        .symbol("person.2"),
                )
                .row(
                    Row::new("accent-nav", "主色值与箭头")
                        .navigation()
                        .subtitle("自定义右侧值与箭头为主题主色")
                        .value("3 项更新")
                        .value_color(ui::ListColor::Primary)
                        .chevron_color(ui::ListColor::Primary)
                        .symbol("slider.horizontal.3"),
                )
                .row(
                    Row::info("custom-colors", "自定义配色行", "高优先")
                        .subtitle("支持单独覆盖标题、副标题与值颜色")
                        .title_color(ui::ListColor::Primary)
                        .subtitle_color(ui::ListColor::Rgb(0xd97706))
                        .value_color(ui::ListColor::Rgb(0xe11d48))
                        .symbol("info.circle"),
                )
                .row(
                    Row::new("skip", "编辑时不可选择")
                        .selectable(false)
                        .subtitle("编辑模式下不显示选择标记，也不会加入已选项"),
                )
                .row(
                    Row::info("readonly-info", "纯展示行", "只读")
                        .subtitle("无点击事件，不显示悬停与按压高亮")
                        .symbol("info.circle"),
                )
                .row(
                    Row::new("off", "始终禁用")
                        .disabled(true)
                        .subtitle("普通和编辑模式均禁用整行"),
                ),
        )
        .section(
            Section::new("appearance", "外观与同步")
                .header_menu("取色方式", &["自动", "Sheet", "浮窗"], "自动")
                .footer("点击强调色行弹出 ColorPicker，支持色区、色相、Hex 与预设色板。")
                .row(
                    Row::new("accent", "强调色")
                        .symbol("paintpalette")
                        .color(0x2563eb),
                )
                .row(
                    Row::new("theme", "主题模式")
                        .picker(&modes, "跟随系统")
                        .menu(actions),
                )
                .row(
                    Row::new("favorites", "最爱的歌曲")
                        .subtitle("48 首歌")
                        .glyph("♥\u{fe0e}", 0xf43f69)
                        .trailing_menu("⋯", &["播放全部", "分享歌单", "编辑歌单"]),
                )
                .row(Row::new("auto", "自动同步").switch(true))
                .row(
                    Row::new("frequency", "同步频率")
                        .wheel(&["每 15 分钟", "每小时", "每天"], "每天")
                        .menu(actions),
                )
                .row(
                    Row::new("sync", "同步操作")
                        .dropdown(&["立即同步", "查看同步记录"])
                        .value("更多")
                        .menu(actions),
                ),
        )
        .section(
            Section::new("note", "备注").row(
                Row::new("note", "工作区备注")
                    .input("", true)
                    .input_align(ui::ListInputAlign::Leading)
                    .menu(actions),
            ),
        )
        .section(backup)
        .section(
            Section::new("buttons", "按钮")
                .row(Row::new("save", "保存设置").button())
                .row(Row::new("restore", "恢复默认设置").button_leading()),
        )
        .section(Section::new("single", "动态行").row(Row::new("single", "仅一个 Item")));
    #[cfg(target_os = "android")]
    let model = {
        let mut model = model;
        let section = model
            .sections
            .iter_mut()
            .find(|s| s.id == "appearance")
            .unwrap();
        section.rows.push(
            Row::new("dialog", "单选对话框")
                .dialog_picker(&["蓝色", "绿色", "粉色"], "蓝色")
                .dialog_title(false)
                .swatch("蓝色", 0x2563eb)
                .swatch("绿色", 0x16a34a)
                .swatch("粉色", 0xec4899)
                .menu(actions),
        );
        model
    };
    model
}

fn selectable_rows(model: &ListModel) -> impl Iterator<Item = &Row> {
    model
        .sections
        .iter()
        .flat_map(|s| &s.rows)
        .filter(|r| r.selectable && !r.disabled)
}

pub fn render() -> impl IntoElement {
    let root = nsh_base::nav_page().key("list").header_visible(false);
    nsh_base::nav_stack().flex_1().children(screens(root))
}

pub(in crate::gallery) fn screens(root: nsh_core::element::NavPage) -> Vec<AnyElement> {
    let model = signal(initial_list_model());
    let basic = signal(!cfg!(target_os = "ios"));
    let native_override = signal(None::<bool>);
    let flush_right = signal(false);
    let reject = signal(false);
    let feedback = signal(true);
    let delays = signal(true);
    let refresh_count = signal(0u32);
    let last = signal(String::new());
    let large_title_collapsed = signal(false);
    let large_title_platforms = signal(ui::LargeTitleCollapsePlatforms::default());
    let large_title_workspace = signal(String::from("My Notes"));
    let large_title_note = signal(None::<String>);
    let large_title_notes_model = signal(initial_large_title_notes_model());
    let cards_model = signal(initial_cards_model());
    let cards_layout = signal(ui::ListCardLayout::default());
    let cards_last = signal(String::new());
    let cards_seq = signal(7u32);
    let reorder_model = signal(initial_reorder_model());
    let reorder_basic = signal(!cfg!(target_os = "ios"));
    let reorder_last = signal(String::new());

    let handle = move |id: &str, a: ListAction| {
        model.update(|m| {
            let title = m.row_mut(id).map(|r| r.title.clone()).unwrap_or_default();
            match a {
                ListAction::HeaderMenu(order) => {
                    let Some(section) = m.sections.iter_mut().find(|s| s.id == id) else {
                        return;
                    };
                    let Some(menu) = &mut section.header_menu else {
                        return;
                    };
                    if id == "appearance" {
                        m.color_presentation = match order.as_str() {
                            "Sheet" => Sheet,
                            "浮窗" => Popover,
                            _ => Auto,
                        };
                        menu.selected = order;
                        return;
                    }
                    let priority = match order.as_str() {
                        "成员优先" => ["members", "nav", "detail"],
                        "详情优先" => ["detail", "nav", "members"],
                        _ => ["nav", "detail", "members"],
                    };
                    section.rows.sort_by_key(|r| {
                        priority
                            .iter()
                            .position(|&key| key == r.id)
                            .unwrap_or(priority.len())
                    });
                    last.set(format!("工作区 · {order}"));
                    menu.selected = order;
                }
                ListAction::Open => {
                    if reject.get() {
                        last.set("已拒绝导航".into());
                    } else {
                        last.set(format!("打开{title}"));
                        m.opened = Some(id.into());
                    }
                }
                ListAction::Select(v) => {
                    last.set(format!("{}{title}", if v { "选中" } else { "取消选中" }));
                    if v {
                        m.selected.insert(id.into());
                    } else {
                        m.selected.remove(id);
                    }
                }
                ListAction::Press => {
                    last.set(format!("点击{title}"));
                    if let Some(s) = m
                        .sections
                        .iter_mut()
                        .find(|s| s.id == "backup" && s.rows.iter().any(|r| r.id == id))
                    {
                        for r in &mut s.rows {
                            r.checked = r.id == id;
                        }
                    }
                }
                ListAction::Menu(v) if id == "alias" => {
                    let name = if v == "恢复默认名称" {
                        "nsh-components"
                    } else {
                        ""
                    };
                    for key in ["input", "alias"] {
                        if let Some(r) = m.row_mut(key) {
                            r.value = name.into();
                        }
                    }
                    last.set(format!("{title} · {v}"));
                }
                ListAction::Menu(v) | ListAction::Dropdown(v) => last.set(format!("{title} · {v}")),
                ListAction::Switch(v) => {
                    last.set(format!("{title} · {}", if v { "开启" } else { "关闭" }));
                    if let Some(r) = m.row_mut(id) {
                        r.kind = ui::ListKind::Switch(v);
                    }
                }
                ListAction::Color(hex) => {
                    let rgb24 = hex & 0xffffff;
                    let formatted = format!("#{rgb24:06x}");
                    last.set(format!("{title} · {formatted}"));
                    if let Some(r) = m.row_mut(id) {
                        r.kind = ui::ListKind::Color(rgb24);
                        r.value = formatted;
                    }
                }
                ListAction::Input(v) => {
                    last.set(format!("已更新{title}"));
                    if id == "note" {
                        if let Some(r) = m.row_mut(id) {
                            r.value = v;
                        }
                    } else {
                        for k in ["input", "alias"] {
                            if let Some(r) = m.row_mut(k) {
                                r.value = v.clone();
                            }
                        }
                    }
                }
                ListAction::Choose(v) => {
                    last.set(v.clone());
                    if let Some(r) = m.row_mut(id) {
                        r.value = v;
                    }
                }
                ListAction::Reorder { section, from, to } => {
                    if m.reorder_row(&section, from, to) {
                        last.set(format!("{title}：第 {} 位 → 第 {} 位", from + 1, to + 1));
                    }
                }
            }
        });
    };

    let editing = computed(move || model.with(|m| m.editing));
    let settings = move || {
        model.with(|m| {
            let mut layout = vec![OptionItem::new("plain", "通栏").checked(m.plain)];
            let mut interaction = Vec::new();
            if basic.get() {
                layout.push(OptionItem::new("flush", "分割线右侧贴边").checked(flush_right.get()));
                layout.push(OptionItem::new("square", "方形标记").checked(m.square_selection));
                if cfg!(any(
                    target_os = "ios",
                    target_os = "android",
                    target_os = "macos",
                    target_os = "windows"
                )) {
                    let enabled = native_override.get().unwrap_or_else(ui::prefer_native_menu);
                    interaction.push(OptionItem::new("native", "优先原生控件").checked(enabled));
                }
            }
            interaction.push(OptionItem::new("haptics", "行震动").checked(feedback.get()));
            if cfg!(target_os = "ios") {
                interaction.push(OptionItem::new("delays", "延迟触摸反馈").checked(delays.get()));
            }
            vec![
                OptionItem::section("显示", layout),
                OptionItem::section("交互", interaction),
                OptionItem::section(
                    "限制",
                    [
                        OptionItem::new("reject", "拒绝导航").checked(reject.get()),
                        OptionItem::new("disabled", "禁用列表").checked(m.disabled),
                    ],
                ),
            ]
        })
    };
    let toggle = move |id: &SharedString| match id.as_str() {
        "plain" => model.update(|m| m.plain = !m.plain),
        "flush" => flush_right.update(|v| *v = !*v),
        "square" => model.update(|m| m.square_selection = !m.square_selection),
        "native" => {
            let current = native_override
                .get_untracked()
                .unwrap_or_else(ui::prefer_native_menu);
            native_override.set(Some(!current));
        }
        "haptics" => model.update(|m| {
            feedback.update(|v| *v = !*v);
            for row in m.sections.iter_mut().flat_map(|s| &mut s.rows) {
                if matches!(row.kind, ui::ListKind::Switch(_)) {
                    row.switch_haptics = feedback.get_untracked();
                }
            }
        }),
        "delays" => delays.update(|v| *v = !*v),
        "reject" => reject.update(|v| *v = !*v),
        "disabled" => model.update(|m| m.disabled = !m.disabled),
        _ => {}
    };
    let options = ui::dropdown()
        .label("选项")
        .native_trigger(true)
        .items(settings)
        .on_select(toggle);
    let has_added = computed(move || {
        model.with(|m| {
            m.sections
                .iter()
                .flat_map(|s| &s.rows)
                .any(|r| r.id == "added")
        })
    });
    let modify_last = dynamic(move || {
        ui::system_controls::list_button(
            if has_added.get() {
                "删除末行"
            } else {
                "添加末行"
            },
            ui::SystemButtonStyle::Standard,
            false,
            (96., 36.),
            move || {
                model.update(|m| {
                    if let Some(section) = m.sections.iter_mut().find(|s| s.id == "single") {
                        if let Some(index) = section.rows.iter().position(|r| r.id == "added") {
                            section.rows.remove(index);
                            m.selected.remove("added");
                            last.set("已删除末行".into());
                        } else {
                            section.rows.push(Row::new("added", "新增行").navigation());
                            last.set("已添加末行".into());
                        }
                    }
                })
            },
        )
    });

    let controls = view().bg(|| theme().background).child(
        safe_horizontal().padding(px(16.)).child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .py_2()
                .child(dynamic(move || {
                    if editing.get() {
                        let (all, disabled) = model.with(|m| {
                            let mut rows = selectable_rows(m).peekable();
                            let empty = rows.peek().is_none();
                            (
                                !empty && rows.all(|r| m.selected.contains(&r.id)),
                                m.disabled || empty,
                            )
                        });
                        return ui::system_controls::list_button(
                            if all { "取消全选" } else { "全选" },
                            ui::SystemButtonStyle::Standard,
                            disabled,
                            (100., 36.),
                            move || {
                                model.update(|m| {
                                    if !m.editing || m.disabled {
                                        return;
                                    }
                                    if all {
                                        m.selected.clear();
                                    } else {
                                        m.selected =
                                            selectable_rows(m).map(|r| r.id.clone()).collect();
                                    }
                                    last.set(if all { "已取消全选" } else { "已全选" }.into());
                                })
                            },
                        )
                        .into_element();
                    }
                    view()
                        .when(cfg!(target_os = "ios"), |v| {
                            v.child(
                                ui::tabs()
                                    .value(move || {
                                        Some(if basic.get() { "basic" } else { "ios" }.into())
                                    })
                                    .on_change(move |mode: &SharedString| {
                                        basic.set(mode.as_str() == "basic")
                                    })
                                    .child(
                                        ui::tabs_list()
                                            .size(ui::Size::Sm)
                                            .accessibility_label("列表实现")
                                            .child(ui::tabs_trigger().value("ios").child("原生"))
                                            .child(
                                                ui::tabs_trigger().value("basic").child("Basic"),
                                            ),
                                    ),
                            )
                        })
                        .when(!cfg!(target_os = "ios"), |v| {
                            v.child(crate::gallery::note("Basic 列表"))
                        })
                        .into_element()
                }))
                .child(view().flex_1())
                .child(dynamic(move || {
                    ui::system_controls::list_button(
                        if editing.get() { "完成" } else { "编辑" },
                        ui::SystemButtonStyle::Standard,
                        false,
                        (64., 36.),
                        move || {
                            model.update(|m| {
                                m.editing = !m.editing;
                                m.selected.clear();
                            })
                        },
                    )
                }))
                .child(options),
        ),
    );

    let status = view()
        .bg(|| theme().background)
        .border_t_1()
        .border_color(|| theme().border)
        .child(
            safe_horizontal().padding(px(16.)).bottom_safe(true).child(
                view()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .py_2()
                    .child(ui::badge().variant(ui::BadgeVariant::Secondary).child(text(
                        move || {
                            model.with(|m| {
                                if m.disabled {
                                    "已禁用".to_owned()
                                } else if m.editing {
                                    format!("已选 {} 项", m.selected.len())
                                } else if reject.get() {
                                    "拒绝导航".to_owned()
                                } else if m.plain {
                                    "通栏".to_owned()
                                } else {
                                    "圆角分组".to_owned()
                                }
                            })
                        },
                    )))
                    .child(
                        text(move || {
                            last.with(|value| {
                                if value.is_empty() {
                                    "下拉刷新，长按行打开菜单".to_owned()
                                } else {
                                    format!("最近动作：{value}")
                                }
                            })
                        })
                        .flex_1()
                        .min_w(px(0.))
                        .truncate()
                        .text_size(px(12.))
                        .text_color(|| theme().muted_foreground),
                    )
                    .child(modify_last),
            ),
        );

    let close = move || {
        model.update(|m| m.opened = None);
        large_title_collapsed.set(false);
        large_title_note.set(None);
        large_title_notes_model.update(|m| m.opened = None);
    };
    let close_large_note = move || {
        large_title_notes_model.update(|m| m.opened = None);
        large_title_note.set(None);
    };
    let list = view()
        .flex_1()
        .bg(page_bg)
        .child(controls)
        .child(dynamic(move || {
            let mut options = ui::NativeListOptions::default()
                .tint_header()
                .demo_feedback(feedback)
                .separator_inset_right(move || px(if flush_right.get() { 0. } else { 16. }))
                .delays_content_touches(delays)
                .on_exit_edit(move || {
                    model.update(|m| {
                        m.editing = false;
                        m.selected.clear();
                    });
                    last.set("返回键退出编辑".into());
                })
                .on_refresh(move || async move {
                    last.set("正在刷新…".into());
                    timer(std::time::Duration::from_millis(1200)).await;
                    refresh_count.update(|n| *n += 1);
                    last.set(format!("已刷新 {} 次", refresh_count.get_untracked()));
                });
            if let Some(prefer) = native_override.get() {
                options = options.native_controls(prefer);
            }
            ui::native_list_with_options(model, basic.get(), options, handle)
        }))
        .child(status);

    let details = when(
        move || model.with(|m| m.opened.is_some()),
        move || {
            let (id, name) = model.with_untracked(|m| {
                let name = m
                    .sections
                    .iter()
                    .flat_map(|s| &s.rows)
                    .find(|r| r.id == "input" && !r.value.is_empty())
                    .map(|r| r.value.clone())
                    .unwrap_or_else(|| "未命名工作区".into());
                (m.opened.clone().unwrap_or_default(), name)
            });
            if id == "cards-demo" {
                return cards_demo_page(cards_model, cards_layout, cards_last, cards_seq, close);
            }
            if id == "large-title-demo" {
                return large_title_demo_page(
                    large_title_workspace,
                    large_title_collapsed,
                    large_title_platforms,
                    large_title_notes_model,
                    large_title_note,
                    close,
                );
            }
            if id == "reorder-demo" {
                return reorder_demo_page(reorder_model, reorder_basic, reorder_last, close);
            }
            let title = match id.as_str() {
                "members" => "工作区成员",
                "added" => "新增行",
                _ => "工作区详情",
            };
            crate::gallery::Header::Inline
                .page()
                .key(format!("native-list-{id}"))
                .title(title)
                .on_dismiss(close)
                .child(ui::sheet_page_back().on_back(close))
                .header(desktop_nav_header(title, Some(close), None))
                .child(crate::gallery::detail_scroll(
                    format!("列表行详情 · {name}"),
                    crate::gallery::section(&name).child(
                        ui::card_content()
                            .gap_2()
                            .child(text(last.get_untracked()))
                            .child(crate::gallery::note("返回列表时，观察所选行的高亮变化。")),
                    ),
                ))
        },
    );
    let large_title_detail = when(
        move || large_title_note.get().is_some(),
        move || {
            let note_title = large_title_note.get_untracked().unwrap_or_default();
            let ws_name = large_title_workspace.get_untracked();
            crate::gallery::Header::Inline
                .page()
                .key(format!("native-list-large-note-{note_title}"))
                .title(note_title.clone())
                .on_dismiss(close_large_note)
                .child(ui::sheet_page_back().on_back(close_large_note))
                .header(desktop_nav_header(
                    note_title.clone(),
                    Some(close_large_note),
                    None,
                ))
                .child(crate::gallery::detail_scroll(
                    format!("所属工作区：{ws_name}"),
                    crate::gallery::section(&note_title).child(
                        ui::card_content()
                            .gap_2()
                            .child(text(format!("所属工作区：{ws_name}")))
                            .child(crate::gallery::note(
                                "返回大标题页后，滚动回顶部或继续向下滚动，观察左上角菜单与大标题折叠联动是否保持一致。",
                            )),
                    ),
                ))
        },
    );
    let root = root
        .header_back_visible(move || !editing.get())
        .pop_on_swipe(move || !editing.get());
    vec![
        root.child(list).into_element(),
        details.into_element(),
        large_title_detail.into_element(),
    ]
}

fn initial_cards_model() -> ListModel {
    let mut model = ListModel {
        cards: true,
        ..ListModel::default()
    };
    model = model
        .section(
            Section::new("pinned", "常用工作区")
                .row(
                    Row::new("card-notes", "My Notes")
                        .subtitle("128 篇笔记 · 本地主工作区 · 今日更新")
                        .symbol("externaldrive")
                        .checked(true)
                        .menu(&["重命名", "设为默认", "导出"]),
                )
                .row(
                    Row::new("card-docs", "研发文档")
                        .subtitle("46 篇笔记 · iCloud")
                        .symbol("doc.text")
                        .menu(&["重命名", "设为默认", "导出"]),
                )
                .row(
                    Row::new("card-ideas", "灵感收集")
                        .subtitle("83 篇笔记 · 本地")
                        .symbol("sparkles")
                        .menu(&["重命名", "设为默认", "导出"]),
                )
                .row(
                    Row::new("card-archive", "项目归档")
                        .subtitle("19 篇笔记 · 只读")
                        .symbol("archivebox")
                        .menu(&["导出", "删除"]),
                ),
        )
        .section(
            Section::new("shared", "共享空间")
                .row(
                    Row::new("card-design", "设计规范")
                        .subtitle("32 篇笔记 · 团队")
                        .symbol("paintpalette")
                        .menu(&["查看成员", "退出共享"]),
                )
                .row(
                    Row::new("card-roadmap", "产品路线图")
                        .subtitle("14 篇笔记 · 团队")
                        .symbol("map")
                        .menu(&["查看成员", "退出共享"]),
                ),
        );
    model
}

fn cards_demo_page(
    cards_model: Signal<ListModel>,
    cards_layout: Signal<ui::ListCardLayout>,
    cards_last: Signal<String>,
    cards_seq: Signal<u32>,
    close: impl Fn() + Copy + 'static,
) -> nsh_core::element::NavPage {
    let editing = computed(move || cards_model.with(|m| m.editing));
    let cards_mode = computed(move || cards_model.with(|m| m.cards));
    let toggle_edit = move || {
        cards_model.update(|m| {
            m.editing = !m.editing;
            m.selected.clear();
        });
    };
    let toggle_mode = move || {
        cards_model.update(|m| {
            m.cards = !m.cards;
            cards_last.set(if m.cards {
                "已切换为卡片网格模式".into()
            } else {
                "已切换为普通列表模式".into()
            });
        });
    };
    let handle = move |id: &str, action: ListAction| {
        cards_model.update(|m| {
            let title = m.row_mut(id).map(|r| r.title.clone()).unwrap_or_default();
            match action {
                ListAction::Press => {
                    for row in m.sections.iter_mut().flat_map(|s| &mut s.rows) {
                        row.checked = row.id == id;
                    }
                    cards_last.set(format!("当前激活：{title}"));
                }
                ListAction::Select(v) => {
                    if v {
                        m.selected.insert(id.into());
                    } else {
                        m.selected.remove(id);
                    }
                    cards_last.set(format!(
                        "{}{title}",
                        if v { "已选中 " } else { "已取消选中 " }
                    ));
                }
                ListAction::Menu(item) => {
                    if item == "删除" {
                        for section in &mut m.sections {
                            section.rows.retain(|r| r.id != id);
                        }
                        m.selected.remove(id);
                        cards_last.set(format!("已删除卡片：{title}"));
                    } else if item == "设为默认" {
                        for row in m.sections.iter_mut().flat_map(|s| &mut s.rows) {
                            row.checked = row.id == id;
                        }
                        cards_last.set(format!("当前激活：{title}"));
                    } else {
                        cards_last.set(format!("{title} · {item}"));
                    }
                }
                _ => {}
            }
        });
    };
    let add_or_delete = dynamic(move || {
        let is_editing = editing.get();
        let selected_count = cards_model.with(|m| m.selected.len());
        let label = if is_editing {
            if selected_count > 0 {
                "删除所选"
            } else {
                "全选"
            }
        } else {
            "新增卡片"
        };
        ui::system_controls::list_button(
            label,
            ui::SystemButtonStyle::Standard,
            false,
            (96., 36.),
            move || {
                cards_model.update(|m| {
                    if m.editing {
                        if m.selected.is_empty() {
                            m.selected = selectable_rows(m).map(|r| r.id.clone()).collect();
                            cards_last.set(format!("已全选 {} 张卡片", m.selected.len()));
                        } else {
                            let removed = m.selected.len();
                            for section in &mut m.sections {
                                section.rows.retain(|r| !m.selected.contains(&r.id));
                            }
                            m.selected.clear();
                            cards_last.set(format!("已删除 {removed} 张卡片"));
                        }
                    } else {
                        let n = cards_seq.get_untracked();
                        cards_seq.set(n + 1);
                        if let Some(section) = m.sections.first_mut() {
                            section.rows.push(
                                Row::new(format!("card-new-{n}"), format!("新建工作区 {n}"))
                                    .subtitle("0 篇笔记 · 刚刚创建")
                                    .symbol("folder.badge.plus")
                                    .menu(&["设为默认", "重命名", "删除"]),
                            );
                        }
                        cards_last.set(format!("已新增：新建工作区 {n}"));
                    }
                });
            },
        )
    });

    crate::gallery::Header::Inline
        .page()
        .key("native-list-cards-demo")
        .title("卡片网格")
        .header_back_visible(move || !editing.get())
        .pop_on_swipe(move || !editing.get())
        .pop_on_back(move || !editing.get())
        .on_dismiss(close)
        .child(ui::sheet_page_back().on_back(close))
        .header_right_items(move || {
            let mut items = vec![
                HeaderItem::new(if editing.get() { "完成" } else { "编辑" }).on_press(toggle_edit),
            ];
            if !editing.get() {
                items.push(
                    HeaderItem::new(if cards_mode.get() { "列表" } else { "卡片" })
                        .on_press(toggle_mode),
                );
            }
            items
        })
        .header_right(
            view()
                .flex_row()
                .items_center()
                .gap_1()
                .child(when(
                    move || !editing.get(),
                    move || {
                        ui::button()
                            .variant(ui::ButtonVariant::Ghost)
                            .size(ui::Size::Md)
                            .on_press(move |_: &_| toggle_mode())
                            .child(
                                text(move || if cards_mode.get() { "列表" } else { "卡片" })
                                    .text_size(px(16.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(|| theme().primary),
                            )
                    },
                ))
                .child(
                    ui::button()
                        .variant(ui::ButtonVariant::Ghost)
                        .size(ui::Size::Md)
                        .on_press(move |_: &_| toggle_edit())
                        .child(
                            text(move || if editing.get() { "完成" } else { "编辑" })
                                .text_size(px(16.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(|| theme().primary),
                        ),
                ),
        )
        .header(desktop_nav_header(
            "卡片网格",
            Some(close),
            Some(
                view()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .child(when(
                        move || !editing.get(),
                        move || {
                            ui::button()
                                .variant(ui::ButtonVariant::Ghost)
                                .size(ui::Size::Sm)
                                .on_press(move |_: &_| toggle_mode())
                                .child(text(move || if cards_mode.get() { "列表" } else { "卡片" }))
                        },
                    ))
                    .child(
                        ui::button()
                            .variant(ui::ButtonVariant::Ghost)
                            .size(ui::Size::Sm)
                            .on_press(move |_: &_| toggle_edit())
                            .child(text(move || if editing.get() { "完成" } else { "编辑" })),
                    )
                    .into_element(),
            ),
        ))
        .child(
            view()
                .flex_1()
                .bg(page_bg)
                .child(ui::native_list_with_options(
                    cards_model,
                    false,
                    ui::NativeListOptions::default()
                        .navigation_page()
                        .tint_header()
                        .card_layout(cards_layout)
                        .on_exit_edit(move || {
                            cards_model.update(|m| {
                                m.editing = false;
                                m.selected.clear();
                            });
                            cards_last.set("返回键退出编辑".into());
                        }),
                    handle,
                ))
                .child(
                    view()
                        .bg(|| theme().background)
                        .border_t_1()
                        .border_color(|| theme().border)
                        .child(
                            safe_horizontal().padding(px(16.)).bottom_safe(true).child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .py_2()
                                    .child(ui::badge().variant(ui::BadgeVariant::Secondary).child(
                                        text(move || {
                                            cards_model.with(|m| {
                                                if m.editing {
                                                    format!("已选 {} 项", m.selected.len())
                                                } else {
                                                    let total: usize = m
                                                        .sections
                                                        .iter()
                                                        .map(|s| s.rows.len())
                                                        .sum();
                                                    if m.cards {
                                                        format!("共 {total} 张卡片")
                                                    } else {
                                                        format!("共 {total} 项")
                                                    }
                                                }
                                            })
                                        }),
                                    ))
                                    .child(
                                        text(move || {
                                            cards_last.with(|v| {
                                                if v.is_empty() {
                                                    "点击切换激活，右上角可切换卡片/列表".to_owned()
                                                } else {
                                                    v.clone()
                                                }
                                            })
                                        })
                                        .flex_1()
                                        .min_w(px(0.))
                                        .truncate()
                                        .text_size(px(12.))
                                        .text_color(|| theme().muted_foreground),
                                    )
                                    .child(when(
                                        move || cards_mode.get() && !editing.get(),
                                        move || {
                                            ui::dropdown()
                                                .label("布局")
                                                .native_trigger(true)
                                                .items(move || {
                                                    let cfg = cards_layout.get();
                                                    vec![
                                                        OptionItem::section(
                                                            "高度对齐",
                                                            [
                                                                (
                                                                    "h:row",
                                                                    "同行等高",
                                                                    cfg.height
                                                                        == ui::ListCardHeight::EqualRow,
                                                                ),
                                                                (
                                                                    "h:all",
                                                                    "全部等高",
                                                                    cfg.height
                                                                        == ui::ListCardHeight::Uniform,
                                                                ),
                                                                (
                                                                    "h:auto",
                                                                    "各自高度",
                                                                    cfg.height
                                                                        == ui::ListCardHeight::Intrinsic,
                                                                ),
                                                            ]
                                                            .map(|(id, label, on)| {
                                                                OptionItem::new(id, label)
                                                                    .checked(on)
                                                            }),
                                                        )
                                                        .single_selection(true),
                                                        OptionItem::section(
                                                            "列宽与列数",
                                                            [
                                                                (
                                                                    "w:auto",
                                                                    "标准（≥164pt，最多 4 列）",
                                                                    (cfg.min_width.0 - 164.).abs()
                                                                        < 1.
                                                                        && cfg.max_columns == 4,
                                                                ),
                                                                (
                                                                    "w:compact",
                                                                    "紧凑（≥118pt，最多 3 列）",
                                                                    (cfg.min_width.0 - 118.).abs()
                                                                        < 1.
                                                                        && cfg.max_columns == 3,
                                                                ),
                                                                (
                                                                    "w:wide",
                                                                    "宽卡（≥240pt，自动降列）",
                                                                    (cfg.min_width.0 - 240.).abs()
                                                                        < 1.,
                                                                ),
                                                                (
                                                                    "w:single",
                                                                    "单列（最多 1 列）",
                                                                    cfg.max_columns == 1,
                                                                ),
                                                            ]
                                                            .map(|(id, label, on)| {
                                                                OptionItem::new(id, label)
                                                                    .checked(on)
                                                            }),
                                                        )
                                                        .single_selection(true),
                                                    ]
                                                })
                                                .on_select(move |id: &SharedString| {
                                                    match id.as_str() {
                                                        "h:row" => {
                                                            cards_layout.update(|c| {
                                                                c.height =
                                                                    ui::ListCardHeight::EqualRow
                                                            });
                                                            cards_last.set("高度：同行等高".into());
                                                        }
                                                        "h:all" => {
                                                            cards_layout.update(|c| {
                                                                c.height =
                                                                    ui::ListCardHeight::Uniform
                                                            });
                                                            cards_last.set("高度：全部等高".into());
                                                        }
                                                        "h:auto" => {
                                                            cards_layout.update(|c| {
                                                                c.height =
                                                                    ui::ListCardHeight::Intrinsic
                                                            });
                                                            cards_last.set("高度：各自高度".into());
                                                        }
                                                        "w:auto" => {
                                                            cards_layout.update(|c| {
                                                                c.min_width = px(164.);
                                                                c.max_columns = 4;
                                                            });
                                                            cards_last.set(
                                                                "列宽：标准（≥164pt）".into(),
                                                            );
                                                        }
                                                        "w:compact" => {
                                                            cards_layout.update(|c| {
                                                                c.min_width = px(118.);
                                                                c.max_columns = 3;
                                                            });
                                                            cards_last.set(
                                                                "列宽：紧凑（≥118pt，最多 3 列）"
                                                                    .into(),
                                                            );
                                                        }
                                                        "w:wide" => {
                                                            cards_layout.update(|c| {
                                                                c.min_width = px(240.);
                                                                c.max_columns = 4;
                                                            });
                                                            cards_last.set(
                                                                "列宽：宽卡（≥240pt）".into(),
                                                            );
                                                        }
                                                        "w:single" => {
                                                            cards_layout.update(|c| {
                                                                c.min_width = px(164.);
                                                                c.max_columns = 1;
                                                            });
                                                            cards_last.set("列数：单列".into());
                                                        }
                                                        _ => {}
                                                    }
                                                })
                                        },
                                    ))
                                    .child(add_or_delete),
                            ),
                        ),
                ),
        )
}

fn initial_large_title_notes_model() -> ListModel {
    let mut section = Section::new("notes", "最近笔记")
        .footer("向上滚动折叠大标题，观察左上角工作区按钮与大标题同步收起和展开。");
    for i in 1..=20 {
        let group = if i <= 5 {
            "今天"
        } else if i <= 12 {
            "过去 7 天"
        } else {
            "更早"
        };
        section = section.row(
            Row::new(format!("note-{i:02}"), format!("示例笔记 {i:02}.md"))
                .subtitle(&format!("{group} · {}.{} KB", i % 5 + 1, (i * 3) % 10))
                .symbol("doc.text")
                .navigation()
                .selectable(false),
        );
    }
    ListModel::default().section(section)
}

fn large_title_demo_page(
    workspace: Signal<String>,
    collapsed: Signal<bool>,
    platforms: Signal<ui::LargeTitleCollapsePlatforms>,
    notes_model: Signal<ListModel>,
    opened_note: Signal<Option<String>>,
    close: impl Fn() + Copy + 'static,
) -> nsh_core::element::NavPage {
    const WORKSPACES: [&str; 3] = ["My Notes", "研发文档", "灵感收集"];
    let current_os = nsh_core::element::os();
    let linkage_on = computed(move || platforms.get().enabled_for(current_os));
    let toggle_platform = move || {
        platforms.update(|p| match current_os {
            nsh_core::platform::Os::Ios => p.ios = !p.ios,
            nsh_core::platform::Os::Android => p.android = !p.android,
            _ => p.desktop = !p.desktop,
        });
    };

    crate::gallery::Header::Large
        .page()
        .key("native-list-large-title-demo")
        .title(move || SharedString::from(workspace.get()))
        .header_title_align(nsh_core::HeaderTitleAlign::Center)
        .header_back_visible(false)
        .on_dismiss(close)
        .child(ui::sheet_page_back().on_back(close))
        .header_left_items(move || {
            let current = workspace.get();
            let menus = WORKSPACES
                .iter()
                .map(|&name| {
                    Menu::new(name)
                        .checked(current == name)
                        .on_select(move || workspace.set(name.to_owned()))
                })
                .collect::<Vec<_>>();
            let item = if !linkage_on.get() || (!cfg!(target_os = "ios") && collapsed.get()) {
                HeaderItem::symbol("externaldrive")
            } else {
                HeaderItem::symbol_title("externaldrive", current.as_str())
            };
            vec![
                item.key("gallery.large-title.workspace-menu")
                    .label(format!("切换工作区，{current}"))
                    .menu(menus),
            ]
        })
        .header_right_items(move || {
            vec![
                HeaderItem::new("返回")
                    .key("gallery.large-title.back")
                    .on_press(close),
            ]
        })
        .when(current_os != nsh_core::platform::Os::Ios, |page| {
            page.header_left(view().pl(px(10.)).child(dynamic(move || {
                let current = workspace.get();
                let show_title = linkage_on.get() && !collapsed.get();
                ui::native_select(
                    WORKSPACES
                        .iter()
                        .map(|&name| ui::SelectItem::new(name, name))
                        .collect(),
                )
                .mode(ui::SelectMode::Dropdown)
                .native_trigger(true)
                .trigger_arrow(false)
                .trigger(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .px_2()
                        .py_1()
                        .rounded_full()
                        .child(
                            ui::icon()
                                .name(ui::IconName::Folder)
                                .w(px(18.))
                                .h(px(18.))
                                .text_color(|| theme().primary),
                        )
                        .when(show_title, |v| {
                            v.child(
                                text(current.clone())
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(|| theme().primary),
                            )
                        }),
                )
                .bind(
                    move || Some(SharedString::from(workspace.get())),
                    move |id| workspace.set(id.to_string()),
                )
            })))
            .header_right(
                ui::button()
                    .variant(ui::ButtonVariant::Ghost)
                    .size(ui::Size::Md)
                    .on_press(move |_: &_| close())
                    .child(
                        text("返回")
                            .text_size(px(16.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(|| theme().primary),
                    ),
            )
        })
        .header(desktop_nav_header(
            workspace.get_untracked(),
            Some(close),
            None,
        ))
        .child(
            view()
                .flex_1()
                .bg(page_bg)
                .child(ui::native_list_with_options(
                    notes_model,
                    false,
                    ui::NativeListOptions::default()
                        .navigation_page()
                        .tint_header()
                        .collapsing_leading_title(move || workspace.get())
                        .large_title_collapsed(collapsed)
                        .large_title_collapse_platforms(platforms),
                    move |id, action| {
                        if action == ListAction::Open {
                            let title = notes_model.with_untracked(|m| {
                                m.sections
                                    .iter()
                                    .flat_map(|s| &s.rows)
                                    .find(|r| r.id == id)
                                    .map(|r| r.title.clone())
                                    .unwrap_or_else(|| id.to_owned())
                            });
                            notes_model.update(|m| m.opened = Some(id.to_owned()));
                            opened_note.set(Some(title));
                        }
                    },
                ))
                .child(
                    view()
                        .bg(|| theme().background)
                        .border_t_1()
                        .border_color(|| theme().border)
                        .child(
                            safe_horizontal().padding(px(16.)).bottom_safe(true).child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_3()
                                    .py_2()
                                    .child(ui::badge().variant(ui::BadgeVariant::Secondary).child(
                                        text(move || {
                                            if !linkage_on.get() {
                                                "本端仅图标"
                                            } else if collapsed.get() {
                                                "大标题已折叠"
                                            } else {
                                                "大标题已展开"
                                            }
                                        }),
                                    ))
                                    .child(
                                        text(move || {
                                            if !linkage_on.get() {
                                                "当前平台默认常驻纯图标，点击右侧可开启本端联动"
                                            } else if collapsed.get() {
                                                "左上角已收起为纯图标，点击仍可切换工作区"
                                            } else {
                                                "向上滚动折叠大标题，或点击任意笔记测试子页返回"
                                            }
                                        })
                                        .flex_1()
                                        .min_w(px(0.))
                                        .truncate()
                                        .text_size(px(12.))
                                        .text_color(|| theme().muted_foreground),
                                    )
                                    .child(dynamic(move || {
                                        ui::system_controls::list_button(
                                            if linkage_on.get() {
                                                "关闭联动"
                                            } else {
                                                "开启联动"
                                            },
                                            ui::SystemButtonStyle::Standard,
                                            false,
                                            (96., 36.),
                                            toggle_platform,
                                        )
                                    })),
                            ),
                        ),
                ),
        )
}

fn initial_reorder_model() -> ListModel {
    let tracks = [
        ("p-01", "BY2", "更新于 1 个月前", "music.note", 0xe11d48),
        ("p-03", "The Dø", "更新于 1 个月前", "music.note", 0x16a34a),
        (
            "p-04",
            "Fenne Lily",
            "更新于 1 个月前",
            "music.note",
            0xd97706,
        ),
        ("p-06", "KOKIA", "更新于 1 个月前", "music.note", 0x0891b2),
        ("p-07", "Twins", "更新于 1 个月前", "music.note", 0xdb2777),
        ("p-10", "五月天", "更新于 1 个月前", "music.note", 0x0d9488),
        ("p-12", "刘若英", "更新于 1 个月前", "music.note", 0xea580c),
        ("p-13", "单色凌", "更新于 2 个月前", "music.note", 0x4f46e5),
        (
            "p-14",
            "南拳妈妈",
            "更新于 2 个月前",
            "music.note",
            0x059669,
        ),
        ("p-15", "卢冠廷", "更新于 2 个月前", "music.note", 0xb45309),
        ("p-18", "古巨基", "更新于 3 个月前", "music.note", 0x7c3aed),
        ("p-19", "后弦", "更新于 3 个月前", "music.note", 0x0f766e),
        ("p-20", "周杰伦", "更新于 3 个月前", "music.note", 0xdc2626),
    ];
    let mut section = Section::new("playlists", "歌单排序").footer(
        "按住右侧排序把手或长按卡片浮起拖拽，拖到上下边缘自动滚动，也可使用第二根手指快速滑动列表。",
    );
    for (id, title, subtitle, symbol, color) in tracks {
        section = section.row(
            Row::new(id, title)
                .subtitle(subtitle)
                .symbol(symbol)
                .glyph("♪", color),
        );
    }
    ListModel {
        sections: vec![section],
        reordering: true,
        plain: true,
        ..ListModel::default()
    }
}

fn reorder_demo_page(
    reorder_model: Signal<ListModel>,
    reorder_basic: Signal<bool>,
    reorder_last: Signal<String>,
    close: impl Fn() + Copy + 'static,
) -> nsh_core::element::NavPage {
    let reordering = computed(move || reorder_model.with(|m| m.reordering));
    let handle = move |id: &str, action: ListAction| {
        if let ListAction::Reorder { section, from, to } = action {
            reorder_model.update(|m| {
                let title = m.row_mut(id).map(|r| r.title.clone()).unwrap_or_default();
                if m.reorder_row(&section, from, to) {
                    reorder_last.set(format!("{title}：第 {} 位 → 第 {} 位", from + 1, to + 1));
                }
            });
        }
    };
    crate::gallery::Header::Inline
        .page()
        .key("native-list-reorder-demo")
        .title("歌单排序")
        .header_transparent(true)
        .header_background_on_scroll(true)
        .on_dismiss(close)
        .child(ui::sheet_page_back().on_back(close))
        .header(desktop_nav_header("歌单排序", Some(close), None))
        .child(
            view()
                .flex_1()
                .bg(page_bg)
                .child(dynamic(move || {
                    ui::native_list_with_options(
                        reorder_model,
                        reorder_basic.get(),
                        ui::NativeListOptions::default()
                            .navigation_page()
                            .tint_header(),
                        handle,
                    )
                }))
                .child(
                    view()
                        .bg(|| theme().background)
                        .border_t_1()
                        .border_color(|| theme().border)
                        .child(
                            safe_horizontal().padding(px(16.)).bottom_safe(true).child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .py_2()
                                    .child(
                                        text(move || {
                                            reorder_last.with(|v| {
                                                if v.is_empty() {
                                                    "拖动右侧把手或长按行排序，支持边缘滚动与双指滑动"
                                                        .to_owned()
                                                } else {
                                                    v.clone()
                                                }
                                            })
                                        })
                                        .flex_1()
                                        .min_w(px(0.))
                                        .truncate()
                                        .text_size(px(12.))
                                        .text_color(|| theme().muted_foreground),
                                    )
                                    .when(cfg!(target_os = "ios"), |v| {
                                        v.child(dynamic(move || {
                                            ui::system_controls::list_button(
                                                if reorder_basic.get() { "Basic" } else { "原生" },
                                                ui::SystemButtonStyle::Standard,
                                                false,
                                                (76., 36.),
                                                move || reorder_basic.update(|b| *b = !*b),
                                            )
                                        }))
                                    })
                                    .child(dynamic(move || {
                                        ui::system_controls::list_button(
                                            if reordering.get() { "完成" } else { "排序" },
                                            ui::SystemButtonStyle::Standard,
                                            false,
                                            (60., 36.),
                                            move || {
                                                reorder_model.update(|m| m.reordering = !m.reordering)
                                            },
                                        )
                                    }))
                                    .child(ui::system_controls::list_button(
                                        "重置",
                                        ui::SystemButtonStyle::Standard,
                                        false,
                                        (60., 36.),
                                        move || {
                                            let keep_reordering =
                                                reorder_model.with_untracked(|m| m.reordering);
                                            let mut reset = initial_reorder_model();
                                            reset.reordering = keep_reordering;
                                            reorder_model.set(reset);
                                            reorder_last.set("已重置为默认顺序".into());
                                        },
                                    )),
                            ),
                        ),
                ),
        )
}
