use super::DeviceInfo;

pub fn get_device_info() -> Result<DeviceInfo, String> {
    #[cfg(target_os = "macos")]
    {
        use objc2::runtime::AnyObject;
        use objc2::{class, msg_send};
        use std::ffi::CStr;

        let (device_name, os_version) = objc2::rc::autoreleasepool(|_| unsafe {
            let info: *mut AnyObject = msg_send![class!(NSProcessInfo), processInfo];
            if info.is_null() {
                return (hostname_fallback(), "macOS".to_string());
            }
            let host: *mut AnyObject = msg_send![info, hostName];
            let ver: *mut AnyObject = msg_send![info, operatingSystemVersionString];
            (
                crate::apple_util::nsstring_to_string(host),
                crate::apple_util::nsstring_to_string(ver),
            )
        });

        let model = unsafe {
            let mut info: libc::utsname = std::mem::zeroed();
            if libc::uname(&mut info) == 0 {
                CStr::from_ptr(info.machine.as_ptr())
                    .to_string_lossy()
                    .into_owned()
            } else {
                std::env::consts::ARCH.to_string()
            }
        };

        Ok(DeviceInfo {
            model,
            manufacturer: "Apple".to_string(),
            os_version,
            device_name,
            is_physical_device: true,
        })
    }
    #[cfg(not(target_os = "macos"))]
    {
        Ok(DeviceInfo {
            model: std::env::consts::ARCH.to_string(),
            manufacturer: std::env::consts::OS.to_string(),
            os_version: std::env::consts::OS.to_string(),
            device_name: hostname_fallback(),
            is_physical_device: true,
        })
    }
}

fn hostname_fallback() -> String {
    std::env::var("HOSTNAME")
        .or_else(|_| std::env::var("COMPUTERNAME"))
        .unwrap_or_else(|_| std::env::consts::OS.to_string())
}
