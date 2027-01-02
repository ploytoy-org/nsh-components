#![cfg(feature = "gallery")]
use nsh_components::{core::prelude::*, gallery};
use nsh_core::platform::{Idiom, Os};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

#[component]
fn Browser() -> impl IntoElement {
    gallery::home()
}

#[test]
fn distinct_routes() {
    let keys = gallery::CATALOG
        .iter()
        .map(|e| e.0)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(keys.len(), 74);
    assert_eq!(gallery::CATALOG.len(), 74);
    for required in [
        "carousel",
        "dock-area",
        "floating-action-button",
        "menu-bar",
        "selection-toolbar",
        "split-view",
        "tab-bar",
        "toolbar",
        "tabs",
        "title-bar",
        "nsh-tabs",
        "dropdown",
        "dropdown-menu",
        "native-list",
        "native-dialog",
        "native-sheet",
        "glass-effect",
        "color-picker",
        "link",
        "search-field",
        "button",
        "data-table",
        "command",
        "tree",
        "resizable-panel-group",
        "toaster",
    ] {
        assert!(keys.contains(required), "missing catalog route: {required}");
    }
    for removed in [
        "close-button",
        "tag-group",
        "text",
        "surface",
        "pressable-feedback",
        "scroll-shadow",
        "input-otp",
        "menubar",
    ] {
        assert!(
            !keys.contains(removed),
            "deleted route still present: {removed}"
        );
    }
}

#[test]
fn desktop_header_round_trip() {
    let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<Browser>());
    cfg.viewport = nsh_core::Size::new(px(420.), px(2400.));
    cfg.environment.os = Os::MacOs;
    cfg.environment.idiom = Idiom::Desktop;
    let mut app = Headless::start(cfg).unwrap();
    app.first_render().unwrap();

    // 调试首页对标 rn-ui-kit 结构
    app.wait_for("text:调试分区").unwrap();
    app.wait_for("text:组件示例").unwrap();
    app.wait_for("text:组件总览").unwrap();
    app.wait_for("text:关于").unwrap();
    app.wait_for("text:主题切换").unwrap();

    // 进入「组件示例」并确认两组标题与往返多个组件详情页
    app.press("text:组件示例").unwrap();
    app.wait_for("text:原生扩展与自定义组件").unwrap();
    app.wait_for("text:NSH 官方组件").unwrap();
    app.wait_for("text:NativeList").unwrap();
    for title in ["NativeList", "Button", "Checkbox"] {
        app.press(&format!("text:{title}")).unwrap();
        app.wait_for("text:返回").unwrap();
        if title == "NativeList" {
            app.press("text:导航").unwrap();
            app.wait_for("text:工作区详情").unwrap();
            assert!(!app.screen().shows("返回列表"));
            app.press("text:返回").unwrap();
            app.wait_for("text:成员").unwrap();
        }
        app.press("text:返回").unwrap();
        app.wait_for("text:NativeList").unwrap();
    }
    // 返回调试首页
    app.press("text:返回").unwrap();
    app.wait_for("text:调试分区").unwrap();

    // 进入其他调试分区与主题切换
    for (entry, expected) in [
        ("组件总览", "原生扩展与自定义组件"),
        ("关于", "运行环境"),
        ("主题切换", "主题模式"),
    ] {
        app.press(&format!("text:{entry}")).unwrap();
        app.wait_for(&format!("text:{expected}")).unwrap();
        app.press("text:返回").unwrap();
        app.wait_for("text:调试分区").unwrap();
    }

    // 面板模式：以 NativeSheet 打开调试首页并关闭
    app.press("text:以 NativeSheet 打开调试首页").unwrap();
    app.wait_for("text:关闭").unwrap();
    app.press("text:关闭").unwrap();
    app.wait_for("text:以 NativeSheet 打开调试首页").unwrap();
}

#[test]
fn android_sheet_sections_reopen_with_current_content() {
    let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<Browser>());
    cfg.viewport = nsh_core::Size::new(px(420.), px(1000.));
    cfg.environment.os = Os::Android;
    cfg.environment.idiom = Idiom::Phone;
    let mut app = Headless::start(cfg).unwrap();
    app.first_render().unwrap();
    app.press("text:分区嵌套 NativeSheet").unwrap();
    for (entry, expected) in [
        ("主题切换", "主题模式"),
        ("关于", "运行环境"),
        ("组件示例", "NativeList"),
    ] {
        app.press(&format!("text:{entry}")).unwrap();
        app.wait_for(&format!("text:{expected}")).unwrap();
        if entry == "组件示例" {
            app.press("text:NativeList").unwrap();
            app.press("text:导航").unwrap();
            app.wait_for("text:工作区详情").unwrap();
            app.back().unwrap();
            app.wait_for("text:成员").unwrap();
            app.back().unwrap();
            app.wait_for("text:NativeList").unwrap();
        }
        app.back().unwrap();
        app.wait_for("text:调试分区").unwrap();
    }
}

