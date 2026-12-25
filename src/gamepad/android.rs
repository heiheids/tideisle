use super::State;
use macroquad::prelude::vec2;
use std::{ffi::c_void, sync::Mutex};

static PAD: Mutex<Option<State>> = Mutex::new(None);

// 与 Android QuadNative.padState(IFFFF)V 对应。UI 线程只写输入，不接触渲染状态。
#[unsafe(no_mangle)]
pub extern "system" fn Java_quad_1native_QuadNative_padState(
    _env: *mut c_void,
    _class: *mut c_void,
    mask: i32,
    lx: f32,
    ly: f32,
    rx: f32,
    ry: f32,
) {
    let Ok(mut slot) = PAD.lock() else { return };
    if mask < 0 {
        *slot = None;
        return;
    }
    let prev = slot.unwrap_or_default();
    let buttons = mask as u32;
    *slot = Some(State {
        left: vec2(lx, ly),
        right: vec2(rx, ry),
        buttons,
        tapped: prev.tapped | (buttons & !prev.buttons),
    });
}

pub(super) fn poll() -> Option<State> {
    let mut slot = PAD.lock().ok()?;
    let state = slot.as_mut()?;
    let sample = *state;
    state.tapped = 0;
    Some(sample)
}
