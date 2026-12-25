//! 本地聊天栏。输入草稿与历史只属于本次会话，不写入世界存档。
//! 联机仅发送 clean 后的正文；发送人由房主按席位决定，不能由正文指定。
use crate::input::{Bind, Bindings};
use macroquad::prelude::*;
use std::{collections::VecDeque, time::Instant};

mod panel;
#[cfg(test)]
mod tests;

const LIMIT: usize = 80;
const HISTORY: usize = 64;

// 沿用「40 个中文字 / 80 个英文字符」双宽预算，不按 UTF-8 字节截断。
fn cost(ch: char) -> usize {
    if ch.is_ascii() { 1 } else { 2 }
}
fn units(s: &str) -> usize {
    s.chars().map(cost).sum()
}
fn printable(ch: char) -> bool {
    !ch.is_control()
        && !matches!(ch, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
}
fn append(text: &mut String, input: &str) {
    let mut remaining = LIMIT.saturating_sub(units(text));
    for ch in input.chars().filter(|&c| printable(c)) {
        if cost(ch) > remaining {
            break;
        }
        text.push(ch);
        remaining -= cost(ch);
    }
}
pub fn clean(text: &str) -> String {
    let mut out = String::new();
    append(&mut out, text.trim());
    out.trim().to_owned()
}

struct Message {
    sender: Option<String>,
    text: String,
    at: Instant,
}

#[derive(Default)]
pub struct Chat {
    draft: Option<String>,
    messages: VecDeque<Message>,
    // 按整条消息回翻，避免屏幕顶端出现不知道是谁发出的半句。
    offset: usize,
}
impl Chat {
    /// 仅用于预览脚本；无需模拟键盘或改变系统输入法。
    pub fn preview(&mut self, draft: &str) {
        self.draft = Some(clean(draft));
        self.offset = 0;
    }
    pub fn open(&self) -> bool {
        self.draft.is_some()
    }
    pub fn player(&mut self, name: &str, text: &str) {
        let mut label: String = clean(name)
            .chars()
            .filter(|&c| !matches!(c, '[' | ']'))
            .take(12)
            .collect();
        if label.trim().is_empty() {
            label = "?".into();
        }
        self.push(Some(label), clean(text));
    }
    pub fn system(&mut self, text: &str) {
        self.push(None, clean(text));
    }
    fn push(&mut self, sender: Option<String>, text: String) {
        if text.is_empty() {
            return;
        }
        if self.messages.len() == HISTORY {
            self.messages.pop_front();
        }
        self.messages.push_back(Message {
            sender,
            text,
            at: Instant::now(),
        });
        // 翻阅旧记录时收到新消息，固定读者正在看的最后一条。
        if self.offset != 0 {
            self.scroll(1);
        }
    }
    fn scroll(&mut self, delta: isize) {
        self.offset = self
            .offset
            .saturating_add_signed(delta)
            .min(self.messages.len().saturating_sub(1));
    }
    fn close(&mut self) {
        self.draft = None;
        self.offset = 0;
    }
    fn edit(&mut self, chars: &str, erase: bool, send: bool) -> Option<String> {
        let draft = self.draft.as_mut()?;
        if chars.chars().any(printable) {
            // Windows 的 miniquad 按顺序投递 IME 结果。与候选词同帧的回车只确认输入。
            append(draft, chars);
        } else if erase {
            draft.pop();
        } else if send {
            let text = clean(draft);
            self.close();
            return (!text.is_empty()).then_some(text);
        }
        None
    }
    /// 仅主场景响应聊天键；不消费其他页（背包搜索、起名、联机等）的字符队列。
    pub fn input(&mut self, enabled: bool, keys: &Bindings) -> Option<String> {
        if !enabled {
            self.close();
            return None;
        }
        if !self.open() {
            if is_key_pressed(keys.code(Bind::Chat)) {
                while get_char_pressed().is_some() {}
                macroquad::miniquad::window::set_ime_enabled(true);
                self.draft = Some(String::new());
            }
            return None;
        }
        let chars: String = std::iter::from_fn(get_char_pressed).collect();
        if is_key_pressed(KeyCode::Escape) {
            self.close();
            return None;
        }
        let wheel = mouse_wheel().1;
        if wheel > 0. || is_key_pressed(KeyCode::PageUp) {
            self.scroll(1);
        } else if wheel < 0. || is_key_pressed(KeyCode::PageDown) {
            self.scroll(-1);
        }
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        if ctrl && is_key_pressed(KeyCode::V) {
            if let Some(paste) = macroquad::miniquad::window::clipboard_get() {
                self.edit(&paste, false, false);
            }
            return None;
        }
        self.edit(
            &chars,
            is_key_pressed(KeyCode::Backspace),
            is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter),
        )
    }
}
