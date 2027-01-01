//! 对标 `rn-ui-kit` 的调试分区页面：`组件总览`、`关于` 与 `主题切换`。

use super::{
    Header, SharedThemeState, catalog, detail_scroll, gallery_nav_header, is_fill_page, page_bg,
    pages,
};
use crate::{
    theme::{self, theme},
    ui::{self, ListAction, ListModel, ListRow, ListSection, MenuPlatformDefaults, MenuStyle},
};
use nsh_core::{
    element::{idiom, os, os_version, platform_name, set_color_scheme},
    platform::{Appearance, Os},
    prelude::*,
    storage::Storage,
};

const STORAGE_KEY_ACCENT: &str = "nsh-comp.theme.accent";
const STORAGE_KEY_CUSTOM_HEX: &str = "nsh-comp.theme.custom_hex";
const STORAGE_KEY_RADIUS: &str = "nsh-comp.theme.radius";
const STORAGE_KEY_APPEARANCE: &str = "nsh-comp.theme.appearance";
const STORAGE_KEY_ANIMATIONS: &str = "nsh-comp.theme.animations";

fn parse_appearance(mode: &str) -> Appearance {
    match mode {
        "浅色" => Appearance::Light,
        "深色" => Appearance::Dark,
        _ => Appearance::System,
    }
}

fn radius_value(mode: &str) -> Option<f32> {
    theme::RADIUS_PRESETS
        .iter()
        .find(|(name, _)| *name == mode)
        .map(|(_, value)| *value)
}

fn apply_tokens(base: &theme::Tokens, accent: &str, custom_hex: u32, radius_mode: &str) {
    let mut out = if accent == "自定义颜色" {
        theme::from_seed(custom_hex).over(base)
    } else if let Some((_, seed)) = theme::PRESETS.iter().find(|(n, _)| *n == accent) {
        theme::from_seed(*seed).over(base)
    } else {
        base.clone()
    };
    if let Some(radius) = radius_value(radius_mode) {
        out.set_number("radius", radius);
    }
    theme::set_tokens(out);
}

fn save_theme(accent: &str, custom_hex: u32, radius: &str, appearance: &str) {
    let _ = Storage::set_item(STORAGE_KEY_ACCENT, accent);
    let _ = Storage::set_item(
        STORAGE_KEY_CUSTOM_HEX,
        format!("{:06x}", custom_hex & 0xffffff),
    );
    let _ = Storage::set_item(STORAGE_KEY_RADIUS, radius);
    let _ = Storage::set_item(STORAGE_KEY_APPEARANCE, appearance);
}

/// 从 `nsh_core::storage::Storage` 读取上次保存的示例主题偏好并立即应用。
pub(super) fn load_and_apply_saved_theme(base: &theme::Tokens) -> (String, u32, String, String) {
    if os() == Os::Windows
        && let Some(enabled) =
            Storage::get_item(STORAGE_KEY_ANIMATIONS).and_then(|v| v.parse().ok())
    {
        theme::set_animations_enabled(enabled);
    }
    let custom_hex = Storage::get_item(STORAGE_KEY_CUSTOM_HEX)
        .and_then(|s| u32::from_str_radix(s.trim().trim_start_matches('#'), 16).ok())
        .map(|v| v & 0xffffff)
        .unwrap_or(0x7c3aed_u32);

    let accent = Storage::get_item(STORAGE_KEY_ACCENT)
        .filter(|name| name == "自定义颜色" || theme::PRESETS.iter().any(|(n, _)| n == name))
        .unwrap_or_else(|| "ocean".to_owned());

    let saved_radius = Storage::get_item(STORAGE_KEY_RADIUS).unwrap_or_else(|| "默认".to_string());
    let radius = if saved_radius == "默认" || radius_value(&saved_radius).is_some() {
        saved_radius
    } else {
        "默认".to_string()
    };

    let saved_appearance =
        Storage::get_item(STORAGE_KEY_APPEARANCE).unwrap_or_else(|| "跟随系统".to_string());
    let appearance = match saved_appearance.as_str() {
        "浅色" | "深色" | "跟随系统" => saved_appearance,
        _ => "跟随系统".to_string(),
    };

    apply_tokens(base, &accent, custom_hex, &radius);
    let parsed_appearance = parse_appearance(&appearance);
    if parsed_appearance != Appearance::System {
        theme::set_appearance(parsed_appearance);
    } else {
        theme::sync_launch_appearance(Appearance::System);
    }

    (accent, custom_hex, radius, appearance)
}

