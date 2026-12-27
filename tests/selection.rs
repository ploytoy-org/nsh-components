use nsh_components::{
    core::prelude::*,
    ui::{self, SelectItem, SelectMode as Mode},
};

#[test]
fn platform_modes() {
    assert_eq!(Mode::Basic.resolved(), Mode::Basic);
    assert_eq!(Mode::Sheet.resolved(), Mode::Sheet);
    assert_eq!(Mode::CustomSheet.resolved(), Mode::CustomSheet);
    if !cfg!(target_os = "ios") {
        assert_eq!(Mode::Wheel.resolved(), Mode::Basic)
    }
    if !cfg!(target_os = "android") {
        assert_eq!(Mode::Dialog.resolved(), Mode::Basic)
    }
    if cfg!(any(
        target_os = "ios",
        target_os = "android",
        target_os = "macos"
    )) {
        assert_eq!(Mode::Auto.resolved(), Mode::Dropdown);
        assert_eq!(Mode::Dropdown.resolved(), Mode::Dropdown);
    } else {
        assert_eq!(Mode::Auto.resolved(), Mode::Basic);
        assert_eq!(Mode::Dropdown.resolved(), Mode::Basic);
    }
}

#[test]
fn hiding_dialog_title_preserves_trigger_and_selection() {
    let select = ui::native_select(vec![SelectItem::new("blue", "蓝色")])
        .mode(Mode::Dialog)
        .placeholder("选择颜色")
        .dialog_title(false);
    assert_eq!(select.label(None), "选择颜色");
    assert_eq!(select.label(Some("blue")), "蓝色");
    assert!(select.can_choose("blue"));
}

#[test]
fn controlled_selection() {
    let s = ui::native_select(vec![
        SelectItem::new("a", "浅色").group("主题"),
        SelectItem::new("b", "深色").disabled(true),
    ])
    .placeholder("选择主题")
    .mode(Mode::Sheet)
    .dropdown_align(nsh_core::overlay::Align::Center)
    .dropdown_edge_offset(px(8.))
    .android_dropdown_width(px(248.))
    .sheet_max_height(px(260.))
    .native_trigger(true);
    assert_eq!(s.label(None), "选择主题");
    assert_eq!(s.label(Some("a")), "浅色");
    assert_eq!(s.label(Some("deleted")), "选择主题");
    assert!(!s.can_choose("b"));
    assert!(!s.can_choose("unknown"));
    assert!(s.can_choose("a"));
    assert!(!s.disabled(true).can_choose("a"));
}

#[cfg(feature = "gallery")]
#[test]
fn example_api() {
    #[component]
    fn Example() -> impl IntoElement {
        nsh_components::gallery::page("select")
    }
    let mut cfg = nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Example>());
    cfg.viewport = nsh_core::Size::new(px(420.), px(1200.));
    let mut app = nsh_testing::Headless::start(cfg).unwrap();
    app.first_render().unwrap();
    for title in [
        "Basic 与表单状态",
        "简单选择",
        "当前选择：ocean",
        "带色点的选择器",
        "分组与高度",
    ] {
        assert!(app.screen().texts().contains(&title), "{title}");
    }
    app.long_press("text:海洋蓝").unwrap();
    app.wait_for("text:青碧色").unwrap();
    assert!(app.shows("当前选择：ocean"));
}

#[component]
fn Controlled() -> impl IntoElement {
    let count = signal(0u32);
    let value = signal(Some(SharedString::from("a")));
    view()
        .w(px(300.))
        .gap_3()
        .child(
            ui::native_select(vec![
                SelectItem::new("a", "Alpha"),
                SelectItem::new("b", "Blocked").disabled(true),
                SelectItem::new("c", "Charlie"),
            ])
            .swatch("a", 0x000000)
            .swatch("c", 0xffffff)
            .mode(Mode::Basic)
            .bind(
                move || value.get(),
                move |id| {
                    count.update(|c| *c += 1);
                    if count.get() > 1 {
                        value.set(Some(id))
                    }
                },
            ),
        )
        .child(text(move || format!("count={}", count.get())))
        .child(
            ui::native_select(vec![
                SelectItem::new("one", "First"),
                SelectItem::new("two", "Second"),
            ])
            .mode(Mode::CustomSheet)
            .swatch("one", 0xff00ff)
            .placeholder("Pick")
            .bind(|| None, move |_| count.update(|c| *c += 1)),
        )
}

use nsh_core::platform::Os;

fn app(os: Os) -> nsh_testing::Headless {
    let mut config = nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Controlled>());
    config.environment.idiom = nsh_core::platform::Idiom::Desktop;
    config.environment.os = os;
    let mut app = nsh_testing::Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

