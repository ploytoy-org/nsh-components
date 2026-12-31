use crate::{
    gallery::{GalleryPageBack, note, page_bg, row, section, section_desc},
    theme::theme,
    ui::{self, GlassEffect, TabBarItem, TabIcon, TabLabelVisibility},
};
use nsh_core::{element::color, prelude::*};
use std::time::Instant;

const DOC_SVG: &str = "<svg viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><path d='M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z'/><path d='M14 2v6h6'/></svg>";
const SEARCH_SVG: &str = "<svg viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><circle cx='11' cy='11' r='8'/><path d='m21 21-4.3-4.3'/></svg>";
const FOLDER_SVG: &str = "<svg viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><path d='M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z'/></svg>";
const SETTINGS_SVG: &str = "<svg viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><circle cx='12' cy='12' r='3'/><path d='M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.604.852.997 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z'/></svg>";

const HEADER_BAR_HEIGHT: f32 = 48.0;
const HEADER_HIDE_VELOCITY_PX_PER_SEC: f32 = 700.0;
const HEADER_HIDE_ACCUM_PX: f32 = 56.0;
const HEADER_REVEAL_DELTA_PX: f32 = 4.0;
const HEADER_BOTTOM_GUARD_PX: f32 = 24.0;

#[derive(Clone, Copy)]
struct ScrollSample {
    offset_y: f32,
    timestamp: Instant,
    near_bottom: bool,
    down_accum: f32,
}

fn floating_pill_bg() -> Hsla {
    color(AdaptiveColor::new(rgb(0xffffff), rgb(0x1c1c1e))).opacity(0.86)
}

#[derive(Debug, Clone, PartialEq, Props)]
struct AutoHideHeaderProps {
    hidden: Prop<bool>,
}

