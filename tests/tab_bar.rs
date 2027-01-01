use nsh_components::{
    core::{MountItem, Size, platform::Os, prelude::*},
    ui::{self, TabBarAccessory, TabBarAccessoryAction, TabBarItem, TabIcon, TabLabelVisibility},
};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;
use std::sync::{Arc, Mutex};

const NOTE_SVG: &str = "<svg viewBox='0 0 24 24'><path d='M4 4h16v16H4z'/></svg>";

fn start<C: Component<Props = ()>>(os: Os) -> Headless {
    let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<C>());
    cfg.environment.os = os;
    cfg.viewport = Size::new(px(390.), px(844.));
    let mut app = Headless::start(cfg).unwrap();
    app.first_render().unwrap();
    app
}

#[component]
fn MobileBar() -> impl IntoElement {
    let hidden = signal(false);
    let selected = signal(0_u32);
    view()
        .flex_1()
        .child(
            ui::button()
                .on_press(move |_: &ui::PressEvent| hidden.update(|h| *h = !*h))
                .child("切换隐藏"),
        )
        .child(
            ui::tab_bar()
                .items(vec![
                    TabBarItem::new("笔记").icon("doc.text"),
                    TabBarItem::new("搜索")
                        .icon(TabIcon::svg(NOTE_SVG))
                        .badge("3"),
                    TabBarItem::new("设置").icon("gearshape"),
                ])
                .selected_index(selected)
                .hidden(hidden)
                .minimize_on_scroll(true)
                .on_change(move |index: &u32| selected.set(*index)),
        )
}

#[test]
fn mobile_mounts_native_tab_bar_component() {
    for os in [Os::Ios, Os::Android] {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<MobileBar>());
        cfg.environment.os = os;
        cfg.viewport = Size::new(px(390.), px(844.));
        let mut app = Headless::start(cfg).unwrap();
        let saw_native = Arc::new(Mutex::new(false));
        let flag = saw_native.clone();
        app.observe(move |_, batch| {
            for item in &batch.items {
                if let MountItem::Component { name, .. } = item
                    && name.as_ref() == nsh_components::core::platform::TAB_BAR_COMPONENT
                {
                    *flag.lock().unwrap() = true;
                }
            }
        });
        app.first_render().unwrap();
        assert!(
            *saw_native.lock().unwrap(),
            "{os:?} 应挂载 NSH 原生 TabBar 组件"
        );
        app.press("text:切换隐藏").unwrap();
    }
}

#[component]
fn FallbackBar() -> impl IntoElement {
    let selected = signal(0_u32);
    let changes = signal(0_u32);
    let hidden = signal(false);
    let empty_mode = signal(false);
    let hide_labels = signal(false);

    view()
        .flex_1()
        .child(text(move || {
            format!("选中 {} · 次数 {}", selected.get(), changes.get())
        }))
        .child(
            ui::button()
                .on_press(move |_: &ui::PressEvent| hidden.update(|h| *h = !*h))
                .child("显隐切换"),
        )
        .child(
            ui::button()
                .on_press(move |_: &ui::PressEvent| {
                    empty_mode.set(true);
                    selected.set(99);
                })
                .child("置空越界"),
        )
        .child(
            ui::button()
                .on_press(move |_: &ui::PressEvent| hide_labels.update(|v| *v = !*v))
                .child("切换文字"),
        )
        .child(
            ui::tab_bar()
                .items(move || {
                    if empty_mode.get() {
                        Vec::new()
                    } else {
                        vec![
                            TabBarItem::new("笔记").icon(TabIcon::svg(NOTE_SVG)),
                            TabBarItem::new("工作区").badge("2"),
                            TabBarItem::new("设置").badge(""),
                        ]
                    }
                })
                .selected_index(selected)
                .hidden(hidden)
                .label_visibility(move || {
                    if hide_labels.get() {
                        TabLabelVisibility::Hidden
                    } else {
                        TabLabelVisibility::Visible
                    }
                })
                .haptics(false)
                .minimize_on_scroll(true)
                .on_change(move |idx: &u32| {
                    selected.set(*idx);
                    changes.update(|n| *n += 1);
                }),
        )
}

