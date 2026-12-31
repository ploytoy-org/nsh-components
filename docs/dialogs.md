# 弹窗、面板与提示

在已挂载的 NSH 视图中使用 `nsh_components::ui`。五个示例入口分别为 `dialog`、`alert-dialog`、`native-dialog`、`sheet`、`toast`。启用 gallery 后可以直接调用 `gallery::page(key)`。

## 弹窗

`ui::dialog()` 保留 NSH Dialog 的焦点管理、键盘和取消事件，默认淡入。用 `when` 控制挂载，给它设置可访问名称和关闭回调。内容、遮罩和操作区由调用方提供。编辑页展示输入、保存、菜单和嵌套弹层。危险操作示例用共享弹窗展示可定制的确认区。

`ui::alert_dialog()` 是声明式确认框，配合 `alert_dialog_content()` 等组件使用，点击背景不会关闭。`ui::native_dialog()` 返回 NSH 弹窗选项。把选项传给 `ui::show_native_dialog(options).await`，按返回的 action ID 处理结果。iOS 使用 UIAlertController，Android 普通确认框最多三个操作。

### Web

`ui::app_window` 和 Gallery 示例已接入 Web 弹窗。自定义根视图可以用 `ui::native_dialog_host(|| view().flex_1().child(...))` 包裹应用内容一次。没有挂载宿主或直接调用 `options.show()` 时仍使用 NSH 后端。

确认框、输入框和 ActionSheet 共用 AlertDialog 的遮罩、面板、响应式按钮布局和主题。允许点击背景关闭时，由 Dialog 根节点处理遮罩点击。普通弹窗默认禁止点击背景和按 Esc 关闭，ActionSheet 默认允许这两种操作。两个选项可独立设置。

```rust
let options = ui::native_dialog()
    .title("选择操作")
    .action_sheet()
    .close_on_backdrop_press(false)
    .close_on_escape(true)
    .cancel("cancel", "取消")
    .action("share", "分享")
    .destructive("delete", "删除");
let reply = ui::show_native_dialog(options).await?;
```

点击按钮返回该按钮的原始 ID，包括取消按钮。点击背景或按 Esc 关闭时，`reply.action` 为 `None`。输入框的文本通过 `reply.value` 返回，回车提交最后一个普通操作。ActionSheet 不支持输入框。同一宿主按请求顺序展示，关闭动画结束后返回结果。

### 原生平台

对相同的选项调用 `ui::show_native_dialog(options).await` 可使用 Gallery 的展示方式。Android 使用原生 AlertDialog 和 Button，按下显示圆角水波纹。普通按钮放不下时纵向排列。ActionSheet 始终纵向排列，取消操作移到底部，与其他操作一样静止时背景透明，返回值仍按原始 action ID 匹配。Android 普通弹窗可用 `.close_on_backdrop_press(true)` 开启点背景关闭，ActionSheet 默认开启。点背景或按返回键会得到 `action == None`，点取消按钮则返回该按钮设置的 ID。Android 端仅使用 Tokio 的 sync 功能接收一次性结果，页面任务释放时关闭窗口。

macOS 通过 `ui::show_native_dialog(options).await` 在当前窗口展示 NSAlert。普通确认框和操作菜单在 NSH 挂载事务结束后打开，保留 AppKit 的缩放淡入、按钮顺序和快捷键。等待任务取消后关闭所属弹窗。

Windows 通过 `ui::show_native_dialog(options).await` 调用 Win32 `TaskDialogIndirect`。标题栏沿用所属窗口的标题和系统外观，`.title(...)` 是主提示，`.description(...)` 是正文。含危险操作时显示警告图标，有取消按钮时优先聚焦取消。ActionSheet 同样使用普通横排按钮，取消排在最后。点击按钮返回其原始 ID。

展示期间 Windows 禁用所属窗口，点击背景无法关闭。允许 `.close_on_escape(true)` 时，按 Esc 或点击标题栏关闭按钮返回 `action == None`。普通弹窗默认关闭该功能，ActionSheet 默认开启。组件在 UI 线程首次展示时用临时文件加载内置的 Common Controls v6 清单，宿主无需额外配置。没有可用窗口或系统对话框不可用时回退到 NSH。

在有交互桌面的 Windows 环境运行 `cargo test --locked --lib modal_buttons_and_dismissal -- --ignored` 可自动打开并关闭真实弹窗，检查窗口禁用与恢复、按钮排列、默认焦点和返回值。

原生平台的输入弹窗、空操作列表和其他平台仍由 NSH 处理。需要手动调用 `closer()` 时保留 `options.show()`。

## Sheet

