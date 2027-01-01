//! 跨平台轮播组件（`Carousel`）：
//! - 封装 `nsh_base::Carousel` 全套子组件并预置 `nsh-components` 语义主题样式；
//! - 支持手势滑动吸附、横向/纵向轴向切换、无缝循环（`looping`）、左右切换按钮、分页指示器与键盘方向键导航，
//!   适用于图片/视频画廊预览、引导页与卡片轮播等场景。

use crate::theme::theme;
pub use nsh_base::{
    Carousel, CarouselContent, CarouselContentElement, CarouselContentProps, CarouselControlProps,
    CarouselElement, CarouselEvent, CarouselItem, CarouselItemElement, CarouselItemProps,
    CarouselNext, CarouselNextElement, CarouselPagination, CarouselPaginationElement,
    CarouselPaginationItem, CarouselPaginationItemElement, CarouselPaginationItemProps,
    CarouselPaginationProps, CarouselPrevious, CarouselPreviousElement, CarouselProps,
};
use nsh_core::prelude::*;

/// 创建轮播根容器 [`CarouselElement`]。
pub fn carousel() -> CarouselElement {
    nsh_base::carousel().relative().w_full()
}

/// 创建轮播滑动轨道 [`CarouselContentElement`]。
pub fn carousel_content() -> CarouselContentElement {
    nsh_base::carousel_content().w_full()
}

/// 创建单个轮播页 [`CarouselItemElement`]。
pub fn carousel_item() -> CarouselItemElement {
    nsh_base::carousel_item().w_full()
}

/// 创建主题化的「上一项」圆形切换按钮 [`CarouselPreviousElement`]。
pub fn carousel_previous() -> CarouselPreviousElement {
    nsh_base::carousel_previous()
        .accessibility_label("上一项")
        .size(px(34.))
        .rounded_full()
        .bg(|| nsh_core::element::color(theme().card).opacity(0.9))
        .border_1()
        .border_color(|| theme().border)
        .items_center()
        .justify_center()
        .cursor(Cursor::Pointer)
        .child(
            nsh_ui::icon()
                .name(nsh_ui::IconName::ChevronLeft)
                .w(px(18.))
                .h(px(18.))
                .text_color(|| theme().foreground),
        )
}

/// 创建主题化的「下一项」圆形切换按钮 [`CarouselNextElement`]。
pub fn carousel_next() -> CarouselNextElement {
    nsh_base::carousel_next()
        .accessibility_label("下一项")
        .size(px(34.))
        .rounded_full()
        .bg(|| nsh_core::element::color(theme().card).opacity(0.9))
        .border_1()
        .border_color(|| theme().border)
        .items_center()
        .justify_center()
        .cursor(Cursor::Pointer)
        .child(
            nsh_ui::icon()
                .name(nsh_ui::IconName::ChevronRight)
                .w(px(18.))
                .h(px(18.))
                .text_color(|| theme().foreground),
        )
}

/// 创建居中分页指示器容器 [`CarouselPaginationElement`]。
pub fn carousel_pagination() -> CarouselPaginationElement {
    nsh_base::carousel_pagination()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .py_2()
}

/// 创建单个分页指示点 [`CarouselPaginationItemElement`]（选中态自动高亮为主色）。
pub fn carousel_pagination_item(index: u32) -> CarouselPaginationItemElement {
    nsh_base::carousel_pagination_item()
        .index(index)
        .accessibility_label(format!("第 {} 项", index + 1))
        .app_class("h-2 w-2 rounded-full bg-muted-foreground/30 selected:w-5 selected:bg-primary")
        .cursor(Cursor::Pointer)
}
