//! 归属按角色隔离，房主只发送当前角色的 loot，其他角色数据不进入快照。
use crate::{
    biome::Biome::{self, *},
    gear, items,
    save::Island,
};
use macroquad::prelude::*;
mod affinity;
mod display;
pub(crate) use affinity::{favored, hint, vault_rune};
pub(crate) use display::{clicked, draw};
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Drop {
    pub p: Vec2,
    pub item: items::Stack,
    pub expires: f32,
    #[serde(default)]
    pub death: bool,
}
impl Drop {
    pub fn new(p: Vec2, item: items::Stack, t: f32) -> Self {
        Self {
            p,
            item,
            expires: t + 600.,
            death: false,
        }
    }
    pub fn death(p: Vec2, item: items::Stack, t: f32) -> Self {
        Self { p, item, expires: t + 1200., death: true }
    }
}
/// 最近的可收取物优先，距离相同先取即将过期的。若全都装不下，仍返回最近项供界面提示。
pub fn focus(d: &Island) -> Option<(usize, bool)> {
    // 只有附近确实有掉落时才生成地图；一次筛选最多构建一份。
    let mut room = None;
    d.loot
        .iter()
        .enumerate()
        .filter_map(|(i, v)| {
            let dist = v.p.distance_squared(d.player);
            if v.expires <= d.time || dist >= 75. * 75. {
                return None;
            }
            if room
                .get_or_insert_with(|| crate::ruins::at(&d.world, d.player))
                .as_ref()
                .is_some_and(|r| !r.clear(d.player, v.p))
            {
                return None;
            }
            Some((i, items::fits(&d.bag, v.item.id, v.item.n), dist, v.expires))
        })
        .min_by(|a, b| {
            b.1.cmp(&a.1)
                .then_with(|| a.2.total_cmp(&b.2))
                .then_with(|| a.3.total_cmp(&b.3))
        })
        .map(|(i, ok, ..)| (i, ok))
}

pub fn pickup(d: &mut Island) -> Option<items::Stack> {
    let (i, true) = focus(d)? else { return None };
    take(d, i)
}

/// 自动拾取必须重新检查角色自己的掉落、距离与墙体，不能信任客户端索引。
pub(crate) fn take(d: &mut Island, i: usize) -> Option<items::Stack> {
    let drop = d.loot.get(i)?;
    if drop.expires <= d.time
        || drop.p.distance_squared(d.player) >= 75. * 75.
        || crate::ruins::region(d.player) != crate::ruins::region(drop.p)
        || crate::ruins::at(&d.world, d.player).is_some_and(|r| !r.clear(d.player, drop.p))
    {
        return None;
    }
    let s = drop.item;
    items::put(&mut d.bag, s).then(|| {
        d.loot.swap_remove(i);
        s
    })
}