/// 普通导航和嵌套 Sheet 共用同一份主题状态，并在「主题切换」下提供「菜单弹出方式」二级配置页。
pub(super) fn theme_screens(
    root: nsh_core::element::NavPage,
    state: SharedThemeState,
) -> Vec<AnyElement> {
    let SharedThemeState {
        accent_mode,
        custom_hex,
        radius_mode,
        appearance_mode,
        base_tokens,
        persist,
    } = state;
    let menu_settings_open = signal(false);
    let build = move || {
        build_theme_model(
            &accent_mode.get(),
            custom_hex.get(),
            &radius_mode.get(),
            &appearance_mode.get(),
            (os() == Os::Windows).then(theme::animations_enabled),
            ui::prefer_native_menu(),
            menu_settings_open.get(),
        )
    };
    let model = signal(untracked(build));
    effect(move || model.set(build()));

    let on_action = move |id: &str, action: ListAction| {
        match (id, action) {
            ("accent-preset", ListAction::Choose(name)) => accent_mode.set(name),
            ("custom-accent", ListAction::Color(hex)) => {
                custom_hex.set(hex & 0xffffff);
                accent_mode.set("自定义颜色".into());
            }
            ("radius-preset", ListAction::Choose(radius)) => radius_mode.set(radius),
            ("color-scheme", ListAction::Choose(mode)) => {
                let parsed = parse_appearance(&mode);
                appearance_mode.set(mode);
                if persist {
                    theme::set_appearance(parsed);
                } else {
                    set_color_scheme(parsed);
                }
            }
            ("animations", ListAction::Switch(enabled)) => {
                theme::set_animations_enabled(enabled);
                if persist {
                    let _ = Storage::set_item(STORAGE_KEY_ANIMATIONS, enabled.to_string());
                }
                return;
            }
            ("menu-defaults", ListAction::Open) => {
                menu_settings_open.set(true);
                return;
            }
            _ => return,
        }
        let accent = accent_mode.get_untracked();
        let hex = custom_hex.get_untracked();
        let radius = radius_mode.get_untracked();
        if id != "color-scheme" {
            apply_tokens(&base_tokens.get_untracked(), &accent, hex, &radius);
        }
        if persist {
            save_theme(&accent, hex, &radius, &appearance_mode.get_untracked());
        }
    };

    let close_menu_settings = move || menu_settings_open.set(false);
    let root_screen = root
        .child(
            view()
                .flex_1()
                .bg(page_bg)
                .child(super::navigation_list(model, on_action)),
        )
        .into_element();
    let menu_screen = when(menu_settings_open, move || {
        let page_title = "菜单弹出方式";
        let shared_header = super::uses_shared_header();
        if shared_header {
            provide_context(ui::SheetHeaderScroll(signal(false)));
        }
        Header::Inline
            .page()
            .key("theme-menu-defaults")
            .title(page_title)
            .on_dismiss(close_menu_settings)
            .child(ui::sheet_page_back().on_back(close_menu_settings))
            .header(gallery_nav_header(
                page_title,
                Some(close_menu_settings),
                None,
            ))
            .child(menu_defaults_page())
    })
    .into_element();

    vec![root_screen, menu_screen]
}

