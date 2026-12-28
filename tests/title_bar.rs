use nsh_components::{
    core::{Size, platform::Os, prelude::*},
    ui::{self, DropdownItem, TitleMenuSection},
};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>(os: Os) -> Headless {
    let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<C>());
    cfg.environment.os = os;
    cfg.viewport = Size::new(px(1024.), px(720.));
    let mut app = Headless::start(cfg).unwrap();
    app.first_render().unwrap();
    app
}

#[component]
fn ThreeSlotTitleBar() -> impl IntoElement {
    view().flex_1().child(
        ui::title_bar()
            .leading(text("左侧菜单区"))
            .center(text("我的笔记 — 知更笔记"))
            .trailing(text("右侧布局开关")),
    )
}

#[test]
fn title_bar_renders_three_slots_across_desktop_ipad_and_web() {
    for os in [Os::MacOs, Os::Windows, Os::Linux, Os::Ios, Os::Web] {
        let mut app = start::<ThreeSlotTitleBar>(os);
        app.wait_for("text:左侧菜单区").unwrap();
        app.wait_for("text:我的笔记 — 知更笔记").unwrap();
        app.wait_for("text:右侧布局开关").unwrap();
    }
}

#[component]
fn MenuBarHarness() -> impl IntoElement {
    let chosen = signal(SharedString::from("无"));
    let count = signal(0_u32);

    view()
        .flex_1()
        .child(
            ui::title_bar()
                .leading(
                    ui::title_menu_bar()
                        .native(false)
                        .sections(vec![
                            TitleMenuSection::new("file", "文件").items(vec![
                                DropdownItem::new("new-note", "新建笔记"),
                                DropdownItem::new("locked", "禁用项").disabled(true),
                            ]),
                            TitleMenuSection::new("empty", "空分组"),
                            TitleMenuSection::new("view", "视图").items(vec![
                                DropdownItem::new("toggle-sidebar", "切换主侧边栏").checked(true),
                            ]),
                        ])
                        .on_select(move |id: &SharedString| {
                            chosen.set(id.clone());
                            count.update(|n| *n += 1);
                        }),
                )
                .center(text("知更笔记")),
        )
        .child(text(move || {
            format!("动作 {} · 次数 {}", chosen.get(), count.get())
        }))
}

#[test]
fn title_menu_bar_dispatches_selection_and_handles_empty_or_disabled() {
    for os in [Os::Windows, Os::Ios] {
        let mut app = start::<MenuBarHarness>(os);
        app.wait_for("text:文件").unwrap();
        app.wait_for("text:视图").unwrap();
        assert!(
            !app.screen().shows("空分组"),
            "空菜单分组在 {os:?} 下应自动隐藏"
        );
        app.wait_for("text:动作 无 · 次数 0").unwrap();

        // 打开「文件」菜单，禁用项应拒绝点击且不触发回调
        app.press("text:文件").unwrap();
        app.wait_for("text:新建笔记").unwrap();
        app.wait_for("text:禁用项").unwrap();
        assert!(app.press("text:禁用项").is_err());
        assert!(app.screen().shows("动作 无 · 次数 0"));

        // 点击有效项触发回调并更新状态
        app.press("text:新建笔记").unwrap();
        app.wait_for("text:动作 new-note · 次数 1").unwrap();

        // 打开「视图」菜单并点击
        app.press("text:视图").unwrap();
        app.wait_for("text:切换主侧边栏").unwrap();
        app.press("text:切换主侧边栏").unwrap();
        app.wait_for("text:动作 toggle-sidebar · 次数 2").unwrap();
    }
}
