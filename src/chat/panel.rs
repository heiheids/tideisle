//! 左下栏避开快捷槽。收起只显示近期消息，展开才允许翻阅历史。
use super::*;
use crate::ui::{GOLD, INK, MINT, PAPER, Ui};

const WIDTH: f32 = 344.;
const LINE: f32 = 21.;
const COLS: usize = 36;

/// 用相同的字符宽度预算换行，不截断多字节字符；最后交给 UI 做实际字宽微调。
fn wrap(mut s: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    while !s.is_empty() {
        let mut cols = 0;
        let end = s
            .char_indices()
            .find_map(|(i, c)| {
                cols += cost(c);
                (cols > COLS).then_some(i)
            })
            .unwrap_or(s.len());
        lines.push(&s[..end]);
        s = &s[end..];
    }
    lines
}
#[test]
fn maximum_message_keeps_its_name_and_fits_four_rows() {
    let s = format!("[{}] {}", "潮".repeat(12), "水".repeat(40));
    let lines = wrap(&s);
    assert!(lines.len() <= 4);
    assert!(lines.iter().all(|row| units(row) <= COLS));
    assert_eq!(lines.concat(), s);
}
#[test]
fn touch_chat_consumes_taps_and_sends_once() {
    let mut chat = Chat::default();
    let b = crate::viewport::bounds();
    let open = touch_buttons(b)[0];
    let r = editor_camera(b);
    let [_, send, cancel] = touch_buttons(r);
    let tap = |r: Rect| crate::input::Controls {
        pressed: true,
        pointer: r.center(),
        ..Default::default()
    };
    let tap_editor = |button: Rect| {
        let mut c = tap(button);
        c.pointer = b.center() + (c.pointer - r.center()) * (b.w / r.w);
        c
    };
    let mut c = tap(open);
    assert_eq!(chat.touch(&mut c, false), None);
    assert!(chat.open() && !c.pressed);
    chat.edit("你好", false, false);
    assert_eq!(
        chat.touch(&mut tap_editor(send), true).as_deref(),
        Some("你好")
    );
    assert_eq!(chat.touch(&mut tap(open), true), None);
    assert!(!chat.open());
    chat.touch(&mut tap(open), false);
    chat.touch(&mut tap_editor(cancel), true);
    assert!(!chat.open());
}
fn label(u: &Ui, text: &str, x: f32, y: f32, tint: u32) -> f32 {
    let w = measure_text(text, Some(u.font), 16, 1.)
        .width
        .min(WIDTH - 26.);
    u.text(text, vec2(x + w * 0.5, y), 16, tint, w);
    x + w
}
fn backdrop(x: f32, y: f32, h: f32) {
    draw_rectangle(x, y, WIDTH, h, Color::new(0.025, 0.10, 0.15, 0.86));
}
// 输入法会压缩 Surface 高度。只放大聊天层，避免改变世界视野和其他 HUD 的坐标。
// 绘制与触控共享这张局部相机；开关按钮仍用全屏坐标。
fn editor_camera(b: Rect) -> Rect {
    let scale = (b.w / 680.).min(b.h / 326.).clamp(1., 2.5);
    Rect::new(
        b.center().x - b.w / scale * 0.5,
        b.y,
        b.w / scale,
        b.h / scale,
    )
}
fn editor_point(b: Rect, p: Vec2) -> Vec2 {
    let r = editor_camera(b);
    r.center() + (p - b.center()) * (r.w / b.w)
}
#[test]
fn keyboard_buttons_stay_large_and_match_touch() {
    for width in [1280., 1516., 3051., 3840.] {
        let b = crate::viewport::centered(vec2(width, 720.));
        let r = editor_camera(b);
        for button in &touch_buttons(r)[1..] {
            let point = b.center() + (button.center() - r.center()) * (b.w / r.w);
            assert!(b.contains(point));
            assert!(button.contains(editor_point(b, point)));
            assert!(button.h * b.h / r.h >= 100.);
        }
    }
}
fn touch_buttons(b: Rect) -> [Rect; 3] {
    let x = b.center().x - (WIDTH + 216.) * 0.5;
    let y = b.bottom() - 88.;
    [
        Rect::new(b.x + 16., b.bottom() - 62., 94., 52.),
        Rect::new(x + WIDTH + 8., y, 100., 68.),
        Rect::new(x + WIDTH + 116., y, 100., 68.),
    ]
}

impl Chat {
    #[cfg(any(target_os = "android", test))]
    pub(crate) fn touch(
        &mut self,
        c: &mut crate::input::Controls,
        was_open: bool,
    ) -> Option<String> {
        let b = crate::viewport::bounds();
        let open = touch_buttons(b)[0];
        let r = editor_camera(b);
        let [_, send, cancel] = touch_buttons(r);
        if !was_open && !self.open() && !(c.pressed && open.contains(c.pointer)) {
            return None;
        }
        // 先消费触控，避免同一次点按还触发世界交互；Enter 已发送时也不能重新打开。
        let mut input = std::mem::take(c);
        input.pointer = editor_point(b, input.pointer);
        if !self.open() {
            if !was_open {
                self.draft = Some(String::new());
            }
        } else if input.back || input.right || input.pressed && cancel.contains(input.pointer) {
            self.close();
        } else if input.pressed && send.contains(input.pointer) {
            return self.edit("", false, true);
        } else if input.wheel != 0. {
            self.scroll(if input.wheel > 0. { 1 } else { -1 });
        } else if input.pressed {
            crate::panels::keyboard::refocus();
        }
        None
    }

