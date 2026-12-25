//! 摇树不占用采集动作。进度属于树，房主按模拟时钟串行结算所有人的点击。
use super::*;
use world::{SHAKE_INTERVAL, Shake};

/// 右键和斧头共用命中区，不会因手持其他工具而选中树下的矿石。
pub(super) fn hit(n: &world::Node, p: Vec2) -> bool {
    let v = n.p - p;
    n.kind < 2 && n.cooldown <= 0. && v.x.abs() < 40. && (-9.0..122.).contains(&v.y)
}

pub(super) fn rewards(extra: u32, tree: Option<&crate::orchard::Tree>) -> Vec<(usize, u32)> {
    let sapling = tree.map_or(8, |t| t.sapling());
    // 工具与饰品只增加木材；树枝、树苗各自独立抽取，不能被加成推过上限。
    vec![
        (0, 4 + extra),
        (5, rand::gen_range(5, 11)),
        (sapling, rand::gen_range(2, 5)),
    ]
}

impl Game {
    // 玩家种植的浆果丛是建筑，橡胶树则在工业资源层；均不是普通树的 Node。
    // 只退还一份种植材料，成熟产物仍由采摘和割胶结算，不因砍掉、重种重复产出。
    pub(super) fn uproot(&mut self, p: Vec2) -> bool {
        use crate::{industry, settlement};
        let d = &self.data;
        let (at, item, site) = if let Some(h) = settlement::hit(&d.world, p)
            && h.id == settlement::BERRIES
        {
            (h.p, 75, Some(h.i))
        } else if let Some(at) = d.world.factory.resources.rubber_root(p, d.time) {
            (at, industry::catalog::RUBBER_TREE, None)
        } else {
            return false;
        };
        if at.distance(d.player) > REACH {
            self.warn("走近植物再砍伐", "Move closer to uproot the plant");
            return true;
        }
        self.stop();
        if !self.data.rules.creative() && !self.grant(at, &[(item, 1)]) {
            return true;
        }
        let w = &mut self.data.world;
        if let Some(i) = site {
            // 不移动其它联机玩家已打开的工作站下标。
            w.built[i].id = settlement::VACANT;
        } else {
            industry::cut_tree(w, at);
        }
        self.dirty = true;
        self.cue = Some(Cue::Wood);
        true
    }

    pub(super) fn shake_tree(&mut self, p: Vec2) -> bool {
        let d = &self.data;
        let Some(root) = d
            .world
            .nodes
            .iter()
            .filter(|n| hit(n, p) && n.p.distance(d.player) <= REACH)
            .map(|n| n.p)
            .min_by(|a, b| {
                let hit = p + vec2(0., 19.);
                a.distance_squared(hit).total_cmp(&b.distance_squared(hit))
            })
        else {
            return false;
        };
        // 果树的右键只收果；先试装进背包再重新抽取周期，避免满包损失或联机重复采收。
        if let Some(i) = d.world.orchard.iter().position(|t| t.p == root) {
            let tree = d.world.orchard[i];
            self.stop();
            self.face(root - self.data.player);
            if tree.left > 0. {
                self.say(tree.label(self.data.en), Cue::Tap);
            } else if self.grant(root - vec2(0., 72.), &[(tree.fruit, rand::gen_range(2, 7))]) {
                self.data.world.orchard[i].restart();
            }
            return true;
        }
        // 残差还原精确的累计时间；容忍 60 Hz 等步长在半秒边界产生的舍入误差。
        let now = f64::from(d.time) + d.residual;
        let previous = d.world.shakes.iter().find(|s| s.p == root).copied();
        if now + 1e-7 < self.shake_until
            || previous.is_some_and(|s| now + 1e-7 < s.at + SHAKE_INTERVAL)
        {
            return true;
        }
        let count = previous.map_or(1, |s| (s.count % 3 + 1) % 3);
        self.stop();
        self.face(root - self.data.player);
        if count == 0 {
            // 满包不消耗第三下，腾出空间后可直接重试。
            if !self.grant(root - vec2(0., 72.), &[(5, 1)]) {
                return true;
            }
        } else {
            let label = if self.data.en {
                "Shake for a twig"
            } else {
                "摇树取树枝"
            };
            self.say(format!("{label} · {count}/3"), Cue::Wood);
        }
        self.shake_until = now + SHAKE_INTERVAL;
        let shakes = &mut self.data.world.shakes;
        let shake = Shake {
            p: root,
            at: now,
            count,
        };
        if let Some(slot) = shakes.iter_mut().find(|s| s.p == root) {
            *slot = shake;
        } else {
            shakes.push(shake);
        }
        true
    }
}
