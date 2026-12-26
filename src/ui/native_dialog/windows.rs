//! Win32 Task Dialog 自己管理所属窗口的禁用、恢复和焦点。
use nsh_base::{AlertDialogOptions, AlertDialogPresentation, AlertDialogResult, AlertDialogRole};
use nsh_core::element::run_on_main_thread;
use std::{
    io::Write,
    ptr::null_mut,
    sync::{Arc, Weak},
};
use windows::{
    Win32::{
        Foundation::{HANDLE, HWND, LPARAM, WPARAM},
        System::{
            ApplicationInstallationAndServicing::{
                ACTCTXW, ActivateActCtx, CreateActCtxW, DeactivateActCtx, ReleaseActCtx,
            },
            LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW},
        },
        UI::{
            Controls::*,
            WindowsAndMessaging::{EndDialog, GetWindowTextLengthW, GetWindowTextW, IDCANCEL},
        },
    },
    core::{BOOL, HRESULT, HSTRING, Owned, PCWSTR, s, w},
};

// 宿主不一定声明了 Common Controls v6。CreateActCtxW 需要文件路径，
// 只在首次展示时读取内置清单，之后复用上下文，不改宿主的进程默认设置。
struct Controls(HANDLE);
impl Controls {
    fn new() -> Option<Self> {
        let mut file = tempfile::NamedTempFile::new().ok()?;
        file.write_all(include_bytes!("controls.manifest")).ok()?;
        let path = file.into_temp_path();
        let source = HSTRING::from(path.as_os_str());
        let context = ACTCTXW {
            cbSize: size_of::<ACTCTXW>() as u32,
            lpSource: PCWSTR(source.as_ptr()),
            ..Default::default()
        };
        unsafe { CreateActCtxW(&context).ok().map(Self) }
    }
}

impl Drop for Controls {
    fn drop(&mut self) {
        unsafe { ReleaseActCtx(self.0) }
    }
}

struct Activation(usize);
impl Drop for Activation {
    fn drop(&mut self) {
        unsafe {
            let _ = DeactivateActCtx(0, self.0);
        }
    }
}

