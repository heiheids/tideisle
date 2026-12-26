//! 轮询已连接的扩展手柄。所有 AppKit 和 GameController 调用都在游戏主线程执行。
use super::*;
use macroquad::miniquad::native::apple::frameworks::{
    BOOL, NonNull, ObjcId, RcObjcId, YES, class, msg_send, sel, sel_impl,
};
use std::time::{Duration, Instant};

#[link(name = "GameController", kind = "framework")]
unsafe extern "C" {}

#[derive(Default)]
pub(super) struct Device {
    active: Option<RcObjcId>,
    next_scan: Option<Instant>,
    wait_neutral: bool,
}

impl Device {
    pub(super) fn poll(&mut self, enabled: bool) -> Option<State> {
        let now = Instant::now();
        if !enabled || self.next_scan.is_some_and(|t| now < t) {
            self.wait_neutral = true;
            return None;
        }
        // SAFETY: 由主线程同步调用。数组和 profile 只在本轮读取，
        // 跨帧保留的唯一对象由 RcObjcId 成对 retain/release。
        unsafe {
            let app: ObjcId = msg_send![class!(NSApplication), sharedApplication];
            let front: BOOL = msg_send![app, isActive];
            let window: ObjcId = msg_send![app, keyWindow];
            if front != YES || window.is_null() {
                self.wait_neutral = true;
                return None;
            }
            let pool: ObjcId = msg_send![class!(NSAutoreleasePool), new];
            let controllers: ObjcId = msg_send![class!(GCController), controllers];
            let state = self.read_connected(controllers);
            let () = msg_send![pool, drain];
            self.next_scan = self.active.is_none().then(|| now + Duration::from_secs(1));
            state
        }
    }

    // SAFETY: controllers 是本轮有效的 NSArray<GCController *>。
    unsafe fn read_connected(&mut self, controllers: ObjcId) -> Option<State> {
        let count: usize = unsafe { msg_send![controllers, count] };
        let mut chosen = None;
        for i in 0..count {
            let device: ObjcId = unsafe { msg_send![controllers, objectAtIndex: i] };
            let profile: ObjcId = unsafe { msg_send![device, extendedGamepad] };
            if profile.is_null() {
                continue;
            }
            // 已选手柄优先，防止第二个手柄连接时接管角色。
            if self.active.as_ref().is_some_and(|d| d.as_id() == device) {
                return self.filter(unsafe { read(profile) });
            }
            chosen.get_or_insert((device, profile));
        }
        self.active = None;
        self.wait_neutral = true;
        let (device, profile) = chosen?;
        self.active = Some(RcObjcId::from_unowned(NonNull::new(device)?));
        self.filter(unsafe { read(profile) })
    }

    fn filter(&mut self, state: State) -> Option<State> {
        if self.wait_neutral && (state.buttons != 0
            || stick(state.left) != Vec2::ZERO || stick(state.right) != Vec2::ZERO)
        {
            return None;
        }
        self.wait_neutral = false;
        Some(state)
    }
}

