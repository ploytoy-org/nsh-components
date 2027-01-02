use nsh_components::ui::*;

fn workspace() -> ListModel {
    ListModel::default()
        .menu(&["复制标题", "共享", "删除"])
        .section(
            ListSection::new("workspace", "工作区")
                .menu(&["工作区菜单"])
                .row(
                    ListRow::new("nav", "导航")
                        .navigation()
                        .menu(&["导航专属菜单"]),
                )
                .row(ListRow::new("members", "成员"))
                .row(ListRow::new("skip", "编辑时不可选择").selectable(false))
                .row(ListRow::new("off", "始终禁用").disabled(true)),
        )
        .section(
            ListSection::new("sync", "同步")
                .row(ListRow::new("accent", "强调色").color(0x2563eb))
                .row(ListRow::new("auto", "自动同步").switch(true))
                .row(
                    ListRow::new("theme", "主题模式")
                        .picker(&["浅色", "深色", "跟随系统"], "跟随系统"),
                ),
        )
}

#[test]
fn list_actions_follow_identity() {
    let mut m = workspace();
    assert_eq!(m.press("nav"), Some(ListAction::Open));
    assert_eq!(m.press("members"), Some(ListAction::Press));
    assert_eq!(m.press("off"), None);
    assert_eq!(m.press("auto"), Some(ListAction::Switch(false)));
    assert!(m.accepts("theme", &ListAction::Choose("深色".into())));
    assert!(!m.accepts("theme", &ListAction::Choose("未知".into())));
    assert!(m.accepts("accent", &ListAction::Color(0xef4444)));
    assert!(!m.accepts("members", &ListAction::Color(0xef4444)));
    m.editing = true;
    m.selected.insert("nav".into());
    m.sections[0].rows.reverse();
    assert_eq!(m.press("nav"), Some(ListAction::Select(false)));
    assert_eq!(m.press("members"), Some(ListAction::Select(true)));
    assert!(!m.accepts("accent", &ListAction::Color(0xef4444)));
    for id in ["skip", "off", "missing"] {
        assert_eq!(m.press(id), None);
    }
    m.sections[0].rows.pop();
    assert_eq!(m.press("nav"), None);
    m.disabled = true;
    assert_eq!(m.press("members"), None);
    assert!(!m.accepts("accent", &ListAction::Color(0xef4444)));
}

#[test]
fn editing_selection_survives_section_reordering_and_skips_unavailable_rows() {
    let mut m = workspace();
    m.editing = true;
    for id in ["members", "skip", "off", "accent", "auto"] {
        if m.accepts(id, &ListAction::Select(true)) {
            m.selected.insert(id.into());
        }
    }
    assert_eq!(
        m.selected,
        ["members", "accent", "auto"].map(String::from).into()
    );

    m.sections.reverse();
    m.sections[0].rows.reverse();
    for id in ["auto", "accent", "members"] {
        assert!(!m.accepts(id, &ListAction::Select(true)));
        assert!(m.accepts(id, &ListAction::Select(false)));
        m.selected.remove(id);
    }
    assert!(m.selected.is_empty());
    m.editing = false;
    assert!(!m.accepts("auto", &ListAction::Select(true)));
}

#[test]
fn menu_overrides_and_stale_events() {
    let mut m = workspace();
    let menu = |s: &str| ListAction::Menu(s.into());
    assert!(m.accepts("nav", &menu("导航专属菜单")));
    assert!(!m.accepts("nav", &menu("工作区菜单")));
    assert!(m.accepts("members", &menu("工作区菜单")));
    assert!(m.accepts("auto", &menu("复制标题")));
    assert!(!m.accepts("off", &menu("工作区菜单")));
    m.editing = true;
    assert!(!m.accepts("auto", &ListAction::Switch(false)));
    assert!(!m.accepts("nav", &ListAction::Open));
}

#[test]
fn header_menu_uses_section_identity_and_current_options() {
    let mut m = workspace();
    m.sections
        .push(ListSection::new("nav", "与行同名").header_menu("排序", &["默认", "倒序"], "默认"));
    let sort = ListAction::HeaderMenu("倒序".into());
    assert!(m.accepts("nav", &sort));
    assert!(!m.accepts("workspace", &sort));
    assert!(!m.accepts("nav", &ListAction::Menu("倒序".into())));
    assert!(!m.accepts("nav", &ListAction::HeaderMenu("未知".into())));
    m.editing = true;
    assert!(!m.accepts("nav", &sort));
    m.editing = false;
    assert!(m.accepts("nav", &sort));
    m.disabled = true;
    assert!(!m.accepts("nav", &sort));
    m.disabled = false;
    m.sections.pop();
    assert!(!m.accepts("nav", &sort));
}

#[test]
fn embedded_controls_only_use_explicit_row_menus() {
    let mut m = workspace().section(
        ListSection::new("form", "表单")
            .menu(&["分组菜单"])
            .row(ListRow::new("name", "名称").input("", false))
            .row(ListRow::new("note", "备注").input("", true)),
    );
    for (id, inherited) in [
        ("theme", "复制标题"),
        ("name", "分组菜单"),
        ("note", "分组菜单"),
    ] {
        assert!(!m.accepts(id, &ListAction::Menu(inherited.into())));
        m.row_mut(id).unwrap().menu = Some(vec!["重置".into()]);
        assert!(m.accepts(id, &ListAction::Menu("重置".into())));
    }
}

#[test]
fn row_controls_validate_current_options_and_haptics() {
    let mut m = workspace().section(
        ListSection::new("actions", "操作")
            .row(ListRow::new("sync", "同步操作").dropdown(&["立即同步"]))
            .row(ListRow::new("interval", "同步频率").wheel(&["每天", "每周"], "每天"))
            .row(
                ListRow::new("silent", "静音")
                    .switch(false)
                    .switch_haptics(false),
            ),
    );
    assert!(ListRow::default().switch_haptics);
    assert!(m.row_mut("auto").unwrap().switch_haptics);
    assert!(!m.row_mut("silent").unwrap().switch_haptics);
    let run = ListAction::Dropdown("立即同步".into());
    let choose = ListAction::Choose("每周".into());
    assert!(m.accepts("sync", &run));
    assert!(m.accepts("interval", &choose));
    assert!(!m.accepts("sync", &ListAction::Choose("立即同步".into())));
    assert!(!m.accepts("interval", &ListAction::Dropdown("每周".into())));
    assert!(!m.accepts("sync", &ListAction::Menu("复制标题".into())));
    assert!(!m.accepts("interval", &ListAction::Menu("复制标题".into())));
    m.editing = true;
    assert!(!m.accepts("sync", &run));
    assert!(!m.accepts("interval", &choose));
    m.editing = false;
    m.row_mut("sync").unwrap().disabled = true;
    m.row_mut("interval").unwrap().kind = ListKind::Wheel(vec!["每天".into()]);
    assert!(!m.accepts("sync", &run));
    assert!(!m.accepts("interval", &choose));
}

#[cfg(feature = "gallery")]
mod gallery_test {
    use super::{NativeListOptions, native_list_with_options, workspace};
    use nsh_components::{core::prelude::*, gallery};
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;

    #[component]
    fn ListsPage() -> impl IntoElement {
        gallery::page("native-list")
    }

    #[component]
    fn GalleryHome() -> impl IntoElement {
        gallery::home()
    }

