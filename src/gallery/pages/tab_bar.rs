use crate::{
    gallery::{note, page_bg, row, section_desc},
    theme::theme,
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
    let hidden = signal(false);
    let fallback_mode = signal(!ui::uses_native_tab_bar());

    let current_name = move || {
        let mut names = vec!["笔记"];
        if show_workspaces.get() {
            names.push("工作区");
        }
        names.push("搜索");
        names.push("设置");
        let idx = selected.get() as usize;
        names.get(idx).copied().unwrap_or("无")
    };

    let build_items = move || {
        let mut items =
            vec![TabBarItem::new("笔记").icon(TabIcon::svg_with_fallback(DOC_SVG, "doc.text"))];
        if show_workspaces.get() {
            items.push(
                TabBarItem::new("工作区").icon(TabIcon::svg_with_fallback(FOLDER_SVG, "folder")),
            );
        }
        items.push(
            TabBarItem::new("搜索")
                .icon(TabIcon::svg_with_fallback(SEARCH_SVG, "magnifyingglass"))
                .badge("3"),
        );
        items.push(
            TabBarItem::new("设置").icon(TabIcon::svg_with_fallback(SETTINGS_SVG, "gearshape")),
        );
        items
    };

    let content = ui::page_scroll(scroll()).flex_1().child(
        view()
            .p_4()
            .pb(px(120.))
            .gap_4()
            .child(
                section_desc(
                    "跨平台底部导航栏",
                    "底栏固定贴在页面最底部。iOS/Android 默认挂载系统原生 TabBar（iOS 26 为 Liquid Glass），桌面与 Web 回退为主题胶囊底栏。",
                )
                .child(
                    ui::card_content()
                        .gap_3()
                        .child(
                            view()
                                .p_3()
                                .rounded(px(12.))
                                .bg(|| theme().muted)
                                .gap_1()
                                .child(
                                    text(move || {
                                        format!("当前页签：{}（下标 {}）", current_name(), selected.get())
                                    })
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD),
                                )
                                .child(note(move || {
                                    if fallback_mode.get() {
                                        "当前样式：跨平台胶囊回退底栏（底栏内横向拖动不触发侧滑返回）"
                                    } else {
                                        "当前样式：系统原生 TabBar（贴底叠层显示）"
                                    }
                                })),
                        )
                        .when(ui::uses_native_tab_bar(), |v| {
                            v.child(
                                ui::tabs()
                                    .value(move || {
                                        Some(
                                            if fallback_mode.get() {
                                                "fallback"
                                            } else {
                                                "native"
                                            }
                                            .into(),
                                        )
                                    })
                                    .on_change(move |mode: &SharedString| {
                                        fallback_mode.set(mode.as_str() == "fallback");
                                    })
                                    .child(
                                        ui::tabs_list()
                                            .size(ui::Size::Sm)
                                            .accessibility_label("底栏实现")
                                            .child(ui::tabs_trigger().value("native").child("系统原生"))
                                            .child(
                                                ui::tabs_trigger()
                                                    .value("fallback")
                                                    .child("胶囊回退"),
                                            ),
                                    ),
                            )
                        })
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
                                )
                                .child(
                                    ui::button()
                                        .variant(ui::ButtonVariant::Outline)
                                        .size(ui::Size::Sm)
                                        .on_press(move |_: &ui::PressEvent| {
                                            hidden.update(|v| *v = !*v);
                                        })
                                        .child(text(move || {
                                            if hidden.get() {
                                                "显示底栏"
                                            } else {
                                                "隐藏底栏"
                                            }
                                        })),
                                ),
                        ),
                ),
            ),
    );

    let bottom = dynamic(move || {
        let is_fallback = fallback_mode.get();
        let bar = ui::tab_bar()
            .fallback(is_fallback)
            .hidden(hidden)
            .items(build_items)
            .selected_index(selected)
            .label_visibility(move || {
                if hide_labels.get() {
                    TabLabelVisibility::Hidden
                } else {
                    TabLabelVisibility::Visible
                }
            })
            .on_change(move |index: &u32| selected.set(*index));

        if cfg!(target_os = "ios") {
            view()
                .absolute()
                .bottom(px(0.))
                .left(px(0.))
                .right(px(0.))
                .when(is_fallback, |v| v.pb_safe_area())
                .pointer_events(move || {
                    if hidden.get() {
                        PointerEvents::None
                    } else {
                        PointerEvents::BoxNone
                    }
                })
                .child(bar)
                .into_element()
        } else {
            view()
                .w_full()
                .flex_shrink_0()
                .when(is_fallback, |v| v.pb_safe_area())
                .child(bar)
                .into_element()
        }
    });

    view()
        .relative()
        .flex_1()
        .flex_col()
        .bg(page_bg)
        .text_color(|| theme().foreground)
        .child(content)
        .child(bottom)
}
