//! 分圈普查普通石头、煤与粘土矿。只补缺该矿的岛，不改变既有资源顺序和冷却。
use super::{Node, OceanSeed, World};
use crate::{items::CLAY_ORE, water::Water};
use macroquad::prelude::*;

const ROCK: usize = 3;
const COAL: usize = 10;

impl World {
    pub(crate) fn seed_stones(&mut self, seed: u64, water: &Water) {
        if self.isles.is_empty() {
            return;
        }
        if !self.stones_surveyed {
            self.supplement(seed, water, ROCK);
            self.stones_surveyed = true;
        }
        // 旧档即使完成过石头普查，也需要独立补煤。保留原矿和冷却，不反复重生。
        if !self.coal_surveyed {
            self.supplement(seed ^ 0xa461_b3cf_59de, water, COAL);
            self.coal_surveyed = true;
        }
        // 与旧石头、煤矿分开标记。铺地板清除矿床后再次读档不在别处补回。
        if !self.clay_surveyed {
            self.supplement(seed ^ 0x1d8a_a5c1_4c41, water, CLAY_ORE);
            self.clay_surveyed = true;
        }
    }

    fn supplement(&mut self, seed: u64, water: &Water, kind: usize) {
        let n = self.isles.len();
        let mut covered = vec![false; n];
        // 只扫描一次。把冷却中的矿和树苗也算入占地，防止下一次刷新重叠。
        let mut local = vec![Vec::new(); n];
        for node in &self.nodes {
            for (i, s) in self.nearby_indexed(node.p) {
                if node.p.distance_squared(s.p) > (s.r * 1.16 + 80.).powi(2) {
                    continue;
                }
                local[i].push(node.p);
                if node.kind == kind && s.distance(node.p) < 0. {
                    covered[i] = true
                }
            }
        }
        let mut rng = OceanSeed(seed ^ 0x51e5_6d37_311a_d587);
        let mut deficit = 0;
        for group in [
            0..6.min(n),
            6.min(n)..14.min(n),
            14.min(n)..24.min(n),
            24.min(n)..n,
        ] {
            let mut order: Vec<_> = group
                .clone()
                .filter(|&i| !covered[i])
                .map(|i| (rng.unit(), i))
                .collect();
            order.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            let existing = group.len() - order.len();
            let target = match kind {
                COAL => (2 * group.end + 2) / 5 - (2 * group.start + 2) / 5,
                // 近海每圈约半数岛屿，远洋约四分之一；不改变各岛主矿。
                CLAY_ORE => group.len().div_ceil(if group.start < 24 { 2 } else { 4 }),
                _ => (3 * group.len()).div_ceil(4),
            };
            deficit += target.saturating_sub(existing);
            for (_, i) in order {
                if deficit == 0 {
                    break;
                }
                if kind == CLAY_ORE && self.isles[i].special() == 3 {
                    continue;
                }
                if let Some(p) = self.stone_site(i, &local[i], seed, water) {
                    self.nodes.push(Node {
                        kind,
                        p,
                        cooldown: 0.,
                    });
                    deficit -= 1;
                }
            }
        }

    }

