//! 手柄只产生游戏内的 Controls；不移动系统鼠标或向其他程序发送按键。
use crate::input::Controls;
use macroquad::prelude::*;

#[cfg(any(target_os = "android", test))]
mod android;
#[cfg(windows)]
mod windows;
#[cfg(target_os = "macos")]
mod macos;

// 低 16 位与 XINPUT_GAMEPAD.wButtons、GameController.java 一致。
const UP: u32 = 1;
const DOWN: u32 = 2;
const LEFT: u32 = 4;
const RIGHT: u32 = 8;
const START: u32 = 16;
const SELECT: u32 = 32;
const L3: u32 = 64;
const R3: u32 = 128;
const LB: u32 = 256;
const RB: u32 = 512;
const A: u32 = 4096;
const B: u32 = 8192;
const X: u32 = 16384;
const Y: u32 = 32768;
const LT: u32 = 65536;
const RT: u32 = 131072;

#[derive(Default, Clone, Copy)]
struct State {
    left: Vec2,
    right: Vec2,
    buttons: u32,
    // Android 可能在同一帧内收到按下、抬起。
    tapped: u32,
}

#[derive(Default)]
pub struct Pad {
    #[cfg(windows)]
    device: windows::Device,
    #[cfg(target_os = "macos")]
    device: macos::Device,
    cursor: Option<Vec2>,
    physical: Option<Vec2>,
    playing: bool,
    last: u32,
    blocked: u32,
}

fn stick(v: Vec2) -> Vec2 {
    if !v.is_finite() || v.length_squared() <= 0.24 * 0.24 {
        return Vec2::ZERO;
    }
    v.normalize_or_zero() * ((v.length().min(1.) - 0.24) / 0.76)
}

impl Pad {
    #[cfg(target_os = "android")]
    pub fn aiming(&self) -> bool {
        self.cursor.is_some()
    }

    pub fn update(&mut self, c: &mut Controls, playing: bool, enabled: bool, dt: f32) {
        #[cfg(windows)]
        let state = self.device.poll();
        #[cfg(target_os = "android")]
        let state = android::poll();
        #[cfg(target_os = "macos")]
        let state = self.device.poll(enabled);
        #[cfg(not(any(windows, target_os = "android", target_os = "macos")))]
        let state = None;
        self.apply(c, playing, enabled, dt, state);
    }

    fn apply(
        &mut self,
        c: &mut Controls,
        playing: bool,
        enabled: bool,
        dt: f32,
        state: Option<State>,
    ) {
        let moved = self
            .physical
            .replace(c.pointer)
            .is_some_and(|p| p != c.pointer);
        let Some(s) = state else {
            self.cursor = None;
            self.last = 0;
            self.blocked = 0;
            return;
        };
        // 返回场景时不把上一界面的长按变成持续攻击或拖动。
        if self.playing != playing {
            self.blocked |= self.last;
            self.playing = playing;
        }
        let edge = (s.buttons & !self.last) | s.tapped;
        self.last = s.buttons;
        self.blocked &= s.buttons;
        if !enabled
            || moved
            || c.pressed
            || c.right
            || c.held
            || c.right_held
            || c.middle_pressed
            || c.wheel != 0.
            || c.raw.is_some()
        {
            self.cursor = None;
            self.blocked = s.buttons;
            return;
        }
        let pressed = edge & !self.blocked;
        let down = (s.buttons | pressed) & !self.blocked;
        let left = stick(s.left);
        let right = stick(s.right);
        let motion = if playing || right != Vec2::ZERO {
            right
        } else {
            left
        };
        if playing && left != Vec2::ZERO {
            c.axis = left;
        }
        if self.cursor.is_none() && down == 0 && motion == Vec2::ZERO {
            return;
        }
        let bounds = c.visible();
        let mut p = self.cursor.unwrap_or(bounds.center());
        // 小幅拨动时精调，大幅拨动时按视口高度等比加速。
        p += motion * (0.25 + motion.length() * 0.95) * bounds.h * dt.clamp(0., 0.05);
        if pressed & R3 != 0 {
            p = bounds.center();
        }
        c.pointer = p.clamp(
            vec2(bounds.x, bounds.y),
            vec2(bounds.right() - 1., bounds.bottom() - 1.),
        );
        self.cursor = Some(c.pointer);
        c.pressed |= pressed & A != 0;
        c.held |= down & A != 0;
        c.right |= pressed & X != 0;
        c.right_held |= down & X != 0;
        c.back |= pressed & (B | START) != 0;
        c.bag |= pressed & Y != 0;
        c.shift |= down & LEFT != 0;
        c.alt |= down & RIGHT != 0;
        c.wheel += (pressed & LB != 0) as i32 as f32 - (pressed & RB != 0) as i32 as f32;
        c.map |= pressed & L3 != 0;
        c.help |= pressed & SELECT != 0;
        if playing {
            c.normal |= down & RT != 0;
            c.heavy |= down & LT != 0;
            c.eat |= pressed & UP != 0;
            c.action |= pressed & DOWN != 0;
            c.sweep |= down & DOWN != 0;
        }
    }

    pub fn draw(&self) {
        if let Some(p) = self.cursor {
            draw_circle_lines(p.x, p.y, 9., 6., BLACK);
            draw_circle_lines(p.x, p.y, 9., 3., Color::from_hex(0x89ffe1));
            draw_circle(p.x, p.y, 2., WHITE);
        }
    }
}

#[cfg(test)]
mod tests;
