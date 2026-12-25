//! 厨师只传授烤箱食谱，不出售成品。菜单行与分页不参与存档，解锁跟随角色。
use super::*;
use crate::{food, items::Recipe};
use std::sync::LazyLock;

pub fn learned(d: &Island, id: usize) -> bool {
    !food::oven(id) || d.rules.creative() || d.bonds.recipes.contains(&id)
}
pub fn preview_learn(d: &mut Island, id: usize) {
    if !learned(d, id) {
        d.bonds.recipes.push(id);
    }
}
static MENU: LazyLock<Vec<Recipe>> = LazyLock::new(|| {
    food::recipes()
        .into_iter()
        .filter(|r| food::oven(r.out))
        .collect()
});
// 通用鱼会匹配所有鱼种，每日在各水域轮换一种指定鱼，避免误售稀有鱼。
const PANTRY: [Price; 18] = [
    (4, 3),
    (67, 2),
    (68, 3),
    (69, 2),
    (70, 3),
    (75, 2),
    (76, 5),
    (102, 9),
    (268, 3),
    (269, 4),
    (270, 4),
    (319, 3),
    (320, 3),
    (321, 4),
    (322, 5),
    (323, 4),
    (324, 6),
    (331, 3),
];
const PER: usize = 6;
const PREV: Rect = Rect::new(185., 167., 62., 39.);
const NEXT: Rect = Rect::new(549., 167., 62., 39.);
pub(super) fn split() -> usize {
    MENU.len()
}
pub(super) fn rows() -> usize {
    split() + PANTRY.len()
}
pub(super) fn price(j: usize, day: u32) -> Option<Price> {
    if let Some(r) = MENU.get(j) {
        let cost = 12 + 10 * r.cost.len() as u32 + food::seconds(r.out) as u32 / 3;
        Some((r.out, cost))
    } else {
        let (id, value) = *PANTRY.get(j - split())?;
        // 五片水域各挑图鉴首种，整组出售只动当天标明的品种。
        Some(if id == 102 {
            (crate::fishing::daily_fish(day), value)
        } else {
            (id, value)
        })
    }
}
fn pages() -> usize {
    split().div_ceil(PER).max(1)
}
fn visible(page: usize) -> impl Iterator<Item = usize> {
    (page * PER..((page + 1) * PER).min(split())).chain(split()..rows())
}
pub(super) fn row(j: usize) -> Rect {
    if j < split() {
        Rect::new(184., 217. + 57. * (j % PER) as f32, 428., 52.)
    } else {
        let k = j - split();
        Rect::new(
            668. + 216. * (k % 2) as f32,
            217. + 38. * (k / 2) as f32,
            212.,
            35.,
        )
    }
}
pub(super) fn navigate(c: &Controls, page: usize) -> Option<usize> {
    if c.wheel > 0. || c.pressed && PREV.contains(c.pointer) {
        Some(page.saturating_sub(1))
    } else if c.wheel < 0. || c.pressed && NEXT.contains(c.pointer) {
        Some((page + 1).min(pages() - 1))
    } else {
        None
    }
}
pub(super) fn hit(page: usize, p: Vec2) -> Option<usize> {
    visible(page).find(|&j| row(j).contains(p))
}

pub(super) fn panel(d: &Island, u: &Ui, i: usize, n: usize, page: usize) -> Option<String> {
    u.button(PREV, "<", false);
    u.button(NEXT, ">", false);
    let known = MENU.iter().filter(|r| learned(d, r.out)).count();
    u.text(
        &format!("{}  {}/{}", u.tr("学食谱", "Recipes"), page + 1, pages()),
        vec2(398., 186.),
        23,
        INK,
        290.,
    );
    u.text(
        u.tr("卖原料", "Sell ingredients"),
        vec2(785., 186.),
        22,
        INK,
        216.,
    );
    u.text(
        &format!("{} {known}/{}", u.tr("已学", "Learned"), split()),
        vec2(993., 186.),
        17,
        INK,
        192.,
    );
    let mut tip = None;
    for j in visible(page) {
        let Some((id, cost)) = shop::offer(d, i, n, j) else {
            continue;
        };
        let r = row(j);
        let p = r.center();
        let hover = r.contains(u.cursor);
        if let Some(recipe) = MENU.get(j) {
            let done = learned(d, id);
            let time = food::seconds(id) as u32;
            let ingredients = recipe
                .cost
                .iter()
                .map(|&(m, k)| format!("{}×{k}", items::name(m, d.en)))
                .collect::<Vec<_>>()
                .join(" · ");
            u.boxy(
                r,
                if hover {
                    0x80513b
                } else if done {
                    0x25444a
                } else {
                    0x49362e
                },
            );
            u.icon(id, p - vec2(185., 0.), 46.);
            u.text(
                items::name(id, d.en),
                p - vec2(33., 10.),
                18,
                if done { MINT } else { PAPER },
                242.,
            );
            u.text(&ingredients, p + vec2(-33., 11.), 14, 0xffd69e, 242.);
            if done {
                u.text(
                    u.tr("已学会", "Learned"),
                    p + vec2(149., 0.),
                    17,
                    MINT,
                    104.,
                );
            } else {
                u.icon(1412, p + vec2(112., 0.), 26.);
                u.text(
                    &format!("−{cost}"),
                    p + vec2(165., 0.),
                    20,
                    if cost > d.coins { 0xff9384 } else { GOLD },
                    72.,
                );
            }
            if hover {
                tip = Some(format!(
                    "{} · {time}s   |   {ingredients}",
                    items::name(id, d.en)
                ));
            }
        } else {
            let count = items::count(&d.bag, id);
            u.boxy(r, if hover { 0x297769 } else { 0x143f45 });
            u.icon(id, p - vec2(88., 0.), 32.);
            u.text(items::name(id, d.en), p - vec2(33., 0.), 15, PAPER, 74.);
            u.text(&format!("×{count}"), p + vec2(28., 0.), 14, MINT, 44.);
            u.text(
                &format!("+{cost}"),
                p + vec2(73., 0.),
                18,
                if count > 0 || d.rules.creative() {
                    GOLD
                } else {
                    0xb1a198
                },
                47.,
            );
            if hover {
                let amount = shop::quantity(d, n, j, id);
                tip = Some(format!(
                    "{}   |   {} × {amount}  ·  +{}",
                    items::name(id, d.en),
                    u.gesture("Shift", "Shift", "双指", "Two fingers"),
                    cost * amount
                ));
            }
        }
    }
    tip
}

