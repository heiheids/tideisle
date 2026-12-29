//! 放置规则和建筑持久状态。配方只产出物品，只有放下实体后才允许使用设施。
use crate::{
    items::{Bag, Stack},
    world::{Node, World},
};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
pub struct Site {
    pub p: Vec2,
    pub id: usize,
    pub since: f32,
    /// 旧存档缺省为横向；仅纵向时在存档与联机快照中写入方向。
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub vertical: bool,
    pub chest: Bag,
}
impl Site {
    pub fn stage(&self, t: f32) -> usize {
        self.duration()
            .map_or(0, |s| ((t - self.since) * 2. / s).clamp(0., 2.) as usize)
    }
    pub fn remaining(&self, t: f32) -> Option<f32> {
        self.duration()
            .map(|seconds| (seconds - (t - self.since)).max(0.))
    }
    pub fn ripe(&self, t: f32) -> bool {
        self.stage(t) == 2
    }
    // 只记录生长时长；产量与收割后的地块状态由农田模块决定。
    fn duration(&self) -> Option<f32> {
        Some(match self.id {
            4 => 45.,
            13 => 90.,
            14 => 65.,
            15 => 35.,
            16 => 115.,
            19 => 75.,
            20 => 105.,
            21 => 120.,
            crate::settlement::BERRIES => 60.,
            _ => return None,
        })
    }
    pub fn yield_at(&self, t: f32) -> (usize, u32) {
        crate::farm::harvest(self.id, self.p, t, self.since)
    }
}
/// 放置编号：旧版泥土方块为 11，新增材质沿用各自背包编号。
pub fn fill(id: usize) -> bool {
    id == 11 || (id != 63 && crate::items::fill(id))
}
pub fn water(id: usize) -> bool {
    matches!(id, 2 | 3)
}
pub fn radius(id: usize) -> f32 {
    match id {
        1 => 54.,
        2 | 3 => 45.,
        id if crate::settlement::crop(id) => crate::settlement::CELL * 0.5,
        id if crate::settlement::barrier(id) => 17.,
        id if fill(id) || crate::settlement::floor(id) => crate::settlement::half(id),
        12 | 325..=330 => 20.,
        _ => 24.,
    }
}
impl World {
    pub fn deck(&self, p: Vec2) -> bool {
        self.built
            .iter()
            .any(|s| water(s.id) && (s.p - p).abs().max_element() <= 50.)
    }
    pub fn walkable(&self, p: Vec2) -> bool {
        self.distance(p) < -4. || self.deck(p)
    }
    // 普通与创造模式共用分层碰撞：允许先铺地板再建造，不允许反向覆盖。
    fn clear_site(&self, id: usize, p: Vec2) -> bool {
        use crate::settlement::{aligned, floor, half, occupied, snap};
        if !p.is_finite()
            || (aligned(id, false) && snap(id, p) != p)
            || !crate::farm::allows(self, id, p)
        {
            return false;
        }
        // 填海只写入地形层；地板、机器和建筑仍保留在上层。
        if fill(id) {
            return true;
        }
        let h = half(id);
        let bare = floor(id)
            || crate::farm::tree(id)
            || crate::settlement::crop(id)
            || water(id);
        !crate::industry::overlap(self, p, h)
            && !occupied(self, p, h)
            // 地板能覆盖资源；其余设施不能压住树苗，避免长大后挡住交互面。
            && (floor(id) || self.nodes.iter().all(|n| {
                !matches!(n.kind, 0 | 1 | 9) || (n.p - p).abs().max_element() >= h + 20.
            }))
            && (!bare
                || self
                    .built
                    .iter()
                    .all(|s| !floor(s.id) || (p - s.p).abs().max_element() >= h + half(s.id)))
    }
    // id=12 是可种植的树苗，不占建筑编号。
    pub fn valid(&self, id: usize, p: Vec2) -> bool {
        if !self.clear_site(id, p)
            || crate::village::reserved(self, p)
            || p.abs().max_element() > crate::horizon::PASSAGE - 50.
        {
            return false;
        }
        if fill(id) {
            return p == crate::settlement::snap(id, p) && self.coastal(p);
        }
        let d = self.distance(p);
        if crate::settlement::floor(id) {
            // 大地板的四个分格都要有地面支撑，不能以一小块陆地悬空铺满。
            return d < -12.
                && (crate::settlement::small(id)
                    || [-20., 20.].into_iter().all(|x| {
                        [-20., 20.]
                            .into_iter()
                            .all(|y| self.distance(p + vec2(x, y)) < -12.)
                    }));
        }
        if water(id) {
            if d < 1.
                || !(d < 40.
                    || self.built.iter().any(|s| {
                        let a = (s.p - p).abs();
                        water(s.id) && a.max_element() <= 100. && a.min_element() < 44.
                    }))
            {
                return false;
            }
        } else if d > -radius(id) * 0.52
            || self
                .nodes
                .iter()
                .any(|n| !matches!(n.kind, 4 | 7 | 8) && n.p.distance(p) < radius(id) + 6.)
        {
            return false;
        }
        true
    }
    pub fn place(&mut self, id: usize, p: Vec2, t: f32) -> bool {
        self.construct(id, p, t, false)
    }
    pub fn free_site(&self, id: usize, p: Vec2) -> bool {
        // 遗迹可在房间内摆放建筑。填海块只写入地表距离场，避免创建无效的海岸。
        self.clear_site(id, p)
            && (p.abs().max_element() <= crate::horizon::PASSAGE - 50.
                || !fill(id) && crate::ruins::at(self, p).is_some_and(|r| r.fits(p)))
            && (!fill(id) || self.fill_fits(p))
            && (!crate::farm::tree(id)
                || !self.nodes.iter().any(|n| {
                    n.p == p || matches!(n.kind, 0 | 1 | 9) && n.p.distance(p) < radius(12)
                }))
    }
    pub fn construct(&mut self, id: usize, p: Vec2, t: f32, free: bool) -> bool {
        self.construct_oriented(id, p, t, free, false)
    }
    pub(crate) fn construct_oriented(
        &mut self,
        id: usize,
        p: Vec2,
        t: f32,
        free: bool,
        vertical: bool,
    ) -> bool {
        // 脚本和场景初始化也使用同一格心，不迁移旧档里的原有坐标。
        let p = if crate::settlement::crop(id)
            || crate::farm::tree(id)
            || crate::settlement::floor(id)
            || id == crate::items::RANCH_FENCE
        {
            crate::settlement::snap(id, p)
        } else {
            p
        };
        if !(if free {
            self.free_site(id, p)
        } else {
            self.valid(id, p)
        }) {
            return false;
        }
        // 地板永久覆盖格内天然资源；后续仍可在上层放建筑。
        if crate::settlement::floor(id) {
            let h = crate::settlement::half(id);
            let outside = |q: Vec2| (q - p).min_element() < -h || (q - p).max_element() >= h;
            self.nodes.retain(|n| outside(n.p));
            self.orchard.retain(|s| outside(s.p));
            self.farmland.retain(|&q| outside(q));
            self.prune_shakes();
        }
        match id {
            12 | 325..=330 => {
                self.nodes.push(Node {
                    p,
                    kind: 9,
                    cooldown: crate::world::SAPLING_SECONDS,
                });
                if id != 12 {
                    self.orchard.push(crate::orchard::Tree::plant(p, id));
                }
            }
            id if fill(id) => {
                if id != 11 {
                    self.fill_materials.push((self.patches.len(), id));
                }
                // 泥土从铺设时算满一昼夜才长草；砂石沿用原有整夜固结规则。
                let soil = matches!(id, 11 | 367..=369);
                let due = if id == 367 {
                    crate::climate::midnight(t)
                } else if soil {
                    t + 240.
                } else {
                    ((t - 120.) / 240.).ceil() * 240. + 220.
                };
                self.blocks_from.get_or_insert(self.patches.len());
                if !free || soil {
                    self.settling.push((self.patches.len(), due));
                }
                self.patches.push(p);
            }
            10 => self.fires.push(p),
            _ => {
                let site = Site {
                    p,
                    id,
                    since: t,
                    vertical: vertical && crate::settlement::barrier(id),
                    chest: if id == 8 {
                        vec![Stack::default(); 100]
                    } else {
                        vec![]
                    },
                };
                if let Some(slot) = self
                    .built
                    .iter_mut()
                    .find(|s| s.id == crate::settlement::VACANT)
                {
                    *slot = site;
                } else {
                    self.built.push(site);
                }
            }
        }
        true
    }
}