#[test]
fn android_gallery_sheet_stretch_matches_page_in_both_themes() {
    use nsh_core::{MountItem, platform::ColorScheme};
    use std::sync::{Arc, Mutex};

    for (scheme, expected) in [
        (ColorScheme::Light, 0xf2f2f7ff),
        (ColorScheme::Dark, 0x000000ff),
    ] {
        for nested in [false, true] {
            let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<Browser>());
            cfg.viewport = nsh_core::Size::new(px(420.), px(1000.));
            cfg.environment.os = Os::Android;
            cfg.environment.idiom = Idiom::Phone;
            cfg.environment.color_scheme = scheme;
            cfg.clock = nsh_engine::Clock::manual(std::time::SystemTime::now());
            let mut app = Headless::start(cfg).unwrap();
            let fill = Arc::new(Mutex::new(None));
            let observed = fill.clone();
            app.observe(move |_, batch| {
                for item in &batch.items {
                    if let MountItem::ViewStyle { style, .. } = item
                        && let Some(effects) = &style.effects
                        && let Some(shadow) = effects
                            .box_shadows
                            .iter()
                            .find(|s| s.offset_y >= px(41.9) && s.blur == px(0.))
                    {
                        *observed.lock().unwrap() =
                            Some((style.background_color.0, shadow.color.0));
                    }
                }
            });
            app.first_render().unwrap();
            if nested {
                app.press("text:分区嵌套 NativeSheet").unwrap();
                app.press("text:组件示例").unwrap();
            } else {
                app.press("text:以 NativeSheet 打开调试首页").unwrap();
            }
            app.run_for(std::time::Duration::from_millis(400)).unwrap();
            assert_eq!(
                *fill.lock().unwrap(),
                Some((expected, expected)),
                "{scheme:?}, nested={nested}"
            );
        }
    }
}

#[test]
fn desktop_and_web_headers_follow_the_visible_page() {
    check_gallery_headers(false);
}

#[test]
fn desktop_and_web_sheet_grabber_track_the_visible_page_header() {
    check_gallery_headers(true);
}

fn check_gallery_headers(in_sheet: bool) {
    use nsh_core::{MountItem, platform::ColorScheme};
    use std::{
        collections::HashMap,
        sync::{Arc, Mutex},
        time::Duration,
    };

    for (os, idiom) in [
        (Os::Web, Idiom::Desktop),
        (Os::Web, Idiom::Phone),
        (Os::MacOs, Idiom::Desktop),
        (Os::Windows, Idiom::Desktop),
        (Os::Linux, Idiom::Desktop),
    ] {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<Browser>());
        cfg.viewport = nsh_core::Size::new(px(400.), px(580.));
        cfg.environment.os = os;
        cfg.environment.idiom = idiom;
        cfg.environment.color_scheme = ColorScheme::Light;
        cfg.clock = nsh_engine::Clock::manual(std::time::SystemTime::now());
        let mut app = Headless::start(cfg).unwrap();
        let fills = Arc::new(Mutex::new(HashMap::new()));
        let borders = Arc::new(Mutex::new(HashMap::new()));
        let observed = fills.clone();
        let observed_borders = borders.clone();
        app.observe(move |_, batch| {
            for item in &batch.items {
                if let MountItem::ViewStyle { id, style } = item {
                    observed
                        .lock()
                        .unwrap()
                        .insert(*id, style.background_color.0);
                    observed_borders
                        .lock()
                        .unwrap()
                        .insert(*id, style.borders.colors[2].0);
                }
            }
        });
        app.first_render().unwrap();
        if in_sheet {
            app.press("text:分区嵌套 NativeSheet").unwrap();
        }
        app.press("text:组件示例").unwrap();
        let check = |app: &mut Headless, expected: u32, expect_border: bool| {
            app.run_for(Duration::from_millis(450)).unwrap();
            let nodes = app.screen().layout_nodes();
            let fills = fills.lock().unwrap();
            let borders = borders.lock().unwrap();
            // 普通导航栏在窗口顶部，面板导航栏紧邻同色抓手。
            let header_y = if in_sheet {
                let grabber = nodes
                    .iter()
                    .find(|n| {
                        !n.hidden
                            && n.bounds.size == nsh_core::Size::new(px(400.), px(24.))
                            && fills.get(&n.id).is_some_and(|c| *c != 0)
                    })
                    .unwrap();
                assert_eq!(fills[&grabber.id], expected, "{os:?} {idiom:?}");
                grabber.bounds.origin.y + grabber.bounds.size.height
            } else {
                px(0.)
            };
            let header = nodes
                .iter()
                .find(|n| {
                    !n.hidden
                        && n.bounds.origin.y == header_y
                        && n.bounds.size.width == px(400.)
                        && n.bounds.size.height < px(60.)
                        && fills.get(&n.id).is_some_and(|c| *c != 0)
                })
                .unwrap();
            assert_eq!(fills[&header.id], expected, "{os:?} {idiom:?}");
            let border_alpha = borders.get(&header.id).copied().unwrap_or(0) & 0xff;
            if expect_border {
                assert!(
                    border_alpha > 0,
                    "滚动后标题栏下边缘线应显示: {os:?} {idiom:?} border={:#x}",
                    borders.get(&header.id).copied().unwrap_or(0)
                );
            } else {
                assert_eq!(
                    border_alpha,
                    0,
                    "顶部透明标题栏下边缘线应隐藏: {os:?} {idiom:?} border={:#x}",
                    borders.get(&header.id).copied().unwrap_or(0)
                );
            }
        };
        check(&mut app, 0xf2f2f7ff, false);
        app.scroll("text:ContextMenu", px(130.)).unwrap();
        check(&mut app, 0xffffffff, true);
        app.press("text:Dropdown").unwrap();
        check(&mut app, 0xf2f2f7ff, false);
        app.scroll("text:Dropdown 示例", px(100.)).unwrap();
        check(&mut app, 0xffffffff, true);
        app.press("text:返回").unwrap();
        check(&mut app, 0xffffffff, true);
        app.scroll("text:Dropdown", px(-150.)).unwrap();
        check(&mut app, 0xf2f2f7ff, false);
        app.set_environment("深色模式", |e| e.color_scheme = ColorScheme::Dark)
            .unwrap();
        check(&mut app, 0x000000ff, false);
    }
}