#[test]
fn desktop_basic_fallback_can_pick_and_sheet_can_pick() {
    for os in [Os::MacOs, Os::Linux, Os::Windows] {
        let mut app = app(os);
        app.press("text:Alpha >> nth=0").unwrap();
        app.wait_for("text:Charlie").unwrap();
        app.press("text:Charlie").unwrap();
        app.wait_for("text:count=1").unwrap();
        // First click was refused by controlled state, second click accepts Charlie
        app.press("text:Alpha >> nth=0").unwrap();
        app.wait_for("text:Charlie").unwrap();
        app.press("text:Charlie").unwrap();
        app.wait_for("text:count=2").unwrap();
    }

    let mut app = app(Os::MacOs);
    app.press("text:Pick").unwrap();
    app.wait_for("text:Second").unwrap();
    app.press("text:Second").unwrap();
    app.wait_for("text:count=1").unwrap();
}

#[test]
fn held_fallback_trigger_opens_without_committing() {
    for (trigger, option) in [("Alpha", "Charlie"), ("Pick", "Second")] {
        let mut app = app(Os::MacOs);
        app.long_press(&format!("text:{trigger}")).unwrap();
        app.wait_for(&format!("text:{option}")).unwrap();
        assert!(app.shows("count=0"));
        app.press(&format!("text:{option}")).unwrap();
        app.wait_for("text:count=1").unwrap();
    }
}

#[test]
fn moving_before_hold_cancels_fallback_menu() {
    use nsh_testing::{TouchAction, TouchPointer};
    let mut app = app(Os::MacOs);
    app.touch(&[TouchPointer::new(
        1,
        vec![
            TouchAction::Down {
                target: "text:Alpha".into(),
                position: Some(point(px(6.), px(6.))),
            },
            TouchAction::Move {
                position: point(px(6.), px(50.)),
            },
            TouchAction::Pause {
                duration: Some(std::time::Duration::from_millis(650)),
            },
            TouchAction::Up,
        ],
    )])
    .unwrap();
    assert!(!app.shows("Charlie"));
    assert!(app.shows("count=0"));
}

#[component]
fn Searchable() -> impl IntoElement {
    let current = signal(Some(SharedString::from("blue")));
    view()
        .child(
            ui::native_select(vec![
                SelectItem::new("blue", "海洋蓝").group("冷色"),
                SelectItem::new("pink", "樱花粉")
                    .group("暖色")
                    .keywords(["Pink"]),
                SelectItem::new("gray", "锁定项")
                    .group("暖色")
                    .disabled(true),
            ])
            .mode(Mode::Basic)
            .searchable(true)
            .on_clear(move || current.set(None))
            .placeholder("选颜色")
            .bind(move || current.get(), move |id| current.set(Some(id))),
        )
        .child(text(move || {
            format!("选择={}", current.get().as_deref().unwrap_or("-"))
        }))
}

#[test]
fn mobile_basic_search_preserves_groups_state_and_cancels() {
    for os in [Os::Ios, Os::Android] {
        let mut cfg = nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Searchable>());
        cfg.environment.os = os;
        cfg.viewport = nsh_core::Size::new(px(390.), px(844.));
        let mut app = nsh_testing::Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        app.press("text:海洋蓝").unwrap();
        app.wait_for("text:锁定项").unwrap();
        app.type_text("label:搜索选项", "pink").unwrap();
        app.wait_for("text:樱花粉").unwrap();
        assert!(app.shows("暖色") && !app.shows("冷色"));
        assert!(!app.shows("锁定项"));
        app.type_text("label:搜索选项", "z").unwrap();
        app.wait_for("text:没有匹配的选项").unwrap();
        app.back().unwrap();
        app.wait_for_gone("text:没有匹配的选项", std::time::Duration::from_secs(2))
            .unwrap();
        assert!(app.shows("选择=blue"));
        app.long_press("text:海洋蓝").unwrap();
        app.wait_for("text:锁定项").unwrap();
        app.press("text:樱花粉").unwrap();
        app.wait_for("text:选择=pink").unwrap();
    }
}

#[test]
fn basic_trigger_tracks_background_on_system_change() {
    use nsh_core::platform::ColorScheme;

    #[component]
    fn Triggers() -> impl IntoElement {
        let trigger = |label: &'static str, search| {
            ui::native_select(vec![SelectItem::new("blue", "蓝色")])
                .placeholder(label)
                .mode(Mode::Basic)
                .searchable(search)
                .bind(|| Some("blue".into()), |_| {})
        };
        view()
            .child(
                view()
                    .test_id("canvas")
                    .size(px(10.))
                    .bg(|| nsh_components::theme::theme().background),
            )
            .child(trigger("普通", false))
            .child(trigger("搜索", true))
    }
    let mut cfg = nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Triggers>());
    cfg.environment.os = Os::Android;
    cfg.environment.idiom = nsh_core::platform::Idiom::Phone;
    let mut app = nsh_testing::Headless::start(cfg).unwrap();
    app.first_render().unwrap();
    for scheme in [ColorScheme::Dark, ColorScheme::Light] {
        app.set_environment("系统外观", |e| e.color_scheme = scheme)
            .unwrap();
        let fill = |selector| {
            app.screen()
                .view_style(selector)
                .unwrap()
                .unwrap()
                .background_color
                .unwrap()
        };
        for selector in ["label:普通", "label:搜索"] {
            assert_eq!(fill(selector), fill("id:canvas"));
        }
    }
}

