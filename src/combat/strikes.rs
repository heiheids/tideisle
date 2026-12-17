//! 怪物命中视觉。沿用快照 style 字段，保留 0..=4 的旧效果；表项只追加，不重排。
use crate::moves::Action::{self, *};
use macroquad::prelude::*;
const BASE: usize = 16;
const ACTIONS: [Action; 10] = [
    Bite, Rush, Venom, Quake, Drain, Scorch, Rend, Frost, Spit, Leap,
];
impl Action {
    pub fn hit_style(self) -> usize {
        BASE + ACTIONS
            .iter()
            .position(|&a| a == self)
            .expect("missing action style")
    }
}
fn action(style: usize) -> Option<Action> {
    ACTIONS.get(style.checked_sub(BASE)?).copied()
}
pub(super) fn ink(style: usize) -> Option<Color> {
    Some(Color::from_hex(match action(style)? {
        Venom => 0x95f958,
        Drain => 0xcf91ff,
        Scorch => 0xff9138,
        Frost => 0x78edff,
        Quake => 0xffbe53,
        Spit => 0xe2ff83,
        Leap => 0xd6c5ff,
        _ => 0xff6856,
    }))
}
/// 只画已结算的残影。长度受限，远程攻击不在整条通道上铺满光效。
pub(super) fn draw(style: usize, a: Vec2, p: Vec2, f: f32, c: Color) {
    let Some(skill) = action(style) else { return };
    let dir = (p - a).try_normalize().unwrap_or(Vec2::X);
    let side = dir.perp();
    let white = Color { a: c.a, ..WHITE };
    let line = |x: Vec2, y: Vec2| {
        draw_line(x.x, x.y, y.x, y.y, 5., c);
        draw_line(x.x, x.y, y.x, y.y, 1.6, white);
    };
    let t = f.sqrt();
    match skill {
        Bite => {
            for s in [-1., 1.] {
                for i in -1..=1 {
                    let z = p + dir * i as f32 * 13. + side * s * (9. + 22. * (1. - t));
                    draw_triangle(z - dir * 6., z + dir * 6., z - side * s * 14., c);
                }
            }
        }
        Rend => {
            for i in -1..=1 {
                let z = p + side * i as f32 * 12.;
                line(
                    z - dir * 29. - side * 15.,
                    z + dir * (13. + t * 25.) + side * 15.,
                );
            }
        }
        Rush => {
            for i in -1..=1 {
                let z = p + side * i as f32 * 10.;
                line(z - dir * (1. - f) * 66., z + dir * (12. + 31. * t));
            }
        }
        Leap => {
            for s in [-1., 1.] {
                let z = p + vec2(s * 18., 14.);
                line(z + vec2(s * 20., -56.), z);
                line(z, z + vec2(s * 32. * t, 5.));
            }
        }
        Quake => {
            for i in 0..9 {
                let v = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 9.) * vec2(1., 0.46);
                let center = p + Vec2::Y * 25.;
                let z = center + v * (12. + 29. * t) + v.perp() * 6.;
                line(center + v * 10., z);
                line(z, center + v * (25. + 48. * t));
            }
        }
        Drain => {
            for i in 0..8 {
                let k = (i as f32 * 0.09 + f).min(1.);
                let z = p - dir * (p.distance(a).min(115.) * k) + side * (k * 10.).sin() * 10.;
                draw_poly(z.x, z.y, 4, 5., 0., c);
            }
        }
        Spit => {
            line(p - dir * 48. * (1. - f), p);
            draw_circle_lines(p.x, p.y, 8. + 20. * t, 3., c);
        }
        Venom | Scorch | Frost => {
            for i in 0..7 {
                let v = Vec2::from_angle(i as f32 * 2.4);
                let z = p + v * (11. + 30. * t) - Vec2::Y * f * 21.;
                match skill {
                    Venom => draw_circle_lines(z.x, z.y, 4. + (i % 3) as f32 * 2., 2., c),
                    Scorch => draw_triangle(
                        z - Vec2::X * 6.,
                        z + Vec2::X * 6.,
                        z - Vec2::Y * (17. + v.x * 9.),
                        c,
                    ),
                    _ => {
                        line(z - v * 10., z + v * 10.);
                        line(z - v.perp() * 4., z + v.perp() * 4.);
                    }
                }
            }
        }
    }
}
#[test]
fn styles_roundtrip_without_reusing_legacy_slots() {
    for i in 0..BASE {
        assert!(action(i).is_none());
    }
    for (i, a) in ACTIONS.into_iter().enumerate() {
        assert_eq!(a.hit_style(), i + BASE);
        assert_eq!(action(a.hit_style()), Some(a));
    }
    assert!(action(usize::MAX).is_none());
}
