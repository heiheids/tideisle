//! 19～21 是地面植株；422～424 为种子；425～427 是食材。旧作物仍然用收成播种。
use macroquad::prelude::*;
pub fn name(id: usize, en: bool) -> &'static str {
    [
        ["番茄种子", "Tomato seeds"],
        ["西瓜种子", "Watermelon seeds"],
        ["南瓜种子", "Pumpkin seeds"],
        ["番茄", "Tomato"],
        ["西瓜", "Watermelon"],
        ["南瓜", "Pumpkin"],
    ][id - 422][en as usize]
}
pub fn row(id: usize) -> usize {
    match id {
        4 => 0,
        19..=21 => id - 14,
        _ => id - 12,
    }
}
/// 每一茬独立计算果实数与种子数，背包满后重试、联机和读档不会重抽。
pub fn harvest(id: usize, p: Vec2, since: f32) -> Option<[(usize, u32); 2]> {
    if !(19..=21).contains(&id) {
        return None;
    }
    let key =
        p.x.to_bits().rotate_left(7) ^ p.y.to_bits().rotate_left(19) ^ since.to_bits() ^ id as u32;
    let mix = |v: u32| {
        let x = (v ^ (v >> 16)).wrapping_mul(0x7feb352d);
        let x = (x ^ (x >> 15)).wrapping_mul(0x846ca68b);
        x ^ (x >> 16)
    };
    let fruit = if id == 19 { 2 + mix(key) % 3 } else { 1 };
    let seeds = 2 + mix(key ^ 0x229dd9f5) % if id == 19 { 3 } else { 2 };
    Some([(id + 406, fruit), (id + 403, seeds)])
}
