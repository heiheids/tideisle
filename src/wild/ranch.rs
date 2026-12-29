//! 畜牧围栏不是玩家碰撞体。温和动物走路、逃跑和被击退时，均检查围栏整条边。
use super::{Beast, Island, gear, hostile, items, region, ruins, settlement};
use crate::world::World;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Lead {
    profile: u64,
    name: String,
    // 席位会因断线而重新排号，不能拿席位认领；同步牵引端点供访客画其他人的绳子。
    hand: Vec2,
}
impl Lead {
    fn mine(&self, d: &Island) -> bool {
        self.profile == d.profile && self.name == d.name
    }
    pub(super) fn valid(&self, a: &Beast) -> bool {
        !hostile(a.kind)
            && region(a.p).is_none()
            && self.hand.is_finite()
            && self.name.chars().count() <= 13
    }
}

pub(crate) fn leading(d: &Island) -> bool {
    d.wild
        .animals
        .iter()
        .any(|a| a.lead.as_ref().is_some_and(|l| l.mine(d)))
}

fn fences(w: &World) -> impl Iterator<Item = Vec2> + '_ {
    w.built
        .iter()
        .filter(|s| s.id == items::RANCH_FENCE)
        .map(|s| s.p)
}

pub(super) fn on_fence(w: &World, p: Vec2) -> bool {
    fences(w).any(|q| (p - q).abs().max_element() <= settlement::CELL * 0.5)
}

// 分离轴检测整个运动线段，包含边界，不能从两个相邻柱子的接缝或对角挤过去。
pub(super) fn clear(w: &World, from: Vec2, to: Vec2) -> bool {
    let step = to - from;
    let half = settlement::CELL * 0.5;
    let extent = half * (step.x.abs() + step.y.abs());
    !fences(w).any(|q| {
        let a = from - q;
        let b = to - q;
        if a.min(b).max_element() > half || a.max(b).min_element() < -half {
            return false;
        }
        let depth = a.abs().max_element();
        if depth <= half {
            // 动物脚下刚铺设了新栏时允许退到最近的一侧。
            return !(a.x.abs() == depth && a.x * step.x > 0.
                || a.y.abs() == depth && a.y * step.y > 0.
                || depth == 0.);
        }
        a.perp_dot(step).abs() <= extent
    })
}

// 仅离开加载范围时判断是否在闭合圈中。按行遍历两段围栏之间的空区间，
// 不是遍历整座岛的每个格子；栏被拆开或补齐时按实际位置重建。
#[derive(Clone, Default)]
pub(super) struct Pens {
    positions: Vec<Vec2>,
    rows: HashMap<i32, Vec<i32>>,
    cache: HashMap<(i32, i32), bool>,
}
impl Pens {
    fn refresh(&mut self, w: &World) {
        if fences(w).eq(self.positions.iter().copied()) {
            return;
        }
        self.positions.clear();
        self.positions.extend(fences(w));
        self.cache.clear();
        self.rows.clear();
        for p in &self.positions {
            let q = (*p / settlement::CELL).round().as_ivec2();
            self.rows.entry(q.y).or_default().push(q.x);
        }
        for row in self.rows.values_mut() {
            row.sort_unstable();
        }
    }
    pub(super) fn enclosed(&mut self, p: Vec2) -> bool {
        let at = (p / settlement::CELL + Vec2::splat(0.5)).floor().as_ivec2();
        let mut pending = vec![(at.x, at.y)];
        let mut seen = HashSet::new();
        let enclosed = 'search: loop {
            let Some((x, y)) = pending.pop() else {
                break true;
            };
            let Some(row) = self.rows.get(&y) else {
                break false;
            };
            let i = row.partition_point(|&v| v < x);
            if i == 0 || i == row.len() || row[i] == x {
                break false;
            }
            let left = row[i - 1] + 1;
            let right = row[i] - 1;
            if let Some(&closed) = self.cache.get(&(left, y)) {
                break closed;
            }
            if !seen.insert((left, y)) {
                continue;
            }
            for ny in [y - 1, y + 1] {
                let Some(neighbors) = self.rows.get(&ny) else {
                    break 'search false;
                };
                let mut next = left;
                for &wall in &neighbors[neighbors.partition_point(|&v| v < left)..] {
                    if wall > right {
                        break;
                    }
                    if next < wall {
                        pending.push((next, ny));
                    }
                    next = wall + 1;
                }
                if next <= right {
                    pending.push((next, ny));
                }
            }
        };
        for span in seen {
            self.cache.insert(span, enclosed);
        }
        enclosed
    }
}

