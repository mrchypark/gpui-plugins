use std::path::{Path, PathBuf};

use directories::BaseDirs;

pub fn temporary_directory() -> Result<PathBuf, String> {
    Ok(std::env::temp_dir())
}

pub fn documents_directory() -> Result<PathBuf, String> {
    if let Some(dir) = directories::UserDirs::new().and_then(|u| u.document_dir().map(Path::to_path_buf)) {
        return Ok(dir);
    }
    let base = BaseDirs::new().ok_or("Unable to resolve user base directories")?;
    Ok(base.home_dir().join("Documents"))
}

pub fn cache_directory() -> Result<PathBuf, String> {
    let base = BaseDirs::new().ok_or("Unable to resolve user base directories")?;
    Ok(base.cache_dir().to_path_buf())
}

pub fn support_directory() -> Result<PathBuf, String> {
    let base = BaseDirs::new().ok_or("Unable to resolve user base directories")?;
    Ok(base.data_local_dir().to_path_buf())
}

pub fn set_excluded_from_backup(path: &Path, excluded: bool) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        use objc2::runtime::AnyObject;
        use objc2::{class, msg_send};
        let path_str = path
            .to_str()
            .ok_or_else(|| format!("Path is not valid UTF-8: {}", path.display()))?;
        objc2::rc::autoreleasepool(|_| unsafe {
            let ns_path = crate::apple_util::nsstring(path_str);
            let url: *mut AnyObject = msg_send![class!(NSURL), fileURLWithPath: ns_path];
            if url.is_null() {
                return Err(format!("Failed to construct NSURL for {}", path.display()));
            }
            let key = crate::apple_util::nsstring("NSURLIsExcludedFromBackupKey");
            let num: *mut AnyObject = msg_send![class!(NSNumber), numberWithBool: excluded];
            let mut err: *mut AnyObject = std::ptr::null_mut();
            let ok: bool = msg_send![
                url,
                setResourceValue: num,
                forKey: key,
                error: &mut err as *mut *mut AnyObject
            ];
            if !ok {
                let msg = if err.is_null() {
                    "unknown error".to_string()
                } else {
                    let desc: *mut AnyObject = msg_send![err, localizedDescription];
                    crate::apple_util::nsstring_to_string(desc)
                };
                return Err(format!("setResourceValue failed: {msg}"));
            }
            Ok(())
        })
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (path, excluded);
        Ok(())
    }
}
