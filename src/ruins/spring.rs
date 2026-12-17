//! 每座遗迹一座泉，位置取自静态守卫出生表，击杀或读档不会移动它。
use super::{Interior, slot};
use crate::{save::Island, ui::Ui};
use macroquad::prelude::*;
// 两块铭牌与泉心的点击范围分离；坐标相对泉心，房主和客户端共用。
fn plaque(s: Vec2, water: bool) -> Rect {
    Rect::new(s.x + if water { 4. } else { -148. }, s.y - 117., 144., 34.)
}

#[test]
fn private_spring_survives_save_and_resets() {
    use crate::{ruins, save::Hero};
    let mut d = Island::default();
    let gate = d
        .world
        .isles
        .iter()
        .find_map(|i| ruins::enter(&d.world, i.p, i.p))
        .unwrap();
    let r = ruins::at(&d.world, gate).unwrap();
    let s = r.spring();
    let water = plaque(s, true).center();
    let heal = plaque(s, false).center();
    d.player = gate;
    assert!(r.drink(&mut d, water).is_none());
    assert!(r.drink(&mut d, s).is_none());
    d.player = s;
    r.drink(&mut d, s).unwrap();
    assert!(!r.spent(&d));
    d.stats.hp = 42.;
    r.drink(&mut d, s).unwrap();
    assert_eq!(d.stats.hp, 77.);
    d.others.push(Hero {
        player: s,
        ..Default::default()
    });
    d.swap_hero(1);
    assert!(!r.spent(&d));
    d.stats.hp = 93.;
    d.stats.thirst = 100.;
    r.drink(&mut d, water).unwrap();
    assert!(!r.spent(&d));
    d.stats.thirst = 12.;
    r.drink(&mut d, water).unwrap();
    r.drink(&mut d, heal).unwrap();
    assert_eq!((d.stats.thirst, d.stats.hp), (100., 93.));
    d.swap_hero(1);
    let mut copy: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
    r.drink(&mut copy, s).unwrap();
    assert_eq!(copy.stats.hp, 77.);
    ruins::renew(&mut copy, ruins::region(s).unwrap());
    // 重置会把全队送回新入口并重排房间；不能再用上一轮的泉位。
    let r = ruins::at(&copy.world, copy.player).unwrap();
    assert!(!r.spent(&copy));
    assert_eq!(copy.player, r.gate());
    copy.swap_hero(1);
    assert!(!r.spent(&copy));
    assert_eq!(copy.player, r.gate());
    copy.player = r.spring();
    let heal = plaque(copy.player, false).center();
    let water = plaque(copy.player, true).center();
    r.drink(&mut copy, heal).unwrap();
    assert_eq!(copy.stats.hp, 100.);
    copy.stats.thirst = 18.;
    r.drink(&mut copy, water).unwrap();
    assert_eq!(copy.stats.thirst, 18.);
}
impl Interior {
    pub fn spring(&self) -> Vec2 {
        // 选离入口最远的普通守卫房，避开首领。所有房间中心偏右一格都可站立。
        let g = self
            .plan
            .guards
            .iter()
            .filter(|g| g.rank < 2)
            .max_by_key(|g| g.p.distance_squared(self.plan.start) as u32)
            .unwrap();
        self.offset + g.p + vec2(78., 0.)
    }
    pub(super) fn spent(&self, d: &Island) -> bool {
        d.springs & (1 << slot(&self.isle)) != 0
    }
    pub fn drink(&self, d: &mut Island, p: Vec2) -> Option<&'static str> {
        let s = self.spring();
        let water = plaque(s, true).contains(p);
        if (!water && !plaque(s, false).contains(p) && (s - vec2(0., 24.)).distance(p) > 45.)
            || d.player.distance(s) > 106.
            || !self.clear(d.player, s)
        {
            return None;
        }
        let msg = if self.spent(d) {
            ["本轮已使用", "Already used this run"]
        } else if water {
            if d.stats.thirst >= 100. {
                ["水分已满 · 泉水已保留", "Water full · spring reserved"]
            } else {
                d.stats.thirst = 100.;
                d.springs |= 1 << slot(&self.isle);
                ["水分已补满 · 本轮泉水已用", "Water refilled · spring used"]
            }
        } else if d.stats.hp >= 100. {
            ["生命已满 · 泉水已保留", "Full health · spring reserved"]
        } else {
            d.stats.hp = (d.stats.hp + 35.).min(100.);
            d.springs |= 1 << slot(&self.isle);
            ["泉水恢复了生命", "Spring restored health"]
        };
        Some(msg[d.en as usize])
    }
    pub fn draw_spring(&self, d: &Island, o: Vec2, u: &Ui, t: f32) {
        let s = self.spring();
        let p = s + o;
        if !crate::viewport::expanded(Rect::new(-160., -60., 1600., 920.)).contains(p) {
            return;
        }
        let used = self.spent(d);
        let c = Color::from_hex;
        let mint = if used { c(0x698289) } else { c(0x65ffce) };
        draw_ellipse(p.x, p.y, 51., 21., 0., Color::new(0., 0., 0., 0.42));
        for (y, w, h, k) in [
            (0., 44., 17., 0x1b303e),
            (-6., 43., 17., 0x597180),
            (-12., 40., 16., 0xa2b6af),
            (-13., 33., 12., 0x143744),
        ] {
            draw_ellipse(p.x, p.y + y, w, h, 0., c(k));
        }
        for j in 0..10 {
            let a = j as f32 * 0.628;
            draw_line(
                p.x + 33. * a.cos(),
                p.y - 12. + 12. * a.sin(),
                p.x + 40. * a.cos(),
                p.y - 12. + 16. * a.sin(),
                2.,
                c(0x465966),
            );
        }
        if !used {
            draw_ellipse(p.x, p.y - 12., 31., 10., 0., c(0x149e9a));
            for j in 0..3 {
                let k = (t * 0.65 + j as f32 / 3.).fract();
                draw_ellipse_lines(
                    p.x,
                    p.y - 13.,
                    29. * k,
                    10. * k,
                    0.,
                    1.5,
                    Color::new(0.6, 1., 0.93, 1. - k),
                );
            }
            for j in 0..12 {
                let a = j as f32 * 2.4;
                let k = (t * 0.45 + a).fract();
                draw_circle(
                    p.x + 30. * (a + k).cos(),
                    p.y - 14. - 60. * k,
                    2. * (1. - k),
                    mint,
                );
            }
        }
        let q = p - vec2(0., 45. + if used { 0. } else { 4. * (t * 3.).sin() });
        for (r, col) in [(20., c(0x142838)), (17., mint), (14., c(0x12505b))] {
            draw_poly(q.x, q.y, 4, r, 0., col);
        }
        draw_rectangle(q.x - 8., q.y - 2., 16., 4., mint);
        draw_rectangle(q.x - 2., q.y - 8., 4., 16., mint);
        if s.distance(d.player) <= 106. && self.clear(d.player, s) {
            u.boxy(Rect::new(p.x - 150., p.y - 146., 300., 28.), 0x132334);
            u.text(
                if used {
                    u.tr("疗愈泉 · 本轮已使用", "Spring · already used")
                } else {
                    u.gesture("右键二选一 · 每人每轮一次", "Right-click one · once per hero", "长按二选一 · 每人每轮一次", "Hold one · once per hero")
                },
                p - vec2(0., 132.),
                16,
                0xffda85,
                290.,
            );
            if used {
                return;
            }
            for water in [false, true] {
                let r = plaque(p, water);
                let full = if water { d.stats.thirst } else { d.stats.hp } >= 100.;
                let label = match (water, full) {
                    (true, true) => u.tr("水分已满", "Water full"),
                    (true, false) => u.tr("补满水分", "Refill water"),
                    (false, true) => u.tr("生命已满", "HP full"),
                    (false, false) => u.tr("生命 +35", "HP +35"),
                };
                u.boxy(
                    r,
                    if !full && r.contains(u.cursor) {
                        0x315669
                    } else {
                        0x132334
                    },
                );
                let ink = if full {
                    0x899da5
                } else if water {
                    0x84dfff
                } else {
                    0x84ffda
                };
                let a = r.center() - vec2(54., 0.);
                if water {
                    draw_circle(a.x, a.y + 3., 6., c(ink));
                    draw_triangle(
                        a - vec2(5.5, 0.),
                        a + vec2(5.5, 0.),
                        a - vec2(0., 10.),
                        c(ink),
                    );
                } else {
                    draw_rectangle(a.x - 7., a.y - 2., 14., 4., c(ink));
                    draw_rectangle(a.x - 2., a.y - 7., 4., 14., c(ink));
                }
                u.text(label, r.center() + vec2(10., 0.), 16, ink, 108.);
            }
        }
    }
}
