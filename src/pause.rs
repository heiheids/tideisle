//! 游戏菜单与新岛设置。这里只产生动作，不直接读写存档或操作网络。
mod world_name;
use crate::{
    input::Controls,
    rules::{ALL, Mode},
    save::Island,
    ui::{GOLD, INK, MINT, PAPER, Ui},
};
use macroquad::prelude::*;
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum Screen {
    #[default]
    Closed,
    Menu,
    Leave,
    Milestones,
    Setup,
}
#[derive(Default)]
pub struct Pause {
    pub screen: Screen,
    pub mode: Mode,
    pub challenge: bool,
    pub seed: String,
    pub error: bool,
    pub copied: bool,
    seed_focused: bool,
    name: world_name::WorldName,
}
#[derive(Debug, PartialEq)]
pub enum Action {
    Stay,
    Settings,
    CopySeed,
    Help,
    Network,
    Challenge,
    Return(bool),
    Quit,
    Start(u64),
}
fn row(i: usize) -> Rect {
    Rect::new(435., 198. + i as f32 * 66., 410., 52.)
}
fn card(i: usize) -> Rect {
    Rect::new(254. + 195. * i as f32, 241., 186., 58.)
}
const ROLL: Rect = Rect::new(846., 406., 161., 55.);
const COPY: Rect = Rect::new(792., 151., 109., 33.);
const FIELD: Rect = Rect::new(273., 406., 560., 55.);
const BACK: Rect = Rect::new(273., 511., 183., 54.);
const START: Rect = Rect::new(670., 511., 337., 54.);
const CHALLENGE: Rect = Rect::new(469., 511., 190., 54.);
const MILESTONES: Rect = Rect::new(435., 588., 410., 44.);
pub fn random() -> String {
    let mut bytes = [0; 8];
    getrandom::fill(&mut bytes)
        .map(|_| u64::from_le_bytes(bytes).to_string())
        .unwrap_or_else(|_| macroquad::miniquad::date::now().to_bits().to_string())
}
impl Pause {
    pub fn title(&self) -> &str {
        self.name.title()
    }
    pub fn setup(&mut self, en: bool) {
        self.name = world_name::WorldName::new(en);
        self.screen = Screen::Setup;
        self.seed_focused = false;
        self.seed = random();
        self.mode = Mode::Survival;
        self.challenge = false;
        self.error = false;
    }
    pub fn update(&mut self, c: &Controls, dormant: bool) -> Action {
        use Action::*;
        let hit = |r: Rect| c.pressed && r.contains(c.pointer);
        match self.screen {
            Screen::Menu => {
                if !dormant && !self.error && hit(MILESTONES) {
                    self.screen = Screen::Milestones;
                    return Stay;
                }
                if hit(row(0)) || c.back || c.right {
                    self.screen = Screen::Closed;
                }
                if !dormant && hit(COPY) {
                    return CopySeed;
                }
                if !dormant && hit(row(1)) {
                    return Settings;
                }
                if !dormant && hit(row(2)) {
                    return Help;
                }
                if !dormant && hit(row(3)) {
                    return Network;
                }
                if hit(row(4)) {
                    if dormant {
                        return Return(true);
                    }
                    self.screen = Screen::Leave;
                }
                if hit(row(5)) {
                    return Quit;
                }
            }
            Screen::Milestones => {
                if c.back || c.right || hit(crate::achievements::BACK) {
                    self.screen = Screen::Menu;
                } else if hit(crate::achievements::TOGGLE) {
                    return Challenge;
                }
            }
            Screen::Leave => {
                if c.back || c.right || hit(row(4)) {
                    self.screen = Screen::Menu;
                }
                if hit(row(2)) {
                    return Return(true);
                }
                if hit(row(3)) {
                    return Return(false);
                }
            }
            Screen::Setup => {
                if hit(BACK) || c.back {
                    self.screen = Screen::Closed;
                    return Stay;
                }
                for (i, m) in ALL.iter().enumerate() {
                    if hit(card(i)) {
                        self.mode = *m;
                        self.challenge &= !m.peaceful();
                    }
                }
                if !self.mode.peaceful() && hit(CHALLENGE) {
                    self.challenge = !self.challenge;
                }
                if hit(ROLL) {
                    self.seed = random();
                }
                if c.pressed {
                    self.name.focus(hit(world_name::FIELD));
                }
                if is_key_pressed(KeyCode::Tab) {
                    self.name.focus(!self.name.focused);
                    self.seed_focused = !self.name.focused;
                    if self.seed_focused {
                        crate::panels::keyboard::refocus();
                    }
                }
                if hit(FIELD) {
                    if !self.seed_focused || !crate::ui::touch_hints() {
                        self.seed.clear();
                    }
                    self.seed_focused = true;
                    crate::panels::keyboard::refocus();
                } else if c.pressed {
                    self.seed_focused = false;
                }
                if self.name.focused {
                    if self.name.input() {
                        return Stay;
                    }
                } else {
                    let active = !crate::ui::touch_hints() || self.seed_focused;
                    if active && is_key_pressed(KeyCode::Backspace) {
                        self.seed.pop();
                    }
                    while let Some(ch) = get_char_pressed() {
                        if active && ch.is_ascii_digit() && self.seed.len() < 20 {
                            self.seed.push(ch)
                        }
                    }
                    if is_key_down(KeyCode::LeftControl)
                        && is_key_pressed(KeyCode::V)
                        && let Some(v) = macroquad::miniquad::window::clipboard_get()
                        && v.trim().parse::<u64>().is_ok()
                    {
                        self.seed = v.trim().into();
                    }
                }
                if hit(START) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter)
                {
                    if self.title().is_empty() {
                        self.name.missing = true;
                        self.seed_focused = false;
                        self.name.focus(true);
                        return Stay;
                    }
                    if self.seed.is_empty() {
                        self.seed = random()
                    }
                    if let Ok(s) = self.seed.parse() {
                        return Start(s);
                    }
                }
            }
            Screen::Closed => (),
        }
        Stay
    }
    pub fn draw(&self, d: &Island, u: &Ui, online: bool) {
        crate::viewport::veil(Color::new(0.01, 0.07, 0.12, 0.67));
        let title = |s: &str| u.text(s, vec2(640., 126.), 32, GOLD, 675.);
        if self.screen == Screen::Milestones {
            crate::achievements::draw(d, u, self.error);
            return;
        }
        if self.screen == Screen::Setup {
            u.boxy(Rect::new(215., 52., 850., 572.), INK);
            u.text(
                u.tr("新岛 · 世界设定", "New island"),
                vec2(640., 94.),
                30,
                GOLD,
                675.,
            );
            self.name.draw(u);
            u.text(
                u.tr(
                    "建档后模式固定，所有角色共享",
                    "Permanent rules for every character on this island",
                ),
                vec2(640., 216.),
                18,
                MINT,
                680.,
            );
            for (i, m) in ALL.iter().enumerate() {
                u.button(card(i), m.name(d.en), self.mode == *m);
            }
            let note = [
                [
                    "生物不会攻击你，受到攻击时只会逃跑。",
                    "Creatures flee when struck and never retaliate.",
                ],
                [
                    "探索群岛，采集建造，抵御野兽与首领。",
                    "Explore, build and fight to survive.",
                ],
                [
                    "全岛共用一条命，任何玩家死亡后全档只能以灵魂观战。",
                    "One shared life. Any death makes this save spectator-only.",
                ],
                [
                    "自由飞行，海图右键传送，背包免费取物与无限建造。",
                    "Fly, right-click the chart to warp, take free items and build freely.",
                ],
            ];
            u.text(
                &crate::ui::guide_text(note[self.mode as usize][d.en as usize]),
                vec2(640., 333.),
                19,
                PAPER,
                765.,
            );
            u.text(
                u.gesture(
                    "地图种子 · 点击清空，输入数字或粘贴，留空随机",
                    "Seed · Click to clear, type digits or paste. Blank for random.",
                    "点按种子框清空并输入数字，留空随机",
                    "Tap to replace the seed with digits. Leave blank for random.",
                ),
                vec2(640., 382.),
                16,
                MINT,
                742.,
            );
            if self.seed_focused {
                crate::panels::keyboard::request();
            }
            u.boxy(
                FIELD,
                if self.seed_focused {
                    0x327969
                } else {
                    0x265764
                },
            );
            u.text(&self.seed, FIELD.center(), 23, PAPER, 530.);
            u.button(ROLL, u.tr("随机", "Random"), false);
            if !self.mode.peaceful() {
                let toggle = if self.challenge {
                    u.tr("挑战：开", "Challenge: ON")
                } else {
                    u.tr("挑战：关", "Challenge: OFF")
                };
                u.button(CHALLENGE, toggle, self.challenge);
                u.text(
                    crate::achievements::rules(u),
                    vec2(640., 592.),
                    17,
                    GOLD,
                    756.,
                );
            }
            u.button(BACK, u.tr("返回", "Back"), false);
            u.button(START, u.tr("创建并进入", "Create and play"), true);
            if self.name.missing {
                u.text(
                    u.tr("存档名称不能为空", "Save name required"),
                    vec2(640., 485.),
                    17,
                    GOLD,
                    480.,
                );
            } else if !self.seed.is_empty() && self.seed.parse::<u64>().is_err() {
                u.text(
                    u.tr("种子超出范围", "Seed out of range"),
                    vec2(640., 485.),
                    16,
                    GOLD,
                    438.,
                );
            }
        } else {
            u.boxy(Rect::new(342., 78., 596., 568.), INK);
            if self.screen == Screen::Menu {
                if !d.spirit && !self.error {
                    let label = if d.challenge {
                        u.tr("成就 · 挑战已开启", "Achievements · Challenge ON")
                    } else {
                        u.tr("成就与挑战", "Achievements & Challenge")
                    };
                    u.button(MILESTONES, label, d.challenge);
                }
                title(if d.slot_title().is_empty() {
                    u.tr("游戏菜单", "Game menu")
                } else {
                    d.slot_title()
                });
                u.text(
                    &format!(
                        "{}    ·    {}  {}",
                        d.rules.name(d.en),
                        u.tr("种子", "Seed"),
                        d.seed.unwrap_or(d.id)
                    ),
                    vec2(if d.spirit { 640. } else { 577. }, 169.),
                    18,
                    MINT,
                    395.,
                );
                if !d.spirit {
                    u.button(
                        COPY,
                        if self.copied {
                            u.tr("已复制", "Copied")
                        } else {
                            u.tr("复制种子", "Copy seed")
                        },
                        false,
                    );
                }
                if d.spirit {
                    u.text(
                        u.tr("极限模式 · 灵魂观战", "Hardcore · Spirit"),
                        vec2(640., 343.),
                        25,
                        GOLD,
                        460.,
                    );
                    u.text(
                        u.tr("存档已封存，无法继续操作。", "This world is read-only."),
                        vec2(640., 387.),
                        18,
                        MINT,
                        470.,
                    );
                }
                for (i, (z, e)) in [
                    ("继续游戏", "Resume"),
                    ("设置", "Settings"),
                    ("帮助", "Help"),
                    ("开放局域网游戏", "Open to LAN"),
                    ("存档", "Saves"),
                    ("退出游戏", "Save and quit"),
                ]
                .iter()
                .enumerate()
                {
                    if !d.spirit || !matches!(i, 1..=3) {
                        let label = match (d.spirit, i) {
                            (false, 3) if online => u.tr("管理联机房间", "Manage room"),
                            (true, 0) => u.tr("继续观看", "Watch"),
                            (true, 4) => u.tr("返回存档列表", "Back to saves"),
                            (true, 5) => u.tr("退出游戏", "Quit"),
                            _ => u.tr(z, e),
                        };
                        u.button(row(i), label, i == 0);
                    }
                }
            } else {
                title(u.tr("保存当前游戏吗？", "Save current game?"));
                u.text(
                    u.tr(
                        "将返回存档列表。联机会断开，访客进度由房主保存。",
                        "Return to saves and disconnect. Hosts own guest progress.",
                    ),
                    vec2(640., 237.),
                    18,
                    MINT,
                    523.,
                );
                for (i, (z, e)) in [
                    ("保存并返回", "Save and return"),
                    ("不保存并返回", "Return without saving"),
                    ("取消", "Cancel"),
                ]
                .iter()
                .enumerate()
                {
                    u.button(row(i + 2), u.tr(z, e), i == 0);
                }
            }
        }
        if self.error {
            u.text(
                u.tr(
                    "保存失败，请检查磁盘后重试",
                    "Save failed. Check storage and retry.",
                ),
                vec2(640., 606.),
                16,
                GOLD,
                475.,
            );
        }
    }
}

