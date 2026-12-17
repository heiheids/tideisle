//! 永久探索记录：世界划为 600 × 600 格；每个 8 × 8 分块只需一个 u64，
//! 空块不分配。按行排序的块号同时作为存档键，避免遍历整张历史海图。
use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const BLOCKS: u16 = 75;
const SIDE: u16 = BLOCKS * 8;
const CELL: f32 = LIMIT * 2. / SIDE as f32;
const RANGE: i32 = 3;

#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
#[serde(transparent)]
pub struct Exploration(BTreeMap<u16, u64>);

fn axis(n: f32) -> u16 {
    (((n + LIMIT) / CELL) as u16).min(SIDE - 1)
}
fn block_id(x: u16, y: u16) -> u16 {
    y / 8 * BLOCKS + x / 8
}
fn bit(x: u16, y: u16) -> u64 {
    1 << ((y % 8) * 8 + x % 8)
}
impl Exploration {
    /// 只接受地表世界坐标。人物在遗迹、传送或读档过程中不扫出虚假的连线。
    pub fn reveal(&mut self, p: Vec2) {
        if !p.is_finite() || !inside_world(p) {
            return;
        }
        let (cx, cy) = (i32::from(axis(p.x)), i32::from(axis(p.y)));
        let last = i32::from(SIDE) - 1;
        for y in (cy - RANGE).max(0)..=(cy + RANGE).min(last) {
            for x in (cx - RANGE).max(0)..=(cx + RANGE).min(last) {
                if (x - cx).pow(2) + (y - cy).pow(2) <= RANGE * RANGE {
                    let (x, y) = (x as u16, y as u16);
                    *self.0.entry(block_id(x, y)).or_default() |= bit(x, y);
                }
            }
        }
    }

    pub fn valid(&self) -> bool {
        self.0
            .iter()
            .all(|(&k, &mask)| k < BLOCKS * BLOCKS && mask != 0)
    }

    pub fn contains(&self, p: Vec2) -> bool {
        if !p.is_finite() || !inside_world(p) {
            return false;
        }
        let (x, y) = (axis(p.x), axis(p.y));
        self.0
            .get(&block_id(x, y))
            .is_some_and(|m| m & bit(x, y) != 0)
    }

    // 每条扫描线只查可见的非空块；按连续已探明区间跳过，合并黑雾绘制。
    // 所有岸线、填海和水域都在此遮罩之下，旗帜、玩家和主动航线在其上。
    pub(super) fn fog(&self, v: Projection, area: Rect, mut paint: impl FnMut(Rect)) {
        let lo = v.world(area.point());
        let hi = v.world(area.point() + area.size());
        let (left, right) = (axis(lo.x), axis(hi.x));
        let corner = v.screen(Vec2::splat(-LIMIT));
        let width = CELL * v.scale;
        for y in axis(lo.y)..=axis(hi.y) {
            let top = (corner.y + f32::from(y) * width).max(area.y);
            let end = (corner.y + f32::from(y + 1) * width).min(area.bottom());
            if end <= top {
                continue;
            }
            let mut start = area.x;
            let span = |x: u16| (corner.x + f32::from(x) * width).clamp(area.x, area.right());
            for (&key, &mask) in self.0.range(block_id(left, y)..=block_id(right, y)) {
                let base = key % BLOCKS * 8;
                let mut row = (mask >> (8 * (y % 8))) as u8;
                while row != 0 {
                    let from = row.trailing_zeros();
                    let until = from + (row >> from).trailing_ones();
                    let stop = span(base + from as u16);
                    if stop > start {
                        paint(rect(start, top, stop - start, end - top));
                    }
                    start = span(base + until as u16);
                    row &= (0xffu16 << until) as u8;
                }
            }
            if start < area.right() {
                paint(rect(start, top, area.right() - start, end - top));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sparse_roundtrip_and_safety() {
        let mut e = Exploration::default();
        for p in [vec2(64000., 0.), Vec2::NAN, Vec2::INFINITY] {
            e.reveal(p);
            assert!(!e.contains(p));
        }
        assert!(e.0.is_empty());
        for p in [Vec2::splat(-LIMIT), Vec2::ZERO, Vec2::splat(LIMIT)] {
            e.reveal(p);
            assert!(e.contains(p));
        }
        assert!(!e.contains(Vec2::splat(3000.)));
        assert!(e.valid());
        let bytes = serde_json::to_vec(&e).unwrap();
        assert!(bytes.len() < 256);
        let mut loaded: Exploration = serde_json::from_slice(&bytes).unwrap();
        loaded.reveal(Vec2::ZERO);
        assert_eq!(loaded, e);
        loaded.0.insert(BLOCKS * BLOCKS, 1);
        assert!(!loaded.valid());
        e.0.insert(0, 0);
        assert!(!e.valid());
    }
    #[test]
    fn mask_agrees_with_discovery_at_multiple_scales() {
        let mut e = Exploration::default();
        for x in [-1800., -400., 0., 2500., 2900.] {
            e.reveal(vec2(x, 0.));
        }
        for (area, scale) in [(SMALL, 0.02), (CHART, FIT), (CHART, 0.165)] {
            let v = Projection {
                area,
                scale,
                center: vec2(527., 75.),
            };
            let a = v.screen(Vec2::splat(-LIMIT));
            let side = LIMIT * 2. * scale;
            let visible = area.intersect(rect(a.x, a.y, side, side)).unwrap();
            let mut fog = Vec::new();
            e.fog(v, visible, |r| fog.push(r));
            for x in -20..20 {
                for y in -10..10 {
                    let p = vec2(x as f32 + 0.5, y as f32 + 0.5) * CELL;
                    let s = v.screen(p);
                    if visible.contains(s) {
                        assert_eq!(fog.iter().any(|r| r.contains(s)), !e.contains(p));
                    }
                }
            }
        }
    }
}
