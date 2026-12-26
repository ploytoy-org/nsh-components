use block2::{DynBlock, RcBlock};
use nsh_base::{AlertDialogOptions, AlertDialogPresentation, AlertDialogResult, AlertDialogRole};
use nsh_core::element::run_on_main_thread;
use nsh_platform_macos::{
    objc2::MainThreadMarker, objc2_app_kit::NSView, objc2_foundation::NSString, presenting_view,
};
use std::{ffi::c_void, sync::Mutex};
use tokio::sync::oneshot;

unsafe extern "C" {
    fn nsh_alert_schedule(
        view: &NSView,
        json: &NSString,
        answer: &DynBlock<dyn Fn(isize)>,
    ) -> *mut c_void;
    fn nsh_alert_release(handle: *mut c_void);
}

struct Shown(*mut c_void);
// 句柄只用于回收。跨线程释放时，原生层会把关闭与销毁都送回主线程。
unsafe impl Send for Shown {}
impl Drop for Shown {
    fn drop(&mut self) {
        unsafe { nsh_alert_release(self.0) }
    }
}

pub(super) async fn show(options: AlertDialogOptions) -> Result<AlertDialogResult, String> {
    // 保持 NSH 的排列和快捷键，返回原始下标，允许多个按钮使用相同文字。
    let stacked =
        options.presentation == AlertDialogPresentation::ActionSheet || options.actions.len() >= 3;
    let mut order: Vec<_> = options.actions.iter().enumerate().collect();
    if !stacked {
        order.reverse();
    }
    order.sort_by_key(|(_, a)| a.role == AlertDialogRole::Cancel);
    let default = options
        .actions
        .iter()
        .rposition(|a| a.role == AlertDialogRole::Default);
    let actions: Vec<_> = order
        .into_iter()
        .map(|(index, action)| {
            serde_json::json!({
                "label": action.label.as_str(),
                "index": index,
                "cancel": action.role == AlertDialogRole::Cancel,
                "default": !stacked && default == Some(index),
                "destructive": action.role == AlertDialogRole::Destructive,
            })
        })
        .collect();
    let json = serde_json::json!({
        "title": options.title.as_deref().or(options.description.as_deref()).unwrap_or_default(),
        "description": options.title.as_ref().and(options.description.as_deref()).unwrap_or_default(),
        "actions": actions,
    }).to_string();
    let (tx, rx) = oneshot::channel();
    let shown = run_on_main_thread(move || {
        let view = presenting_view(MainThreadMarker::new()?)?;
        let tx = Mutex::new(Some(tx));
        let answer = RcBlock::new(move |index: isize| {
            if let Ok(mut sender) = tx.lock()
                && let Some(sender) = sender.take()
            {
                let _ = sender.send(index);
            }
        });
        Some(Shown(unsafe {
            nsh_alert_schedule(&view, &NSString::from_str(&json), &answer)
        }))
    })
    .await;
    let Ok(Some(_shown)) = shown else {
        return options.show().await;
    };
    let index = rx.await.map_err(|_| "原生弹窗已关闭".to_owned())?;
    let mut result = AlertDialogResult::default();
    result.action = usize::try_from(index)
        .ok()
        .and_then(|i| options.actions.get(i))
        .map(|a| a.id.clone());
    Ok(result)
}
