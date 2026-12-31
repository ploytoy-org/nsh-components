use crate::gallery::{Header, desktop_nav_header, note, page_bg, row, section_desc};
use crate::theme::theme;
use crate::ui::{self, ListAction, ListModel, ListRow, ListSection};
use nsh_core::{element::header::HeaderItem, prelude::*};

fn fraction(value: f32) -> SheetDetent {
    SheetDetent::Fraction(Percentage(value))
}

fn action(label: &'static str, press: impl Fn() + 'static) -> ui::ButtonElement {
    ui::button().on_press(move |_: &_| press()).child(label)
}

fn panel(title: &'static str) -> View {
    // iOS 直接透出系统 Sheet 材质。
    view()
        .p_4()
        .gap_3()
        .text_color(|| theme().foreground)
        .child(text(title).text_size(px(18.)))
}

fn adjustable(percent: bool) -> impl IntoElement {
    let open = signal(false);
    let levels = if percent { [40, 65, 90] } else { [40, 60, 100] };
    let stops = levels.map(|n| {
        if n == 100 {
            SheetDetent::Large
        } else {
            fraction(n as f32 / 100.)
        }
    });
    let current = signal(stops[0]);
    let (title, desc, label) = if percent {
        (
            "百分比档位",
            "先选起始高度，打开后可继续拖动。",
            "打开百分比 Sheet",
        )
    } else {
        (
            "多档调节",
            "向上或向下拖动，在 40%、60% 和全高之间切换。",
            "打开多档 Sheet",
        )
    };
    let mut body = ui::card_content().gap_3();
    if percent {
        let mut choices = row();
        for (n, stop) in levels.into_iter().zip(stops) {
            choices = choices.child(
                ui::button()
                    .variant(move || {
                        if current.get() == stop {
                            ui::ButtonVariant::Secondary
                        } else {
                            ui::ButtonVariant::Outline
                        }
                    })
                    .on_press(move |_: &_| current.set(stop))
                    .child(format!("{n}%")),
            );
        }
        body = body.child(choices);
    }
    section_desc(title, desc).child(
        body.child(action(label, move || {
            if !percent {
                current.set(stops[0]);
            }
            open.set(true)
        }))
        .child(
            ui::native_sheet()
                .open(open)
                .detents(stops.to_vec())
                .detent(move || Some(current.get()))
                .on_detent_change(move |next: &SheetDetent| current.set(*next))
                .on_open_change(move |v: &bool| open.set(*v))
                .child(
                    panel(title)
                        .child(note(move || match current.get() {
                            SheetDetent::Fraction(f) => format!("当前高度 {:.0}%", f.0 * 100.),
                            _ => "当前高度 100%".to_owned(),
                        }))
                        .child(action("关闭", move || open.set(false))),
                ),
        ),
    )
}

fn nested() -> impl IntoElement {
    let outer = signal(false);
    let inner = signal(false);
    let answer = signal("尚未选择".to_owned());
    section_desc(
        "嵌套 Sheet",
        "第一层支持 40% 和 85% 两档，第二层使用 FormSheet。",
    )
    .child(
        ui::card_content()
            .child(action("打开嵌套 Sheet", move || outer.set(true)))
            .child(
                ui::native_sheet()
                    .open(outer)
                    .detents(vec![fraction(0.4), fraction(0.85)])
                    .on_open_change(move |v: &bool| {
                        if !*v {
                            inner.set(false);
                        }
                        outer.set(*v);
                    })
                    .child(
                        panel("第一层 Sheet")
                            .child(action("打开第二层", move || inner.set(true)))
                            .child(
                                ui::button()
                                    .variant(ui::ButtonVariant::Outline)
                                    .on_press(move |_: &_| outer.set(false))
                                    .child("关闭第一层"),
                            )
                            .child(
                                ui::native_sheet()
                                    .open(inner)
                                    .form(true)
                                    .detents(vec![SheetDetent::Medium])
                                    .on_open_change(move |v: &bool| inner.set(*v))
                                    .child(
                                        panel("第二层 FormSheet")
                                            .child(note(move || {
                                                format!("弹窗结果 · {}", answer.get())
                                            }))
                                            .child(action("弹出 NativeDialog", move || {
                                                spawn(async move {
                                                    let result = ui::show_native_dialog(
                                                        ui::native_dialog()
                                                            .title("确认操作")
                                                            .description(
                                                                "关闭弹窗后仍停留在第二层。",
                                                            )
                                                            .cancel("cancel", "取消")
                                                            .action("ok", "确认"),
                                                    )
                                                    .await;
                                                    answer.try_set(format!("{result:?}"));
                                                });
                                            }))
                                            .child(
                                                ui::button()
                                                    .variant(ui::ButtonVariant::Outline)
                                                    .on_press(move |_: &_| inner.set(false))
                                                    .child("返回第一层"),
                                            ),
                                    ),
                            ),
                    ),
            ),
    )
}

