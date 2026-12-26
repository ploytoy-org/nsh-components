#![cfg(target_os = "macos")]
//! 单独注册与 Gallery 相同的工厂，检查原生视图的属性和双向事件。
use nsh_components::ui;
use nsh_core::{MountItem, platform::Os, prelude::*};
use serde_json::json;
use std::sync::{Arc, Mutex};

#[component]
fn Controls() -> impl IntoElement {
    let clicks = signal(0);
    let volume = signal(0.);
    let selection = signal(SharedString::from("a"));
    let items = || {
        vec![
            ui::SelectItem::new("a", "蓝色"),
            ui::SelectItem::new("b", "红色"),
        ]
    };
    view()
        .child(ui::system_button(
            "确认",
            ui::SystemButtonStyle::Glass,
            false,
            move || clicks.update(|v| *v += 1),
        ))
        .child(ui::system_switch("锁定值", || false, false, |_| {}))
        .child(ui::system_slider(
            "音量",
            move || volume.get(),
            5.,
            false,
            move |v| volume.set(v),
        ))
        .child(
            ui::native_select(items())
                .swatch("a", 0x2563eb)
                .bind(move || Some(selection.get()), move |v| selection.set(v)),
        )
        .child(
            ui::dropdown()
                .label("操作")
                .items(vec![ui::DropdownItem::new("copy", "复制")])
                .on_select(move |_: &SharedString| clicks.update(|v| *v += 1)),
        )
        .child(
            ui::native_select(items())
                .searchable(true)
                .placeholder("搜索")
                .bind(|| None, |_| {}),
        )
        .child(text(move || format!("{} 次操作", clicks.get())))
}

#[test]
fn appkit_controls_and_menu_events() {
    nsh_components::__nsh_native_components_macos(&nsh_platform_macos::Components::default());
    let mut config = nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Controls>());
    config.environment.os = Os::MacOs;
    let mut app = nsh_testing::Headless::start(config).unwrap();
    let mounted = Arc::new(Mutex::new(Vec::new()));
    let observed = mounted.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::Component { id, name } = item
                && name.starts_with("nsh-components/")
            {
                observed
                    .lock()
                    .unwrap()
                    .push((name.clone(), format!("view:{id}")));
            }
        }
    });
    app.first_render().unwrap();
    let nodes = mounted.lock().unwrap().clone();
    assert_eq!(nodes.len(), 5);
    let find = |name: &str| {
        nodes
            .iter()
            .find(|(n, _)| n.as_ref() == name)
            .unwrap()
            .1
            .as_str()
    };
    let props = |app: &nsh_testing::Headless, node| {
        app.screen().native_component(node).unwrap().unwrap().props
    };
    // 同一个原生按钮应接收派生的默认值、运行时更新和显式覆盖。
    let button = find("nsh-components/button");
    let mut tokens = nsh_components::theme::default_tokens();
    for (key, value, expected) in [
        ("radius", 22., 20.),
        ("radius", 14., 12.),
        ("button-radius", 0., 0.),
    ] {
        tokens.set_number(key, value);
        app.engine().control().set_tokens(Some(tokens.clone()));
        app.wait_until(
            "原生按钮圆角更新",
            std::time::Duration::from_secs(2),
            |screen| {
                screen.native_component(button).unwrap().unwrap().props["radius"].as_f64()
                    == Some(expected)
            },
        )
        .unwrap();
    }
    let switch = find("nsh-components/switch");
    app.native_event(switch, "change", json!(true)).unwrap();
    assert_eq!(props(&app, switch)["value"], json!([false, 1]));
    let slider = find("nsh-components/slider");
    app.native_event(slider, "change", json!(42.1)).unwrap();
    assert_eq!(props(&app, slider)["value"][0], json!(40.));
    app.native_event(button, "press", json!(null)).unwrap();
    for (_, node) in nodes
        .iter()
        .filter(|(name, _)| name.as_ref() == "nsh-components/select")
    {
        let state = &props(&app, node)["state"];
        if state["actionsOnly"] == true {
            assert_eq!(state["align"], "center");
            app.native_event(node, "change", json!("copy")).unwrap();
        } else {
            assert_eq!(state["items"][0]["swatch"], 0x2563eb);
            app.native_event(node, "change", json!("b")).unwrap();
            assert_eq!(props(&app, node)["state"]["value"], "b");
        }
    }
    assert!(app.shows("2 次操作"));
    assert!(app.shows("搜索"));
}
