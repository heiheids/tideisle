//! 从房主的一次出手重建轨迹。地面范围与判定同源，粒子仅依赖出手时钟；不读目标、不掷随机数。
use super::{LIFT, Swing};
use crate::skills::{self, Shape, Skill};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

fn tint(rgb: u32, a: f32) -> Color {
    Color {
        a: a.clamp(0., 1.),
        ..Color::from_hex(rgb)
    }
}
fn line(a: Vec2, b: Vec2, w: f32, c: Color) {
    draw_line(a.x, a.y, b.x, b.y, w, c);
}
fn shine(p: Vec2, r: f32, c: Color) {
    for axis in [Vec2::X, Vec2::Y] {
        let b = axis.perp() * r * 0.19;
        for sign in [-1., 1.] {
            draw_triangle(p + b, p - b, p + axis * r * sign, c);
        }
    }
}
fn ease(t: f32) -> f32 {
    1. - (1. - t.clamp(0., 1.)).powi(3)
}

/// 一段带方向的特效轨道。扇形和环形沿外缘走，直线沿中轴走；同一组元素可以叠加。
#[derive(Clone, Copy)]
struct Trail {
    start: Vec2,
    end: Vec2,
    turn: f32,
}
impl Trail {
    fn rim(origin: Vec2, dir: Vec2, area: Skill) -> Self {
        let half = if area.shape == Shape::Circle {
            PI
        } else {
            area.half
        };
        Self {
            start: origin,
            end: origin + dir.rotate(Vec2::from_angle(-half)) * area.reach,
            turn: 2. * half,
        }
    }
    fn at(self, u: f32) -> Vec2 {
        if self.turn == 0. {
            self.start.lerp(self.end, u)
        } else {
            self.start + (self.end - self.start).rotate(Vec2::from_angle(u * self.turn))
        }
    }
    fn normal(self, u: f32) -> Vec2 {
        if self.turn == 0. {
            (self.end - self.start).normalize_or_zero().perp()
        } else {
            (self.at(u) - self.start).normalize_or_zero()
        }
    }
}

