//! 新建世界时按界面语言给出默认名。自定义标题和已有存档不随语言切换改名。
use super::*;
const LIMIT: usize = 24;
pub(super) const FIELD: Rect = Rect::new(444., 136., 563., 54.);

#[derive(Default)]
pub(super) struct WorldName {
    value: String,
    pub focused: bool,
    selected: bool,
    pub missing: bool,
}
impl WorldName {
    pub fn new(en: bool) -> Self {
        Self {
            value: crate::save::default_title(en).into(),
            ..Default::default()
        }
    }
    pub fn title(&self) -> &str {
        self.value.trim()
    }
    fn append(&mut self, text: &str) {
        for ch in text.chars().filter(|c| !c.is_control()) {
            if self.selected {
                self.value.clear();
                self.selected = false;
            }
            if self.value.chars().count() >= LIMIT {
                break;
            }
            self.value.push(ch);
        }
        self.missing = self.title().is_empty();
    }
    pub fn focus(&mut self, yes: bool) {
        self.selected = yes && !self.focused;
        self.focused = yes;
        if yes {
            crate::panels::keyboard::refocus();
        }
    }
    // IME 提交汉字可能与回车同帧。此时只录入文字，不提交创建。
    pub fn input(&mut self) -> bool {
        let typed: String = std::iter::from_fn(get_char_pressed)
            .filter(|c| !c.is_control())
            .collect();
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        if crate::input::shortcut_pressed(KeyCode::A) {
            self.selected = true;
        } else if self.selected && crate::input::copy_selection(&self.value) {
            if crate::input::command_pressed(KeyCode::X) {
                self.value.clear();
                self.selected = false;
                self.missing = true;
            }
        } else if crate::input::shortcut_pressed(KeyCode::V) {
            if let Some(t) = macroquad::miniquad::window::clipboard_get() {
                self.append(t.trim());
            }
        } else if is_key_pressed(KeyCode::Backspace) || is_key_pressed(KeyCode::Delete) {
            if self.selected {
                self.value.clear();
                self.selected = false;
            } else {
                self.value.pop();
            }
            self.missing = self.title().is_empty();
        } else if !ctrl && !typed.is_empty() {
            self.append(&typed);
            return true;
        }
        false
    }
    pub fn draw(&self, u: &Ui) {
        u.text(
            u.tr("存档名称", "Save name"),
            vec2(350., 163.),
            21,
            GOLD,
            162.,
        );
        let composing = if self.focused {
            let value = if self.selected { "" } else { &self.value };
            crate::panels::keyboard::centered(u.font, FIELD.center() - vec2(29., 0.), value, 22, 474.)
        } else {
            None
        };
        u.boxy(
            FIELD,
            if self.missing {
                0x793f42
            } else if self.focused {
                0x327969
            } else {
                0x265764
            },
        );
        let text = if let Some(label) = composing {
            label
        } else if self.value.is_empty() {
            u.tr("请输入存档名称", "Enter a save name").into()
        } else if self.focused && !self.selected {
            format!("{}|", self.value)
        } else {
            self.value.clone()
        };
        u.text(
            &text,
            FIELD.center() - vec2(29., 0.),
            22,
            if self.selected { GOLD } else { PAPER },
            474.,
        );
        u.text(
            &format!("{}/{LIMIT}", self.value.chars().count()),
            vec2(968., 164.),
            15,
            MINT,
            64.,
        );
    }
}
#[test]
fn default_replace_trim_and_limit() {
    assert_eq!(WorldName::new(true).title(), "New World");
    let mut n = WorldName::new(false);
    assert_eq!(n.title(), "新的世界");
    n.selected = true;
    n.append("  海风 2026\n ");
    assert_eq!(n.title(), "海风 2026");
    n.selected = true;
    n.append("  ");
    assert!(n.missing);
    n.selected = true;
    n.append(&"岛".repeat(40));
    assert_eq!(n.title().chars().count(), LIMIT);
}