`ui::sheet()` 返回共享面板。使用 `ui::native_sheet()` 时，iOS 默认采用 PageSheet，设置 `.form(true)` 使用 FormSheet。Android 和桌面使用 `nsh_base::sheet`，按档位映射高度。它与 Select 的共享面板共用抓手和主题圆角，拖动时遮罩一起变淡，关闭动画从松手时的偏移继续。直接使用 `ui::sheet()` 仍沿用 nsh-ui。

Android 的原生 Slider 从按下到松手或取消由系统 SeekBar 跟踪，斜拖时外层滚动区和 Sheet 不会接管。需滚动页面或切换面板高度时，可从滑块外起拖。禁用的滑块不保留触摸。

Android 和桌面端的 NativeSheet 配置了停靠档位时，超过最高档仍可上拉回弹。面板底色延伸到回弹时露出的区域，随 `.panel_background(...)` 更新，不增加底部内边距，也不改变 `.edge_to_edge(true)` 的可滚动范围。如果内容区底部另有底色，可用 `.stretch_background(|| Some(rgb(0xf2f2f7).into()))` 单独指定回弹露出的颜色。返回 `None` 时恢复跟随面板底色。

iPhone 横屏等紧凑高度环境下，NativeSheet 和原生 Select、Wheel 面板使用 UIKit 的贴底呈现，保留系统拖动手势。系统 `Medium` 在紧凑高度不可用。iOS 16 起 NativeSheet 将它映射为可用高度的 50%，回调仍返回调用方配置的档位。iOS 15 仅支持系统中档和大档，组件会为只有中档的配置补充大档，横屏可下拉关闭，无法停靠在半高。

iOS 的 NativeSheet 内，从可用的 Slider、ColorPicker 色区或通道滑块起拖时，手势留给控件。内嵌和 Popover 取色器共用这一行为。标题、抓手和其他内容区域仍可按系统规则切换档位、关闭或滚动。

iOS 15–18 上，NativeSheet 和原生 Select 面板在所属窗口的页面后方放置黑色衬底。拖到较高档位时，UIKit 缩小后方页面并切换白色状态栏文字，露出的区域为黑色。关闭时移除衬底，窗口底色保持不变。iOS 26 及以上沿用系统行为。

通用面板可通过 `.panel_background(|| Some(page_bg()))` 将抓手区域和页面设置为同一底色，`page_bg` 返回当前主题对应的 Hsla 值。省略时使用主题背景，iOS 原生 Sheet 保留系统材质。

只需改变抓手区域时，使用 `.grabber_background(move || scrolled.get().then(|| color(theme().background)))`。省略或返回 `None` 时透出面板底色。Gallery 在 Android 和桌面的分区面板中按当前页主滚动区的 `offset.y > 0` 切换颜色。顶部时抓手和标题栏与页面同色，向下浏览时两者同步过渡到主题背景色，过渡时长为 150 毫秒。目录和详情分别记录状态，返回时恢复目录配色。iOS 原生 Sheet 忽略该属性。

让 NativeSheet 保持挂载，将可见性绑定到 `.open(open)`，在 `.on_open_change(move |next: &bool| open.set(*next))` 中更新状态。关闭时直接卸载外层面板会跳过退出动画。面板内容按需挂载，适合在打开时读取本次详情或创建取色草稿。

Android 系统返回键先到达弹窗。每个推入的页面在自身内容中挂载一个返回处理器，处理器随页面卸载。多层时优先处理最后挂载的页面，根页不挂载，返回会关闭面板。遮罩和允许的下滑仍直接关闭面板。其他平台忽略该处理器。

Android 14 及以上启用预测性返回时，NativeSheet 在所属弹窗注册手势回调。栈内有子页时，侧滑期间整张面板保持原位，确认后只退一页。根页和 Select 的共享底部面板以整张面板为单位下移、缩放和淡出，确认后从最后一帧继续关闭。多档面板的圆角、底色和回弹补色随内容一起移动，遮罩保持原位。取消手势或受控面板拒绝关闭时恢复原位。Android 13 及以下沿用原有返回处理。直接使用上游 `ui::sheet()` 的行为不变。

```rust
let pop = move || detail.set(false);
let page = nsh_base::nav_page()
    .key("detail")
    .on_dismiss(pop)
    .child(ui::sheet_page_back().on_back(pop))
    .child(text("详情"));
```

### 自定义 Stack Sheet 右上角

