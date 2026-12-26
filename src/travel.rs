//! 岛上共用传送网络。以实体索引和位置标识出发点，由房主在点击时重新验证。
use crate::{
    input::Controls,
    save::Island,
    settlement,
    ui::{GOLD, INK, MINT, PAPER, Ui},
};
use macroquad::prelude::*;
pub const STONE: usize = 279;
pub const GEM: usize = 280;
pub(crate) const NAME_LEN: usize = 20;
const RENAME: Rect = Rect::new(684., 105., 154., 40.);
const FIELD: Rect = Rect::new(329., 297., 622., 55.);
const SAVE: Rect = Rect::new(646., 382., 178., 46.);
const CANCEL: Rect = Rect::new(456., 382., 178., 46.);

/// 草稿仅存在于客户端，确认时发送有界字符数组，房主按正在使用的石头校验。
#[derive(Default)]
pub(crate) struct Editor(Option<String>);
impl Editor {
    pub(crate) fn input(&mut self, d: &Island, from: usize, c: &mut Controls) {
        let chars: String = std::iter::from_fn(get_char_pressed).collect();
        if self.0.is_none() {
            if c.pressed && RENAME.contains(c.pointer) {
                self.0 = Some(
                    d.world
                        .waystone_names
                        .get(&from)
                        .cloned()
                        .unwrap_or_default(),
                );
                crate::panels::keyboard::refocus();
                c.pressed = false;
            }
            return;
        }
        let click = |r: Rect| c.pressed && r.contains(c.pointer);
        let cancel = c.back || click(CANCEL);
        let save =
            click(SAVE) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter);
        if click(FIELD) {
            crate::panels::keyboard::refocus();
        }
        *c = Controls {
            pointer: c.pointer,
            viewport: c.viewport,
            ..Default::default()
        };
        if cancel {
            self.0 = None;
            return;
        }
        let text = self.0.as_mut().unwrap();
        if is_key_pressed(KeyCode::Backspace) {
            text.pop();
        } else {
            let paste = crate::input::shortcut_pressed(KeyCode::V);
            let incoming = if paste {
                macroquad::miniquad::window::clipboard_get().unwrap_or_default()
            } else {
                chars
            };
            let left = NAME_LEN.saturating_sub(text.chars().count());
            text.extend(incoming.chars().filter(|ch| !ch.is_control()).take(left));
        }
        if save {
            let mut name = ['\0'; NAME_LEN];
            for (slot, ch) in name.iter_mut().zip(text.trim().chars()) {
                *slot = ch;
            }
            c.waystone_name = Some(name);
            self.0 = None;
        }
    }
    pub(crate) fn draw(&self, u: &Ui) {
        let Some(text) = &self.0 else { return };
        let label = crate::panels::keyboard::centered(u.font, FIELD.center(), text, 22, 590.)
            .unwrap_or_else(|| format!("{text}|"));
        #[cfg(not(target_os = "macos"))]
        macroquad::miniquad::window::set_ime_enabled(true);
        crate::viewport::veil(Color::new(0., 0.04, 0.1, 0.72));
        u.boxy(Rect::new(297., 210., 686., 250.), INK);
        u.text(
            u.tr(
                "命名当前传送石 · 留空恢复默认名称",
                "Name this waystone · Leave blank to reset",
            ),
            vec2(640., 254.),
            22,
            GOLD,
            616.,
        );
        u.boxy(FIELD, PAPER);
        u.text(&label, FIELD.center(), 22, INK, 590.);
        u.button(CANCEL, u.tr("取消", "Cancel"), false);
        u.button(SAVE, u.tr("保存名称", "Save name"), true);
    }
}
const BACK: Rect = Rect::new(854., 105., 115., 40.);
const PREV: Rect = Rect::new(310., 565., 125., 44.);
const NEXT: Rect = Rect::new(843., 565., 125., 44.);
fn row(i: usize) -> Rect {
    Rect::new(310., 183. + 61. * i as f32, 658., 54.)
}
fn points(d: &Island, from: usize) -> Vec<(usize, Vec2)> {
    d.world
        .built
        .iter()
        .enumerate()
        .filter(|(i, s)| s.id == STONE && *i != from)
        .map(|(i, s)| (i, s.p))
        .collect()
}
fn land(d: &Island, p: Vec2) -> bool {
    d.world.walkable(p) && !settlement::blocked(&d.world, p) && !d.water.fresh(p, d.time)
}
pub fn update(d: &mut Island, c: &Controls, from: usize, page: &mut usize) -> bool {
    if c.back || c.pack || c.bag || c.pressed && BACK.contains(c.pointer) {
        return true;
    }
    if d.world
        .built
        .get(from)
        .is_none_or(|s| s.id != STONE || s.p.distance(d.player) > 148.)
    {
        return true;
    }
    if let Some(raw) = c.waystone_name {
        let name: String = raw
            .into_iter()
            .take_while(|&ch| ch != '\0')
            .filter(|ch| !ch.is_control())
            .collect();
        if name.trim().is_empty() {
            d.world.waystone_names.remove(&from);
        } else {
            d.world.waystone_names.insert(from, name.trim().into());
        }
        return false;
    }
    let list = points(d, from);
    let max = list.len().saturating_sub(1) / 6;
    if c.wheel > 0. || c.pressed && PREV.contains(c.pointer) {
        *page = page.saturating_sub(1);
    }
    if c.wheel < 0. || c.pressed && NEXT.contains(c.pointer) {
        *page += 1;
    }
    *page = (*page).min(max);
    if c.pressed
        && let Some(i) = (0..6).find(|&i| row(i).contains(c.pointer))
        && let Some(&(_, p)) = list.get(*page * 6 + i)
        && land(d, p)
    {
        d.player = p;
        return true;
    }
    false
}
pub fn draw(d: &Island, u: &Ui, from: usize, page: usize) {
    crate::viewport::veil(Color::new(0., 0.04, 0.1, 0.73));
    u.boxy(Rect::new(275., 80., 730., 558.), INK);
    u.icon(STONE, vec2(343., 130.), 73.);
    u.text(
        u.tr("潮汐传送石", "Tide waystones"),
        vec2(537., 129.),
        30,
        GOLD,
        295.,
    );
    u.button(RENAME, u.tr("命名本站", "Rename here"), false);
    u.button(BACK, u.tr("关闭", "Close"), false);
    if let Some(name) = d.world.waystone_names.get(&from) {
        u.text(name, vec2(640., 161.), 17, MINT, 605.);
    }
    let list = points(d, from);
    if list.is_empty() {
        u.icon(GEM, vec2(640., 280.), 102.);
        u.text(
            u.tr("这里是第一座传送石", "This is the first waystone"),
            vec2(640., 378.),
            25,
            GOLD,
            620.,
        );
        u.text(
            u.tr(
                "在目的地再放置一座，即可往返。",
                "Place another at your destination to link them.",
            ),
            vec2(640., 426.),
            20,
            MINT,
            615.,
        );
        return;
    }
    for (j, &(i, p)) in list.iter().skip(page * 6).take(6).enumerate() {
        let rect = row(j);
        let ok = land(d, p);
        u.boxy(
            rect,
            if rect.contains(u.cursor) {
                0x347980
            } else {
                0x204f60
            },
        );
        u.icon(STONE, vec2(345., rect.center().y), 45.);
        let label = if p.length() < 800. {
            u.tr("本岛", "Home")
        } else {
            d.world
                .region(p)
                .map(|i| i.biome.name(d.en))
                .unwrap_or(u.tr("外海", "Ocean"))
        };
        u.text(
            &format!(
                "#{}   {}",
                i + 1,
                d.world.waystone_names.get(&i).map_or(label, String::as_str)
            ),
            vec2(474., rect.center().y),
            19,
            PAPER,
            183.,
        );
        u.text(
            &format!("({:.0}, {:.0})", p.x, p.y),
            vec2(677., rect.center().y),
            18,
            MINT,
            189.,
        );
        u.text(
            if ok {
                u.tr("传送  >", "Travel  >")
            } else {
                u.tr("落点受阻", "Blocked")
            },
            vec2(880., rect.center().y),
            17,
            GOLD,
            143.,
        );
    }
    u.button(PREV, u.tr("上一页", "Previous"), false);
    u.button(NEXT, u.tr("下一页", "Next"), false);
    u.text(
        &format!("{} / {}", page + 1, list.len().div_ceil(6)),
        vec2(640., 585.),
        18,
        MINT,
        235.,
    );
}
#[test]
fn waystone_name_survives_reload_and_requires_proximity() {
    let mut d = Island { id: 42, name: "旅人".into(), ..Default::default() };
    assert!(crate::save::valid(&d));
    assert!(d.world.construct(STONE, d.player, 0., true));
    let mut raw = ['\0'; NAME_LEN];
    raw[..5].copy_from_slice(&[' ', '南', '\n', '港', ' ']);
    let rename = Controls { waystone_name: Some(raw), ..Default::default() };
    let rename = serde_json::from_slice(&serde_json::to_vec(&rename).unwrap()).unwrap();
    assert!(!update(&mut d, &rename, 0, &mut 0));
    assert!(crate::save::valid(&d));
    d = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
    assert_eq!(d.world.waystone_names[&0], "南港");
    let reset = Controls { waystone_name: Some(['\0'; NAME_LEN]), ..Default::default() };
    d.player.x += 200.;
    assert!(update(&mut d, &reset, 0, &mut 0));
    assert_eq!(d.world.waystone_names[&0], "南港");
    d.player.x -= 200.;
    assert!(!update(&mut d, &reset, 0, &mut 0));
    assert!(d.world.waystone_names.is_empty());
}
#[test]
fn travel_requires_two_real_stones() {
    let mut d = Island::default();
    d.world.nodes.clear();
    let home = d.player;
    let far = d.world.isles[3].p;
    assert!(d.world.place(STONE, home, 0.));
    let go = Controls {
        pressed: true,
        pointer: row(0).center(),
        ..Default::default()
    };
    assert!(!update(&mut d, &go, 0, &mut 0));
    assert!(d.world.place(STONE, far, 0.));
    assert!(update(&mut d, &go, 0, &mut 0));
    assert_eq!(d.player, far);
    assert!(update(&mut d, &go, 1, &mut 0));
    assert_eq!(d.player, home);
}
