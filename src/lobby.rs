//! 选角与命名只修改草稿。外层收到 Start 后提交草稿，Continue 则退回首页或当前角色列表。
mod names;
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultAction {
    None,
    Start,
    Continue,
    Tap,
}

#[derive(Default)]
pub struct Lobby {
    pub name: String,
    pub character: usize,
    pub en: bool,
    editing: bool,
    focused: bool,
    invalid: bool,
    refusal: Option<bool>,
    selected: bool,
    wait_for_release: bool,
}

const MAX_NAME: usize = 12;
const LANG: Rect = rect(1090., 28., 152., 44.);
const RESUME: Rect = rect(340., 522., 288., 62.);
const BACK: Rect = rect(340., 522., 164., 62.);
const PLAY: Rect = rect(528., 522., 412., 62.);
const RANDOM: Rect = rect(558., 395., 158., 48.);
const PASTE: Rect = rect(730., 395., 102., 48.);
const ERASE: Rect = rect(846., 395., 94., 48.);
const FIELD: Rect = rect(558., 306., 382., 70.);
const INK: u32 = 0x123644;
const GOLD: u32 = 0xffcd69;
const PAPER: u32 = 0xfff1cd;
const MINT: u32 = 0x95e2c7;
const PALETTES: [u32; 4] = [0x89cfc0, 0xdea172, 0xbad887, 0x94b6d8];
const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}
const NEXT: Rect = rect(652., 522., 288., 62.);
fn card(i: usize, chosen: usize) -> Rect {
    rect(
        250. + 200. * i as f32,
        if i == chosen { 226. } else { 238. },
        180.,
        226.,
    )
}
fn inset(r: Rect, d: f32) -> Rect {
    rect(r.x + d, r.y + d, r.w - 2. * d, r.h - 2. * d)
}
fn color(hex: u32) -> Color {
    Color::from_hex(hex)
}

