//! 受控分组列表（`NativeList`）。行 ID 在列表内全局唯一，分组 ID 在同级唯一。
//! iOS 默认使用 UIKit `UICollectionView List`（含原生导航高亮转场）；
//! Android、桌面端及 `basic = true` 使用基于 NSH Item 的 Basic 分组列表。

use crate::{theme::theme, ui};
use nsh_core::prelude::*;
use std::collections::BTreeSet;
use ui::ScrollTouchExt;

#[cfg(target_os = "android")]
mod android;
mod basic;
mod color;
mod reorder;
pub use color::ListColorPresentation;

#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "ios")]
pub(crate) use ios::register_ios;

/// 列表事件。仅 HeaderMenu 回调使用分组 ID，其余事件使用行 ID。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListAction {
    Press,
    Open,
    Select(bool),
    Switch(bool),
    Choose(String),
    /// 无选中状态的下拉操作，与长按菜单独立。
    Dropdown(String),
    Color(u32),
    Menu(String),
    HeaderMenu(String),
    Input(String),
    /// 拖拽排序完成：将目标行在所属分组内从 `from` 下标移动到 `to` 下标（回调首参 `id` 为被拖拽行 ID）。
    Reorder {
        section: String,
        from: usize,
        to: usize,
    },
}

/// 列表行类型。
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum ListKind {
    #[default]
    Action,
    /// 不可点击的纯展示行，不显示悬停/按压高亮，不触发 Press 事件。
    Static,
    Navigation,
    Switch(bool),
    Picker(Vec<String>),
    Dropdown(Vec<String>),
    Wheel(Vec<String>),
    Color(u32),
    Input(bool),
}

/// 纯按钮行的标题对齐方式。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListButtonAlignment {
    Center,
    Leading,
}

/// 列表行内文本或附件的着色策略（同时作用于 iOS 原生与 Basic 列表）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ListColor {
    /// 使用该位置的默认语义色（`Color` 行色值默认主色；其余行标题默认前景色、副标题/值/箭头默认次要色）。
    #[default]
    Default,
    /// 跟随当前主题主色（`theme().primary`）。
    Primary,
    /// 使用次要文本色（`theme().muted_foreground` / iOS `secondaryLabelColor`）。
    Muted,
    /// 自定义 24 位 RGB 色值（`0xRRGGBB`）。
    Rgb(u32),
}

/// 输入行的文本对齐方向（同时作用于 iOS 原生与 Basic 列表）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ListInputAlign {
    Leading,
    Center,
    /// 默认右对齐，贴合列表右侧表单输入区域的对齐习惯。
    #[default]
    Trailing,
}

/// 单行模型。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRow {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub value: String,
    pub symbol: String,
    pub glyph: Option<(String, u32)>,
    pub trailing_menu: Option<(String, Vec<String>)>,
    pub picker_dialog: bool,
    pub dialog_title: bool,
    pub kind: ListKind,
    pub search: bool,
    pub button_alignment: Option<ListButtonAlignment>,
    pub input_align: ListInputAlign,
    pub title_color: ListColor,
    pub subtitle_color: ListColor,
    pub value_color: ListColor,
    pub chevron_color: ListColor,
    pub disabled: bool,
    pub selectable: bool,
    /// 在 `ListModel.reordering == true` 时是否允许拖拽排序（`ListRow::new` 默认 `true`，按钮/只读/输入行默认 `false`）。
    pub reorderable: bool,
    pub checked: bool,
    pub switch_haptics: bool,
    pub android_switch_style: ui::AndroidSwitchStyle,
    pub swatches: std::collections::BTreeMap<String, u32>,
    pub menu: Option<Vec<String>>,
}

impl Default for ListRow {
    fn default() -> Self {
        Self {
            id: String::new(),
            title: String::new(),
            subtitle: String::new(),
            value: String::new(),
            symbol: String::new(),
            glyph: None,
            trailing_menu: None,
            picker_dialog: false,
            dialog_title: true,
            kind: ListKind::default(),
            search: false,
            button_alignment: None,
            input_align: ListInputAlign::default(),
            title_color: ListColor::Default,
            subtitle_color: ListColor::Default,
            value_color: ListColor::Default,
            chevron_color: ListColor::Default,
            disabled: false,
            selectable: false,
            reorderable: false,
            checked: false,
            switch_haptics: true,
            android_switch_style: Default::default(),
            swatches: Default::default(),
            menu: None,
        }
    }
}

