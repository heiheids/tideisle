//! Android 使用系统文档选择器传输整岛 ZIP。Java 负责 SAF 读写，
//! 渲染线程不阻塞：发起请求后每帧轮询回调结果。
use macroquad::miniquad::native::android::{
    ACTIVITY, attach_jni_env,
    ndk_sys::{JNIEnv, jstring},
    ndk_utils,
};
use std::{fs, io, path::PathBuf, sync::Mutex};

const KIND_IMPORT: i32 = 0;
const KIND_EXPORT: i32 = 1;
const OUTCOME_CANCELLED: i32 = 0;
const OUTCOME_OK: i32 = 1;

struct Callback {
    kind: i32,
    outcome: i32,
    path: Option<String>,
}

struct Active {
    kind: i32,
    // 导出时预先写好的临时 ZIP；选择器结束后才可以删除。
    source: Option<PathBuf>,
}

struct State {
    active: Option<Active>,
    result: Option<Callback>,
}

static STATE: Mutex<State> = Mutex::new(State {
    active: None,
    result: None,
});

pub(super) enum Reply {
    Pending,
    Cancelled,
    Imported(String),
    Exported,
    Failed,
}

fn lock() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|error| error.into_inner())
}

pub(super) fn temp_file(prefix: &str, extension: &str) -> Option<PathBuf> {
    let base = std::env::var_os("TMPDIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    fs::create_dir_all(&base).ok()?;
    Some(base.join(format!(
        "tideisle-{prefix}-{}.{extension}",
        getrandom::u64().ok()?
    )))
}

unsafe fn call_import(en: bool) -> io::Result<()> {
    // SAFETY: ACTIVITY 由 Activity 在 JNI 初始化时保存；PushLocalFrame 隔离本次局部引用。
    unsafe {
        let env = attach_jni_env();
        let jni = &**env;
        if jni.PushLocalFrame.unwrap()(env, 8) != 0 {
            jni.ExceptionClear.unwrap()(env);
            return Err(io::ErrorKind::OutOfMemory.into());
        }
        ndk_utils::call_void_method!(env, ACTIVITY, "pickSaveImport", "(Z)V", en as i32);
        let failed = jni.ExceptionCheck.unwrap()(env) != 0;
        if failed {
            jni.ExceptionClear.unwrap()(env);
        }
        jni.PopLocalFrame.unwrap()(env, std::ptr::null_mut());
        if failed {
            return Err(io::Error::other("Cannot open file picker"));
        }
    }
    Ok(())
}

unsafe fn call_export(source: &str, name: &str, en: bool) -> io::Result<()> {
    // SAFETY: 同 call_import；UTF-16 保留中文和非 BMP 路径。
    unsafe {
        let env = attach_jni_env();
        let jni = &**env;
        if jni.PushLocalFrame.unwrap()(env, 16) != 0 {
            jni.ExceptionClear.unwrap()(env);
            return Err(io::ErrorKind::OutOfMemory.into());
        }
        let source_text: Vec<u16> = source.encode_utf16().collect();
        let name_text: Vec<u16> = name.encode_utf16().collect();
        let source_ref =
            jni.NewString.unwrap()(env, source_text.as_ptr(), source_text.len() as i32);
        let name_ref = jni.NewString.unwrap()(env, name_text.as_ptr(), name_text.len() as i32);
        let mut failed = source_ref.is_null() || name_ref.is_null();
        if !failed {
            ndk_utils::call_void_method!(
                env,
                ACTIVITY,
                "pickSaveExport",
                "(Ljava/lang/String;Ljava/lang/String;Z)V",
                source_ref,
                name_ref,
                en as i32
            );
        }
        failed |= jni.ExceptionCheck.unwrap()(env) != 0;
        if failed {
            jni.ExceptionClear.unwrap()(env);
        }
        jni.PopLocalFrame.unwrap()(env, std::ptr::null_mut());
        if failed {
            return Err(io::Error::other("Cannot open file picker"));
        }
    }
    Ok(())
}

pub(super) fn start_import(en: bool) -> bool {
    {
        let mut state = lock();
        if state.active.is_some() {
            return false;
        }
        state.result = None;
        state.active = Some(Active {
            kind: KIND_IMPORT,
            source: None,
        });
    }
    if unsafe { call_import(en) }.is_err() {
        let mut state = lock();
        if state
            .active
            .as_ref()
            .is_some_and(|active| active.kind == KIND_IMPORT)
        {
            state.active = None;
            state.result = None;
        }
        return false;
    }
    true
}

pub(super) fn start_export(source: PathBuf, name: &str, en: bool) -> bool {
    {
        let mut state = lock();
        if state.active.is_some() {
            let _ = fs::remove_file(&source);
            return false;
        }
        state.result = None;
        state.active = Some(Active {
            kind: KIND_EXPORT,
            source: Some(source.clone()),
        });
    }
    let Some(path) = source.to_str() else {
        let mut state = lock();
        if state
            .active
            .as_ref()
            .is_some_and(|active| active.kind == KIND_EXPORT)
        {
            state.active = None;
            state.result = None;
        }
        let _ = fs::remove_file(&source);
        return false;
    };
    if unsafe { call_export(path, name, en) }.is_err() {
        let mut state = lock();
        if state
            .active
            .as_ref()
            .is_some_and(|active| active.kind == KIND_EXPORT)
        {
            state.active = None;
            state.result = None;
        }
        let _ = fs::remove_file(&source);
        return false;
    }
    true
}

pub(super) fn take_reply() -> Reply {
    let (active, callback) = {
        let mut state = lock();
        if state.active.is_none() || state.result.is_none() {
            return Reply::Pending;
        }
        (
            state.active.take().unwrap(),
            state.result.take().unwrap(),
        )
    };
    if let Some(source) = &active.source {
        let _ = fs::remove_file(source);
    }
    if callback.kind < 0 || callback.kind != active.kind {
        return Reply::Failed;
    }
    match (active.kind, callback.outcome) {
        (KIND_EXPORT, OUTCOME_OK) => Reply::Exported,
        (_, OUTCOME_CANCELLED) => Reply::Cancelled,
        (KIND_IMPORT, OUTCOME_OK) => match callback.path {
            Some(path) => Reply::Imported(path),
            None => Reply::Failed,
        },
        _ => Reply::Failed,
    }
}

// 与 Android QuadNative.pickerResult(IILjava/lang/String;)V 对应，由 UI 或复制线程调用。
#[unsafe(no_mangle)]
pub extern "system" fn Java_quad_1native_QuadNative_pickerResult(
    env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    kind: i32,
    outcome: i32,
    path: jstring,
) {
    let path = if path.is_null() {
        None
    } else {
        // SAFETY: jstring 仅在本次 JNI 回调期间有效，立即复制为 Rust 字符串。
        let env = env as *mut JNIEnv;
        Some(unsafe { ndk_utils::get_utf_str!(env, path) })
    };
    let mut state = lock();
    if state.active.is_some() {
        state.result = Some(Callback {
            kind,
            outcome,
            path,
        });
    }
}