fn menu_defaults_page() -> impl IntoElement {
    let build = move || {
        let defaults = ui::menu_defaults();
        let current_os = os();
        let current_mode = if defaults.for_os(current_os).is_native() {
            "优先原生"
        } else {
            "NSH 共享"
        };
        let row = |id: &str, title: &str, subtitle: &str, os_item: Os| {
            let mut r = ListRow::new(id, title).switch(defaults.for_os(os_item).is_native());
            if !subtitle.is_empty() {
                r = r.subtitle(subtitle);
            }
            r
        };
        ListModel::default()
            .section(
                ListSection::new("current-env", "当前运行环境")
                    .row(ListRow::info("current-os", "当前平台", platform_name()))
                    .row(ListRow::info("current-mode", "全局菜单偏好", current_mode)),
            )
            .section(
                ListSection::new("platform-menu-defaults", "各平台默认优先使用原生菜单")
                    .footer(
                        "开启时优先使用平台原生菜单与上下文菜单，关闭时使用 NSH 共享菜单。单组件显式配置仍可覆盖全局设置。",
                    )
                    .row(row("ios", "iOS", "默认开启（UIKit 系统菜单）", Os::Ios))
                    .row(row(
                        "android",
                        "Android",
                        "默认开启（原生 PopupWindow）",
                        Os::Android,
                    ))
                    .row(row(
                        "macos",
                        "macOS",
                        "默认开启（AppKit NSMenu）",
                        Os::MacOs,
                    ))
                    .row(row(
                        "windows",
                        "Windows",
                        "默认关闭（开启后使用 Win32 系统菜单）",
                        Os::Windows,
                    ))
                    .row(row(
                        "linux",
                        "Linux",
                        "默认关闭（当前无原生实现，开启后回退共享菜单）",
                        Os::Linux,
                    ))
                    .row(row(
                        "web",
                        "Web",
                        "默认关闭（当前无原生实现，开启后回退共享菜单）",
                        Os::Web,
                    )),
            )
            .section(
                ListSection::new("reset-menu-defaults", "")
                    .row(ListRow::new("reset", "恢复默认设置")),
            )
    };
    let model = signal(untracked(build));
    effect(move || model.set(build()));

    let on_action = move |id: &str, action: ListAction| match (id, action) {
        ("reset", ListAction::Press) => ui::set_menu_defaults(MenuPlatformDefaults::default()),
        (platform, ListAction::Switch(enabled)) => {
            let style = if enabled {
                MenuStyle::Native
            } else {
                MenuStyle::Shared
            };
            let target = match platform {
                "ios" => Os::Ios,
                "android" => Os::Android,
                "macos" => Os::MacOs,
                "windows" => Os::Windows,
                "linux" => Os::Linux,
                "web" => Os::Web,
                _ => return,
            };
            ui::set_platform_menu_style(target, style);
        }
        _ => {}
    };

    view()
        .flex_1()
        .bg(page_bg)
        .child(super::navigation_list(model, on_action))
}

fn build_theme_model(
    accent: &str,
    custom_hex: u32,
    radius: &str,
    scheme: &str,
    animations: Option<bool>,
    prefer_native_menu: bool,
    menu_settings_open: bool,
) -> ListModel {
    let mut presets: Vec<&str> = Vec::with_capacity(theme::PRESETS.len() + 1);
    presets.extend(theme::PRESETS.iter().map(|(name, _)| *name));
    presets.push("自定义颜色");

    let mut radii: Vec<&str> = Vec::with_capacity(theme::RADIUS_PRESETS.len() + 1);
    radii.push("默认");
    radii.extend(theme::RADIUS_PRESETS.iter().map(|(name, _)| *name));

    let mut accent_row = ListRow::new("accent-preset", "主题色")
        .symbol("paintpalette")
        .picker(&presets, accent)
        .swatch("自定义颜色", custom_hex);
    for (name, seed) in theme::PRESETS {
        accent_row = accent_row.swatch(name, seed);
    }
    let mut theme_section = ListSection::new("theme", "主题")
        .footer("切换主色、全局基础圆角（默认 22pt，按钮/输入框为 radius - 2pt、卡片为 radius + 4pt）与明暗模式。")
        .row(accent_row);

    if accent == "自定义颜色" {
        theme_section = theme_section.row(
            ListRow::new("custom-accent", "自定义主题颜色")
                .symbol("eyedropper")
                .color(custom_hex),
        );
    }

    theme_section = theme_section
        .row(
            ListRow::new("radius-preset", "全局圆角")
                .symbol("square.on.circle")
                .picker(&radii, radius),
        )
        .row(
            ListRow::new("color-scheme", "主题模式")
                .symbol("circle.lefthalf.filled")
                .picker(&["浅色", "深色", "跟随系统"], scheme),
        );

    if let Some(enabled) = animations {
        theme_section = theme_section.row(
            ListRow::new("animations", "组件动画")
                .subtitle("仅保存偏好，暂不影响实际动画")
                .switch(enabled),
        );
    }

    let menu_section = ListSection::new("menu-behavior", "组件行为").row(
        ListRow::new("menu-defaults", "菜单弹出方式")
            .subtitle("按平台配置默认使用原生或共享菜单")
            .symbol("slider.horizontal.3")
            .value(if prefer_native_menu {
                "原生"
            } else {
                "共享"
            })
            .navigation(),
    );

    let mut model = ListModel::default()
        .section(theme_section)
        .section(menu_section);
    if menu_settings_open {
        model.opened = Some("menu-defaults".into());
    }
    model
}