fn labels(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

macro_rules! menu_builder {
    () => {
        pub fn menu(mut self, items: &[&str]) -> Self {
            self.menu = Some(labels(items));
            self
        }
    };
}

impl ListRow {
    /// 主题色居中按钮，点击发送 Press。
    pub fn button(mut self) -> Self {
        self.kind = ListKind::Action;
        self.selectable = false;
        self.reorderable = false;
        self.button_alignment = Some(ListButtonAlignment::Center);
        self
    }

    /// 主题色按钮，标题与普通列表行左侧对齐。
    pub fn button_leading(mut self) -> Self {
        self = self.button();
        self.button_alignment = Some(ListButtonAlignment::Leading);
        self
    }

    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            selectable: true,
            reorderable: true,
            ..Self::default()
        }
    }

    /// 创建不可点击的纯展示键值行（默认编辑模式下不可多选、不可排序）。
    pub fn info(id: impl Into<String>, title: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            value: value.into(),
            kind: ListKind::Static,
            selectable: false,
            reorderable: false,
            ..Self::default()
        }
    }

    /// 将当前行设为不可点击的纯展示行（默认编辑模式下不可多选、不可排序）。
    pub fn static_row(mut self) -> Self {
        self.kind = ListKind::Static;
        self.selectable = false;
        self.reorderable = false;
        self
    }

    pub fn navigation(mut self) -> Self {
        self.kind = ListKind::Navigation;
        self
    }

    pub fn switch(mut self, v: bool) -> Self {
        self.kind = ListKind::Switch(v);
        self
    }

    /// 控制整行与开关的附加反馈，包括旧款 iPhone 的降级反馈。UISwitch 自带触感由 iOS 管理。
    pub fn switch_haptics(mut self, enabled: bool) -> Self {
        self.switch_haptics = enabled;
        self
    }

    pub fn android_switch_style(mut self, style: ui::AndroidSwitchStyle) -> Self {
        self.android_switch_style = style;
        self
    }

    /// 为指定选项添加 RGB 色点，键与 picker 或 wheel 的选项名一致。
    pub fn swatch(mut self, key: impl Into<String>, rgb: u32) -> Self {
        self.swatches.insert(key.into(), rgb & 0xffffff);
        self
    }

    /// 单行搜索。iOS 使用 UISearchTextField，标题用作占位符，事件沿用 Input。
    pub fn search(mut self, value: &str) -> Self {
        self = self.input(value, false);
        self.search = true;
        self.input_align = ListInputAlign::Leading;
        self
    }

    pub fn input(mut self, v: &str, multiline: bool) -> Self {
        self.search = false;
        self.kind = ListKind::Input(multiline);
        self.value = v.into();
        self.selectable = false;
        self.reorderable = false;
        self
    }

    /// 调整输入行的文本对齐方向（默认 [`ListInputAlign::Trailing`] 右对齐）。
    pub fn input_align(mut self, align: ListInputAlign) -> Self {
        self.input_align = align;
        self
    }

    /// Android 使用原生单选对话框。其他平台或关闭原生控件时沿用普通选择行。
    pub fn dialog_picker(self, items: &[&str], value: &str) -> Self {
        Self {
            picker_dialog: true,
            ..self.picker(items, value)
        }
    }

    /// Android 原生单选对话框默认显示行标题。此设置不影响列表中的行名。
    pub fn dialog_title(mut self, visible: bool) -> Self {
        self.dialog_title = visible;
        self
    }

    pub fn picker(mut self, items: &[&str], value: &str) -> Self {
        self.picker_dialog = false;
        self.kind = ListKind::Picker(labels(items));
        self.value = value.into();
        self
    }

    /// 下拉操作只发出 Dropdown 事件，value 可用作固定的入口文案。
    pub fn dropdown(mut self, items: &[&str]) -> Self {
        self.kind = ListKind::Dropdown(labels(items));
        self
    }

    /// iOS 使用低位滚轮，其他平台使用单选菜单。
    pub fn wheel(mut self, items: &[&str], value: &str) -> Self {
        self.kind = ListKind::Wheel(labels(items));
        self.value = value.into();
        self
    }

    /// 颜色选择行：以 24 位 RGB 展示当前颜色并结合 `ColorPicker` 选色。
    pub fn color(mut self, hex: u32) -> Self {
        let rgb24 = hex & 0xffffff;
        self.kind = ListKind::Color(rgb24);
        self.value = format!("#{rgb24:06x}");
        self
    }

    pub fn value(mut self, s: impl Into<String>) -> Self {
        self.value = s.into();
        self
    }

    pub fn subtitle(mut self, s: &str) -> Self {
        self.subtitle = s.into();
        self
    }

    /// 覆盖标题文字颜色（默认使用前景色；禁用态与按钮行优先遵循自身语义色）。
    pub fn title_color(mut self, color: ListColor) -> Self {
        self.title_color = color;
        self
    }

    /// 覆盖副标题文字颜色（默认使用次要文本色）。
    pub fn subtitle_color(mut self, color: ListColor) -> Self {
        self.subtitle_color = color;
        self
    }

    /// 覆盖右侧值文字颜色（包括 `Color` 行的色值文本；普通行默认次要文本色，`Color` 行默认主题主色）。
    pub fn value_color(mut self, color: ListColor) -> Self {
        self.value_color = color;
        self
    }

    /// 覆盖导航行右侧指示箭头（chevron）颜色（默认使用系统/次要色）。
    pub fn chevron_color(mut self, color: ListColor) -> Self {
        self.chevron_color = color;
        self
    }

    /// 跨平台的单字符图标与 RGB 颜色，优先于系统符号。
    pub fn glyph(mut self, glyph: &str, rgb: u32) -> Self {
        self.glyph = Some((glyph.into(), rgb & 0xffffff));
        self
    }

    /// 普通操作行的独立尾部菜单，点击正文仍发出 Press。
    pub fn trailing_menu(mut self, glyph: &str, items: &[&str]) -> Self {
        self.trailing_menu = Some((glyph.into(), labels(items)));
        self
    }

    pub fn symbol(mut self, s: &str) -> Self {
        self.symbol = s.into();
        self
    }

    pub fn disabled(mut self, v: bool) -> Self {
        self.disabled = v;
        self
    }

    pub fn selectable(mut self, v: bool) -> Self {
        self.selectable = v;
        self
    }

    /// 设置当前行在排序模式（`ListModel.reordering == true`）下是否允许拖拽排序。
    pub fn reorderable(mut self, v: bool) -> Self {
        self.reorderable = v;
        self
    }

    /// 设置当前行的单选激活或勾选状态。
    /// 普通列表在右侧显示主题色对勾；卡片网格模式同时呈现主题色描边、淡主题色底纹与勾选标记。
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    menu_builder!();
}

