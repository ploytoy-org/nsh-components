//! Web 的异步请求由所属视图中的共享弹窗展示。
use nsh_base::{AlertDialogOptions, AlertDialogPresentation, AlertDialogResult, AlertDialogRole};
use nsh_core::{element::os, platform::Os, prelude::*};
use nsh_ui as ui;
use std::{cell::Cell, rc::Rc};
use tokio::sync::oneshot;

struct Request {
    options: AlertDialogOptions,
    reply: Cell<Option<oneshot::Sender<AlertDialogResult>>>,
}

type Queue = Signal<Vec<Rc<Request>>>;

/// 自定义 Web 根视图可用此函数包裹内容。app_window 已自动接入，其他平台直接返回内容。
pub fn native_dialog_host<E: IntoElement>(content: impl FnOnce() -> E) -> AnyElement {
    if os() != Os::Web || use_context::<Queue>().is_some() {
        return content().into_element();
    }
    let queue: Queue = signal_with(Vec::new(), SignalEquals::Never);
    provide_context(queue);
    // 排队请求的增删不应重建当前对话框或重置正在输入的内容。
    let first = computed(move || queue.with(|q| q.first().map(Rc::as_ptr)));
    let dialogs = dynamic(move || {
        first.get()?;
        let request = queue.with_untracked(|q| q.first().cloned())?;
        Some(render(request))
    });
    view()
        .flex_1()
        .child(content())
        .child(view().absolute().size(px(0.)).child(dialogs))
        .into_element()
}

// 等待任务取消时也移除自己的请求。宿主销毁时队列可能已释放。
struct Pending(Queue, std::rc::Weak<Request>);

impl Drop for Pending {
    fn drop(&mut self) {
        if let Some(mut queue) = untracked(|| self.0.try_get()) {
            queue.retain(|item| Rc::as_ptr(item) != self.1.as_ptr());
            self.0.try_set(queue);
        }
    }
}

pub(super) async fn show(options: AlertDialogOptions) -> Result<AlertDialogResult, String> {
    let Some(queue) = use_context::<Queue>() else {
        return options.show().await;
    };
    if options.actions.is_empty()
        || (options.presentation == AlertDialogPresentation::ActionSheet && options.input.is_some())
    {
        // 保留 NSH 对无效选项的校验及错误信息。
        return options.show().await;
    }
    let (tx, rx) = oneshot::channel();
    let request = Rc::new(Request {
        options,
        reply: Cell::new(Some(tx)),
    });
    let _pending = Pending(queue, Rc::downgrade(&request));
    queue.update(|q| q.push(request));
    Ok(rx.await.unwrap_or_default())
}

fn render(request: Rc<Request>) -> AnyElement {
    let options = &request.options;
    let sheet = options.presentation == AlertDialogPresentation::ActionSheet;
    let backdrop = options.close_on_backdrop_press.unwrap_or(sheet);
    let escape = options.close_on_escape.unwrap_or(sheet);
    let open = signal(true);
    let action = stored(None);
    let value = signal(
        options
            .input
            .as_ref()
            .map(|input| input.default_value.clone()),
    );
    let mut content = ui::alert_dialog_content();
    if options.title.is_some() || options.description.is_some() {
        let mut header = ui::alert_dialog_header();
        if let Some(title) = &options.title {
            header = header.child(ui::alert_dialog_title().child(title.clone()));
        }
        if let Some(description) = &options.description {
            header = header.child(ui::alert_dialog_description().child(description.clone()));
        }
        content = content.child(header);
    }
    let required = options.input.as_ref().is_some_and(|input| input.required);
    if let Some(input) = &options.input {
        let submit = options
            .actions
            .iter()
            .rev()
            .find(|a| a.role == AlertDialogRole::Default)
            .map(|a| a.id.clone());
        content = content.child(
            ui::input()
                .auto_focus(true)
                .select_text_on_focus(input.select_text_on_focus)
                .placeholder(input.placeholder.clone())
                .default_value(input.default_value.clone())
                .on_change(move |text: &String| value.set(Some(text.clone().into())))
                .on_submit(move |text: &String| {
                    if open.get_untracked() && submit.is_some() && (!required || !text.is_empty()) {
                        value.set(Some(text.clone().into()));
                        action.replace(submit.clone());
                        open.set(false);
                    }
                }),
        );
    }
    let mut footer = ui::alert_dialog_footer();
    for item in &options.actions {
        let id = item.id.clone();
        let select = move |_: &ui::PressEvent| {
            action.replace(Some(id.clone()));
        };
        footer = match item.role {
            AlertDialogRole::Cancel => footer.child(
                ui::alert_dialog_cancel()
                    .on_press(select)
                    .child(item.label.clone()),
            ),
            role => footer.child(
                ui::alert_dialog_action()
                    .variant(if role == AlertDialogRole::Destructive {
                        ui::ButtonVariant::Destructive
                    } else {
                        ui::ButtonVariant::Default
                    })
                    .disabled(move || {
                        required && value.with(|v| v.as_ref().is_none_or(|v| v.is_empty()))
                    })
                    .on_press(select)
                    .child(item.label.clone()),
            ),
        };
    }
    let content = content.child(footer);
    let auto_focus = options.input.is_none();
    let finish = move || {
        if let Some(tx) = request.reply.take() {
            let mut result = AlertDialogResult::default();
            result.action = action.get();
            result.value = value.get_untracked();
            let _ = tx.send(result);
        }
    };
    // AlertDialog 根节点固定忽略背景点击。允许点背景关闭时用同一套 Dialog
    // 模态机制，保留 AlertDialog 的面板和所有按钮，独立处理 Esc。
    if backdrop {
        ui::dialog()
            .open(move || Some(open.get()))
            .auto_focus(auto_focus)
            .close_on_backdrop_press(true)
            .close_on_escape(escape)
            .on_open_change(move |event: &ui::DialogEvent| {
                if let ui::DialogEvent::OpenChange(next, _) = event {
                    open.set(*next);
                }
            })
            .on_close(finish)
            .child(content)
            .into_element()
    } else {
        ui::alert_dialog()
            .open(move || Some(open.get()))
            .auto_focus(auto_focus)
            .close_on_escape(escape)
            .on_open_change(move |event: &ui::AlertDialogEvent| {
                if let ui::AlertDialogEvent::OpenChange(next, _) = event {
                    open.set(*next);
                }
            })
            .on_close(finish)
            .child(content)
            .into_element()
    }
}
