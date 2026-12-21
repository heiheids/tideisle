//! 存档页的「打开存档位置」。未选择时打开整个 Saves，选中时按编号定位实际目录。
use super::{marker, names};
use std::{
    io,
    path::{Path, PathBuf},
};

fn destination(dir: &Path, selected: Option<u64>) -> io::Result<PathBuf> {
    let Some(id) = selected else {
        return Ok(dir.to_owned());
    };
    if marker(dir, id, "deleted").try_exists()? {
        return Err(io::ErrorKind::NotFound.into());
    }
    names::index(dir)?
        .remove(&id)
        .ok_or_else(|| io::ErrorKind::NotFound.into())
}
pub fn open_location(dir: &Path, selected: Option<u64>, en: bool) -> io::Result<()> {
    let target = destination(dir, selected)?;
    if !target.is_dir() {
        return Err(io::ErrorKind::NotFound.into());
    }
    open(&target, en)
}

#[cfg(windows)]
fn open(target: &Path, _en: bool) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    let wide: Vec<_> = target.as_os_str().encode_wide().chain([0]).collect();
    let null = std::ptr::null();
    // 只向系统传递现有目录的宽字符路径，不拼接 shell 命令。
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            windows_sys::w!("open"),
            wide.as_ptr(),
            null,
            null,
            1,
        )
    };
    if result as isize <= 32 {
        Err(io::Error::other("Cannot open save folder"))
    } else {
        Ok(())
    }
}

#[cfg(target_os = "android")]
fn open(target: &Path, en: bool) -> io::Result<()> {
    use macroquad::miniquad::native::android::{ACTIVITY, attach_jni_env, ndk_utils};
    let text: Vec<_> = target.to_string_lossy().encode_utf16().collect();
    // ACTIVITY 是引擎持有的 NativeHost 全局引用。使用 UTF-16 保留中文和非 BMP 字符。
    unsafe {
        let env = attach_jni_env();
        let jni = &**env;
        if jni.PushLocalFrame.unwrap()(env, 8) != 0 {
            jni.ExceptionClear.unwrap()(env);
            return Err(io::ErrorKind::OutOfMemory.into());
        }
        let path = jni.NewString.unwrap()(env, text.as_ptr(), text.len() as i32);
        if !path.is_null() {
            ndk_utils::call_void_method!(
                env,
                ACTIVITY,
                "openSaveFolder",
                "(Ljava/lang/String;Z)V",
                path,
                en as i32
            );
        }
        let failed = path.is_null() || jni.ExceptionCheck.unwrap()(env) != 0;
        if failed {
            jni.ExceptionClear.unwrap()(env);
        }
        jni.PopLocalFrame.unwrap()(env, std::ptr::null_mut());
        if failed {
            return Err(io::Error::other("Cannot show save folder"));
        }
    }
    Ok(())
}
#[cfg(not(any(windows, target_os = "android")))]
fn open(target: &Path, _en: bool) -> io::Result<()> {
    std::process::Command::new(if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    })
    .arg(target)
    .spawn()
    .map(|_| ())
}

#[test]
fn location_uses_selection_and_never_recreates_a_missing_world() {
    let root = std::env::temp_dir().join(format!("tide-location-{}", getrandom::u64().unwrap()));
    let d = super::Island {
        id: 707,
        name: "岛民".into(),
        title: "Blue Bay".into(),
        ..Default::default()
    };
    super::store(&root, &d).unwrap();
    assert_eq!(destination(&root, None).unwrap(), root);
    assert_eq!(
        destination(&root, Some(707)).unwrap(),
        root.join("Blue Bay")
    );
    super::delete(&root, 707).unwrap();
    assert!(destination(&root, Some(707)).is_err());
    assert!(!root.join("Blue Bay").exists());
    std::fs::remove_dir_all(root).unwrap();
}
