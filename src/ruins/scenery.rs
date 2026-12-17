//! 纯表现层：远景以较慢的速度跟随镜头，近景严格按蓝图收边，不改变碰撞与随机数流。
use super::{Interior, SIDE, TILE};
use crate::{
    biome::Biome::{self, *},
    world::OceanSeed,
};
use macroquad::prelude::*;

mod inlay;
pub(super) fn inlay_scale(b: Biome) -> f32 {
    if b == Dune { 1. } else { 0.84 }
}
mod drift;
mod ledges;
mod trim;
struct Theme {
    deep: Color,
    rock: Color,
    rim: Color,
    glow: Color,
}
fn theme(b: Biome) -> Theme {
    let [deep, rock, rim, glow] = match b {
        Dune => [0x211c29, 0x493039, 0xb47a4d, 0xffca64],
        Mangrove => [0x091e26, 0x15373b, 0x387262, 0x69ffb1],
        Caldera => [0x230f20, 0x492037, 0x8c4341, 0xff692e],
        Snow => [0x182443, 0x334e80, 0x7caed8, 0xd6f9ff],
        Grove => [0x2b192e, 0x513046, 0xb56665, 0xffb2ca],
        _ => [0x0c1b31, 0x1d3651, 0x497797, 0x87eafa],
    }
    .map(Color::from_hex);
    Theme {
        deep,
        rock,
        rim,
        glow,
    }
}
fn haze(p: Vec2, r: f32, c: Color) {
    for s in 1..=6 {
        draw_circle(p.x, p.y, r * s as f32 / 6., Color { a: 0.045, ..c });
    }
}
fn block(p: Vec2, w: f32, h: f32, c: Color) {
    draw_rectangle(p.x.round(), p.y.round(), w, h, c);
}

/// 一座遗迹共用一张无缝循环的远景，范围覆盖蓝图边缘之外的屏幕。
pub(super) fn depths(b: Biome, origin: Vec2, t: f32) {
    let h = theme(b);
    clear_background(h.deep);
    let mut rng = OceanSeed(3721);
    let v = crate::viewport::expanded(Rect::new(-160., -180., 1600., 1080.));
    for i in 0..(75. * v.w * v.h / 1728000.) as i32 {
        let x = (origin.x * 0.36 + rng.unit() * v.w).rem_euclid(v.w) + v.x;
        let y = (origin.y * 0.36 + rng.unit() * v.h).rem_euclid(v.h) + v.y;
        let p = vec2(x, y);
        let len = 46. + rng.unit() * 100.;
        let c = Color { a: 0.58, ..h.rock };
        match b {
            Dune => {
                // 沉入沙海的阶梯塔与断柱。
                for j in 0..6 {
                    let w = 12. + j as f32 * 11.;
                    block(p + vec2(-w / 2., j as f32 * 10.), w, 10., c);
                }
                block(p - vec2(5., len * 0.25), 10., len * 0.25, h.rock);
                block(p - vec2(3., len * 0.25), 6., 3., h.rim);
                block(p + vec2(-48., 64.), 96., 2., c);
            }
            Mangrove => {
                for sign in [-1., 1.] {
                    let mut q = p;
                    for j in 1..=6 {
                        let f = j as f32 / 6.;
                        let v = p + vec2(sign * f * f * 42., f * len * 0.6);
                        draw_line(q.x, q.y, v.x, v.y, 13. - 10. * f, c);
                        q = v;
                    }
                }
                draw_ellipse_lines(x, y + len * 0.6, 52., 6., 0., 2., h.rock);
            }
            Caldera => {
                // 熔隙仅出现在地面下层，不暗示可通行区域受到持续伤害。
                let mut q = p;
                for j in 0..5 {
                    let v = q + vec2(((i * 7 + j * 2) as f32).sin() * 26., len / 5.);
                    draw_line(q.x, q.y, v.x, v.y, 13., h.rock);
                    draw_line(
                        q.x,
                        q.y,
                        v.x,
                        v.y,
                        3.,
                        Color {
                            a: 0.31 + 0.15 * (t + x).sin(),
                            ..h.glow
                        },
                    );
                    q = v;
                }
                haze(p, 54., h.rim);
            }
            Snow => {
                // 下层冰柱的明暗切面不越过可通行层。
                let tip = p + vec2(14., len);
                draw_triangle(p - Vec2::X * 20., p, tip, c);
                draw_triangle(p, p + Vec2::X * 12., tip, Color { a: 0.22, ..h.rim });
            }
            Grove => {
                block(p - Vec2::X * 3., 6., len * 0.54, h.rock);
                for j in -2..=2 {
                    let q = p + vec2(j as f32 * 16., (j * j) as f32 * 4.);
                    draw_ellipse(q.x, q.y, 26., 19., 0., c);
                    draw_ellipse(q.x, q.y - 8., 21., 12., 0., Color { a: 0.19, ..h.rim });
                }
            }
            _ => {
                for j in 0..4 {
                    let a = p + vec2(0., j as f32 * len * 0.16);
                    let w = 14. + j as f32 * 6.;
                    draw_triangle(a, a + vec2(-w, len * 0.44), a + vec2(w, len * 0.44), h.rock);
                }
                block(p + vec2(-4., len * 0.88), 8., 18., h.rock);
            }
        }
    }
    if matches!(b, Snow | Grove) {
        return drift::draw(b, origin, t, false);
    }
    let v = crate::viewport::expanded(Rect::new(-30., -20., 1340., 760.));
    for _ in 0..(160. * v.w * v.h / (1340. * 760.)) as usize {
        let x = (origin.x * 0.55 + rng.unit() * v.w + (t + rng.unit() * 6.).sin() * 12.)
            .rem_euclid(v.w)
            + v.x;
        let speed = match b {
            Cedar => 13.,
            _ => -10.,
        };
        let y = (origin.y * 0.55 + rng.unit() * v.h + t * speed).rem_euclid(v.h) + v.y;
        block(
            vec2(x, y),
            if b == Dune { 8. } else { 2. },
            2.,
            Color {
                a: 0.38 + 0.24 * (t * 2. + x).sin(),
                ..h.glow
            },
        );
    }
}