/// 分组标题尾部的单选菜单。选中值由调用方更新。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListHeaderMenu {
    pub title: String,
    pub items: Vec<String>,
    pub selected: String,
}

/// 分组模型。
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ListSection {
    pub id: String,
    pub title: String,
    pub footer: String,
    pub header_menu: Option<ListHeaderMenu>,
    pub hide_header_arrow: bool,
    pub rows: Vec<ListRow>,
    pub menu: Option<Vec<String>>,
}

impl ListSection {
    pub fn new(id: &str, title: &str) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            ..Self::default()
        }
    }

    pub fn row(mut self, r: ListRow) -> Self {
        self.rows.push(r);
        self
    }

    /// 设置标题右侧的菜单，独立于行长按菜单。选项为空时不显示。
    pub fn header_menu(mut self, title: &str, items: &[&str], selected: &str) -> Self {
        self.header_menu = (!items.is_empty()).then(|| ListHeaderMenu {
            title: title.into(),
            items: labels(items),
            selected: selected.into(),
        });
        self
    }

    /// 设置分组菜单是否显示箭头，默认显示。
    pub fn header_menu_arrow(mut self, visible: bool) -> Self {
        self.hide_header_arrow = !visible;
        self
    }

    pub fn footer(mut self, s: &str) -> Self {
        self.footer = s.into();
        self
    }

    menu_builder!();
}

/// 完整列表受控模型。
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ListModel {
    pub sections: Vec<ListSection>,
    pub menu: Option<Vec<String>>,
    pub selected: BTreeSet<String>,
    pub editing: bool,
    /// 是否开启拖拽排序模式：开启后（且非多选编辑/禁用态），`reorderable` 行右侧显示排序把手，
    /// 支持浮起卡片拖拽排序、边缘自动滚动及双指快速滑动定位。
    pub reordering: bool,
    pub disabled: bool,
    /// 宿主接受导航请求后设置，返回或拒绝时清空。
    pub opened: Option<String>,
    /// iOS 自适应卡片网格，其他平台保留列表布局。
    pub cards: bool,
    /// iOS 底部覆盖区域总高度，单位为点，含系统安全区。
    pub bottom_clearance: u16,
    pub plain: bool,
    pub square_selection: bool,
    pub color_presentation: ListColorPresentation,
}

impl ListModel {
    menu_builder!();

    pub fn section(mut self, s: ListSection) -> Self {
        self.sections.push(s);
        self
    }

    pub fn row_mut(&mut self, id: &str) -> Option<&mut ListRow> {
        self.sections
            .iter_mut()
            .flat_map(|s| &mut s.rows)
            .find(|r| r.id == id)
    }

    /// 当前模型下指定行是否处于可拖拽排序状态。
    pub(crate) fn can_reorder_row(&self, row: &ListRow) -> bool {
        self.reordering && !self.editing && !self.disabled && row.reorderable && !row.disabled
    }

    /// 在指定分组内把 `from` 下标的行移动到 `to` 下标（用于响应 [`ListAction::Reorder`]）。
    pub fn reorder_row(&mut self, section_id: &str, from: usize, to: usize) -> bool {
        let Some(section) = self.sections.iter_mut().find(|s| s.id == section_id) else {
            return false;
        };
        if from >= section.rows.len() || to >= section.rows.len() || from == to {
            return false;
        }
        let row = section.rows.remove(from);
        section.rows.insert(to, row);
        true
    }

    fn find(&self, id: &str) -> Option<(&ListSection, &ListRow)> {
        self.sections
            .iter()
            .find_map(|s| s.rows.iter().find(|r| r.id == id).map(|r| (s, r)))
    }

    fn actions<'a>(&'a self, s: &'a ListSection, r: &'a ListRow) -> &'a [String] {
        // 排序模式下可拖拽行长按用于浮起排序，不弹出上下文菜单。
        if self.can_reorder_row(r) {
            return &[];
        }
        // 表单控件保留自身的长按交互，只响应行上显式指定的菜单。
        if matches!(
            r.kind,
            ListKind::Input(_) | ListKind::Picker(_) | ListKind::Dropdown(_) | ListKind::Wheel(_)
        ) {
            return r.menu.as_deref().unwrap_or_default();
        }
        r.menu
            .as_ref()
            .or(s.menu.as_ref())
            .or(self.menu.as_ref())
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    pub fn press(&self, id: &str) -> Option<ListAction> {
        let (_, r) = self.find(id)?;
        if self.disabled || r.disabled {
            return None;
        }
        if self.editing {
            return r
                .selectable
                .then(|| ListAction::Select(!self.selected.contains(id)));
        }
        match r.kind {
            ListKind::Action => Some(ListAction::Press),
            ListKind::Navigation => self.opened.is_none().then_some(ListAction::Open),
            ListKind::Switch(v) => Some(ListAction::Switch(!v)),
            _ => None,
        }
    }

    pub fn accepts(&self, id: &str, a: &ListAction) -> bool {
        if let ListAction::HeaderMenu(value) = a {
            return !self.disabled
                && !self.editing
                && self
                    .sections
                    .iter()
                    .find(|s| s.id == id)
                    .and_then(|s| s.header_menu.as_ref())
                    .is_some_and(|menu| menu.items.contains(value));
        }
        let Some((s, r)) = self.find(id) else {
            return false;
        };
        if self.disabled || r.disabled {
            return false;
        }
        match a {
            ListAction::Menu(v) => !self.editing && self.actions(s, r).contains(v),
            ListAction::Choose(v) => {
                !self.editing
                    && matches!(&r.kind, ListKind::Picker(items) | ListKind::Wheel(items) if items.contains(v))
            }
            ListAction::Dropdown(v) => {
                !self.editing
                    && match &r.kind {
                        ListKind::Dropdown(items) => items.contains(v),
                        ListKind::Action => r
                            .trailing_menu
                            .as_ref()
                            .is_some_and(|(_, items)| items.contains(v)),
                        _ => false,
                    }
            }
            ListAction::Color(_) => !self.editing && matches!(r.kind, ListKind::Color(_)),
            ListAction::Input(_) => !self.editing && matches!(r.kind, ListKind::Input(_)),
            ListAction::Reorder { section, from, to } => {
                self.can_reorder_row(r)
                    && s.id == *section
                    && *from != *to
                    && s.rows.get(*from).is_some_and(|row| row.id == id)
                    && s.rows
                        .get(*to)
                        .is_some_and(|row| row.reorderable && !row.disabled)
            }
            _ => self.press(id).as_ref() == Some(a),
        }
    }

    fn validate(&self) {
        let mut sections = BTreeSet::new();
        let mut rows = BTreeSet::new();
        for s in &self.sections {
            assert!(sections.insert(&s.id), "重复分组 ID {}", s.id);
            for r in &s.rows {
                assert!(rows.insert(&r.id), "重复行 ID {}", r.id);
            }
        }
    }
}

