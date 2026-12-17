//! 前摇动作只由房主同步的起手落点、结束时间推导。粒子无存储，打断即消失。
use super::Beast;
use crate::moves::{Action, pattern};
use macroquad::prelude::*;

/// 保持贴图中心在点选范围内，名牌、脚底阴影与判定始终留在真实坐标。
fn pose(action: Action, t: f32, dir: f32) -> Vec2 {
    use Action::*;
    let pulse = (t * std::f32::consts::PI).sin();
    match action {
        Quake => vec2((t * 42.).sin() * 2., -9. * pulse),
        Rush | Bite | Rend => vec2(-dir * 8. * pulse, 3. * pulse),
        Leap => vec2(-dir * 3. * pulse, 5. * pulse - 8. * t * t),
        Frost | Drain => vec2(0., -7. * pulse),
        Venom | Spit | Scorch => vec2(dir * 4. * pulse, -5. * pulse),
    }
}

pub(super) fn draw(a: &Beast, now: f32, foot: Vec2) -> Vec2 {
    let Some((target, end)) = a.windup else {
        return foot;
    };
    if end <= now {
        return foot;
    }
    let m = pattern(a.kind, a.habitat);
    let t = (1. - (end - now) / m.windup(a.rank, a.level)).clamp(0., 1.);
    let action = m.actions[3];
    let dir = if target.x < a.p.x { -1. } else { 1. };
    let size = a.size();
    let body = foot + pose(action, t, dir) * (size / 100.).min(1.);
    use Action::*;
    let color = Color::from_hex(match action {
        Quake => 0xffce72,
        Rush | Bite | Rend => 0xffefad,
        Leap => 0xd6c5ff,
        Frost => 0x8aeaff,
        Drain => 0xcf95ff,
        Venom | Spit => 0xaff779,
        Scorch => 0xff9c45,
    });
    let center = body - Vec2::Y * size * 0.38;
    for i in 0..12 {
        let side = if i % 2 == 0 { -1. } else { 1. };
        let f = (t + i as f32 * 0.381966).fract();
        let lane = (i / 2) as f32 / 5.;
        // 轮廓外侧保留可见的蓄力轨迹，不覆盖地面红圈或落点中心。
        let (v, tail) = match action {
            Quake => (
                vec2(side * (0.39 + lane * 0.16), 0.32 - f * 0.67),
                Vec2::Y * 0.09,
            ),
            Rush | Rend | Bite => (
                vec2(-dir * (0.74 - f * 0.48), side * (0.06 + lane * 0.24)),
                vec2(-dir * 0.18, 0.),
            ),
            Leap => (
                vec2(side * (0.51 - f * 0.24), 0.35 - lane * 0.2 - f * 0.47),
                vec2(side * 0.07, 0.11),
            ),
            Frost | Drain => {
                let r = Vec2::from_angle(i as f32 * 2.4 + t * 2.);
                (r * vec2(0.75, 0.46) * (1. - 0.58 * f), r * 0.09)
            }
            Venom | Spit | Scorch => (
                vec2(
                    side * (0.38 + lane * 0.13 + 0.05 * (f * 8.).sin()),
                    0.29 - f * 0.65,
                ),
                vec2(-side * 0.025, 0.055),
            ),
        };
        let p = center + v * size;
        let z = p + tail * size;
        let r = 2. + 2. * (f * std::f32::consts::PI).sin();
        draw_circle(p.x, p.y, r * 2., Color { a: 0.15, ..color });
        draw_line(p.x, p.y, z.x, z.y, 2., Color { a: 0.7, ..color });
        draw_poly(p.x, p.y, 4, r, 45. * t, color);
        draw_circle(p.x, p.y, 1.3, WHITE);
    }
    body
}

#[test]
fn poses_stay_near_hit_center() {
    use Action::*;
    for a in [
        Quake, Rush, Bite, Rend, Leap, Frost, Drain, Venom, Spit, Scorch,
    ] {
        assert_eq!(pose(a, 0., 1.), Vec2::ZERO);
        for step in 0..=100 {
            for dir in [-1., 1.] {
                assert!(pose(a, step as f32 / 100., dir).length() < 10.);
            }
        }
    }
}
