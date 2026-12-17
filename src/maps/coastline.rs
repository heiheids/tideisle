//! 海图与小地图共用的岸线修正。只查询当前可见岛附近的开挖记录。
use super::*;
#[test]
fn channel_and_fill_follow_tide() {
    let mut d = Island::default();
    let p = vec2(240., 0.);
    d.world.inlets = vec![p, p + Vec2::X * 32., vec2(-5200., 3200.)];
    d.world.digs = vec![vec2(260., 20.)];
    for (area, scale) in [(SMALL, 0.165), (CHART, 0.65), (CHART, FIT)] {
        let v = Projection {
            area,
            scale,
            center: p,
        };
        let cuts = nearby(
            v,
            v.screen(p - Vec2::splat(60.)),
            v.screen(p + Vec2::splat(60.)),
            &d,
        );
        assert_eq!(cuts.round.len(), 2);
        assert_eq!(cuts.square, d.world.digs);
        for t in [0., 60., 120., 180.] {
            let tide = crate::shore::width(t);
            for i in -60..60 {
                let q = v.world(v.screen(p + Vec2::Y * i as f32));
                assert_eq!(
                    cut(&cuts, q, base(q)) < tide,
                    crate::shore::land(&d.world, q, t)
                );
            }
            for (r, core) in [(26., 20.), (30., 20.), (46., 40.), (50., 40.), (50., 0.)] {
                let square = core > 0.;
                let mut count = 0;
                let center = v.world(area.point() + vec2(1., 1.));
                rows(v, area, center, r + tide, core, |line| {
                    count += 1;
                    assert!(
                        line.x >= area.x
                            && line.y >= area.y
                            && line.right() <= area.right()
                            && line.bottom() <= area.bottom()
                    );
                    let q = v.world(vec2(line.right(), line.y + line.h * 0.5));
                    assert!((world::patch_distance(q - center, r, square) - tide).abs() < 0.01);
                });
                assert!(count > 0);
            }
        }
    }
}
use crate::world::{self, PATCH_RADIUS};

#[derive(Default)]
pub(super) struct Cuts {
    round: Vec<Vec2>,
    square: Vec<Vec2>,
}
pub(super) fn nearby(v: Projection, lo: Vec2, hi: Vec2, d: &Island) -> Cuts {
    if lo.x >= hi.x || lo.y >= hi.y {
        return Cuts::default();
    }
    let margin = Vec2::splat((PATCH_RADIUS + 80.) * v.scale + 3.);
    let visible = |&c: &Vec2| {
        let p = v.screen(c);
        p.cmpge(lo - margin).all() && p.cmple(hi + margin).all()
    };
    Cuts {
        round: d.world.inlets.iter().copied().filter(visible).collect(),
        square: d.world.digs.iter().copied().filter(visible).collect(),
    }
}
pub(super) fn cut(cuts: &Cuts, q: Vec2, natural: f32) -> f32 {
    world::excavate_grid(world::excavate(natural, q, &cuts.round), q, &cuts.square)
}
// 先确定网格，再叠加潮差；不能从涨潮后的外径推断格子大小。
fn half_width(y: f32, radius: f32, core: f32) -> f32 {
    let dy = (y.abs() - core).max(0.);
    core + ((radius - core).powi(2) - dy * dy).max(0.).sqrt()
}
fn rows(v: Projection, r: Rect, center: Vec2, radius: f32, core: f32, mut emit: impl FnMut(Rect)) {
    let p = v.screen(center);
    let h = radius * v.scale;
    let Some(bounds) = rect(p.x - h, p.y - h, 2. * h, 2. * h).intersect(r) else {
        return;
    };
    let mut y = bounds.y;
    while y < bounds.bottom() {
        let height = (bounds.bottom() - y).min(1.5);
        let dx = half_width((y + height * 0.5 - p.y) / v.scale, radius, core) * v.scale;
        if let Some(line) = rect(p.x - dx, y, 2. * dx, height).intersect(r) {
            emit(line);
        }
        y += height;
    }
}
pub(super) fn fill(v: Projection, r: Rect, d: &Island, tide: f32) {
    let w = &d.world;
    // 先画全部潮滩，再画实体，防止后一块的沙滩盖住前一块的待固结填土。
    for beach in [true, false] {
        if beach && tide <= 0. {
            continue;
        }
        for (i, &center) in w.patches.iter().enumerate() {
            let radius = w.patch_radius(i);
            let core = if w.block(i) {
                world::grid_half(center)
            } else {
                0.
            };
            let item = w.fill_item(i);
            let color = match (beach, item) {
                (false, 286 | 370) => 0xd5ae7c,
                (false, 368 | 369) => 0xd69e61,
                (false, 287) => 0x8899ac,
                (false, id @ 346..=352) => crate::stone::color(id),
                (false, _) if w.settling_at(i) => 0x976849,
                _ => 0xffdb8c,
            };
            let edge = radius + if beach { tide } else { tide.min(0.) };
            rows(v, r, center, edge, core, |line| block(line, color));
            if !beach && matches!(item, 63 | 367) && !w.settling_at(i) {
                let grass = if w.block(i) { core } else { 36. };
                rows(v, r, center, grass, core, |line| block(line, 0x89c773));
            }
        }
    }
}