// 仅供库内示例启用。弹出控件只在打开时反馈，不在选值、改色或输入时重复触发。
#[derive(Clone, Copy, Default)]
struct RowFeedback(Option<Signal<bool>>);

impl RowFeedback {
    fn tick(self) {
        if cfg!(any(target_os = "ios", target_os = "android"))
            && self.0.is_some_and(|enabled| enabled.get_untracked())
        {
            crate::haptics::selection();
        }
    }
}

type RefreshTask = std::pin::Pin<Box<dyn Future<Output = ()>>>;

/// 控件与滚动行为。默认沿用系统触摸延迟，不启用下拉刷新。
/// 卡片网格的高度对齐模式（仅在 `ListModel.cards == true` 时生效）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ListCardHeight {
    /// 同一行内的卡片自动等高。
    EqualRow,
    /// 列表内所有卡片统一高度（取最高卡片高度，默认）。
    #[default]
    Uniform,
    /// 每张卡片按各自内容高度自适应。
    Intrinsic,
}

/// 卡片网格的自适应列宽、最大列数、间距与等高配置（仅在 `ListModel.cards == true` 时生效）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ListCardLayout {
    /// 单张卡片的最小宽度（默认 `164pt`）。容器宽度不足时自动减少每行列数。
    pub min_width: Points,
    /// 每行最多显示的卡片数量（默认 `4`；容器偏窄时仍按 `min_width` 自动回退）。
    pub max_columns: usize,
    /// 卡片之间的水平与垂直间距（默认 `12pt`）。
    pub spacing: Points,
    /// 卡片高度对齐模式（默认 `ListCardHeight::Uniform`，全部等高）。
    pub height: ListCardHeight,
}

impl Default for ListCardLayout {
    fn default() -> Self {
        Self {
            min_width: px(164.),
            max_columns: 4,
            spacing: px(12.),
            height: ListCardHeight::Uniform,
        }
    }
}

impl ListCardLayout {
    pub fn min_width(mut self, width: Points) -> Self {
        self.min_width = width;
        self
    }

    pub fn max_columns(mut self, max_columns: usize) -> Self {
        self.max_columns = max_columns.max(1);
        self
    }

    pub fn spacing(mut self, spacing: Points) -> Self {
        self.spacing = spacing.max(px(0.));
        self
    }

    pub fn height(mut self, height: ListCardHeight) -> Self {
        self.height = height;
        self
    }

    /// 按可用容器宽度计算实际每行列数（自动在 `1..=max_columns` 间随宽度自适应）。
    pub fn columns_for_width(self, container_width: f32) -> usize {
        let spacing = self.spacing.0.max(0.);
        let min_w = self.min_width.0.max(1.);
        let avail = (container_width - 32.0 + spacing).max(1.0);
        let step = (min_w + spacing).max(1.0);
        (avail / step)
            .floor()
            .clamp(1.0, self.max_columns.max(1) as f32) as usize
    }
}

/// 各平台是否启用 `large_title_collapsed` 滚动折叠联动。
///
/// 未启用的平台会将 `large_title_collapsed` 保持为 `true`（即始终只显示图标，避免与顶栏常驻标题重复）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LargeTitleCollapsePlatforms {
    /// iOS：默认 `true`（跟随 UIKit 原生大标题高度折叠/展开）。
    pub ios: bool,
    /// Android：默认 `false`（Android 顶栏标题常驻栏内，默认始终仅显示图标）。
    pub android: bool,
    /// 桌面端与 Web：默认 `false`。
    pub desktop: bool,
}

impl Default for LargeTitleCollapsePlatforms {
    fn default() -> Self {
        Self {
            ios: true,
            android: false,
            desktop: false,
        }
    }
}

impl LargeTitleCollapsePlatforms {
    /// 在所有平台均开启大标题折叠联动。
    pub fn all() -> Self {
        Self {
            ios: true,
            android: true,
            desktop: true,
        }
    }

    /// 在所有平台均关闭联动（始终保持收起/仅图标）。
    pub fn none() -> Self {
        Self {
            ios: false,
            android: false,
            desktop: false,
        }
    }

    pub fn ios(mut self, enabled: bool) -> Self {
        self.ios = enabled;
        self
    }

    pub fn android(mut self, enabled: bool) -> Self {
        self.android = enabled;
        self
    }

    pub fn desktop(mut self, enabled: bool) -> Self {
        self.desktop = enabled;
        self
    }

