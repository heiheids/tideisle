//! 地面层与实体层共享 Site。扩展建筑直接使用物品编号，旧编号保持不变。
use crate::{craft::Site, items::RANCH_FENCE, ui::Ui, world::World};
use macroquad::prelude::*;
mod selection;
pub use selection::{hit, pick, pick_fire};
mod paving;
pub use paving::{draw_floor, draw_floor_scaled};
pub fn floor(id: usize) -> bool {
    matches!(id, 250..=255 | 353..=359 | 371..=383)
}
pub fn half(id: usize) -> f32 {
    if small(id) {
        CELL * 0.5
    } else if id == 1 {
        54.
    } else {
        CELL
    }
}
// 实体占地用半开矩形；地板属于下层，不阻挡地面设施。
pub fn occupied(w: &World, p: Vec2, h: f32) -> bool {
    w.built.iter().any(|s| {
        // 自由落点加减一格可能跨过浮点精度边界，不能把共边判成重叠。
        let tolerance = if barrier(s.id) { 0.001 } else { 0. };
        !floor(s.id) && s.id != VACANT && (s.p - p).abs().max_element() < h + half(s.id) - tolerance
    }) || w
        .fires
        .iter()
        .any(|&q| (q - p).abs().max_element() < h + half(10))
}
// 浆果沿用物品 75 播种；17 为旧档建筑空槽，不能拿来表示农田。
pub const BERRIES: usize = 18;
pub const OVEN: usize = 292;
pub fn placeable(id: usize) -> bool {
    floor(id) || matches!(id, 256..=267 | 271..=273 | 279 | OVEN | RANCH_FENCE)
}
/// 旧填海块中心位于 20 + 80n；四分格中心位于 40n。全世界共用同一个原点。
pub const CELL: f32 = crate::world::BLOCK * 0.5;
pub fn crop(id: usize) -> bool {
    matches!(id, 4 | 13..=16 | BERRIES | 19..=21)
}
pub fn small(id: usize) -> bool {
    id == crate::lighting::TORCH
        || crop(id)
        || crate::farm::tree(id)
        || matches!(id, 5 | 250..=263 | 353..=359 | 367 | 369 | 370 | RANCH_FENCE)
        || (crate::industry::placeable(id) && crate::industry::half(id) == CELL * 0.5)
}
pub fn aligned(id: usize, enabled: bool) -> bool {
    if id == crate::lighting::FLOAT {
        return false;
    }
    enabled
        || id == crate::lighting::TORCH
        || id == RANCH_FENCE
        || crop(id)
        || crate::farm::tree(id)
        || floor(id)
        || crate::craft::fill(id)
        || crate::industry::placeable(id)
}
pub fn snap(id: usize, p: Vec2) -> Vec2 {
    if small(id) {
        // 边界也归入右侧/下侧网格，避免负坐标处的四分格跨入相邻填海块。
        (p / CELL + Vec2::splat(0.5)).floor() * CELL
    } else {
        let offset = Vec2::splat(CELL * 0.5);
        ((p + offset) / crate::world::BLOCK).floor() * crate::world::BLOCK + offset
    }
}
pub fn radius(id: usize) -> f32 {
    if crate::lighting::lamp(id) {
        return crate::lighting::radius(id);
    }
    base_radius(id) * crate::lighting::RANGE_GAIN
}

// 特殊灯具的治疗和减渴仍使用原范围，扩大照明只影响光圈与防刷怪判定。
pub(crate) fn base_radius(id: usize) -> f32 {
    match id {
        1 | 7 => 95.,
        9 | 61 => 165.,
        62 => 135.,
        264 => 100.,
        265 => 190.,
        266 => 245.,
        267 => 310.,
        271 => 85.,
        272 => 210.,
        273 => 360.,
        279 => 96.,
        _ => 0.,
    }
}
pub fn lit(w: &World, p: Vec2) -> bool {
    crate::lighting::lit(w, p)
        || w.fires.iter().any(|q| p.distance(*q) < radius(62))
        || w.built.iter().any(|s| p.distance(s.p) < radius(s.id))
}
pub fn gate(id: usize) -> bool {
    matches!(id, 261..=263)
}
mod barrier_art;
pub use barrier_art::{draw_barrier, draw_joined};
mod corners;
pub use corners::Corners;
mod barriers;
pub use barriers::{barrier, join};
// 统一占用一格；额外 3 像素是脚点安全边，共边有重叠，开门后仍留出 34 像素。
pub const WALL_RADIUS: f32 = CELL * 0.5 + 3.;
pub fn solid(s: &Site) -> bool {
    // 畜牧围栏只在小动物移动时检查，不参与行走、寻路、视线或攻击阻挡。
    s.id != RANCH_FENCE && barrier(s.id) && !(gate(s.id) && s.since < 0.)
}
pub fn blocked(w: &World, p: Vec2) -> bool {
    w.built
        .iter()
        .any(|s| solid(s) && (s.p - p).abs().max_element() < WALL_RADIUS)
}
mod collision;
pub use collision::{can_move, clear_path};
pub fn toggle(d: &mut crate::save::Island, p: Vec2) -> bool {
    let Some(i) = pick(&d.world, p) else {
        return false;
    };
    let s = &d.world.built[i];
    if !gate(s.id) || s.p.distance(d.player) >= 120. {
        return false;
    }
    if solid(s) {
        d.world.built[i].since = -1.;
    } else if !d
        .heroes()
        .any(|h| (h.player - s.p).abs().max_element() < WALL_RADIUS)
    {
        d.world.built[i].since = 0.;
    }
    true
}
pub fn draw(s: &Site, p: Vec2, u: &Ui) {
    if s.id == crate::travel::STONE {
        u.icon(s.id, p - vec2(0., 34.), 79.);
        let phase = get_time() as f32 * 2.;
        for i in 0..6 {
            let angle = phase + i as f32 * 1.047;
            draw_circle(
                p.x + angle.sin() * 29.,
                p.y - 12. + angle.cos() * 9.,
                2.,
                SKYBLUE,
            );
        }
    } else if floor(s.id) {
        draw_floor(s.id, p, u, WHITE);
    } else if barrier(s.id) {
        draw_barrier(s.id, p, s.vertical, !solid(s), WHITE);
    } else {
        u.icon(s.id, p - vec2(0., 16.), if s.id >= 264 { 48. } else { 50. });
    }
}

