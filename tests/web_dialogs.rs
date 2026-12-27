use nsh_components::{base, ui};
use nsh_core::{
    Size,
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_testing::Headless;
use std::time::{Duration, SystemTime};

fn start<C: Component>() -> Headless
where
    C::Props: Default,
{
    let mut cfg = EngineConfig::new(nsh_core::element::Root::of::<C>());
    cfg.environment.os = Os::Web;
    cfg.environment.idiom = Idiom::Desktop;
    cfg.viewport = Size::new(px(800.), px(1200.));
    cfg.clock = nsh_engine::Clock::manual(SystemTime::now());
    let mut app = Headless::start(cfg).unwrap();
    app.answer_dialogs_myself();
    app.first_render().unwrap();
    app
}

fn open(app: &mut Headless, button: &str, title: &str) {
    app.press(button).unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(
        app.screen().dialogs().is_empty(),
        "Web 仍发出了系统弹窗请求"
    );
    assert!(app.shows(title), "{:?}", app.screen().texts());
}

fn backdrop(app: &mut Headless) {
    let layers: Vec<_> = app
        .screen()
        .layout_nodes()
        .iter()
        .filter(|n| n.bounds.size == Size::new(px(800.), px(1200.)))
        .map(|n| format!("view:{}", n.id))
        .collect();
    assert!(
        layers
            .iter()
            .rev()
            .any(|id| app.press_at(id, point(px(10.), px(10.))).is_ok())
    );
    app.run_for(Duration::from_millis(400)).unwrap();
}

#[component]
fn WebApp() -> impl IntoElement {
    ui::app_window("main", "Web", || {
        let result = signal(String::new());
        let launch = move |options| {
            spawn(async move {
                let answer = ui::show_native_dialog(options).await.unwrap();
                result.set(format!(
                    "答复 {} {}",
                    answer.action.as_deref().unwrap_or("none"),
                    answer.value.as_deref().unwrap_or("-")
                ));
            });
        };
        let options = || {
            ui::native_dialog()
                .title("处理文件")
                .cancel("back", "返回")
                .action("keep", "保留")
                .destructive("remove", "丢弃")
        };
        view()
            .flex_1()
            .child(
                ui::button()
                    .on_press(move |_: &_| launch(options()))
                    .child("确认框"),
            )
            .child(
                ui::button()
                    .on_press(move |_: &_| launch(options().action_sheet()))
                    .child("操作菜单"),
            )
            .child(
                ui::button()
                    .on_press(move |_: &_| {
                        launch(options().action_sheet().close_on_backdrop_press(false))
                    })
                    .child("仅允许 Esc"),
            )
            .child(
                ui::button()
                    .on_press(move |_: &_| launch(options().close_on_backdrop_press(true)))
                    .child("仅允许背景"),
            )
            .child(
                ui::button()
                    .on_press(move |_: &_| {
                        launch(
                            options().input(
                                base::AlertDialogInput::new()
                                    .placeholder("文件名")
                                    .required(true),
                            ),
                        )
                    })
                    .child("输入框"),
            )
            .child(text(move || result.get()))
    })
}

#[test]
fn web_confirm_requires_an_explicit_answer_and_preserves_ids() {
    let mut app = start::<WebApp>();
    for (label, id) in [("返回", "back"), ("保留", "keep"), ("丢弃", "remove")] {
        open(&mut app, "确认框", "处理文件");
        backdrop(&mut app);
        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(400)).unwrap();
        assert!(app.shows("处理文件"));
        app.press(label).unwrap();
        app.wait_for(&format!("答复 {id} -")).unwrap();
        assert!(!app.shows("处理文件"));
    }
}

#[test]
fn web_sheet_defaults_and_dismissal_overrides_are_independent() {
    for button in ["操作菜单", "仅允许背景", "仅允许 Esc"] {
        let mut app = start::<WebApp>();
        open(&mut app, button, "处理文件");
        if button == "仅允许背景" {
            app.press_key("Escape").unwrap();
            app.run_for(Duration::from_millis(400)).unwrap();
            assert!(app.shows("处理文件"));
        }
        backdrop(&mut app);
        if button == "仅允许 Esc" {
            assert!(app.shows("处理文件"));
            app.press_key("Escape").unwrap();
        }
        app.wait_for("答复 none -").unwrap();
    }
}

#[test]
fn web_input_requires_text_and_submits_the_default_action() {
    let mut app = start::<WebApp>();
    open(&mut app, "输入框", "处理文件");
    app.submit("文件名").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("处理文件"));
    app.type_text("文件名", "demo\n").unwrap();
    app.wait_for("答复 keep demo").unwrap();
}

#[cfg(feature = "gallery")]
#[test]
fn web_dialog_returns_to_the_second_sheet() {
    #[component]
    fn Sheets() -> impl IntoElement {
        ui::app_window("main", "Web", || {
            view()
                .flex_1()
                .child(nsh_components::gallery::page("native-sheet"))
        })
    }
    let mut app = start::<Sheets>();
    app.run_for(Duration::from_millis(500)).unwrap();
    for label in ["打开嵌套 Sheet", "打开第二层"] {
        app.press(label).unwrap();
        app.run_for(Duration::from_millis(500)).unwrap();
    }
    open(&mut app, "弹出 NativeDialog", "确认操作");
    app.press("确认").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(!app.shows("确认操作"));
    assert!(app.shows("返回第一层"));
}

#[test]
fn queued_dialogs_return_only_their_own_answer() {
    #[component]
    fn QueuePage() -> impl IntoElement {
        ui::native_dialog_host(|| {
            let answers = signal(String::new());
            view()
                .child(ui::button().child("连续打开").on_press(move |_: &_| {
                    for (title, id) in [("第一问", "a"), ("第二问", "b")] {
                        spawn(async move {
                            let reply = ui::show_native_dialog(
                                ui::native_dialog().title(title).action(id, "确定"),
                            )
                            .await
                            .unwrap();
                            answers.update(|s| s.push_str(reply.action.as_deref().unwrap()));
                        });
                    }
                }))
                .child(text(move || answers.get()))
        })
    }
    let mut app = start::<QueuePage>();
    open(&mut app, "连续打开", "第一问");
    assert!(!app.shows("第二问"));
    app.press("确定").unwrap();
    app.wait_for("第二问").unwrap();
    assert!(!app.shows("第一问"));
    app.press("确定").unwrap();
    app.wait_for("text:ab").unwrap();
}

#[cfg(feature = "gallery")]
#[test]
fn embedded_web_gallery_can_dismiss_and_reopen_as_a_sheet() {
    #[component]
    fn Page() -> impl IntoElement {
        nsh_components::gallery::page("native-dialog")
    }
    let mut app = start::<Page>();
    open(&mut app, "打开原生弹窗", "如何处理当前草稿？");
    backdrop(&mut app);
    app.wait_for("最近结果：取消").unwrap();
    open(&mut app, "ActionSheet", "选择操作");
    app.press("分享").unwrap();
    app.wait_for("最近结果：分享").unwrap();
}
