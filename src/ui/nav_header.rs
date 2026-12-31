//! 跨平台导航栏辅助适配（不依赖 `NativeList`，适用于任意 `nav_page`）：
//! - iOS 导航栏主题色与旧版图文对齐（`tint_header`）；
//! - iOS / Android 零布局跳动的原生导航栏透明度/位移隐显（`header_auto_hide`），保留系统默认返回按钮。

use nsh_core::prelude::*;

#[cfg(target_os = "ios")]
pub(crate) fn register_ios(components: &nsh_platform_ios::Components) {
    use objc2::{MainThreadMarker, rc::Retained};
    use objc2_ui_kit::UIView;
    use std::rc::Rc;

    unsafe extern "C" {
        fn NSHNavHeaderAnchor() -> *mut UIView;
        fn NSHNavHeaderAnchorUpdate(view: &UIView, rgba: u32);
        fn NSHNavHeaderAnchorDetach(view: &UIView);

        fn NSHNavHeaderVisibilityAnchor() -> *mut UIView;
        fn NSHNavHeaderVisibilityUpdate(view: &UIView, hidden: bool);
        fn NSHNavHeaderVisibilityDetach(view: &UIView);
    }

    struct Anchor(Retained<UIView>);

    impl Drop for Anchor {
        fn drop(&mut self) {
            unsafe { NSHNavHeaderAnchorDetach(&self.0) }
        }
    }

    impl nsh_platform_ios::NativeComponent for Anchor {
        fn view(&self) -> &UIView {
            &self.0
        }

        fn set_prop(&mut self, name: &str, value: Option<&nsh_core::JsonValue>) {
            if name == "color"
                && let Some(rgba) = value.and_then(nsh_core::JsonValue::as_u64)
            {
                unsafe { NSHNavHeaderAnchorUpdate(&self.0, rgba as u32) }
            }
        }
    }

    struct VisibilityAnchor(Retained<UIView>);

    impl Drop for VisibilityAnchor {
        fn drop(&mut self) {
            unsafe { NSHNavHeaderVisibilityDetach(&self.0) }
        }
    }

    impl nsh_platform_ios::NativeComponent for VisibilityAnchor {
        fn view(&self) -> &UIView {
            &self.0
        }

        fn set_prop(&mut self, name: &str, value: Option<&nsh_core::JsonValue>) {
            if name == "hidden"
                && let Some(hidden) = value.and_then(nsh_core::JsonValue::as_bool)
            {
                unsafe { NSHNavHeaderVisibilityUpdate(&self.0, hidden) }
            }
        }
    }

    components.register(
        "nsh-components/nav-header-tint",
        Rc::new(|_| {
            MainThreadMarker::new().expect("UIKit 主线程");
            let view =
                unsafe { Retained::from_raw(NSHNavHeaderAnchor()) }.expect("创建导航栏着色锚点");
            Box::new(Anchor(view))
        }),
    );

    components.register(
        "nsh-components/nav-header-visibility",
        Rc::new(|_| {
            MainThreadMarker::new().expect("UIKit 主线程");
            let view = unsafe { Retained::from_raw(NSHNavHeaderVisibilityAnchor()) }
                .expect("创建导航栏隐显锚点");
            Box::new(VisibilityAnchor(view))
        }),
    );
}