struct Fx<'a> {
    swing: &'a Swing,
    area: Skill,
    t: f32,
    fade: f32,
    ink: u32,
}
impl Fx<'_> {
    // 闪电弯折沿轨迹连续变化，分叉只沿刀刃/箭迹，不虚构额外跳链目标。
    fn elements(&self, trail: Trail, n: usize) {
        let [storm, ice, fire] = self.swing.elements;
        let t = self.t;
        let a = self.fade;
        if storm > 0 {
            let mut last = trail.at(0.);
            for i in 1..=n * 3 {
                let u = i as f32 / (n * 3) as f32;
                let phase = i as f32 * 2.56 + t * 21.;
                let normal = trail.normal(u);
                let zig = phase.sin() * 9. + (phase * 1.71).sin() * 5.;
                let p = trail.at(u) + normal * zig * (PI * u).sin();
                line(last, p, 6., tint(0x5920ed, 0.55 * a));
                line(last, p, 2., tint(0xfff8d3, a));
                if i % 6 == 2 {
                    let fork = p + normal * zig * 1.8;
                    line(p, fork, 1.7, tint(0xfbefff, a));
                    line(fork, fork + vec2(zig, -7.), 1., tint(0xffed76, a));
                }
                last = p;
            }
        }
        if self.swing.weapon == 364 {
            for i in 0..n {
                let u = (i as f32 + 0.5) / n as f32;
                let seed = i as f32 * 2.4;
                let p = trail.at(u) + trail.normal(u) * seed.sin() * 9. - Vec2::Y * 35. * t;
                let r = 3. + 2. * seed.cos();
                draw_circle(p.x, p.y, r + 2., tint(0x3abb72, a * 0.6));
                draw_circle_lines(p.x, p.y, r, 1.5, tint(0xcaff54, a));
            }
        }
        if ice == 0 && fire == 0 {
            return;
        }
        for i in 0..n {
            let seed = i as f32 * 2.4;
            let u = (i as f32 + 0.5) / n as f32;
            let p = trail.at(u);
            let normal = trail.normal(u);
            let size = (0.88 + 0.22 * seed.cos()) * ease(t * 6. + 0.14) * (1. - 0.55 * t);
            if fire > 0 {
                // 深红外焰、暖黄内焰和升起的余烬分开运动。
                let root = p + normal * (seed.sin() * 6.);
                let flame = vec2((seed + t * 16.).sin() * 9., -22. - 3. * fire as f32) * size;
                for (scale, rgb) in [(1., 0xea3620), (0.73, 0xff9423), (0.42, 0xfff6ac)] {
                    let w = Vec2::X * 11. * size * scale;
                    draw_triangle(root - w, root + w, root + flame * scale, tint(rgb, a));
                }
                let ember = root + flame + vec2(9. * (seed + t * 8.).sin(), -37. * t);
                shine(ember, 3.8 * size, tint(0xffd665, a));
            }
            if ice > 0 {
                let side = if trail.turn == 0. && i % 2 == 0 {
                    -1.
                } else {
                    1.
                };
                let axis = normal.rotate(Vec2::from_angle(0.32 * seed.sin())) * side;
                let root = p - axis * 9.;
                let w = axis.perp() * 6. * size;
                let tip = root + axis * (21. + ice as f32 * 3.) * size;
                draw_triangle(root - w, tip, root + w, tint(0x2d8ce5, a));
                draw_triangle(root, tip, root + w, tint(0x96fcff, a));
                line(root - w, tip, 1.5, tint(0xf2ffff, a));
                if i % 2 == 0 {
                    let q = tip + axis * 12. + vec2(6. * (seed + t * 5.).sin(), 18. * t * t);
                    for j in 0..6 {
                        let arm =
                            Vec2::from_angle(j as f32 * TAU / 6. + seed + t * 1.8) * 8. * size;
                        line(q, q + arm, 1.8, tint(0xd3ffff, a));
                        for s in [-1., 1.] {
                            line(
                                q + arm * 0.55,
                                q + arm * 0.74 + arm.perp() * 0.26 * s,
                                1.1,
                                tint(0xc6fcff, a),
                            );
                        }
                    }
                }
            }
        }
    }

    fn sweep(&self, origin: Vec2, dir: Vec2) {
        let area = self.area;
        let full = area.shape == Shape::Circle;
        let rim = Trail::rim(origin, dir, area);
        let n = (rim.turn * 12.).ceil() as usize;
        let s = self.swing;
        let a = self.fade;
        let advance = ease(self.t * 1.65);
        let hammer = s.style == 2;
        let width = if s.heavy { 19. } else { 10. };
        let mut last = rim.at(0.);
        // 轮廓自首帧显示完整范围；醒目的部分是移动的锋面，而非延迟判定。
        for i in 1..=n {
            let u = i as f32 / n as f32;
            let p = rim.at(u);
            draw_triangle(origin, last, p, tint(self.ink, 0.105 * a));
            line(last, p, 2., tint(self.ink, 0.74 * a));
            let k = if hammer { advance } else { 1. };
            let x = origin.lerp(last, k);
            let y = origin.lerp(p, k);
            let glow = if hammer {
                1.
            } else {
                (1. - (advance - u).abs() * 1.95).max(0.)
            };
            if glow > 0. && (hammer || u <= advance + 0.02) {
                let r = (1. - width * glow / area.reach).max(0.);
                let inner = origin.lerp(x, r);
                let next = origin.lerp(y, r);
                let col = tint(self.ink, a * glow * 0.69);
                draw_triangle(x, y, inner, col);
                draw_triangle(inner, y, next, col);
                line(x, y, 3.5, tint(0xfffdea, a * glow));
                line(inner, next, 1.3, tint(0xffffff, a * glow * 0.8));
            }
            if hammer && i % 5 == 1 {
                let axis = rim.normal(u);
                let b = origin.lerp(y, 0.62) + axis.perp() * 7.;
                line(origin.lerp(y, 0.41), b, 3., tint(0x462236, a));
                line(b, y, 2., tint(self.ink, a));
                let rock = y - axis * 11. - Vec2::Y * 30. * (self.t * PI).sin();
                draw_poly(
                    rock.x,
                    rock.y,
                    5,
                    5. * a,
                    i as f32 * 83. + 180. * self.t,
                    tint(0xffce8a, a),
                );
            }
            last = p;
        }
        if !full {
            for edge in [rim.at(0.), rim.at(1.)] {
                line(origin, edge, 1.6, tint(self.ink, 0.55 * a));
            }
        }
        if !hammer {
            let tip = rim.at(advance);
            line(origin.lerp(tip, 0.24), tip, 2., tint(0xffffff, 0.62 * a));
            shine(tip, width * 0.9, tint(0xfffbe1, a));
        }
        self.elements(rim, (n / 4).max(6));
    }

    fn thrust(&self, origin: Vec2, dir: Vec2) {
        let a = self.fade;
        let end = origin + dir * self.area.reach;
        let side = dir.perp() * self.area.width;
        let head = origin.lerp(end, ease(self.t * 2.6));
        let ink = tint(self.ink, a * 0.12);
        draw_triangle(origin - side, origin + side, end - side, ink);
        draw_triangle(end - side, end + side, origin + side, ink);
        line(end - side, end + side, 1.7, tint(self.ink, a * 0.64));
        for sign in [-1., 1.] {
            let wing = side * sign;
            line(origin + wing, end + wing, 1.8, tint(self.ink, a * 0.66));
            if self.swing.style == 2 {
                for i in 1..=5 {
                    let p = origin.lerp(head, i as f32 / 5.);
                    let bend = p + wing * 0.52 - dir * 16.;
                    line(p, bend, 4., tint(0xffc66a, a));
                    line(bend, p + wing - dir * 12., 2., tint(0xfff3ac, a));
                }
            } else {
                draw_triangle(
                    origin + wing * 0.12,
                    head - dir * 37. + wing * 0.44,
                    head,
                    tint(self.ink, 0.64 * a),
                );
                line(
                    origin + wing * 0.56,
                    head - dir * 32. + wing * 0.32,
                    1.5,
                    tint(0xf8ffff, a),
                );
            }
        }
        line(origin, head, 4., tint(0xfffdea, a));
        shine(head, 14., tint(0xfffbea, a));
        self.elements(
            Trail {
                start: origin,
                end: head,
                turn: 0.,
            },
            10,
        );
    }

    /// 只有主目标存在才回放附加效果。眩晕读生物的实际状态，暴击概率不冒充触发。
    fn impact(&self, from: Vec2, at: Vec2) {
        let [_, drain, push, blast, _, pierce] = self.swing.procs;
        let t = self.t;
        let a = self.fade;
        let p = at - LIFT;
        let axis = (at - from).try_normalize().unwrap_or(self.swing.dir);
        if blast > 0 {
            let r = crate::gear::DETONATE_RADIUS;
            let shock = r * ease(t * 1.62);
            draw_circle(at.x, at.y, shock, tint(0xff5921, 0.065 * a));
            draw_circle_lines(at.x, at.y, r, 2.5, tint(0xffae60, 0.66 * a));
            draw_circle_lines(at.x, at.y, shock, 4. * a, tint(0xff7838, a));
            for i in 0..10 {
                let dir = Vec2::from_angle(TAU * i as f32 / 10.);
                let q = at + dir * shock;
                let w = dir.perp() * 4. * a;
                draw_triangle(q - w, q + w, q - dir * 13. * a, tint(0xffed91, a));
            }
        }
        if drain > 0 {
            // 沿三条错开的弧线回流，不显示未经服务器确认的治疗数字。
            for i in [-1., 0., 1.] {
                let point = |u: f32| {
                    let u = u.clamp(0., 1.);
                    p.lerp(from - LIFT, u)
                        + (axis.perp() * i * 23. - Vec2::Y * 26.) * (PI * u).sin()
                };
                let u = t * 1.32 - 0.12 * (1. + i);
                if !(0.0..1.).contains(&u) {
                    continue;
                }
                let q = point(u);
                for j in 0..5 {
                    let x = u - j as f32 * 0.022;
                    line(
                        point(x),
                        point(x - 0.022),
                        4. - j as f32 * 0.65,
                        tint(0xe81158, a),
                    );
                }
                draw_circle(q.x, q.y, 4., tint(0xf53765, a));
                shine(q, 4., tint(0xffeccb, a));
            }
        }
        if push > 0 {
            for i in [0., 1.] {
                let q = p + axis * (18. + i * 11. + ease(t) * crate::gear::push(push));
                for sign in [-1., 1.] {
                    line(
                        q,
                        q - axis * 9. + axis.perp() * sign * 11.,
                        3.,
                        tint(0xffe69b, a),
                    );
                }
            }
        }
        if pierce > 0 {
            // 表示本击带穿透属性，不假设目标一定有岩甲。
            for sign in [-1., 1.] {
                let q = p + axis.perp() * sign * (6. + ease(t) * 20.);
                let edge = q + axis.perp() * sign * 7.;
                draw_triangle(q - axis * 13., q + axis * 9., edge, tint(0x6b83bb, a));
                line(q - axis * 13., edge, 2., tint(0xedf9ff, a));
            }
        }
    }

    fn arrows(&self, origin: Vec2, dt: f32, view: Rect) {
        let s = self.swing;
        let a = self.fade;
        let speed = 4250f32.max(vec2(view.w, view.h).length() * 1.85);
        for i in 0..self.area.rays {
            let dir = self.area.ray(s.dir, i);
            let length = s.lengths.get(i).copied().unwrap_or(s.length);
            let Some((tail, tip)) = flight(dt, speed, length) else {
                continue;
            };
            let start = origin + dir * tail;
            let end = origin + dir * tip;
            if !visible(view, start, end, 70.) {
                continue;
            }
            let w = self.area.width.max(2.);
            // 尾部渐隐，不把多束之间的空隙画成连续伤害。
            for j in 0..12 {
                let u = j as f32 / 12.;
                let p = start.lerp(end, u);
                let q = start.lerp(end, u + 1. / 12.);
                line(p, q, 2. * w + 5., tint(self.ink, a * 0.26 * u));
                line(p, q, 2. * w, tint(self.ink, a * 0.83 * u));
                line(p, q, 2., tint(0xfffcda, a * u));
            }
            let base = end - dir * 15f32.min(tip - tail);
            for sign in [-1., 1.] {
                let barb = base + dir.perp() * sign * (5. + w * 0.44);
                draw_triangle(base, barb, end, tint(0xfffde9, a));
            }
            shine(end, w + 4., tint(0xffffff, a));
            self.elements(
                Trail {
                    start: start.lerp(end, 0.28),
                    end,
                    turn: 0.,
                },
                if self.area.rays > 1 { 4 } else { 9 },
            );
        }
    }
}

