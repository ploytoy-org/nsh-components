use crate::{
    gallery::{GalleryHeaderState, note, page_bg, row, section, section_desc},
    theme::theme,
    ui::{self, TabBarAccessory, TabBarAccessoryAction, TabBarItem, TabIcon, TabLabelVisibility},
};
use nsh_core::prelude::*;
use std::time::Instant;

const DOC_SVG: &str = "<svg viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><path d='M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z'/><path d='M14 2v6h6'/></svg>";
const SEARCH_SVG: &str = "<svg viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><circle cx='11' cy='11' r='8'/><path d='m21 21-4.3-4.3'/></svg>";
const FOLDER_SVG: &str = "<svg viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><path d='M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z'/></svg>";
const SETTINGS_SVG: &str = "<svg viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><circle cx='12' cy='12' r='3'/><path d='M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.604.852.997 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z'/></svg>";
const MUSIC_SVG: &str = "<svg viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><path d='M9 18V5l12-2v13'/><circle cx='6' cy='18' r='3'/><circle cx='18' cy='16' r='3'/></svg>";
const PLAY_SVG: &str =
    "<svg viewBox='0 0 24 24' fill='currentColor'><polygon points='6 4 20 12 6 20 6 4'/></svg>";
const PAUSE_SVG: &str = "<svg viewBox='0 0 24 24' fill='currentColor'><rect x='6' y='4' width='4' height='16' rx='1'/><rect x='14' y='4' width='4' height='16' rx='1'/></svg>";
const NEXT_SVG: &str = "<svg viewBox='0 0 24 24' fill='currentColor'><polygon points='5 4 15 12 5 20 5 4'/><rect x='17' y='5' width='2.5' height='14' rx='1'/></svg>";

const DEMO_TRACKS: &[(&str, &str)] = &[
    ("夜曲", "Robin Radio · 播放列表"),
    ("晴天", "Robin Radio · 每日推荐"),
    ("星晴", "Robin Radio · 离线缓存"),
];

const HEADER_HIDE_VELOCITY_PX_PER_SEC: f32 = 700.0;
const HEADER_HIDE_ACCUM_PX: f32 = 56.0;
const HEADER_REVEAL_DELTA_PX: f32 = 4.0;
const HEADER_BOTTOM_GUARD_PX: f32 = 24.0;
const HEADER_TOP_THRESHOLD_PX: f32 = 12.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum AutoHideMode {
    /// 上滑即现：下滑隐藏，任意位置回滑即刻恢复，底部回弹防误触。
    RevealOnScrollUp,
    /// 回顶显示：离开顶部即隐藏，仅滑回顶部时重新显示。
    RevealAtTopOnly,
}

#[derive(Clone, Copy)]
struct ScrollSample {
    offset_y: f32,
    timestamp: Instant,
    near_bottom: bool,
    down_accum: f32,
}

#[derive(Debug, Clone, PartialEq, Props)]
struct TabBarDemoBodyProps {
    status_bar_hidden: Prop<bool>,
    has_accessory: Prop<bool>,
    children: Prop<Children>,
}

#[component]
fn TabBarDemoBody(props: TabBarDemoBodyProps, cx: Scope<NoEvent>) -> impl IntoElement {
    // 同步隐藏状态栏时系统 insets.top 会减小，隐藏期间冻结顶部留白可彻底避免 Scroll 内容跳动；
    // 状态栏可见且发生横竖屏旋转时，自动跟随最新 insets.top。
    let status_bar_hidden = props.status_bar_hidden;
    let has_accessory = props.has_accessory;
    let stable_top = signal(0.0_f32);
    effect(move || {
        let top = cx.insets().top.0;
        let hidden = status_bar_hidden.get();
        if !hidden {
            if top > 0.0 || stable_top.get_untracked() == 0.0 {
                stable_top.set(top);
            }
        } else if top > stable_top.get_untracked() {
            stable_top.set(top);
        }
    });
    view()
        .pt(move || px(stable_top.get()) + px(12.))
        .pl(move || cx.insets().left + px(16.))
        .pr(move || cx.insets().right + px(16.))
        .pb(move || {
            cx.insets().bottom
                + if has_accessory.get() {
                    px(176.)
                } else {
                    px(120.)
                }
        })
        .gap_4()
        .child(props.children)
}

