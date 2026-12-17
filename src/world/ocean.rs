//! 远洋只追加在旧群岛之后。岛序用于副本和商人存档，旧区永不重排。
use super::*;
use crate::biome::{ALL, Biome};
use std::f32::consts::TAU;

const OLD_EDGE: f32 = 7200.;
const OUTER: usize = 376;
const SPECIAL: usize = 20;

impl Isle {
    // 外岛的岸线键同时携带岛型；没有新存档字段，也不会把旧噪声键误认成蛇岛。
    pub(crate) fn outer(&self) -> bool {
        self.p.abs().max_element() > OLD_EDGE
    }
    pub fn special(&self) -> u8 {
        if self.outer() {
            ((self.shape >> 13) & 3) as u8
        } else {
            0
        }
    }
    pub fn variant(&self) -> u8 {
        ((self.shape >> 15) & 1) as u8
    }
}

impl World {
    /// 读档时验证二分查找的前提。旧档可没有远洋，绝不能通过排序修复岛序。
    pub(crate) fn island_index_valid(&self) -> bool {
        let n = self.isles.iter().take_while(|s| !s.outer()).count();
        let (core, outer) = self.isles.split_at(n);
        (outer.is_empty() || outer.len() == OUTER)
            && outer.windows(2).all(|pair| pair[0].p.x <= pair[1].p.x)
            && self.isles.iter().all(|s| s.r > 0. && s.r <= 656.)
            && core
                .iter()
                .all(|s| s.p.abs().max_element() + s.r * 1.16 + 256. <= 7500.)
            && outer.iter().all(|s| {
                let x = s.p.abs().max_element();
                x >= 7100. + 1024. && x + s.r * 1.16 + 60. <= LIMIT
            })
    }
    /// 远洋后缀固定按 x 排序，二分定位后通常只需检查 6~10 座。保留存档索引供村镇选址。
    pub(crate) fn nearby_indexed(&self, p: Vec2) -> impl Iterator<Item = (usize, &Isle)> {
        // 656 × 1.16 + 256 < 1024；旧区连同深海过渡带也不会越过 7500。
        let n = self.isles.len();
        let has_outer = n >= OUTER && self.isles[n - 1].p.abs().max_element() > OLD_EDGE;
        let (old, outer) = self.isles.split_at(if has_outer { n - OUTER } else { n });
        let core = if p.abs().max_element() <= 7500. || !has_outer {
            old
        } else {
            &[]
        };
        let (a, b) = if p.abs().max_element() < 7100. || outer.is_empty() {
            (0, 0)
        } else {
            (
                outer.partition_point(|s| s.p.x < p.x - 1024.),
                outer.partition_point(|s| s.p.x <= p.x + 1024.),
            )
        };
        let first = old.len() + a;
        core.iter().enumerate().chain((first..).zip(&outer[a..b]))
    }
}

/// 新世界在旧版重塑后调用；旧档先完成树桩、海岸等历史迁移，再调用一次即可。
pub fn expand(w: &mut World, seed: u64) {
    if w.isles.iter().any(|s| s.p.abs().max_element() > OLD_EDGE) {
        return;
    }
    let start = w.isles.len();
    let mut rng = OceanSeed(seed ^ 0x53c7_32ed_194f_b881);
    w.isles.reserve(OUTER);
    // 等概率散点带最短航道约束，不使用同心圈或方格。拒绝采样区域远小于总面积。
    // 先投放特色岛，避免位置排序使西半边全是特色岛。
    for j in 0..OUTER {
        let p = loop {
            let p = (vec2(rng.unit(), rng.unit()) * 2. - Vec2::ONE) * (LIMIT - 880.);
            if p.abs().max_element() > OLD_EDGE + 1040.
                && w.isles[start..]
                    .iter()
                    .all(|s| s.p.distance_squared(p) > 2048. * 2048.)
            {
                break p;
            }
        };
        let special = if j < SPECIAL { 1 + j as u32 % 3 } else { 0 };
        let biome = match special {
            1 => Biome::Mangrove,
            2 => Biome::Cedar,
            3 => Biome::Snow,
            _ => ALL[(j / 2) % ALL.len()],
        };
        // 同种群系两种变体成对投放，但空间位置完全独立。第 13~15 位不参与湾口朝向。
        let shape = ((rng.unit() * 65536.) as u32) << 16
            | (rng.unit() * 8192.) as u32
            | (special << 13)
            | (((j & 1) as u32) << 15);
        let shape = if shape <= 255 { shape | 0x10000 } else { shape };
        let r = if special == 2 {
            535. + rng.unit() * 17.
        } else {
            385. + rng.unit() * 140.
        };
        let ore = 11 + (rng.unit() * 7.) as usize;
        w.isles.push(Isle {
            gate: None,
            p,
            r,
            shape,
            biome,
            phase: rng.unit() * TAU,
            ore,
        });
    }
    w.isles[start..].sort_unstable_by(|a, b| a.p.x.total_cmp(&b.p.x));
    let towns: Vec<_> = crate::village::towns(w).collect();
    for i in start..w.isles.len() {
        resources(w, i, towns.contains(&i), &mut rng);
    }
    crate::orchard::populate(w, seed);
    crate::stone::populate(w, seed);
}

