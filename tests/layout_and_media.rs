#![cfg(feature = "gallery")]
use nsh_components::gallery;
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn mount_wide<C: Component<Props = ()>>() -> Headless {
    let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<C>());
    cfg.viewport = nsh_core::Size::new(px(1100.), px(780.));
    cfg.environment.os = Os::MacOs;
    cfg.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(cfg).unwrap();
    app.first_render().unwrap();
    app
}

#[component]
fn DockAreaPage() -> impl IntoElement {
    gallery::page("dock-area")
}

#[component]
fn SplitViewPage() -> impl IntoElement {
    gallery::page("split-view")
}

#[component]
fn MenuBarPage() -> impl IntoElement {
    gallery::page("menu-bar")
}

#[component]
fn CarouselPage() -> impl IntoElement {
    gallery::page("carousel")
}

#[test]
fn dock_area_controls_and_serialization() {
    let mut app = mount_wide::<DockAreaPage>();
    app.wait_for("text:架构设计.md").unwrap();
    app.wait_for("text:实时预览").unwrap();
    app.wait_for("text:文件目录").unwrap();

    app.press("text:新增笔记").unwrap();
    app.wait_for("text:新建笔记-1.md").unwrap();

    app.press("text:锁定布局").unwrap();
    app.wait_for("text:已锁定布局").unwrap();

    app.press("text:紧凑抽屉").unwrap();
    app.press("text:重置布局").unwrap();
    app.wait_for("已重置默认工作台布局").unwrap();
}

#[test]
fn split_view_columns_and_visibility() {
    let mut app = mount_wide::<SplitViewPage>();
    app.wait_for("text:我的笔记").unwrap();
    app.wait_for("text:架构设计.md").unwrap();

    app.press("text:双栏").unwrap();
    app.press("text:仅详情").unwrap();
    app.press("text:全部展开").unwrap();
    app.press("text:三栏").unwrap();
    app.wait_for("text:研发文档").unwrap();
}

#[test]
fn menu_bar_and_carousel_interactions() {
    let mut menu = mount_wide::<MenuBarPage>();
    menu.wait_for("text:原生应用菜单条（MenuBar）与 TitleBar 联动")
        .unwrap();
    menu.wait_for("text:全平台行内菜单条对照（TitleMenuBar）")
        .unwrap();

    let mut carousel = mount_wide::<CarouselPage>();
    carousel.wait_for("text:当前：1/4（建筑手稿.png）").unwrap();
    carousel.press("text:演示录屏.mp4").unwrap();
    carousel.wait_for("text:当前：3/4（演示录屏.mp4）").unwrap();
    carousel.press("text:无缝循环：关").unwrap();
    carousel.wait_for("text:无缝循环：开").unwrap();
}
