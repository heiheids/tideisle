//! 共用的武器命中形状与战斗反馈。房主只发瞬时命中事件，客户端按时间重建粒子，不消耗玩法随机数。
mod impact;
mod shatter;
mod strikes;
use crate::{gear, ui::Ui};
pub(crate) use impact::blast;
/// 手册与命中结算共享词条公式，零阶表示未激活。
pub(crate) fn jumps(rank: u8) -> u8 {
    rank.div_ceil(2)
}
/// 从零开始计跳数。每阶提高首跳伤害，奇数阶增加跳数；满阶仍为 64/54/44%。
/// 用整数百分比作为手册和结算的共同来源，避免偶数阶只改变标签。
pub(crate) fn arc_percent(rank: u8, jump: u8) -> u8 {
    if jump >= jumps(rank) {
        return 0;
    }
    44 + 4 * rank - 10 * jump
}
pub(crate) fn chill(rank: u8) -> f32 {
    if rank == 0 {
        0.
    } else {
        0.32 + rank as f32 * 0.19
    }
}
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

pub fn style(id: usize) -> usize {
    match id {
        360 => 0,
        361 | 365 => 1,
        362 | 364 => 2,
        363 => 3,
        _ if gear::weapon(id) => (id - 222) % 4,
        _ => 4,
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Hit {
    pub t: f32,
    pub from: Vec2,
    pub at: Vec2,
    pub style: usize,
    pub elements: [u8; 3],
    pub damage: f32,
    pub interrupt: bool,
    pub arc: bool,
}
impl Hit {
    pub fn color(&self) -> Color {
        if self.interrupt {
            return Color::from_hex(0xffdf68);
        }
        if self.arc {
            return Color::from_hex(0xaa9aff);
        }
        if self.elements[2] > 0 {
            return Color::from_hex(0xff883b);
        }
        if self.elements[1] > 0 {
            return Color::from_hex(0x78edff);
        }
        if self.elements[0] > 0 {
            return Color::from_hex(0xb394ff);
        }
        if self.damage < 0. {
            return strikes::ink(self.style).unwrap_or_else(|| Color::from_hex(0xff6351));
        }
        Color::from_hex(0xffdc97)
    }
    pub fn draw(&self, o: Vec2, time: f32, u: &Ui) {
        let dt = time - self.t;
        let p = o + self.at - vec2(0., 28.);
        if !(0.0..0.55).contains(&dt)
            || !crate::viewport::expanded(Rect::new(-160., -160., 1600., 1040.)).contains(p)
        {
            return;
        }
        let a = o + self.from - vec2(0., 29.);
        let v = p - a;
        let mut col = self.color();
        let f = (dt * 3.4).min(1.);
        col.a = 1. - f;
        if f < 1. {
            // 渐淡的局部照明在夜色叠加后绘制，避免整屏闪白。
            for k in 0..7 {
                let mut halo = col;
                halo.a *= 0.072;
                draw_circle(p.x, p.y, 14. + k as f32 * 11., halo);
            }
            let line = |a: Vec2, b: Vec2, w: f32, c: Color| draw_line(a.x, a.y, b.x, b.y, w, c);
            let dir = v.normalize_or_zero();
            if self.bolt() {
                let mut last = a;
                for k in 1..=9 {
                    let b = a
                        + v * (k as f32 / 9.)
                        + dir.perp()
                            * if k == 9 {
                                0.
                            } else {
                                (k as f32 * 17.3 + (dt * 27.).floor()).sin() * 11.
                            };
                    line(last, b, 5., Color::new(0.47, 0.31, 1., col.a));
                    line(last, b, 2., Color::new(0.88, 0.97, 1., col.a));
                    last = b;
                }
            }
            // 玩家的整次范围和拖尾只由 Swing 绘制一次；Hit 只负责真实命中和跳链。
            if self.damage < 0. {
                strikes::draw(self.style, a, p, f, col);
            }
            for j in 0..if self.elements == [0; 3] { 14 } else { 6 } {
                let angle = j as f32 * 2.4;
                let radial = Vec2::from_angle(angle);
                let tip = p
                    + radial * (17. + (angle * 13.).sin() * 15. + 42. * f) * f.sqrt()
                    + vec2(0., 25. * f * f);
                let mut spark = col;
                if self.elements[1] > 0 && j % 2 == 0 {
                    spark = Color::new(0.49, 0.95, 1., 1. - f);
                }
                line(tip, tip + radial * (11. - 9. * f), 3., spark);
            }
        }
        self.burst(p, dt);
        if self.interrupt {
            shatter::draw(p, dt);
        }
        let msg = if self.interrupt {
            format!("{} {:.0}", u.tr("打断！", "Interrupt!"), self.damage)
        } else {
            format!("{:.0}", self.damage)
        };
        let q = p + vec2(19., -26. - dt * 64.);
        u.text(&msg, q + vec2(2., 2.), 22, 0x161828, 128.);
        u.text(
            &msg,
            q,
            22,
            if self.damage < 0. {
                0xff8871
            } else if self.interrupt {
                0xffdf68
            } else {
                0xfffbdf
            },
            128.,
        );
    }
}