/// 悬浮叠层顶栏（参考 lonanote_rn `EditorHeader` 方案）：
/// 原生导航栏静态隐藏，顶栏以绝对定位叠层覆盖在滚动视图上方，隐显仅做 GPU `translateY + opacity`
/// 变换，不改变滚动视图高度与 `contentInset`，从而彻底消除 Android 抖动与 iOS 布局跳动。
#[component]
fn AutoHideHeader(props: AutoHideHeaderProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let on_back = use_context::<GalleryPageBack>().map(|ctx| ctx.0);
    let anim = animated_value(0.0_f32);
    let ios26 = ui::ios_glass_available();

    effect(move || {
        let hidden = props.hidden.get();
        anim.timing(if hidden { 1.0 } else { 0.0 }, 220.0, Easing::EaseInOut);
    });

    let back_pill = on_back.map(|back| {
        let surface = if ios26 {
            ui::glass_effect(GlassEffect::Regular, true).rounded_full()
        } else {
            view()
                .rounded_full()
                .bg(floating_pill_bg)
                .border_1()
                .border_color(|| theme().border.opacity(0.55))
        };
        surface.size(px(38.)).items_center().justify_center().child(
            ui::button()
                .variant(ui::ButtonVariant::Ghost)
                .icon_only(true)
                .w_full()
                .h_full()
                .rounded_full()
                .accessibility_label("返回")
                .on_press(move |_: &_| back())
                .child(
                    nsh_ui::icon()
                        .name(nsh_ui::IconName::ChevronLeft)
                        .w(px(22.))
                        .h(px(22.))
                        .text_color(|| theme().primary),
                ),
        )
    });

    let title_pill = {
        let surface = if ios26 {
            ui::glass_effect(GlassEffect::Regular, false).rounded_full()
        } else {
            view()
                .rounded_full()
                .bg(floating_pill_bg)
                .border_1()
                .border_color(|| theme().border.opacity(0.55))
        };
        surface
            .h(px(38.))
            .px(px(16.))
            .items_center()
            .justify_center()
            .child(
                text("TabBar")
                    .text_size(px(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(|| theme().foreground),
            )
    };

    view()
        .absolute()
        .top(px(0.))
        .left(px(0.))
        .right(px(0.))
        .pt(move || cx.insets().top + px(4.))
        .pb(px(6.))
        .px(px(14.))
        .pointer_events(move || {
            if props.hidden.get() {
                PointerEvents::None
            } else {
                PointerEvents::BoxNone
            }
        })
        .bind_translate_y(&anim.interpolate(&[0.0, 1.0], &[0.0, -96.0]))
        .bind_opacity(&anim.interpolate(&[0.0, 1.0], &[1.0, 0.0]))
        .child(
            view()
                .relative()
                .h(px(HEADER_BAR_HEIGHT))
                .w_full()
                .flex_row()
                .items_center()
                .justify_center()
                .pointer_events(PointerEvents::BoxNone)
                .child(
                    view()
                        .absolute()
                        .left(px(0.))
                        .top(px(0.))
                        .bottom(px(0.))
                        .justify_center()
                        .pointer_events(PointerEvents::BoxNone)
                        .child(back_pill),
                )
                .child(title_pill),
        )
}

#[derive(Debug, Clone, PartialEq, Props)]
struct TabBarDemoBodyProps {
    children: Prop<Children>,
}

#[component]
fn TabBarDemoBody(props: TabBarDemoBodyProps, cx: Scope<NoEvent>) -> impl IntoElement {
    // 顶部留白恒定为安全区 + 悬浮顶栏高度，隐显顶栏时绝不改变 Scroll 内容坐标系。
    view()
        .pt(move || cx.insets().top + px(HEADER_BAR_HEIGHT + 16.))
        .px_4()
        .pb(px(120.))
        .gap_4()
        .child(props.children)
}

pub fn render() -> impl IntoElement {
    let selected = signal(0_u32);
    let show_workspaces = signal(true);
    let hide_labels = signal(false);
    let hidden = signal(false);
    let fallback_mode = signal(!ui::uses_native_tab_bar());
    let auto_hide_enabled = signal(false);
    let header_hidden = signal(false);
    let sample = stored(None::<ScrollSample>);

    effect(move || {
        if !auto_hide_enabled.get() {
            sample.replace(None);
            header_hidden.set(false);
        }
    });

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

    let mut feed = view().gap_2();
    for i in 1..=16 {
        feed = feed.child(
            view()
                .p_3()
                .rounded(px(12.))
                .bg(|| theme().card)
                .border_1()
                .border_color(|| theme().border.opacity(0.55))
                .gap(px(2.))
                .child(
                    text(format!("示例流卡片 #{i:02}"))
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(15.)),
                )
                .child(
                    text("开启「滚动自动隐藏顶栏」后，向下滑动平滑收起悬浮顶栏，向上回滑或回顶立即恢复，不引起布局跳动。")
                        .text_size(px(12.))
                        .text_color(|| theme().muted_foreground),
                ),
        );
    }

    let content = ui::page_scroll(scroll())
        .flex_1()
        .on_scroll(move |event: &nsh_core::element::ScrollEvent| {
            let y = event.offset.y.0.max(0.0);
            if !auto_hide_enabled.get_untracked() {
                sample.replace(None);
                return;
            }
            let now = Instant::now();
            let max_offset = (event.content_size.height.0 - event.size.height.0).max(0.0);
            let near_bottom = max_offset > 0.0 && (max_offset - y) <= HEADER_BOTTOM_GUARD_PX;
            let prev = sample.get();

            if y <= 8.0 {
                sample.replace(Some(ScrollSample {
                    offset_y: y,
                    timestamp: now,
                    near_bottom,
                    down_accum: 0.0,
                }));
                if header_hidden.get_untracked() {
                    header_hidden.set(false);
                }
                return;
            }

            let Some(prev) = prev else {
                sample.replace(Some(ScrollSample {
                    offset_y: y,
                    timestamp: now,
                    near_bottom,
                    down_accum: 0.0,
                }));
                return;
            };

            let distance = y - prev.offset_y;
            let elapsed_s = now.saturating_duration_since(prev.timestamp).as_secs_f32();
            if distance < -HEADER_REVEAL_DELTA_PX {
                // 底部回弹不误触发顶栏恢复。
                let next_accum = 0.0;
                sample.replace(Some(ScrollSample {
                    offset_y: y,
                    timestamp: now,
                    near_bottom,
                    down_accum: next_accum,
                }));
                if !(prev.near_bottom && near_bottom) && header_hidden.get_untracked() {
                    header_hidden.set(false);
                }
                return;
            }

            if distance > 0.0 && y > 48.0 {
                let mut down_accum = prev.down_accum + distance;
                let velocity = if elapsed_s > 0.0005 {
                    distance / elapsed_s
                } else {
                    0.0
                };
                if velocity >= HEADER_HIDE_VELOCITY_PX_PER_SEC || down_accum >= HEADER_HIDE_ACCUM_PX
                {
                    down_accum = 0.0;
                    if !header_hidden.get_untracked() {
                        header_hidden.set(true);
                    }
                }
                sample.replace(Some(ScrollSample {
                    offset_y: y,
                    timestamp: now,
                    near_bottom,
                    down_accum,
                }));
            } else {
                sample.replace(Some(ScrollSample {
                    offset_y: y,
                    timestamp: now,
                    near_bottom,
                    down_accum: prev.down_accum,
                }));
            }
        })
        .child(
            tab_bar_demo_body()
                .child(
                    section_desc(
                        "跨平台底部导航栏与顶栏隐藏",
                        "底栏固定贴在页面最底部。顶栏采用绝对定位悬浮叠层，通过位移与透明度平滑隐藏，避免滚动中触发布局跳动或抖动。",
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
                                            format!(
                                                "当前页签：{}（下标 {}）· 顶栏：{}",
                                                current_name(),
                                                selected.get(),
                                                if header_hidden.get() {
                                                    "已隐藏"
                                                } else {
                                                    "已显示"
                                                }
                                            )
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
                                                .child(
                                                    ui::tabs_trigger()
                                                        .value("native")
                                                        .child("系统原生"),
                                                )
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
                                    )
                                    .child(
                                        ui::button()
                                            .variant(move || {
                                                if auto_hide_enabled.get() {
                                                    ui::ButtonVariant::Default
                                                } else {
                                                    ui::ButtonVariant::Outline
                                                }
                                            })
                                            .size(ui::Size::Sm)
                                            .on_press(move |_: &ui::PressEvent| {
                                                auto_hide_enabled.update(|v| *v = !*v);
                                            })
                                            .child(text(move || {
                                                if auto_hide_enabled.get() {
                                                    "关闭滚动隐藏顶栏"
                                                } else {
                                                    "开启滚动隐藏顶栏"
                                                }
                                            })),
                                    ),
                            ),
                    ),
                )
                .child(section("滚动测试区域").child(ui::card_content().child(feed))),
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
        .child(auto_hide_header().hidden(header_hidden))
        .child(bottom)
}