iOS 原生 `NativeSheet` 内嵌 `nav_stack()` 时，默认在导航页右上角自动提供关闭按钮（`.close_button(true)`），点击触发 `NativeSheetEvent::OpenChange(false)`：iOS 26 及以上显示跟随主题主色的 `xmark` 图标，iOS 26 以下显示跟随主题主色的文字按钮（默认「关闭」，可用 `.close_label(...)` 覆盖或做国际化）。当页面通过 `.header_right(...)` 或 `.header_right_items(...)` 定制了右上角按钮时，默认关闭按钮自动让位；不需要默认关闭按钮时也可传入 `.close_button(false)`。桌面端由页面 `.header(...)` 保留关闭入口。下面的按钮文字随主题主色变化，也可换成图标或其他 NSH 视图。

```rust
use nsh_components::{base, core::prelude::*, theme::theme, ui};

fn editor_page(save: impl Fn() + 'static) -> impl IntoElement {
    base::nav_page()
        .key("editor")
        .title("编辑")
        .header_right(
            ui::button()
                .variant(ui::ButtonVariant::Ghost)
                .on_press(move |_: &_| save())
                .child(text("保存").text_color(|| theme().primary)),
        )
        .child(text("编辑内容"))
}
```

### 普通导航页的右上角菜单

普通页面与 Stack Sheet 共用 `base::nav_page()`。iOS 和 Android 可以在 `.header_right(...)` 中放上面的按钮，也可以放 `ui::dropdown()`。iOS 若需要系统栏的省略号按钮和原生菜单，可同时设置 `.header_right_items(...)`，非空时 UIKit 优先使用它。桌面和 Web 通过 `.header(...)` 提供整条标题栏。

```rust
use nsh_components::{
    base, core::{element::{desktop::MenuItem, header::HeaderItem}, prelude::*}, ui,
};

fn detail_page(edit: impl Fn() + Copy + 'static) -> impl IntoElement {
    base::nav_page()
        .key("detail")
        .title("详情")
        .header_right(
            ui::dropdown()
                .label("更多")
                .native_trigger(true)
                .trigger_arrow(false)
                .items(vec![ui::DropdownItem::new("edit", "编辑")])
                .on_select(move |_: &SharedString| edit()),
        )
        .header_right_items(vec![
            HeaderItem::symbol("ellipsis")
                .label("更多")
                .menu([MenuItem::new("编辑").on_select(edit)]),
        ])
        .child(text("详情内容"))
}
```

Gallery 的 [example_pages](../src/gallery/mod.rs) 负责创建普通详情页。需要只在某个页面显示菜单时，在该处根据页面 key 设置这两个属性。单独调用 `gallery::page(key)` 返回页面内容，导航栏由外层页面提供。

完整示例见 [NativeSheet 的嵌套导航](../src/gallery/pages/native_sheet.rs)。

## Toast

在应用根视图挂载一次 `ui::toaster()`。打开 `ui::native_sheet()` 后，最上层面板通过 `ui::toaster_outlet()` 显示同一组提示。关闭面板后，尚未过期的提示回到上一层。面板内的代码直接调用 `show()`，无需重复挂载 Toaster。

```rust
use nsh_components::{core::prelude::*, ui};

fn example() -> impl IntoElement {
    view()
        .child(ui::button().child("刷新").on_press(|_: &_| {
            ui::toast("正在刷新").id("refresh").kind(ui::ToastKind::Loading).show();
            set_timeout(std::time::Duration::from_secs(1), || {
                ui::toast("刷新完成").id("refresh").kind(ui::ToastKind::Success).show();
            });
        }))
        .child(ui::toaster())
}
```

信息、成功、警告和错误图标分别使用主题的 `info`、`success`、`warning` 和 `destructive`。普通提示默认没有图标。加载圆环使用主题主色 `primary`，显示期间切换主色会同步更新。可用 `ui::toaster().render_icon(...)` 自定义图标。

