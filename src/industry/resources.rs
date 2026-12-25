//! 油井与橡胶林不占普通资源点下标，旧岛首次载入只在空地补种。
//! 日限额记录在井上而非玩家或液体泵上；多人同帧取油按房主处理顺序结算。
use super::catalog::{BARREL, LATEX, OIL, RUBBER_TREE, TAP};
use crate::{
    biome::Biome,
    game::REACH,
    items,
    save::Island,
    settlement::{CELL, snap},
    world::{Isle, OceanSeed, SAPLING_SECONDS, World},
};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

mod paint;
pub use paint::draw;
pub(crate) use paint::hints as resource_hints;

/// 只向绘制层暴露树根、成长比例和割胶状态。休息跨天与正常帧共用绝对时钟。
pub(crate) fn rubber_trees(w: &World, time: f32) -> impl Iterator<Item = (Vec2, f32, bool)> + '_ {
    w.factory.resources.trees.iter().map(move |tree| {
        let growth = tree_growth(tree.mature, time);
        (tree.p, growth, time >= tree.ready)
    })
}

/// 只用于 --review-preview 的内存世界。
pub(crate) fn rubber_preview(w: &mut World, time: f32) {
    for (x, left, wait) in [(-77., 91., 91.), (120., 0., 60.), (240., 0., 0.)] {
        w.factory.resources.trees.push(Tree {
            p: vec2(x, -45.),
            mature: time + left,
            ready: time + wait,
        });
    }
}
#[cfg(test)]
mod tests;

