//! 远洋采石与切石。矿脉直接复用 Node 的坐标、冷却和存档结构，
//! 七种石材按相同次序占用原石、填海块和地板三组连续编号。
use crate::{
    biome::Biome,
    world::{Node, OceanSeed, World},
};
use macroquad::prelude::*;
use std::f32::consts::TAU;

pub fn resource(kind: usize) -> bool {
    matches!(kind, 331 | 339..=345 | crate::items::CLAY_ORE)
}

pub fn color(id: usize) -> u32 {
    if id == crate::items::CLAY_ORE {
        return 0xde713b;
    }
    if id == 331 {
        return 0x71dafa;
    }
    [
        0xbad0cb, 0x455464, 0x302042, 0xbf625c, 0xe3dfd2, 0xdeac59, 0x687588,
    ][(id - 339) % 7]
}

/// 只给扩展航区追加资源，旧岛的建筑、玩家栽种以及已铺地板不会被覆盖。
/// 各岛独立取种，采样失败不改变下一岛的位置或物种。
pub fn populate(w: &mut World, seed: u64) {
    let towns: Vec<_> = crate::village::towns(w).collect();
    // 外岛间距远大于采样范围：只需索引已有资源，新岩石仅在本岛内互斥。
    let mut occupied: Vec<_> = w.nodes.iter().map(|n| n.p).collect();
    occupied.sort_unstable_by(|a, b| a.x.total_cmp(&b.x));
    let mut local = Vec::new();
    for (index, s) in w.isles.iter().enumerate() {
        if s.p.abs().max_element() <= 7200. {
            continue;
        }
        let kinds = if s.special() == 3 {
            [331, 331, 331]
        } else {
            match s.biome {
                Biome::Caldera => [340, 341, 342],
                Biome::Dune => [344, 339, 345],
                Biome::Snow => [343, 339, 340],
                Biome::Grove => [342, 343, 344],
                Biome::Mangrove => [345, 340, 339],
                _ => [339, 345, 343],
            }
        };
        let mut rng = OceanSeed(seed ^ (u64::from(s.shape) << 32) ^ u64::from(s.p.x.to_bits()));
        local.clear();
        let reach = s.r + 61.;
        let left = occupied.partition_point(|p| p.x < s.p.x - reach);
        let right = occupied.partition_point(|p| p.x <= s.p.x + reach);
        local.extend(
            occupied[left..right]
                .iter()
                .copied()
                .filter(|p| (p.y - s.p.y).abs() <= reach),
        );
        let town = towns.contains(&index);
        // 冰山岛数量稀少，集中铺开 18 座小冰山，便于一次远航备足冰块。
        let count = if s.special() == 3 { 18 } else { 3 };
        for kind in kinds.into_iter().cycle().take(count) {
            for _ in 0..64 {
                let p =
                    s.p + Vec2::from_angle(rng.unit() * TAU) * (s.r * (0.22 + 0.68 * rng.unit()));
                if s.distance(p) > -23.
                    || local.iter().any(|q| p.distance_squared(*q) < 61. * 61.)
                    || (town && crate::village::reserved_on(w, index, p))
                {
                    continue;
                }
                local.push(p);
                w.nodes.push(Node {
                    p,
                    kind,
                    cooldown: 0.,
                });
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::{can_hit, minimum_tool},
        items, settlement,
    };

    #[test]
    fn clay_is_mineable_by_stone_pick_and_regrows_in_place() {
        use crate::{game::Game, input::Controls, items::CLAY_ORE};
        let mut g = Game::default();
        g.data.wild = crate::wild::Wild::quiet();
        let p = g.data.world.nodes.iter().find(|n| n.kind == CLAY_ORE).unwrap().p;
        g.data.player = p;
        g.data.bag[56 + g.data.selected] = items::Stack { id: 31, n: 1, ..Default::default() };
        let hit = Controls {
            pointer: g.origin() + p - Vec2::Y * 28.,
            pressed: true,
            ..Default::default()
        };
        g.update(&hit, 0.05);
        assert_eq!(g.work.as_ref().unwrap().at, p);
        for _ in 0..30 {
            g.update(&Controls::default(), 0.05);
        }
        assert_eq!(items::count(&g.data.bag, CLAY_ORE), 3);
        assert!(g.target(p).is_none());
        g.data.world.grow(crate::world::respawn(CLAY_ORE));
        assert_eq!(g.data.world.nodes[g.target(p).unwrap()].kind, CLAY_ORE);
    }

    #[test]
    fn deposits_are_reachable_and_only_icebergs_yield_ice() {
        let w = World::seeded(73);
        for id in [331, 339, 340, 341, 342, 343, 344, 345, items::CLAY_ORE] {
            assert!(w.nodes.iter().any(|n| n.kind == id));
            let tool = minimum_tool(id);
            for pick in [31, 35, 38] {
                assert_eq!(can_hit(Some(pick), id), pick >= tool);
            }
            assert!(!can_hit(Some(39), id));
        }
        for n in w.nodes.iter().filter(|n| resource(n.kind)) {
            let i = w.region(n.p).unwrap();
            assert_eq!(n.kind == 331, i.special() == 3);
            assert!(i.distance(n.p) <= -23.);
        }
    }

    #[test]
    fn cut_stone_round_trip() {
        let bench = items::recipes(1);
        let mut d = crate::save::Island::default();
        d.world.nodes.clear();
        d.world.isles.clear();
        let p = vec2(660., 20.);
        d.world.patches.push(p - Vec2::X * 80.);
        for id in 339..=345 {
            let q = p + Vec2::X * ((id - 339) as f32 * 80.);
            let fill = id + 7;
            let floor = id + 38;
            for out in [fill, floor] {
                let recipe = bench.iter().find(|r| r.out == out).unwrap();
                assert_eq!(recipe.cost, vec![(id, 1)]);
                assert_eq!(recipe.n, 1);
            }
            assert!(items::fill(fill) && settlement::placeable(floor) && settlement::floor(floor));
            assert!(d.world.place(fill, q, 0.));
            assert_eq!(d.world.fill_item(id - 338), fill);
            let tile = q;
            assert!(d.world.place(floor, tile, 0.));
            d.player = q;
            assert!(settlement::recover(&mut d, tile).is_some());
            assert_eq!(items::count(&d.bag, floor), 1);
        }
    }
}