/// 首领厅固定的低亮度拼花。避免使用动态圆环，以免与攻击范围预警混淆。
pub(super) fn mosaic(room: &Interior, origin: Vec2) {
    let Some(chief) = room.plan.guards.iter().find(|g| g.rank == 2) else {
        return;
    };
    let center = origin + chief.p;
    if !crate::viewport::expanded(Rect::new(-232., -232., 1744., 1184.)).contains(center) {
        return;
    }
    let b = room.isle.biome;
    let h = theme(b);
    let edge = Color { a: 0.35, ..h.glow };
    let stone = Color { a: 0.6, ..h.deep };
    let count = match b {
        Dune => 4,
        Mangrove => 8,
        Caldera | Grove => 5,
        _ => 6,
    };
    for i in 0..count {
        let axis = Vec2::from_angle(
            i as f32 * std::f32::consts::TAU / count as f32 - std::f32::consts::FRAC_PI_2,
        );
        // 圆厅、菱厅和十字厅会切去角砖，按内接圆缩放，绝不扩张碰撞地板。
        let scale = inlay_scale(b);
        let at = |x: f32, y: f32| center + (axis * x + axis.perp() * y) * scale;
        inlay::petal(b, &h, at);
        let pattern: &[(f32, f32)] = match b {
            Dune => &[
                (36., 0.),
                (86., -50.),
                (124., -50.),
                (124., -24.),
                (162., -24.),
                (162., 24.),
                (124., 24.),
                (124., 50.),
                (86., 50.),
                (36., 0.),
            ],
            Mangrove => &[
                (39., 0.),
                (91., -27.),
                (128., -23.),
                (175., 0.),
                (126., 21.),
                (90., 24.),
                (39., 0.),
                (129., 0.),
            ],
            Caldera => &[
                (42., 0.),
                (84., -38.),
                (95., -15.),
                (166., -37.),
                (120., 23.),
                (94., 12.),
                (91., 42.),
                (42., 0.),
            ],
            Grove => &[
                (40., 0.),
                (96., -44.),
                (143., -38.),
                (167., -15.),
                (146., 0.),
                (167., 15.),
                (143., 38.),
                (96., 44.),
                (40., 0.),
            ],
            _ => &[
                (40., 0.),
                (166., 0.),
                (132., -26.),
                (166., 0.),
                (132., 26.),
                (166., 0.),
                (101., 0.),
                (72., -33.),
                (101., 0.),
                (72., 33.),
            ],
        };
        for (width, c) in [(7., stone), (2., edge)] {
            for pair in pattern.windows(2) {
                let a = at(pair[0].0, pair[0].1);
                let z = at(pair[1].0, pair[1].1);
                draw_line(a.x, a.y, z.x, z.y, width, c);
            }
        }
        let q = at(188., 0.);
        draw_poly(q.x, q.y, 4, 10., 0., stone);
        draw_poly(q.x, q.y, 4, 6., 0., edge);
    }
}