impl Lobby {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn rejected(&mut self, storage: bool) {
        self.naming();
        self.invalid = true;
        self.refusal = Some(storage);
    }
    pub fn naming(&mut self) {
        self.refusal = None;
        self.editing = true;
        self.focused = !crate::ui::touch_hints();
        self.invalid = false;
        self.selected = !self.name.is_empty();
        self.wait_for_release = true;
    }
    fn tr(&self, zh: &'static str, en: &'static str) -> &'static str {
        if self.en { en } else { zh }
    }
    // 按 Unicode 字符而不是 UTF-8 字节计数，避免截断汉字；拒绝换行和控制字符。
    fn append(&mut self, c: char) {
        if !(c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '·' | '\'')) {
            return;
        }
        if self.selected {
            self.name.clear();
            self.selected = false;
        }
        if self.name.chars().count() < MAX_NAME
            && !(c == ' ' && (self.name.is_empty() || self.name.ends_with(' ')))
        {
            self.name.push(c);
            self.invalid = false;
        }
    }
    fn erase(&mut self) {
        if self.selected {
            self.name.clear();
            self.selected = false;
        } else {
            self.name.pop();
        }
        self.invalid = false;
    }
    fn randomize(&mut self) {
        self.name = names::hero(self.en, &self.name).to_owned();
        self.selected = true;
        self.invalid = false;
    }
    pub fn update(&mut self, pointer: Vec2, pressed: bool) -> ResultAction {
        use ResultAction::*;
        let hit = |r: Rect| pressed && r.contains(pointer);
        let enter = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter);
        let held = is_key_down(KeyCode::Enter) || is_key_down(KeyCode::KpEnter);
        // 切页的数字、回车、粘贴快捷键均不可落入名字框；同一次按下只处理一个动作。
        let text: String = std::iter::from_fn(get_char_pressed)
            .filter(|c| !c.is_control())
            .take(256)
            .collect();
        if self.wait_for_release {
            if held || pressed || is_mouse_button_down(MouseButton::Left) {
                return None;
            }
            self.wait_for_release = false;
        }
        if self.editing && pressed && crate::ui::touch_hints() {
            self.focused = hit(FIELD);
            if self.focused {
                crate::panels::keyboard::refocus();
            }
        }
        if hit(LANG) || is_key_pressed(KeyCode::F2) {
            self.en = !self.en;
            return Tap;
        }
        if !self.editing {
            if hit(RESUME)
                || is_key_pressed(KeyCode::C)
                || is_key_pressed(KeyCode::Escape)
                || is_mouse_button_pressed(MouseButton::Right)
            {
                self.wait_for_release = true;
                return Continue;
            }
            if hit(NEXT) || enter {
                self.naming();
                return Tap;
            }
            let keys = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4];
            for (i, key) in keys.into_iter().enumerate() {
                if hit(card(i, self.character)) || is_key_pressed(key) {
                    self.character = i;
                    return Tap;
                }
            }
            let step = is_key_pressed(KeyCode::Right) as usize
                + 3 * is_key_pressed(KeyCode::Left) as usize;
            if step != 0 {
                self.character = (self.character + step) % 4;
                return Tap;
            }
            return None;
        }
        if hit(BACK)
            || is_key_pressed(KeyCode::Escape)
            || is_mouse_button_pressed(MouseButton::Right)
        {
            self.editing = false;
            self.wait_for_release = true;
            return Tap;
        }
        if hit(RANDOM) || is_key_pressed(KeyCode::F3) {
            self.randomize();
            return Tap;
        }
        let ctrl = [
            KeyCode::LeftControl,
            KeyCode::RightControl,
            KeyCode::LeftSuper,
            KeyCode::RightSuper,
        ]
        .into_iter()
        .any(is_key_down);
        if hit(PASTE) || (ctrl && is_key_pressed(KeyCode::V)) || crate::input::command_pressed(KeyCode::V) {
            if let Some(s) = macroquad::miniquad::window::clipboard_get() {
                for c in s.trim().chars().take(256) {
                    self.append(c);
                }
            }
            return Tap;
        }
        if (ctrl && is_key_pressed(KeyCode::A)) || crate::input::command_pressed(KeyCode::A) {
            self.selected = true;
            return Tap;
        }
        if self.focused && self.selected && crate::input::copy_selection(&self.name) {
            if crate::input::command_pressed(KeyCode::X) {
                self.erase();
            }
            return Tap;
        }
        if hit(ERASE) || is_key_pressed(KeyCode::Backspace) {
            self.erase();
            return Tap;
        }
        if hit(FIELD) {
            self.selected = false;
        }
        // 输入法同帧提交文字时，回车属于候选词确认，不能顺便开始游戏。
        if self.focused && !ctrl && !text.is_empty() {
            for c in text.chars() {
                self.append(c);
            }
            return None;
        }
        if enter || hit(PLAY) {
            self.name.truncate(self.name.trim_end().len());
            if !self.name.chars().any(char::is_alphanumeric) {
                self.invalid = true;
                self.focused = true;
                return Tap;
            }
            self.editing = false;
            self.wait_for_release = true;
            return Start;
        }
        None
    }

    pub fn draw(&self, font: &Font, people: &Texture2D, pointer: Vec2, t: f32, adding: bool) {
        let ui = Ui { font, pointer };
        let id = self.character.min(3);
        crate::viewport::veil(Color::new(0.015, 0.105, 0.145, 0.43));
        ui.button(LANG, self.tr("English", "简体中文"), PAPER, 18);
        let title = if self.editing {
            self.tr("为角色取名", "Name your islander")
        } else {
            self.tr("潮 生 岛", "TIDE ISLE")
        };
        let size = if self.editing { 52 } else { 72 };
        ui.label(title, 640., 109., size, INK);
        ui.label(title, 640., 103., size, PAPER);
        let caption = if self.editing {
            self.tr("02   /   岛民登记", "02   /   ISLAND REGISTRY")
        } else {
            self.tr("01   /   选择你的角色", "01   /   CHOOSE YOUR ISLANDER")
        };
        ui.label(caption, 640., 170., 19, 0xffffff);
        let hint = if !self.editing {
            let labels = if self.en {
                [
                    "Young man",
                    "Bearded man",
                    "Blonde woman",
                    "Dark-haired woman",
                ]
            } else {
                ["普通男性", "大胡子男性", "金发女性", "黑发女性"]
            };
            for (i, label) in labels.into_iter().enumerate() {
                let r = card(i, id);
                let x = r.x + r.w / 2.;
                let selected = id == i;
                frame(
                    r,
                    if selected {
                        GOLD
                    } else if r.contains(pointer) {
                        0xffffff
                    } else {
                        PAPER
                    },
                );
                portrait(people, rect(r.x + 8., r.y + 8., 164., 156.), i, selected, t);
                ui.label(label, x, r.y + 194., if self.en { 16 } else { 21 }, INK);
                if selected {
                    let y = r.y - 12. + (t * 3.).sin() * 3.;
                    draw_triangle(
                        vec2(x - 10., y - 9.),
                        vec2(x + 10., y - 9.),
                        vec2(x, y + 1.),
                        color(GOLD),
                    );
                }
            }
            ui.button(
                RESUME,
                if crate::ui::touch_hints() {
                    if adding {
                        self.tr("返回选角", "Characters")
                    } else {
                        self.tr("返回首页", "Title")
                    }
                } else if adding {
                    self.tr("返回选角 [C]", "Characters [C]")
                } else {
                    self.tr("返回首页 [Esc]", "Title [Esc]")
                },
                MINT,
                22,
            );
            ui.button(NEXT, self.tr("下一步", "Next"), GOLD, 24);
            if adding {
                self.tr(
                    "每座岛的背包、装备和进度分别保存",
                    "Inventory, equipment and progress are saved per island",
                )
            } else if crate::ui::touch_hints() {
                self.tr("点按角色，再点下一步", "Tap a character, then tap Next")
            } else {
                self.tr(
                    "点击角色或按 1 - 4 选择    /    Enter 下一步",
                    "Click a card or press 1 - 4 to choose    /    Enter to proceed",
                )
            }
        } else {
            let composing = if self.focused {
                let value = if self.selected { "" } else { &self.name };
                crate::panels::keyboard::centered(font, FIELD.center(), value, 26, 350.)
            } else {
                None
            };
            frame(rect(308., 220., 664., 260.), PAPER);
            portrait(people, rect(330., 242., 202., 216.), id, true, t);
            ui.label(self.tr("岛民姓名", "Islander name"), 643., 271., 23, INK);
            ui.label(
                &format!("{} / {}", self.name.chars().count(), MAX_NAME),
                902.,
                272.,
                17,
                INK,
            );
            panel(
                inset(FIELD, -3.),
                if self.invalid { 0xc45542 } else { 0x317974 },
            );
            panel(FIELD, if self.selected { 0xb1ead7 } else { 0xfffcf0 });
            let text = if let Some(label) = &composing {
                label.as_str()
            } else if self.name.is_empty() {
                self.tr("输入名字或随机生成", "Type a name or roll one")
            } else {
                &self.name
            };
            let size = if self.name.is_empty() && composing.is_none() { 21 } else { 26 };
            let tint = if self.name.is_empty() && composing.is_none() { 0x758581 } else { INK };
            ui.fitted_label(text, 749., 340., size, tint, 350.);
            if self.focused && composing.is_none() && !self.selected && (t * 5.).sin() > 0. {
                let width = measure_text(&self.name, Some(font), size, 1.).width;
                draw_rectangle(
                    if self.name.is_empty() {
                        573.
                    } else {
                        754. + width * 0.5
                    },
                    325.,
                    2.,
                    32.,
                    color(INK),
                );
            }
            ui.button(RANDOM, self.tr("随机名字", "Random"), MINT, 18);
            ui.button(PASTE, self.tr("粘贴", "Paste"), 0xfadf9f, 18);
            ui.button(ERASE, self.tr("退格", "Erase"), 0xfadf9f, 18);
            ui.button(BACK, self.tr("返回", "Back"), PAPER, 21);
            ui.button(
                PLAY,
                if adding {
                    self.tr("创建角色", "Create character")
                } else {
                    self.tr("下一步 · 世界设定", "Next · World settings")
                },
                GOLD,
                24,
            );
            if self.invalid && self.refusal == Some(true) {
                self.tr(
                    "无法保存角色，请检查存储空间",
                    "Cannot save character. Check storage.",
                )
            } else if self.invalid && self.refusal == Some(false) {
                self.tr(
                    "该名字与外观已使用或名字无效，请更换名字",
                    "Duplicate character or invalid name. Try another.",
                )
            } else if self.invalid {
                self.tr(
                    "请先输入名字，至少包含一个汉字、字母或数字",
                    "Please enter at least one letter or number.",
                )
            } else if crate::ui::touch_hints() {
                self.tr(
                    "点按姓名框输入，最多 12 个字符，也可随机生成",
                    "Tap to enter up to 12 characters, or tap Random",
                )
            } else if cfg!(target_os = "macos") {
                self.tr(
                    "最多 12 个字符    /    Cmd + V 粘贴    /    回车确认",
                    "Up to 12 characters    /    Cmd + V to paste    /    Return to confirm",
                )
            } else {
                self.tr(
                    "最多 12 个字符    /    Ctrl + V 粘贴    /    Enter 确认",
                    "Up to 12 characters    /    Ctrl + V to paste    /    Enter to confirm",
                )
            }
        };
        let w = measure_text(hint, Some(font), 18, 1.).width + 48.;
        panel(rect(640. - w * 0.5, 620., w, 42.), INK);
        ui.label(
            hint,
            640.,
            640.,
            18,
            if self.editing && self.invalid {
                GOLD
            } else {
                PAPER
            },
        );
    }
}

