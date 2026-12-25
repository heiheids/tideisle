//! 点击锁定世界坐标。路线只保存在房主的每个角色会话里，既不写档，也不接收客户端路径。
use super::{Cue, Game, Island, items, world};
use crate::{loot, ruins, settlement, shore};
use macroquad::prelude::*;
mod path;

#[derive(Clone, Copy)]
enum Target {
    Ground(Vec2),
    Drop(loot::Drop),
    Node(Vec2, usize),
    Strand(Vec2, usize),
}
impl Target {
    fn position(self) -> Vec2 {
        match self {
            Self::Ground(p) | Self::Node(p, _) | Self::Strand(p, _) => p,
            Self::Drop(v) => v.p,
        }
    }
    /// swap_remove、过期、同伴采集均可改变数组下标，因此按物品内容和出生位置重新辨认。
    fn index(self, d: &Island) -> Option<usize> {
        match self {
            Self::Ground(_) => Some(0),
            Self::Drop(v) => d.loot.iter().position(|x| *x == v && x.expires > d.time),
            Self::Node(p, kind) => d
                .world
                .nodes
                .iter()
                .position(|n| n.kind == kind && n.p == p && n.cooldown <= 0.),
            Self::Strand(p, id) => d
                .strand
                .finds
                .iter()
                .position(|x| *x == (p, id) && shore::visible(&d.world, p, d.time)),
        }
    }
}

#[derive(Default)]
pub(crate) struct Walk {
    target: Option<Target>,
    // 逆序保存，最近的路径点在末尾。
    route: Vec<Vec2>,
    last: Vec2,
    stalls: u8,
    retried: bool,
}

impl Game {
    pub(super) fn cancel_walk(&mut self) {
        self.walk = Walk::default();
        self.dest = None;
    }
    fn begin_walk(&mut self, target: Target) {
        self.cancel_walk();
        self.moving = false;
        let p = target.position();
        if p.is_finite()
            && p.distance(self.data.player) <= 3200.
            && ruins::region(p) == ruins::region(self.data.player)
        {
            self.walk.target = Some(target);
            self.walk.last = self.data.player;
        }
    }
    /// 下水只锁定海面坐标，不拾取落点附近的物品，也不跳过逐帧碰撞。
    pub(super) fn board_raft(&mut self, p: Vec2) {
        self.begin_walk(Target::Ground(p));
    }
    /// 掉落图标绘制在最上层，比身后的设施先处理。
    pub(super) fn walk_loot(&mut self, p: Vec2) -> bool {
        let Some(v) = loot::clicked(&self.data, p) else {
            return false;
        };
        self.begin_walk(Target::Drop(v));
        self.dest = self.walk_next();
        true
    }
    /// 交互未消费时，检查滩涂、浆果和地上可捡的材料，最后才是普通地面。
    pub(super) fn walk_to(&mut self, p: Vec2) {
        if !self.walk_material(p) {
            self.begin_walk(Target::Ground(p));
        }
    }
    // 左键拾取与右键寻路共用目标；左键点空地不会额外发起移动。
    pub(super) fn walk_material(&mut self, p: Vec2) -> bool {
        let d = &self.data;
        if ruins::region(d.player).is_none() {
            if let Some(&(q, id)) = d
                .strand
                .finds
                .iter()
                .filter(|(q, _)| q.distance(p) <= 16. && shore::visible(&d.world, *q, d.time))
                .min_by(|a, b| a.0.distance_squared(p).total_cmp(&b.0.distance_squared(p)))
            {
                self.begin_walk(Target::Strand(q, id));
                return true;
            }
            if let Some(n) = d
                .world
                .nodes
                .iter()
                .filter(|n| {
                    let q = n.p - p;
                    n.cooldown <= 0.
                        && match n.kind {
                            2 => q.x.abs() < 29. && (-6.0..46.).contains(&q.y),
                            4 | 7 | 8 => (q - Vec2::Y * 14.).abs().max_element() <= 19.,
                            _ => false,
                        }
                })
                .min_by(|a, b| a.p.distance_squared(p).total_cmp(&b.p.distance_squared(p)))
            {
                self.begin_walk(Target::Node(n.p, n.kind));
                return true;
            }
        }
        false
    }
    fn collect_target(&mut self, target: Target, i: usize) {
        self.cancel_walk();
        self.moving = false;
        match target {
            Target::Drop(_) => {
                let Some(s) = loot::take(&mut self.data, i) else {
                    self.warn("背包空间不足", "Backpack full");
                    return;
                };
                self.say(
                    format!("+{} {}", s.n, items::name(s.id, self.data.en)),
                    Cue::Pickup,
                );
            }
            Target::Node(p, kind) => {
                let id = match kind {
                    2 => 75,
                    4 => 5,
                    7 => 6,
                    _ => 7,
                };
                if !self.grant(p, &[(id, 2 + self.data.gear[5].n)]) {
                    return;
                }
                self.data.world.nodes[i].cooldown = world::respawn(kind);
            }
            Target::Strand(_, id) => {
                if !items::fits(&self.data.bag, id, 1) {
                    self.warn("背包空间不足", "Backpack full");
                    return;
                }
                let Some(msg) = shore::take(&mut self.data, i) else {
                    return;
                };
                self.say(msg, Cue::Pickup);
            }
            Target::Ground(_) => return,
        }
        self.dirty = true;
    }
    /// 仅给出下一个移动点。物理移动仍走 Game::update 的分轴碰撞与速度判定。
    pub(super) fn walk_next(&mut self) -> Option<Vec2> {
        let target = self.walk.target?;
        let goal = target.position();
        let d = &self.data;
        let here = d.player;
        if ruins::region(goal) != ruins::region(here) || here.distance(self.walk.last) > 128. {
            self.cancel_walk();
            return None;
        }
        let Some(i) = target.index(d) else {
            self.cancel_walk();
            return None;
        };
        let ground = matches!(target, Target::Ground(_));
        let pickup = !ground
            && here.distance(goal) < 69.
            && settlement::clear_path(&d.world, here, goal)
            && ruins::at(&d.world, here).is_none_or(|r| r.clear(here, goal));
        if pickup || here.distance_squared(goal) <= 1. {
            self.collect_target(target, i);
            return None;
        }
        let w = &mut self.walk;
        if !w.route.is_empty() {
            while w
                .route
                .last()
                .is_some_and(|p| p.distance_squared(here) <= 1.)
            {
                w.route.pop();
            }
            if w.route.is_empty() {
                self.cancel_walk();
                return None;
            }
            w.stalls = if here.distance_squared(w.last) < 0.005 {
                w.stalls + 1
            } else {
                0
            };
            if w.stalls >= 6 {
                if w.retried {
                    self.cancel_walk();
                    return None;
                }
                w.retried = true;
                w.stalls = 0;
                w.route.clear();
            }
        }
        w.last = here;
        if w.route.is_empty() {
            w.route = path::plan(d, goal);
            if w.route.is_empty() {
                self.cancel_walk();
                return None;
            }
        }
        w.route.last().copied()
    }
}

#[cfg(test)]
mod tests;
