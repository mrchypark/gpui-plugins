//! Shared Apple (iOS / macOS) Objective-C and GCD helpers.

use std::ffi::c_void;

use objc2::runtime::AnyObject;
use objc2::{class, msg_send};

#[cfg(target_os = "ios")]
use core_graphics::geometry::{CGPoint, CGRect, CGSize};
#[cfg(target_os = "ios")]
use objc2::encode::{Encode, Encoding, RefEncode};

extern "C" {
    static _dispatch_main_q: c_void;
    #[allow(dead_code)]
    pub fn dispatch_async_f(
        queue: *mut c_void,
        context: *mut c_void,
        work: extern "C" fn(*mut c_void),
    );
    fn dispatch_sync_f(
        queue: *mut c_void,
        context: *mut c_void,
        work: unsafe extern "C" fn(*mut c_void),
    );
}

#[allow(dead_code)]
#[inline]
pub fn dispatch_get_main_queue() -> *mut c_void {
    unsafe { &_dispatch_main_q as *const c_void as *mut c_void }
}

/// Create an autoreleased `NSString` from a Rust `&str`.
///
/// # Safety
/// Must be called from a thread with an active autorelease pool.
#[allow(dead_code)]
pub unsafe fn nsstring(s: &str) -> *mut AnyObject {
    let ns: *mut AnyObject = msg_send![class!(NSString), alloc];
    let ns: *mut AnyObject = msg_send![ns,
        initWithBytes: s.as_ptr() as *const c_void,
        length: s.len(),
        encoding: 4u64 // NSUTF8StringEncoding
    ];
    msg_send![ns, autorelease]
}

#[allow(dead_code)]
pub unsafe fn nsstring_to_string(ns: *mut AnyObject) -> String {
    if ns.is_null() {
        return String::new();
    }
    let utf8: *const std::ffi::c_char = msg_send![ns, UTF8String];
    if utf8.is_null() {
        return String::new();
    }
    std::ffi::CStr::from_ptr(utf8)
        .to_string_lossy()
        .into_owned()
}

/// Execute `action` synchronously on the Apple main thread.
#[allow(dead_code)]
pub fn on_main<R: Send, F: FnOnce() -> R + Send>(action: F) -> R {
    unsafe extern "C" fn invoke<F: FnOnce() -> R, R>(context: *mut c_void) {
        let state = &mut *(context as *mut (Option<F>, Option<std::thread::Result<R>>));
        state.1 = Some(std::panic::catch_unwind(std::panic::AssertUnwindSafe(
            state.0.take().unwrap(),
        )));
    }
    let main: bool = unsafe { msg_send![class!(NSThread), isMainThread] };
    if main {
        return action();
    }
    let mut state: (Option<F>, Option<std::thread::Result<R>>) = (Some(action), None);
    unsafe {
        dispatch_sync_f(
            dispatch_get_main_queue(),
            &mut state as *mut _ as *mut c_void,
            invoke::<F, R>,
        );
    }
    match state.1.expect("main-thread action did not run") {
        Ok(value) => value,
        Err(payload) => std::panic::resume_unwind(payload),
    }
}

/// objc2-encodable mirror of `core_graphics::geometry::CGRect`.
#[cfg(target_os = "ios")]
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ObjcCGRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[cfg(target_os = "ios")]
unsafe impl Encode for ObjcCGRect {
    const ENCODING: Encoding = Encoding::Struct(
        "CGRect",
        &[
            Encoding::Struct("CGPoint", &[Encoding::Double, Encoding::Double]),
            Encoding::Struct("CGSize", &[Encoding::Double, Encoding::Double]),
        ],
    );
}

#[cfg(target_os = "ios")]
unsafe impl RefEncode for ObjcCGRect {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Self::ENCODING);
}

#[cfg(target_os = "ios")]
impl ObjcCGRect {
    #[allow(dead_code)]
    pub fn from_cg(r: CGRect) -> Self {
        Self {
            x: r.origin.x,
            y: r.origin.y,
            width: r.size.width,
            height: r.size.height,
        }
    }

    #[allow(dead_code)]
    pub fn to_cg(self) -> CGRect {
        CGRect {
            origin: CGPoint {
                x: self.x,
                y: self.y,
            },
            size: CGSize {
                width: self.width,
                height: self.height,
            },
        }
    }

    #[allow(dead_code)]
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}