#[cfg(target_os = "android")]
pub(crate) fn register_android(components: &nsh::Components) {
    use nsh::{
        NativeComponent,
        jni::{
            JNIEnv,
            errors::Result,
            objects::{
                GlobalRef, JObject,
                JValueGen::{Float, Int, Long, Object},
            },
        },
    };
    use nsh_core::JsonValue;
    use std::rc::Rc;

    fn find_toolbar<'a>(env: &mut JNIEnv<'a>, anchor: &JObject<'_>) -> Result<Option<JObject<'a>>> {
        let mut current = env
            .call_method(anchor, "getParent", "()Landroid/view/ViewParent;", &[])?
            .l()?;
        for _ in 0..12 {
            if current.is_null() {
                return Ok(None);
            }
            if env.is_instance_of(&current, "android/view/ViewGroup")? {
                let count = env
                    .call_method(&current, "getChildCount", "()I", &[])?
                    .i()?;
                for idx in 0..count {
                    let child = env
                        .call_method(
                            &current,
                            "getChildAt",
                            "(I)Landroid/view/View;",
                            &[Int(idx)],
                        )?
                        .l()?;
                    if !child.is_null() && env.is_instance_of(&child, "android/widget/Toolbar")? {
                        return Ok(Some(child));
                    }
                }
            }
            current = env
                .call_method(&current, "getParent", "()Landroid/view/ViewParent;", &[])?
                .l()?;
        }
        Ok(None)
    }

    fn apply_toolbar(
        env: &mut JNIEnv<'_>,
        toolbar: &JObject<'_>,
        hidden: bool,
        animated: bool,
    ) -> Result<()> {
        let height = env.call_method(toolbar, "getHeight", "()I", &[])?.i()?;
        let target_alpha: f32 = if hidden { 0.0 } else { 1.0 };
        let target_ty: f32 = if hidden {
            -(if height > 0 { height as f32 } else { 200.0 })
        } else {
            0.0
        };
        let anim = env
            .call_method(
                toolbar,
                "animate",
                "()Landroid/view/ViewPropertyAnimator;",
                &[],
            )?
            .l()?;
        env.call_method(&anim, "cancel", "()V", &[])?;
        if animated {
            env.call_method(
                &anim,
                "alpha",
                "(F)Landroid/view/ViewPropertyAnimator;",
                &[Float(target_alpha)],
            )?;
            env.call_method(
                &anim,
                "translationY",
                "(F)Landroid/view/ViewPropertyAnimator;",
                &[Float(target_ty)],
            )?;
            env.call_method(
                &anim,
                "setDuration",
                "(J)Landroid/view/ViewPropertyAnimator;",
                &[Long(200)],
            )?;
            env.call_method(&anim, "start", "()V", &[])?;
        } else {
            env.call_method(toolbar, "setAlpha", "(F)V", &[Float(target_alpha)])?;
            env.call_method(toolbar, "setTranslationY", "(F)V", &[Float(target_ty)])?;
        }
        Ok(())
    }

    struct AndroidHeaderVisibility {
        root: GlobalRef,
        hidden: bool,
    }

    impl AndroidHeaderVisibility {
        fn apply(&self, env: &mut JNIEnv<'_>, animated: bool) -> Result<()> {
            if let Some(toolbar) = find_toolbar(env, self.root.as_obj())? {
                apply_toolbar(env, &toolbar, self.hidden, animated)?;
            }
            Ok(())
        }
    }

    impl NativeComponent for AndroidHeaderVisibility {
        fn view(&self) -> &GlobalRef {
            &self.root
        }

        fn set_prop(&mut self, env: &mut JNIEnv<'_>, name: &str, value: Option<&JsonValue>) {
            if name == "hidden"
                && let Some(hidden) = value.and_then(JsonValue::as_bool)
                && self.hidden != hidden
            {
                self.hidden = hidden;
                if self.apply(env, true).is_err() {
                    let _ = env.exception_clear();
                }
            }
        }

        fn destroy(&mut self, env: &mut JNIEnv<'_>) {
            self.hidden = false;
            if self.apply(env, false).is_err() {
                let _ = env.exception_clear();
            }
        }
    }

    components.register(
        "nsh-components/nav-header-visibility",
        Rc::new(|ctx| {
            let root = ctx
                .with_env(|env| {
                    let view = env.new_object(
                        "android/view/View",
                        "(Landroid/content/Context;)V",
                        &[Object(ctx.android_context().as_obj())],
                    )?;
                    env.new_global_ref(view)
                })
                .expect("创建 Android 导航栏隐显锚点");
            Box::new(AndroidHeaderVisibility {
                root,
                hidden: false,
            })
        }),
    );
}

/// 零尺寸导航栏着色锚点：在 iOS 26+ 自动同步所属导航页的返回按钮与左右导航项主题色，
/// 并在 iOS 26 以下校准图文导航项的左内边距；其他平台为空操作。
pub fn nav_header_tint() -> AnyElement {
    #[cfg(target_os = "ios")]
    {
        native("nsh-components/nav-header-tint")
            .absolute()
            .size(px(0.))
            .prop("color", || {
                nsh_core::JsonValue::from(
                    nsh_core::Color::from(nsh_core::element::color(crate::theme::theme().primary))
                        .0,
                )
            })
            .into_element()
    }
    #[cfg(not(target_os = "ios"))]
    {
        view().hidden().into_element()
    }
}

/// 零尺寸导航栏隐显锚点：在 iOS / Android 上仅通过透明度（及 Android 上移）平滑隐藏原生导航栏，
/// 不修改 `header_visible` 布局占位，避免滚动视图高度与 `contentInset` 跳动；其他平台为空操作。
pub fn nav_header_hidden(hidden: impl IntoReactive<bool>) -> AnyElement {
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        native("nsh-components/nav-header-visibility")
            .absolute()
            .size(px(0.))
            .prop(
                "hidden",
                hidden.into_reactive().map(nsh_core::JsonValue::from),
            )
            .into_element()
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = hidden;
        view().hidden().into_element()
    }
}