pub fn expire(d: &mut Island) {
    d.loot.retain(|v| v.expires > d.time);
    for h in &mut d.others {
        h.loot.retain(|v| v.expires > d.time);
    }
}
mod dungeon;
pub(crate) use dungeon::vault;
fn surface_rare(level: u8, rank: u8, ticket: u8) -> bool {
    level >= 6 && (rank == 2 || rank == 1 && ticket == 0)
}
#[test]
fn surface_gate_keeps_one_tenth_of_non_boss_rare_rolls() {
    for (level,rank,expected) in [(5,1,0),(7,0,0),(6,1,1),(12,2,10)] {
        assert_eq!((0..10).filter(|&ticket| surface_rare(level,rank,ticket)).count(),expected);
    }
}
fn roll(kind: usize, level: u8, rank: u8, biome: Biome) -> items::Stack {
    // 物品种类和品质分开：不改变原来的武器、防具、饰品掉落池。
    let rare = rank > 0 && level >= 6;
    let roll = rand::gen_range(0, 100);
    let drop = if level >= 4 && roll < 6 + level as i32 * 2 {
        rand::gen_range(27, 30)
    } else if rare && (rank == 2 || roll < 60) {
        match rand::gen_range(0, 5) {
            0 => rand::gen_range(360, 364),
            1 | 2 => rand::gen_range(238, 242),
            _ => rand::gen_range(275, 279),
        }
    } else if rank > 0 || level >= 7 || level > 0 && roll < 18 + level as i32 * 5 {
        if level >= 5 {
            rand::gen_range(246, 250)
        } else {
            rand::gen_range(222, 230)
        }
    } else {
        match kind {
            5..=8 => match biome {
                Dune => 15,
                Mangrove => 269,
                Caldera => 16,
                Cedar | Snow => 17,
                Grove => 269,
                Meadow => 9,
            },
            10 if biome == Snow => 17,
            11 if biome == Grove => 75,
            10 => 1,
            11 => 2,
            12 => 10,
            _ => 76,
        }
    };
    // 掉落只抽取一次。满包时原封不动留在世界里，换角色或重载都不能重新抽取。
    items::Stack {
        id: drop,
        n: 1,
        reforges: 0,
        roll: if gear::equipment(drop) {
            affinity::local_roll(drop, surface_rare(level, rank, rand::gen_range(0, 10)), biome)
        } else {
            Default::default()
        },
    }
}
#[cfg(test)]
pub fn award(d: &mut Island, kind: usize, level: u8, rank: u8, p: Vec2) -> usize {
    trophy(d, kind, level, rank, p, None)
}
/// 专属武器仅替换主掉落，词条、皮毛和宝石仍按席位独立结算。
pub(crate) fn trophy(
    d: &mut Island,
    kind: usize,
    level: u8,
    rank: u8,
    p: Vec2,
    special: Option<usize>,
) -> usize {
    let interior = crate::ruins::at(&d.world, p);
    let biome = interior.as_ref().map_or_else(
        || d.world.region(p).map_or(Meadow, |v| v.biome),
        |r| r.isle.biome,
    );
    // 击杀发生在墙边时，不把额外宝石弹进墙里。
    let side = p + vec2(26., 0.);
    let gem_pos = if interior.as_ref().is_none_or(|r| r.clear(p, side)) {
        side
    } else {
        p
    };
    let now = d.time;
    let draw = || match &interior {
        Some(r) => dungeon::drop(biome, r.tier(), rank),
        None => roll(kind, level, rank, biome),
    };
    let swarm = rank == 0 && (13..=21).contains(&kind);
    let double = d.challenge && crate::wild::hostile(kind);
    distribute(d, !swarm && (rank > 0 || level >= 7), |loot, luck| {
        let start = loot.len();
        let item = special.map_or_else(draw, |id| items::Stack {
            id,
            n: 1,
            reforges: 0,
            roll: gear::roll(id, true),
        });
        loot.push(Drop::new(p, item, now));
        // 昼行猛兽固定额外提供一份皮毛，不挤占原来的群系材料或稀有装备。
        if matches!(kind, 5..=7) {
            loot.push(Drop::new(
                p,
                items::Stack {
                    id: 288,
                    n: 1,
                    ..Default::default()
                },
                now,
            ));
        }
        if luck > 0. && rand::gen_range(0., 1.) < luck {
            loot.push(Drop::new(p, draw(), now));
        }
        if rank == 2 || rank == 1 && rand::gen_range(0, 4) == 0 {
            loot.push(Drop::new(
                gem_pos,
                items::Stack {
                    id: crate::travel::GEM,
                    n: 1,
                    ..Default::default()
                },
                now,
            ));
        }
        // 按席位复制本次已抽中的结果，不重抽稀有度、词条或额外掉落。
        // 单个掉落仍是 1 件，符合装备与地面物品的存档约束。
        if double {
            loot.extend_from_within(start..);
        }
        item.id
    })
}

/// 当前角色可能是访客。每个合资格的角色调用一次完整抽取（包括额外宝石），
/// 只将当前角色的物品名返回给击杀提示，不能复用房主的结果。
fn distribute(
    d: &mut Island,
    party: bool,
    mut draw: impl FnMut(&mut Vec<Drop>, f32) -> usize,
) -> usize {
    let own = draw(&mut d.loot, d.bonds.bonus(0, d.time));
    if party {
        for h in d.others.iter_mut().filter(|h| h.present) {
            draw(&mut h.loot, h.bonds.bonus(0, d.time));
        }
    }
    own
}

#[test]
fn predators_add_one_hide_without_replacing_normal_loot() {
    let mut d = Island::default();
    let p = d.player;
    for kind in 0..=12 {
        d.loot.clear();
        let normal = award(&mut d, kind, 1, 0, p);
        assert_eq!(d.loot[0].item.id, normal);
        let hides: usize = d.loot.iter().filter(|v| v.item.id == 288).count();
        assert_eq!(hides, usize::from(matches!(kind, 5..=7)));
    }
}

#[test]
fn full_bag_skips_gear_and_keeps_original_roll() {
    let mut d = Island::default();
    let stack = |id, n| items::Stack {
        id,
        n,
        ..Default::default()
    };
    d.bag = vec![stack(1, items::STACK_LIMIT - 3)];
    let mut sword = stack(238, 1);
    sword.roll.grade = 3;
    d.loot = vec![
        Drop::new(d.player, sword, d.time),
        Drop::new(d.player + Vec2::X * 50., stack(1, 3), d.time),
    ];
    assert_eq!(pickup(&mut d).unwrap().n, 3);
    assert_eq!(d.bag[0].n, items::STACK_LIMIT);
    assert_eq!(focus(&d), Some((0, false)));
    assert!(pickup(&mut d).is_none());
    d.bag.push(Default::default());
    assert_eq!(pickup(&mut d).unwrap().roll.grade, 3);
    assert_eq!(d.bag[1].roll.grade, 3);
    assert!(d.loot.is_empty());
}