// 像素阶梯角和底边阴影；全部热区与绘制共用设计坐标。
fn panel(r: Rect, hex: u32) {
    let c = color(hex);
    draw_rectangle(r.x + 6., r.y, r.w - 12., r.h, c);
    draw_rectangle(r.x + 2., r.y + 3., r.w - 4., r.h - 6., c);
    draw_rectangle(r.x, r.y + 6., r.w, r.h - 12., c);
}
fn frame(r: Rect, hex: u32) {
    let mut edge = inset(r, -4.);
    edge.h += 4.;
    panel(edge, INK);
    panel(r, hex);
    draw_rectangle(
        r.x + 8.,
        r.y + 2.,
        r.w - 16.,
        2.,
        Color::new(1., 1., 1., 0.43),
    );
}
fn portrait(people: &Texture2D, r: Rect, i: usize, active: bool, t: f32) {
    panel(r, PALETTES[i]);
    let x = r.x + r.w * 0.5;
    let y = r.y + r.h - 11.;
    draw_circle(
        x,
        r.y + r.h * 0.48,
        r.w * 0.39,
        Color::new(1., 1., 0.9, 0.27),
    );
    let s = if r.h > 180. { 4.8 } else { 3.5 };
    draw_ellipse(
        x,
        y,
        9. * s,
        2.4 * s,
        0.,
        Color::new(0.04, 0.14, 0.18, 0.38),
    );
    let step = if active {
        [0., 1., 0., 2.][(t * 3.) as usize % 4]
    } else {
        0.
    };
    draw_texture_ex(
        people,
        x - 16. * s,
        y - 38. * s,
        WHITE,
        DrawTextureParams {
            source: Some(rect(step * 32., i as f32 * 40., 32., 40.)),
            dest_size: Some(vec2(32., 40.) * s),
            ..Default::default()
        },
    );
}
struct Ui<'a> {
    font: &'a Font,
    pointer: Vec2,
}
impl Ui<'_> {
    fn label(&self, s: &str, x: f32, y: f32, size: u16, hex: u32) {
        self.fitted_label(s, x, y, size, hex, f32::INFINITY);
    }
    fn fitted_label(&self, s: &str, x: f32, y: f32, size: u16, hex: u32, width: f32) {
        let d = measure_text(s, Some(self.font), size, 1.);
        let scale = (width / d.width.max(1.)).min(1.);
        draw_text_ex(
            s,
            (x - d.width * scale * 0.5).round(),
            (y + d.offset_y * scale * 0.5).round(),
            TextParams {
                font: Some(self.font),
                font_size: size,
                font_scale: scale,
                color: color(hex),
                ..Default::default()
            },
        );
    }
    fn button(&self, r: Rect, s: &str, hex: u32, size: u16) {
        frame(
            r,
            if r.contains(self.pointer) {
                0xffffff
            } else {
                hex
            },
        );
        self.label(s, r.x + r.w * 0.5, r.y + r.h * 0.5 - 1., size, INK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_limit_and_backspace() {
        let mut lobby = Lobby::new();
        for c in "  潮\n生  岛0123456789".chars() {
            lobby.append(c);
        }
        assert_eq!(lobby.name, "潮生 岛01234567");
        lobby.selected = true;
        lobby.append('星');
        lobby.append('野');
        lobby.erase();
        assert_eq!(lobby.name, "星");
    }
}
