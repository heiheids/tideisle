//! Android 软键盘和 macOS 输入法由当帧可见且聚焦的输入框共同申请。页面被直接替换时，
//! 下一帧不会再收到申请，因此不依赖每条退出路径显式关闭键盘。
use std::cell::Cell;
use macroquad::prelude::*;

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

// 只拼接供界面显示的副本，保留输入法给出的 UTF-16 光标偏移。
#[cfg(any(target_os = "macos", test))]
fn compose(value: &str, marked: &str, mut cursor: u64) -> String {
    let mut out = value.to_owned();
    let mut chars = marked.chars();
    while let Some(ch) = chars.next() {
        if cursor < ch.len_utf16() as u64 {
            out.push('|');
            out.push(ch);
            out.extend(chars);
            return out;
        }
        cursor -= ch.len_utf16() as u64;
        out.push(ch);
    }
    out.push('|');
    out
}

#[cfg(target_os = "macos")]
pub(crate) fn preedit(value: &str) -> Option<String> {
    let (marked, cursor) = macroquad::miniquad::native::macos::marked_text();
    (!marked.is_empty()).then(|| compose(value, &marked, cursor))
}

#[cfg(not(target_os = "macos"))]
pub(crate) fn preedit(_: &str) -> Option<String> {
    None
}

/// 居中、超宽时缩小的单行文字，与 Ui::text 的排版保持一致。
pub(crate) fn centered(font: &Font, center: Vec2, value: &str, size: u16, width: f32) -> Option<String> {
    let display = preedit(value);
    if cfg!(target_os = "macos") {
        let measure = |s: &str| measure_text(s, Some(font), size, 1.).width;
        let text = display.as_deref().unwrap_or(value);
        let total = measure(text);
        let prefix = display.as_ref().and_then(|s| s[value.len()..].find('|'))
            .map_or(total, |i| measure(&text[..value.len() + i]));
        let offset = (prefix - total * 0.5) * (width / total.max(1.)).min(1.);
        at(center + vec2(offset, 0.));
    } else {
        request();
    }
    display
}

pub(crate) fn at(caret: Vec2) {
    request();
    let b = crate::viewport::bounds();
    let pixel = (caret - b.point()) / b.size()
        * vec2(screen_width(), screen_height()) * screen_dpi_scale();
    macroquad::miniquad::window::set_ime_position(pixel.x as i32, pixel.y as i32);
}

#[test]
fn preedit_keeps_committed_text_and_respects_utf16() {
    let name = String::from("海岛");
    assert_eq!(compose(&name, "hai", 2), "海岛ha|i");
    assert_eq!(compose(&name, "𠮷岛", 2), "海岛𠮷|岛");
    assert_eq!(compose(&name, "𠮷", 1), "海岛|𠮷");
    assert_eq!(name, "海岛");
}

/// 数字种子、IP 和密码仅接受 ASCII，Mac 上直接读取按键。
pub(crate) fn ascii() {
    #[cfg(target_os = "android")]
    request();
}

fn request() {
    if cfg!(any(target_os = "android", target_os = "macos")) {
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
    if cfg!(any(target_os = "android", target_os = "macos")) {
        STATE.with(|s| {
            s.set(Keyboard {
                reopen: true,
                ..s.get()
            })
        });
    }
}

pub(crate) fn finish_frame() {
    if cfg!(any(target_os = "android", target_os = "macos")) {
        STATE.with(|s| {
            let mut keyboard = s.get();
            if let Some(show) = keyboard.finish() {
                #[cfg(target_os = "macos")]
                macroquad::miniquad::window::set_ime_enabled(show);
                #[cfg(not(target_os = "macos"))]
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