移动端 Basic 与原生 Toast 共用[通知触感](controls.md#旧款-iphone-的触感)。成功、警告和错误在每次调用 `.show()` 时默认反馈一次，普通、信息和加载提示始终静默。同 ID 从加载更新为成功时仅在成功时反馈，重绘与关闭不会触发。可为本次提示关闭触感。

```rust
ui::toast("已保存").kind(ui::ToastKind::Success).haptics(false).show();
```

带 `.action(...)` 或 `.cancel(...)` 的限时提示默认显示倒计时条。它从满宽向文字起始边匀速缩短，默认时长 4 秒，按住时暂停。单条提示可用 `.timer(false)` 隐藏横条，仍按原定时间关闭。加载中、常驻提示和开启减少动态效果时不显示倒计时条。

iOS 和 Android 的底部提示支持左滑、右滑和下滑关闭。横向拖动达到 50 pt（Android 为 50 dp）或沿拖动方向快速甩动即可关闭，短距离慢拖后松手会回弹。横滑先沿水平方向移出屏幕，动画结束后再通知队列关闭。手势只关闭触摸的那一条，卡片上的操作按钮仍可点击。iOS 的 NativeSheet 会避让从提示卡片起手的拖动。

使用 `ui::toast()` 和 `ui::toaster()` 配对启用移动端横滑。`ui::ToastBuilder` 在各平台包装上游构建器，保留链式配置和 `ToastAnswer` 返回值。直接通过 `nsh_ui::toast()` 创建的提示不注册横滑，也不触发本库的通知触感。自定义 `.test_id(...)` 时应为每条提示使用唯一标识。桌面沿用上游手势。

使用相同的 ID 可以原位更新提示。`ui::dismiss_toast(Some("refresh"))` 关闭指定提示，`ui::dismiss_toast(None)` 关闭全部。更多用法见 [Toaster 示例](../src/gallery/pages/toaster.rs)。

## 原生 Toast

根视图在 `ui::toaster()` 旁挂载一次 `ui::native_toaster()`。Gallery 已挂载，可以在 Toaster 示例中切换原生和 Basic。移动端默认演示原生版。原有 `ui::toast()` 调用继续使用 Basic。

```rust
use nsh_components::{core::prelude::*, ui::{self, NativeToastKind}};

fn save() -> impl IntoElement {
    view()
        .child(ui::button().child("保存").on_press(|_: &_| {
            let task = ui::native_toast("正在保存").kind(NativeToastKind::Loading).show();
            set_timeout(std::time::Duration::from_secs(1), move || {
                task.replace(ui::native_toast("保存成功")
                    .subtitle("工作区配置已写入本地")
                    .icon_spacing(20)
                    .kind(NativeToastKind::Success));
            });
        }))
        .child(ui::toaster())
        .child(ui::native_toaster())
}
```

移动端每次 `.show()` 都会覆盖先前的短提示。每条消息从调用时起独立计时，默认 2 秒。例如先显示 8 秒的上传提示，1 秒后显示 2 秒的保存成功提示，成功提示结束时上传提示还剩约 5 秒。底层过期后不会重新出现。

- `handle.is_current()` 表示该消息在最上层。`handle.replace(next)` 仅替换当前顶层，原消息随即失效。被覆盖或已失效的句柄调用时返回 `None`。
- `handle.dismiss()` 关闭指定消息，包括被覆盖的消息。`ui::dismiss_native_toast()` 关闭最上层，`ui::dismiss_all_native_toasts()` 清空当前表面的原生提示。Basic 仍用 `ui::dismiss_toast(None)`。
- `Loading` 使用居中的系统进度控件和主题主色，不拦截下层操作。它默认持续到下一条消息、主动关闭或所属作用域销毁，被替换后不会再次出现。通过 `.duration(Duration::from_secs(3))` 可指定任意提示的时长。
- iOS 顶部胶囊可逐条上滑关闭，短拖后回弹。成功显示蓝色对勾，错误显示红色叉号，开启「减少动态效果」时跳过描边动画。普通、信息和警告仅显示文字。Android 使用一个不可触摸的 PopupWindow 显示最新有效提示和应用图标，不进入系统 Toast 队列。
- `.icon_spacing(20)` 设置单条短提示的图文间距，范围 0–64。iOS 默认为 16 pt，短文案居中时实际间距可能更大。Android 默认为 12 dp。无图标提示和加载提示忽略此项。
- 成功、警告、错误默认请求系统通知触感，`.haptics(false)` 可关闭。[旧款 iPhone](controls.md#旧款-iphone-的触感) 降级时，iOS 15 的 iPhone 6s Plus 对三种 Toast 均使用轻反馈，iPhone 6s 和初代 SE 保留原有力度。`native_toast_banner(options)` 跟随视图挂载。桌面回退到单条 Basic 提示。需要倒计时或撤销按钮时请用 `ui::toast()`。

## 验证

运行 `cargo test --locked --features gallery --test web_dialogs` 检查 Web 的背景点击、Esc、操作 ID、输入、连续请求、独立示例和嵌套 Sheet。

运行 `cargo test --features gallery --test dialogs`。无界面测试验证公开类型、取消和保存、危险操作、原生请求与答复、面板底色和回弹补色、提示图标的语义色、面板内的归属与关闭后的恢复、栈内返回和面板关闭。交叉编译不能确认原生显示效果、焦点恢复、键盘遮挡、系统手势交接或窗口切换。请分别记录实际设备和桌面后端结果。
