//! 雾带是海图的一部分，不是屏幕暗角。按四侧分别绘制，转角可自然叠加。
use crate::{ui::Ui, viewport, world::LIMIT};
use macroquad::prelude::*;

/// 留出一段不可航行的深雾。分轴阻挡，不影响沿边缘航行和转向返回。
pub const PASSAGE: f32 = LIMIT - 168.;
pub fn allows(old: Vec2, next: Vec2) -> bool {
    next.abs().cmple(old.abs().max(Vec2::splat(PASSAGE))).all()
}

pub fn draw(player: Vec2, origin: Vec2, t: f32, u: &Ui) {
    let view = viewport::bounds();
    if crate::ruins::region(player).is_some()
        || player.abs().max_element() < PASSAGE - view.w.max(view.h)
    {
        return;
    }
    for normal in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
        let edge = origin.dot(normal) + PASSAGE;
        let axis = normal.perp();
        let center = view.center();
        let half = vec2(view.w, view.h) * 0.5;
        let far = center.dot(normal) + half.dot(normal.abs());
        if far < edge - 230. {
            continue;
        }
        let span = half.dot(axis.abs());
        let start = center.dot(axis) - span;
        // 逐层抬高不透明度，宽视野下将最深处延展至窗口外。
        for i in 0..40 {
            let k = i as f32 / 39.;
            let line = edge - 195. + k * 415.;
            if line > far {
                break;
            }
            let a = normal * line + axis * start;
            let b = normal * (far + 2.) + axis * (start + 2. * span);
            let p = a.min(b);
            let size = (a - b).abs();
            draw_rectangle(
                p.x,
                p.y,
                size.x,
                size.y,
                Color::new(0.72, 0.84, 0.88, 0.004 + 0.19 * k * k),
            );
        }
        // 三个不同流速的碎云层。沿切向滚动，避免浪头看起来像固定栅栏。
        for layer in 0..3 {
            let l = layer as f32;
            let drift = origin.dot(axis) + t * (8. + l * 5.);
            let base = ((start - drift) / 48.).floor() as i32;
            for j in -3..(span * 2. / 48.) as i32 + 5 {
                let i = (base + j) as f32;
                let wave =
                    (i * 1.22 + l * 3.1 + t * 0.38).sin() * 24. + (i * 0.42 + t * 0.24).cos() * 36.;
                let p = axis * (i * 48. + drift) + normal * (edge + wave - 76. + l * 110.);
                let size = 80. + (i * 8.5 + l * 4.).sin() * 18.;
                draw_ellipse(
                    p.x,
                    p.y,
                    size * 1.14,
                    size * 0.81,
                    0.,
                    Color::new(0.91, 0.97, 1., 0.047 + l * 0.026),
                );
            }
        }
    }
    if player.abs().max_element() >= PASSAGE - 210. {
        u.boxy(Rect::new(438., 152., 404., 42.), 0x19394a);
        u.text(
            u.tr(
                "前方浓雾笼罩 · 这片海域暂时无法探索",
                "Dense fog · This sea is not yet open",
            ),
            vec2(640., 173.),
            18,
            0xdff7ff,
            380.,
        );
    }
}

#[test]
fn ship_can_turn_at_all_four_misty_edges() {
    for axis in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
        let p = axis * PASSAGE;
        assert!(!allows(p, p + axis));
        assert!(allows(p, p - axis) && allows(p, p + axis.perp()));
        assert!(crate::ruins::region(p).is_none());
        assert!(allows(p + axis * 5., p + axis * 4.));
    }
}