#[derive(Clone, Debug, PartialEq, Props)]
struct StackBodyProps {
    children: Prop<Children>,
}

#[component]
fn StackBody(props: StackBodyProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let os = nsh_core::element::os();
    ui::page_scroll(scroll())
        .flex_1()
        .when(
            os == nsh_core::platform::Os::Android || os.is_desktop(),
            |s| s.bg(|| theme().background),
        )
        .content_inset(move || cx.insets())
        .child(view().p_4().gap_3().child(props.children))
}

fn stack_demo() -> impl IntoElement {
    let open = signal(false);
    let detail = signal(false);
    let close = move || open.set(false);
    let back = move || detail.set(false);
    let title = "Stack Sheet";
    section_desc(
        title,
        "面板保持 85% 高度，进入详情后可逐级返回或关闭整个面板。",
    )
    .child(
        ui::card_content()
            .child(action("打开 Stack Sheet", move || {
                detail.set(false);
                open.set(true);
            }))
            .child(
                ui::native_sheet()
                    .open(open)
                    .detents(vec![fraction(0.85)])
                    .on_open_change(move |v: &bool| open.set(*v))
                    .child(
                        nsh_base::nav_stack()
                            .flex_1()
                            .child(
                                Header::Inline
                                    .page()
                                    .key("demo-sheet-root")
                                    .title(title)
                                    .header(desktop_nav_header(
                                        title,
                                        None::<fn()>,
                                        Some(action("关闭", close).into_element()),
                                    ))
                                    .child(
                                        stack_body()
                                            .flex_1()
                                            .child(note("进入详情后，可先返回本页，再关闭面板。"))
                                            .child(action("进入二级详情页", move || {
                                                detail.set(true)
                                            })),
                                    ),
                            )
                            .child(when(detail, move || {
                                Header::Inline
                                    .page()
                                    .key("demo-sheet-detail")
                                    .title("二级详情")
                                    .child(ui::sheet_page_back().on_back(back))
                                    .on_dismiss(back)
                                    .header(desktop_nav_header("二级详情", Some(back), None))
                                    .child(
                                        stack_body()
                                            .flex_1()
                                            .child(text("Sheet 内二级页").text_size(px(18.)))
                                            .child(note("系统返回键或返回手势只退出当前页面。"))
                                            .child(action("返回上一页", back))
                                            .child(
                                                ui::button()
                                                    .variant(ui::ButtonVariant::Outline)
                                                    .on_press(move |_: &_| close())
                                                    .child("关闭整个 Sheet"),
                                            ),
                                    )
                            })),
                    ),
            ),
    )
}

