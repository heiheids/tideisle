//! 临时航向仅属于本地视口，不写进存档或联机快照，也不占用玩家的旗帜。
use super::*;
pub(super) const STOP: Rect = rect(997., 636., 194., 40.);

/// 创造模式可在遗迹内打开地表海图。距离、方向和配图统一使用对应的入口岛，
/// 避免将独立副本的内部坐标误认作远洋起点。
pub(super) fn origin(d: &Island) -> Vec2 {
    crate::ruins::at(&d.world, d.player).map_or(d.player, |r| r.isle.p)
}
impl Maps {
    pub fn navigate(&mut self, d: &Island, outer: bool) -> bool {
        let Some(goal) = crate::handbook::destination(d, outer) else {
            return false;
        };
        self.plot(d, goal);
        true
    }
    pub(super) fn plot(&mut self, d: &Island, goal: Vec2) {
        self.drag = None;
        self.route = Some(goal);
        let start = origin(d);
        self.view.center = (goal + start) * 0.5;
        let span = (goal - start).abs().max(Vec2::ONE);
        self.view.scale = (inset(CHART, 65.).size() / span)
            .min_element()
            .clamp(FIT, 0.4);
    }
    pub(super) fn target(&self, d: &Island) -> Option<Vec2> {
        self.route
            .filter(|&p| d.explored.contains(p) && d.world.isles.iter().any(|i| i.p == p))
    }
}
// 以地图中心为射线原点裁切，避免近景把所有斜方向都压到四个角。
fn edge(v: Projection, p: Vec2, pad: f32) -> Vec2 {
    let delta = p - middle(v.area);
    let factor = (delta.abs() / (inset(v.area, pad).size() * 0.5))
        .max_element()
        .max(1.);
    middle(v.area) + delta / factor
}
pub(super) fn draw(v: Projection, start: Vec2, goal: Vec2, big: bool) {
    let a = v.screen(start);
    let b = v.screen(goal);
    let dir = (b - a).normalize_or_zero();
    let step = if big { 13. } else { 9. };
    // 仅遍历视口附近的点，放大到近景时开销不随世界航程增长。
    let mid = (middle(v.area) - a).dot(dir);
    let range = v.area.size().length() * 0.5;
    let mut t = ((mid - range) / step).ceil().max(1.) * step;
    while t < (mid + range).min(a.distance(b) - 10.) {
        let p = a + dir * t;
        if inset(v.area, 4.).contains(p) {
            draw_circle(p.x, p.y, 3., col(INK));
            draw_circle(p.x, p.y, 2., col(GOLD));
        }
        t += step;
    }
    let r = if big { 21. } else { 12. };
    if inset(v.area, r + 3.).contains(b) {
        for (w, c) in [(5., INK), (3., GOLD)] {
            draw_circle_lines(b.x, b.y, r, w, col(c));
        }
    } else {
        let p = edge(v, b, 13.);
        let axis = (p - middle(v.area)).normalize_or_zero();
        let side = axis.perp();
        for (s, c) in [(10., INK), (7., GOLD)] {
            draw_triangle(
                p + axis * s,
                p - axis * s * 0.7 + side * s * 0.8,
                p - axis * s * 0.7 - side * s * 0.8,
                col(c),
            );
        }
    }
}
#[test]
fn route_is_local_and_fits_both_ends() {
    let mut map = Maps::default();
    let mut d = Island {
        marks: vec![vec2(7., 9.)],
        world: crate::world::World::seeded(73),
        ..Default::default()
    };
    assert!(!map.navigate(&d, false));
    assert!(!map.navigate(&d, true));
    map.route = Some(d.world.isles[0].p);
    assert!(map.target(&d).is_none());
    for i in &d.world.isles {
        d.explored.reveal(i.p);
    }
    for outer in [false, true] {
        for pos in [Vec2::ZERO, vec2(7000., -7000.), vec2(-7000., 7000.)] {
            d.player = pos;
            assert!(map.navigate(&d, outer));
            let goal = map.target(&d).unwrap();
            for p in [pos, goal] {
                assert!(inset(CHART, 45.).contains(map.view.screen(p)));
            }
            assert!(map.update(
                &mut d,
                &Controls {
                    back: true,
                    ..Default::default()
                },
                true
            ));
            assert_eq!(map.target(&d), Some(goal));
            map.update(
                &mut d,
                &Controls {
                    pressed: true,
                    pointer: STOP.center(),
                    ..Default::default()
                },
                true,
            );
            assert_eq!(map.route, None);
            assert_eq!(d.marks, [vec2(7., 9.)]);
        }
    }
    let v = map.view;
    let delta = vec2(3000., -1000.);
    let point = edge(v, middle(CHART) + delta, 13.);
    assert!(CHART.contains(point));
    assert!(
        (point - middle(CHART))
            .normalize()
            .distance(delta.normalize())
            < 0.001
    );
}