pub fn render() -> impl IntoElement {
    let selected = signal(0_u32);
    let show_workspaces = signal(true);
    let hide_labels = signal(false);
    let hidden = signal(false);
    let fallback_mode = signal(!ui::uses_native_tab_bar());
    // iOS 26+ 原生 UITabBarController 滚动收起与底部附属条配置
    let minimize_on_scroll = signal(ui::supports_native_tab_bar_controller());
    let search_prominent = signal(false);
    let show_accessory = signal(true);
    let is_playing = signal(false);
    let track_index = signal(0_usize);
    let accessory_status = signal(SharedString::from("点按附属条或右侧按钮测试交互"));
    // 默认开启滚动自动隐藏顶栏与同步隐藏状态栏。
    let auto_hide_enabled = signal(true);
    let hide_mode = signal(AutoHideMode::RevealOnScrollUp);
    let sync_status_bar = signal(true);
    let header_state = use_context::<GalleryHeaderState>().unwrap_or_else(|| GalleryHeaderState {
        hidden: signal(false),
        status_bar_hidden: signal(false),
    });
    let header_hidden = header_state.hidden;
    let status_bar_hidden = header_state.status_bar_hidden;
    let sample = stored(None::<ScrollSample>);

    effect(move || {
        if !auto_hide_enabled.get() {
            sample.replace(None);
            header_hidden.set(false);
            status_bar_hidden.set(false);
        }
    });
    effect(move || {
        let should_hide_status =
            auto_hide_enabled.get() && sync_status_bar.get() && header_hidden.get();
        if status_bar_hidden.get_untracked() != should_hide_status {
            status_bar_hidden.set(should_hide_status);
        }
    });
    nsh_core::element::cleanup(move || {
        header_hidden.set(false);
        status_bar_hidden.set(false);
    });

    let current_name = move || {
        let mut names = vec!["笔记"];
        if show_workspaces.get() {
            names.push("工作区");
        }
        names.push("设置");
        names.push("搜索");
        let idx = selected.get() as usize;
        names.get(idx).copied().unwrap_or("无")
    };

    let build_items = move || {
        let mut items = vec![
            TabBarItem::new("笔记")
                .icon(TabIcon::svg_with_fallback(DOC_SVG, "doc.text"))
                .selected_icon(TabIcon::svg_with_fallback(DOC_SVG, "doc.text.fill")),
        ];
        if show_workspaces.get() {
            items.push(
                TabBarItem::new("工作区")
                    .icon(TabIcon::svg_with_fallback(FOLDER_SVG, "folder"))
                    .selected_icon(TabIcon::svg_with_fallback(FOLDER_SVG, "folder.fill")),
            );
        }
        items.push(
            TabBarItem::new("设置")
                .icon(TabIcon::svg_with_fallback(SETTINGS_SVG, "gearshape"))
                .selected_icon(TabIcon::svg_with_fallback(SETTINGS_SVG, "gearshape.fill")),
        );
        items.push(
            TabBarItem::new("搜索")
                .icon(TabIcon::svg_with_fallback(SEARCH_SVG, "magnifyingglass"))
                .badge("3"),
        );
        items
    };

    let build_accessory = move || {
        if !show_accessory.get() {
            return None;
        }
        let (title, subtitle) = DEMO_TRACKS[track_index.get() % DEMO_TRACKS.len()];
        let playing = is_playing.get();
        let play_action =
            TabBarAccessoryAction::new("toggle-play", if playing { "暂停" } else { "播放" }).icon(
                if playing {
                    TabIcon::svg_with_fallback(PAUSE_SVG, "pause.fill")
                } else {
                    TabIcon::svg_with_fallback(PLAY_SVG, "play.fill")
                },
            );
        let next_action = TabBarAccessoryAction::new("next", "下一曲")
            .icon(TabIcon::svg_with_fallback(NEXT_SVG, "forward.fill"));
        Some(
            TabBarAccessory::new(if playing {
                format!("正在播放 · {title}")
            } else {
                format!("未在播放 · {title}")
            })
            .subtitle(subtitle)
            .icon(TabIcon::svg_with_fallback(MUSIC_SVG, "music.note"))
            .action(play_action)
            .action(next_action),
        )
    };

    let search_tab_idx = move || {
        if minimize_on_scroll.get() {
            Some(if show_workspaces.get() { 3_u32 } else { 2_u32 })
        } else {
            None
        }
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
                    text("默认已开启滚动隐藏顶栏：支持「上滑即现」与「回顶显示」两种模式，并可同步隐藏系统状态栏。")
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
            if hide_mode.get_untracked() == AutoHideMode::RevealAtTopOnly {
                sample.replace(None);
                let should_hide = y > HEADER_TOP_THRESHOLD_PX;
                if header_hidden.get_untracked() != should_hide {
                    header_hidden.set(should_hide);
                }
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
                sample.replace(Some(ScrollSample {
                    offset_y: y,
                    timestamp: now,
                    near_bottom,
                    down_accum: 0.0,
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
                .status_bar_hidden(status_bar_hidden)
                .has_accessory(show_accessory)
                .child(
                    section_desc(
                        "跨平台底部导航栏与顶栏隐藏",
                        "默认开启滚动隐藏顶栏：iOS 26+ 保留系统液态玻璃返回按钮与可交互标题胶囊，iOS 26 以下与 Android 使用半透明圆底悬浮返回按钮；可切换「上滑即现 / 回顶显示」并同步隐藏状态栏。",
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
                                                "当前页签：{} · 顶栏：{} · 状态栏：{}",
                                                current_name(),
                                                if header_hidden.get() {
                                                    "已隐藏"
                                                } else {
                                                    "已显示"
                                                },
                                                if status_bar_hidden.get() {
                                                    "已隐藏"
                                                } else {
                                                    "已显示"
                                                }
                                            )
                                        })
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(note(move || {
                                        let mode_desc = match hide_mode.get() {
                                            AutoHideMode::RevealOnScrollUp => "上滑即现",
                                            AutoHideMode::RevealAtTopOnly => "回顶显示",
                                        };
                                        let bar_desc = if fallback_mode.get() {
                                            "胶囊回退"
                                        } else if ui::supports_native_tab_bar_controller()
                                            && (minimize_on_scroll.get() || show_accessory.get())
                                        {
                                            "原生 UITabBarController"
                                        } else {
                                            "系统原生"
                                        };
                                        format!("底栏：{bar_desc} · 隐藏模式：{mode_desc}")
                                    }))
                                    .child(note(move || accessory_status.get())),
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
                                ui::tabs()
                                    .value(move || {
                                        Some(
                                            match hide_mode.get() {
                                                AutoHideMode::RevealOnScrollUp => "scroll-up",
                                                AutoHideMode::RevealAtTopOnly => "top-only",
                                            }
                                            .into(),
                                        )
                                    })
                                    .on_change(move |mode: &SharedString| {
                                        let next = if mode.as_str() == "top-only" {
                                            AutoHideMode::RevealAtTopOnly
                                        } else {
                                            AutoHideMode::RevealOnScrollUp
                                        };
                                        sample.replace(None);
                                        hide_mode.set(next);
                                    })
                                    .child(
                                        ui::tabs_list()
                                            .size(ui::Size::Sm)
                                            .accessibility_label("顶栏隐藏模式")
                                            .child(
                                                ui::tabs_trigger()
                                                    .value("scroll-up")
                                                    .child("上滑即现"),
                                            )
                                            .child(
                                                ui::tabs_trigger()
                                                    .value("top-only")
                                                    .child("回顶显示"),
                                            ),
                                    ),
                            )
                            .child(
                                row()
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
                                                    "滚动隐藏顶栏：开"
                                                } else {
                                                    "滚动隐藏顶栏：关"
                                                }
                                            })),
                                    )
                                    .child(
                                        ui::button()
                                            .variant(move || {
                                                if auto_hide_enabled.get() && sync_status_bar.get()
                                                {
                                                    ui::ButtonVariant::Default
                                                } else {
                                                    ui::ButtonVariant::Outline
                                                }
                                            })
                                            .disabled(move || !auto_hide_enabled.get())
                                            .size(ui::Size::Sm)
                                            .on_press(move |_: &ui::PressEvent| {
                                                sync_status_bar.update(|v| *v = !*v);
                                            })
                                            .child(text(move || {
                                                if sync_status_bar.get() {
                                                    "同步隐藏状态栏：开"
                                                } else {
                                                    "同步隐藏状态栏：关"
                                                }
                                            })),
                                    )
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
                                    .when(ui::supports_native_tab_bar_controller(), |v| {
                                        v.child(
                                            ui::button()
                                                .variant(move || {
                                                    if minimize_on_scroll.get() {
                                                        ui::ButtonVariant::Default
                                                    } else {
                                                        ui::ButtonVariant::Outline
                                                    }
                                                })
                                                .size(ui::Size::Sm)
                                                .on_press(move |_: &ui::PressEvent| {
                                                    minimize_on_scroll.update(|v| *v = !*v);
                                                })
                                                .child(text(move || {
                                                    if minimize_on_scroll.get() {
                                                        "滚动收起底栏：开"
                                                    } else {
                                                        "滚动收起底栏：关"
                                                    }
                                                })),
                                        )
                                        .child(
                                            ui::button()
                                                .variant(move || {
                                                    if search_prominent.get() {
                                                        ui::ButtonVariant::Default
                                                    } else {
                                                        ui::ButtonVariant::Outline
                                                    }
                                                })
                                                .size(ui::Size::Sm)
                                                .on_press(move |_: &ui::PressEvent| {
                                                    search_prominent.update(|v| *v = !*v);
                                                })
                                                .child(text(move || {
                                                    if search_prominent.get() {
                                                        "搜索：独立圆球"
                                                    } else {
                                                        "搜索：合入胶囊"
                                                    }
                                                })),
                                        )
                                    })
                                    .child(
                                        ui::button()
                                            .variant(move || {
                                                if show_accessory.get() {
                                                    ui::ButtonVariant::Default
                                                } else {
                                                    ui::ButtonVariant::Outline
                                                }
                                            })
                                            .size(ui::Size::Sm)
                                            .on_press(move |_: &ui::PressEvent| {
                                                show_accessory.update(|v| *v = !*v);
                                            })
                                            .child(text(move || {
                                                if show_accessory.get() {
                                                    "底部附属条：开"
                                                } else {
                                                    "底部附属条：关"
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
                )
                .child(section("滚动测试区域").child(ui::card_content().child(feed))),
        );

    let bottom = dynamic(move || {
        let is_fallback = fallback_mode.get();
        let use_minimize = minimize_on_scroll.get();
        let bar = ui::tab_bar()
            .fallback(is_fallback)
            .hidden(hidden)
            .minimize_on_scroll(use_minimize)
            .search_tab_index(search_tab_idx)
            .search_prominent(search_prominent)
            .accessory(build_accessory)
            .items(build_items)
            .selected_index(selected)
            .label_visibility(move || {
                if hide_labels.get() {
                    TabLabelVisibility::Hidden
                } else {
                    TabLabelVisibility::Visible
                }
            })
            .on_change(move |index: &u32| selected.set(*index))
            .on_accessory_press(move || {
                let (title, _) = DEMO_TRACKS[track_index.get_untracked() % DEMO_TRACKS.len()];
                accessory_status.set(SharedString::from(format!("点击了附属条主体：{title}")));
            })
            .on_accessory_action(move |id: &SharedString| match id.as_str() {
                "toggle-play" => {
                    is_playing.update(|p| *p = !*p);
                    let playing = is_playing.get_untracked();
                    accessory_status.set(SharedString::from(if playing {
                        "附属条动作：开始播放"
                    } else {
                        "附属条动作：已暂停"
                    }));
                }
                "next" => {
                    track_index.update(|i| *i = (*i + 1) % DEMO_TRACKS.len());
                    let (title, _) = DEMO_TRACKS[track_index.get_untracked()];
                    accessory_status.set(SharedString::from(format!("附属条动作：切歌 → {title}")));
                }
                _ => {}
            });

        // 全部平台（含 Android 原生底栏 + 悬浮附属条）均采用底部绝对定位叠层覆盖在滚动区域之上，
        // 使滚动内容可自然延伸并透出在半透明附属条与悬浮胶囊周围。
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
