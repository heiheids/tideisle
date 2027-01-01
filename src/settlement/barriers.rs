//! 第一段沿用玩家的网格设置，后续段以已建围挡为局部原点，兼容未对齐的旧档。
use super::{CELL, World, snap};
use macroquad::prelude::*;

pub fn barrier(id: usize) -> bool {
    matches!(id, 5 | 256..=263 | crate::items::RANCH_FENCE)
}

pub fn join(w: &World, raw: Vec2, grid: bool) -> Vec2 {
    let mut best = if grid { snap(5, raw) } else { raw };
    let mut error = f32::INFINITY;
    for s in w.built.iter().filter(|s| barrier(s.id)) {
        let delta = raw - s.p;
        let dist = delta.abs().max_element();
        // 单击原格不跳往空位；偏移半格内均可吸住，转角也能换轴。
        if !(CELL * 0.5..=CELL * 1.55).contains(&dist) {
            continue;
        }
        let dir = if delta.x.abs() >= delta.y.abs() {
            Vec2::X * delta.x.signum()
        } else {
            Vec2::Y * delta.y.signum()
        };
        let q = s.p + dir * CELL;
        let diff = (raw - q).abs();
        if diff.max_element() <= CELL * 0.55 && diff.length_squared() < error {
            best = q;
            error = diff.length_squared();
        }
    }
    best
}
