//! MenuBar 示例页面：
//! - 展示 `ui::menu_bar()`（封装 `nsh_base::MenuBar`）与 `ui::title_bar()` / `ui::title_menu_bar()` 的协作关系；
//! - Windows / Linux 上 `ui::menu_bar()` 自动读取全局 `application_menu` 绘制行内菜单条，macOS 由系统顶部菜单栏接管。

use crate::{
    gallery::{note, section_desc},
    theme::theme,
    ui::{self, DropdownItem, TitleMenuSection},
};
use nsh_core::{element::os, platform::Os, prelude::*};

pub fn render() -> impl IntoElement {
    let last_action = signal(SharedString::from("尚未触发菜单动作"));
    let word_wrap = signal(true);
    let current_os = os();
    let menu_bar_hint = match current_os {
        Os::Windows | Os::Linux => {
            "当前为 Windows / Linux：`ui::menu_bar()` 会直接读取应用注册的全局菜单并渲染在标题栏左侧。"
        }
        Os::MacOs => {
            "当前为 macOS：应用菜单由系统顶部菜单栏接管，因此 `ui::menu_bar()` 在标题栏内自动不占位；下方同步提供 `TitleMenuBar` 交互对照。"
        }
        _ => {
            "当前为移动端 / Web：`ui::menu_bar()` 仅在 Windows / Linux 桌面端渲染；若需在 iPad / Web 展示行内顶栏菜单，可使用下方 `TitleMenuBar`。"
        }
    };

    view()
        .gap_4()
        .child(
            section_desc(
                "原生应用菜单条（MenuBar）与 TitleBar 联动",
                "应用只需通过 `set_application_menu` 定义一份菜单：macOS 自动交给系统顶部菜单栏，Windows / Linux 嵌入 `ui::title_bar().leading(ui::menu_bar())`。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        view()
                            .rounded(px(12.))
                            .overflow_hidden()
                            .border_1()
                            .border_color(|| theme().border)
                            .child(
                                ui::title_bar()
                                    .draggable(false)
                                    .leading(ui::menu_bar())
                                    .center(
                                        text("Robin Notes — MenuBar 联动预览")
                                            .text_size(px(13.))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    ),
                            ),
                    )
                    .child(note(menu_bar_hint)),
            ),
        )
        .child(
            section_desc(
                "全平台行内菜单条对照（TitleMenuBar）",
                "用于在 iPad 桌面工作台、Web 或需要自定义分组菜单的标题栏中提供跨平台一致的行内下拉菜单体验。",
            )
            .child(
                ui::card_content()
                    .gap_3()
                    .child(
                        view()
                            .rounded(px(12.))
                            .overflow_hidden()
                            .border_1()
                            .border_color(|| theme().border)
                            .child(
                                ui::title_bar()
                                    .draggable(false)
                                    .leading(
                                        ui::title_menu_bar()
                                            .sections(move || {
                                                vec![
                                                    TitleMenuSection::new("file", "文件").items(
                                                        vec![
                                                            DropdownItem::new("new", "新建笔记"),
                                                            DropdownItem::new("open", "打开工作区"),
                                                            DropdownItem::section(
                                                                "",
                                                                [DropdownItem::new(
                                                                    "export",
                                                                    "导出 PDF",
                                                                )],
                                                            ),
                                                        ],
                                                    ),
                                                    TitleMenuSection::new("edit", "编辑").items(
                                                        vec![
                                                            DropdownItem::new("find", "查找与替换"),
                                                            DropdownItem::new(
                                                                "word-wrap",
                                                                "自动换行",
                                                            )
                                                            .checked(word_wrap.get()),
                                                        ],
                                                    ),
                                                    TitleMenuSection::new("view", "视图").items(
                                                        vec![
                                                            DropdownItem::new(
                                                                "layout-reset",
                                                                "重置工作台布局",
                                                            ),
                                                        ],
                                                    ),
                                                ]
                                            })
                                            .on_select(move |id: &SharedString| {
                                                if id.as_str() == "word-wrap" {
                                                    word_wrap.update(|v| *v = !*v);
                                                }
                                                last_action.set(id.clone());
                                            }),
                                    )
                                    .center(
                                        text("全平台可交互预览")
                                            .text_size(px(13.))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    ),
                            ),
                    )
                    .child(note(move || {
                        format!(
                            "最近菜单动作：{} · 自动换行：{}",
                            last_action.get(),
                            if word_wrap.get() { "开" } else { "关" }
                        )
                    })),
            ),
        )
}
