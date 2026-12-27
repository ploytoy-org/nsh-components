use crate::gallery::{note, row, section};
use crate::ui;
use nsh_core::prelude::*;

pub fn render() -> impl IntoElement {
    ui::native_dialog_host(example)
}

fn example() -> impl IntoElement {
    let web = nsh_core::element::os() == nsh_core::platform::Os::Web;
    let result = signal("尚未打开".to_string());
    let show = move |kind: u8| {
        let opts = match kind {
            0 => ui::native_dialog()
                .title("如何处理当前草稿？")
                .close_on_backdrop_press(true)
                .description("归档后仍可在归档列表中查看草稿。删除后将无法恢复。")
                .cancel("cancel", "取消")
                .action("archive", "归档")
                .destructive("delete", "删除"),
            1 => ui::native_dialog()
                .title("保存更改")
                .description("当前草稿还没有写入本地文件。")
                .cancel("cancel", "稍后")
                .action("save", "保存"),
            _ => ui::native_dialog()
                .title("选择操作")
                .action_sheet()
                .cancel("cancel", "取消")
                .action("share", "分享")
                .destructive("delete", "删除"),
        };
        let answer = ui::show_native_dialog(opts.close_on_escape(true));
        spawn(async move {
            let reply = match answer.await {
                Ok(reply) => match reply.action.as_deref() {
                    Some("archive") => "归档",
                    Some("save") => "保存",
                    Some("share") => "分享",
                    Some("delete") => "删除",
                    _ => "取消",
                }
                .to_string(),
                Err(error) => error,
            };
            result.set(reply);
        });
    };

    view().gap_4().child(
        section(if web { "Web 弹窗 / ActionSheet" } else { "系统原生弹窗 / ActionSheet" }).child(
            ui::card_content()
                .gap_3()
                .child(note(if web {
                    "弹窗和 ActionSheet 使用 AlertDialog 样式。点击背景可取消，普通确认需点按钮或按 Esc。"
                } else if cfg!(target_os = "android") {
                    "点“打开原生弹窗”后可轻点背景取消。“普通确认”需点按钮或按返回键。"
                } else if cfg!(target_os = "windows") {
                    "弹窗打开时，当前窗口暂停接受点击。ActionSheet 也使用系统对话框，三个操作横向排列。"
                } else {
                    "按操作 ID 接收结果。系统关闭弹窗时显示取消。"
                }))
                .child(
                    row()
                        .child(
                            ui::button()
                                .on_press(move |_: &_| show(0))
                                .child("打开原生弹窗"),
                        )
                        .child(
                            ui::button()
                                .variant(ui::ButtonVariant::Secondary)
                                .on_press(move |_: &_| show(1))
                                .child("普通确认"),
                        )
                        .child(
                            ui::button()
                                .variant(ui::ButtonVariant::Outline)
                                .on_press(move |_: &_| show(2))
                                .child("ActionSheet"),
                        ),
                )
                .child(text(move || format!("最近结果：{}", result.get()))),
        ),
    )
}
