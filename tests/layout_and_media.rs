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

    app.press("text:三栏").unwrap();
    app.wait_for("text:双栏展开").unwrap();
    app.press("text:双栏展开").unwrap();
    app.press("text:仅详情").unwrap();
    app.press("text:全部展开").unwrap();
    app.press("text:双栏").unwrap();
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

#[component]
fn IosContextMenuProbe() -> impl IntoElement {
    use nsh_components::ui;
    ui::context_menu()
        .open(Some(true))
        .trigger(view().child(text("触发器")))
        .child(ui::dropdown_menu_item().test_id("item-1").child("重命名"))
        .child(ui::dropdown_menu_separator().test_id("menu-sep"))
        .child(ui::dropdown_menu_item().test_id("item-2").child("删除"))
}

#[test]
fn context_menu_separator_does_not_overflow_scroll_width_on_ios() {
    let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<IosContextMenuProbe>());
    cfg.viewport = nsh_core::Size::new(px(390.), px(844.));
    cfg.environment.os = Os::Ios;
    cfg.environment.idiom = Idiom::Phone;
    let mut app = Headless::start(cfg).unwrap();
    app.first_render().unwrap();
    app.wait_for("id:menu-sep").unwrap();

    let item = app.screen().layout("id:item-1").unwrap().unwrap().bounds;
    let sep = app.screen().layout("id:menu-sep").unwrap().unwrap().bounds;
    assert!(
        sep.origin.x >= item.origin.x - px(0.5)
            && sep.origin.x + sep.size.width <= item.origin.x + item.size.width + px(0.5),
        "分隔线不应以负边距超出菜单项边界（否则 iOS 滚动容器会出现水平轻微位移）: sep={sep:?}, item={item:?}"
    );
}

#[component]
fn OverviewProbe() -> impl IntoElement {
    gallery::page("components")
}

#[test]
fn overview_page_starts_at_top() {
    let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<OverviewProbe>());
    cfg.viewport = nsh_core::Size::new(px(390.), px(844.));
    cfg.environment.os = Os::Ios;
    cfg.environment.idiom = Idiom::Phone;
    let mut app = Headless::start(cfg).unwrap();
    app.first_render().unwrap();
    app.wait_for("text:原生扩展与自定义组件").unwrap();

    let heading = app
        .screen()
        .layout("text:原生扩展与自定义组件")
        .unwrap()
        .unwrap()
        .bounds;
    let first_title = app.screen().layout("text:Button").unwrap().unwrap().bounds;
    assert!(
        heading.origin.y >= px(0.) && heading.origin.y < px(160.),
        "组件总览打开时应位于顶部，heading={heading:?}, first_title={first_title:?}"
    );
}