    pub fn enabled_for(self, os: nsh_core::platform::Os) -> bool {
        match os {
            nsh_core::platform::Os::Ios => self.ios,
            nsh_core::platform::Os::Android => self.android,
            _ => self.desktop,
        }
    }
}

#[derive(Default)]
pub struct NativeListOptions {
    navigation_page: bool,
    feedback: RowFeedback,
    native_controls: Option<Reactive<bool>>,
    separator_left: Option<Reactive<Points>>,
    separator_right: Option<Reactive<Points>>,
    item_padding: Option<Reactive<EdgeInsets>>,
    card_layout: Option<Reactive<ListCardLayout>>,
    safe_area_edges: Option<Reactive<ui::SafeAreaEdges>>,
    delays: Option<Reactive<bool>>,
    refresh: Option<Box<dyn Fn() -> RefreshTask>>,
    collapsed: Option<Signal<bool>>,
    collapse_platforms: Option<Reactive<LargeTitleCollapsePlatforms>>,
    leading_title: Option<Reactive<String>>,
    tint_header: bool,
    exit_edit: Option<std::rc::Rc<dyn Fn()>>,
    collapsible_search: Option<ui::CollapsibleSearchScroll>,
    dismiss_keyboard_on_tap: Option<Reactive<bool>>,
}

#[derive(Clone, Copy)]
struct EditBackHandler(Stored<std::rc::Rc<dyn Fn()>>);

#[component]
fn EditBackGuard() -> impl IntoElement {
    if let Some(handler) = use_context::<EditBackHandler>() {
        nsh_core::element::on_back_press(move || {
            (handler.0.get())();
            true
        });
    }
    view().hidden()
}

#[derive(Clone, Debug, PartialEq, Props)]
struct NavigationInsetProps {
    #[prop(default)]
    fallback: Prop<bool>,
}

// 缓存 Android 全屏透明导航栏实测的顶部避让高度，切 Tab 或推入新页首帧直接对齐，避免从安全区/56dp 跳动到实际高度。
static LAST_ANDROID_NAV_TOP: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn android_nav_top_fallback_for(safe_top: Points) -> Points {
    let cached = f32::from_bits(LAST_ANDROID_NAV_TOP.load(std::sync::atomic::Ordering::Relaxed));
    if cached >= safe_top.0 + 44. {
        px(cached)
    } else {
        // NSH Android 默认 TopAppBar 高度为 56dp，透明顶栏下需叠加状态栏安全区。
        safe_top + px(56.)
    }
}

fn android_nav_top_fallback() -> Points {
    android_nav_top_fallback_for(nsh_core::element::safe_area().top)
}

fn resolve_android_nav_top(top: Points, safe_top: Points, fallback: bool) -> Points {
    if !fallback {
        return top;
    }
    // 新页面首次挂载时，NSH 的 insets 信号会先短暂初始化为 safe_area()（仅状态栏高度），
    // 提交结束前再写入 Screen 未上报时的 0，随后 Android 布局完 TopAppBar 才上报真实高度（状态栏 + 栏高）。
    // 跳过这两种未就绪的占位值，避免污染缓存并导致切 Tab 首帧向上回弹再下跳。
    let is_unmeasured_placeholder = top <= px(0.) || (top - safe_top).abs() <= px(1.);
    if is_unmeasured_placeholder {
        return android_nav_top_fallback_for(safe_top);
    }
    if top.0 >= safe_top.0 + 44. {
        LAST_ANDROID_NAV_TOP.store(top.0.to_bits(), std::sync::atomic::Ordering::Relaxed);
    }
    top
}

// Android 透明导航栏下读取 cx.insets().top 避让状态栏与标题栏；固定导航栏时为 0。
#[component]
fn IosNavigationInset(_props: NavigationInsetProps, cx: Scope<NoEvent>) -> impl IntoElement {
    view().flex_shrink_0().h(move || cx.insets().top)
}

#[component]
fn NavigationInset(props: NavigationInsetProps, cx: Scope<NoEvent>) -> impl IntoElement {
    view().flex_shrink_0().h(move || {
        resolve_android_nav_top(
            cx.insets().top,
            nsh_core::element::safe_area().top,
            props.fallback.get(),
        )
    })
}

impl NativeListOptions {
    /// iOS 26 让所属导航页的按钮使用列表主题色，仅用于占满页面的主列表。
    pub fn tint_header(mut self) -> Self {
        self.tint_header = true;
        self
    }

    /// iOS 大标题折叠时由 UIKit 原生以显式 `animated:YES` 过渡收起左侧图文菜单的文字，保留图标和菜单；
    /// 传入与 `HeaderItem::symbol_title` 一致的标题（支持静态字符串或响应式信号），其他平台保持原样。
    pub fn collapsing_leading_title(mut self, title: impl IntoReactive<String>) -> Self {
        self.leading_title = Some(title.into_reactive());
        self
    }

    /// 列表驱动大标题折叠时同步状态（默认仅 iOS 开启，Android / 桌面端默认保持收起仅图标，
    /// 可通过 [`Self::large_title_collapse_platforms`] 按平台开启或关闭）。
    pub fn large_title_collapsed(mut self, collapsed: Signal<bool>) -> Self {
        self.collapsed = Some(collapsed);
        self
    }

    /// 配置各平台是否开启 `large_title_collapsed` 联动（支持响应式动态切换）。
    pub fn large_title_collapse_platforms(
        mut self,
        platforms: impl IntoReactive<LargeTitleCollapsePlatforms>,
    ) -> Self {
        self.collapse_platforms = Some(platforms.into_reactive());
        self
    }

