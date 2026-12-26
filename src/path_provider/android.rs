use crate::android_host as app_jni;
use crate::android_host::JniExt;
use std::path::PathBuf;

pub fn temporary_directory() -> Result<PathBuf, String> {
    // Use cache dir + "tmp" subdirectory
    super::directories::temporary_directory(cache_directory()?)
}

pub fn documents_directory() -> Result<PathBuf, String> {
    app_jni::with_env(|env| {
        let activity = app_jni::activity(env)?;
        let directory = env
            .call_method(
                &activity,
                jni::jni_str!("getFilesDir"),
                jni::jni_sig!("()Ljava/io/File;"),
                &[],
            )
            .and_then(|v| v.l())
            .e()?;
        if directory.is_null() {
            return Err("Context.getFilesDir returned null".into());
        }
        let path = env
            .call_method(
                &directory,
                jni::jni_str!("getAbsolutePath"),
                jni::jni_sig!("()Ljava/lang/String;"),
                &[],
            )
            .and_then(|v| v.l())
            .e()?;
        if path.is_null() {
            return Err("Files directory path is null".into());
        }
        let path = app_jni::get_string(env, &path);
        if path.is_empty() {
            return Err("Files directory path is empty".into());
        }
        Ok(PathBuf::from(path))
    })
}

pub fn cache_directory() -> Result<PathBuf, String> {
    app_jni::with_env(|env| {
        let activity = app_jni::activity(env)?;
        let directory = env
            .call_method(
                &activity,
                jni::jni_str!("getCacheDir"),
                jni::jni_sig!("()Ljava/io/File;"),
                &[],
            )
            .and_then(|v| v.l())
            .e()?;
        if directory.is_null() {
            return Err("Context.getCacheDir returned null".into());
        }
        let path = env
            .call_method(
                &directory,
                jni::jni_str!("getAbsolutePath"),
                jni::jni_sig!("()Ljava/lang/String;"),
                &[],
            )
            .and_then(|v| v.l())
            .e()?;
        if path.is_null() {
            return Err("Cache directory path is null".into());
        }
        let path = app_jni::get_string(env, &path);
        if path.is_empty() {
            return Err("Cache directory path is empty".into());
        }
        Ok(PathBuf::from(path))
    })
}

pub fn support_directory() -> Result<PathBuf, String> {
    // On Android, getFilesDir() is the closest equivalent to Application Support.
    documents_directory()
}

pub fn set_excluded_from_backup(path: &std::path::Path, excluded: bool) -> Result<(), String> {
    if !path.is_dir() {
        return Ok(());
    }
    let nomedia = path.join(".nomedia");
    if excluded {
        if !nomedia.exists() {
            std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .open(&nomedia)
                .map_err(|e| format!("Create {}: {e}", nomedia.display()))?;
        }
    } else if nomedia.exists() {
        std::fs::remove_file(&nomedia).map_err(|e| format!("Remove {}: {e}", nomedia.display()))?;
    }
    Ok(())
}
