//! Android 使用系统文档选择器传输整岛 ZIP。Java 负责 SAF 读写；
//! 打包、解包和恢复都在工作线程完成，渲染线程只做非阻塞轮询与发起界面操作。
use macroquad::miniquad::native::android::{
    ACTIVITY, attach_jni_env,
    ndk_sys::{JNIEnv, jmethodID, jstring},
    ndk_utils,
};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{
        Mutex,
        mpsc::{self, Receiver, TryRecvError},
    },
    thread,
    time::{SystemTime, UNIX_EPOCH},
};

use super::{Notice, import_archive, pack_island, read_archive, write_new};

const KIND_IMPORT: i32 = 0;
const KIND_EXPORT: i32 = 1;
const OUTCOME_CANCELLED: i32 = 0;
const OUTCOME_OK: i32 = 1;
const TIMEOUT_SECS: u64 = 600;
const STATE_FILE: &str = "tideisle-transfer.state";
const RESULT_PREFIX: &str = "tideisle-result-";

#[derive(Clone, Copy, PartialEq, Eq)]
enum SavedMode {
    Picking,
    Importing,
}

struct Saved {
    request_id: u64,
    kind: i32,
    started: u64,
    mode: SavedMode,
    path: Option<PathBuf>,
}

struct Callback {
    request_id: u64,
    kind: i32,
    outcome: i32,
    path: Option<String>,
}

struct PackDone {
    request_id: u64,
    result: Result<(PathBuf, String), Notice>,
}

struct ImportDone {
    request_id: u64,
    notice: Notice,
}

enum Phase {
    Packing(Receiver<PackDone>),
    Picking,
    Importing(Receiver<ImportDone>),
}

struct Active {
    request_id: u64,
    kind: i32,
    // 导出时预先写好的临时 ZIP；选择器结束后删除。
    source: Option<PathBuf>,
    en: bool,
    started: u64,
    // 结果文件的轮询节流时间，正常情况下回调会先到达。
    last_check: u64,
    phase: Phase,
}

struct State {
    active: Option<Active>,
    results: Vec<Callback>,
}

static STATE: Mutex<State> = Mutex::new(State {
    active: None,
    results: Vec::new(),
});

fn lock() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|error| error.into_inner())
}

