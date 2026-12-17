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
    u.button(BACK, u.tr("关闭", "Close"), false);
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
            &format!("#{}   {label}", i + 1),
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
