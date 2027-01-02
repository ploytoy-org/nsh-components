//! FloatingActionButton 示例页面：展示分平台/分 iOS 版本自适应的悬浮主操作按钮。

use crate::gallery::{note, page_bg, row, safe_horizontal, section_desc};
use crate::{theme::theme, ui};
use nsh_core::prelude::*;

const COMPOSE_SVG: &str = concat!(
    "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' ",
    "stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'>",
    "<path d='M12 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7'/>",
    "<path d='M18.375 2.625a1 1 0 0 1 3 3l-9.013 9.014a2 2 0 0 1-.853.505l-2.873.84a.5.5 0 0 1-.62-.62l.84-2.873a2 2 0 0 1 .506-.852z'/>",
    "</svg>"
);

pub fn render() -> impl IntoElement {
    let count = signal(0u32);
    let disabled = signal(false);
    let use_compose = signal(true);
    let glass_prominent = signal(false);
    let show_overlay = signal(true);

    let toggle_controls = section_desc(
        "悬浮主操作按钮（FAB）",
        "iOS 26+ 默认呈现透明 Glass 液态玻璃圆钮（可选 ProminentGlass 强调态），iOS 15~18 回退主题色实心圆钮并叠加安全区，Android / 桌面端渲染主题主色圆形按钮配白色矢量图标。",
    )
    .child(
        ui::card_content()
            .gap_3()
            .child(
                row()
                    .child(
                        ui::button()
                            .size(ui::Size::Sm)
                            .variant(ui::ButtonVariant::Outline)
                            .on_press(move |_: &_| use_compose.update(|v| *v = !*v))
                            .child(text(move || {
                                if use_compose.get() {
                                    "当前图标：新建笔记（SVG）"
                                } else {
                                    "当前图标：加号（IconName）"
                                }
                            })),
                    )
                    .when(ui::ios_glass_available(), |r| {
                        r.child(
                            ui::button()
                                .size(ui::Size::Sm)
                                .variant(ui::ButtonVariant::Outline)
                                .on_press(move |_: &_| glass_prominent.update(|v| *v = !*v))
                                .child(text(move || {
                                    if glass_prominent.get() {
                                        "玻璃样式：强调 Prominent"
                                    } else {
                                        "玻璃样式：透明 Glass"
                                    }
                                })),
                        )
                    })
                    .child(
                        ui::button()
                            .size(ui::Size::Sm)
                            .variant(ui::ButtonVariant::Outline)
                            .on_press(move |_: &_| disabled.update(|v| *v = !*v))
                            .child(text(move || {
                                if disabled.get() { "恢复可用" } else { "禁用按钮" }
                            })),
                    )
                    .child(
                        ui::button()
                            .size(ui::Size::Sm)
                            .variant(ui::ButtonVariant::Outline)
                            .on_press(move |_: &_| show_overlay.update(|v| *v = !*v))
                            .child(text(move || {
                                if show_overlay.get() {
                                    "隐藏右下角悬浮"
                                } else {
                                    "显示右下角悬浮"
                                }
                            })),
                    ),
            )
            .child(note(move || format!("已触发新建次数：{}", count.get()))),
    );

    let inline_preview = section_desc(
        "内联尺寸预览",
        "设置 positioned(false) 后可直接嵌入自定义容器或工具区。",
    )
    .child(
        ui::card_content().child(
            row()
                .child(
                    ui::floating_action_button(
                        ui::FabIcon::Svg(COMPOSE_SVG),
                        "新建笔记",
                        move || count.update(|n| *n += 1),
                    )
                    .symbol("square.and.pencil")
                    .positioned(false),
                )
                .child(
                    ui::floating_action_button(ui::IconName::Plus, "快速添加", move || {
                        count.update(|n| *n += 1)
                    })
                    .symbol("plus")
                    .size(px(44.))
                    .icon_size(px(20.))
                    .positioned(false),
                ),
        ),
    );

    view()
        .relative()
        .flex_1()
        .bg(page_bg)
        .child(
            scroll().flex_1().child(
                safe_horizontal().padding(px(16.)).bottom_safe(true).child(
                    view()
                        .pt_4()
                        .pb(px(120.))
                        .gap_4()
                        .child(toggle_controls)
                        .child(inline_preview)
                        .child(
                            ui::card().child(
                                ui::card_content().child(
                                    text("向下滚动观察右下角 FAB 保持悬浮定位与清晰对比度。")
                                        .text_color(|| theme().muted_foreground)
                                        .text_size(px(13.)),
                                ),
                            ),
                        ),
                ),
            ),
        )
        .child(dynamic(move || {
            if !show_overlay.get() {
                return view().hidden().into_element();
            }
            let icon = if use_compose.get() {
                ui::FabIcon::Svg(COMPOSE_SVG)
            } else {
                ui::FabIcon::Icon(ui::IconName::Plus)
            };
            let symbol = if use_compose.get() {
                "square.and.pencil"
            } else {
                "plus"
            };
            ui::floating_action_button(icon, "新建笔记", move || count.update(|n| *n += 1))
                .symbol(symbol)
                .glass_prominent(glass_prominent.get())
                .above_tab_bar(false)
                .disabled(disabled.get())
                .into_element()
        }))
}

/// 嵌入在「组件总览」中的内联预览（不挂载全屏悬浮层）。
pub fn render_inline() -> impl IntoElement {
    let count = signal(0u32);
    section_desc("FloatingActionButton", "跨平台自适应悬浮主操作按钮。").child(
        ui::card_content()
            .gap_2()
            .child(
                row()
                    .child(
                        ui::floating_action_button(
                            ui::FabIcon::Svg(COMPOSE_SVG),
                            "新建笔记",
                            move || count.update(|n| *n += 1),
                        )
                        .symbol("square.and.pencil")
                        .positioned(false),
                    )
                    .child(
                        ui::floating_action_button(ui::IconName::Plus, "添加", move || {
                            count.update(|n| *n += 1)
                        })
                        .symbol("plus")
                        .positioned(false),
                    ),
            )
            .child(note(move || format!("已点击 {} 次", count.get()))),
    )
}
