//! 系统原生弹窗 / ActionSheet（iOS `UIAlertController` / Android `AlertDialog` / macOS `NSAlert`）。
//! 通用跨平台 Dialog / AlertDialog 请直接使用 `ui::dialog` / `ui::alert_dialog`（来自 `nsh-ui`）。

/// 系统原生弹窗 / ActionSheet（iOS `UIAlertController` / Android `AlertDialog` / macOS `NSAlert`），直接透传 `nsh_base::alert_dialog`。
pub use nsh_base::alert_dialog as native_dialog;

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "macos")]
mod macos;

/// 展示带圆角按压反馈、纵向操作菜单的 Android 系统对话框。
/// macOS 延后到 NSH 的挂载事务结束后展示 NSAlert。其他平台和输入弹窗沿用 NSH。需要手动 closer 时直接使用选项的 show()。
pub async fn show_native_dialog(
    options: nsh_base::AlertDialogOptions,
) -> Result<nsh_base::AlertDialogResult, String> {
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