    /// 标记为占满透明导航页的主列表：Android 首次布局前先预留 56dp 顶部工具栏避让，
    /// 并同步驱动桌面/Web Sheet 顶栏滚动配色。
    pub fn navigation_page(mut self) -> Self {
        self.navigation_page = true;
        self
    }

    /// 统一调整列表行或卡片网格单元格的内边距（同时作用于普通列表与卡片网格，iOS 原生与 Basic 均生效）。
    /// 未设置时使用各平台默认留白。
    pub fn item_padding(mut self, padding: impl IntoReactive<EdgeInsets>) -> Self {
        self.item_padding = Some(padding.into_reactive());
        self
    }

    /// 配置卡片网格的最小卡宽、最大列数、间距与高度对齐模式（支持响应式动态切换）。
    pub fn card_layout(mut self, layout: impl IntoReactive<ListCardLayout>) -> Self {
        self.card_layout = Some(layout.into_reactive());
        self
    }

    /// 配置 Basic 列表自动避让的安全区边（默认避让左、右、底；传入 [`ui::SafeAreaEdges::NONE`] 可关闭，例如嵌入自管安全区的侧栏时）。
    pub fn safe_area_edges(mut self, edges: impl IntoReactive<ui::SafeAreaEdges>) -> Self {
        self.safe_area_edges = Some(edges.into_reactive());
        self
    }

    /// 绑定顶部可折叠搜索栏控制器（[`ui::CollapsibleSearchScroll`]）：
    /// 自动在列表顶部预留搜索栏占位空间，并将滚动偏移与半程吸附同步给 [`ui::SearchBar`]
    /// （同时支持 iOS 原生 `UICollectionView` 与 Android / 桌面端 Basic 列表）。
    pub fn collapsible_search(mut self, controller: ui::CollapsibleSearchScroll) -> Self {
        self.collapsible_search = Some(controller);
        self
    }

    /// 配置点击列表空白区域或非输入行时是否自动收起软键盘（含同页关联的 `SearchBar` 聚焦态）。
    ///
    /// 未显式设置时：若已绑定 [`Self::collapsible_search`] 则跟随其 `dismiss_on_outside_tap` 配置，否则默认为 `true`。
    pub fn dismiss_keyboard_on_tap(mut self, enabled: impl IntoReactive<bool>) -> Self {
        self.dismiss_keyboard_on_tap = Some(enabled.into_reactive());
        self
    }

    #[cfg(feature = "gallery")]
    pub(crate) fn demo_feedback(mut self, enabled: Signal<bool>) -> Self {
        self.feedback = RowFeedback(Some(enabled));
        self
    }

    /// Basic 列表默认在支持原生控件的平台优先使用原生开关，菜单类控件遵循全局 `ui::menu_defaults()`。
    /// 设为 `true` / `false` 可单列表覆盖开关、选择器和上下文菜单的原生偏好，不改变 UIKit 列表及独立的取色方式。
    pub fn native_controls(mut self, enabled: impl IntoReactive<bool>) -> Self {
        self.native_controls = Some(enabled.into_reactive());
        self
    }

    /// Basic 分割线距分组左边缘的留白，默认与上一行标题对齐。传入 px(0.) 可贴边。
    pub fn separator_inset_left(mut self, inset: impl IntoReactive<Points>) -> Self {
        self.separator_left = Some(inset.into_reactive());
        self
    }

    /// Basic 分割线距分组右边缘的留白，默认与行右内边距一致。
    pub fn separator_inset_right(mut self, inset: impl IntoReactive<Points>) -> Self {
        self.separator_right = Some(inset.into_reactive());
        self
    }

    /// iOS 上设为 false 可让按下反馈更早出现，起手拖动时也可能高亮。
    pub fn delays_content_touches(mut self, delays: impl IntoReactive<bool>) -> Self {
        self.delays = Some(delays.into_reactive());
        self
    }

    /// 下拉时运行异步任务。任务结束自动收起指示器，执行期间忽略重复请求。
    pub fn on_refresh<F: Future<Output = ()> + 'static>(
        mut self,
        refresh: impl Fn() -> F + 'static,
    ) -> Self {
        self.refresh = Some(Box::new(move || Box::pin(refresh())));
        self
    }

    /// Android 系统返回键在编辑模式（`ListModel.editing == true`）下触发退出编辑回调。
    /// 仅在进入编辑态期间注册系统返回监听，退出编辑态后自动注销，不影响 Android 14+ 预测性返回手势。
    pub fn on_exit_edit(mut self, handler: impl Fn() + 'static) -> Self {
        self.exit_edit = Some(std::rc::Rc::new(handler));
        self
    }
}

/// iOS 默认使用 UIKit `UICollectionView List`。`basic` 为 `true` 或非 iOS 平台使用基于 NSH Item 的 Basic 分组布局。
pub fn native_list(
    model: Signal<ListModel>,
    basic: bool,
    on: impl Fn(&str, ListAction) + Copy + 'static,
) -> AnyElement {
    native_list_with_options(model, basic, NativeListOptions::default(), on)
}

