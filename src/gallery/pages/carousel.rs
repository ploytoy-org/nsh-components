//! Carousel 示例页面：
//! - 演示面向图片/视频附件预览与卡片画廊的跨平台轮播组件（手势滑动、吸附分页、前后按钮、指示点、无缝循环）。

use crate::{
    gallery::{note, row, section_desc},
    theme::theme,
    ui,
};
use nsh_core::prelude::*;

const MEDIA_SLIDES: &[(&str, &str, u32)] = &[
    ("建筑手稿.png", "1 / 4 · 2048 × 1365 · 高清原图", 0x2563eb),
    ("白板草图.jpg", "2 / 4 · 1920 × 1080 · 会议记录", 0x059669),
    ("演示录屏.mp4", "3 / 4 · 00:42 · 交互动效演示", 0x7c3aed),
    ("配色色板.svg", "4 / 4 · 矢量图 · 主题规范", 0xd97706),
];

pub fn render() -> impl IntoElement {
    let index = signal(0_u32);
    let looping = signal(false);
    let dragging = signal(false);

    view().gap_4().child(
        section_desc(
            "画廊轮播（Carousel）",
            "支持手指滑动吸附、桌面端滚轮/方向键翻页、上一项/下一项按钮与分页指示点，可用于笔记图片/视频附件浏览。",
        )
        .child(
            ui::card_content()
                .gap_3()
                .child(
                    row()
                        .child(
                            ui::button()
                                .variant(move || {
                                    if looping.get() {
                                        ui::ButtonVariant::Default
                                    } else {
                                        ui::ButtonVariant::Outline
                                    }
                                })
                                .size(ui::Size::Sm)
                                .on_press(move |_: &_| {
                                    looping.update(|v| *v = !*v);
                                })
                                .child(text(move || {
                                    if looping.get() {
                                        "无缝循环：开"
                                    } else {
                                        "无缝循环：关"
                                    }
                                })),
                        )
                        .child(note(move || {
                            let idx = (index.get() as usize).min(MEDIA_SLIDES.len() - 1);
                            format!(
                                "当前：{}/{}（{}）{}",
                                idx + 1,
                                MEDIA_SLIDES.len(),
                                MEDIA_SLIDES[idx].0,
                                if dragging.get() { " · 拖动中" } else { "" }
                            )
                        })),
                )
                .child(dynamic(move || {
                    let is_loop = looping.get();
                    ui::carousel()
                        .index(move || Some(index.get()))
                        .looping(is_loop)
                        .accessibility_label("媒体附件画廊")
                        .on_change(move |next: &u32| index.set(*next))
                        .on_drag_start(move || dragging.set(true))
                        .on_drag_end(move || dragging.set(false))
                        .child(
                            view()
                                .relative()
                                .w_full()
                                .rounded(px(14.))
                                .overflow_hidden()
                                .child(
                                    ui::carousel_content().h(px(200.)).children(
                                        MEDIA_SLIDES.iter().map(|&(title, meta, accent)| {
                                            ui::carousel_item().h(px(200.)).child(
                                                view()
                                                    .w_full()
                                                    .h_full()
                                                    .p_4()
                                                    .justify_between()
                                                    .bg(rgb(accent))
                                                    .child(
                                                        view()
                                                            .self_start()
                                                            .px_2()
                                                            .py(px(3.))
                                                            .rounded_full()
                                                            .bg(rgba(0x00000044))
                                                            .child(
                                                                text(meta)
                                                                    .text_size(px(11.))
                                                                    .text_color(rgb(0xffffff)),
                                                            ),
                                                    )
                                                    .child(
                                                        view()
                                                            .gap(px(4.))
                                                            .child(
                                                                text(title)
                                                                    .text_size(px(20.))
                                                                    .font_weight(
                                                                        FontWeight::SEMIBOLD,
                                                                    )
                                                                    .text_color(rgb(0xffffff)),
                                                            )
                                                            .child(
                                                                text("左右滑动或点击两侧箭头切换")
                                                                    .text_size(px(12.))
                                                                    .text_color(rgba(0xffffffcc)),
                                                            ),
                                                    ),
                                            )
                                        }),
                                    ),
                                )
                                .child(
                                    view()
                                        .absolute()
                                        .left(px(10.))
                                        .top(px(83.))
                                        .child(ui::carousel_previous()),
                                )
                                .child(
                                    view()
                                        .absolute()
                                        .right(px(10.))
                                        .top(px(83.))
                                        .child(ui::carousel_next()),
                                ),
                        )
                        .child(
                            ui::carousel_pagination()
                                .accessibility_label("画廊分页")
                                .children((0..MEDIA_SLIDES.len() as u32).map(
                                    ui::carousel_pagination_item,
                                )),
                        )
                        .into_element()
                }))
                .child(note(move || {
                    let idx = (index.get() as usize).min(MEDIA_SLIDES.len() - 1);
                    format!("附件详情：{}", MEDIA_SLIDES[idx].1)
                }))
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .children(MEDIA_SLIDES.iter().enumerate().map(|(i, &(title, _, _))| {
                            ui::button()
                                .variant(move || {
                                    if index.get() as usize == i {
                                        ui::ButtonVariant::Secondary
                                    } else {
                                        ui::ButtonVariant::Outline
                                    }
                                })
                                .size(ui::Size::Sm)
                                .on_press(move |_: &_| index.set(i as u32))
                                .child(title)
                        })),
                )
                .text_color(|| theme().foreground),
        ),
    )
}
