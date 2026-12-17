//! 解析式粒子：只依赖镜头和时钟，换房、暂停渲染均不需维护粒子队列。
use super::*;

fn track(i: u32, origin: Vec2, t: f32, near: bool) -> (Vec2, f32) {
    let mut seed = OceanSeed(0xad51 + i as u64 + if near { 400 } else { 0 });
    let depth = if near { 0.93 } else { 0.56 };
    let phase = seed.unit() * std::f32::consts::TAU + t * (1.1 + seed.unit());
    let wind = (0.48 * t).sin() * 39. + phase.sin() * 19. + t * 12.;
    let speed = (22. + seed.unit() * 31.) * depth;
    let v = crate::viewport::expanded(Rect::new(-30., -30., 1340., 780.));
    let x = (seed.unit() * v.w + depth * (origin.x + wind)).rem_euclid(v.w) + v.x;
    let y =
        (seed.unit() * v.h + origin.y * depth + t * speed + phase.cos() * 3.).rem_euclid(v.h) + v.y;
    (vec2(x, y), phase)
}

pub(super) fn draw(b: Biome, origin: Vec2, t: f32, near: bool) {
    if !matches!(b, Snow | Grove) {
        return;
    }
    let v = crate::viewport::bounds();
    let count = if near { 62. } else { 126. };
    for i in 0..(count * v.w * v.h / (1280. * 720.)) as u32 {
        let (p, angle) = track(i, origin, t, near);
        // 近景下压至地板上方、角色下方，中央战斗区另做柔和衰减。
        let focus = if near {
            ((p.distance(vec2(640., 360.)) - 85.) / 180.).clamp(0., 1.)
        } else {
            0.65
        };
        let a = focus * (0.66 + 0.2 * angle.sin());
        let ink = |hex| Color {
            a,
            ..Color::from_hex(hex)
        };
        if b == Snow {
            let c = ink(0xd2faff);
            if near && i % 4 == 0 {
                block(p - vec2(3., 0.), 8., 2., c);
                block(p - vec2(0., 3.), 2., 8., c);
                block(p, 2., 2., WHITE.with_alpha(a));
            } else {
                block(p, 2., 2., c);
            }
        } else {
            let maple = i % 3 == 0;
            let c = ink(if maple { 0xff8748 } else { 0xff9abd });
            let d = Vec2::from_angle(angle * 0.8) * if near { 4. } else { 2. };
            let wing = d.perp() * (0.25 + angle.cos().abs() * 0.53);
            draw_triangle(p - d, p + wing, p + d, c);
            draw_triangle(
                p - d,
                p - wing,
                p + d,
                ink(if maple { 0xd94637 } else { 0xffd4e2 }),
            );
            if maple && near {
                draw_triangle(p - d * 0.5, p + wing * 1.55, p + d * 0.3, c);
            }
        }
    }
}

#[test]
fn wrap_and_parallax() {
    for near in [true, false] {
        for i in 0..126 {
            let at = |o, t| track(i, o, t, near).0;
            let p = at(Vec2::ZERO, 30.);
            assert!(Rect::new(-30., -30., 1340., 780.).contains(p));
            let q = at(vec2(10., 0.), 30.);
            let dx = (q.x - p.x).rem_euclid(1340.);
            assert!((dx - if near { 9.3 } else { 5.6 }).abs() < 0.001);
            let dy = (at(Vec2::ZERO, 30.1).y - p.y).rem_euclid(780.);
            assert!((0.4..6.).contains(&dy));
        }
    }
}
