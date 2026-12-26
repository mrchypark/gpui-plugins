use super::{Permission, PermissionStatus, ServiceStatus};
use crate::apple_util::nsstring;
use objc2::runtime::{AnyObject, Bool};
use objc2::{class, msg_send};
use std::sync::mpsc;

pub fn check_permission(permission: Permission) -> Result<PermissionStatus, String> {
    objc2::rc::autoreleasepool(|_| unsafe {
        match permission {
            Permission::Camera => Ok(check_av("vide")),
            Permission::Microphone => Ok(check_av("soun")),
            Permission::Contacts => {
                let status: i64 =
                    msg_send![class!(CNContactStore), authorizationStatusForEntityType: 0u64];
                Ok(map_cn_status(status))
            }
            Permission::Calendar => {
                let status: i64 =
                    msg_send![class!(EKEventStore), authorizationStatusForEntityType: 0u64];
                Ok(map_ek_status(status))
            }
            Permission::Reminders => {
                let status: i64 =
                    msg_send![class!(EKEventStore), authorizationStatusForEntityType: 1u64];
                Ok(map_ek_status(status))
            }
            Permission::LocationWhenInUse | Permission::LocationAlways => {
                let status: i32 = msg_send![class!(CLLocationManager), authorizationStatus];
                Ok(map_cl_status(status))
            }
            _ => Err(format!(
                "Permission {permission:?} is not supported on macOS"
            )),
        }
    })
}

pub fn request_permission(permission: Permission) -> Result<PermissionStatus, String> {
    let current = check_permission(permission)?;
    if current != PermissionStatus::Denied {
        return Ok(current);
    }
    objc2::rc::autoreleasepool(|_| unsafe {
        match permission {
            Permission::Camera => request_av("vide"),
            Permission::Microphone => request_av("soun"),
            Permission::Contacts => request_contacts(),
            Permission::Calendar => request_event(0),
            Permission::Reminders => request_event(1),
            _ => Ok(current),
        }
    })
}

pub fn request_permissions(
    permissions: &[Permission],
) -> Result<Vec<(Permission, PermissionStatus)>, String> {
    let mut out = Vec::with_capacity(permissions.len());
    for &p in permissions {
        out.push((p, request_permission(p)?));
    }
    Ok(out)
}

pub fn service_status(permission: Permission) -> Result<ServiceStatus, String> {
    match permission {
        Permission::LocationWhenInUse | Permission::LocationAlways => {
            let enabled: bool =
                unsafe { msg_send![class!(CLLocationManager), locationServicesEnabled] };
            Ok(if enabled {
                ServiceStatus::Enabled
            } else {
                ServiceStatus::Disabled
            })
        }
        _ => Ok(ServiceStatus::NotApplicable),
    }
}

pub fn open_app_settings() -> Result<bool, String> {
    let status = std::process::Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy")
        .status()
        .map_err(|e| e.to_string())?;
    Ok(status.success())
}

unsafe fn check_av(media_type: &str) -> PermissionStatus {
    let ns_media = nsstring(media_type);
    let status: i64 = msg_send![class!(AVCaptureDevice), authorizationStatusForMediaType: ns_media];
    match status {
        3 => PermissionStatus::Granted,
        1 => PermissionStatus::Restricted,
        2 => PermissionStatus::PermanentlyDenied,
        _ => PermissionStatus::Denied,
    }
}

unsafe fn request_av(media_type: &str) -> Result<PermissionStatus, String> {
    let (tx, rx) = mpsc::channel();
    let block = block2::RcBlock::new(move |granted: Bool| {
        let _ = tx.send(granted.as_bool());
    });
    let ns_media = nsstring(media_type);
    let _: () = msg_send![
        class!(AVCaptureDevice),
        requestAccessForMediaType: ns_media,
        completionHandler: &*block
    ];
    let granted = rx
        .recv_timeout(std::time::Duration::from_secs(120))
        .map_err(|_| "Permission request timed out".to_string())?;
    Ok(if granted {
        PermissionStatus::Granted
    } else {
        PermissionStatus::PermanentlyDenied
    })
}

unsafe fn request_contacts() -> Result<PermissionStatus, String> {
    let store: *mut AnyObject = msg_send![class!(CNContactStore), alloc];
    let store: *mut AnyObject = msg_send![store, init];
    if store.is_null() {
        return Err("Failed to create CNContactStore".into());
    }
    let (tx, rx) = mpsc::channel();
    let block = block2::RcBlock::new(move |granted: Bool, _err: *mut AnyObject| {
        let _ = tx.send(granted.as_bool());
    });
    let _: () = msg_send![
        store,
        requestAccessForEntityType: 0u64,
        completionHandler: &*block
    ];
    let granted = rx
        .recv_timeout(std::time::Duration::from_secs(120))
        .map_err(|_| "Contacts permission request timed out".to_string());
    let _: () = msg_send![store, release];
    Ok(if granted? {
        PermissionStatus::Granted
    } else {
        PermissionStatus::PermanentlyDenied
    })
}

unsafe fn request_event(entity_type: u64) -> Result<PermissionStatus, String> {
    let store: *mut AnyObject = msg_send![class!(EKEventStore), alloc];
    let store: *mut AnyObject = msg_send![store, init];
    if store.is_null() {
        return Err("Failed to create EKEventStore".into());
    }
    let (tx, rx) = mpsc::channel();
    let block = block2::RcBlock::new(move |granted: Bool, _err: *mut AnyObject| {
        let _ = tx.send(granted.as_bool());
    });
    let _: () = msg_send![
        store,
        requestAccessToEntityType: entity_type,
        completion: &*block
    ];
    let granted = rx
        .recv_timeout(std::time::Duration::from_secs(120))
        .map_err(|_| "Calendar permission request timed out".to_string());
    let _: () = msg_send![store, release];
    Ok(if granted? {
        PermissionStatus::Granted
    } else {
        PermissionStatus::PermanentlyDenied
    })
}

fn map_cn_status(status: i64) -> PermissionStatus {
    match status {
        3 => PermissionStatus::Granted,
        1 => PermissionStatus::Restricted,
        2 => PermissionStatus::PermanentlyDenied,
        _ => PermissionStatus::Denied,
    }
}

fn map_ek_status(status: i64) -> PermissionStatus {
    match status {
        3 | 4 => PermissionStatus::Granted,
        1 => PermissionStatus::Restricted,
        2 => PermissionStatus::PermanentlyDenied,
        _ => PermissionStatus::Denied,
    }
}

fn map_cl_status(status: i32) -> PermissionStatus {
    match status {
        3 | 4 => PermissionStatus::Granted,
        1 => PermissionStatus::Restricted,
        2 => PermissionStatus::PermanentlyDenied,
        _ => PermissionStatus::Denied,
    }
}