fn flight(dt: f32, speed: f32, length: f32) -> Option<(f32, f32)> {
    let tip = (dt * speed + 32.).min(length);
    // 近距离命中保留一段淡出的短轨迹，便于网络晚到两帧时辨认。
    let tail = ((dt - 0.13) * speed).max(0.);
    (tail < tip).then_some((tail, tip))
}
fn visible(view: Rect, p: Vec2, q: Vec2, pad: f32) -> bool {
    let lo = p.min(q) - Vec2::splat(pad);
    let hi = p.max(q) + Vec2::splat(pad);
    hi.x >= view.x && hi.y >= view.y && lo.x <= view.x + view.w && lo.y <= view.y + view.h
}

pub(super) fn draw(s: &Swing, o: Vec2, now: f32) {
    let dt = now - s.t;
    let life = if s.heavy { 0.48 } else { 0.32 };
    if !(0.0..life).contains(&dt) {
        return;
    }
    let area = skills::attack(s.weapon, s.heavy);
    let t = dt / life;
    let origin = o + s.from;
    let view = crate::viewport::bounds();
    if s.style != 3 && !visible(view, origin, origin, area.reach + 90.) {
        return;
    }
    let ink = match s.elements {
        _ if s.weapon == 364 => 0xb4ff56,
        _ if s.weapon == 365 => 0x82faff,
        _ if s.weapon == 360 => 0xff9657,
        _ if s.weapon == 361 => 0x45eac9,
        _ if s.weapon == 362 => 0xc07fff,
        _ if s.weapon == 363 => 0xffdd7e,
        [_, _, 1..=255] => 0xff783d,
        [_, 1..=255, _] => 0x69eeff,
        [1..=255, _, _] => 0xd3a4ff,
        _ if s.procs[1] > 0 => 0xff6889,
        _ if s.heavy => {
            [0xffb260, 0xd4e8ff, 0x66f1c2, 0xff839d, 0xddadff][crate::gear::level(s.weapon) - 1]
        }
        _ => match s.style {
            0 => 0x76fff1,
            1 => 0x91eaff,
            2 => 0xffb760,
            3 => 0x74daff,
            _ => 0xffedbc,
        },
    };
    let fx = Fx {
        swing: s,
        area,
        t,
        fade: 1. - t * t,
        ink,
    };
    let dir = area.ray(s.dir, area.rays / 2);
    match area.shape {
        Shape::Arc | Shape::Circle => fx.sweep(origin, dir),
        Shape::Line if s.style != 3 => fx.thrust(origin, dir),
        Shape::Line | Shape::Fan => fx.arrows(origin - LIFT, dt, view),
    }
    if let Some(at) = s.impact
        && visible(view, origin, o + at, 130.)
    {
        fx.impact(origin, o + at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clipped_arrows_keep_independent_trails() {
        let speed = 4250.;
        assert_eq!(flight(0.05, speed, 0.), None);
        assert_eq!(flight(0.05, speed, 22.), Some((0., 22.)));
        assert_eq!(flight(0.17, speed, 22.), None);
        assert!(flight(0.17, speed, 900.).is_some());
        let view = Rect::new(0., 0., 1280., 720.);
        assert!(visible(view, vec2(-30., 100.), vec2(1320., 100.), 0.));
        assert!(!visible(view, vec2(0., -150.), vec2(200., -180.), 50.));
    }
    #[test]
    fn arc_trail_follows_skill_edges_and_center() {
        for weapon in (222..=241).chain(360..=365) {
            for heavy in [true, false] {
                let area = skills::attack(weapon, heavy);
                if !matches!(area.shape, Shape::Arc | Shape::Circle) {
                    continue;
                }
                let dir = Vec2::from_angle(1.91);
                let rim = Trail::rim(Vec2::ZERO, dir, area);
                assert!(rim.at(0.5).distance(dir * area.reach) < 0.001);
                for i in 0..=20 {
                    let p = rim.at(i as f32 / 20.);
                    assert!(area.hit(dir, p * 0.999));
                    assert!(!area.hit(dir, p * 1.001));
                }
            }
        }
    }
}
