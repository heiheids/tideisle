//! 岛屿工业：设施和库存属于世界，面板只记录所选设施的位置，所有变更由房主执行。
mod buffers;
pub mod catalog;
mod forestry;
pub mod tray;
pub use buffers::migrate14;
mod logistics;
mod paint;
pub use paint::preview;
mod production;
mod resources;
mod site;
mod sparse;
#[cfg(test)]
mod tests;

/// 读写共用同一份设施约束，避免无效方向、重叠位置或越界配方进入模拟。
pub fn valid(w: &World) -> bool {
    let mut occupied = std::collections::HashSet::new();
    resources::valid(w)
        && w.factory.units.iter().all(|u| {
            if !(ROAD..END).contains(&u.id)
                || !u.p.is_finite()
                || u.p.abs().max_element() > crate::horizon::PASSAGE
                || u.p != crate::settlement::snap(if u.half() == 20. { 4 } else { 11 }, u.p)
            {
                return false;
            }
            let offset = u.half() - 20.;
            let steps = if offset == 0. { 1 } else { 2 };
            for x in 0..steps {
                for y in 0..steps {
                    let cell = (u.p - Vec2::splat(offset)).as_ivec2() + ivec2(x, y) * 40;
                    if !occupied.insert((cell, u.id == CABLE)) {
                        return false;
                    }
                }
            }
            let layout = buffers::layout(u.id);
            let choices = if u.id == LATHE {
                catalog::recipes(4).len()
            } else {
                production::recipes(u.id).len()
            };
            u.direction < 4
                && u.filter.is_none_or(|id| u.id == STORAGE && id < crate::items::LIMIT)
                && (1..=100).contains(&u.amount)
                && (1..=7500).contains(&u.interval)
                && u.recipe < choices.max(1)
                && (0.0..=600.).contains(&u.oil)
                && (0.0..=600.).contains(&u.fuel)
                && (0.0..=1501.).contains(&u.progress)
                && (u.input.len(), u.output.len()) == layout
                && buffers::valid(u)
                && tray::valid(u)
        })
}
pub use resources::{cut_tree, has_tree, interact, sample};
pub(crate) use resources::{resource_hints, rubber_preview, rubber_scale, rubber_trees};
pub use site::*;
pub mod panel;
use crate::{items::Stack, save::Island, ui::Ui, world::World};
use catalog::*;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Factory {
    pub resources: resources::Resources,
    pub units: Vec<Unit>,
    #[serde(skip)]
    elapsed: f32,
}

/// 传送方向与储存机工作方向共用：0右、1下、2左、3上。
#[derive(Clone, Serialize, Deserialize)]
pub struct Unit {
    pub id: usize,
    pub p: Vec2,
    pub direction: u8,
    #[serde(with = "sparse")]
    pub input: Vec<Stack>,
    #[serde(with = "sparse")]
    pub output: Vec<Stack>,
    /// 仅机械有独立机油槽；在用的那桶单独记录剩余秒数。
    #[serde(default, skip_serializing_if = "buffers::empty")]
    pub lube: Stack,
    /// 仅旧档缩容时会产生。只能手动取出，不能参与加工或物流。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) returns: Vec<Stack>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plants: Vec<tray::Plot>,
    pub recipe: usize,
    pub progress: f32,
    pub oil: f32,
    pub fuel: f32,
    pub powered: bool,
    /// 房主最近一次实际做功/交货的视觉脉冲（200ms 拍）。不参与生产或物流判断。
    #[serde(default, skip_serializing_if = "idle")]
    work_ticks: u8,
    pub transfer: Transfer,
    /// 储存机双向共用物品编号过滤；旧档和清除过滤后放行全部。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<usize>,
    pub amount: u32,
    /// 以 200ms 为单位保存，小数点误差不会累积到 25 分钟的长周期。
    pub interval: u16,
    pub cursor: usize,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Transfer {
    Off,
    Import,
    Export,
}
fn idle(ticks: &u8) -> bool {
    *ticks == 0
}
impl Unit {
    pub fn new(id: usize, p: Vec2) -> Self {
        let (inputs, outputs) = buffers::layout(id);
        Self {
            id,
            p,
            direction: 0,
            input: vec![Stack::default(); inputs],
            output: vec![Stack::default(); outputs],
            lube: Stack::default(),
            returns: Vec::new(),
            plants: if id == FARM {
                vec![tray::Plot::default(); 4]
            } else {
                vec![]
            },
            recipe: 0,
            progress: 0.,
            oil: 0.,
            fuel: 0.,
            powered: false,
            work_ticks: 0,
            transfer: Transfer::Import,
            filter: None,
            amount: 1,
            interval: 5,
            cursor: 0,
        }
    }
    pub fn half(&self) -> f32 {
        half(self.id)
    }
    pub fn forward(&self) -> Vec2 {
        [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y][(self.direction % 4) as usize]
    }
    pub fn touches(&self, other: &Unit) -> bool {
        let diff = (self.p - other.p).abs();
        let sum = self.half() + other.half();
        diff.max_element() == sum && diff.min_element() < sum
    }
}
pub fn half(id: usize) -> f32 {
    if matches!(id, ROAD | CABLE | BELT | PIPE | STORAGE | RUBBER_TREE) {
        20.
    } else {
        40.
    }
}
pub fn overlap(w: &World, p: Vec2, half: f32) -> bool {
    w.factory
        .units
        .iter()
        .any(|s| s.id != CABLE && (s.p - p).abs().max_element() < s.half() + half)
        || resources::overlap(w, p, half)
}
pub fn draw(d: &Island, o: Vec2, u: &Ui, t: f32, crops: &Texture2D) {
    paint::draw_cables(d, o);
    resources::draw(d, o, t);
    paint::draw(d, o, u, t, crops);
}

/// 房主按固定步长推进，不受访客数量和客户端帧率影响。
pub fn tick(d: &mut Island, dt: f32) {
    resources::init(&mut d.world);
    if d.world.factory.units.is_empty() {
        return;
    }
    d.world.factory.elapsed += dt;
    while d.world.factory.elapsed >= 0.2 {
        d.world.factory.elapsed -= 0.2;
        production::step(d);
    }
}