/// 关于页面（对标 `rn-ui-kit` 的 AboutDebugPage）。
pub(super) fn about_page() -> impl IntoElement {
    let (major, minor) = os_version();
    let version_text = if major > 0 {
        format!("{major}.{minor}")
    } else {
        "未知".into()
    };
    let build_mode = if cfg!(debug_assertions) {
        "开发 (Debug)"
    } else {
        "生产 (Release)"
    };
    let idiom_text = format!("{:?}", idiom());

    let model = signal(
        ListModel::default()
            .section(
                ListSection::new("about", "关于")
                    .row(ListRow::info("ui", "UI 库", "nsh-components").symbol("cube.box"))
                    .row(ListRow::info("ver", "版本", env!("CARGO_PKG_VERSION")).symbol("tag"))
                    .row(ListRow::info("base", "样式底座", "nsh-ui").symbol("paintbrush"))
                    .row(ListRow::info("nsh", "底层框架", "NSH 0.12.0").symbol("cpu")),
            )
            .section(
                ListSection::new("env", "运行环境")
                    .row(ListRow::info("platform", "平台", platform_name()).symbol("iphone"))
                    .row(ListRow::info("os-ver", "系统版本", version_text).symbol("info.circle"))
                    .row(ListRow::info("idiom", "设备形态", idiom_text).symbol("ipad.and.iphone"))
                    .row(ListRow::info("mode", "构建模式", build_mode).symbol("hammer")),
            ),
    );

    view()
        .flex_1()
        .bg(page_bg)
        .child(super::navigation_list(model, |_, _| {}))
}

/// 组件总览页面（对标 `rn-ui-kit` 的 UiComponentsDebugPage）：
/// 单页完整渲染全部 62 个组件的可交互示例，便于在切换主题色与明暗模式时整体检验。
pub(super) fn overview_page() -> impl IntoElement {
    let mut stack = view().gap_6();
    for group in catalog::GROUPS {
        let mut group_view = view().gap_4().child(
            text(group.title)
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(|| theme().muted_foreground),
        );
        for &(key, title, _) in group.items {
            let body: AnyElement = if key == "dock-area" {
                pages::dock_area::render_inline().into_element()
            } else if key == "glass-effect" {
                pages::glass_effect::render_inline().into_element()
            } else if key == "floating-action-button" {
                pages::floating_action_button::render_inline().into_element()
            } else if key == "search-field" {
                pages::search_field::render_inline().into_element()
            } else if key == "selection-toolbar" {
                pages::selection_toolbar::render_inline().into_element()
            } else if is_fill_page(key) {
                view()
                    .h(px(440.))
                    .rounded(px(12.))
                    .overflow_hidden()
                    .border_1()
                    .border_color(|| theme().border)
                    .bg(|| theme().card)
                    .child(catalog::render(key))
                    .into_element()
            } else {
                catalog::render(key)
            };
            group_view = group_view.child(
                view()
                    .gap_2()
                    .child(
                        text(title)
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(body),
            );
        }
        stack = stack.child(group_view);
    }

    stack = stack.child(
        view().items_center().py_2().child(
            text("组件总览与独立组件示例共享同一套组件与主题实现。")
                .text_size(px(12.))
                .text_color(|| theme().muted_foreground),
        ),
    );

    detail_scroll(
        format!(
            "组件总览 · 完整展示全部 {} 个组件，便于对比主题色与明暗模式效果",
            catalog::CATALOG.len()
        ),
        stack,
    )
}