pub(crate) fn lead(d: &mut Island, p: Vec2, release: bool) -> Option<String> {
    let hand = d.bag[56 + d.selected];
    if hand.id != items::LEASH || hand.n == 0 || !p.is_finite() || region(d.player).is_some() {
        return None;
    }
    let msg = |zh: &str, en: &str| Some(if d.en { en } else { zh }.to_owned());
    let hit = d
        .wild
        .animals
        .iter()
        .enumerate()
        .filter(|(_, a)| a.hp > 0. && region(a.p).is_none() && !hostile(a.kind))
        .filter_map(|(i, a)| {
            let diff = (p - a.p + Vec2::Y * a.size() * 0.34).length_squared();
            (diff <= (a.size() * 0.62).powi(2)).then_some((
                i,
                diff,
                a.lead.as_ref().is_some_and(|l| l.mine(d)),
            ))
        })
        .min_by(|a, b| {
            (release && b.2)
                .cmp(&(release && a.2))
                .then(a.1.total_cmp(&b.1))
        });
    let Some((idx, _, mine)) = hit else {
        // 牵引工具的点击绝不能转成一次徒手攻击。
        return if !release {
            msg("请点近处的温和小动物", "Select a nearby passive animal")
        } else {
            None
        };
    };
    let a = &d.wild.animals[idx];
    if release && mine {
        // 落在栏上时优先选玩家这一侧，避免松绳的第一步随机落到栏外。
        let mut at = a.p;
        if on_fence(&d.world, at) || !super::spawn::dry(d, at) {
            if d.player.distance(at) > crate::game::REACH
                || on_fence(&d.world, d.player)
                || !super::spawn::dry(d, d.player)
                || !settlement::clear_path(&d.world, at, d.player)
            {
                return msg(
                    "请走进圈内空地再松绳",
                    "Stand on open ground inside the pen to release",
                );
            }
            at = d.player;
        }
        let a = &mut d.wild.animals[idx];
        a.p = at;
        a.lead = None;
        a.routine = None;
        return msg("已松开拴绳", "Lead released");
    }
    if mine {
        return msg(
            "已牵住 · 右键或长按动物松绳",
            "Already led · right-click or hold to release",
        );
    }
    if a.lead.is_some() {
        return msg(
            "这只动物正由其他人牵着",
            "Another player is leading this animal",
        );
    }
    if release {
        return msg("轻点小动物即可牵住", "Tap the animal to lead it");
    }
    if leading(d) {
        return msg("请先松开已牵住的动物", "Release your current animal first");
    }
    if a.p.distance(d.player) > crate::game::REACH
        || !settlement::clear_path(&d.world, d.player, a.p)
    {
        return msg("请走近动物，绕开障碍", "Move closer with a clear path");
    }
    let a = &mut d.wild.animals[idx];
    a.lead = Some(Lead {
        profile: d.profile,
        name: d.name.clone(),
        hand: d.player,
    });
    a.routine = None;
    msg(
        "已牵住 · 右键或长按这只动物松绳",
        "Leading · right-click or hold this animal to release",
    )
}