#[test]
fn pickup_respects_distance_and_deadline() {
    let mut d = Island {
        bag: vec![Default::default(); 4],
        ..Default::default()
    };
    for (x, ttl) in [(75., 60.), (40., 1.), (10., 100.), (10., 50.), (0., 0.)] {
        d.loot.push(Drop {
            p: d.player + Vec2::X * x,
            expires: d.time + ttl,
            death: false,
            item: items::Stack {
                id: 1,
                n: 1,
                ..Default::default()
            },
        });
    }
    assert_eq!(focus(&d), Some((3, true)));
    for _ in 0..3 {
        assert!(pickup(&mut d).is_some());
    }
    assert!(pickup(&mut d).is_none());
}

#[test]
fn corner_blocks_pickup_but_walking_around_works() {
    let mut d = Island {
        world: crate::world::World::seeded(73),
        bag: vec![Default::default(); 4],
        ..Default::default()
    };
    let gate = d
        .world
        .isles
        .iter()
        .find_map(|v| crate::ruins::enter(&d.world, v.p, v.p))
        .unwrap();
    let room = crate::ruins::at(&d.world, gate).unwrap();
    // 在真实地图上找内角，两端都能站人，但斜线会穿过墙角。
    for x in 1..crate::dungeon::SIDE {
        for y in 1..crate::dungeon::SIDE {
            let corner = room.offset + vec2(x as f32, y as f32) * crate::dungeon::TILE;
            for sx in [-1., 1.] {
                for sy in [-1., 1.] {
                    let a = corner + vec2(16. * sx, -34. * sy);
                    let b = corner + vec2(-34. * sx, 16. * sy);
                    let mid = corner + vec2(16. * sx, 16. * sy);
                    if room.fits(a)
                        && room.fits(b)
                        && room.clear(a, mid)
                        && room.clear(mid, b)
                        && !room.clear(a, b)
                    {
                        assert!(a.distance(b) < 75.);
                        d.player = a;
                        d.loot.push(Drop::new(
                            b,
                            items::Stack {
                                id: 1,
                                n: 1,
                                ..Default::default()
                            },
                            d.time,
                        ));
                        assert!(focus(&d).is_none() && pickup(&mut d).is_none());
                        d.player = mid;
                        assert_eq!(pickup(&mut d).unwrap().id, 1);
                        return;
                    }
                }
            }
        }
    }
    panic!("未找到有效墙角");
}
#[test]
fn each_online_hero_draws_once() {
    let mut d = Island {
        others: (0..8)
            .map(|i| crate::save::Hero {
                present: i != 2,
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    };
    d.swap_hero(6);
    // 用序号代替随机值。独立抽取允许碰巧相同，不能要求实测词条两两不同。
    let mut id = 221;
    assert_eq!(
        distribute(&mut d, true, |v, _| {
            id += 1;
            v.push(Drop::new(
                Vec2::ZERO,
                items::Stack {
                    id,
                    n: 1,
                    ..Default::default()
                },
                0.,
            ));
            id
        }),
        222
    );
    assert_eq!(id, 229);
    d.swap_hero(6);
    assert_eq!(d.others[5].loot[0].item.id, 222);
    assert!(d.others[2].loot.is_empty());
    let mut ids: Vec<_> = d
        .loot
        .iter()
        .chain(d.others.iter().flat_map(|h| &h.loot))
        .map(|v| v.item.id)
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, (222..=229).collect::<Vec<_>>());
}
#[test]
fn private_until_pickup_then_expire() {
    use crate::save::Hero;
    let mut d = Island {
        name: "Host".into(),
        ..Default::default()
    };
    for i in 0..8 {
        d.others.push(Hero {
            present: i < 7,
            ..Default::default()
        });
    }
    d.swap_hero(4);
    award(&mut d, 10, 11, 2, Vec2::ZERO);
    assert_eq!(d.loot.len(), 2);
    assert!(d.others[..7].iter().all(|h| h.loot.len() == 2));
    assert!(d.others[7].loot.is_empty());
    d.loot.clear();
    d.swap_hero(4);
    assert_eq!(d.loot.len(), 2);
    assert!(d.others[3].loot.is_empty());
    d.time = 599.9;
    expire(&mut d);
    assert_eq!(d.loot.len(), 2);
    d.time = 600.;
    expire(&mut d);
    assert!(d.loot.is_empty() && d.others.iter().all(|h| h.loot.is_empty()));
}