fn base_dir() -> Option<PathBuf> {
    let base = std::env::var_os("TMPDIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    fs::create_dir_all(&base).ok()?;
    Some(base)
}

fn temp_file(prefix: &str, extension: &str) -> Option<PathBuf> {
    let base = base_dir()?;
    Some(base.join(format!(
        "tideisle-{prefix}-{}.{extension}",
        getrandom::u64().ok()?
    )))
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn state_path() -> Option<PathBuf> {
    Some(base_dir()?.join(STATE_FILE))
}

fn result_path(request_id: u64) -> Option<PathBuf> {
    Some(base_dir()?.join(format!("{RESULT_PREFIX}{request_id}")))
}

fn remove_state() {
    if let Some(path) = state_path() {
        let _ = fs::remove_file(path);
    }
}

fn remove_result_file(request_id: u64) {
    if let Some(path) = result_path(request_id) {
        let _ = fs::remove_file(path);
    }
}

fn write_state(
    request_id: u64,
    kind: i32,
    started: u64,
    mode: SavedMode,
    path: Option<&Path>,
) -> bool {
    let Some(target) = state_path() else {
        return false;
    };
    let Some(parent) = target.parent() else {
        return false;
    };
    let temp = parent.join(format!("{STATE_FILE}.tmp-{}", std::process::id()));
    let mut bytes = Vec::new();
    bytes.push(1u8);
    bytes.extend(request_id.to_le_bytes());
    bytes.extend(kind.to_le_bytes());
    bytes.extend(started.to_le_bytes());
    bytes.push(match mode {
        SavedMode::Picking => 0,
        SavedMode::Importing => 1,
    });
    let text = match path {
        None => "",
        Some(path) => match path.to_str() {
            Some(text) => text,
            None => return false,
        },
    };
    bytes.extend((text.len() as u32).to_le_bytes());
    bytes.extend(text.as_bytes());
    let result = (|| -> io::Result<()> {
        let mut file = fs::File::create(&temp)?;
        file.write_all(&bytes)?;
        file.sync_all()
    })();
    if result.is_err() || fs::rename(&temp, &target).is_err() {
        let _ = fs::remove_file(&temp);
        return false;
    }
    true
}

fn read_state() -> Option<Saved> {
    let bytes = fs::read(state_path()?).ok()?;
    if bytes.len() < 26 || bytes[0] != 1 {
        return None;
    }
    let request_id = u64::from_le_bytes(bytes[1..9].try_into().ok()?);
    let kind = i32::from_le_bytes(bytes[9..13].try_into().ok()?);
    let started = u64::from_le_bytes(bytes[13..21].try_into().ok()?);
    let mode = match bytes[21] {
        0 => SavedMode::Picking,
        1 => SavedMode::Importing,
        _ => return None,
    };
    let len = u32::from_le_bytes(bytes[22..26].try_into().ok()?) as usize;
    let text = bytes.get(26..26usize.checked_add(len)?)?;
    let path = if len == 0 {
        None
    } else {
        Some(PathBuf::from(std::str::from_utf8(text).ok()?))
    };
    (request_id != 0).then_some(Saved {
        request_id,
        kind,
        started,
        mode,
        path,
    })
}

fn read_result(request_id: u64) -> Option<Callback> {
    let path = result_path(request_id)?;
    let bytes = fs::read(&path).ok()?;
    let _ = fs::remove_file(&path);
    if bytes.len() < 8 {
        return None;
    }
    let kind = i32::from_be_bytes(bytes[0..4].try_into().ok()?);
    let outcome = i32::from_be_bytes(bytes[4..8].try_into().ok()?);
    let path = if bytes.len() > 8 {
        Some(String::from_utf8(bytes[8..].to_vec()).ok()?)
    } else {
        None
    };
    Some(Callback {
        request_id,
        kind,
        outcome,
        path,
    })
}

// 启动或超时后清理不属于当前请求的残留临时文件。
fn cleanup_stale() {
    let Some(base) = base_dir() else {
        return;
    };
    let Ok(entries) = fs::read_dir(&base) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if name.starts_with(RESULT_PREFIX)
            || name.starts_with("tideisle-import-")
            || name.starts_with("tideisle-export-")
        {
            let _ = fs::remove_file(entry.path());
        }
    }
}

unsafe fn jni_method(env: *mut JNIEnv, name: &str, sig: &str) -> io::Result<jmethodID> {
    // SAFETY: 仅在已建立局部引用帧的 JNI 调用中使用；缺失方法时清理异常并返回错误。
    unsafe {
        let jni = &**env;
        let activity = ACTIVITY;
        if activity.is_null() {
            return Err(io::Error::other("Android activity is not ready"));
        }
        let class = jni.GetObjectClass.unwrap()(env, activity);
        if class.is_null() {
            jni.ExceptionClear.unwrap()(env);
            return Err(io::Error::other("Cannot resolve Android activity class"));
        }
        let name = std::ffi::CString::new(name).map_err(|_| io::ErrorKind::InvalidInput)?;
        let sig = std::ffi::CString::new(sig).map_err(|_| io::ErrorKind::InvalidInput)?;
        let method = jni.GetMethodID.unwrap()(env, class, name.as_ptr(), sig.as_ptr());
        if method.is_null() {
            jni.ExceptionClear.unwrap()(env);
            return Err(io::Error::other("Android method not found"));
        }
        Ok(method)
    }
}

unsafe fn call_import(request_id: u64, en: bool) -> io::Result<()> {
    // SAFETY: ACTIVITY 由 Activity 在 JNI 初始化时保存；PushLocalFrame 隔离本次局部引用。
    unsafe {
        let env = attach_jni_env();
        let jni = &**env;
        if jni.PushLocalFrame.unwrap()(env, 8) != 0 {
            jni.ExceptionClear.unwrap()(env);
            return Err(io::ErrorKind::OutOfMemory.into());
        }
        let method = jni_method(env, "pickSaveImport", "(JZ)V");
        let mut failed = method.is_err();
        if let Ok(method) = method {
            jni.CallVoidMethod
                .unwrap()(env, ACTIVITY, method, request_id as i64, en as i32);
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

unsafe fn call_export(request_id: u64, source: &str, name: &str, en: bool) -> io::Result<()> {
    // SAFETY: 同 call_import；UTF-16 保留中文和非 BMP 路径。
    unsafe {
        let env = attach_jni_env();
        let jni = &**env;
        if jni.PushLocalFrame.unwrap()(env, 16) != 0 {
            jni.ExceptionClear.unwrap()(env);
            return Err(io::ErrorKind::OutOfMemory.into());
        }
        let method = jni_method(env, "pickSaveExport", "(JLjava/lang/String;Ljava/lang/String;Z)V");
        let mut failed = method.is_err();
        if let Ok(method) = method {
            let source_text: Vec<u16> = source.encode_utf16().collect();
            let name_text: Vec<u16> = name.encode_utf16().collect();
            let source_ref =
                jni.NewString.unwrap()(env, source_text.as_ptr(), source_text.len() as i32);
            let name_ref = jni.NewString.unwrap()(env, name_text.as_ptr(), name_text.len() as i32);
            failed = source_ref.is_null() || name_ref.is_null();
            if !failed {
                jni.CallVoidMethod.unwrap()(
                    env,
                    ACTIVITY,
                    method,
                    request_id as i64,
                    source_ref,
                    name_ref,
                    en as i32,
                );
            }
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

unsafe fn call_cancel(request_id: u64) -> io::Result<()> {
    // SAFETY: 与 call_import 相同的 JNI 线程约定。
    unsafe {
        let env = attach_jni_env();
        let jni = &**env;
        if jni.PushLocalFrame.unwrap()(env, 8) != 0 {
            jni.ExceptionClear.unwrap()(env);
            return Err(io::ErrorKind::OutOfMemory.into());
        }
        let method = jni_method(env, "cancelSaveTransfer", "(J)V");
        let mut failed = method.is_err();
        if let Ok(method) = method {
            jni.CallVoidMethod.unwrap()(env, ACTIVITY, method, request_id as i64);
        }
        failed |= jni.ExceptionCheck.unwrap()(env) != 0;
        if failed {
            jni.ExceptionClear.unwrap()(env);
        }
        jni.PopLocalFrame.unwrap()(env, std::ptr::null_mut());
        if failed {
            return Err(io::Error::other("Cannot cancel transfer"));
        }
    }
    Ok(())
}

fn pack_to_temp(dir: &Path, id: u64) -> Result<(PathBuf, String), Notice> {
    let bytes = match pack_island(dir, id) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return Err(Notice::Invalid),
        Err(_) => return Err(Notice::FileError),
    };
    let Some(temp) = temp_file("export", "zip") else {
        return Err(Notice::FileError);
    };
    if write_new(&temp, &bytes).is_err() {
        let _ = fs::remove_file(&temp);
        return Err(Notice::FileError);
    }
    Ok((temp, format!("TideIsle-{id}.zip")))
}

fn spawn_pack(dir: &Path, request_id: u64, id: u64) -> Option<Receiver<PackDone>> {
    let (tx, rx) = mpsc::channel();
    let dir = dir.to_path_buf();
    thread::Builder::new()
        .name("SaveExport".into())
        .spawn(move || {
            let result = pack_to_temp(&dir, id);
            let _ = tx.send(PackDone { request_id, result });
        })
        .ok()?;
    Some(rx)
}

fn spawn_import(dir: &Path, request_id: u64, path: PathBuf) -> Option<Receiver<ImportDone>> {
    let (tx, rx) = mpsc::channel();
    let dir = dir.to_path_buf();
    thread::Builder::new()
        .name("SaveImport".into())
        .spawn(move || {
            let notice = read_archive(&path)
                .and_then(|bytes| import_archive(&dir, &bytes))
                .unwrap_or(Notice::FileError);
            let _ = fs::remove_file(&path);
            let _ = tx.send(ImportDone { request_id, notice });
        })
        .ok()?;
    Some(rx)
}

pub(super) fn start(dir: &Path, export: Option<u64>, en: bool) -> Option<Notice> {
    let Ok(raw) = getrandom::u64() else {
        return Some(Notice::FileError);
    };
    // 保持 Java long 为正数，避免结果文件的十进制文件名与 Rust u64 不一致。
    let request_id = raw & i64::MAX as u64;
    if request_id == 0 {
        return Some(Notice::FileError);
    }
    let started = unix_now();
    let mut state = lock();
    if state.active.is_some() {
        return Some(Notice::FileError);
    }
    state.results.clear();
    if let Some(id) = export {
        let Some(rx) = spawn_pack(dir, request_id, id) else {
            return Some(Notice::FileError);
        };
        state.active = Some(Active {
            request_id,
            kind: KIND_EXPORT,
            source: None,
            en,
            started,
            last_check: 0,
            phase: Phase::Packing(rx),
        });
        return None;
    }
    state.active = Some(Active {
        request_id,
        kind: KIND_IMPORT,
        source: None,
        en,
        started,
        last_check: 0,
        phase: Phase::Picking,
    });
    drop(state);
    if !write_state(request_id, KIND_IMPORT, started, SavedMode::Picking, None) {
        clear_active(request_id);
        return Some(Notice::FileError);
    }
    if unsafe { call_import(request_id, en) }.is_err() {
        clear_active(request_id);
        remove_state();
        return Some(Notice::FileError);
    }
    None
}

fn clear_active(request_id: u64) {
    let mut state = lock();
    if state
        .active
        .as_ref()
        .is_some_and(|active| active.request_id == request_id)
        && let Some(active) = state.active.take()
        && let Some(source) = active.source
    {
        let _ = fs::remove_file(source);
    }
}

pub(super) fn resume(dir: &Path) -> bool {
    let mut state = lock();
    if state.active.is_some() {
        return true;
    }
    let Some(mut saved) = read_state() else {
        drop(state);
        remove_state();
        cleanup_stale();
        return false;
    };
    if unix_now().saturating_sub(saved.started) > TIMEOUT_SECS {
        drop(state);
        if let Some(path) = saved.path.take() {
            let _ = fs::remove_file(path);
        }
        remove_state();
        remove_result_file(saved.request_id);
        cleanup_stale();
        return false;
    }
    match saved.mode {
        SavedMode::Importing => {
            let Some(path) = saved.path.take() else {
                drop(state);
                remove_state();
                return false;
            };
            let cleanup = path.clone();
            let Some(rx) = spawn_import(dir, saved.request_id, path) else {
                drop(state);
                let _ = fs::remove_file(cleanup);
                remove_state();
                return false;
            };
            state.active = Some(Active {
                request_id: saved.request_id,
                kind: saved.kind,
                source: None,
                en: false,
                started: saved.started,
                last_check: 0,
                phase: Phase::Importing(rx),
            });
            true
        }
        SavedMode::Picking => {
            state.active = Some(Active {
                request_id: saved.request_id,
                kind: saved.kind,
                source: saved.path,
                en: false,
                started: saved.started,
                last_check: 0,
                phase: Phase::Picking,
            });
            true
        }
    }
}

enum Job {
    None,
    Picker { source: PathBuf, name: String },
    Import(PathBuf),
}

pub(super) fn poll(dir: &Path) -> Option<Notice> {
    let mut state = lock();
    let Some(mut active) = state.active.take() else {
        return None;
    };

    let mut finish: Option<Notice> = None;
    let mut job = Job::None;
    let mut timed_out = false;

    match &mut active.phase {
        Phase::Packing(rx) => match rx.try_recv() {
            Ok(done) if done.request_id == active.request_id => match done.result {
                Ok((source, name)) => {
                    active.source = Some(source.clone());
                    active.phase = Phase::Picking;
                    job = Job::Picker { source, name };
                }
                Err(notice) => finish = Some(notice),
            },
            Ok(_) => (),
            Err(TryRecvError::Empty) => (),
            Err(TryRecvError::Disconnected) => finish = Some(Notice::FileError),
        },
        Phase::Importing(rx) => match rx.try_recv() {
            Ok(done) if done.request_id == active.request_id => finish = Some(done.notice),
            Ok(_) => (),
            Err(TryRecvError::Empty) => (),
            Err(TryRecvError::Disconnected) => finish = Some(Notice::FileError),
        },
        Phase::Picking => {
            let callback = match state
                .results
                .iter()
                .position(|callback| callback.request_id == active.request_id)
            {
                Some(index) => Some(state.results.remove(index)),
                None if now_ms().saturating_sub(active.last_check) >= 200 => {
                    active.last_check = now_ms();
                    read_result(active.request_id)
                }
                None => None,
            };
            if let Some(callback) = callback {
                remove_result_file(active.request_id);
                match (active.kind, callback.kind, callback.outcome) {
                    (KIND_EXPORT, KIND_EXPORT, OUTCOME_OK) => finish = Some(Notice::Exported),
                    (_, _, OUTCOME_CANCELLED) => finish = Some(Notice::Cancelled),
                    (KIND_IMPORT, KIND_IMPORT, OUTCOME_OK) => match callback.path {
                        Some(path) => job = Job::Import(PathBuf::from(path)),
                        None => finish = Some(Notice::FileError),
                    },
                    _ => finish = Some(Notice::FileError),
                }
            } else if unix_now().saturating_sub(active.started) > TIMEOUT_SECS {
                timed_out = true;
                finish = Some(Notice::FileError);
            }
        }
    }

    if let Some(notice) = finish {
        let request_id = active.request_id;
        let source = active.source.take();
        drop(state);
        if let Some(source) = source {
            let _ = fs::remove_file(source);
        }
        remove_state();
        remove_result_file(request_id);
        if timed_out {
            let _ = unsafe { call_cancel(request_id) };
            cleanup_stale();
        }
        return Some(notice);
    }

    match job {
        Job::Picker { source, name } => {
            active.started = unix_now();
            if !write_state(
                active.request_id,
                active.kind,
                active.started,
                SavedMode::Picking,
                Some(&source),
            ) {
                drop(state);
                let _ = fs::remove_file(source);
                return Some(Notice::FileError);
            }
            let request_id = active.request_id;
            let en = active.en;
            let Some(source_text) = source.to_str() else {
                drop(state);
                remove_state();
                let _ = fs::remove_file(source);
                return Some(Notice::FileError);
            };
            state.active = Some(active);
            drop(state);
            if unsafe { call_export(request_id, source_text, &name, en) }.is_err() {
                remove_state();
                clear_active(request_id);
                let _ = fs::remove_file(&source);
                return Some(Notice::FileError);
            }
            None
        }
        Job::Import(path) => {
            active.started = unix_now();
            if !write_state(
                active.request_id,
                active.kind,
                active.started,
                SavedMode::Importing,
                Some(&path),
            ) {
                drop(state);
                let _ = fs::remove_file(path);
                return Some(Notice::FileError);
            }
            let request_id = active.request_id;
            let cleanup = path.clone();
            let Some(rx) = spawn_import(dir, request_id, path) else {
                drop(state);
                let _ = fs::remove_file(cleanup);
                remove_state();
                return Some(Notice::FileError);
            };
            active.phase = Phase::Importing(rx);
            state.active = Some(active);
            None
        }
        Job::None => {
            state.active = Some(active);
            None
        }
    }
}

// 与 Android QuadNative.pickerResult(JIILjava/lang/String;)V 对应，由 Java 结果线程调用。
#[unsafe(no_mangle)]
pub extern "system" fn Java_quad_1native_QuadNative_pickerResult(
    env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    request_id: i64,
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
    let request_id = request_id as u64;
    let mut state = lock();
    let stale = state
        .active
        .as_ref()
        .is_some_and(|active| active.request_id != request_id);
    if stale {
        // 超时或已被新请求取代：丢弃旧回调并清理可能落下的导入临时文件。
        drop(state);
        if let Some(path) = path {
            let _ = fs::remove_file(path);
        }
        return;
    }
    state.results.push(Callback {
        request_id,
        kind,
        outcome,
        path,
    });
    if state.results.len() > 8 {
        state.results.remove(0);
    }
}