fn resources(w: &mut World, index: usize, town: bool, rng: &mut OceanSeed) {
    let s = w.isles[index];
    let start = w.nodes.len();
    let trees = match s.special() {
        2 => 38,
        3 => 0,
        _ => 2 + usize::from(s.variant()),
    };
    let forage = match s.biome {
        Biome::Cedar | Biome::Grove => 2,
        Biome::Mangrove => 5,
        Biome::Dune => 4,
        _ => 10,
    };
    for kind in [s.ore, forage]
        .into_iter()
        .chain((0..trees).map(|j| (j + 1) % 2))
    {
        for _ in 0..96 {
            let p = s.p + Vec2::from_angle(rng.unit() * TAU) * s.r * (0.19 + 0.82 * rng.unit());
            if s.distance(p) > -23.
                || (town && crate::village::reserved_on(w, index, p))
                || w.nodes[start..]
                    .iter()
                    .any(|o| o.p.distance_squared(p) < 61. * 61.)
            {
                continue;
            }
            w.nodes.push(Node {
                p,
                kind,
                cooldown: 0.,
            });
            break;
        }
    }
}

#[test]
fn legacy_sites_and_index_contract() {
    let mut w = World::original(73);
    for (i, s) in w.isles.iter_mut().enumerate() {
        s.biome = crate::biome::TYPES[i % 4];
    }
    let sites = |w: &World| {
        w.isles
            .iter()
            .enumerate()
            .filter_map(|(i, s)| crate::dungeon::site(&w.isles, s).then_some(i))
            .collect::<Vec<_>>()
    };
    let legacy = sites(&w);
    assert_eq!(legacy.len(), 8);
    assert!(w.island_index_valid());
    let start = w.isles.len();
    expand(&mut w, 73);
    assert!(w.island_index_valid());
    let expanded = sites(&w);
    assert_eq!(expanded[..legacy.len()], legacy);
    assert_eq!(expanded.len(), legacy.len() + 3);
    assert!(expanded[legacy.len()..].iter().all(|&id| id >= start));
    let towns: Vec<_> = crate::village::towns(&w).collect();
    for (i, s) in w.isles.iter().enumerate() {
        assert_eq!(
            crate::village::towns_near(&w, s.p).any(|v| v == i),
            towns.contains(&i)
        );
    }
    w.isles[start..].reverse();
    assert!(!w.island_index_valid());
    w.isles[start..].reverse();
    w.isles.pop();
    assert!(!w.island_index_valid());
}

#[test]
fn outer_distribution_and_idempotence() {
    for seed in [0, 73, u64::MAX] {
        let mut w = World::seeded(seed);
        let snapshot = serde_json::to_vec(&w).unwrap();
        expand(&mut w, seed);
        assert_eq!(serde_json::to_vec(&w).unwrap(), snapshot);
        let outer = &w.isles[24..];
        assert_eq!(outer.len(), OUTER);
        assert_eq!(outer.iter().filter(|s| s.special() != 0).count(), SPECIAL);
        assert!(outer.windows(2).all(|pair| pair[0].p.x <= pair[1].p.x));
        for b in ALL {
            for v in [0, 1] {
                assert!(
                    outer
                        .iter()
                        .any(|s| s.biome == b && s.special() == 0 && s.variant() == v)
                );
            }
        }
        for s in outer {
            assert!(s.p.abs().max_element() + s.r * 1.16 + 60. < LIMIT);
            assert_eq!(w.region(s.p), Some(s));
            assert!(
                w.nodes
                    .iter()
                    .any(|n| n.kind == s.ore && n.p.distance(s.p) <= 1.16 * s.r)
            );
            if s.special() == 2 {
                assert!(
                    w.nodes
                        .iter()
                        .filter(|n| n.kind < 2 && n.p.distance(s.p) <= 1.16 * s.r)
                        .count()
                        >= 20
                );
            }
        }
        assert!(crate::village::towns(&w).all(|i| w.isles[i].special() != 1));
    }
}
