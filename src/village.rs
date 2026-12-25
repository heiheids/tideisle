//! 村民是非战斗实体，从岛屿种子推导住址与作息。限量库存归世界，金币、好感与祝福跟随角色。
mod chef;
mod customs;
pub use chef::{learned, preview_learn};
mod layout;
mod shells;
mod shop;
use crate::{
    input::Controls,
    items,
    save::Island,
    ui::{GOLD, INK, MINT, PAPER, Ui},
    world::World,
};
pub use customs::{Bonds, bond, visit};
pub use layout::draw;
pub(crate) use layout::reserved_on;
use layout::resident;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
#[cfg(test)]
pub(crate) use shop::{offer, row, trade};
pub use shop::{panel, update};

#[derive(Default, Serialize, Deserialize)]
pub struct Market {
    day: u32,
    sold: Vec<(usize, usize)>,
}
const CHEF: usize = 5;
const JOBS: [[&str; 2]; 6] = [
    ["农民", "Farmer"],
    ["矿工", "Miner"],
    ["铁匠", "Smith"],
    ["渔夫", "Fisher"],
    ["屠夫", "Butcher"],
    ["厨师", "Chef"],
];
fn job(n: usize) -> usize {
    // 只让原来重复的第六位农民转职；旧档其他角色保留住址和个人好感。
    if n == CHEF { CHEF } else { n % 5 }
}
fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
/// 第一圈挑一座面积较大的岛，另外每座没有遗迹的远岛有小概率建村。
fn ports(w: &World) -> [Option<usize>; 2] {
    let home = w
        .isles
        .iter()
        .take_while(|s| !s.outer())
        .enumerate()
        .filter(|(_, s)| s.ore < 14)
        .max_by_key(|(_, s)| s.r as u32)
        .map(|(i, _)| i);
    // 远海保留一座贸易港，其余仍以低概率生成，便于在同一存档比较祝福和行情。
    let port = w
        .isles
        .iter()
        .take_while(|s| !s.outer())
        .enumerate()
        .filter(|(_, s)| s.ore >= 14 && !crate::dungeon::legacy_site(&w.isles, s))
        .max_by_key(|(_, s)| s.r as u32)
        .map(|(i, _)| i);
    [home, port]
}
fn town_at(w: &World, i: usize, hubs: &mut Option<[Option<usize>; 2]>) -> bool {
    let s = &w.isles[i];
    s.special() == 0
        && ((!s.outer() && hubs.get_or_insert_with(|| ports(w)).contains(&Some(i)))
            || s.ore >= 14
                && s.r > 285.
                && mix(s.p.x.to_bits() as u64).is_multiple_of(5)
                && !crate::dungeon::legacy_site(&w.isles, s))
}
pub fn towns(w: &World) -> impl Iterator<Item = usize> + '_ {
    let mut hubs = None;
    (0..w.isles.len()).filter(move |&i| town_at(w, i, &mut hubs))
}
/// 保护区、村民交互和建造使用。先按距离裁剪，外海不计算旧区主港。
pub(crate) fn towns_near(w: &World, p: Vec2) -> impl Iterator<Item = usize> + '_ {
    let mut hubs = None;
    w.nearby_indexed(p).filter_map(move |(i, s)| {
        (s.p.distance_squared(p) <= 1024. * 1024. && town_at(w, i, &mut hubs)).then_some(i)
    })
}
fn population(w: &World, i: usize) -> usize {
    (5 + (mix(w.isles[i].p.y.to_bits() as u64) % 6) as usize).max(JOBS.len())
}
#[cfg(test)]
pub fn sanctuary(w: &World, p: Vec2) -> bool {
    towns(w).any(|i| w.isles[i].p.distance_squared(p) < 320. * 320.)
}
pub fn reserved(w: &World, p: Vec2) -> bool {
    towns_near(w, p).any(|i| reserved_on(w, i, p))
}
pub fn talk(d: &Island, p: Vec2) -> Option<(usize, usize)> {
    towns_near(&d.world, d.player)
        .filter(|&i| d.player.distance(d.world.isles[i].p) < 490.)
        .flat_map(|i| (0..population(&d.world, i)).map(move |n| (i, n)))
        .filter_map(|(i, n)| {
            let q = resident(d, i, n);
            let dist = (q - p - vec2(0., 27.)).length();
            (dist < 32. && q.distance(d.player) < 148.).then_some(((i, n), dist as i32))
        })
        .min_by_key(|x| x.1)
        .map(|x| x.0)
}
// 货价均按每件计算，回收价严格低于售价。鱼类只收指定的普通鱼，避免误卖纪录鱼。
type Price = (usize, u32);
const GOODS: [[Price; 3]; 4] = [
    [(67, 6), (69, 5), (75, 7)],
    [(10, 10), (11, 18), (12, 23)],
    [(18, 28), (19, 35), (20, 55)],
    [(33, 25), (64, 85), (65, 165)],
];
const BUYS: [[Price; 4]; 4] = [
    [(4, 3), (68, 3), (70, 3), (75, 2)],
    [(10, 3), (11, 6), (12, 8), (13, 10)],
    [(11, 6), (12, 8), (14, 13), (15, 17)],
    [(102, 9), (103, 11), (126, 9), (268, 3)],
];
fn day(d: &Island) -> u32 {
    ((d.time + 80.) / 240.) as u32
}
fn special(d: &Island, i: usize, n: usize) -> bool {
    let key = d.id ^ ((i as u64) << 40) ^ ((n as u64) << 32) ^ day(d) as u64;
    // 赶集日每四天一次，渔夫不受赶集日限制。开关窗口、重读存档均不重掷。
    if job(n) == 3 {
        mix(key) % 100 < 4
    } else {
        day(d) % 4 == 2 && mix(key) % 100 < 6
    }
}
pub fn preview(g: &mut crate::game::Game, frame: u32) {
    let d = &mut g.data;
    d.id = 42;
    d.coins = 568;
    d.name = "云帆".into();
    let i = towns(&d.world).next().unwrap();
    d.player = d.world.isles[i].p;
    d.time = 40.;
    g.mode = None;
    if frame == 380 {
        d.player = resident(d, i, CHEF);
        preview_learn(d, 87);
        for id in [4, 67, 75, 76, 269, 271, 272, 273] {
            if items::count(&d.bag, id) == 0 {
                items::add(&mut d.bag, id, 4);
            }
        }
        g.mode = Some(crate::inventory::Mode::Trade(i, CHEF));
    } else if frame == 252 {
        d.time = (customs::rite(d, i).0 - 1) as f32 * 240. + 40.;
        let _ = visit(d);
    } else if matches!(frame, 235 | 236) {
        d.player = resident(d, i, 4);
        for (id, target) in [(288, 12), (76, 5), (79, 2)] {
            let have = items::count(&d.bag, id);
            if have < target {
                items::add(&mut d.bag, id, target - have);
            }
        }
        g.mode = Some(crate::inventory::Mode::Trade(i, 4));
    } else if frame == 234 {
        for j in 0..1000 {
            d.time = j as f32 * 240. + 40.;
            if special(d, i, 3) {
                break;
            }
        }
        d.player = resident(d, i, 3);
        g.mode = Some(crate::inventory::Mode::Trade(i, 3));
    } else if frame >= 237 {
        d.time = 165.;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exclusive_rod_and_shared_stock() {
        let mut d = Island {
            id: 19,
            name: "Host".into(),
            ..Default::default()
        };
        let i = towns(&d.world).next().unwrap();
        let mut count = 0;
        for k in 0..10000 {
            d.time = k as f32 * 240.;
            count += usize::from(special(&d, i, 3));
        }
        assert!((300..500).contains(&count));
        while !special(&d, i, 3) {
            d.time += 240.;
        }
        assert_eq!(trade(&mut d, i, 3, 3, false), 2);
        d.coins = 800;
        d.bag.fill(items::Stack {
            id: 0,
            n: items::STACK_LIMIT,
            ..Default::default()
        });
        assert_eq!(trade(&mut d, i, 3, 3, false), 3);
        assert_eq!(d.coins, 800);
        let cost = offer(&d, i, 3, 3).unwrap().1;
        d.bag.fill(Default::default());
        assert_eq!(trade(&mut d, i, 3, 3, false), 1);
        assert_eq!(items::count(&d.bag, 284), 1);
        assert!(d.add_hero("Guest".into(), 1));
        assert_eq!(d.coins, 0);
        d.coins = 800;
        let mut d: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
        assert_eq!(trade(&mut d, i, 3, 3, false), 4);
        assert!(d.swap_hero(1));
        assert_eq!(d.coins, 800 - cost);
        for n in 0..4 {
            assert!(items::recipes(n).iter().all(|r| r.out != 284));
        }
    }
    #[test]
    fn butcher_market_stacks_and_single_sales() {
        let mut d = Island::default();
        let i = towns(&d.world).next().unwrap();
        let n = 4;
        assert_eq!(job(n), 4);
        d.player = resident(&d, i, n);
        for (j, id) in [289, 290, 291, 288, 76, 79, 288, 76, 79]
            .into_iter()
            .enumerate()
        {
            assert_eq!(offer(&d, i, n, j).unwrap().0, id);
            assert_eq!(row(n, j).center().x < 640., j < 6);
        }
        let click = |d: &mut Island, j, shift| {
            let mut status = 0;
            assert!(!update(
                d,
                &Controls {
                    pressed: true,
                    pointer: row(n, j).center(),
                    shift,
                    ..Default::default()
                },
                i,
                n,
                &mut status,
                &mut None
            ));
            status
        };
        let size = items::stack_limit(288);
        let cost = offer(&d, i, n, 3).unwrap().1 * size;
        d.coins = cost - 1;
        assert_eq!(click(&mut d, 3, true), 2);
        assert_eq!(items::count(&d.bag, 288), 0);
        d.coins += 1;
        assert_eq!(click(&mut d, 3, true), 100 + size as usize);
        assert_eq!(d.coins, 0);
        assert_eq!(items::count(&d.bag, 288), size);
        let sale = offer(&d, i, n, 6).unwrap().1;
        assert_eq!(click(&mut d, 6, false), 1);
        assert_eq!(items::count(&d.bag, 288), size - 1);
        assert_eq!(d.coins, sale);
        let sale2 = offer(&d, i, n, 6).unwrap().1;
        assert_eq!(click(&mut d, 6, true), 100 + (size - 1) as usize);
        assert_eq!(items::count(&d.bag, 288), 0);
        assert_eq!(d.coins, sale + sale2 * (size - 1));
        assert_eq!(click(&mut d, 6, true), 5);
        assert!(d.world.market.sold.is_empty());
    }
    #[test]
    fn village_trade_click_and_density() {
        for seed in 0..64 {
            let w = World::seeded(seed);
            assert!(towns(&w).count() >= 2);
            for i in towns(&w) {
                assert!((6..=10).contains(&population(&w, i)));
            }
        }
        let mut g = crate::game::Game::default();
        let d = &mut g.data;
        let i = towns(&d.world).next().unwrap();
        d.player = resident(d, i, 0);
        items::add(&mut d.bag, 4, 1);
        let pointer = g.origin() + g.data.player - vec2(0., 25.);
        g.update(
            &Controls {
                right: true,
                pointer,
                ..Default::default()
            },
            0.01,
        );
        assert_eq!(g.mode, Some(crate::inventory::Mode::Trade(i, 0)));
        let sale = offer(&g.data, i, 0, 4).unwrap().1;
        let mut inv = crate::inventory::Inventory::default();
        assert!(!inv.update(
            &mut g.data,
            g.mode.unwrap(),
            &Controls {
                pressed: true,
                pointer: row(0, 4).center(),
                ..Default::default()
            }
        ));
        assert_eq!(g.data.coins, sale);
        assert_eq!(items::count(&g.data.bag, 4), 0);
    }
}