#[test]
fn mac_basic_select_can_open_beside_a_selected_value() {
    #[component]
    fn Beside() -> impl IntoElement {
        view().pt(px(150.)).child(
            ui::native_select(vec![
                SelectItem::new("a", "Apple"),
                SelectItem::new("b", "Banana"),
            ])
            .mode(Mode::Basic)
            .cover(false)
            .bind(|| Some("a".into()), |_| {}),
        )
    }
    let mut cfg = nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Beside>());
    cfg.environment.os = Os::MacOs;
    cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
    let mut app = nsh_testing::Headless::start(cfg).unwrap();
    app.first_render().unwrap();
    let trigger = app.screen().layout("text:Apple").unwrap().unwrap().bounds;
    app.press("text:Apple").unwrap();
    app.wait_for("text:Banana").unwrap();
    let option = app
        .screen()
        .layout("text:Apple >> nth=1")
        .unwrap()
        .unwrap()
        .bounds;
    assert!(
        option.origin.y >= trigger.origin.y + trigger.size.height,
        "{trigger:?} {option:?}"
    );
}

#[test]
fn native_trigger_dims_on_hover() {
    #[component]
    fn NativeTriggers() -> impl IntoElement {
        view()
            .gap_4()
            .child(
                ui::native_select(vec![SelectItem::new("ocean", "海洋蓝")])
                    .mode(Mode::Sheet)
                    .native_trigger(true)
                    .bind(|| Some("ocean".into()), |_| {}),
            )
            .child(
                ui::native_select(vec![SelectItem::new("forest", "森林绿")])
                    .mode(Mode::Basic)
                    .native_trigger(true)
                    .bind(|| Some("forest".into()), |_| {}),
            )
    }
    let mut cfg = nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<NativeTriggers>());
    cfg.environment.os = Os::Windows;
    cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
    let mut app = nsh_testing::Headless::start(cfg).unwrap();
    app.first_render().unwrap();
    for selector in ["text:海洋蓝", "text:森林绿"] {
        let idle = app
            .screen()
            .view_style(selector)
            .unwrap()
            .unwrap()
            .effective_opacity;
        assert!((idle - 1.0).abs() < 0.01, "{selector} 静息不透明度应为 1");
        app.hover(selector).unwrap();
        let hovered = app
            .screen()
            .view_style(selector)
            .unwrap()
            .unwrap()
            .effective_opacity;
        assert!(
            (hovered - 0.75).abs() < 0.02,
            "{selector} 悬停不透明度应接近 0.75，实际为 {hovered}"
        );
    }
}

#[test]
fn ordinary_select_triggers_highlight_on_hover() {
    #[component]
    fn OrdinaryTriggers() -> impl IntoElement {
        view()
            .gap_4()
            .child(
                ui::native_select(vec![SelectItem::new("ocean", "海洋蓝")])
                    .mode(Mode::Sheet)
                    .bind(|| Some("ocean".into()), |_| {}),
            )
            .child(
                ui::native_select(vec![SelectItem::new("forest", "森林绿")])
                    .mode(Mode::Basic)
                    .bind(|| Some("forest".into()), |_| {}),
            )
    }
    let mut cfg = nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<OrdinaryTriggers>());
    cfg.environment.os = Os::Windows;
    cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
    let mut app = nsh_testing::Headless::start(cfg).unwrap();
    app.first_render().unwrap();
    let trigger_bg = |app: &nsh_testing::Headless, selector: &str| {
        let target = app.screen().layout(selector).unwrap().unwrap().bounds;
        app.screen()
            .layout_nodes()
            .into_iter()
            .filter(|n| {
                n.bounds.size.height >= px(30.)
                    && n.bounds.size.height <= px(60.)
                    && n.bounds.origin.y <= target.origin.y
                    && n.bounds.origin.y + n.bounds.size.height
                        >= target.origin.y + target.size.height
            })
            .filter_map(|n| {
                app.screen()
                    .view_style(&format!("view:{}", n.id))
                    .ok()
                    .flatten()
                    .and_then(|s| s.background_color)
            })
            .collect::<Vec<_>>()
    };
    for selector in ["text:海洋蓝", "text:森林绿"] {
        let before = trigger_bg(&app, selector);
        app.hover(selector).unwrap();
        let after = trigger_bg(&app, selector);
        assert_ne!(after, before, "{selector} 普通触发器悬停后应出现背景高亮");
    }
}
