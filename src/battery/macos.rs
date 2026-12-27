use super::BatteryState;
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};
use std::ffi::c_void;

type CFTypeRef = *const c_void;
type CFArrayRef = *const c_void;
type CFDictionaryRef = *const c_void;
type CFStringRef = *const c_void;
type CFNumberRef = *const c_void;
type CFIndex = isize;

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IOPSCopyPowerSourcesInfo() -> CFTypeRef;
    fn IOPSCopyPowerSourcesList(blob: CFTypeRef) -> CFArrayRef;
    fn IOPSGetPowerSourceDescription(blob: CFTypeRef, ps: CFTypeRef) -> CFDictionaryRef;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFArrayGetCount(array: CFArrayRef) -> CFIndex;
    fn CFArrayGetValueAtIndex(array: CFArrayRef, idx: CFIndex) -> CFTypeRef;
    fn CFDictionaryGetValue(dict: CFDictionaryRef, key: CFTypeRef) -> CFTypeRef;
    fn CFNumberGetValue(number: CFNumberRef, the_type: CFIndex, value_ptr: *mut c_void) -> bool;
    fn CFBooleanGetValue(boolean: CFTypeRef) -> bool;
    fn CFStringGetCStringPtr(string: CFStringRef, encoding: u32) -> *const std::ffi::c_char;
    fn CFRelease(cf: CFTypeRef);
}

const K_CF_NUMBER_SINT32_TYPE: CFIndex = 3;
const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

unsafe fn read_power_source() -> Option<(i32, BatteryState)> {
    objc2::rc::autoreleasepool(|_| {
        let info = IOPSCopyPowerSourcesInfo();
        if info.is_null() {
            return None;
        }
        let list = IOPSCopyPowerSourcesList(info);
        if list.is_null() {
            CFRelease(info);
            return None;
        }
        let count = CFArrayGetCount(list);
        let mut out = None;
        if count > 0 {
            let ps = CFArrayGetValueAtIndex(list, 0);
            let desc = IOPSGetPowerSourceDescription(info, ps);
            if !desc.is_null() {
                let k_cap = crate::apple_util::nsstring("Current Capacity") as CFTypeRef;
                let k_max = crate::apple_util::nsstring("Max Capacity") as CFTypeRef;
                let k_charging = crate::apple_util::nsstring("Is Charging") as CFTypeRef;
                let k_charged = crate::apple_util::nsstring("Is Charged") as CFTypeRef;
                let k_source = crate::apple_util::nsstring("Power Source State") as CFTypeRef;

                let mut cur: i32 = 0;
                let mut max: i32 = 100;
                let cap_ref = CFDictionaryGetValue(desc, k_cap);
                let max_ref = CFDictionaryGetValue(desc, k_max);
                let has_cap =
                    !cap_ref.is_null() && CFNumberGetValue(cap_ref, K_CF_NUMBER_SINT32_TYPE, (&mut cur as *mut i32).cast());
                if !max_ref.is_null() {
                    let _ = CFNumberGetValue(max_ref, K_CF_NUMBER_SINT32_TYPE, (&mut max as *mut i32).cast());
                }
                let level = if has_cap && max > 0 {
                    ((cur as i64 * 100) / max as i64).clamp(0, 100) as i32
                } else {
                    -1
                };

                let is_charging_ref = CFDictionaryGetValue(desc, k_charging);
                let is_charged_ref = CFDictionaryGetValue(desc, k_charged);
                let source_ref = CFDictionaryGetValue(desc, k_source);

                let state = if !is_charged_ref.is_null() && CFBooleanGetValue(is_charged_ref) {
                    BatteryState::Full
                } else if !is_charging_ref.is_null() && CFBooleanGetValue(is_charging_ref) {
                    BatteryState::Charging
                } else if !source_ref.is_null() {
                    let cptr = CFStringGetCStringPtr(source_ref, K_CF_STRING_ENCODING_UTF8);
                    let src = if cptr.is_null() {
                        crate::apple_util::nsstring_to_string(source_ref as *mut AnyObject)
                    } else {
                        std::ffi::CStr::from_ptr(cptr).to_string_lossy().into_owned()
                    };
                    if src == "Battery Power" {
                        BatteryState::Discharging
                    } else if src == "AC Power" {
                        BatteryState::Full
                    } else {
                        BatteryState::Unknown
                    }
                } else {
                    BatteryState::Unknown
                };
                out = Some((level, state));
            }
        }
        CFRelease(list);
        CFRelease(info);
        out
    })
}

pub fn battery_level() -> i32 {
    unsafe { read_power_source().map(|(lvl, _)| lvl).unwrap_or(-1) }
}

pub fn battery_state() -> BatteryState {
    unsafe {
        read_power_source()
            .map(|(_, st)| st)
            .unwrap_or(BatteryState::Unknown)
    }
}

pub fn is_battery_save_mode() -> bool {
    objc2::rc::autoreleasepool(|_| unsafe {
        let info: *mut AnyObject = msg_send![class!(NSProcessInfo), processInfo];
        if info.is_null() {
            return false;
        }
        msg_send![info, isLowPowerModeEnabled]
    })
}