/// 带触摸和下拉刷新选项的受控列表，行事件与 `native_list` 相同。
pub fn native_list_with_options(
    model: Signal<ListModel>,
    basic: bool,
    options: NativeListOptions,
    on: impl Fn(&str, ListAction) + Copy + 'static,
) -> AnyElement {
    #[cfg(not(target_os = "ios"))]
    let _ = basic;
    let NativeListOptions {
        navigation_page,
        feedback,
        native_controls,
        separator_left,
        separator_right,
        item_padding,
        card_layout,
        safe_area_edges,
        delays,
        refresh,
        collapsed,
        collapse_platforms,
        leading_title,
        tint_header,
        exit_edit,
        collapsible_search,
        dismiss_keyboard_on_tap,
    } = options;
    #[cfg(not(target_os = "ios"))]
    let _ = (tint_header, leading_title);
    let current_os = nsh_core::element::os();
    let edit_back = if current_os == nsh_core::platform::Os::Android {
        exit_edit.map(|handler| EditBackHandler(stored(handler)))
    } else {
        None
    };
    let collapse_enabled = computed(move || {
        collapse_platforms
            .as_ref()
            .map_or_else(LargeTitleCollapsePlatforms::default, Reactive::get)
            .enabled_for(current_os)
    });
    let scroll_y = stored(px(0.));
    if let Some(state) = collapsed {
        effect(move || {
            let enabled = collapse_enabled.get();
            if !enabled {
                if !state.get_untracked() {
                    state.set(true);
                }
            } else if !cfg!(target_os = "ios") {
                let want = scroll_y.get() >= px(40.);
                if state.get_untracked() != want {
                    state.set(want);
                }
            }
        });
    }
    let refreshing = signal(false);
    let on_refresh = refresh.map(|refresh| {
        move || {
            if refreshing.get_untracked() {
                return;
            }
            // 共享滚动容器在松手时已显示指示器。即使任务同步结束或请求过期，
            // 也要让开始和结束分属两帧，以便平台收到关闭指令。
            refreshing.set(true);
            let task = model
                .with_untracked(|m| !m.disabled && !m.editing)
                .then(&refresh);
            spawn(async move {
                let _ = next_frame().await;
                if let Some(task) = task {
                    task.await;
                }
                refreshing.set(false);
            });
        }
    });
    let send = move |id: &str, a: ListAction| {
        if model.with_untracked(|m| m.accepts(id, &a)) {
            if matches!(
                a,
                ListAction::Press | ListAction::Open | ListAction::Select(_) | ListAction::Menu(_)
            ) {
                feedback.tick();
            }
            // 旧机型的原生列表将整行点击和 UISwitch 变更合并到同一条已校验的事件。
            #[cfg(target_os = "ios")]
            if !basic && matches!(a, ListAction::Switch(_)) && ui::haptics::legacy_ios() {
                basic::switch_feedback(model, id);
            }
            on(id, a);
        }
    };
    #[cfg(target_os = "ios")]
    if !basic {
        return ios::table(
            model,
            send,
            refreshing,
            on_refresh,
            feedback,
            ios::IosTableOptions {
                delays,
                collapsed,
                collapse_enabled,
                tint_header,
                leading_title,
                item_padding,
                card_layout,
                collapsible_search,
                dismiss_keyboard_on_tap,
            },
        );
    }
    let update_collapsed = move |offset_y: Points| {
        scroll_y.replace(offset_y);
        if let Some(state) = collapsed {
            if !collapse_enabled.get_untracked() {
                if !state.get_untracked() {
                    state.set(true);
                }
                return;
            }
            let current = state.get_untracked();
            if !current && offset_y >= px(40.) {
                state.set(true);
            } else if current && offset_y <= px(24.) {
                state.set(false);
            }
        }
    };
    let scroll_ref = element_ref();
    let basic_reorder = reorder::BasicReorder::new(scroll_ref);
    let collapsible_make = collapsible_search.clone();
    let dismiss_keyboard_make = dismiss_keyboard_on_tap.clone();
    let make_list = move |initial_scrolled: bool| {
        let android = nsh_core::element::os() == nsh_core::platform::Os::Android;
        let ios = nsh_core::element::os() == nsh_core::platform::Os::Ios;
        let dismiss_opt = dismiss_keyboard_make.clone();
        let collapsible_dismiss = collapsible_make.clone();
        let mut list = ui::page_scroll(scroll())
            .element_ref(&scroll_ref)
            .flex_1()
            .scrollable(move || basic_reorder.active.with(Option::is_none))
            .keyboard_taps(move || {
                let enabled = dismiss_opt.as_ref().map(Reactive::get).unwrap_or_else(|| {
                    collapsible_dismiss
                        .as_ref()
                        .is_none_or(|c| c.dismiss_on_outside_tap_signal().get())
                });
                if enabled {
                    KeyboardTaps::Handled
                } else {
                    KeyboardTaps::Always
                }
            })
            .when(navigation_page, |s| {
                ui::follow_sheet_header_initial(s, initial_scrolled)
            })
            .when(ios && navigation_page, |v| v.child(ios_navigation_inset()))
            .when(android, |v| {
                let top = signal(if navigation_page {
                    android_nav_top_fallback()
                } else {
                    px(0.)
                });
                v.scrollbar_inset(move || EdgeInsets {
                    top: top.get(),
                    ..Default::default()
                })
                .child(navigation_inset().fallback(navigation_page).on_layout(
                    move |frame: &Bounds<Points>| {
                        top.set(frame.size.height);
                    },
                ))
            });
        if let Some(ctrl) = &collapsible_make {
            list = ctrl
                .bind_scroll_handles(list)
                .child(view().flex_shrink_0().h(ctrl.top_spacer()));
            if let Some(dismiss_opt) = dismiss_keyboard_make.clone() {
                list = list.keyboard_taps(move || {
                    if dismiss_opt.get() {
                        KeyboardTaps::Handled
                    } else {
                        KeyboardTaps::Always
                    }
                });
            }
        }
        if let Some(delays) = &delays {
            list = list.delays_content_touches(delays.clone());
        }
        list.when_some(edit_back, |v, handler| {
            v.child(when(
                move || model.with(|m| m.editing),
                move || {
                    provide_context(handler);
                    edit_back_guard()
                },
            ))
        })
        .child(basic::body(
            model,
            basic::BasicBodyOptions {
                native_controls: native_controls.clone(),
                separator_left: separator_left.clone(),
                separator_right: separator_right.clone(),
                item_padding: item_padding.clone(),
                card_layout: card_layout.clone(),
                safe_area_edges: safe_area_edges.clone(),
                feedback,
                reorder: basic_reorder,
            },
            send,
        ))
    };
    let wrap_reorder = move |content: AnyElement| -> AnyElement {
        view()
            .flex_1()
            .relative()
            .on_layout(move |frame: &Bounds<Points>| {
                basic_reorder.set_viewport_height(frame.size.height.0);
            })
            .claim_touches(TouchClaim::on_start().capture().ask(
                move |req: &nsh_core::element::ClaimRequest| {
                    if basic_reorder.is_dragging() {
                        req.claim();
                    }
                },
            ))
            .claim_touches(TouchClaim::on_move().capture().ask(
                move |req: &nsh_core::element::ClaimRequest| {
                    if basic_reorder.is_dragging() {
                        req.claim();
                    }
                },
            ))
            .on_touch(move |event: &nsh_core::TouchEvent| {
                basic_reorder.handle_touch(event, model, send);
            })
            .child(content)
            .child(reorder::floating_card_overlay(basic_reorder))
            .into_element()
    };
    let Some(refresh) = on_refresh else {
        let list = make_list(false);
        let collapsible_scroll = collapsible_search.clone();
        let list = list
            .on_scroll(move |event: &nsh_core::element::ScrollEvent| {
                let y = event.offset.y.max(px(0.));
                basic_reorder.set_scroll_y(y.0);
                update_collapsed(y);
                if let Some(ctrl) = &collapsible_scroll {
                    ctrl.on_bound_scroll_y(event.offset.y.0);
                }
            })
            .into_element();
        return wrap_reorder(list);
    };
    // NSH 依据 Refresh 监听器启用下拉手势。只在可刷新性改变时重建滚动容器，
    // 保留当前位置，刷新任务跟随列表而非临时的 Scroll。
    let enabled = computed(move || model.with(|m| !m.disabled && !m.editing));
    let offset = stored(px(0.));
    let owner = nsh_core::element::Owner::current();
    let refresh = std::rc::Rc::new(refresh);
    let inner = dynamic(move || {
        let collapsible_scroll = collapsible_search.clone();
        let list = make_list(offset.get() > px(0.))
            .content_offset(point(px(0.), offset.get()))
            .on_scroll(move |event: &nsh_core::element::ScrollEvent| {
                let y = event.offset.y.max(px(0.));
                offset.replace(y);
                basic_reorder.set_scroll_y(y.0);
                update_collapsed(y);
                if let Some(ctrl) = &collapsible_scroll {
                    ctrl.on_bound_scroll_y(event.offset.y.0);
                }
            });
        if enabled.get() {
            let refresh = refresh.clone();
            let pull = animated_value(0.);
            let list = list
                .pull_value(&pull)
                .refresh_indicator(Some(px(64.)))
                .refreshing(refreshing)
                .on_refresh(move |_: &()| owner.run(|| refresh()));
            view()
                .flex_1()
                .overflow_hidden()
                .child(list)
                .child(
                    view()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(px(64.))
                        .pointer_events(PointerEvents::None)
                        .items_center()
                        .justify_center()
                        .bind_translate_y(&pull.interpolate(&[0., 64.], &[-40., 0.]))
                        .bind_opacity(&pull.interpolate(&[0., 40.], &[0., 1.]))
                        .child(
                            when(refreshing, || {
                                ui::spinner()
                                    .w(px(24.))
                                    .h(px(24.))
                                    .text_color(|| theme().primary)
                                    .accessibility_label("正在刷新")
                            })
                            .otherwise(move || {
                                view()
                                    .bind_rotate(&pull.interpolate(&[0., 64.], &[0., 300.]))
                                    .child(
                                        ui::icon()
                                            .name(ui::IconName::LoaderCircle)
                                            .size_6()
                                            .text_color(|| theme().primary),
                                    )
                            }),
                        ),
                )
                .into_element()
        } else {
            list.into_element()
        }
    })
    .into_element();
    wrap_reorder(inner)
}