    pub fn draw(&self, u: &Ui, placing: bool, keys: &Bindings) {
        let b = crate::viewport::bounds();
        if self.open() && crate::ui::touch_hints() {
            let r = editor_camera(b);
            set_camera(&crate::viewport::camera(r));
            self.draw_in(u, placing, r, keys);
            set_camera(&crate::viewport::camera(b));
        } else {
            self.draw_in(u, placing, b, keys);
        }
    }
    fn draw_in(&self, u: &Ui, placing: bool, b: Rect, keys: &Bindings) {
        let x = if self.open() && crate::ui::touch_hints() {
            touch_buttons(b)[1].x - WIDTH - 8.
        } else {
            b.x + 16.
        };
        let mut bottom = b.bottom() - 10.;
        if let Some(text) = &self.draft {
            if crate::ui::touch_hints() {
                crate::panels::keyboard::request();
                let [_, send, cancel] = touch_buttons(b);
                bottom = send.bottom();
                u.button(send, u.tr("发送", "Send"), true);
                u.button(cancel, u.tr("取消", "Cancel"), false);
            }
            let lines = wrap(text);
            let h = (lines.len().max(1) as f32 * LINE + 12.).max(if crate::ui::touch_hints() {
                68.
            } else {
                0.
            });
            bottom -= h;
            u.boxy(Rect::new(x, bottom, WIDTH, h), INK);
            let top = bottom + (h - lines.len().max(1) as f32 * LINE) * 0.5;
            let mut caret = vec2(x + 11., top + LINE * 0.5);
            for (i, line) in lines.iter().enumerate() {
                caret.y = top + (i as f32 + 0.5) * LINE;
                caret.x = label(u, line, x + 11., caret.y, PAPER);
            }
            if text.is_empty() {
                label(
                    u,
                    u.tr("输入消息…", "Type a message…"),
                    x + 17.,
                    caret.y,
                    MINT,
                );
            }
            if get_time().fract() < 0.65 {
                draw_rectangle(caret.x + 1., caret.y - 8., 2., 16., Color::from_hex(GOLD));
            }
            // Windows 输入法候选窗使用客户区像素，不能直接传游戏坐标。
            let pixel = (caret - vec2(b.x, b.y)) / vec2(b.w, b.h)
                * vec2(screen_width(), screen_height())
                * screen_dpi_scale();
            macroquad::miniquad::window::set_ime_position(pixel.x as i32, pixel.y as i32);
            bottom -= 26.;
            backdrop(x, bottom, 25.);
            let guide = u.gesture(
                "Enter 发送 · Esc 取消 · 滚轮回看",
                "Enter send · Esc cancel · Scroll",
                "输入消息 · 确认发送",
                "Type a message · Confirm to send",
            );
            u.text(guide, vec2(x + 131., bottom + 12.), 14, MINT, 245.);
            let n = units(text);
            u.text(
                &format!("{n}/{LIMIT}"),
                vec2(x + 302., bottom + 12.),
                14,
                if n == LIMIT { GOLD } else { PAPER },
                66.,
            );
        } else if crate::ui::touch_hints() {
            let [open, _, _] = touch_buttons(b);
            bottom = open.y;
            u.button(open, u.tr("聊天", "Chat"), false);
        } else {
            bottom -= 28.;
            u.boxy(Rect::new(x, bottom, 94., 28.), INK);
            u.text(
                &format!("{} {}", keys.label(Bind::Chat), u.tr("聊天", "Chat")),
                vec2(x + 47., bottom + 14.),
                15,
                MINT,
                82.,
            );
        }
        if placing {
            if self.open() {
                bottom -= 28.;
            }
            let left = if self.open() { x } else { x + 99. };
            u.boxy(Rect::new(left, bottom, 245., 28.), INK);
            u.text(
                u.gesture(
                    "按住 Alt + 右键放置",
                    "Hold Alt + right-click to place",
                    "更多 → 放置，再点按目标",
                    "More → Place, then tap a spot",
                ),
                vec2(left + 122., bottom + 14.),
                15,
                GOLD,
                229.,
            );
        }
        if self.offset > 0 {
            bottom -= 24.;
            backdrop(x, bottom, 24.);
            let text = format!(
                "{} {}",
                self.offset,
                u.gesture(
                    "条更新 · 向下滚动查看",
                    "newer · Scroll down",
                    "条更新 · 上滑查看",
                    "newer · Swipe up"
                )
            );
            u.text(
                &text,
                vec2(x + WIDTH * 0.5, bottom + 12.),
                14,
                MINT,
                WIDTH - 20.,
            );
        }
        let mut room = if self.open() { 8 } else { 4 };
        for msg in self.messages.iter().rev().skip(self.offset) {
            if !self.open() && msg.at.elapsed().as_secs() >= 12 {
                break;
            }
            let (prefix, tint) = match msg.sender.as_deref() {
                Some(name) => (name, PAPER),
                None => (u.tr("系统提示", "System"), GOLD),
            };
            let content = format!("[{prefix}] {}", msg.text);
            let lines = wrap(&content);
            if lines.len() > room
                || crate::ui::touch_hints()
                    && self.open()
                    && bottom - lines.len() as f32 * LINE < b.y + 8.
            {
                break;
            }
            room -= lines.len();
            let h = lines.len() as f32 * LINE + 5.;
            bottom -= h + 2.;
            backdrop(x, bottom, h);
            draw_rectangle(
                x,
                bottom,
                3.,
                h,
                Color::from_hex(if msg.sender.is_some() { MINT } else { GOLD }),
            );
            for (i, line) in lines.iter().enumerate() {
                label(
                    u,
                    line,
                    x + 11.,
                    bottom + 2. + (i as f32 + 0.5) * LINE,
                    tint,
                );
            }
        }
    }
}
