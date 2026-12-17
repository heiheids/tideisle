//! 环境生物只表现环境，不进入采集与碰撞系统。
use crate::world::World;
use macroquad::prelude::*;

pub fn shoals(w: &World, origin: Vec2, t: f32) {
    // 新填的土地会盖住鱼的活动区域，靠岸时淡出。
    for side in [-1., 1.] {
        for i in 0..5 {
            let u = i as f32;
            let phase = t * 0.45 + u * 0.28 + side;
            let p = vec2(
                side * (467. + phase.sin() * 49. + u * 6.),
                (phase * 0.8).cos() * 82. + u * 17.,
            );
            let a = origin + p;
            let alpha = ((w.distance(p) - 12.) / 45.).clamp(0., 1.) * 0.36;
            let c = Color::new(0.03, 0.28, 0.37, alpha);
            let dx = side * phase.cos();
            let angle = (-0.9 * (phase * 0.8).sin()).atan2(dx);
            let f = Vec2::from_angle(angle);
            let tail = a - f * 11. + f.perp() * (t * 11. + u).sin() * 1.5;
            draw_ellipse(a.x, a.y, 7., 2.7, angle.to_degrees(), c);
            draw_triangle(a - f * 5., tail + f.perp() * 3., tail - f.perp() * 3., c);
        }
    }
}

pub fn butterflies(origin: Vec2, t: f32) {
    for (i, pos) in [vec2(-170., 54.), vec2(116., -110.), vec2(244., 76.)]
        .iter()
        .enumerate()
    {
        let u = t + i as f32 * 1.7;
        let p = (origin + *pos + vec2(u.cos() * 38., (u * 1.6).sin() * 14.)).round();
        let span = 2. + (u * 9.).sin().abs() * 5.;
        for s in [-1., 1.] {
            let x = p.x + s * span * 0.5;
            draw_ellipse(x, p.y, span * 0.65, 5., 0., Color::from_hex(0x29445b));
            draw_ellipse(
                x,
                p.y - 1.,
                span * 0.42,
                3.,
                0.,
                Color::from_hex(if i == 1 { 0xffd762 } else { 0x78e9ff }),
            );
        }
        draw_rectangle(p.x - 1., p.y - 2., 2., 8., Color::from_hex(0x2b3945));
    }
}