const DAILY: u8 = 3;
const REGROW: f32 = 120.;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Resources {
    surveyed: bool,
    wells: Vec<Well>,
    trees: Vec<Tree>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Well {
    p: Vec2,
    day: u32,
    used: u8,
}

#[derive(Clone, Serialize, Deserialize)]
struct Tree {
    p: Vec2,
    /// 生长和再次割胶使用绝对游戏时间，跳过夜晚也会正常推进。
    mature: f32,
    ready: f32,
}

impl Well {
    fn left(&self, time: f32) -> u8 {
        if self.day == day(time) {
            DAILY.saturating_sub(self.used)
        } else {
            DAILY
        }
    }
    fn draw_one(&mut self, time: f32) {
        self.used = DAILY - self.left(time) + 1;
        self.day = day(time);
    }
}

// 与村庄贸易和气候保持同一个午夜：新游戏从 08:00 起步。
fn day(time: f32) -> u32 {
    ((time + 80.) / 240.) as u32
}

fn hot(isle: &Isle) -> bool {
    matches!(isle.biome, Biome::Dune | Biome::Mangrove | Biome::Caldera)
}

/// 固定岛形决定井位，不读全局随机序列。近海一口入门井，远洋只在少数沙丘和火山出现。
pub fn init(w: &mut World) {
    if w.factory.resources.surveyed || w.isles.is_empty() {
        return;
    }
    let mut starter = false;
    for i in 0..w.isles.len() {
        let isle = w.isles[i];
        if !hot(&isle) {
            continue;
        }
        let mut rng =
            OceanSeed((u64::from(isle.p.x.to_bits()) << 32) | u64::from(isle.p.y.to_bits()));
        let oil = if isle.outer() {
            matches!(isle.biome, Biome::Dune | Biome::Caldera) && rng.unit() < 0.16
        } else {
            !starter && isle.biome == Biome::Dune
        };
        if oil && let Some(p) = vacant(w, &isle, &mut rng) {
            w.factory.resources.wells.push(Well { p, day: 0, used: 0 });
            starter |= !isle.outer();
        }
        if let Some(p) = vacant(w, &isle, &mut rng) {
            w.factory.resources.trees.push(Tree {
                p,
                mature: 0.,
                ready: 0.,
            });
        }
    }
    w.factory.resources.surveyed = true;
}

fn vacant(w: &World, isle: &Isle, rng: &mut OceanSeed) -> Option<Vec2> {
    // 岛心留给遗迹、地标。避开房屋、矿点和旧档玩家已改造的地面。
    (0..48).find_map(|_| {
        let dir = Vec2::from_angle(rng.unit() * std::f32::consts::TAU);
        let p = snap(4, isle.p + dir * (isle.r * (0.31 + 0.39 * rng.unit())));
        (p.distance_squared(isle.p) > 96. * 96.
            && isle.distance(p) < -36.
            && w.patches
                .iter()
                .all(|&q| (p - q).abs().max_element() >= 60.)
            && can_plant(w, p))
        .then_some(p)
    })
}

pub fn overlap(w: &World, p: Vec2, half: f32) -> bool {
    let r = &w.factory.resources;
    let touches = |q: Vec2| (p - q).abs().max_element() < half + CELL * 0.5;
    r.wells.iter().any(|v| touches(v.p)) || r.trees.iter().any(|v| touches(v.p))
}

pub fn can_plant(w: &World, p: Vec2) -> bool {
    p.is_finite()
        && p == snap(4, p)
        && w.region(p).is_some_and(|i| hot(i) && i.distance(p) < 0.)
        && !w.farmland.contains(&p)
        && !w.nodes.iter().any(|n| (n.p-p).abs().max_element() < CELL)
        // 复用普通树苗的地基、村庄和建筑检查（含工业设施与本模块的占格）。
        && w.valid(12, p)
}

pub fn plant(w: &mut World, p: Vec2, time: f32) -> bool {
    if !can_plant(w, p) {
        return false;
    }
    let mature = time + SAPLING_SECONDS;
    w.factory.resources.trees.push(Tree {
        p,
        mature,
        ready: mature,
    });
    true
}

pub fn valid(w: &World) -> bool {
    let r = &w.factory.resources;
    let mut seen = std::collections::HashSet::new();
    let mut unique = |p: Vec2| {
        p.is_finite()
            && p.abs().max_element() < crate::world::LIMIT
            && snap(4, p) == p
            && seen.insert(p.as_ivec2())
    };
    r.wells.iter().all(|v| v.used <= DAILY && unique(v.p))
        && r.trees
            .iter()
            .all(|t| unique(t.p) && t.ready.is_finite() && t.mature >= 0. && t.ready >= t.mature)
}

/// 仅在泵确认有空桶、输出空间及动力后调用。多井时选择最近的未枯竭油井。
pub fn pump(r: &mut Resources, p: Vec2, time: f32) -> bool {
    let Some(well) = r
        .wells
        .iter_mut()
        .filter(|v| v.p.distance_squared(p) <= 120. * 120. && v.left(time) > 0)
        .min_by(|a, b| a.p.distance_squared(p).total_cmp(&b.p.distance_squared(p)))
    else {
        return false;
    };
    well.draw_one(time);
    true
}

fn tree_growth(mature: f32, time: f32) -> f32 {
    1. - ((mature - time) / SAPLING_SECONDS).clamp(0., 1.)
}
pub(crate) fn rubber_scale(growth: f32) -> f32 {
    0.38 + 0.62 * growth
}

/// 树根格优先于枝叶，保证相邻两排行列中点击树干不会选中后排树冠。
fn tree_at(r: &Resources, p: Vec2, time: f32) -> Option<usize> {
    let cell = snap(4, p);
    r.trees.iter().position(|v| v.p == cell).or_else(|| {
        r.trees
            .iter()
            .enumerate()
            .filter(|(_, v)| {
                let s = rubber_scale(tree_growth(v.mature, time));
                (v.p.x - p.x).abs() < 35. * s && (20. ..114. * s).contains(&(v.p.y - p.y))
            })
            .max_by(|(_, a), (_, b)| a.p.y.total_cmp(&b.p.y))
            .map(|(i, _)| i)
    })
}

impl Resources {
    /// 砍除与割胶共享根格优先的命中判定，避免邻株树冠抢走点击。
    pub(crate) fn rubber_root(&self, p: Vec2, time: f32) -> Option<Vec2> {
        tree_at(self, p, time).map(|i| self.trees[i].p)
    }
}

pub fn interact(d: &mut Island, p: Vec2, hand: Option<usize>) -> Option<&'static str> {
    let tr = |zh: &'static str, en: &'static str| if d.en { en } else { zh };
    let full = tr("背包空间不足", "Not enough bag space");
    let r = &mut d.world.factory.resources;
    if let Some(well) = r.wells.iter_mut().find(|v| v.p == snap(4, p)) {
        if well.p.distance(d.player) > REACH {
            return None;
        }
        if well.left(d.time) == 0 {
            return Some(tr(
                "今日已取满三桶，午夜恢复",
                "Daily limit reached. Refills at midnight.",
            ));
        }
        let slot = d.bag.get(56 + d.selected)?;
        if hand != Some(BARREL) || slot.id != BARREL || slot.n == 0 {
            return Some(tr("拿空油桶右键取油", "Right-click with an empty oil drum"));
        }
        // 先在副本中消耗手持桶，允许满包时在原格装油。失败既不扣桶也不扣额度。
        let mut bag = d.bag.clone();
        let barrel = &mut bag[56 + d.selected];
        barrel.n -= 1;
        if barrel.n == 0 {
            *barrel = Default::default();
        }
        if !items::add(&mut bag, OIL, 1) {
            return Some(full);
        }
        d.bag = bag;
        well.draw_one(d.time);
        return Some(tr("取到一桶石油", "Collected one drum of oil"));
    }
    let index = tree_at(r, p, d.time)?;
    let tree = &mut r.trees[index];
    if tree.p.distance(d.player) > REACH {
        return None;
    }
    if d.time < tree.ready {
        return Some(tr(
            "橡胶树正在生长，稍后再割",
            "Let the rubber tree grow before tapping",
        ));
    }
    if hand != Some(TAP) {
        return Some(tr("拿割胶刀右键割胶", "Right-click with a tapping knife"));
    }
    let mut bag = d.bag.clone();
    if !items::add(&mut bag, LATEX, 2) || !items::add(&mut bag, RUBBER_TREE, 1) {
        return Some(full);
    }
    d.bag = bag;
    tree.ready = d.time + REGROW;
    Some(tr("橡胶乳 ×2、橡胶树苗 ×1", "Latex ×2, rubber sapling ×1"))
}

