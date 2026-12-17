//! 只用事件相位和词条生成波峰，不消耗世界随机数。亮边先扩散，碎晶和余烬随后消退。
use macroquad::prelude::*;
use std::f32::consts::TAU;
fn ink(hex: u32, a: f32) -> Color {
    Color {
        a,
        ..Color::from_hex(hex)
    }
}
fn line(a: Vec2, b: Vec2, w: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, w, c);
}
pub(super) fn paint(p: Vec2, r: f32, t: f32, [volt, frost, blast]: [u8; 3]) {
    let f = (1. - t * t).max(0.);
    let hue = if blast > 0 { 0xff8c36 } else { 0x38efd9 };
    let edge = if blast > 0 { 0xffed98 } else { 0xcffffa };
    // 内侧光晕向中心衰减；空出中间，便于识别敌方预警。
    for (width, alpha) in [(16_f32, 0.09), (9., 0.18), (4., 0.68)] {
        draw_circle_lines(p.x, p.y, r, width.min(r * 0.8), ink(hue, alpha * f));
    }
    draw_circle_lines(p.x, p.y, r, 2.5, ink(edge, f));
    let n = 15;
    for i in 0..n {
        let jitter = ((i * 17 + 3) % 23) as f32 / 23.;
        let dir = Vec2::from_angle(TAU * i as f32 / n as f32 + 0.32 * t);
        let side = dir.perp();
        let q = p + dir * r;
        if frost > 0 && i % 3 == 0 {
            let size = (9. + frost as f32 * 1.6) * f;
            let tip = q + dir * size;
            let root = q - dir * size * 0.7;
            draw_triangle(root, q + side * 5., tip, ink(0x47aaff, f));
            draw_triangle(root, q - side * 5., tip, ink(0xcaffff, f));
            line(root, tip, 1.6, ink(0xffffff, f));
        } else if volt > 0 && i % 3 == 1 {
            let amplitude = 3. + volt as f32;
            let mut a = q;
            for k in 1..=4 {
                let b = q - dir * (r * 0.055 * k as f32)
                    + side * amplitude * (jitter * 6. + k as f32 * 2.6 + t * 19.).sin();
                line(a, b, 4., ink(0x8256ff, f * 0.4));
                line(a, b, 2., ink(0xf2eeff, f));
                a = b;
            }
        } else {
            line(q, q - dir * (7. + 12. * jitter), 2., ink(edge, f));
        }
        if blast > 0 {
            let s = q + dir * (5. + t * (16. + jitter * 40.)) + side * 4.;
            line(s, s - dir * (4. + jitter * 6.), 3., ink(hue, f));
            draw_rectangle(s.x - 1.5, s.y - 1.5, 3., 3., ink(edge, f));
        }
    }
}