#[test]
fn desktop_and_web_fallback_switches_tabs_and_handles_edge_cases() {
    for os in [Os::MacOs, Os::Windows, Os::Web] {
        let mut app = start::<FallbackBar>(os);
        app.wait_for("text:选中 0 · 次数 0").unwrap();
        app.wait_for("text:笔记").unwrap();
        app.wait_for("text:工作区").unwrap();
        app.wait_for("text:2").unwrap();
        app.wait_for("text:设置").unwrap();

        // 重复点击已选中项不触发多余回调
        app.press("text:笔记").unwrap();
        assert!(app.screen().shows("选中 0 · 次数 0"));

        // 切换至新项更新选中态与计数
        app.press("text:工作区").unwrap();
        app.wait_for("text:选中 1 · 次数 1").unwrap();

        app.press("text:设置").unwrap();
        app.wait_for("text:选中 2 · 次数 2").unwrap();

        // 隐藏文字后底栏仍保持可渲染且文字隐藏
        app.press("text:切换文字").unwrap();
        assert!(!app.screen().shows("工作区"));
        app.press("text:切换文字").unwrap();
        app.wait_for("text:工作区").unwrap();

        // hidden(true) 隐藏整个回退底栏
        app.press("text:显隐切换").unwrap();
        assert!(!app.screen().shows("工作区"));
        app.press("text:显隐切换").unwrap();
        app.wait_for("text:工作区").unwrap();

        // 空 items + 越界 selected_index 不崩溃
        app.press("text:置空越界").unwrap();
        app.wait_for("text:选中 99 · 次数 2").unwrap();
        assert!(!app.screen().shows("笔记"));
    }
}

#[component]
fn AccessoryBarDemo() -> impl IntoElement {
    let selected = signal(0_u32);
    let hidden = signal(false);
    let body_taps = signal(0_u32);
    let last_action = signal(SharedString::from("none"));

    view()
        .flex_1()
        .child(text(move || {
            format!("主体 {} · 动作 {}", body_taps.get(), last_action.get())
        }))
        .child(
            ui::button()
                .on_press(move |_: &ui::PressEvent| hidden.update(|h| *h = !*h))
                .child("切换底栏显隐"),
        )
        .child(
            ui::tab_bar()
                .items(vec![
                    TabBarItem::new("笔记").icon(TabIcon::svg(NOTE_SVG)),
                    TabBarItem::new("搜索").icon(TabIcon::svg(NOTE_SVG)),
                ])
                .selected_index(selected)
                .hidden(hidden)
                .search_tab_index(Some(1))
                .search_prominent(false)
                .accessory(Some(
                    TabBarAccessory::new("夜曲")
                        .subtitle("Robin Radio")
                        .icon(TabIcon::svg(NOTE_SVG))
                        .icon_tint(0x2563eb)
                        .action(TabBarAccessoryAction::new("play", "播放"))
                        .action(TabBarAccessoryAction::new("next", "下一曲")),
                ))
                .on_change(move |idx: &u32| selected.set(*idx))
                .on_accessory_press(move || body_taps.update(|n| *n += 1))
                .on_accessory_action(move |id: &SharedString| last_action.set(id.clone())),
        )
}

#[test]
fn tab_bar_accessory_handles_body_press_actions_and_hidden_across_platforms() {
    for os in [Os::MacOs, Os::Android] {
        let mut app = start::<AccessoryBarDemo>(os);
        app.wait_for("text:夜曲").unwrap();
        app.wait_for("text:Robin Radio").unwrap();
        app.wait_for("text:主体 0 · 动作 none").unwrap();

        app.press("text:夜曲").unwrap();
        app.wait_for("text:主体 1 · 动作 none").unwrap();

        app.press("text:播放").unwrap();
        app.wait_for("text:主体 1 · 动作 play").unwrap();

        app.press("text:下一曲").unwrap();
        app.wait_for("text:主体 1 · 动作 next").unwrap();

        // 隐藏底栏时附属条也一并隐藏
        app.press("text:切换底栏显隐").unwrap();
        assert!(!app.screen().shows("夜曲"));
        app.press("text:切换底栏显隐").unwrap();
        app.wait_for("text:夜曲").unwrap();
    }
}
