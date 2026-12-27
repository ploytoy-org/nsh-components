//! 系统原生弹窗 / ActionSheet。Web 复用 nsh-ui 的 AlertDialog。
//! 通用跨平台 Dialog / AlertDialog 请直接使用 `ui::dialog` / `ui::alert_dialog`（来自 `nsh-ui`）。

/// 构造原生弹窗选项，配合 [show_native_dialog] 使用。直接调用 show() 沿用 NSH 后端。
pub use nsh_base::alert_dialog as native_dialog;

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "macos")]
mod macos;
mod web;
pub use web::native_dialog_host;
#[cfg(target_os = "windows")]
mod windows;

/// Android 使用 AlertDialog，macOS 使用 NSAlert，Windows 使用所属窗口的模态 Task Dialog。
/// Web 在 [native_dialog_host] 中展示共享弹窗。需要手动 closer 时直接使用选项的 show()。
pub async fn show_native_dialog(
    options: nsh_base::AlertDialogOptions,
) -> Result<nsh_base::AlertDialogResult, String> {
    if nsh_core::element::try_os() == Some(nsh_core::platform::Os::Web) {
        return web::show(options).await;
    }
    #[cfg(target_os = "windows")]
    if options.input.is_none() && !options.actions.is_empty() {
        return windows::show(options).await;
    }
    #[cfg(target_os = "android")]
    if options.input.is_none() && !options.actions.is_empty() {
        return android::show(options).await;
    }
    #[cfg(target_os = "macos")]
    if options.input.is_none() && !options.actions.is_empty() && super::macos::registered() {
        return macos::show(options).await;
    }
    options.show().await
}
