//! iOS 导航栏主题色与旧版图文对齐适配（不依赖 `NativeList`，适用于任意 `nav_page`）。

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

    components.register(
        "nsh-components/nav-header-tint",
        Rc::new(|_| {
            MainThreadMarker::new().expect("UIKit 主线程");
            let view =
                unsafe { Retained::from_raw(NSHNavHeaderAnchor()) }.expect("创建导航栏着色锚点");
            Box::new(Anchor(view))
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

/// `NavPage` 导航栏辅助扩展。
pub trait NavPageExt {
    /// iOS 26+ 自动将所属导航页的返回按钮及左右导航项同步为当前 `theme().primary`，
    /// 并在 iOS 26 以下对齐左侧图文按钮；其他平台保持原样。
    fn tint_header(self) -> Self;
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
}