/// 只沿可走地板的外缘砌墙；上缘有灯座，南缘画出平台厚度。
pub(super) fn walls(room: &Interior, origin: Vec2, t: f32) {
    let b = room.isle.biome;
    let h = theme(b);
    drift::draw(b, origin, t, true);
    let f = &room.plan.floor;
    for (k, &open) in f.iter().enumerate() {
        if !open {
            continue;
        }
        let p = origin + vec2((k % SIDE) as f32, (k / SIDE) as f32) * TILE;
        if !crate::viewport::expanded(Rect::new(-130., -140., 1540., 1000.)).contains(p) {
            continue;
        }
        trim::tile(b, f, k, p);
        if k + SIDE >= f.len() || !f[k + SIDE] {
            block(p + vec2(0., 56.), 56., 25., h.deep);
            block(p + vec2(1., 57.), 54., 16., h.rock);
            block(p + vec2(3., 58.), 50., 4., h.rim);
            block(p + vec2(1., 53.), 54., 3., h.rim);
            ledges::fringe(f, k, p, b, &h, t);
        }
        for (edge, x) in [
            (k.is_multiple_of(SIDE) || !f[k - 1], -6.),
            ((k + 1).is_multiple_of(SIDE) || !f[k + 1], 54.),
        ] {
            if edge {
                block(p + vec2(x, 0.), 8., 56., h.rock);
                block(p + vec2(x + 2., 1.), 4., 53., h.rim);
            }
        }
        if k >= SIDE && f[k - SIDE] {
            continue;
        }
        let q = p - vec2(0., 46.);
        block(q, 56., 46., h.deep);
        block(q + vec2(1., 1.), 54., 39., h.rock);
        block(q + vec2(0., 1.), 55., 6., h.rim);
        block(q + vec2(5., 12.), 46., 24., h.deep);
        for x in [4., 46.] {
            block(q + vec2(x, 8.), 6., 34., h.rim);
        }
        let a = q + vec2(28., 23.);
        if k % 3 != 1 {
            draw_poly(a.x, a.y, 4, 9., 0., h.rim);
            draw_poly(a.x, a.y, 4, 5., 0., h.rock);
            continue;
        }
        let pulse = (t * 4. + k as f32).sin();
        haze(a, 69. + pulse * 6., h.glow);
        match b {
            Mangrove => {
                for i in -2..=2 {
                    let x = i as f32 * 5.;
                    draw_line(
                        a.x + x,
                        a.y - 21.,
                        a.x + x + pulse * 2.,
                        a.y + 13. - x.abs(),
                        3.,
                        h.rim,
                    );
                    draw_circle(a.x + x + pulse * 2., a.y + 13. - x.abs(), 3., h.glow);
                }
            }
            Cedar => {
                for x in [-9., 0., 9.] {
                    let v = a + vec2(x, -15.);
                    draw_triangle(
                        v - Vec2::X * 5.,
                        v + Vec2::X * 5.,
                        v + vec2(2., 33. - x.abs()),
                        h.glow,
                    );
                }
            }
            _ => {
                block(a + vec2(-11., 5.), 22., 5., h.rim);
                draw_poly(a.x, a.y - 2., 4, 10. + pulse * 2., 0., h.glow);
                draw_poly(a.x, a.y, 4, 5., 0., Color::from_hex(0xfff7c1));
            }
        }
    }
}