    fn stone_site(&self, i: usize, taken: &[Vec2], seed: u64, water: &Water) -> Option<Vec2> {
        let s = self.isles[i];
        let mut rng =
            OceanSeed(seed ^ u64::from(s.shape) << 32 ^ u64::from(s.p.y.to_bits()) ^ 0x98df71);
        (0..96).find_map(|_| {
            let p = s.p
                + Vec2::from_angle(rng.unit() * std::f32::consts::TAU)
                    * s.r
                    * (0.32 + 0.55 * rng.unit());
            let clear = |q: Vec2| (q - p).abs().max_element() >= 72.;
            // 岛心预留地牢入口。旧档中玩家改造的空地也跳过。
            (s.p.distance_squared(p) > 84. * 84.
                && s.distance(p) < -32.
                && self.distance(p) < -32.
                && taken.iter().all(|q| q.distance_squared(p) >= 72. * 72.)
                && !crate::village::reserved(self, p)
                && !crate::industry::overlap(self, p, 40.)
                && !water.overlaps(p, 36.)
                && self.built.iter().all(|b| clear(b.p))
                && self.lights.iter().all(|l| clear(l.p))
                && self
                    .farmland
                    .iter()
                    .chain(&self.patches)
                    .chain(&self.fires)
                    .chain(&self.digs)
                    .chain(&self.inlets)
                    .copied()
                    .all(clear))
            .then_some(p)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn count(w: &World, group: std::ops::Range<usize>) -> usize {
        group
            .filter(|&i| {
                w.nodes
                    .iter()
                    .any(|n| n.kind == ROCK && w.isles[i].distance(n.p) < 0.)
            })
            .count()
    }
    #[test]
    fn clay_deposits_are_seeded_once_and_respect_existing_sites() {
        let water = Water::default();
        for seed in [0, 7, 73, 845, u64::MAX] {
            let w = World::seeded(seed);
            let clay = |w: &World| {
                w.nodes.iter().filter(|n| n.kind == CLAY_ORE)
                    .map(|n| n.p).collect::<Vec<_>>()
            };
            let sites = clay(&w);
            assert_eq!(sites.len(), 106);
            let nearby = sites.iter()
                .filter(|&&p| w.isles[..6].iter().any(|isle| isle.distance(p) < 0.));
            assert!(nearby.count() >= 2);
            let mut old = serde_json::to_value(&w).unwrap();
            old.as_object_mut().unwrap().remove("clay_surveyed");
            let mut upgraded: World = serde_json::from_value(old).unwrap();
            upgraded.nodes.retain(|n| n.kind != CLAY_ORE);
            let prefix = serde_json::to_vec(&upgraded.nodes).unwrap();
            let before = upgraded.nodes.len();
            upgraded.seed_stones(seed, &water);
            assert_eq!(clay(&upgraded), sites);
            assert_eq!(serde_json::to_vec(&upgraded.nodes[..before]).unwrap(), prefix);
            upgraded.nodes.truncate(before);
            upgraded.clay_surveyed = false;
            upgraded.farmland.push(sites[0]);
            upgraded.seed_stones(seed, &water);
            assert!(clay(&upgraded).iter().all(|p| p.distance(sites[0]) >= 72.));
            upgraded.nodes.pop();
            let once = clay(&upgraded);
            upgraded.seed_stones(seed, &water);
            assert_eq!(clay(&upgraded), once);
        }
    }

    #[test]
    fn coal_coverage_and_one_time_upgrade() {
        for seed in [0, 7, 73, 845, u64::MAX] {
            let mut w = World::seeded(seed);
            let coverage = |w: &World| w.isles.iter().filter(|s| w.nodes.iter().any(|n| {
                n.kind == COAL && n.p.distance_squared(s.p) < (s.r*1.16).powi(2) && s.distance(n.p) < 0.
            })).count();
            assert!((160..=170).contains(&coverage(&w)), "{seed}: {}", coverage(&w));
            w.nodes.retain(|n| n.kind != COAL || n.p.length() < 7200.);
            w.coal_surveyed = false;
            w.seed_stones(seed, &Water::default());
            assert!(coverage(&w) >= 160);
            w.nodes.pop();
            let len = w.nodes.len();
            w.seed_stones(seed, &Water::default());
            assert_eq!(len, w.nodes.len());
        }
    }
    #[test]
    fn normal_stones_cover_each_belt_and_respawn() {
        for seed in [0, 1, 3, 7, 42, 73, 522, 845, u64::MAX] {
            let mut w = World::seeded(seed);
            println!(
                "seed={seed} near={} ocean={} total={}",
                count(&w, 0..24),
                count(&w, 24..400),
                count(&w, 0..400)
            );
            for belt in [0..6, 6..14, 14..24, 24..400, 0..400] {
                assert!(count(&w, belt.clone()) * 3 >= belt.len() * 2);
            }
            let n = w
                .nodes
                .iter_mut()
                .find(|n| n.kind == ROCK && n.p.length() > 7200.)
                .unwrap();
            let p = n.p;
            n.cooldown = super::super::respawn(ROCK);
            w.grow(1.);
            assert!(w.nodes.iter().any(|n| n.p == p && n.cooldown > 0.));
            w.grow(super::super::respawn(ROCK));
            assert!(w.nodes.iter().any(|n| n.p == p && n.cooldown == 0.));
        }
    }
    #[test]
    fn old_world_only_adds_missing_sites_and_respects_player_land() {
        let mut w = World::seeded(73);
        let water = Water::default();
        let p = w.nodes.iter().rev().find(|n| n.kind == ROCK).unwrap().p;
        w.nodes.retain(|n| n.kind != ROCK || n.p.length() < 7200.);
        w.farmland.push(p);
        let old = w.nodes.len();
        let mut legacy = serde_json::to_value(&w).unwrap();
        legacy.as_object_mut().unwrap().remove("stones_surveyed");
        let mut w: World = serde_json::from_value(legacy).unwrap();
        w.seed_stones(73, &water);
        assert!(count(&w, 0..400) >= 267);
        assert!(w.nodes[old..].iter().all(|n| n.kind == ROCK
            && n.p.distance(p) >= 72.
            && !crate::village::reserved(&w, n.p)));
        w.nodes.pop();
        let bytes = serde_json::to_vec(&w).unwrap();
        w.seed_stones(73, &water);
        assert_eq!(bytes, serde_json::to_vec(&w).unwrap());
    }
}