#[cfg(test)]
mod tests {
    use super::*;
    fn click(d: &mut Island, i: usize, status: &mut usize, r: Rect) -> usize {
        assert!(!update(
            d,
            &Controls {
                pressed: true,
                shift: true,
                pointer: r.center(),
                ..Default::default()
            },
            i,
            CHEF,
            status,
            &mut None
        ));
        *status & shop::RESULT_MASK
    }
    #[test]
    fn cookbook_is_private_and_spends_once_even_with_a_full_bag() {
        let mut d = Island {
            name: "Chef A".into(),
            ..Default::default()
        };
        let i = towns(&d.world).next().unwrap();
        d.player = resident(&d, i, CHEF);
        d.bag.fill(items::Stack {
            id: 0,
            n: items::STACK_LIMIT,
            ..Default::default()
        });
        let bag = d.bag.clone();
        let mut status = 0;
        assert_eq!(click(&mut d, i, &mut status, row(0)), 2);
        assert!(d.bonds.recipes.is_empty());
        d.coins = 100_000;
        assert_eq!(split(), 46);
        assert_eq!(pages(), 8);
        assert_eq!(MENU.last().unwrap().out, 366);
        for (j, r) in MENU.iter().enumerate() {
            if j > 0 && j % PER == 0 {
                assert_eq!(click(&mut d, i, &mut status, NEXT), 0);
            }
            assert_eq!(status >> shop::PAGE_BITS, j / PER);
            let (id, fee) = offer(&d, i, CHEF, j).unwrap();
            assert_eq!(id, r.out);
            assert!(!learned(&d, id));
            let before = d.coins;
            assert_eq!(click(&mut d, i, &mut status, row(j)), 7);
            assert!(learned(&d, id));
            assert_eq!(click(&mut d, i, &mut status, row(j)), 8);
            assert_eq!(d.coins, before - fee);
        }
        assert_eq!(d.bag, bag);
        assert_eq!(d.bonds.recipes.len(), split());
        assert!(d.world.market.sold.is_empty());
        assert!(d.add_hero("Chef B".into(), 1));
        assert!(MENU.iter().all(|r| !learned(&d, r.out)));
        d.rules = crate::rules::Mode::Creative;
        assert!(MENU.iter().all(|r| learned(&d, r.out)));
        d.rules = crate::rules::Mode::Survival;
        let mut d: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
        assert!(d.swap_hero(1));
        assert!(MENU.iter().all(|r| learned(&d, r.out)));
    }
    #[test]
    fn chef_buys_ingredients_on_every_page_without_taking_rare_fish() {
        let mut d = Island::default();
        let i = towns(&d.world).next().unwrap();
        d.player = resident(&d, i, CHEF);
        d.bag.fill(Default::default());
        assert!(items::add(&mut d.bag, 221, 1));
        assert_eq!(
            (0..5)
                .map(|day| price(split() + 7, day).unwrap().0)
                .collect::<Vec<_>>(),
            [102, 174, 126, 181, 150]
        );
        let mut status = 0;
        for (k, &(id, _)) in PANTRY.iter().enumerate() {
            let j = split() + k;
            let fee = offer(&d, i, CHEF, j).unwrap().1;
            assert!(items::add(&mut d.bag, id, 8));
            let before = d.coins;
            assert_eq!(click(&mut d, i, &mut status, row(j)), 108);
            assert_eq!(d.coins, before + fee * 8);
            assert_eq!(items::count(&d.bag, id), 0);
            click(&mut d, i, &mut status, NEXT);
        }
        assert_eq!(items::count(&d.bag, 221), 1);
    }
}
