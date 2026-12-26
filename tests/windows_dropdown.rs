#![cfg(target_os = "windows")]

use nsh_components::ui::{self, DropdownItem};
use nsh_core::{overlay::Align, prelude::*};
use nsh_platform_windows::{App, AppOptions, AppView, Root};
use std::{
    cell::Cell,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, POINT, RECT, WPARAM},
        Graphics::Gdi::ClientToScreen,
        System::Threading::GetCurrentThreadId,
        UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::*},
    },
    core::BOOL,
};

#[component]
fn DropdownWindow() -> impl IntoElement {
    let menu = || {
        ui::dropdown().label("菜单测试").items(vec![
            DropdownItem::new("new", "新建文件").svg(ui::IconName::Plus.markup()),
            DropdownItem::submenu("显示方式", [DropdownItem::new("list", "列表")]),
        ])
    };
    view().size_full().child(
        view()
            .ml(px(40.))
            .mt(px(40.))
            .w(px(320.))
            .gap(px(20.))
            .child(menu())
            .child(menu().native_trigger(true))
            .child(menu().align(Align::Start))
            .child(menu().align(Align::End)),
    )
}

thread_local! { static POPUP: Cell<Option<RECT>> = const { Cell::new(None) }; }

// 仅检查当前测试线程的系统菜单。记录实际窗口边界后取消，避免等待手动操作。
unsafe extern "system" fn inspect(hwnd: HWND, _: LPARAM) -> BOOL {
    let mut name = [0; 32];
    unsafe {
        let n = GetClassNameW(hwnd, &mut name);
        if String::from_utf16_lossy(&name[..n as usize]) == "#32768"
            && IsWindowVisible(hwnd).as_bool()
        {
            let mut rect = RECT::default();
            if GetWindowRect(hwnd, &mut rect).is_ok() {
                POPUP.set(Some(rect));
            }
            let _ = EndMenu();
        }
    }
    BOOL(1)
}

unsafe extern "system" fn tick(_: HWND, _: u32, _: usize, _: u32) {
    unsafe {
        let _ = EnumThreadWindows(GetCurrentThreadId(), Some(inspect), LPARAM(0));
    }
}

fn pump_until(done: impl Fn() -> bool) {
    let start = Instant::now();
    while !done() && start.elapsed() < Duration::from_secs(4) {
        let mut msg = MSG::default();
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
#[ignore = "需要 Windows 交互桌面，自动打开并关闭系统菜单"]
fn windows_dropdown_alignment() {
    let app = AppView::new(
        None,
        AppOptions {
            title: "Dropdown 对齐测试".into(),
            size: (540, 420),
            ..Default::default()
        },
    )
    .unwrap();
    app.load(App::Rust(Root::of::<DropdownWindow>()));
    app.show();
    let hwnd = app.hwnd();
    let start = Instant::now();
    pump_until(|| start.elapsed() >= Duration::from_millis(700));
    let mut results = Vec::new();
    unsafe {
        let scale = GetDpiForWindow(hwnd) as f32 / 96.;
        let mut origin = POINT::default();
        assert!(ClientToScreen(hwnd, &mut origin).as_bool());
        let timer = SetTimer(None, 0, 100, Some(tick));
        assert_ne!(timer, 0);
        for y in [60., 120., 180., 240.] {
            POPUP.set(None);
            let point = LPARAM((110. * scale) as isize | (((y * scale) as isize) << 16));
            for event in [WM_MOUSEMOVE, WM_LBUTTONDOWN, WM_LBUTTONUP] {
                PostMessageW(
                    Some(hwnd),
                    event,
                    WPARAM(usize::from(event == WM_LBUTTONDOWN)),
                    point,
                )
                .unwrap();
            }
            pump_until(|| POPUP.get().is_some());
            let Some(r) = POPUP.take() else { break };
            results.push((
                (r.left - origin.x) as f32 / scale,
                (r.right - origin.x) as f32 / scale,
                (r.top - origin.y) as f32 / scale,
            ));
        }
        let _ = KillTimer(None, timer);
        app.stop();
        let _ = DestroyWindow(hwnd);
    }
    println!("系统菜单（左、右、上）{results:?}");
    assert_eq!(results.len(), 4);
    for (i, (left, right, top)) in results.into_iter().enumerate() {
        let offset = match i {
            0 | 1 => (left + right) / 2. - 200.,
            2 => left - 40.,
            _ => right - 360.,
        };
        assert!(offset.abs() <= 1., "第 {i} 行水平偏差 {offset}");
        assert!((top - (80. + i as f32 * 60.)).abs() <= 2.);
    }
}
