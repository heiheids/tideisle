//! 打断专用：断裂的金色菱框代表蓄力破碎，避免闭合圆环被误读为新的伤害范围。
use macroquad::prelude::*;
pub(super) fn draw(p: Vec2, dt: f32) {
    let t = dt / 0.38;
    if !(0.0..1.).contains(&t) {
        return;
    }
    let fade = 1. - t * t;
    let gold = Color::new(1., 0.71, 0.16, fade);
    let core = Color::new(1., 1., 0.84, fade);
    let shade = Color::new(0.24, 0.12, 0.05, 0.86 * fade);
    for axis in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
        let tip = p + axis * (24. + 43. * t.sqrt());
        for side in [-1., 1.] {
            let tail = tip + (axis.perp() * side - axis) * (15. - 10. * t);
            for (width, c) in [(8., shade), (5., gold), (2., core)] {
                draw_line(tip.x, tip.y, tail.x, tail.y, width, c);
            }
            let dir = axis + axis.perp() * side * 0.53;
            let q = p + dir * (13. + t.sqrt() * (43. + side * 10.)) + Vec2::Y * 26. * t * t;
            let r = Vec2::from_angle(side * t * 4.);
            let v = (dir * r.x + dir.perp() * r.y) * fade;
            draw_triangle(q - v * 6., q + v * 10., q + v.perp() * 4., gold);
            draw_triangle(q - v * 6., q + v * 10., q - v.perp() * 3., core);
        }
    }
}
