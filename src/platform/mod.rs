use std::path::{Path, PathBuf};

// write via a sibling tmp file + rename, so a crash mid-write never
// leaves a half-written save or settings file behind
pub fn write_atomic(path: &Path, data: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, data)?;
    std::fs::rename(&tmp, path)
}

// one app directory per platform. desktop keeps the historical dirs locations
// so existing installs do not move; android uses the app-private files dir
// because dirs::data_dir() has no HOME/XDG to anchor to there.

pub fn data_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        if let Some(files) = android_files_dir() {
            return files;
        }
    }
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("dell-thrower-2")
}

pub fn config_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        if let Some(files) = android_files_dir() {
            return files;
        }
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("dell-thrower-2")
}

// user-visible location for exported saves: downloads folder on desktop,
// the app external files dir on android (no broad storage permission needed)
pub fn shared_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        if let Some(ext) = android_external_files_dir() {
            return ext;
        }
        if let Some(files) = android_files_dir() {
            return files;
        }
    }
    if let Some(downloads) = dirs::download_dir() {
        return downloads;
    }
    data_dir()
}

pub fn is_android() -> bool {
    cfg!(target_os = "android")
}

// android: Activity.getFilesDir() via the activity miniquad stashes for us.
// called from the game thread during startup, same thread miniquad uses.
#[cfg(target_os = "android")]
fn android_files_dir() -> Option<PathBuf> {
    android_dir_of("getFilesDir")
}

#[cfg(target_os = "android")]
fn android_external_files_dir() -> Option<PathBuf> {
    // getExternalFilesDir(null): app-specific external dir, no permission needed
    unsafe {
        let env = miniquad::native::android::attach_jni_env();
        let activity = miniquad::native::android::ACTIVITY;
        if activity.is_null() {
            return None;
        }
        let file = miniquad::call_object_method!(
            env,
            activity,
            "getExternalFilesDir",
            "(Ljava/lang/String;)Ljava/io/File;",
            std::ptr::null_mut::<std::ffi::c_void>()
        );
        if file.is_null() {
            return None;
        }
        let path =
            miniquad::call_object_method!(env, file, "getAbsolutePath", "()Ljava/lang/String;");
        if path.is_null() {
            return None;
        }
        Some(PathBuf::from(miniquad::get_utf_str!(env, path)))
    }
}

#[cfg(target_os = "android")]
fn android_dir_of(method: &str) -> Option<PathBuf> {
    unsafe {
        let env = miniquad::native::android::attach_jni_env();
        let activity = miniquad::native::android::ACTIVITY;
        if activity.is_null() {
            return None;
        }
        let file = miniquad::call_object_method!(env, activity, method, "()Ljava/io/File;");
        if file.is_null() {
            return None;
        }
        let path =
            miniquad::call_object_method!(env, file, "getAbsolutePath", "()Ljava/lang/String;");
        if path.is_null() {
            return None;
        }
        Some(PathBuf::from(miniquad::get_utf_str!(env, path)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_dirs_have_expected_leaf_names() {
        // desktop layouts are part of the on-disk contract; android only
        // needs the folder created under wherever the platform puts us
        for dir in [data_dir(), config_dir(), shared_dir()] {
            assert!(!dir.as_os_str().is_empty());
        }
        if !is_android() {
            assert!(data_dir().ends_with("dell-thrower-2"));
            assert!(config_dir().ends_with("dell-thrower-2"));
        }
    }
}
