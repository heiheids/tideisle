use super::{LT, RT, State};
use macroquad::prelude::vec2;
use std::time::{Duration, Instant};

// XInput 9.1.0 随 Windows 提供。这里的布局对应 XINPUT_STATE 内嵌的 XINPUT_GAMEPAD。
#[repr(C)]
#[derive(Default)]
struct Packet {
    sequence: u32,
    buttons: u16,
    lt: u8,
    rt: u8,
    lx: i16,
    ly: i16,
    rx: i16,
    ry: i16,
}
#[link(name = "xinput9_1_0")]
unsafe extern "system" {
    fn XInputGetState(index: u32, packet: *mut Packet) -> u32;
}
#[link(name = "user32")]
unsafe extern "system" {
    fn GetForegroundWindow() -> *mut std::ffi::c_void;
    fn GetWindowThreadProcessId(window: *mut std::ffi::c_void, pid: *mut u32) -> u32;
}

#[derive(Default)]
pub(super) struct Device {
    index: Option<u32>,
    next_scan: Option<Instant>,
    wait_release: bool,
}

fn read(index: u32) -> Option<State> {
    let mut p = Packet::default();
    // SAFETY: p 可写，布局与系统结构一致；XInput 不保留指针。
    if unsafe { XInputGetState(index, &mut p) } != 0 {
        return None;
    }
    Some(State {
        left: vec2(p.lx as f32, -(p.ly as f32)) / 32768.,
        right: vec2(p.rx as f32, -(p.ry as f32)) / 32768.,
        buttons: u32::from(p.buttons)
            | if p.lt > 40 { LT } else { 0 }
            | if p.rt > 40 { RT } else { 0 },
        tapped: 0,
    })
}

impl Device {
    pub(super) fn poll(&mut self) -> Option<State> {
        let now = Instant::now();
        if self.next_scan.is_some_and(|t| t > now) {
            return None;
        }
        let mut pid = 0;
        // SAFETY: 焦点窗口由 User32 提供；窗口无效时 pid 保持 0。
        unsafe {
            GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
        }
        if pid != std::process::id() {
            self.wait_release = true;
            return None;
        }
        if let Some(i) = self.index {
            let Some(state) = read(i) else {
                self.index = None;
                return None;
            };
            // 失焦期间按下的确认键不应在切回窗口时触发菜单操作。
            if self.wait_release && state.buttons != 0 {
                return None;
            }
            self.wait_release = false;
            return Some(state);
        }
        for i in 0..4 {
            if let Some(s) = read(i) {
                self.index = Some(i);
                self.wait_release = s.buttons != 0;
                if self.wait_release {
                    return None;
                }
                return Some(s);
            }
        }
        self.next_scan = Some(now + Duration::from_secs(1));
        None
    }
}
