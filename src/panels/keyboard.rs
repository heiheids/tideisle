//! Android 软键盘由当帧可见且聚焦的输入框共同申请。页面被直接替换时，
//! 下一帧不会再收到申请，因此不依赖每条退出路径显式关闭键盘。
use std::cell::Cell;

#[derive(Clone, Copy, Default)]
struct Keyboard {
    requested: bool,
    visible: bool,
    reopen: bool,
}

impl Keyboard {
    fn finish(&mut self) -> Option<bool> {
        let show = std::mem::take(&mut self.requested);
        let reopen = std::mem::take(&mut self.reopen);
        let changed = self.visible != show;
        self.visible = show;
        (changed || show && reopen).then_some(show)
    }
}

thread_local! {
    static STATE: Cell<Keyboard> = Cell::new(Keyboard::default());
}

pub(crate) fn request() {
    if cfg!(target_os = "android") {
        STATE.with(|s| {
            s.set(Keyboard {
                requested: true,
                ..s.get()
            })
        });
    }
}

/// Android 返回键可能只收起输入法，不通知游戏；再次点按同一输入框也能唤起。
pub(crate) fn refocus() {
    if cfg!(target_os = "android") {
        STATE.with(|s| {
            s.set(Keyboard {
                reopen: true,
                ..s.get()
            })
        });
    }
}

pub(crate) fn finish_frame() {
    if cfg!(target_os = "android") {
        STATE.with(|s| {
            let mut keyboard = s.get();
            if let Some(show) = keyboard.finish() {
                macroquad::miniquad::window::show_keyboard(show);
            }
            s.set(keyboard);
        });
    }
}

#[test]
fn keyboard_tracks_visible_focus_and_can_reopen() {
    let mut k = Keyboard::default();
    assert_eq!(k.finish(), None);
    k.requested = true;
    assert_eq!(k.finish(), Some(true));
    k.requested = true;
    assert_eq!(k.finish(), None);
    k.reopen = true;
    k.requested = true;
    assert_eq!(k.finish(), Some(true));
    assert_eq!(k.finish(), Some(false));
    k.reopen = true;
    assert_eq!(k.finish(), None);
}