pub(super) fn tick(d: &mut Island, dt: f32) {
    d.wild.pens.refresh(&d.world);
    for a in &mut d.wild.animals {
        let Some(link) = &mut a.lead else {
            continue;
        };
        let owner = std::iter::once((d.profile, d.name.as_str(), d.player, &d.bag, d.stats.hp))
            .chain(
                d.others
                    .iter()
                    .filter(|h| h.present)
                    .map(|h| (h.profile, h.name.as_str(), h.player, &h.bag, h.stats.hp)),
            )
            .find(|&(profile, name, _, _, _)| profile == link.profile && name == link.name);
        let Some((_, _, q, _, _)) = owner.filter(|&(_, _, q, bag, hp)| {
            hp > 0.
                && region(q).is_none()
                && items::count(bag, items::LEASH) > 0
                && q.distance_squared(a.p) < 480. * 480.
        }) else {
            a.lead = None;
            continue;
        };
        link.hand = q;
        let delta = q - a.p;
        // 跟到一个身位以内。穿栏后必须跟到空格，不能停在最后一段围栏上。
        let gap = if on_fence(&d.world, a.p) { 0. } else { 28. };
        let travel = (delta.length() - gap).clamp(0., dt.clamp(0., 0.1) * 380.);
        if travel <= 0. {
            continue;
        }
        let dir = delta.normalize_or_zero();
        for vec in [dir, dir.rotate(vec2(0.6, 0.8)), dir.rotate(vec2(0.6, -0.8))] {
            let steps = (travel / 5.).ceil() as usize;
            let walk = |i| a.p + vec * (travel * i as f32 / steps as f32);
            if !(1..=steps).all(|i| {
                let next = walk(i);
                d.world.walkable(next)
                    && !d.water.fresh(next, d.time)
                    && settlement::can_move(&d.world, walk(i - 1), next)
            }) {
                continue;
            }
            let next = walk(steps);
            a.walk(travel);
            a.p = next;
            if vec.x.abs() > 0.15 {
                a.left = vec.x < 0.;
            }
            break;
        }
    }
}

pub(crate) fn draw_leads(d: &Island, o: Vec2) {
    if region(d.player).is_some() {
        return;
    }
    for a in &d.wild.animals {
        let Some(link) = &a.lead else {
            continue;
        };
        let from = o + if link.mine(d) { d.player } else { link.hand } - Vec2::Y * 19.;
        let to = o + a.p - Vec2::Y * a.size() * 0.33;
        let sag = (12. - from.distance(to) * 0.04).max(2.);
        for (width, color) in [(4., 0x492e28), (2., 0xffcd70)] {
            let mut prev = from;
            for i in 1..=8 {
                let t = i as f32 / 8.;
                let p = from.lerp(to, t) + Vec2::Y * (4. * t * (1. - t) * sag);
                draw_line(prev.x, prev.y, p.x, p.y, width, Color::from_hex(color));
                prev = p;
            }
        }
        draw_circle_lines(to.x, to.y, 5., 3., Color::from_hex(0x77f2c7));
    }
}

/// 只选本场景内有视线的敌对生物。返回世界准星，命中与出手仍由 strike 检验。
pub(crate) fn assist_target(d: &Island) -> Option<Vec2> {
    let hand = d.bag[56 + d.selected];
    if hand.n == 0 || !gear::weapon(hand.id) {
        return None;
    }
    let ranged = crate::combat::style(hand.id) == 3;
    let range = crate::skills::attack(hand.id, false)
        .reach
        .max(crate::skills::attack(hand.id, true).reach)
        .min(460.);
    let interior = ruins::at(&d.world, d.player);
    let mut nearest = range * range;
    let mut target = None;
    for a in &d.wild.animals {
        let dist = a.p.distance_squared(d.player);
        if dist > nearest || a.hp <= 0. || !hostile(a.kind) || region(a.p) != region(d.player) {
            continue;
        }
        if !settlement::clear_path(&d.world, d.player, a.p)
            || interior.as_ref().is_some_and(|r| !r.clear(d.player, a.p))
        {
            continue;
        }
        nearest = dist;
        target = Some(a.p - Vec2::Y * if ranged { a.size() * 0.34 } else { 22. });
    }
    target
}

#[cfg(test)]
mod tests;