pub fn has_tree(w: &World, p: Vec2) -> bool {
    w.factory.resources.trees.iter().any(|t| t.p == p)
}

pub fn cut_tree(w: &mut World, p: Vec2) {
    w.factory.resources.trees.retain(|t| t.p != p);
}

#[test]
fn axe_reclaims_a_single_rubber_sapling_and_never_free_latex() {
    use crate::{game::Game, input::Controls, items::Stack};
    let mut g = Game::default();
    g.data.world.nodes.clear();
    g.data.bag.fill(Stack::default());
    g.data.player = Vec2::ZERO;
    let p = vec2(80., 0.);
    g.data.world.factory.resources.trees.push(Tree {
        p,
        mature: 50.,
        ready: 50.,
    });
    g.data.bag[56] = Stack {
        id: 30,
        n: 1,
        ..Default::default()
    };
    let click = Controls {
        pressed: true,
        pointer: g.origin() + p,
        ..Default::default()
    };
    g.update(&click, 0.01);
    g.update(&click, 0.01);
    assert!(!has_tree(&g.data.world, p));
    assert_eq!(items::count(&g.data.bag, RUBBER_TREE), 1);
    assert_eq!(items::count(&g.data.bag, LATEX), 0);
}

pub fn sample(w: &World, p: Vec2, time: f32) -> Option<usize> {
    let r = &w.factory.resources;
    if r.wells.iter().any(|s| s.p.distance(p) < 26.) {
        Some(OIL)
    } else if tree_at(r, p, time).is_some() {
        Some(RUBBER_TREE)
    } else {
        None
    }
}