#[cfg(test)]
mod android_inset_tests {
    use super::*;

    #[test]
    fn placeholder_safe_area_and_zero_never_clobber_cached_nav_top() {
        LAST_ANDROID_NAV_TOP.store(0, std::sync::atomic::Ordering::Relaxed);
        let safe_top = px(36.);
        // 首次冷启动未上报前：回退到 safe_top + 56dp = 92dp。
        assert_eq!(resolve_android_nav_top(px(0.), safe_top, true), px(92.));
        // Android 上报实测全屏透明顶栏高度（例如 98dp）后写入缓存。
        assert_eq!(resolve_android_nav_top(px(98.), safe_top, true), px(98.));
        // 切 Tab 新页首帧：insets 依次短暂出现 safe_top (36dp) 和 0dp，均保持 98dp 无跳动。
        assert_eq!(resolve_android_nav_top(safe_top, safe_top, true), px(98.));
        assert_eq!(resolve_android_nav_top(px(0.), safe_top, true), px(98.));
        // 半屏 Sheet 内的顶栏高度（56dp，不含状态栏）正常生效，但不会覆盖全屏缓存 98dp。
        assert_eq!(resolve_android_nav_top(px(56.), safe_top, true), px(56.));
        assert_eq!(resolve_android_nav_top(px(0.), safe_top, true), px(98.));
        // 非透明导航页（fallback=false）原样透传 0。
        assert_eq!(resolve_android_nav_top(px(0.), safe_top, false), px(0.));
    }
}
