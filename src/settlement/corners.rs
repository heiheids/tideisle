//! 只记录可见区域内实际共边的围挡。不写入存档，拆除、旋转和读旧档时自动重算。
use super::{CELL, barrier, gate};
use macroquad::prelude::*;
use std::collections::HashMap;

pub(super) const LEFT: usize = 1;
pub(super) const RIGHT: usize = 2;
pub(super) const UP: usize = 4;
pub(super) const DOWN: usize = 8;
const H: usize = LEFT | RIGHT;
const V: usize = UP | DOWN;

#[derive(Default)]
pub struct Corners(HashMap<(i32, i32), (Vec2, bool)>);
impl Corners {
    // 取整只用于索引；下面仍比较原坐标，不能跨越真实空隙补墙。
    fn key(p: Vec2) -> (i32, i32) {
        (p.x.floor() as i32, p.y.floor() as i32)
    }
    pub fn add(&mut self, p: Vec2, vertical: bool) {
        self.0.insert(Self::key(p), (p, vertical));
    }
    pub fn row(&self, id: usize, p: Vec2, vertical: bool) -> usize {
        let straight = vertical as usize;
        // 门始终保留两根门柱和完整通道，让墙在自己格内接到门柱。
        if !barrier(id) || gate(id) {
            return straight;
        }
        let mut mask = 0;
        for (dir, bit) in [
            (-Vec2::X, LEFT),
            (Vec2::X, RIGHT),
            (-Vec2::Y, UP),
            (Vec2::Y, DOWN),
        ] {
            let q = p + dir * CELL;
            if let Some(&(other, v)) = self.0.get(&Self::key(q))
                && (other - q).abs().max_element() < 0.01
                && (id == crate::items::RANCH_FENCE || vertical != v || vertical == (bit & V != 0))
            {
                mask |= bit;
            }
        }
        // 牧栏按四邻格连线。无需在手机切换横竖方向，也能围出闭合的转角。
        if id == crate::items::RANCH_FENCE && mask != 0 {
            return match (mask & H, mask & V) {
                (_, 0) => 0,
                (0, _) => 1,
                _ => 2 + mask,
            };
        }
        // 只有两段时先形成短直角，不向两侧伸出多余的墙头；续建后以实际邻居为准。
        if mask & (if vertical { H } else { V }) == 0 {
            return straight;
        }
        if mask & (if vertical { V } else { H }) == 0 {
            mask |= if vertical { DOWN } else { RIGHT };
        }
        2 + mask
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranch_joins_without_manual_rotation() {
        let mut c = Corners::default();
        let p = Vec2::ZERO;
        let id = crate::items::RANCH_FENCE;
        c.add(p, false);
        assert_eq!(c.row(id, p, true), 1);
        c.add(Vec2::Y * CELL, false);
        assert_eq!(c.row(id, p, false), 1);
        c.add(-Vec2::X * CELL, false);
        assert_eq!(c.row(id, p, false), 2 + LEFT + DOWN);
        c.add(Vec2::X * CELL, true);
        assert_eq!(c.row(id, p, false), 2 + LEFT + RIGHT + DOWN);
    }

    #[test]
    fn turns_follow_either_build_order_and_disappear_on_removal() {
        let p = vec2(-37.375, 85.125);
        for (x, h) in [(-CELL, LEFT), (CELL, RIGHT)] {
            for (y, v) in [(-CELL, UP), (CELL, DOWN)] {
                for vertical in [false, true] {
                    let mut c = Corners::default();
                    c.add(p, vertical);
                    c.add(p + vec2(x, 0.), false);
                    c.add(p + vec2(0., y), true);
                    assert_eq!(c.row(259, p, vertical), 2 + h + v);
                    assert_eq!(c.row(261, p, vertical), vertical as usize);
                    c.0.remove(&Corners::key(
                        p + if vertical { vec2(x, 0.) } else { vec2(0., y) },
                    ));
                    assert_eq!(c.row(259, p, vertical), vertical as usize);
                }
            }
        }
    }
    #[test]
    fn ignore_diagonals_gaps_and_parallel_rows() {
        let mut c = Corners::default();
        c.add(vec2(CELL, CELL), true);
        c.add(vec2(0., -CELL), false);
        c.add(vec2(0., CELL + 0.5), true);
        assert_eq!(c.row(5, Vec2::ZERO, false), 0);
        c.add(vec2(0., CELL), true);
        assert_eq!(c.row(5, Vec2::ZERO, false), 2 + RIGHT + DOWN);
    }
}