    #[test]
    fn android_home_and_catalog_start_below_the_toolbar() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<GalleryHome>());
        cfg.environment.os = nsh_core::platform::Os::Android;
        cfg.header_heights = (px(56.), px(96.));
        cfg.viewport = nsh_core::Size::new(px(390.), px(840.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        for label in ["组件示例", "Button"] {
            let selector = format!("text:{label}");
            app.wait_for(&selector).unwrap();
            let id = app.screen().press_target(&selector).unwrap().unwrap();
            let node = app
                .screen()
                .layout_nodes()
                .into_iter()
                .find(|n| n.id == id)
                .unwrap();
            assert!(node.bounds.origin.y >= px(56.), "{label} {:?}", node.bounds);
            app.press(&selector).unwrap();
        }
    }

    #[component]
    fn BasicRows() -> impl IntoElement {
        use super::{ListModel, ListRow, ListSection};
        let mut checked = ListRow::new("daily", "每天");
        checked.checked = true;
        let model = signal(
            ListModel::default().section(
                ListSection::new("group", "设置")
                    .header_menu("排序方式", &["默认顺序", "按名称"], "默认顺序")
                    .row(ListRow::new("name", "名称").input("", false))
                    .row(
                        ListRow::new("alias", "别名")
                            .subtitle("说明")
                            .input("", false)
                            .menu(&["清空"]),
                    )
                    .row(checked)
                    .row(
                        ListRow::new("theme", "主题")
                            .picker(&["跟随系统", "深色"], "跟随系统")
                            .menu(&["复制标题"]),
                    )
                    .row(
                        ListRow::new("actions", "同步操作")
                            .dropdown(&["立即同步"])
                            .value("更多")
                            .menu(&["复制标题"]),
                    ),
            ),
        );
        view()
            .flex_1()
            .child(
                view()
                    .on_press(move || model.update(|m| m.editing = !m.editing))
                    .child(text("切换编辑")),
            )
            .child(native_list_with_options(
                model,
                true,
                NativeListOptions::default().native_controls(false),
                |_, _| {},
            ))
    }

    #[test]
    fn basic_choice_long_press_opens_only_the_target_menu() {
        for (target, expected) in [
            ("排序方式", "按名称"),
            ("跟随系统", "深色"),
            ("更多", "立即同步"),
            ("主题", "复制标题"),
        ] {
            let mut app =
                Headless::start(EngineConfig::new(nsh_testing::windowed_root::<BasicRows>()))
                    .unwrap();
            app.first_render().unwrap();
            app.long_press(&format!("text:{target}")).unwrap();
            app.wait_for(&format!("text:{expected}")).unwrap();
            assert_eq!(app.shows("复制标题"), expected == "复制标题");
            assert_eq!(app.shows("深色"), expected == "深色");
        }
    }

    #[test]
    fn basic_separators_use_consistent_whole_pixels() {
        for ratio in [1., 2., 3.] {
            let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<BasicRows>());
            cfg.environment.pixel_ratio = ratio;
            let mut app = Headless::start(cfg).unwrap();
            app.first_render().unwrap();
            let heights = app
                .screen()
                .layout_nodes()
                .into_iter()
                .map(|n| n.bounds.size)
                .filter(|s| s.width > px(100.) && s.height > px(0.) && s.height <= px(1.))
                .map(|s| s.height.0 * ratio)
                .collect::<Vec<_>>();
            assert_eq!(heights, vec![if ratio == 3. { 2. } else { 1. }; 4]);
        }
    }

    #[component]
    fn FeedbackRows() -> impl IntoElement {
        use super::{ListModel, ListRow, ListSection};
        let model = signal(
            ListModel::default().section(
                ListSection::new("group", "")
                    .row(ListRow::new("sync", "自动同步").switch(false))
                    .row(ListRow::new("action", "普通操作"))
                    .row(ListRow::new("daily", "每天"))
                    .row(ListRow::new("wheel", "频率").wheel(&["每周", "每月"], "每周"))
                    .row(ListRow::new("color", "颜色").color(0x2563eb)),
            ),
        );
        native_list_with_options(model, true, NativeListOptions::default(), move |id, _| {
            if id == "daily" {
                model.update(|m| {
                    let row = m.row_mut(id).unwrap();
                    row.checked = !row.checked;
                });
            }
        })
    }

    #[test]
    fn basic_taps_keep_feedback_after_release_and_check_changes() {
        use std::time::{Duration, SystemTime};
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<FeedbackRows>());
        cfg.clock = nsh_core::time::Clock::manual(SystemTime::UNIX_EPOCH);
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        let daily = "text:每天";
        let row = app.screen().press_target(daily).unwrap().unwrap();
        let checks = |app: &Headless| {
            let y = app.screen().layout(daily).unwrap().unwrap().bounds.origin.y;
            app.screen()
                .layout_nodes()
                .into_iter()
                .filter(|n| n.kind == nsh_core::ViewKind::Canvas && n.bounds.origin.y == y)
                .count()
        };
        assert_eq!(checks(&app), 0);
        // Headless 运行平台动画到结束，用手动时钟核对行反馈的总时长。
        for (target, expected) in [
            ("text:自动同步", 0),
            ("text:普通操作", 0),
            (daily, 1),
            (daily, 0),
        ] {
            let before = app.clock().now();
            app.press(target).unwrap();
            let elapsed = app.clock().now().saturating_duration_since(before);
            assert_eq!(app.screen().press_target(daily).unwrap().unwrap(), row);
            assert_eq!(checks(&app), expected);
            assert!(
                (Duration::from_millis(220)..Duration::from_millis(270)).contains(&elapsed),
                "{target} {elapsed:?}"
            );
        }
    }

    #[test]
    fn mobile_color_rows_default_to_a_confirmable_sheet() {
        use nsh_core::platform::{Idiom, Os};
        for os in [Os::Ios, Os::Android] {
            let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<FeedbackRows>());
            cfg.environment.os = os;
            cfg.environment.idiom = Idiom::Phone;
            cfg.viewport = nsh_core::Size::new(px(390.), px(850.));
            let mut app = Headless::start(cfg).unwrap();
            app.first_render().unwrap();
            app.press("text:颜色").unwrap();
            app.wait_for("text:完成").unwrap();
            app.press("text:取消").unwrap();
            app.wait_for_gone("text:完成", std::time::Duration::from_secs(2))
                .unwrap();
            app.press("text:颜色").unwrap();
            app.wait_for("text:完成").unwrap();
            app.press("text:完成").unwrap();
            app.wait_for_gone("text:完成", std::time::Duration::from_secs(2))
                .unwrap();
        }
    }

    #[test]
    fn basic_picker_rows_keep_feedback_while_opening() {
        use std::time::{Duration, SystemTime};
        for (target, popup) in [
            ("频率", "text:每月"),
            ("每周", "text:每月"),
            ("颜色", "label:饱和度和亮度"),
        ] {
            let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<FeedbackRows>());
            cfg.clock = nsh_core::time::Clock::manual(SystemTime::UNIX_EPOCH);
            let mut app = Headless::start(cfg).unwrap();
            app.first_render().unwrap();
            let before = app.clock().now();
            app.press(&format!("text:{target}")).unwrap();
            let elapsed = app.clock().now().saturating_duration_since(before);
            assert!(
                elapsed >= Duration::from_millis(220),
                "{target} {elapsed:?}"
            );
            app.wait_for(popup).unwrap();
        }
    }

    #[component]
    fn SeparatorRows() -> impl IntoElement {
        use super::{ListModel, ListRow, ListSection};
        let model = signal(
            ListModel::default().section(
                ListSection::new("group", "")
                    .row(ListRow::new("icon", "有图标").symbol("info.circle"))
                    .row(ListRow::new("plain", "无图标"))
                    .row(ListRow::new("last", "末行")),
            ),
        );
        let flush = signal(false);
        view()
            .flex_1()
            .child(view().on_press(move || flush.set(true)).child(text("贴边")))
            .child(super::native_list(model, true, |_, _| {}))
            .child(native_list_with_options(
                model,
                true,
                NativeListOptions::default()
                    .separator_inset_left(move || if flush.get() { px(0.) } else { px(8.) })
                    .separator_inset_right(move || if flush.get() { px(0.) } else { px(24.) }),
                |_, _| {},
            ))
    }

    #[test]
    fn basic_separators_align_with_titles_and_accept_independent_insets() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<SeparatorRows>());
        cfg.viewport = nsh_core::Size::new(px(400.), px(800.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        let insets = |app: &Headless| {
            let mut lines = app
                .screen()
                .layout_nodes()
                .into_iter()
                .map(|n| n.bounds)
                .filter(|b| {
                    b.size.width > px(100.) && b.size.height > px(0.) && b.size.height <= px(1.)
                })
                .collect::<Vec<_>>();
            lines.sort_by(|a, b| a.origin.y.0.total_cmp(&b.origin.y.0));
            lines
                .into_iter()
                .map(|b| (b.origin.x.0 - 16., 384. - b.origin.x.0 - b.size.width.0))
                .collect::<Vec<_>>()
        };
        assert_eq!(insets(&app), [(56., 16.), (16., 16.), (8., 24.), (8., 24.)]);
        app.press("text:贴边").unwrap();
        assert_eq!(insets(&app), [(56., 16.), (16., 16.), (0., 0.), (0., 0.)]);
    }

    #[test]
    fn basic_centers_content_when_editing_hides_accessories() {
        let mut app =
            Headless::start(EngineConfig::new(nsh_testing::windowed_root::<BasicRows>())).unwrap();
        app.first_render().unwrap();
        let positions = |app: &Headless| {
            let bounds = |s: &str| app.screen().layout(s).unwrap().unwrap().bounds;
            [
                bounds("text:名称"),
                bounds("text:别名"),
                bounds("text:说明"),
                bounds("text:每天"),
            ]
        };
        let before = positions(&app);
        let checked = before[3];
        let check = app
            .screen()
            .layout_nodes()
            .into_iter()
            .find(|n| {
                n.kind == nsh_core::ViewKind::Canvas
                    && n.bounds.origin.y >= checked.origin.y
                    && n.bounds.origin.y < checked.origin.y + checked.size.height
            })
            .expect("普通单选行应有对勾")
            .bounds;
        assert_eq!(check.size, nsh_core::Size::new(px(22.), px(22.)));
        assert_eq!(check.origin.y, checked.origin.y);
        app.press("text:切换编辑").unwrap();
        let after = positions(&app);
        assert_eq!(before.map(|b| b.origin.y), after.map(|b| b.origin.y));
    }

    #[component]
    fn NavigationList() -> impl IntoElement {
        let model = signal(
            super::ListModel::default().section(
                super::ListSection::new("pages", "")
                    .row(super::ListRow::new("a", "第一页").navigation())
                    .row(super::ListRow::new("b", "第二页").navigation()),
            ),
        );
        view()
            .flex_1()
            .child(
                view()
                    .on_press(move || model.update(|m| m.opened = None))
                    .child(text("返回")),
            )
            .child(
                view()
                    .on_press(move || model.update(|m| m.sections[0].rows.reverse()))
                    .child(text("倒序")),
            )
            .child(super::native_list(model, true, move |id, _| {
                if id == "b" {
                    model.update(|m| m.opened = Some(id.into()));
                }
            }))
    }

    #[test]
    fn basic_navigation_tracks_accepted_id_until_return() {
        let cfg = EngineConfig::new(nsh_testing::windowed_root::<NavigationList>());
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        let background = |app: &Headless| {
            app.screen()
                .view_style("label:第二页")
                .unwrap()
                .and_then(|style| style.background_color)
        };
        let normal = background(&app);
        app.press("text:第一页").unwrap();
        assert!(!app.screen().selected("label:第一页").unwrap());
        app.press("text:第二页").unwrap();
        assert!(app.screen().selected("label:第二页").unwrap());
        assert_ne!(background(&app), normal);
        app.press("text:倒序").unwrap();
        assert!(app.screen().selected("label:第二页").unwrap());
        assert!(!app.screen().selected("label:第一页").unwrap());
        app.press("text:返回").unwrap();
        assert!(!app.screen().selected("label:第二页").unwrap());
        assert_eq!(background(&app), normal);
    }

    #[component]
    fn RefreshList() -> impl IntoElement {
        let count = signal(0u32);
        let release = signal(false);
        let model = signal(workspace());
        let options = NativeListOptions::default()
            .delays_content_touches(false)
            .on_refresh(move || async move {
                count.update(|n| *n += 1);
                while !release.get_untracked() {
                    timer(std::time::Duration::from_millis(16)).await;
                }
                release.set(false);
            });
        view()
            .flex_1()
            .child(
                view()
                    .on_press(move |_: &()| release.set(true))
                    .child(text("结束刷新")),
            )
            .child(text(move || format!("刷新次数 {}", count.get())))
            .child(
                view()
                    .on_press(move |_: &()| model.update(|m| m.editing = !m.editing))
                    .child(text("切换编辑")),
            )
            .child(native_list_with_options(model, true, options, |_, _| {}))
    }

    #[test]
    fn mobile_basic_mounts_system_menus_only_for_available_rows() {
        for os in [nsh_core::platform::Os::Ios, nsh_core::platform::Os::Android] {
            let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<RefreshList>());
            cfg.environment.os = os;
            let mut app = Headless::start(cfg).unwrap();
            app.first_render().unwrap();
            let menus = |app: &Headless| {
                app.screen()
                    .layout_nodes()
                    .iter()
                    .filter(|node| node.kind == nsh_core::ViewKind::Native)
                    .count()
            };
            // 三个工作区行、强调色与自动同步。禁用行和未指定菜单的选择行不挂载。
            assert_eq!(menus(&app), 5);
            app.press("text:切换编辑").unwrap();
            assert_eq!(menus(&app), 0);
            app.press("text:切换编辑").unwrap();
            assert_eq!(menus(&app), 5);
        }
    }

    #[test]
    fn pull_refreshes_once_per_task() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<RefreshList>());
        cfg.viewport = nsh_core::Size::new(px(390.), px(360.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        let pull = |app: &mut Headless, dy| {
            app.drag(
                "text:成员",
                point(px(0.), px(dy)),
                nsh_testing::DragOptions::default(),
            )
            .unwrap();
        };
        pull(&mut app, 30.);
        assert!(app.shows("刷新次数 0"));
        pull(&mut app, 500.);
        app.wait_for("text:刷新次数 1").unwrap();
        pull(&mut app, 500.);
        assert!(app.shows("刷新次数 1"));
        app.press("text:切换编辑").unwrap();
        app.press("text:结束刷新").unwrap();
        app.wait(std::time::Duration::from_millis(300)).unwrap();
        app.press("text:切换编辑").unwrap();
        pull(&mut app, 500.);
        app.wait_for("text:刷新次数 2").unwrap();
        app.press("text:结束刷新").unwrap();
        app.wait(std::time::Duration::from_millis(300)).unwrap();
        app.press("text:切换编辑").unwrap();
        pull(&mut app, 500.);
        app.wait(std::time::Duration::from_millis(300)).unwrap();
        assert!(app.shows("刷新次数 2"));
        app.press("text:切换编辑").unwrap();
        pull(&mut app, 500.);
        app.wait_for("text:刷新次数 3").unwrap();
    }

    #[test]
    fn form_menu_and_whole_row_controls() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<ListsPage>());
        cfg.environment.os = nsh_core::platform::Os::MacOs;
        cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
        cfg.viewport = nsh_core::Size::new(px(390.), px(1800.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        let field = app.screen().id("label:工作区名称").unwrap();
        app.type_text("label:工作区名称", "Hello").unwrap();
        assert_eq!(app.screen().id("label:工作区名称").unwrap(), field);
        assert!(
            app.screen()
                .input_text("label:工作区名称")
                .unwrap()
                .unwrap()
                .contains("Hello")
        );
        assert_eq!(
            app.screen().input_text("label:别名").unwrap(),
            app.screen().input_text("label:工作区名称").unwrap()
        );
        app.right_click("text:工作区名称").unwrap();
        assert!(app.menu().is_none());
        app.right_click("text:别名").unwrap();
        app.choose_menu_item("清空名称").unwrap();
        app.wait_for("text:最近动作：别名 · 清空名称").unwrap();
        app.right_click("text:别名").unwrap();
        app.choose_menu_item("恢复默认名称").unwrap();
        app.wait_for("text:最近动作：别名 · 恢复默认名称").unwrap();
        for title in [
            "主题模式",
            "同步操作",
            "同步频率",
            "工作区备注",
            "仅一个 Item",
        ] {
            app.right_click(&format!("text:{title}")).unwrap();
            app.choose_menu_item("复制标题").unwrap();
            assert!(app.menu().is_none());
            app.wait_for(&format!("text:最近动作：{title} · 复制标题"))
                .unwrap();
        }
        let switch = app.screen().id("label:自动同步").unwrap();
        app.press("text:自动同步").unwrap();
        app.wait_for("text:最近动作：自动同步 · 关闭").unwrap();
        assert_eq!(app.screen().id("label:自动同步").unwrap(), switch);
        app.press("text:自动同步").unwrap();
        app.wait_for("text:最近动作：自动同步 · 开启").unwrap();
        app.press("text:主题模式").unwrap();
        app.press("text:深色").unwrap();
        app.wait_for("text:最近动作：深色").unwrap();
        app.press("text:同步频率").unwrap();
        app.press("text:每小时").unwrap();
        app.wait_for("text:最近动作：每小时").unwrap();
        app.press("text:同步操作").unwrap();
        app.press("text:立即同步").unwrap();
        app.wait_for("text:最近动作：同步操作 · 立即同步").unwrap();
        assert!(app.screen().texts().contains(&"更多"));
    }

    #[test]
    fn basic_action_highlight_spans_the_independent_trailing_menu() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<ListsPage>());
        cfg.environment.os = nsh_core::platform::Os::MacOs;
        cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
        cfg.viewport = nsh_core::Size::new(px(390.), px(1500.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        let screen = app.screen();
        let button = screen.press_target("text:最爱的歌曲").unwrap().unwrap();
        let bounds = screen
            .layout_nodes()
            .into_iter()
            .find(|n| n.id == button)
            .unwrap()
            .bounds;
        let menu = screen.layout("text:⋯").unwrap().unwrap().bounds;
        assert!(bounds.origin.x + bounds.size.width >= menu.origin.x + menu.size.width);
        app.press("text:⋯").unwrap();
        app.wait_for("text:播放全部").unwrap();
        assert!(!app.shows("最近动作：点击最爱的歌曲"));
        app.press("text:播放全部").unwrap();
        app.wait_for("text:最近动作：最爱的歌曲 · 播放全部")
            .unwrap();
        app.press("text:最爱的歌曲").unwrap();
        app.wait_for("text:最近动作：点击最爱的歌曲").unwrap();
    }

    #[test]
    fn section_sort_reorders_navigation_rows() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<ListsPage>());
        cfg.environment.os = nsh_core::platform::Os::MacOs;
        cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
        cfg.viewport = nsh_core::Size::new(px(390.), px(900.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        app.press("text:排序方式").unwrap();
        app.press("text:成员优先").unwrap();
        let texts = app.screen().texts();
        let position = |label| texts.iter().position(|&t| t == label).unwrap();
        assert!(position("成员") < position("导航"));
        app.press("text:成员").unwrap();
        app.wait_for("text:工作区成员").unwrap();
    }

    #[test]
    fn push_return_reject_edit_and_color_row() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<ListsPage>());
        cfg.environment.os = nsh_core::platform::Os::MacOs;
        cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
        cfg.viewport = nsh_core::Size::new(px(420.), px(1600.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        app.press("text:添加末行").unwrap();
        app.wait_for("text:新增行").unwrap();
        app.press("text:编辑").unwrap();
        app.press("text:新增行").unwrap();
        app.wait_for("text:已选 1 项").unwrap();
        app.press("text:删除末行").unwrap();
        app.wait_for("text:已选 0 项").unwrap();
        assert!(!app.shows("新增行"));
        app.press("text:完成").unwrap();
        app.press("text:导航").unwrap();
        app.wait_for("text:工作区详情").unwrap();
        app.press("text:返回").unwrap();
        app.press("text:选项").unwrap();
        assert!(!app.shows("浮窗"));
        app.press("text:拒绝导航").unwrap();
        app.press("text:详情").unwrap();
        app.wait_for("text:最近动作：已拒绝导航").unwrap();
        // 颜色行与取色面板联动
        app.press("text:#2563eb").unwrap();
        app.wait_for("label:#ef4444").unwrap();
        app.press("label:#ef4444").unwrap();
        app.wait_for("text:最近动作：强调色 · #ef4444").unwrap();
        app.press_key("escape").unwrap();
        app.press("text:取色方式").unwrap();
        app.press("text:Sheet").unwrap();
        app.press("text:#ef4444").unwrap();
        app.wait_for("text:完成").unwrap();
        app.press("label:#22c55e").unwrap();
        app.wait_for("text:最近动作：强调色 · #ef4444").unwrap();
        app.press("text:取消").unwrap();
        app.press("text:#ef4444").unwrap();
        app.press("label:#22c55e").unwrap();
        app.press("text:完成").unwrap();
        app.wait_for("text:最近动作：强调色 · #22c55e").unwrap();
        // 编辑多选与取消选择
        app.press("text:编辑").unwrap();
        let background = |app: &Headless, label: &str| {
            app.screen()
                .view_style(label)
                .unwrap()
                .and_then(|style| style.background_color)
        };
        let nav = "label:导航";
        let member = "label:成员";
        let normal = background(&app, nav);
        let id = app.screen().id(nav).unwrap();
        app.press("text:成员").unwrap();
        app.wait_for("text:已选 1 项").unwrap();
        let selected = background(&app, member);
        assert_ne!(selected, normal);
        assert_eq!(background(&app, nav), normal);
        app.press("text:导航").unwrap();
        app.wait_for("text:已选 2 项").unwrap();
        assert!(app.screen().selected(nav).unwrap());
        assert_eq!(background(&app, nav), selected);
        assert_eq!(background(&app, member), selected);
        app.press("text:全选").unwrap();
        app.wait_for("text:已选 16 项").unwrap();
        assert_eq!(background(&app, "label:详情"), selected);
        app.press("text:导航").unwrap();
        app.wait_for("text:已选 15 项").unwrap();
        assert!(!app.screen().selected(nav).unwrap());
        assert_eq!(background(&app, nav), normal);
        assert_eq!(background(&app, member), selected);
        app.press("text:全选").unwrap();
        app.press("text:取消全选").unwrap();
        app.wait_for("text:已选 0 项").unwrap();
        assert_eq!(app.screen().id(nav).unwrap(), id);
        assert_eq!(background(&app, member), normal);
        app.press("text:成员").unwrap();
        app.wait_for("text:已选 1 项").unwrap();
        app.press("text:完成").unwrap();
        assert_eq!(background(&app, member), normal);
        app.press("text:编辑").unwrap();
        app.wait_for("text:已选 0 项").unwrap();
    }

    #[test]
    fn showcase_cards_grid_and_large_title_pages_work() {
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<ListsPage>());
        cfg.environment.os = nsh_core::platform::Os::MacOs;
        cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
        cfg.viewport = nsh_core::Size::new(px(420.), px(1200.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();

        // 卡片网格专题页（含单选激活态、卡片/列表切换、新增与多选删除）
        app.press("text:卡片网格").unwrap();
        app.wait_for("text:共 6 张卡片").unwrap();
        // 验证双列卡片同行并排布局
        let left_card = app
            .screen()
            .layout("text:My Notes")
            .unwrap()
            .unwrap()
            .bounds;
        let right_card = app
            .screen()
            .layout("text:研发文档")
            .unwrap()
            .unwrap()
            .bounds;
        assert!(
            right_card.origin.x > left_card.origin.x + px(80.),
            "卡片网格应按多列并排渲染: left={left_card:?} right={right_card:?}"
        );
        // 点击切换到另一张激活卡片
        app.press("text:研发文档").unwrap();
        app.wait_for("text:当前激活：研发文档").unwrap();
        // 切换为普通列表模式后仍保持单选激活，并可切回卡片网格
        app.press("text:列表").unwrap();
        app.wait_for("text:共 6 项").unwrap();
        let list_top = app
            .screen()
            .layout("text:My Notes")
            .unwrap()
            .unwrap()
            .bounds;
        let list_second = app
            .screen()
            .layout("text:研发文档")
            .unwrap()
            .unwrap()
            .bounds;
        assert!(
            list_second.origin.y > list_top.origin.y + px(20.),
            "切回列表模式后应纵向排列: top={list_top:?} second={list_second:?}"
        );
        app.press("text:卡片").unwrap();
        app.wait_for("text:共 6 张卡片").unwrap();

        app.press("text:新增卡片").unwrap();
        app.wait_for("text:共 7 张卡片").unwrap();
        app.press("text:编辑").unwrap();
        app.wait_for("text:已选 0 项").unwrap();
        app.press("text:My Notes").unwrap();
        app.wait_for("text:已选 1 项").unwrap();
        app.press("text:删除所选").unwrap();
        app.wait_for("text:已删除 1 张卡片").unwrap();
        app.press("text:完成").unwrap();
        app.wait_for("text:共 6 张卡片").unwrap();
        app.press("text:返回").unwrap();
        app.wait_for("text:专题演示").unwrap();

        // 大标题折叠联动专题页：桌面默认仅图标，开启本端联动后展开，并验证子页往返
        app.press("text:大标题折叠联动").unwrap();
        app.wait_for("text:本端仅图标").unwrap();
        app.press("text:开启联动").unwrap();
        app.wait_for("text:大标题已展开").unwrap();
        app.wait_for("text:示例笔记 01.md").unwrap();
        app.press("text:示例笔记 01.md").unwrap();
        app.wait_for("text:所属工作区：My Notes").unwrap();
        app.press("text:返回").unwrap();
        app.wait_for("text:示例笔记 01.md").unwrap();
        app.press("text:返回").unwrap();
        app.wait_for("text:专题演示").unwrap();

        // 拖拽排序专题页：验证拖动右侧排序把手重排以及重置顺序
        app.press("text:拖拽排序").unwrap();
        app.wait_for("text:BY2").unwrap();
        app.wait_for("text:The Dø").unwrap();
        app.drag(
            "label:拖动排序 BY2",
            point(px(0.), px(140.)),
            nsh_testing::DragOptions::default(),
        )
        .unwrap();
        app.wait_for("text:BY2：第 1 位 → 第 3 位").unwrap();
        app.press("text:重置").unwrap();
        app.wait_for("text:已重置为默认顺序").unwrap();
        app.press("text:返回").unwrap();
        app.wait_for("text:专题演示").unwrap();
    }

    #[test]
    fn basic_item_padding_and_android_transparent_large_title_inset_work() {
        use super::{ListModel, ListRow, ListSection};
        use nsh_components::ui::LargeTitleCollapsePlatforms;
        use nsh_core::EdgeInsets;

        #[component]
        fn PaddedCardsAndLargeTitle() -> impl IntoElement {
            let collapsed = signal(false);
            let platforms = signal(LargeTitleCollapsePlatforms::default());
            let mut m = ListModel {
                cards: true,
                ..ListModel::default()
            };
            let mut sec = ListSection::new("s", "工作区");
            for i in 1..=12 {
                sec = sec.row(
                    ListRow::new(format!("c{i}"), format!("卡片 {i}"))
                        .subtitle("说明")
                        .checked(i == 1),
                );
            }
            m = m.section(sec);
            let model = signal(m);
            nsh_components::base::nav_stack().flex_1().child(
                nsh_components::base::nav_page()
                    .key("android-large")
                    .title("工作区")
                    .header_title_align(nsh_core::HeaderTitleAlign::Center)
                    .header_large_title(true)
                    .header_transparent(true)
                    .header_background_on_scroll(true)
                    .child(
                        view()
                            .flex_1()
                            .child(native_list_with_options(
                                model,
                                true,
                                NativeListOptions::default()
                                    .navigation_page()
                                    .large_title_collapsed(collapsed)
                                    .large_title_collapse_platforms(platforms)
                                    .item_padding(EdgeInsets {
                                        top: px(18.),
                                        right: px(20.),
                                        bottom: px(18.),
                                        left: px(24.),
                                    }),
                                |_, _| {},
                            ))
                            .child(
                                view()
                                    .flex_row()
                                    .gap_2()
                                    .child(text(move || {
                                        if collapsed.get() {
                                            "状态：已折叠"
                                        } else {
                                            "状态：已展开"
                                        }
                                    }))
                                    .child(
                                        nsh_components::ui::button()
                                            .on_press(move |_: &_| {
                                                platforms.update(|p| p.android = !p.android)
                                            })
                                            .child("切换安卓联动"),
                                    ),
                            ),
                    ),
            )
        }

        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<PaddedCardsAndLargeTitle>());
        cfg.environment.os = nsh_core::platform::Os::Android;
        cfg.environment.idiom = nsh_core::platform::Idiom::Phone;
        cfg.header_heights = (px(56.), px(96.));
        cfg.viewport = nsh_core::Size::new(px(400.), px(600.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        // Android 默认常驻仅图标（collapsed = true）
        app.wait_for("text:状态：已折叠").unwrap();

        let first = app.screen().layout("text:卡片 1").unwrap().unwrap().bounds;
        assert!(
            first.origin.y >= px(56.),
            "Android 透明大标题下列表首项不应与标题栏重叠: {first:?}"
        );
        // 显式开启 Android 联动后，顶部恢复展开，向下滚动超过阈值后同步折叠
        app.press("text:切换安卓联动").unwrap();
        app.wait_for("text:状态：已展开").unwrap();
        app.drag(
            "text:卡片 5",
            point(px(0.), px(-260.)),
            nsh_testing::DragOptions::default(),
        )
        .unwrap();
        app.wait_for("text:状态：已折叠").unwrap();
    }

    #[test]
    fn card_layout_height_modes_and_responsive_columns_work() {
        use super::{ListModel, ListRow, ListSection};
        use nsh_components::ui::{ListCardHeight, ListCardLayout};

        // 验证最小卡宽与最大列数的自适应列数计算
        let default_layout = ListCardLayout::default();
        assert_eq!(default_layout.columns_for_width(375.), 2);
        assert_eq!(default_layout.columns_for_width(440.), 2);
        assert_eq!(default_layout.columns_for_width(820.), 4);
        let compact = ListCardLayout::default().min_width(px(118.)).max_columns(3);
        assert_eq!(compact.columns_for_width(440.), 3);
        assert_eq!(compact.columns_for_width(375.), 2);
        let single = ListCardLayout::default().max_columns(1);
        assert_eq!(single.columns_for_width(820.), 1);

        #[component]
        fn CardHeightModes() -> impl IntoElement {
            let layout = signal(ListCardLayout::default());
            let model = signal(
                ListModel {
                    cards: true,
                    ..ListModel::default()
                }
                .section(
                    ListSection::new("s", "卡片")
                        .row(
                            ListRow::new("a", "第一行超长标题卡片示例内容折行测试")
                                .subtitle("第一行非常长的副标题内容，用于在双列卡片网格下撑开多行高度以便验证等高策略")
                                .checked(true),
                        )
                        .row(ListRow::new("b", "短卡"))
                        .row(ListRow::new("c", "二行左"))
                        .row(ListRow::new("d", "二行右")),
                ),
            );
            view()
                .flex_1()
                .child(native_list_with_options(
                    model,
                    true,
                    NativeListOptions::default().card_layout(layout),
                    |_, _| {},
                ))
                .child(
                    view()
                        .flex_row()
                        .gap_2()
                        .child(
                            nsh_components::ui::button()
                                .on_press(move |_: &_| {
                                    layout.update(|c| c.height = ListCardHeight::EqualRow)
                                })
                                .child("同行等高"),
                        )
                        .child(
                            nsh_components::ui::button()
                                .on_press(move |_: &_| {
                                    layout.update(|c| c.height = ListCardHeight::Intrinsic)
                                })
                                .child("各自高度"),
                        )
                        .child(
                            nsh_components::ui::button()
                                .on_press(move |_: &_| layout.update(|c| c.max_columns = 1))
                                .child("单列"),
                        ),
                )
        }

        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<CardHeightModes>());
        cfg.environment.os = nsh_core::platform::Os::MacOs;
        cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
        cfg.viewport = nsh_core::Size::new(px(420.), px(800.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();

        let card_height = |app: &Headless, label: &str| {
            let selector = format!("label:{label}");
            let id = app.screen().press_target(&selector).unwrap().unwrap();
            app.screen()
                .layout_nodes()
                .into_iter()
                .find(|n| n.id == id)
                .unwrap()
                .bounds
                .size
                .height
        };
        // 默认 Uniform：第二行短卡与第一行长卡统一高度
        app.wait(std::time::Duration::from_millis(50)).unwrap();
        let h_a_u = card_height(&app, "第一行超长标题卡片示例内容折行测试");
        let h_c_u = card_height(&app, "二行左");
        assert!(
            (h_a_u.0 - h_c_u.0).abs() <= 2.0,
            "默认 Uniform 模式所有卡片应统一高度: a={h_a_u:?} c={h_c_u:?}"
        );

        // 切至 EqualRow：第一行两张卡片严格等高，且高于第二行短卡
        app.press("text:同行等高").unwrap();
        app.wait(std::time::Duration::from_millis(50)).unwrap();
        let h_a = card_height(&app, "第一行超长标题卡片示例内容折行测试");
        let h_b = card_height(&app, "短卡");
        let h_c = card_height(&app, "二行左");
        assert!(
            (h_a.0 - h_b.0).abs() <= 1.0,
            "同行应等高: a={h_a:?} b={h_b:?}"
        );
        assert!(
            h_a.0 > h_c.0 + 4.0,
            "EqualRow 不应把第二行也拉高: a={h_a:?} c={h_c:?}"
        );

        // 切至 Intrinsic：第一行两张卡片按各自内容高度排版
        app.press("text:各自高度").unwrap();
        app.wait(std::time::Duration::from_millis(50)).unwrap();
        let h_a_i = card_height(&app, "第一行超长标题卡片示例内容折行测试");
        let h_b_i = card_height(&app, "短卡");
        assert!(
            h_a_i.0 > h_b_i.0 + 4.0,
            "Intrinsic 模式应按各自内容高度排版: a={h_a_i:?} b={h_b_i:?}"
        );

        // 切至单列：第二张卡片落到第一张下方
        app.press("text:单列").unwrap();
        app.wait(std::time::Duration::from_millis(50)).unwrap();
        let top_a = app
            .screen()
            .layout("label:第一行超长标题卡片示例内容折行测试")
            .unwrap()
            .unwrap()
            .bounds;
        let top_b = app.screen().layout("label:短卡").unwrap().unwrap().bounds;
        assert!(
            top_b.origin.y > top_a.origin.y + px(30.),
            "单列模式应纵向排列: a={top_a:?} b={top_b:?}"
        );
    }

    #[test]
    fn windows_and_linux_basic_context_menu_use_shared_menu() {
        use nsh_core::platform::{Idiom, Os};
        for os in [Os::Windows, Os::Linux] {
            let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<ListsPage>());
            cfg.environment.os = os;
            cfg.environment.idiom = Idiom::Desktop;
            cfg.viewport = nsh_core::Size::new(px(420.), px(1800.));
            let mut app = Headless::start(cfg).unwrap();
            app.first_render().unwrap();
            app.right_click("text:别名").unwrap();
            assert!(app.menu().is_none(), "{os:?} 不应弹出系统原生菜单");
            app.wait_for("text:清空名称").unwrap();
            app.press("text:清空名称").unwrap();
            app.wait_for("text:最近动作：别名 · 清空名称").unwrap();
            app.right_click("text:主题模式").unwrap();
            assert!(app.menu().is_none(), "{os:?} 选择行菜单应走共享菜单");
            app.wait_for("text:复制标题").unwrap();
            app.press("text:复制标题").unwrap();
            app.wait_for("text:最近动作：主题模式 · 复制标题").unwrap();
        }
    }

    #[component]
    fn OpenedNavRow() -> impl IntoElement {
        use super::{ListAction, ListModel, ListRow, ListSection, native_list};
        let model = signal(
            ListModel::default().section(
                ListSection::new("workspace", "工作区")
                    .row(ListRow::new("nav", "导航").navigation())
                    .row(ListRow::new("other", "其他")),
            ),
        );
        native_list(model, true, move |id, action| {
            if action == ListAction::Open {
                model.update(|m| m.opened = Some(id.into()));
            }
        })
    }

    #[test]
    fn basic_rows_hover_and_opened_follow_tree_palette() {
        use nsh_core::platform::{Idiom, Os};
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<ListsPage>());
        cfg.environment.os = Os::Windows;
        cfg.environment.idiom = Idiom::Desktop;
        cfg.viewport = nsh_core::Size::new(px(420.), px(1800.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        let row_backgrounds = |app: &Headless, selector: &str| {
            let target = app.screen().layout(selector).unwrap().unwrap().bounds;
            app.screen()
                .layout_nodes()
                .into_iter()
                .filter(|n| {
                    n.bounds.size.width >= px(200.)
                        && n.bounds.size.height <= px(100.)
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
        // 悬停普通导航行时使用 accent 半透明底色，与 Tree 的 hover 色阶一致。
        let nav_before = app
            .screen()
            .view_style("label:导航")
            .unwrap()
            .and_then(|s| s.background_color);
        assert!(nav_before.is_none(), "未悬停导航行不应有背景色");
        app.hover("text:导航").unwrap();
        let expected_hover = app
            .screen()
            .view_style("label:导航")
            .unwrap()
            .and_then(|s| s.background_color)
            .expect("导航行悬停后应出现背景高亮");
        assert!(
            (expected_hover & 0xff) < 0xff,
            "悬停底色应为半透明 accent，实际为 #{expected_hover:08x}"
        );
        // 悬停取色器、Picker、开关、Wheel 和 Dropdown 行时均显示一致的悬停色。
        for selector in [
            "text:强调色",
            "text:主题模式",
            "text:自动同步",
            "text:同步频率",
            "text:同步操作",
        ] {
            let before = row_backgrounds(&app, selector);
            assert!(
                !before.contains(&expected_hover),
                "{selector} 未悬停时不应已有悬停色: {before:?}"
            );
            app.hover(selector).unwrap();
            let after = row_backgrounds(&app, selector);
            assert!(
                after.contains(&expected_hover),
                "{selector} 悬停后缺少统一的 Tree 风格背景色: after={after:?}, expected=#{expected_hover:08x}"
            );
        }
        // 打开导航行后的高亮与悬停色同属 accent 色系，且更饱和（不透明 accent）。
        let mut opened_cfg = EngineConfig::new(nsh_testing::windowed_root::<OpenedNavRow>());
        opened_cfg.environment.os = Os::Windows;
        opened_cfg.environment.idiom = Idiom::Desktop;
        let mut opened_app = Headless::start(opened_cfg).unwrap();
        opened_app.first_render().unwrap();
        opened_app.press("text:导航").unwrap();
        opened_app.hover("text:其他").unwrap();
        let opened_bg = opened_app
            .screen()
            .view_style("label:导航")
            .unwrap()
            .and_then(|s| s.background_color)
            .expect("导航行打开后应保持高亮背景");
        assert_eq!(
            opened_bg & 0xffff_ff00,
            expected_hover & 0xffff_ff00,
            "打开高亮 #{opened_bg:08x} 应与悬停 #{expected_hover:08x} 使用同一 accent 色系"
        );
        assert!(
            (opened_bg & 0xff) > (expected_hover & 0xff),
            "打开高亮应比悬停态更深"
        );
        // ColorPicker 行的轻点背景层必须排在行内容之前，避免脉冲动画遮盖文字与色点。
        let color_title = app.screen().id("text:强调色").unwrap();
        let color_bounds = app.screen().layout("text:强调色").unwrap().unwrap().bounds;
        let nodes = app.screen().layout_nodes();
        let title_pos = nodes.iter().position(|n| n.id == color_title).unwrap();
        let tap_positions: Vec<_> = nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| {
                n.bounds.size.width >= px(200.)
                    && n.bounds.size.height <= px(100.)
                    && n.bounds.origin.y <= color_bounds.origin.y
                    && n.bounds.origin.y + n.bounds.size.height
                        >= color_bounds.origin.y + color_bounds.size.height
            })
            .filter(|(_, n)| {
                app.screen()
                    .view_style(&format!("view:{}", n.id))
                    .ok()
                    .flatten()
                    .and_then(|s| s.background_color)
                    == Some(opened_bg)
            })
            .map(|(idx, _)| idx)
            .collect();
        assert!(
            !tap_positions.is_empty() && tap_positions.iter().all(|&pos| pos < title_pos),
            "ColorPicker 的 tap_layer 应位于标题之前（背景层）: tap={tap_positions:?}, title={title_pos}"
        );
        // 分组标题菜单与顶部 Dropdown NativeTrigger 在悬停时应呈现柔和的透明度反馈。
        for selector in ["text:取色方式", "text:选项"] {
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
        // 纯展示行（ListKind::Static）不应包裹可点击按钮，也不显示悬停背景。
        let before_static = row_backgrounds(&app, "text:纯展示行");
        app.hover("text:纯展示行").unwrap();
        let after_static = row_backgrounds(&app, "text:纯展示行");
        assert_eq!(after_static, before_static, "纯展示行悬停不应出现高亮背景");
        assert!(
            !after_static.contains(&expected_hover),
            "纯展示行不应包含悬停高亮色"
        );
    }

    #[test]
    fn gallery_about_rows_are_static_and_theme_menu_settings_page_works() {
        use nsh_core::platform::{Idiom, Os};
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<GalleryHome>());
        cfg.environment.os = Os::Windows;
        cfg.environment.idiom = Idiom::Desktop;
        cfg.viewport = nsh_core::Size::new(px(460.), px(900.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        // 「关于」页纯展示行不应响应点击。
        app.press("text:关于").unwrap();
        app.wait_for("text:UI 库").unwrap();
        assert!(
            app.screen().press_target("text:UI 库").unwrap().is_none(),
            "关于页纯展示行不应存在点击目标"
        );
        app.press("text:返回").unwrap();
        app.wait_for("text:主题切换").unwrap();
        // 「主题切换 → 菜单弹出方式」应包含 6 个平台开关并可切换全局偏好。
        app.press("text:主题切换").unwrap();
        app.wait_for("text:菜单弹出方式").unwrap();
        app.press("text:菜单弹出方式").unwrap();
        for label in ["iOS", "Android", "macOS", "Windows", "Linux", "Web"] {
            app.wait_for(&format!("text:{label}")).unwrap();
        }
        assert!(app.shows("NSH 共享"));
        let ios_switch = app.screen().id("label:iOS").unwrap();
        let mac_switch = app.screen().id("label:macOS").unwrap();
        app.press("text:Windows").unwrap();
        app.wait_for("text:优先原生").unwrap();
        // 切换当前平台开关并更新顶部纯展示行文本时，不应重建其他开关实例。
        assert_eq!(app.screen().id("label:iOS").unwrap(), ios_switch);
        assert_eq!(app.screen().id("label:macOS").unwrap(), mac_switch);
        app.press("text:恢复默认设置").unwrap();
        app.wait_for("text:NSH 共享").unwrap();
        assert_eq!(app.screen().id("label:iOS").unwrap(), ios_switch);
        assert_eq!(app.screen().id("label:macOS").unwrap(), mac_switch);

        // Android 端切换 Android 开关同样不重建其他开关实例。
        let mut android_cfg = EngineConfig::new(nsh_testing::windowed_root::<GalleryHome>());
        android_cfg.environment.os = Os::Android;
        android_cfg.environment.idiom = Idiom::Phone;
        android_cfg.viewport = nsh_core::Size::new(px(390.), px(900.));
        let mut android = Headless::start(android_cfg).unwrap();
        android.first_render().unwrap();
        android.press("text:主题切换").unwrap();
        android.wait_for("text:菜单弹出方式").unwrap();
        android.press("text:菜单弹出方式").unwrap();
        android.wait_for("text:优先原生").unwrap();
        let ios_switch = android.screen().id("label:iOS").unwrap();
        let mac_switch = android.screen().id("label:macOS").unwrap();
        android.press("text:Android").unwrap();
        android.wait_for("text:NSH 共享").unwrap();
        assert_eq!(android.screen().id("label:iOS").unwrap(), ios_switch);
        assert_eq!(android.screen().id("label:macOS").unwrap(), mac_switch);
    }

    #[component]
    fn DynamicSectionSwitchPage() -> impl IntoElement {
        use super::{ListAction, ListModel, ListRow, ListSection};
        let show_extra = signal(false);
        let model = signal(ListModel::default());
        effect(move || {
            let expanded = show_extra.get();
            let mut m = ListModel::default().section(
                ListSection::new("opts", "").row(ListRow::new("toggle", "替换").switch(expanded)),
            );
            if expanded {
                m = m.section(
                    ListSection::new("extra", "")
                        .row(ListRow::new("replace_val", "替换为").input("", false)),
                );
            }
            model.set(m);
        });
        view().flex_1().child(native_list_with_options(
            model,
            true,
            NativeListOptions::default().navigation_page(),
            move |id, action| {
                if id == "toggle"
                    && let ListAction::Switch(v) = action
                {
                    show_extra.set(v);
                }
            },
        ))
    }

    #[test]
    fn switch_inserting_section_keeps_tap_highlight_and_android_nav_inset() {
        use nsh_core::platform::{Idiom, Os};
        use std::time::{Duration, SystemTime};
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<DynamicSectionSwitchPage>());
        cfg.environment.os = Os::Android;
        cfg.environment.idiom = Idiom::Phone;
        cfg.viewport = nsh_core::Size::new(px(390.), px(844.));
        cfg.clock = nsh_core::time::Clock::manual(SystemTime::UNIX_EPOCH);
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();
        app.wait_for("text:替换").unwrap();

        // Android 透明导航页在尚未收到窗口 inset 时，应按状态栏 + 56dp 预留顶部避让（含安全区占位时不回弹）。
        let row_y = app
            .screen()
            .layout("text:替换")
            .unwrap()
            .unwrap()
            .bounds
            .origin
            .y;
        assert!(
            row_y >= px(56.),
            "Android navigation_page 首帧顶部避让应不低于 56dp，实际 row_y={row_y:?}"
        );

        // 点击「替换」触发下方新增分组（导致 structure 变更重建行），行上的 225ms 轻点高亮动画仍应完整播放。
        let before = app.clock().now();
        app.press("text:替换").unwrap();
        let elapsed = app.clock().now().saturating_duration_since(before);
        app.wait_for("text:替换为").unwrap();
        assert!(
            (Duration::from_millis(220)..Duration::from_millis(270)).contains(&elapsed),
            "结构重建后「替换」行的轻点高亮动画不应丢失，实际耗时 {elapsed:?}"
        );
    }

    #[test]
    fn android_back_exits_native_list_editing_before_popping_page() {
        use nsh_core::platform::{Idiom, Os};
        let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<ListsPage>());
        cfg.environment.os = Os::Android;
        cfg.environment.idiom = Idiom::Phone;
        cfg.viewport = nsh_core::Size::new(px(390.), px(844.));
        let mut app = Headless::start(cfg).unwrap();
        app.first_render().unwrap();

        // 推入「卡片网格」子页并进入编辑态。
        app.press("text:卡片网格").unwrap();
        app.wait_for("text:共 6 张卡片").unwrap();
        app.press("text:编辑").unwrap();
        app.wait_for("text:已选 0 项").unwrap();

        // 第一次 Android 返回键应先退出编辑态，不弹出子页。
        app.back().unwrap();
        app.wait_for("text:返回键退出编辑").unwrap();
        app.wait_for("text:共 6 张卡片").unwrap();

        // 退出编辑态后再按 Android 返回键，正常退回上一页。
        app.back().unwrap();
        app.wait_for("text:专题演示").unwrap();
    }

    #[test]
    fn floating_action_button_and_selection_toolbar_pages_work() {
        use nsh_core::platform::{Idiom, Os};
        #[component]
        fn FabPage() -> impl IntoElement {
            gallery::page("floating-action-button")
        }
        #[component]
        fn SelectionToolbarPage() -> impl IntoElement {
            gallery::page("selection-toolbar")
        }

        let mut fab_cfg = EngineConfig::new(nsh_testing::windowed_root::<FabPage>());
        fab_cfg.environment.os = Os::Android;
        fab_cfg.environment.idiom = Idiom::Phone;
        fab_cfg.viewport = nsh_core::Size::new(px(390.), px(844.));
        let mut fab = Headless::start(fab_cfg).unwrap();
        fab.first_render().unwrap();
        fab.wait_for("text:已触发新建次数：0").unwrap();
        fab.press("label:快速添加").unwrap();
        fab.wait_for("text:已触发新建次数：1").unwrap();

        let mut bar_cfg = EngineConfig::new(nsh_testing::windowed_root::<SelectionToolbarPage>());
        bar_cfg.environment.os = Os::Android;
        bar_cfg.environment.idiom = Idiom::Phone;
        bar_cfg.viewport = nsh_core::Size::new(px(390.), px(844.));
        let mut bar = Headless::start(bar_cfg).unwrap();
        bar.first_render().unwrap();
        bar.wait_for("text:已选 2 项").unwrap();
        bar.wait_for("text:更多").unwrap();
        bar.wait_for("text:删除").unwrap();
        // Android 返回键在编辑态下退出多选并隐藏底部操作栏。
        bar.back().unwrap();
        bar.wait_for("text:已退出多选模式").unwrap();
        // 重新进入编辑后，选择数量变化应实时刷新左右操作按钮的启用状态。
        bar.press("text:进入编辑").unwrap();
        bar.wait_for("text:已选 0 项").unwrap();
        bar.press("text:架构设计.md").unwrap();
        bar.wait_for("text:已选 1 项").unwrap();
        bar.press("text:周报草稿.md").unwrap();
        bar.wait_for("text:已选 2 项").unwrap();
        bar.press("text:删除").unwrap();
        bar.wait_for("text:已删除 2 项").unwrap();
        bar.wait_for("text:已选 0 项").unwrap();
    }
}

#[test]
fn static_row_disables_press_and_default_selection() {
    let info = ListRow::info("ver", "版本", "0.1.0");
    assert_eq!(info.kind, ListKind::Static);
    assert!(!info.selectable);
    let flagged = ListRow::new("env", "环境").value("prod").static_row();
    assert_eq!(flagged.kind, ListKind::Static);
    assert!(!flagged.selectable);
    let model = ListModel::default().section(
        ListSection::new("about", "关于")
            .row(info)
            .row(flagged.menu(&["复制"])),
    );
    assert_eq!(model.press("ver"), None);
    assert!(!model.accepts("ver", &ListAction::Press));
    assert!(model.accepts("env", &ListAction::Menu("复制".into())));
}

#[test]
fn swatch_and_switch_style_do_not_change_action_semantics() {
    let picker = ListRow::new("theme", "主题")
        .picker(&["蓝", "白"], "白")
        .swatch("蓝", 0xff123456)
        .swatch("白", 0xffffff);
    assert_eq!(picker.swatches["蓝"], 0x123456);
    let toggle = ListRow::new("toggle", "同步").switch(true);
    assert_eq!(toggle.android_switch_style, AndroidSwitchStyle::Capsule);
    let list = ListModel::default().section(
        ListSection::new("s", "设置")
            .row(picker)
            .row(toggle.android_switch_style(AndroidSwitchStyle::Compact)),
    );
    assert!(list.accepts("theme", &ListAction::Choose("蓝".into())));
    assert!(!list.accepts("theme", &ListAction::Choose("红".into())));
    assert_eq!(list.press("toggle"), Some(ListAction::Switch(false)));
}

#[test]
fn trailing_menu_and_dialog_preserve_row_identity() {
    let mut model = ListModel::default().section(
        ListSection::new("group", "分组")
            .header_menu("排序", &["默认"], "默认")
            .header_menu_arrow(false)
            .row(
                ListRow::new("songs", "歌单")
                    .glyph("♥", 0xf43f69)
                    .trailing_menu("⋯", &["播放全部"]),
            )
            .row(
                ListRow::new("color", "主题")
                    .dialog_picker(&["红色", "蓝色"], "蓝色")
                    .dialog_title(false),
            ),
    );
    assert!(ListRow::default().dialog_title);
    let color = model.row_mut("color").unwrap();
    assert!(color.picker_dialog && !color.dialog_title);
    assert_eq!(color.title, "主题");
    assert!(model.sections[0].hide_header_arrow);
    assert_eq!(model.press("songs"), Some(ListAction::Press));
    let action = ListAction::Dropdown("播放全部".into());
    assert!(model.accepts("songs", &action));
    assert!(!model.accepts("songs", &ListAction::Dropdown("删除".into())));
    let choice = ListAction::Choose("红色".into());
    assert!(model.accepts("color", &choice));
    model.editing = true;
    assert!(!model.accepts("songs", &action));
    assert!(!model.accepts("color", &choice));
    assert_eq!(model.press("songs"), Some(ListAction::Select(true)));
}

#[test]
fn button_rows_keep_press_semantics_and_alignment() {
    let mut m = ListModel::default().section(
        ListSection::new("actions", "")
            .row(ListRow::new("save", "保存").button())
            .row(ListRow::new("reset", "还原").button_leading())
            .row(ListRow::new("disabled", "禁用").button().disabled(true)),
    );
    assert_eq!(
        m.row_mut("save").unwrap().button_alignment,
        Some(ListButtonAlignment::Center)
    );
    assert_eq!(
        m.row_mut("reset").unwrap().button_alignment,
        Some(ListButtonAlignment::Leading)
    );
    assert!(!m.row_mut("save").unwrap().selectable);
    assert!(!m.row_mut("reset").unwrap().selectable);
    assert!(
        ListRow::new("choice", "选择")
            .button()
            .selectable(true)
            .selectable
    );
    assert_eq!(m.press("save"), Some(ListAction::Press));
    assert_eq!(m.press("reset"), Some(ListAction::Press));
    assert_eq!(m.press("disabled"), None);
    assert_eq!(ListRow::new("plain", "普通").button_alignment, None);
}

#[test]
fn search_row_is_a_controlled_input() {
    let m = ListModel::default()
        .section(ListSection::new("query", "").row(ListRow::new("q", "搜索").search("笔记")));
    assert!(m.accepts("q", &ListAction::Input("笔".into())));
    assert_eq!(m.sections[0].rows[0].value, "笔记");
    assert!(m.sections[0].rows[0].search);
    assert_eq!(m.sections[0].rows[0].input_align, ListInputAlign::Leading);
    assert_eq!(m.press("q"), None);
}

#[test]
fn row_colors_and_input_alignment_builders_preserve_defaults_and_overrides() {
    let default_input = ListRow::new("name", "名称").input("abc", false);
    assert_eq!(default_input.input_align, ListInputAlign::Trailing);
    assert_eq!(default_input.title_color, ListColor::Default);
    assert_eq!(default_input.subtitle_color, ListColor::Default);
    assert_eq!(default_input.value_color, ListColor::Default);
    assert_eq!(default_input.chevron_color, ListColor::Default);

    let custom = ListRow::new("item", "标题")
        .navigation()
        .subtitle("副标题")
        .value("值")
        .title_color(ListColor::Primary)
        .subtitle_color(ListColor::Rgb(0xd97706))
        .value_color(ListColor::Muted)
        .chevron_color(ListColor::Primary)
        .input_align(ListInputAlign::Center);
    assert_eq!(custom.title_color, ListColor::Primary);
    assert_eq!(custom.subtitle_color, ListColor::Rgb(0xd97706));
    assert_eq!(custom.value_color, ListColor::Muted);
    assert_eq!(custom.chevron_color, ListColor::Primary);
    assert_eq!(custom.input_align, ListInputAlign::Center);
}

#[test]
fn reorder_model_validates_constraints_and_moves_rows() {
    let mut m = ListModel {
        reordering: true,
        ..ListModel::default()
    }
    .section(
        ListSection::new("s", "排序")
            .row(ListRow::new("a", "第一"))
            .row(ListRow::new("b", "第二"))
            .row(ListRow::new("c", "第三"))
            .row(ListRow::new("locked", "锁定").reorderable(false)),
    );

    assert!(m.accepts(
        "a",
        &ListAction::Reorder {
            section: "s".into(),
            from: 0,
            to: 2,
        }
    ));
    // 不可拖入非 reorderable 行或原地移动
    assert!(!m.accepts(
        "a",
        &ListAction::Reorder {
            section: "s".into(),
            from: 0,
            to: 3,
        }
    ));
    assert!(!m.accepts(
        "locked",
        &ListAction::Reorder {
            section: "s".into(),
            from: 3,
            to: 0,
        }
    ));
    assert!(!m.accepts(
        "a",
        &ListAction::Reorder {
            section: "s".into(),
            from: 0,
            to: 0,
        }
    ));

    assert!(m.reorder_row("s", 0, 2));
    let ids: Vec<&str> = m.sections[0].rows.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["b", "c", "a", "locked"]);

    // 编辑多选或关闭排序模式时拒绝排序事件
    m.editing = true;
    assert!(!m.accepts(
        "b",
        &ListAction::Reorder {
            section: "s".into(),
            from: 0,
            to: 1,
        }
    ));
    m.editing = false;
    m.reordering = false;
    assert!(!m.accepts(
        "b",
        &ListAction::Reorder {
            section: "s".into(),
            from: 0,
            to: 1,
        }
    ));
}

#[test]
fn desktop_edit_mode_selected_row_keeps_selection_color_on_hover() {
    use nsh_core::{MountItem, platform::ColorScheme, prelude::*};
    use nsh_engine::EngineConfig;
    use nsh_testing::Headless;
    use std::{
        collections::HashMap,
        sync::{Arc, Mutex},
    };

    #[component]
    fn EditHoverList() -> impl IntoElement {
        let mut init = ListModel {
            editing: true,
            ..ListModel::default()
        }
        .section(
            ListSection::new("s", "文件")
                .row(ListRow::new("a", "已选文件"))
                .row(ListRow::new("b", "未选文件")),
        );
        init.selected.insert("a".into());
        let model = signal(init);
        view()
            .flex_1()
            .child(native_list(model, true, move |id, a| {
                if let ListAction::Select(on) = a {
                    model.update(|m| {
                        if on {
                            m.selected.insert(id.into());
                        } else {
                            m.selected.remove(id);
                        }
                    });
                }
            }))
    }

    let mut cfg = EngineConfig::new(nsh_testing::windowed_root::<EditHoverList>());
    cfg.environment.os = nsh_core::platform::Os::MacOs;
    cfg.environment.idiom = nsh_core::platform::Idiom::Desktop;
    cfg.environment.color_scheme = ColorScheme::Light;
    cfg.viewport = nsh_core::Size::new(px(400.), px(500.));
    let mut app = Headless::start(cfg).unwrap();
    let fills = Arc::new(Mutex::new(HashMap::new()));
    let observed = fills.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                observed
                    .lock()
                    .unwrap()
                    .insert(*id, style.background_color.0);
            }
        }
    });
    app.first_render().unwrap();

    let sel_id = app
        .screen()
        .press_target("label:已选文件")
        .unwrap()
        .unwrap();
    let unsel_id = app
        .screen()
        .press_target("label:未选文件")
        .unwrap()
        .unwrap();
    let sel_before = fills.lock().unwrap().get(&sel_id).copied().unwrap_or(0);
    let unsel_before = fills.lock().unwrap().get(&unsel_id).copied().unwrap_or(0);
    assert_ne!(sel_before, 0, "已选行应有选中底色");
    assert_eq!(unsel_before, 0, "未选行初始底色应透明");

    // 悬停已选行时保持选中底色不变，不切为淡蓝 accent 悬停色。
    app.hover("label:已选文件").unwrap();
    let sel_hovered = fills.lock().unwrap().get(&sel_id).copied().unwrap_or(0);
    assert_eq!(sel_hovered, sel_before, "已选行悬停时不应被 hover 色覆盖");

    // 悬停未选行时仍应正常显示 hover 高亮色。
    app.hover("label:未选文件").unwrap();
    let unsel_hovered = fills.lock().unwrap().get(&unsel_id).copied().unwrap_or(0);
    assert_ne!(unsel_hovered, 0, "未选行悬停时仍应有 hover 色");
    assert_ne!(unsel_hovered, sel_before);
}
