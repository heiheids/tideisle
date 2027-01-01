//! 小格农田。耕地只记录地表，植株仍使用 Site，旧档可原位收获。
use crate::{
    game::{Game, REACH},
    settlement::{self, BERRIES, CELL, VACANT},
    sound::Cue,
    world::World,
};
use macroquad::prelude::*;

mod paint;
pub mod produce;
pub use paint::{draw, preview};
#[cfg(test)]
mod tests;

/// 背包用食材编号，地面沿用原作物编号，避免改动旧档和生长贴图。
pub fn seed(item: usize) -> Option<usize> {
    match item {
        4 => Some(4),
        67..=70 => Some(item - 54),
        422..=424 => Some(item - 403),
        _ => None,
    }
}

pub fn tree(id: usize) -> bool {
    matches!(id, 12 | 325..=330)
}

fn center(p: Vec2) -> Vec2 {
    settlement::snap(4, p)
}

pub fn valid(w: &World) -> bool {
    let mut seen = std::collections::HashSet::new();
    w.farmland.iter().all(|&p| {
        p.is_finite()
            && p.abs().max_element() <= crate::horizon::PASSAGE - 50.
            && p == center(p)
            && seen.insert(p.as_ivec2())
    })
}

/// 预览、放置与创造模式共用。旧档中未吸附的树按根部所在格占位，不挪动坐标。
pub fn allows(w: &World, id: usize, p: Vec2) -> bool {
    if !tree(id) && !settlement::crop(id) {
        return true;
    }
    if p != center(p) || (!tree(id) && id != BERRIES && !w.farmland.contains(&p)) {
        return false;
    }
    let block = settlement::snap(11, p);
    let mut trees = 0;
    for n in &w.nodes {
        if !matches!(n.kind, 0 | 1 | 9) {
            continue;
        }
        if (n.p - p).abs().max_element() < CELL {
            return false;
        }
        // 旧档可能已有多株自由落点挤在一个角落，不允许再补种第五株。
        if tree(id)
            && (n.p - block).abs().max_element() <= CELL
            && settlement::snap(11, n.p) == block
        {
            trees += 1;
            if trees >= 4 {
                return false;
            }
        }
    }
    true
}

/// 每一茬的产量在播种时已确定。预览、满包重试及读档都不能重掷。
pub fn harvest(id: usize, p: Vec2, t: f32, since: f32) -> (usize, u32) {
    if id == BERRIES {
        return (75, 3 + u32::from(crate::climate::season(t) == 0));
    }
    if let Some([fruit, _]) = produce::harvest(id, p, since) {
        return fruit;
    }
    let item = if id == 4 { 4 } else { id + 54 };
    let key = (p.x as i32 as u32).wrapping_mul(0x9e37_79b9)
        ^ (p.y as i32 as u32).wrapping_mul(0x85eb_ca6b)
        ^ since.to_bits()
        ^ id as u32;
    let mix = (key ^ (key >> 16)).wrapping_mul(0x7feb_352d);
    (item, 2 + (mix ^ (mix >> 15)) % 3)
}

/// 只在产物全部入包后调用。保留建筑槽位，不能让联机中的箱子索引移动。
pub fn reap(w: &mut World, index: usize, now: f32) {
    let site = &mut w.built[index];
    if site.id == BERRIES {
        site.since = now;
    } else if settlement::crop(site.id) {
        site.id = VACANT;
        let p = center(site.p);
        // 老作物没有单独的田地记录，第一次收获时补齐可用地块。
        if !w.farmland.contains(&p) && soil(w, p) {
            w.farmland.push(p);
        }
    }
}

fn soil(w: &World, p: Vec2) -> bool {
    p.abs().max_element() <= crate::horizon::PASSAGE - 50.
        && w.distance(p) <= -CELL * 0.26
        && w.fill_at(p)
            .is_none_or(|i| matches!(w.fill_item(i), 63 | 367))
}

// 耕地只是地表覆盖层。耙子只清除这层，不改下方填海材质，不发放泥土。
fn rake_target(g: &Game, cursor: Vec2) -> Option<(usize, bool)> {
    let d = &g.data;
    let p = center(cursor);
    if g.hand() != Some(crate::items::RAKE) || g.mode.is_some() || !cursor.is_finite()
        || cursor.distance(d.player) > REACH || p.distance(d.player) > REACH
        || crate::industry::tray::location(&d.world, p)
    {
        return None;
    }
    let i = d.world.farmland.iter().position(|&q| q == p)?;
    let planted = d.world.built.iter().any(|s| settlement::crop(s.id) && center(s.p) == p);
    Some((i, planted))
}

pub fn rake(g: &mut Game, cursor: Vec2) -> bool {
    let Some((i, planted)) = rake_target(g, cursor) else { return false };
    g.stop();
    if planted {
        g.say(if g.data.en { "Clear the crop first" } else { "请先收获或移走作物" }, Cue::Fail);
    } else {
        g.data.world.farmland.swap_remove(i);
        g.say(if g.data.en { "Soil restored" } else { "耕地已恢复原貌" }, Cue::Sand);
    }
    true
}

// 依次取中心、横排、十字、九宫格；边缘遇到障碍时只略过受阻格。
const OFFSETS: [Vec2; 9] = [
    Vec2::ZERO,
    Vec2::X,
    Vec2::NEG_X,
    Vec2::Y,
    Vec2::NEG_Y,
    vec2(-1., -1.),
    vec2(1., -1.),
    vec2(-1., 1.),
    vec2(1., 1.),
];
fn plan(g: &Game, cursor: Vec2) -> Option<impl Iterator<Item = (Vec2, bool)> + '_> {
    let id @ 384..=387 = g.hand()? else {
        return None;
    };
    let d = &g.data;
    let origin = center(cursor);
    if g.mode.is_some()
        || !cursor.is_finite()
        || cursor.distance(d.player) > REACH
        || origin.distance(d.player) > REACH
    {
        return None;
    }
    let w = &d.world;
    let cells = &OFFSETS[..[1, 3, 5, 9][id - 384]];
    Some(cells.iter().map(move |&offset| {
        let p = origin + offset * CELL;
        // 与浆果共用空格、村庄和碰撞校验，但不要求预先存在耕地。
        let ok = p.distance(d.player) <= REACH
            && !w.farmland.contains(&p)
            && soil(w, p)
            && !d.water.overlaps(p, CELL * 0.5)
            && !d.treasure.land(p)
            && w.valid(BERRIES, p);
        (p, ok)
    }))
}

/// 只接管工具范围内的右键，远处仍由寻路处理。预览不变更世界状态。
pub fn till(g: &mut Game, cursor: Vec2) -> bool {
    let Some(cells) = plan(g, cursor) else {
        return false;
    };
    let ready: Vec<_> = cells.filter_map(|(p, ok)| ok.then_some(p)).collect();
    g.stop();
    if ready.is_empty() {
        g.say(
            if g.data.en {
                "Choose clear soil"
            } else {
                "请选择空闲泥土地"
            },
            Cue::Fail,
        );
    } else {
        let count = ready.len();
        g.data.world.farmland.extend(ready);
        g.dirty = true;
        g.say(
            if g.data.en {
                format!("Tilled · {count}")
            } else {
                format!("已翻耕 {count} 格")
            },
            Cue::Sand,
        );
    }
    true
}