fn task_dialog(config: &TASKDIALOGCONFIG) -> Option<i32> {
    thread_local! { static CONTROLS: Option<Controls> = Controls::new(); }
    let mut cookie = 0;
    CONTROLS
        .with(|controls| unsafe { ActivateActCtx(Some(controls.as_ref()?.0), &mut cookie).ok() })?;
    let _activation = Activation(cookie);
    // 仅在激活 v6 后动态解析，避免宿主启动时从旧版 comctl32 导入不存在的符号。
    type TaskDialog = unsafe extern "system" fn(
        *const TASKDIALOGCONFIG,
        *mut i32,
        *mut i32,
        *mut BOOL,
    ) -> HRESULT;
    unsafe {
        let library = Owned::new(
            LoadLibraryExW(w!("comctl32.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?,
        );
        let address = GetProcAddress(*library, s!("TaskDialogIndirect"))?;
        let show: TaskDialog = std::mem::transmute(address);
        let mut button = 0;
        show(config, &mut button, null_mut(), null_mut())
            .ok()
            .ok()?;
        Some(button)
    }
}

// 自定义按钮使用原始下标，避开系统关闭时返回的 IDCANCEL。
const FIRST_BUTTON: i32 = 100;

fn present(
    owner: HWND,
    options: &AlertDialogOptions,
    callback: PFTASKDIALOGCALLBACK,
    data: isize,
) -> Option<AlertDialogResult> {
    let actions = &options.actions;
    let warning = actions
        .iter()
        .any(|a| a.role == AlertDialogRole::Destructive);
    let cancel = actions
        .iter()
        .position(|a| a.role == AlertDialogRole::Cancel);
    let regular = actions
        .iter()
        .rposition(|a| a.role == AlertDialogRole::Default);
    let focus = if warning {
        cancel.or(regular)
    } else {
        regular.or(cancel)
    };
    let mut caption = vec![0; unsafe { GetWindowTextLengthW(owner) } as usize + 1];
    unsafe { GetWindowTextW(owner, &mut caption) };
    let title = HSTRING::from(options.title.as_deref().unwrap_or_default());
    let body = HSTRING::from(options.description.as_deref().unwrap_or_default());
    let labels: Vec<_> = actions
        .iter()
        .map(|a| HSTRING::from(a.label.replace('&', "&&")))
        .collect();
    let mut buttons: Vec<_> = labels
        .iter()
        .enumerate()
        .map(|(i, label)| TASKDIALOG_BUTTON {
            nButtonID: FIRST_BUTTON + i as i32,
            pszButtonText: PCWSTR(label.as_ptr()),
        })
        .collect();
    buttons.sort_by_key(|b| {
        actions[(b.nButtonID - FIRST_BUTTON) as usize].role == AlertDialogRole::Cancel
    });
    let mut flags = TDF_POSITION_RELATIVE_TO_WINDOW | TDF_CALLBACK_TIMER;
    if options
        .close_on_escape
        .unwrap_or(options.presentation == AlertDialogPresentation::ActionSheet)
    {
        flags |= TDF_ALLOW_DIALOG_CANCELLATION;
    }
    // 同步调用返回之前，所有字符串、按钮数组和回调数据都保持有效。
    let chosen = task_dialog(&TASKDIALOGCONFIG {
        cbSize: size_of::<TASKDIALOGCONFIG>() as u32,
        hwndParent: owner,
        dwFlags: flags,
        pszWindowTitle: PCWSTR(caption.as_ptr()),
        pszMainInstruction: PCWSTR(title.as_ptr()),
        pszContent: PCWSTR(body.as_ptr()),
        Anonymous1: TASKDIALOGCONFIG_0 {
            pszMainIcon: if warning {
                TD_WARNING_ICON
            } else {
                PCWSTR::null()
            },
        },
        cButtons: buttons.len() as u32,
        pButtons: buttons.as_ptr(),
        nDefaultButton: FIRST_BUTTON + focus.unwrap_or_default() as i32,
        pfCallback: callback,
        lpCallbackData: data,
        ..Default::default()
    })?;
    let mut result = AlertDialogResult::default();
    result.action = actions
        .get((chosen - FIRST_BUTTON) as usize)
        .map(|a| a.id.clone());
    Some(result)
}

// 等待任务随页面释放时，由弹窗线程关闭自己的窗口，避免跨线程保存 HWND。
unsafe extern "system" fn check_owner(
    hwnd: HWND,
    msg: TASKDIALOG_NOTIFICATIONS,
    _: WPARAM,
    _: LPARAM,
    data: isize,
) -> HRESULT {
    if msg == TDN_TIMER && unsafe { &*(data as *const Weak<()>) }.strong_count() == 0 {
        unsafe {
            let _ = EndDialog(hwnd, IDCANCEL.0 as isize);
        }
    }
    HRESULT(0)
}

pub(super) async fn show(options: AlertDialogOptions) -> Result<AlertDialogResult, String> {
    let lifetime = Arc::new(());
    let task = Arc::downgrade(&lifetime);
    let request = options.clone();
    let shown = run_on_main_thread(move || {
        let owner = nsh_platform_windows::presenting_window()?;
        if task.strong_count() == 0 {
            return None;
        }
        present(
            owner,
            &request,
            Some(check_owner),
            std::ptr::from_ref(&task) as isize,
        )
    })
    .await;
    match shown {
        Ok(Some(result)) => Ok(result),
        _ => options.show().await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::{
        Foundation::RECT,
        UI::{Input::KeyboardAndMouse::IsWindowEnabled, WindowsAndMessaging::*},
    };

    #[derive(Default, Debug)]
    struct Probe {
        owner: HWND,
        click: Option<usize>,
        blocked: bool,
        focused: String,
        inspected: bool,
        buttons: Vec<(String, RECT)>,
    }

    unsafe extern "system" fn read_button(child: HWND, data: LPARAM) -> BOOL {
        let mut class = [0; 32];
        let mut text = [0; 32];
        unsafe {
            let len = GetClassNameW(child, &mut class);
            if String::from_utf16_lossy(&class[..len as usize]) == "Button" {
                let probe = &mut *(data.0 as *mut Probe);
                let n = GetWindowTextW(child, &mut text);
                let label = String::from_utf16_lossy(&text[..n as usize]);
                if windows::Win32::UI::Input::KeyboardAndMouse::GetFocus() == child {
                    probe.focused = label.clone();
                }
                let mut rect = RECT::default();
                let _ = GetWindowRect(child, &mut rect);
                probe.buttons.push((label, rect));
            }
        }
        BOOL(1)
    }

    unsafe extern "system" fn inspect(
        dialog: HWND,
        msg: TASKDIALOG_NOTIFICATIONS,
        _: WPARAM,
        _: LPARAM,
        data: isize,
    ) -> HRESULT {
        if msg != TDN_TIMER {
            return HRESULT(0);
        }
        // 仅操作本次调用创建的对话框。断言放在 FFI 回调外，超时强制退出。
        unsafe {
            let probe = &mut *(data as *mut Probe);
            if probe.inspected {
                let _ = EndDialog(dialog, -1);
                return HRESULT(0);
            }
            probe.blocked = GetWindow(dialog, GW_OWNER).ok() == Some(probe.owner)
                && !IsWindowEnabled(probe.owner).as_bool();
            probe.inspected = true;
            let _ = EnumChildWindows(
                Some(dialog),
                Some(read_button),
                LPARAM(std::ptr::from_mut(probe) as isize),
            );
            let (message, param) = match probe.click {
                Some(i) => (TDM_CLICK_BUTTON.0 as u32, FIRST_BUTTON as usize + i),
                None => (WM_CLOSE, 0),
            };
            let _ = PostMessageW(Some(dialog), message, WPARAM(param), LPARAM(0));
        }
        HRESULT(0)
    }

    #[test]
    #[ignore = "需要 Windows 交互桌面，自动打开并关闭真实系统弹窗"]
    fn modal_buttons_and_dismissal() {
        let owner = unsafe {
            CreateWindowExW(
                Default::default(),
                w!("STATIC"),
                w!("NSH"),
                WS_OVERLAPPEDWINDOW,
                100,
                100,
                640,
                480,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        };
        let options = nsh_base::alert_dialog()
            .title("如何处理当前草稿？")
            .description("删除后将无法恢复。")
            .cancel("cancel", "取消")
            .action("share", "分享")
            .destructive("delete", "删除")
            .close_on_escape(true);
        for (click, expected) in [
            (Some(2), Some("delete")),
            (Some(0), Some("cancel")),
            (None, None),
        ] {
            let mut probe = Probe {
                owner,
                click,
                ..Default::default()
            };
            let mut request = options.clone();
            if click != Some(2) {
                request = request.action_sheet();
            }
            let result = present(
                owner,
                &request,
                Some(inspect),
                std::ptr::from_mut(&mut probe) as isize,
            )
            .unwrap();
            assert!(probe.blocked, "{probe:?}");
            assert!(unsafe { IsWindowEnabled(owner) }.as_bool());
            probe.buttons.sort_by_key(|(_, r)| r.left);
            assert_eq!(
                probe
                    .buttons
                    .iter()
                    .map(|(label, _)| label.as_str())
                    .collect::<Vec<_>>(),
                ["分享", "删除", "取消"]
            );
            assert!(
                probe
                    .buttons
                    .windows(2)
                    .all(|p| p[0].1.top == p[1].1.top && p[0].1.right <= p[1].1.left),
                "{probe:?}"
            );
            assert_eq!(probe.focused, "取消", "{probe:?}");
            assert_eq!(result.action.as_deref(), expected);
        }
        unsafe { DestroyWindow(owner).unwrap() };
    }
}
