//! 首页联机表单。只保留临时输入，切换界面即清除密码。
use super::screen::{CLOSE, header, portrait};
use super::*;

#[derive(Default)]
pub struct Fields {
    // 局内只能开放眼前的世界。保留显示信息，不复制背包或世界快照。
    live: Option<(String, Profile)>,
    limit_offset: usize,
    host_pass: String,
    join_pass: String,
    addr: String,
    focus: usize,
    save: usize,
    host: usize,
    join: usize,
    pub error: String,
}
pub enum Connect {
    None,
    Back,
    Host(u64, String),
    OpenCurrent(String),
    Join(String, String),
}
const LESS: Rect = Rect::new(765., 67., 46., 44.);
const MORE: Rect = Rect::new(914., 67., 46., 44.);
impl Fields {
    pub fn limit(&self) -> usize {
        crate::room::CAPACITY - self.limit_offset
    }
    fn host_action(&self, entries: &[Entry]) -> Option<Connect> {
        if self.live.is_some() {
            return Some(Connect::OpenCurrent(self.host_pass.clone()));
        }
        entries
            .get(self.save)
            .filter(|e| !e.spirit)
            .map(|e| Connect::Host(e.id, self.host_pass.clone()))
    }
}
const INPUTS: [Rect; 3] = [row(185., 420.), row(665., 226.), row(665., 420.)];
const START: [Rect; 2] = [row(185., 526.), row(665., 526.)];
const STEPS: [Rect; 3] = [row(185., 226.), row(185., 323.), row(665., 323.)];
const fn row(x: f32, y: f32) -> Rect {
    Rect::new(x, y, 430., 52.)
}
fn arrows(r: Rect) -> [Rect; 2] {
    [
        Rect::new(r.x, r.y, 52., 52.),
        Rect::new(r.x + r.w - 52., r.y, 52., 52.),
    ]
}
impl Front {
    pub fn online_here(&mut self, d: &Island) {
        self.show(Page::Network);
        let host = self
            .book
            .heroes
            .iter()
            .position(|p| p.id == d.profile)
            .unwrap_or(self.selected);
        self.net = Fields {
            live: Some((
                d.slot_title().into(),
                Profile {
                    id: d.profile,
                    name: d.name.clone(),
                    character: d.character,
                },
            )),
            host,
            join: host,
            ..Default::default()
        };
    }
    pub fn online(&mut self, entries: &[Entry]) {
        self.show(Page::Network);
        let save = entries.iter().position(|e| !e.spirit).unwrap_or(0);
        self.select_last(0);
        let join = self.selected;
        self.select_last(entries.get(save).map_or(0, |e| e.id));
        self.net = Fields {
            save,
            host: self.selected,
            join,
            ..Default::default()
        };
    }
    pub fn network(&mut self, entries: &[Entry], c: &Controls) -> Connect {
        let hit = |r: Rect| c.pressed && r.contains(c.pointer);
        if c.back || c.right || hit(CLOSE) {
            self.net = Default::default();
            return Connect::Back;
        }
        let n = self.book.heroes.len();
        if n == 0 {
            return Connect::Back;
        }
        let f = &mut self.net;
        if c.pressed {
            f.error.clear();
            if hit(LESS) {
                f.limit_offset = (f.limit_offset + 1).min(crate::room::CAPACITY - 2);
            }
            if hit(MORE) {
                f.limit_offset = f.limit_offset.saturating_sub(1);
            }
            f.focus = INPUTS.iter().position(|&r| hit(r)).map_or(0, |i| i + 1);
            if f.focus != 0 {
                crate::panels::keyboard::refocus();
            }
            for (i, r) in STEPS.into_iter().enumerate() {
                if f.live.is_some() && i < 2 {
                    continue;
                }
                let [a, b] = arrows(r);
                if !hit(a) && !hit(b) {
                    continue;
                }
                let len = if i == 0 { entries.len() } else { n };
                if len == 0 {
                    continue;
                }
                let v = match i {
                    0 => &mut f.save,
                    1 => &mut f.host,
                    _ => &mut f.join,
                };
                *v = (*v + if hit(a) { len - 1 } else { 1 }) % len;
                if i == 0 {
                    let id = self
                        .book
                        .islands
                        .get(&entries[f.save].id)
                        .copied()
                        .unwrap_or(self.book.last);
                    f.host = self
                        .book
                        .heroes
                        .iter()
                        .position(|p| p.id == id)
                        .unwrap_or(0);
                }
            }
        }
        if is_key_pressed(KeyCode::Tab) {
            f.focus = f.focus % 3 + 1;
            crate::panels::keyboard::refocus();
        }
        if is_key_pressed(KeyCode::Enter) {
            f.focus = 0
        }
        let addr = f.focus == 2;
        let field = match f.focus {
            1 => Some(&mut f.host_pass),
            2 => Some(&mut f.addr),
            3 => Some(&mut f.join_pass),
            _ => None,
        };
        if let Some(t) = field {
            if is_key_pressed(KeyCode::Backspace) {
                t.pop();
            }
            let paste = is_key_down(KeyCode::LeftControl) && is_key_pressed(KeyCode::V);
            let mut chars = String::new();
            while let Some(ch) = get_char_pressed() {
                chars.push(ch)
            }
            if paste && let Some(s) = macroquad::miniquad::window::clipboard_get() {
                chars = s.trim().into();
                t.clear();
            }
            for ch in chars.chars() {
                if if addr {
                    t.len() < 21 && (ch.is_ascii_digit() || ".:".contains(ch))
                } else {
                    t.len() < 32 && ch.is_ascii_graphic()
                } {
                    t.push(ch)
                }
            }
        }
        if hit(START[0]) {
            if let Some(action) = f.host_action(entries) {
                self.selected = f.host;
                return action;
            }
            f.error = "请先选择可游玩的存档 / Select a playable save".into();
        }
        if hit(START[1]) {
            self.selected = f.join;
            return Connect::Join(f.addr.clone(), f.join_pass.clone());
        }
        Connect::None
    }
    pub fn draw_network(&self, entries: &[Entry], u: &Ui, tex: &Texture2D) {
        let f = &self.net;
        header(
            u,
            if f.live.is_some() {
                u.tr("开放局域网游戏", "Open to LAN")
            } else {
                u.tr("联机游戏", "LAN multiplayer")
            },
        );
        u.text(
            u.tr("房间人数上限", "Player limit"),
            vec2(662., 90.),
            18,
            MINT,
            185.,
        );
        u.button(LESS, "−", false);
        u.button(MORE, "+", false);
        u.text(&f.limit().to_string(), vec2(862., 90.), 22, GOLD, 75.);
        if f.focus != 0 {
            crate::panels::keyboard::request();
        }
        for i in 0..2 {
            let r = START[i];
            let x = r.center().x;
            u.boxy(Rect::new(r.x - 13., 130., 456., 468.), 0x103745);
            u.text(
                if i == 0 {
                    u.tr("创建房间", "Host a game")
                } else {
                    u.tr("加入房间", "Join a game")
                },
                vec2(x, 161.),
                25,
                GOLD,
                398.,
            );
            u.text(
                if i == 0 {
                    if f.live.is_some() {
                        u.tr("当前存档", "Current save")
                    } else {
                        u.tr("本地存档", "Local save")
                    }
                } else {
                    u.tr("房主局域网地址", "Host IPv4 address")
                },
                vec2(x, 205.),
                18,
                MINT,
                398.,
            );
            u.text(u.tr("登岛角色", "Character"), vec2(x, 302.), 18, MINT, 398.);
            u.text(
                if i == 0 {
                    u.tr("设置房间密码", "Set password")
                } else {
                    u.tr("输入房间密码", "Enter password")
                },
                vec2(x, 399.),
                18,
                MINT,
                398.,
            );
            u.text(
                if i == 0 {
                    u.tr(
                        "密码为 6–32 位英文、数字或符号",
                        "6–32 ASCII characters, no spaces",
                    )
                } else {
                    u.tr("角色物品保存在房主的岛上", "Items stay on the host island")
                },
                vec2(x, 499.),
                16,
                MINT,
                396.,
            );
            u.button(
                r,
                if i == 0 {
                    if f.live.is_some() {
                        u.tr("开放当前世界", "Host current world")
                    } else {
                        u.tr("开启局域网并登岛", "Host and play")
                    }
                } else {
                    u.tr("申请加入", "Request to join")
                },
                true,
            );
        }
        for (i, r) in STEPS.into_iter().enumerate() {
            u.boxy(r, INK);
            if let Some((name, h)) = &f.live
                && i < 2
            {
                if i == 0 {
                    u.text(name, r.center(), 21, PAPER, 400.);
                } else {
                    portrait(tex, r.center() - vec2(123., 0.), h.character, 50.);
                    u.text(&h.name, r.center() + vec2(20., 0.), 20, GOLD, 227.);
                }
                continue;
            }
            let [a, b] = arrows(r);
            u.button(a, "<", false);
            u.button(b, ">", false);
            if i == 0 {
                let label = entries.get(f.save).map_or_else(
                    || u.tr("请先创建存档", "Create a save first").into(),
                    |e| {
                        format!(
                            "{} / {}   {}{}",
                            f.save + 1,
                            entries.len(),
                            e.name,
                            if e.spirit {
                                u.tr(" · 只读", " · read only")
                            } else {
                                ""
                            }
                        )
                    },
                );
                u.text(&label, r.center(), 20, PAPER, 305.);
            } else if let Some(h) = self.book.heroes.get(if i == 1 { f.host } else { f.join }) {
                portrait(tex, r.center() - vec2(123., 0.), h.character, 50.);
                u.text(&h.name, r.center() + vec2(20., 0.), 20, GOLD, 227.);
            }
        }
        for (i, r) in INPUTS.into_iter().enumerate() {
            let value = match i {
                0 => "*".repeat(f.host_pass.len()),
                1 => f.addr.clone(),
                _ => "*".repeat(f.join_pass.len()),
            };
            let active = f.focus == i + 1;
            u.boxy(r, if active { 0x296b6d } else { INK });
            let label = if active {
                format!("{value}|")
            } else if i == 1 && value.is_empty() {
                "192.168.1.10".into()
            } else {
                value
            };
            u.text(
                &label,
                r.center(),
                20,
                if active { GOLD } else { PAPER },
                400.,
            );
        }
        u.text(
            if f.error.is_empty() && f.live.is_some() {
                u.tr(
                    "开放后继续当前游戏，菜单不再暂停世界。离开他人的房间后会回到本岛。",
                    "Hosting keeps this world running. Leaving another room returns you here.",
                )
            } else if f.error.is_empty() {
                u.tr(
                    "连接同一个局域网，房主确认后即可登岛",
                    "Use the same LAN and wait for the host to approve joining",
                )
            } else {
                &f.error
            },
            vec2(640., 633.),
            18,
            GOLD,
            914.,
        );
    }
}

#[test]
fn in_game_host_never_selects_a_disk_save() {
    let mut f = Front::demo();
    let d = Island {
        id: 79,
        title: "山海".into(),
        profile: 2,
        name: "阿澈".into(),
        character: 1,
        ..Default::default()
    };
    let list = [Entry {
        id: 5,
        seed: 5,
        rules: d.rules,
        name: "其他存档".into(),
        spirit: false,
        time: 0.,
        character: 2,
    }];
    f.online_here(&d);
    let (title, hero) = f.net.live.as_ref().unwrap();
    assert_eq!((title.as_str(), hero.id), ("山海", 2));
    assert_eq!(f.net.join, 1);
    assert!(matches!(
        f.net.host_action(&list),
        Some(Connect::OpenCurrent(_))
    ));
    assert!(matches!(
        f.net.host_action(&[]),
        Some(Connect::OpenCurrent(_))
    ));
    f.online(&list);
    assert!(matches!(
        f.net.host_action(&list),
        Some(Connect::Host(5, _))
    ));
    assert!(f.net.host_action(&[]).is_none());
}
