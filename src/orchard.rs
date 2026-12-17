//! 果树沿用树木资源点，坐标关联品种和结果时钟。旧档不会凭空复活砍掉的树。
use crate::{
    biome::Biome,
    world::{OceanSeed, World},
};
use macroquad::prelude::*;
use std::collections::HashSet;

const DAY: f32 = 240.;
const OFFSET: usize = 6; // 319..=324 水果，325..=330 对应树苗。
const OLD_LIMIT: f32 = 7200.;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Tree {
    pub p: Vec2,
    pub fruit: usize,
    /// 从栽下或摘果开始计时；与 Node 的幼苗时钟同步推进，成熟停在 0。
    pub left: f32,
}
impl Tree {
    pub fn plant(p: Vec2, sapling: usize) -> Self {
        let mut t = Self {
            p,
            fruit: sapling - OFFSET,
            left: 0.,
        };
        t.restart();
        t
    }
    pub fn restart(&mut self) {
        self.left = rand::gen_range(2. * DAY, 3. * DAY);
    }
    pub fn sapling(&self) -> usize {
        self.fruit + OFFSET
    }
    pub fn label(&self, en: bool) -> String {
        let name = crate::items::name(self.fruit, en);
        let secs = self.left.ceil() as u32;
        match (en, secs) {
            (true, 0) => format!("{name} · RMB: pick"),
            (false, 0) => format!("{name} · 右键摘果"),
            (true, _) => format!("{name} · Ripe in {}:{:02}", secs / 60, secs % 60),
            (false, _) => format!("{name} · 距结果 {}:{:02}", secs / 60, secs % 60),
        }
    }
}
impl World {
    pub fn fruit_tree(&self, p: Vec2) -> Option<&Tree> {
        self.orchard.iter().find(|t| t.p == p)
    }
}

/// 新地图的近海六群系各有专属品种；移植后品种不受种植地影响。
pub fn nearby(w: &mut World, seed: u64) {
    select(w, seed, false);
}
/// 扩海和旧档升级只转换新增外岛自然树，不触碰玩家在旧海域栽种的树木。
pub fn populate(w: &mut World, seed: u64) {
    select(w, seed, true);
}
fn select(w: &mut World, seed: u64, outer: bool) {
    use Biome::*;
    let mut rng = OceanSeed(seed ^ 0x13af_d7b8_e1ba_6201);
    for isle in &w.isles {
        if (isle.p.abs().max_element() > OLD_LIMIT) != outer || isle.special() == 3 {
            continue;
        }
        let kind = match isle.biome {
            Snow => 319,
            Cedar => 320,
            Mangrove => 321,
            Dune => 322,
            Meadow | Grove => 323,
            Caldera => 324,
        };
        // 不增加碰撞点，也不会遮盖矿石和村庄。初始野树错开成熟，部分可直接采摘。
        let count = if isle.special() == 2 { 3 } else { 1 };
        for n in w
            .nodes
            .iter()
            .filter(|n| {
                n.kind < 2
                    && n.cooldown == 0.
                    && n.p.distance_squared(isle.p) < (isle.r * 1.16).powi(2)
                    && isle.distance(n.p) <= 0.
            })
            .take(count)
        {
            let cycle = (2. + rng.unit()) * DAY;
            let age = rng.unit() * 4. * DAY;
            let left = (cycle - age).max(0.);
            if w.fruit_tree(n.p).is_none() {
                w.orchard.push(Tree {
                    p: n.p,
                    fruit: kind,
                    left,
                });
            }
        }
    }
}

/// 网络快照也会校验。移除已匹配的根即可同时拒绝悬空记录和同点重复记录。
pub fn valid(w: &World) -> bool {
    if w.orchard.is_empty() {
        return true;
    }
    if w.orchard.len() > w.nodes.len() {
        return false;
    }
    let key = |p: Vec2| ((p.x + 0.).to_bits(), (p.y + 0.).to_bits());
    let mut roots: HashSet<_> = w
        .nodes
        .iter()
        .filter(|n| {
            (n.kind < 2 && n.cooldown == 0.)
                || (n.kind == 9 && (0. ..=crate::world::SAPLING_SECONDS).contains(&n.cooldown))
        })
        .map(|n| key(n.p))
        .collect();
    w.orchard.iter().all(|t| {
        t.p.is_finite()
            && (319..=324).contains(&t.fruit)
            && (0. ..=3. * DAY).contains(&t.left)
            && roots.remove(&key(t.p))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fruit_biomes_and_migration_are_repeatable() {
        let w = World::seeded(1051);
        assert!(valid(&w));
        let mut outer = HashSet::new();
        for t in &w.orchard {
            let isle = w.region(t.p).unwrap();
            assert_ne!(isle.special(), 3);
            if isle.p.abs().max_element() > OLD_LIMIT {
                outer.insert(t.fruit);
            }
        }
        assert_eq!(outer, (319..=324).collect());
        assert_eq!(w.orchard, World::seeded(1051).orchard);
        let mut json = serde_json::to_value(&w).unwrap();
        json.as_object_mut().unwrap().remove("orchard");
        let mut old: World = serde_json::from_value(json).unwrap();
        assert!(old.orchard.is_empty());
        populate(&mut old, 1051);
        assert!(valid(&old));
        assert!(
            old.orchard
                .iter()
                .all(|t| t.p.abs().max_element() > OLD_LIMIT)
        );
        let restored = old.orchard.clone();
        populate(&mut old, 1051);
        assert_eq!(old.orchard, restored);
    }

    #[test]
    fn floor_removal_and_validation() {
        let mut w = World::new();
        let p = crate::world::SPAWN;
        w.nodes.clear();
        w.orchard.clear();
        for id in 325..=330 {
            assert!(w.construct(id, p, 0., true));
            assert!(!w.construct(12, p, 0., true));
            assert!(valid(&w));
            let tree = w.orchard[0];
            assert_eq!(tree.sapling(), id);
            w.orchard.push(tree);
            assert!(!valid(&w));
            w.orchard.pop();
            let bytes = serde_json::to_vec(&w).unwrap();
            w = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(w.orchard, [tree]);
            w.orchard[0].left = 720.1;
            assert!(!valid(&w));
            w.orchard[0] = Tree { fruit: 325, ..tree };
            assert!(!valid(&w));
            w.orchard[0] = tree;
            // 铺地板按其自身尺寸吸附；以实际树根为准，避免旧测试依赖自由落点。
            let floor = crate::settlement::snap(250, tree.p);
            assert!(w.construct(250, floor, 0., true));
            assert!(w.nodes.is_empty() && w.orchard.is_empty());
            w.built.clear();
        }
    }
}