fn list_sheet_demo() -> impl IntoElement {
    let default_open = signal(false);
    let custom_open = signal(false);
    let picking_folder = signal(false);
    let summary = signal("尚未提交".to_owned());

    let form_model = signal(
        ListModel::default()
            .section(
                ListSection::new("basic", "基本信息")
                    .row(ListRow::new("title", "名称").input("未命名笔记.md", false))
                    .row(
                        ListRow::new("folder", "位置")
                            .navigation()
                            .value("/")
                            .symbol("folder")
                            .selectable(false),
                    )
                    .row(
                        ListRow::new("template", "模板")
                            .picker(&["空白笔记", "会议纪要", "周报模板"], "空白笔记"),
                    ),
            )
            .section(ListSection::new("submit", "").row(ListRow::new("create", "创建").button())),
    );
    let folder_model = signal({
        let mut section = ListSection::new("folders", "目标目录");
        for path in ["/", "/工作", "/随笔", "/归档"] {
            let mut item = ListRow::new(path, path).symbol("folder").selectable(false);
            item.checked = path == "/";
            section = section.row(item);
        }
        ListModel::default().section(section)
    });
    let custom_model = signal(
        ListModel::default().section(
            ListSection::new("meta", "属性设置")
                .footer("页面已声明自定义右侧「保存」按钮，iOS 默认关闭按钮会自动让位。")
                .row(ListRow::new("tag", "标签").input("验收记录", false))
                .row(ListRow::new("pin", "置顶笔记").switch(true))
                .row(ListRow::info("override", "右上角状态", "自定义「保存」")),
        ),
    );

    let close_default = move || {
        picking_folder.set(false);
        form_model.update(|m| m.opened = None);
        default_open.set(false);
    };
    let back_folder = move || {
        form_model.update(|m| m.opened = None);
        picking_folder.set(false);
    };
    let save_custom = move || {
        let (tag, pinned) = custom_model.with_untracked(|m| {
            let tag = m
                .sections
                .iter()
                .flat_map(|s| &s.rows)
                .find(|r| r.id == "tag")
                .map(|r| r.value.clone())
                .unwrap_or_default();
            let pinned = m
                .sections
                .iter()
                .flat_map(|s| &s.rows)
                .find(|r| r.id == "pin")
                .is_some_and(|r| matches!(r.kind, ui::ListKind::Switch(true)));
            (tag, pinned)
        });
        summary.set(format!(
            "已保存属性（标签：{tag}，{}）",
            if pinned { "置顶" } else { "未置顶" }
        ));
        custom_open.set(false);
    };

    section_desc(
        "NativeList 与默认关闭按钮",
        "Medium / Large 多档 Sheet 内嵌 nav_stack 与 NativeList。iOS 26+ 默认右上角为主题色 ×，iOS 26 以下为主题色「关闭」；声明自定义右侧按钮时自动让位。",
    )
    .child(
        ui::card_content()
            .gap_3()
            .child(
                view()
                    .gap_2()
                    .child(
                        action("多档列表（默认关闭）", move || {
                            picking_folder.set(false);
                            form_model.update(|m| m.opened = None);
                            default_open.set(true);
                        })
                        .w_full(),
                    )
                    .child(
                        ui::button()
                            .w_full()
                            .variant(ui::ButtonVariant::Outline)
                            .on_press(move |_: &_| custom_open.set(true))
                            .child("自定义右上角（默认按钮让位）"),
                    ),
            )
            .child(note(move || format!("最近结果：{}", summary.get())))
            .child(
                ui::native_sheet()
                    .open(default_open)
                    .detents(vec![SheetDetent::Medium, SheetDetent::Large])
                    .default_detent(SheetDetent::Medium)
                    .panel_background(|| Some(page_bg()))
                    .on_open_change(move |v: &bool| {
                        if !*v {
                            picking_folder.set(false);
                            form_model.update(|m| m.opened = None);
                        }
                        default_open.set(*v);
                    })
                    .child(
                        nsh_base::nav_stack()
                            .flex_1()
                            .child(
                                Header::Inline
                                    .page()
                                    .key("demo-list-sheet-root")
                                    .title("新建笔记")
                                    .when(cfg!(target_os = "android"), |page| {
                                        page.header_right(
                                            ui::button()
                                                .variant(ui::ButtonVariant::Ghost)
                                                .size(ui::Size::Sm)
                                                .on_press(move |_: &_| close_default())
                                                .child(text("关闭").text_color(|| theme().primary)),
                                        )
                                    })
                                    .header(desktop_nav_header(
                                        "新建笔记",
                                        None::<fn()>,
                                        Some(action("关闭", close_default).into_element()),
                                    ))
                                    .child(view().flex_1().bg(page_bg).child(
                                        ui::native_list_with_options(
                                            form_model,
                                            false,
                                            ui::NativeListOptions::default()
                                                .navigation_page()
                                                .tint_header(),
                                            move |id, act| match (id, act) {
                                                ("title", ListAction::Input(v)) => {
                                                    form_model.update(|m| {
                                                        if let Some(r) = m.row_mut("title") {
                                                            r.value = v;
                                                        }
                                                    });
                                                }
                                                ("folder", ListAction::Open) => {
                                                    form_model.update(|m| {
                                                        m.opened = Some("folder".into())
                                                    });
                                                    picking_folder.set(true);
                                                }
                                                ("template", ListAction::Choose(v)) => {
                                                    form_model.update(|m| {
                                                        if let Some(r) = m.row_mut("template") {
                                                            r.value = v;
                                                        }
                                                    });
                                                }
                                                ("create", ListAction::Press) => {
                                                    let (name, dir, tpl) =
                                                        form_model.with_untracked(|m| {
                                                            let get = |k| {
                                                                m.sections
                                                                    .iter()
                                                                    .flat_map(|s| &s.rows)
                                                                    .find(|r| r.id == k)
                                                                    .map(|r| r.value.clone())
                                                                    .unwrap_or_default()
                                                            };
                                                            (
                                                                get("title"),
                                                                get("folder"),
                                                                get("template"),
                                                            )
                                                        });
                                                    summary.set(format!(
                                                        "已创建 {name}（位置：{dir}，模板：{tpl}）"
                                                    ));
                                                    close_default();
                                                }
                                                _ => {}
                                            },
                                        ),
                                    )),
                            )
                            .child(when(picking_folder, move || {
                                Header::Inline
                                    .page()
                                    .key("demo-list-sheet-folder")
                                    .title("选择位置")
                                    .on_dismiss(back_folder)
                                    .child(ui::sheet_page_back().on_back(back_folder))
                                    .header(desktop_nav_header(
                                        "选择位置",
                                        Some(back_folder),
                                        None,
                                    ))
                                    .child(view().flex_1().bg(page_bg).child(
                                        ui::native_list_with_options(
                                            folder_model,
                                            false,
                                            ui::NativeListOptions::default()
                                                .navigation_page()
                                                .tint_header(),
                                            move |id, act| {
                                                if act == ListAction::Press {
                                                    folder_model.update(|m| {
                                                        for row in m
                                                            .sections
                                                            .iter_mut()
                                                            .flat_map(|s| &mut s.rows)
                                                        {
                                                            row.checked = row.id == id;
                                                        }
                                                    });
                                                    form_model.update(|m| {
                                                        if let Some(r) = m.row_mut("folder") {
                                                            r.value = id.to_owned();
                                                        }
                                                    });
                                                    back_folder();
                                                }
                                            },
                                        ),
                                    ))
                            })),
                    ),
            )
            .child(
                ui::native_sheet()
                    .open(custom_open)
                    .detents(vec![SheetDetent::Medium, SheetDetent::Large])
                    .default_detent(SheetDetent::Medium)
                    .panel_background(|| Some(page_bg()))
                    .on_open_change(move |v: &bool| custom_open.set(*v))
                    .child(
                        nsh_base::nav_stack().flex_1().child(
                            Header::Inline
                                .page()
                                .key("demo-list-sheet-custom")
                                .title("编辑属性")
                                .header_right_items(move || {
                                    vec![HeaderItem::new("保存").on_press(save_custom)]
                                })
                                .header_right(
                                    ui::button()
                                        .variant(ui::ButtonVariant::Ghost)
                                        .size(ui::Size::Sm)
                                        .on_press(move |_: &_| save_custom())
                                        .child(text("保存").text_color(|| theme().primary)),
                                )
                                .header(desktop_nav_header(
                                    "编辑属性",
                                    None::<fn()>,
                                    Some(action("保存", save_custom).into_element()),
                                ))
                                .child(view().flex_1().bg(page_bg).child(
                                    ui::native_list_with_options(
                                        custom_model,
                                        false,
                                        ui::NativeListOptions::default()
                                            .navigation_page()
                                            .tint_header(),
                                        move |id, act| match (id, act) {
                                            ("tag", ListAction::Input(v)) => {
                                                custom_model.update(|m| {
                                                    if let Some(r) = m.row_mut("tag") {
                                                        r.value = v;
                                                    }
                                                });
                                            }
                                            ("pin", ListAction::Switch(v)) => {
                                                custom_model.update(|m| {
                                                    if let Some(r) = m.row_mut("pin") {
                                                        r.kind = ui::ListKind::Switch(v);
                                                    }
                                                });
                                            }
                                            _ => {}
                                        },
                                    ),
                                )),
                        ),
                    ),
            ),
    )
}

pub fn render() -> impl IntoElement {
    ui::native_dialog_host(example)
}

fn example() -> impl IntoElement {
    view()
        .gap_4()
        .child(adjustable(false))
        .child(adjustable(true))
        .child(nested())
        .child(stack_demo())
        .child(list_sheet_demo())
}
