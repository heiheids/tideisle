//! 绘制和命中共享同一个布局。锚定扩展视口边缘，空出中间的快捷栏和右下技能说明。
use super::*;
use crate::ui::{GOLD, INK, MINT, PAPER};
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Key {
    Stick,
    Attack,
    Heavy,
    Gather,
    Tide,
    Pulse,
    Eat,
    Guide,
    Map,
    More,
    Place,
    Boost,
    Sample,
    Save,
    Help,
    Reel,
    Back,
}
use Key::*;
impl Key {
    fn label(self, u: &Ui) -> &'static str {
        let (zh, en) = match self {
            Stick => ("移动", "Move"),
            Attack => ("普攻", "Attack"),
            Heavy => ("重击", "Heavy"),
            Gather => ("拾取", "Gather"),
            Tide => ("潮步", "Tide"),
            Pulse => ("震潮", "Pulse"),
            Eat => ("进食", "Eat"),
            Guide => ("图鉴", "Guide"),
            Map => ("海图", "Map"),
            More => ("更多", "More"),
            Place => ("放置", "Place"),
            Boost => ("强化", "Boost"),
            Sample => ("取样", "Copy"),
            Save => ("保存", "Save"),
            Help => ("帮助", "Help"),
            Reel => ("收线", "Reel"),
            Back => ("取消", "Cancel"),
        };
        u.tr(zh, en)
    }
}

pub(super) fn stick(b: Rect) -> Vec2 {
    vec2(b.x + 148., b.bottom() - 210.)
}

impl Pad {
    fn buttons(&self, screen: Screen, b: Rect, mut add: impl FnMut(Key, Vec2, f32)) {
        let mut button = |k, x, y, r| add(k, vec2(b.right() - x, b.bottom() - y), r);
        match screen {
            Screen::Play { fishing: true } => {
                button(Reel, 116., 191., 63.);
                button(Back, 245., 174., 41.);
            }
            Screen::Play { fishing: false } => {
                button(Attack, 109., 186., 55.);
                button(Heavy, 208., 263., 44.);
                button(Gather, 76., 304., 43.);
                button(Tide, 230., 146., 38.);
                button(Pulse, 312., 220., 38.);
                button(Eat, 307., 325., 37.);
                button(Guide, 66., 413., 36.);
                button(More, 160., 384., 36.);
                if self.more {
                    for (i, key) in [Map, Help, Save, Sample, Boost, Place]
                        .into_iter()
                        .enumerate()
                    {
                        button(
                            key,
                            64. + (i % 3) as f32 * 91.,
                            604. - (i / 3) as f32 * 88.,
                            35.,
                        );
                    }
                }
            }
            Screen::Bag(Mode::Bag | Mode::Bench | Mode::Furnace(_) | Mode::Chest(_)) => {
                add(Sample, vec2(76., 664.), 26.)
            }
            _ => (),
        }
    }
    pub(super) fn hit(&self, screen: Screen, b: Rect, p: Vec2) -> Option<Key> {
        if matches!(screen, Screen::Play { fishing: false }) && p.distance(stick(b)) <= 106. {
            return Some(Stick);
        }
        let mut hit = None;
        self.buttons(screen, b, |key, center, r| {
            if center.distance(p) <= r + 5. {
                hit = Some(key)
            }
        });
        hit
    }
    fn active(&self, key: Key) -> bool {
        match key {
            More => self.more,
            Place => self.place,
            Boost => self.boost,
            Sample => self.sample,
            _ => self.down(key),
        }
    }
    pub fn draw(&self, u: &Ui, screen: Screen) {
        let b = crate::viewport::bounds();
        if matches!(screen, Screen::Play { fishing: false }) {
            let center = stick(b);
            disc(center, 94., INK, 0.40);
            rim(center, 94., MINT, 0.60);
            for i in 0..4 {
                let dir = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_2);
                let tip = center + dir * 85.;
                let base = tip - dir * 11.;
                draw_triangle(
                    tip,
                    base + dir.perp() * 8.,
                    base - dir.perp() * 8.,
                    tint(PAPER, 0.73),
                );
            }
            let offset = self
                .keys
                .iter()
                .find(|f| f.key == Stick)
                .map_or(Vec2::ZERO, |f| (f.pos - center).clamp_length_max(54.));
            disc(center + offset, 36., MINT, 0.80);
            rim(center + offset, 36., PAPER, 0.90);
            u.text(Stick.label(u), center + offset, 18, INK, 61.);
            if (self.down(Attack) || self.down(Heavy)) && self.aim != Vec2::ZERO {
                let target = vec2(640., 375.) + self.aim * 180.;
                rim(target, 13., GOLD, 0.92);
                disc(target, 3., PAPER, 1.);
            }
        }
        self.buttons(screen, b, |key, p, r| {
            let on = self.active(key);
            let accent = if matches!(key, Attack | Heavy | Reel | Sample) {
                GOLD
            } else {
                MINT
            };
            disc(p + vec2(0., 3.), r + 2., 0x061c28, 0.42);
            disc(
                p,
                r,
                if on { accent } else { INK },
                if on { 0.95 } else { 0.76 },
            );
            rim(p, r, accent, if on { 1. } else { 0.8 });
            if r >= 42. {
                rim(p, r - 5., PAPER, 0.24);
            }
            let label = if key == More && !self.more && (self.sample || self.place || self.boost) {
                if self.sample {
                    Sample
                } else if self.place {
                    Place
                } else {
                    Boost
                }
            } else {
                key
            };
            u.text(
                label.label(u),
                p,
                if r >= 42. { 22 } else { 18 },
                if on {
                    INK
                } else if key != label {
                    GOLD
                } else {
                    PAPER
                },
                r * 1.73,
            );
        });
        if let Some((p, t)) = self.gesture.as_ref().and_then(|g| g.progress(self.now))
            && t > 0.18
        {
            let center = p - vec2(0., 49.);
            disc(center, 18., INK, 0.82);
            for i in 0..12 {
                let dir = Vec2::from_angle(
                    i as f32 * std::f32::consts::TAU / 12. - std::f32::consts::FRAC_PI_2,
                );
                disc(
                    center + dir * 12.,
                    2.4,
                    if (i as f32) < t * 12. { GOLD } else { 0x427380 },
                    1.,
                );
            }
        }
    }
}
fn tint(rgb: u32, alpha: f32) -> Color {
    Color {
        a: alpha,
        ..Color::from_hex(rgb)
    }
}
fn disc(p: Vec2, r: f32, rgb: u32, alpha: f32) {
    draw_circle(p.x, p.y, r, tint(rgb, alpha));
}
fn rim(p: Vec2, r: f32, rgb: u32, alpha: f32) {
    draw_circle_lines(p.x, p.y, r, 2.5, tint(rgb, alpha));
}
