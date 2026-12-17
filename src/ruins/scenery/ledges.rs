//! 只装饰平台下沿。若一格空隙对面就是另一段墙，不把悬挂物画到墙头上。
use super::*;

fn depth(f: &[bool], k: usize) -> f32 {
    if f.get(k + SIDE) == Some(&true) {
        0.
    } else if f.get(k + 2 * SIDE) == Some(&true) {
        TILE - 46.
    } else {
        TILE + 10.
    }
}

pub(super) fn fringe(f: &[bool], k: usize, p: Vec2, b: Biome, h: &Theme, t: f32) {
    let limit = depth(f, k);
    if limit <= 10. {
        return;
    }
    if matches!(b, Snow | Grove) {
        return trim::fringe(b, k, p, t);
    }
    let mut random = OceanSeed(0x45e2 + k as u64);
    let at = |x, y| p + vec2(x, TILE + y);
    let light = Color { a: 0.57, ..h.glow };
    for i in 0..3 {
        let x = 10. + 18. * i as f32;
        let len = 24. + random.unit() * (limit - 29.);
        let phase = std::f32::consts::TAU.mul_add(random.unit(), t * 1.6);
        let a = at(x, 14.);
        let tip = at(x, len);
        match b {
            Dune => {
                // 逐级收窄的承重斗拱，偶尔保留一块贴金铭板。
                let n = if i == 1 { 3 } else { 1 };
                for j in 0..n {
                    let w = 9. - 2. * j as f32;
                    let q = a + vec2(-w, 7. * j as f32);
                    block(q, 2. * w, 9., h.deep);
                    block(q + Vec2::ONE, 2. * w - 2., 6., h.rock);
                    block(q + Vec2::ONE, 2. * w - 3., 1., h.rim);
                }
                if i == 1 && random.unit() > 0.38 {
                    block(a + vec2(-4., 1.), 8., 16., h.rim);
                    block(a + vec2(-2., 3.), 4., 10., h.deep);
                    block(a + vec2(-1., 5.), 2., 6., light);
                }
            }
            Mangrove => {
                let mut q = a;
                for j in 1..=6 {
                    let r = j as f32 / 6.;
                    let v = a.lerp(tip, r) + Vec2::X * (phase * 0.45 + r * 4.).sin() * 5. * r;
                    draw_line(q.x, q.y, v.x, v.y, 6. - 4. * r, h.rock);
                    draw_line(q.x - 1., q.y, v.x - 1., v.y, 1., h.rim);
                    if j % 2 == 0 {
                        let side = if j == 4 { -1. } else { 1. };
                        draw_ellipse(v.x + 4. * side, v.y + 1., 5., 2.5, 23. * side, h.rim);
                        block(v + vec2(4. * side, 0.), 2., 1., light);
                    }
                    q = v;
                }
                if i == 1 {
                    haze(q, 13., h.glow);
                    block(q, 3., 3., light);
                }
            }
            Caldera => {
                // 熔岩只沿玄武岩断面下渗，避免在可行走区域制造虚假伤害提示。
                block(a - Vec2::X * 9., 18., len - 14., h.deep);
                block(a - Vec2::X * 8., 13., len - 19., h.rock);
                block(a - Vec2::X * 8., 3., len - 21., h.rim);
                if len > 45. && i != 2 {
                    let flow = Color {
                        a: 0.63 + 0.18 * phase.sin(),
                        ..h.glow
                    };
                    block(a + vec2(6., -6.), 3., len - 13., flow);
                    haze(a + vec2(7., 2.), 25., h.glow);
                    block(
                        a + vec2(6., (phase * 0.32).fract() * (len - 18.)),
                        2.,
                        4.,
                        Color::from_hex(0xffbb54),
                    );
                }
            }
            _ => {
                let end = tip + Vec2::X * (random.unit() - 0.5) * 7.;
                draw_triangle(a - Vec2::X * 9., a + Vec2::X * 9., end, h.rock);
                draw_triangle(a - Vec2::X * 7., a + Vec2::X * 2., end, h.rim);
                draw_line(a.x - 6., a.y, end.x, end.y, 1.5, light);
                if len > 49. {
                    block(
                        end - vec2(1., 2.),
                        2.,
                        3.,
                        Color {
                            a: 0.5 + 0.4 * phase.sin(),
                            ..h.glow
                        },
                    );
                }
            }
        }
    }
}

#[test]
fn fringe_stops_before_opposite_wall() {
    let mut f = [false; SIDE * SIDE];
    f[2 * SIDE] = true;
    assert_eq!(depth(&f, 0), 10.);
    f[SIDE] = true;
    assert_eq!(depth(&f, 0), 0.);
    assert!(depth(&f, f.len() - 1) > TILE);
}
