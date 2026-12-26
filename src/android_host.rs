//! Android JNI host bridge for `gpui-plugins`.
//!
//! Host runtimes (such as `gpui-mobile`) call [`register_host`] during
//! platform/activity initialization. When not explicitly registered, lookups
//! fall back to `ndk_context::android_context()`.

#![allow(unsafe_code)]

use std::ffi::c_void;
use std::sync::RwLock;

use jni::objects::{JClass, JObject, JString, JValue};
use jni::JavaVM;

#[derive(Clone, Copy)]
struct HostHooks {
    java_vm: fn() -> *mut c_void,
    activity: fn() -> *mut c_void,
}

static HOST_HOOKS: RwLock<Option<HostHooks>> = RwLock::new(None);

/// Register host callbacks that supply the active `JavaVM*` and global `Activity` jobject.
pub fn register_host(java_vm: fn() -> *mut c_void, activity: fn() -> *mut c_void) {
    if let Ok(mut guard) = HOST_HOOKS.write() {
        *guard = Some(HostHooks { java_vm, activity });
    }
}

/// Return the raw `JavaVM*` pointer supplied by the host or `ndk_context`.
pub fn java_vm() -> *mut c_void {
    if let Ok(guard) = HOST_HOOKS.read() {
        if let Some(hooks) = *guard {
            let ptr = (hooks.java_vm)();
            if !ptr.is_null() {
                return ptr;
            }
        }
    }
    ndk_context::android_context().vm()
}

/// Return the raw global `Activity` `jobject` pointer supplied by the host or `ndk_context`.
pub fn activity_as_ptr() -> *mut c_void {
    if let Ok(guard) = HOST_HOOKS.read() {
        if let Some(hooks) = *guard {
            let ptr = (hooks.activity)();
            if !ptr.is_null() {
                return ptr;
            }
        }
    }
    ndk_context::android_context().context()
}

fn java_vm_safe() -> Result<JavaVM, String> {
    let raw = java_vm();
    if raw.is_null() {
        return Err("JavaVM not available".to_string());
    }
    Ok(unsafe { JavaVM::from_raw(raw as *mut jni::sys::JavaVM) })
}

/// Attach the current thread if needed and run `f` with a live `jni::Env`.
pub fn with_env<T>(f: impl FnOnce(&mut jni::Env) -> Result<T, String>) -> Result<T, String> {
    let vm = java_vm_safe()?;
    let mut result: Option<Result<T, String>> = None;
    vm.attach_current_thread(|env: &mut jni::Env| -> Result<(), jni::errors::Error> {
        result = Some(f(env));
        Ok(())
    })
    .map_err(|e: jni::errors::Error| e.to_string())?;
    result.unwrap()
}

/// Convenience alias for [`with_env`].
#[inline]
pub fn obtain_env<T>(f: impl FnOnce(&mut jni::Env) -> Result<T, String>) -> Result<T, String> {
    with_env(f)
}

/// Return a local reference to the active Android `Activity`.
pub fn activity<'local>(env: &mut jni::Env<'local>) -> Result<JObject<'local>, String> {
    let raw = activity_as_ptr();
    if raw.is_null() {
        return Err("Activity not available".to_string());
    }
    let object = unsafe { JObject::from_raw(env, raw as jni::sys::jobject) };
    env.new_local_ref(&object).map_err(|e| e.to_string())
}

/// Convert a Java `String` (`JObject`) to a Rust `String`.
pub fn get_string(env: &mut jni::Env<'_>, obj: &JObject<'_>) -> String {
    if obj.is_null() {
        return String::new();
    }
    let jstr = unsafe { JString::from_raw(env, obj.as_raw()) };
    jstr.to_string()
}

/// Extension trait for converting `jni::errors::Result<T>` into `Result<T, String>`.
pub(crate) trait JniExt<T> {
    fn e(self) -> Result<T, String>;
}

impl<T> JniExt<T> for jni::errors::Result<T> {
    fn e(self) -> Result<T, String> {
        self.map_err(|e| e.to_string())
    }
}

/// Load an application class using the Activity's classloader.
pub fn find_app_class<'local>(
    env: &mut jni::Env<'local>,
    class_name: &str,
) -> Result<JClass<'local>, String> {
    let act = activity(env)?;
    let class_loader = env
        .call_method(
            &act,
            jni::jni_str!("getClassLoader"),
            jni::jni_sig!("()Ljava/lang/ClassLoader;"),
            &[],
        )
        .and_then(|v| v.l())
        .map_err(|e| {
            env.exception_clear();
            let msg = format!("getClassLoader failed: {e}");
            log::error!("find_app_class({class_name}): {msg}");
            msg
        })?;

    let jname = env.new_string(class_name).e()?;
    let loaded = env
        .call_method(
            &class_loader,
            jni::jni_str!("loadClass"),
            jni::jni_sig!("(Ljava/lang/String;)Ljava/lang/Class;"),
            &[JValue::Object(&jname)],
        )
        .and_then(|v| v.l())
        .map_err(|e| {
            env.exception_clear();
            let msg = format!("loadClass({class_name}) failed: {e}");
            log::error!("find_app_class({class_name}): {msg}");
            msg
        })?;
    Ok(unsafe { JClass::from_raw(env, loaded.as_raw()) })
}