#[test]
fn milestones_open_and_return_without_changing_world_settings() {
    let mut p = Pause {
        screen: Screen::Menu,
        ..Default::default()
    };
    let press = |r: Rect| Controls {
        pressed: true,
        pointer: r.center(),
        ..Default::default()
    };
    assert!(!CHALLENGE.overlaps(&BACK) && !CHALLENGE.overlaps(&START));
    assert!(!MILESTONES.overlaps(&row(5)));
    assert_eq!(p.update(&press(MILESTONES), false), Action::Stay);
    assert_eq!(p.screen, Screen::Milestones);
    assert_eq!(
        p.update(&press(crate::achievements::TOGGLE), false),
        Action::Challenge
    );
    assert_eq!(
        p.update(&press(crate::achievements::BACK), false),
        Action::Stay
    );
    assert_eq!(p.screen, Screen::Menu);
    p.update(&press(MILESTONES), true);
    assert_eq!(p.screen, Screen::Menu);
}

#[test]
fn menu_routes_and_cancel() {
    let mut p = Pause {
        screen: Screen::Menu,
        ..Default::default()
    };
    let click = |i| Controls {
        pressed: true,
        pointer: row(i).center(),
        ..Default::default()
    };
    for (i, a) in [
        (1, Action::Settings),
        (2, Action::Help),
        (3, Action::Network),
        (5, Action::Quit),
    ] {
        assert_eq!(p.update(&click(i), false), a);
    }
    assert_eq!(p.update(&click(4), false), Action::Stay);
    assert_eq!(p.screen, Screen::Leave);
    assert_eq!(p.update(&click(4), false), Action::Stay);
    assert_eq!(p.screen, Screen::Menu);
    p.update(&click(4), false);
    assert_eq!(p.update(&click(2), false), Action::Return(true));
    assert_eq!(p.update(&click(3), false), Action::Return(false));
}
