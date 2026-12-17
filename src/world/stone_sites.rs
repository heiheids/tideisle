//! 普通石头仍是 kind=3 的天然资源。只补空岛，不改变既有资源顺序和冷却。
//! 近海各圈和远洋分别抽取约四分之三，避免只在遥远的岛上达到总数指标。
use super::{Node, OceanSeed, World};
use crate::water::Water;
use macroquad::prelude::*;

const ROCK: usize = 3;

impl World {
    pub(crate) fn seed_stones(&mut self, seed: u64, water: &Water) {
        if self.stones_surveyed || self.isles.is_empty() {
            return;
        }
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
                if node.kind == ROCK && s.distance(node.p) < 0. {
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
            deficit += (3 * group.len()).div_ceil(4).saturating_sub(existing);
            for (_, i) in order {
                if deficit == 0 {
                    break;
                }
                if let Some(p) = self.stone_site(i, &local[i], seed, water) {
                    self.nodes.push(Node {
                        kind: ROCK,
                        p,
                        cooldown: 0.,
                    });
                    deficit -= 1;
                }
            }
        }
        // 以后铺地板、挖除地面等操作可以主动封掉刷新点，读档不再另找位置补回。
        self.stones_surveyed = true;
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