#[test]
fn native_sheet_list_demo_defaults_to_transparent_header_and_synced_grabber() {
    use nsh_core::{MountItem, platform::ColorScheme};
    use std::{
        collections::HashMap,
        sync::{Arc, Mutex},
        time::Duration,
    };

    #[component]
    fn SheetPage() -> impl IntoElement {
        gallery::page("native-sheet")
    }

    let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<SheetPage>());
    cfg.viewport = nsh_core::Size::new(px(400.), px(280.));
    cfg.environment.os = Os::MacOs;
    cfg.environment.idiom = Idiom::Desktop;
    cfg.environment.color_scheme = ColorScheme::Light;
    cfg.clock = nsh_engine::Clock::manual(std::time::SystemTime::now());
    let mut app = Headless::start(cfg).unwrap();
    let fills = Arc::new(Mutex::new(HashMap::new()));
    let borders = Arc::new(Mutex::new(HashMap::new()));
    let observed = fills.clone();
    let observed_borders = borders.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                observed
                    .lock()
                    .unwrap()
                    .insert(*id, style.background_color.0);
                observed_borders
                    .lock()
                    .unwrap()
                    .insert(*id, style.borders.colors[2].0);
            }
        }
    });
    app.first_render().unwrap();
    app.press("text:多档列表（默认关闭）").unwrap();
    app.run_for(Duration::from_millis(450)).unwrap();

    let check = |app: &mut Headless, expected: u32, expect_border: bool| {
        app.run_for(Duration::from_millis(450)).unwrap();
        let nodes = app.screen().layout_nodes();
        let fills = fills.lock().unwrap();
        let borders = borders.lock().unwrap();
        let grabber = nodes
            .iter()
            .find(|n| {
                !n.hidden
                    && n.bounds.size == nsh_core::Size::new(px(400.), px(24.))
                    && fills.get(&n.id).is_some_and(|c| *c != 0)
            })
            .unwrap();
        assert_eq!(fills[&grabber.id], expected);
        let header_y = grabber.bounds.origin.y + grabber.bounds.size.height;
        let header = nodes
            .iter()
            .find(|n| {
                !n.hidden
                    && n.bounds.origin.y == header_y
                    && n.bounds.size.width == px(400.)
                    && n.bounds.size.height < px(60.)
                    && fills.get(&n.id).is_some_and(|c| *c != 0)
            })
            .unwrap();
        assert_eq!(fills[&header.id], expected);
        let border_alpha = borders.get(&header.id).copied().unwrap_or(0) & 0xff;
        assert_eq!(border_alpha > 0, expect_border);
    };

    // 打开未滚动时：抓手与标题栏均为画布底色，且标题栏底边线隐藏。
    check(&mut app, 0xf2f2f7ff, false);
    // 滚动列表后：抓手与标题栏同步过渡为白色，且标题栏底边线显现。
    app.scroll("text:基本信息", px(80.)).unwrap();
    check(&mut app, 0xffffffff, true);
    // 滚回顶部后：抓手与标题栏恢复画布底色，且底边线重新隐藏。
    app.scroll("text:位置", px(-120.)).unwrap();
    check(&mut app, 0xf2f2f7ff, false);
}