// SAFETY: profile 是在本轮轮询期间仍然有效的 GCExtendedGamepad。
// Apple 的摇杆 Y 轴正方向向上，游戏屏幕坐标向下。
unsafe fn read(profile: ObjcId) -> State {
    unsafe {
        let mut buttons = 0;
        let dpad: ObjcId = msg_send![profile, dpad];
        macro_rules! button {
            ($source:expr, $key:ident, $mask:expr) => {{
                let input: ObjcId = msg_send![$source, $key];
                if !input.is_null() {
                    let value: f32 = msg_send![input, value];
                    if value > 0.15 {
                        buttons |= $mask;
                    }
                }
            }};
        }
        button!(dpad, up, UP);
        button!(dpad, down, DOWN);
        button!(dpad, left, LEFT);
        button!(dpad, right, RIGHT);
        button!(profile, buttonA, A);
        button!(profile, buttonB, B);
        button!(profile, buttonX, X);
        button!(profile, buttonY, Y);
        button!(profile, leftShoulder, LB);
        button!(profile, rightShoulder, RB);
        button!(profile, leftTrigger, LT);
        button!(profile, rightTrigger, RT);
        macro_rules! optional {
            ($key:ident, $mask:expr) => {{
                let supported: BOOL = msg_send![profile, respondsToSelector: sel!($key)];
                if supported == YES {
                    button!(profile, $key, $mask);
                }
            }};
        }
        optional!(buttonMenu, START);
        optional!(buttonOptions, SELECT);
        optional!(leftThumbstickButton, L3);
        optional!(rightThumbstickButton, R3);
        let axes = |pad: ObjcId| {
            let x: ObjcId = msg_send![pad, xAxis];
            let y: ObjcId = msg_send![pad, yAxis];
            let x: f32 = msg_send![x, value];
            let y: f32 = msg_send![y, value];
            vec2(x, -y)
        };
        State {
            left: axes(msg_send![profile, leftThumbstick]),
            right: axes(msg_send![profile, rightThumbstick]),
            buttons,
            tapped: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_controller_snapshot_and_disconnect() {
        // Apple 提供的可写快照，走与实体手柄相同的 Objective-C 读取路径。
        unsafe {
            let pool: ObjcId = msg_send![class!(NSAutoreleasePool), new];
            let mut device = Device::default();
            let pad: ObjcId = msg_send![class!(GCController), controllerWithExtendedGamepad];
            assert!(!pad.is_null());
            let list: ObjcId = msg_send![class!(NSArray), arrayWithObject: pad];
            let profile: ObjcId = msg_send![pad, extendedGamepad];
            let a: ObjcId = msg_send![profile, buttonA];
            let () = msg_send![a, setValue: 1.0f32];
            assert!(device.read_connected(list).is_none());
            let () = msg_send![a, setValue: 0.0f32];
            assert_eq!(device.read_connected(list).unwrap().buttons, 0);
            let left: ObjcId = msg_send![profile, leftThumbstick];
            let () = msg_send![left, setValueForXAxis: 0.5f32 yAxis: 0.75f32];
            let rt: ObjcId = msg_send![profile, rightTrigger];
            let () = msg_send![rt, setValue: 0.8f32];
            let () = msg_send![a, setValue: 1.0f32];
            let state = device.read_connected(list).unwrap();
            assert_eq!(state.buttons, A | RT);
            assert!(state.left.distance(vec2(0.5, -0.75)) < 0.001);
            let dpad: ObjcId = msg_send![profile, dpad];
            let () = msg_send![dpad, setValueForXAxis: -1.0f32 yAxis: 1.0f32];
            let rb: ObjcId = msg_send![profile, rightShoulder];
            let () = msg_send![rb, setValue: 1.0f32];
            let right: ObjcId = msg_send![profile, rightThumbstick];
            let () = msg_send![right, setValueForXAxis: -0.5f32 yAxis: -0.75f32];
            let state = device.read_connected(list).unwrap();
            assert_eq!(state.buttons, A | RT | RB | LEFT | UP);
            assert!(state.right.distance(vec2(-0.5, 0.75)) < 0.001);
            let mut controls = Controls::default();
            Pad::default().apply(&mut controls, true, true, 0.02, Some(state));
            assert!(controls.normal && controls.pressed && controls.shift && controls.eat);
            assert!(controls.wheel < 0. && controls.axis.x > 0. && controls.axis.y < 0.);
            let empty: ObjcId = msg_send![class!(NSArray), array];
            assert!(device.read_connected(empty).is_none());
            assert!(device.active.is_none());
            assert!(device.read_connected(list).is_none());
            drop(device);
            let () = msg_send![pool, drain];
        }
    }

    #[test]
    fn held_sticks_and_buttons_must_reset_after_focus_change() {
        let mut d = Device { wait_neutral: true, ..Default::default() };
        assert!(d.filter(State { right: Vec2::Y, ..Default::default() }).is_none());
        assert!(d.filter(State { buttons: START, ..Default::default() }).is_none());
        assert!(d.filter(State::default()).is_some());
        assert_eq!(d.filter(State { buttons: START, ..Default::default() }).unwrap().buttons, START);
    }
}