/// 悬浮导航栏半透明底色（iOS 26 以下与 Android 使用，避免透明导航栏与下方滚动内容重叠影响可读性）。
fn floating_pill_bg() -> Hsla {
    nsh_core::element::color(AdaptiveColor::new(rgb(0xffffff), rgb(0x1c1c1e))).opacity(0.86)
}

/// 悬浮导航栏圆形图标按钮（常用于透明/滚动隐藏顶栏中的返回或操作按钮）：
/// iOS 26+ 使用可交互液态玻璃，iOS 26 以下与 Android 使用半透明圆底卡片。
pub fn nav_header_pill_button(
    icon: nsh_ui::IconName,
    label: impl Into<SharedString>,
    on_press: impl Fn() + 'static,
) -> AnyElement {
    let label = label.into();
    let surface = if crate::ui::ios_glass_available() {
        crate::ui::glass_effect(crate::ui::GlassEffect::Regular, true).rounded_full()
    } else {
        view()
            .rounded_full()
            .bg(floating_pill_bg)
            .border_1()
            .border_color(|| crate::theme::theme().border.opacity(0.55))
    };
    surface
        .size(px(38.))
        .items_center()
        .justify_center()
        .child(
            crate::ui::button()
                .variant(crate::ui::ButtonVariant::Ghost)
                .icon_only(true)
                .w_full()
                .h_full()
                .rounded_full()
                .accessibility_label(label)
                .on_press(move |_: &_| on_press())
                .child(
                    nsh_ui::icon()
                        .name(icon)
                        .w(px(22.))
                        .h(px(22.))
                        .text_color(|| crate::theme::theme().primary),
                ),
        )
        .into_element()
}

/// 悬浮导航栏居中标题胶囊：iOS 26+ 使用可交互液态玻璃（带按压交互反馈），
/// iOS 26 以下与 Android 使用半透明圆角胶囊。
pub fn nav_header_title_pill(title: impl Into<SharedString>) -> AnyElement {
    let title = title.into();
    let surface = if crate::ui::ios_glass_available() {
        crate::ui::glass_effect(crate::ui::GlassEffect::Regular, true)
            .rounded_full()
            .h(px(40.))
            .px(px(16.))
    } else {
        view()
            .rounded_full()
            .h(px(36.))
            .px(px(16.))
            .bg(floating_pill_bg)
            .border_1()
            .border_color(|| crate::theme::theme().border.opacity(0.55))
    };
    surface
        .items_center()
        .justify_center()
        .child(
            text(title)
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(|| crate::theme::theme().foreground),
        )
        .into_element()
}

/// `NavPage` 导航栏辅助扩展。
pub trait NavPageExt {
    /// iOS 26+ 自动将所属导航页的返回按钮及左右导航项同步为当前 `theme().primary`，
    /// 并在 iOS 26 以下对齐左侧图文按钮；其他平台保持原样。
    fn tint_header(self) -> Self;

    /// 滚动自动隐藏原生导航栏（需配合 `header_transparent(true)` 使用）：
    /// 在 iOS / Android 上平滑隐藏原生导航栏而不改变滚动容器布局与安全区留白。
    fn header_auto_hide(self, hidden: impl IntoReactive<bool>) -> Self;

    /// 为透明/可滚动隐藏的顶栏适配返回按钮：
    /// - iOS 26+：保留系统原生液态玻璃返回按钮（无需自定义）；
    /// - iOS 26 以下与 Android：替换为带半透明圆底的悬浮返回按钮，避免在任意滚动位置显隐时与内容重合；
    /// - 桌面端与 Web：保持共享标题栏不变。
    fn floating_back_on_legacy(self, on_back: impl Fn() + 'static) -> Self;
}

impl NavPageExt for nsh_core::element::NavPage {
    fn tint_header(self) -> Self {
        #[cfg(target_os = "ios")]
        {
            self.child(nav_header_tint())
        }
        #[cfg(not(target_os = "ios"))]
        {
            self
        }
    }

    fn header_auto_hide(self, hidden: impl IntoReactive<bool>) -> Self {
        #[cfg(any(target_os = "ios", target_os = "android"))]
        {
            self.child(nav_header_hidden(hidden))
        }
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        {
            let _ = hidden;
            self
        }
    }

    fn floating_back_on_legacy(self, on_back: impl Fn() + 'static) -> Self {
        let os = nsh_core::element::os();
        let needs_pill = (os == nsh_core::platform::Os::Ios && !crate::ui::ios_glass_available())
            || os == nsh_core::platform::Os::Android;
        if needs_pill {
            let btn = nav_header_pill_button(nsh_ui::IconName::ChevronLeft, "返回", on_back);
            self.header_back_visible(false).header_left(
                view()
                    .when(os == nsh_core::platform::Os::Android, |v| v.pl(px(10.)))
                    .child(btn),
            )
        } else {
            self
        }
    }
}
