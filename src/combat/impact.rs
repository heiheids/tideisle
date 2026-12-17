//! 只读命中快照。主目标才产生爆破圈；溅射不伪装成雷链或二次爆炸。
use super::Hit;
use macroquad::prelude::*;
use std::f32::consts::TAU;

pub(crate) fn blast(rank: u8) -> f32 {
    if rank == 0 {
        0.
    } else {
        67. + 9. * rank as f32
    }
}
impl Hit {
    fn primary(&self) -> bool {
        self.damage > 0. && self.style < 4 && !self.arc
    }
    pub(super) fn bolt(&self) -> bool {
        self.arc || (self.primary() && self.elements[0] > 0)
    }
    pub(super) fn burst(&self, p: Vec2, dt: f32) {
        let [_, ice, fire] = self.elements;
        let t = (dt / 0.42).min(1.);
        if t >= 1. {
            return;
        }
        let alpha = 1. - t;
        let phase = self.at.x * 0.13 + self.at.y * 0.19;
        if fire > 0 && self.primary() {
            let radius = blast(fire) * (t * 1.65).min(1.).sqrt();
            draw_circle_lines(
                p.x,
                p.y,
                radius,
                6. * alpha,
                Color::new(1., 0.31, 0.07, alpha),
            );
            for i in 0..12 + fire.min(5) * 2 {
                let angle = i as f32 * 2.4 + phase;
                let v = Vec2::from_angle(angle);
                let q = p + v * radius * (0.83 + 0.16 * (angle * 4.).sin()) - Vec2::Y * 29. * t * t;
                let end = q + (v * 9. - Vec2::Y * (16. + 8. * angle.cos())) * alpha;
                draw_triangle(
                    q - Vec2::X * 5. * alpha,
                    q + Vec2::X * 5. * alpha,
                    end,
                    Color::new(1., 0.25, 0.03, alpha),
                );
                draw_line(q.x, q.y, end.x, end.y, 2., Color::new(1., 0.86, 0.3, alpha));
            }
        }
        if ice > 0 {
            let n = if self.primary() { 6 + ice.min(5) } else { 5 };
            for i in 0..n {
                let angle = TAU * i as f32 / n as f32 + phase;
                let v = Vec2::from_angle(angle);
                let q = p
                    + v * (13. + t.sqrt() * (27. + 9. * (angle * 3.).sin()))
                    + Vec2::Y * 22. * t * t;
                let side = v.perp() * 4. * alpha;
                let tip = q + v * (13. + ice.min(5) as f32 * 2.) * alpha;
                draw_triangle(q - side, tip, q + side, Color::new(0.19, 0.74, 1., alpha));
                draw_triangle(q, tip, q + side, Color::new(0.91, 1., 1., alpha));
            }
        }
        if self.interrupt {
            // 四瓣断环区别于完整的范围伤害圈。
            for k in 0..4 {
                let dir = Vec2::from_angle(k as f32 * TAU / 4. + 0.78);
                let q = p + dir * (22. + t.sqrt() * 44.);
                for s in [-1., 1.] {
                    let end = q + (dir.perp() * s * 15. - dir * 5.) * alpha;
                    draw_line(
                        q.x,
                        q.y,
                        end.x,
                        end.y,
                        4. * alpha,
                        Color::new(1., 0.86, 0.37, alpha),
                    );
                }
            }
        }
    }
}
#[test]
fn only_primary_and_real_chain_emit_lightning() {
    let mut hit = Hit {
        t: 0.,
        from: Vec2::ZERO,
        at: Vec2::X,
        style: 0,
        elements: [3, 3, 3],
        damage: 4.,
        interrupt: false,
        arc: false,
    };
    assert!(hit.bolt() && hit.primary());
    hit.style = 4;
    assert!(!hit.bolt() && !hit.primary());
    hit.arc = true;
    assert!(hit.bolt() && !hit.primary());
    assert_eq!([blast(0), blast(1), blast(5)], [0., 76., 112.]);
}
