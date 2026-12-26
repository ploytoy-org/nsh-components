//! AppKit 视图由 NSH 所属窗口挂载，共用移动端的受控属性与事件协议。
use block2::{DynBlock, RcBlock};
use nsh_core::JsonValue;
use nsh_platform_macos::{
    Components, NativeComponent,
    objc2::{MainThreadMarker, rc::Retained},
    objc2_app_kit::NSView,
    objc2_foundation::NSString,
};
use std::{
    rc::Rc,
    sync::atomic::{AtomicBool, Ordering},
};

static REGISTERED: AtomicBool = AtomicBool::new(false);

pub(super) fn registered() -> bool {
    REGISTERED.load(Ordering::Acquire)
}

unsafe extern "C" {
    fn nsh_appkit_create(
        kind: &NSString,
        emit: &DynBlock<dyn Fn(*const NSString, *const NSString)>,
    ) -> *mut NSView;
    fn nsh_appkit_set(view: &NSView, name: &NSString, json: &NSString);
    fn nsh_appkit_open(view: &NSView);
    fn nsh_appkit_detach(view: &NSView);
}

struct Control(Retained<NSView>);
impl NativeComponent for Control {
    fn view(&self) -> Retained<NSView> {
        self.0.clone()
    }
    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        let json = value.unwrap_or(&JsonValue::Null).to_string();
        unsafe {
            nsh_appkit_set(
                &self.0,
                &NSString::from_str(name),
                &NSString::from_str(&json),
            )
        }
    }
    fn command(&mut self, name: &str, _: &JsonValue) {
        if name == "open" {
            unsafe { nsh_appkit_open(&self.0) }
        }
    }
}

impl Drop for Control {
    fn drop(&mut self) {
        unsafe { nsh_appkit_detach(&self.0) }
    }
}

pub(crate) fn register(c: &Components) {
    for kind in ["button", "switch", "slider", "select"] {
        c.register(
            &format!("nsh-components/{kind}"),
            Rc::new(move |ctx| {
                MainThreadMarker::new().expect("AppKit 主线程");
                let emit = RcBlock::new(move |name: *const NSString, json: *const NSString| {
                    // 两个字符串仅在同步回调期间由 AppKit 持有。
                    let (name, json) = unsafe { (&*name, &*json) };
                    if let Ok(value) = serde_json::from_str(&json.to_string()) {
                        ctx.emit(&name.to_string(), value);
                    }
                });
                let view = unsafe {
                    Retained::from_raw(nsh_appkit_create(&NSString::from_str(kind), &emit))
                };
                Box::new(Control(view.expect("AppKit 控件")))
            }),
        );
    }
    REGISTERED.store(true, Ordering::Release);
}
