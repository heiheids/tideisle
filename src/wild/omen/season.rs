//! 地面层特效：不改变命中半径，不消耗世界随机数；红线和计时刻度最后绘制。
use crate::biome::Biome;
use macroquad::prelude::*;
use std::f32::consts::TAU;

pub(super) fn draw(b: Biome, p: Vec2, r: f32, t: f32, released: bool) {
    let ice = b == Biome::Snow;
    let opacity = if released { 1. - t * t } else { 0.38 + 0.4 * t };
    let ink = |hex, a| Color {
        a: a * opacity,
        ..Color::from_hex(hex)
    };
    let light = if ice { 0xcaffff } else { 0xffeca3 };
    let deep = if ice { 0x459cfa } else { 0xf44a81 };
    if released {
        draw_circle(p.x, p.y, r, ink(deep, 0.12));
        draw_circle_lines(p.x, p.y, r, 3., ink(light, 0.85));
        draw_circle_lines(p.x, p.y, r * (0.64 + 0.36 * t.sqrt()), 4., ink(light, 0.42));
    }
    for i in 0..12 {
        let lane = (i % 3) as f32;
        let angle = i as f32 * TAU / 12.
            + if ice {
                0.
            } else if released {
                1.6 + 1.8 * t
            } else {
                1.6 * t
            };
        let dir = Vec2::from_angle(angle);
        let side = dir.perp();
        let f = if released {
            0.72 + 0.24 * t.sqrt()
        } else {
            0.87 - 0.08 * t
        };
        let q = p + dir * r * (f - 0.04 * lane);
        let k = if released {
            1.0 + 0.5 * (1. - t)
        } else {
            0.52 + 0.34 * t
        };
        if ice {
            let tip = q + dir * 11. * k;
            let base = q - dir * 9. * k;
            draw_triangle(base, tip, q + side * 4. * k, ink(deep, 0.95));
            draw_triangle(base, tip, q - side * 4. * k, ink(light, 0.96));
            if released && lane == 0. {
                let bend = p.lerp(q, 0.82) + side * 6.;
                for (a, b) in [
                    (p.lerp(q, 0.64), bend),
                    (bend, q),
                    (bend, bend + dir * 9. + side * 13.),
                ] {
                    draw_line(a.x, a.y, b.x, b.y, 2., ink(light, 0.78));
                }
            }
        } else {
            let tail = q - side * 8. * k;
            let tip = q + side * 7. * k;
            let rim = q + dir * 4. * k;
            draw_circle(q.x, q.y, 5. * k, ink(deep, 0.92));
            draw_triangle(
                tail,
                rim,
                tip,
                ink(if lane == 0. { light } else { 0xffadcd }, 0.96),
            );
            draw_line(tail.x, tail.y, q.x, q.y, 1., ink(light, 0.9));
        }
    }
}