// 旧建筑索引会被多人打开的储物箱引用，回收时留空位，下一次建造优先复用。
pub const VACANT: usize = 17;
/// 旧档支持不吸附的地板，按实物矩形命中；共边只选右/下格。
pub fn recoverable_floor(w: &World, p: Vec2, player: Vec2) -> Option<usize> {
    w.built.iter().position(|s| {
        let delta = p - s.p;
        floor(s.id)
            && delta.min_element() >= -half(s.id)
            && delta.max_element() < half(s.id)
            && s.p.distance(player) <= crate::game::REACH
            && p.distance(player) <= crate::game::REACH
            && !crate::industry::overlap(w, s.p, half(s.id))
            && !occupied(w, s.p, half(s.id))
    })
}
pub fn recover(d: &mut crate::save::Island, p: Vec2) -> Option<String> {
    dismantle(d, p, false)
}

pub fn dismantle(d: &mut crate::save::Island, p: Vec2, shift: bool) -> Option<String> {
    // 铲子右键保持旧功能。工作台、木屋、桥、箱等必须明确按住 Shift，避免误拆。
    let w = &d.world;
    let (i, id, at) = if let Some(h) = hit(w, p) {
        if crop(h.id)
            || (!shift && !matches!(h.id, 5 | 9 | 10 | 256..=267 | 271..=273 | 279 | OVEN | RANCH_FENCE))
        {
            return None;
        }
        if h.p.distance(d.player) > if shift { crate::game::REACH } else { 125. } {
            return shift.then(|| {
                if d.en {
                    "Move closer"
                } else {
                    "请走近设施"
                }
                .to_owned()
            });
        }
        (h.i, h.id, h.p)
    } else {
        let i = recoverable_floor(w, p, d.player)?;
        (i, w.built[i].id, w.built[i].p)
    };
    if id == 7 && w.smelts.contains_key(&i) {
        return Some(if d.en { "Empty the furnace first" } else { "请先清空炉内原料、燃料和成品" }.into());
    }
    if id == 8 && w.built[i].chest.iter().any(|s| s.n > 0) {
        return Some(
            if d.en {
                "Empty the chest first"
            } else {
                "请先清空储物箱"
            }
            .into(),
        );
    }
    if crate::craft::water(id)
        && d.heroes()
            .map(|h| h.player)
            .chain(d.online.iter().copied())
            .any(|q| (at - q).abs().max_element() <= 50.)
    {
        return Some(
            if d.en {
                "Move everyone off the deck"
            } else {
                "请先离开桥面或码头"
            }
            .into(),
        );
    }
    if matches!(id, 10 | OVEN) && crate::kitchen::busy(d, at) {
        return Some(
            if d.en {
                "Empty the kitchen first"
            } else {
                "请先取出食材和成品"
            }
            .into(),
        );
    }
    let item = match id {
        0..=10 => id + 52,
        id => id,
    };
    if !crate::items::add(&mut d.bag, item, 1) {
        return Some(if d.en { "Bag full" } else { "背包已满" }.into());
    }
    // 入包成功后再移除设施和余火；满包时世界与烹饪进度都不改变。
    if id == 10 {
        d.world.fires.swap_remove(i);
    } else {
        if id == 1 {
            let house = d.world.built[i].p;
            for anchor in std::iter::once(&mut d.last_sleep).chain(d.others.iter_mut().map(|h| &mut h.last_sleep)) {
                if *anchor == Some(house) { *anchor = None; }
            }
        }
        d.world.built[i].id = VACANT;
        d.world.built[i].chest.clear();
        d.world.chest_locks.remove(&i);
        d.world.waystone_names.remove(&i);
    }
    if matches!(id, 10 | OVEN) {
        crate::kitchen::remove(d, at);
    }
    Some(format!("+1 {}", crate::items::name(item, d.en)))
}
