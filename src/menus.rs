//! 暂停层独占输入。角色草稿交给原有 Lobby，提交后才交换个人状态。
use crate::{
    fishing::Journal,
    input::{ACTIONS, Bind, Controls, Key},
    save::Island,
    ui::{GOLD, INK, MINT, PAPER, Ui},
};
use macroquad::prelude::*;
pub enum Overlay {
    Roster(usize),
    Keys(Option<Bind>),
    Guide(Journal),
    Sizes,
}
pub enum Action {
    Stay,
    Close,
    Create,
    Select(usize),
}
fn key_rect(i: usize) -> Rect {
    Rect::new(
        158. + 325. * (i / 8) as f32,
        130. + 55. * (i % 8) as f32,
        313.,
        54.,
    )
}
fn size_rect(i: usize) -> Rect {
    Rect::new(
        158. + 244. * (i % 4) as f32,
        140. + 72. * (i / 4) as f32,
        228.,
        58.,
    )
}
fn person(i: usize) -> Rect {
    Rect::new(226., 140. + 86. * i as f32, 828., 78.)
}
const DONE: Rect = Rect::new(838., 596., 246., 49.);
const EXTRA: Rect = Rect::new(196., 596., 246., 49.);
const PREV: Rect = Rect::new(468., 596., 130., 49.);
const NEXT: Rect = Rect::new(682., 596., 130., 49.);
impl Overlay {
    pub fn update(&mut self, d: &mut Island, c: &Controls) -> Action {
        use Action::*;
        let hit = |r: Rect| c.pressed && r.contains(c.pointer);
        if let Self::Keys(slot @ Some(_)) = self {
            if c.back || c.right {
                *slot = None;
            } else if let Some(key) = c.raw.and_then(Key::from_code) {
                d.settings.keys.assign(slot.take().unwrap(), key);
            }
            return Stay;
        }
        if c.back || c.right {
            return Close;
        }
        match self {
            Self::Sizes => {
                if hit(DONE) {
                    return Close;
                }
                if let Some(i) = (0..crate::input::SIZES.len()).find(|&i| hit(size_rect(i))) {
                    d.settings.size = i;
                    return Close;
                }
            }
            Self::Guide(j) => {
                if j.update(c) {
                    return Close;
                }
            }
            Self::Keys(slot) => {
                if hit(DONE) {
                    return Close;
                }
                if hit(EXTRA) {
                    d.settings.keys = Default::default();
                }
                *slot = ACTIONS.into_iter().find(|a| hit(key_rect(*a as usize)));
            }
            Self::Roster(page) => {
                if hit(DONE) {
                    return Close;
                }
                if hit(EXTRA) {
                    return Create;
                }
                if hit(PREV) || c.wheel > 0. {
                    *page = page.saturating_sub(1);
                }
                if hit(NEXT) || c.wheel < 0. {
                    *page = (*page + 1).min(d.others.len() / 5);
                }
                for i in 0..5 {
                    let n = *page * 5 + i;
                    if n <= d.others.len() && hit(person(i)) {
                        return Select(n);
                    }
                }
            }
        }
        Stay
    }
    pub fn draw(&self, d: &Island, u: &Ui, people: &Texture2D) {
        crate::viewport::veil(Color::new(0., 0., 0., 0.45));
        if let Self::Guide(j) = self {
            return j.draw(d, u);
        }
        u.boxy(Rect::new(120., 46., 1040., 628.), INK);
        u.button(DONE, u.tr("返回", "Back"), false);
        let (title, desc) = match self {
            Self::Sizes => {
                for (i, (w, h)) in crate::input::SIZES.iter().enumerate() {
                    u.button(size_rect(i), &format!("{w} × {h}"), i == d.settings.size);
                }
                (
                    u.tr("窗口尺寸", "Window size"),
                    u.tr(
                        "窗口模式下生效 · 保持画面比例",
                        "Applies in windowed mode · preserves aspect ratio",
                    ),
                )
            }
            Self::Keys(slot) => {
                let names = if d.en {
                    [
                        "Up",
                        "Left",
                        "Down",
                        "Right",
                        "Bag",
                        "Bag alt",
                        "Collect",
                        "Eat",
                        "Attack",
                        "Journal",
                        "Map",
                        "Help",
                        "Save",
                        "Slot 1",
                        "Slot 2",
                        "Slot 3",
                        "Slot 4",
                        "Slot 5",
                        "Slot 6",
                        "Slot 7",
                        "Slot 8",
                        "Tide Step",
                        "Pulse",
                        "Heavy attack",
                    ]
                } else {
                    [
                        "向上",
                        "向左",
                        "向下",
                        "向右",
                        "背包",
                        "背包备用",
                        "拾取",
                        "进食",
                        "普通攻击",
                        "鱼类图鉴",
                        "地图",
                        "帮助",
                        "保存",
                        "快捷栏 1",
                        "快捷栏 2",
                        "快捷栏 3",
                        "快捷栏 4",
                        "快捷栏 5",
                        "快捷栏 6",
                        "快捷栏 7",
                        "快捷栏 8",
                        "潮步",
                        "震潮",
                        "重击",
                    ]
                };
                for (i, a) in ACTIONS.into_iter().enumerate() {
                    let r = key_rect(i);
                    u.boxy(r, 0x235261);
                    u.text(names[i], r.center() - vec2(65., 0.), 18, PAPER, 154.);
                    let on = Some(a) == *slot;
                    u.button(
                        Rect::new(r.x + 174., r.y + 6., 132., 42.),
                        if on { "..." } else { d.settings.keys.label(a) },
                        on,
                    );
                }
                u.button(EXTRA, u.tr("恢复默认", "Reset defaults"), true);
                (
                    u.tr("自定义快捷键", "Keyboard"),
                    u.tr(
                        "点选后按新键 · 已占用的键会互换 · Esc 取消",
                        "Click and press a key · duplicates swap · Esc cancels",
                    ),
                )
            }
            Self::Roster(page) => {
                for (i, h) in d.heroes().skip(page * 5).take(5).enumerate() {
                    let r = person(i);
                    u.boxy(
                        r,
                        if r.contains(u.cursor) {
                            0x307581
                        } else {
                            0x235261
                        },
                    );
                    draw_texture_ex(
                        people,
                        r.x + 22.,
                        r.y + 7.,
                        WHITE,
                        DrawTextureParams {
                            source: Some(Rect::new(0., h.character as f32 * 40., 32., 40.)),
                            dest_size: Some(vec2(51., 64.)),
                            ..Default::default()
                        },
                    );
                    u.text(h.name, r.center() - vec2(180., 0.), 23, PAPER, 270.);
                    u.text(
                        &format!(
                            "HP {:.0}    {} Lv.{}",
                            h.stats.hp,
                            u.tr("钓鱼", "Fishing"),
                            h.angler.level()
                        ),
                        r.center() + vec2(90., 0.),
                        19,
                        MINT,
                        230.,
                    );
                    u.text(
                        if *page + i == 0 {
                            u.tr("当前角色", "Active")
                        } else {
                            u.tr("进入", "Play")
                        },
                        r.center() + vec2(315., 0.),
                        20,
                        GOLD,
                        134.,
                    );
                }
                u.button(EXTRA, u.tr("创建角色", "Add character"), true);
                u.button(PREV, "<", false);
                u.button(NEXT, ">", false);
                u.text(&(page + 1).to_string(), vec2(640., 620.), 19, PAPER, 74.);
                (
                    u.tr("岛上角色", "Characters"),
                    u.tr(
                        "共用岛屿和储物箱 · 背包、装备和钓鱼记录独立",
                        "Shared island and chests · personal inventory and fishing records",
                    ),
                )
            }
            _ => unreachable!(),
        };
        u.text(title, vec2(310., 92.), 27, GOLD, 260.);
        u.text(desc, vec2(776., 92.), 18, MINT, 628.);
    }
}
