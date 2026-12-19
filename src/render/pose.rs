//! 角色步帧、掌心和手持物共用同一时钟与贴图坐标。四个角色的手掌布局一致。
use crate::{
    combat, gear,
    save::Island,
    ui::{self, Ui},
};
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_4, PI};

#[derive(Clone, Copy)]
pub(crate) struct Pose {
    pub character: usize,
    pub face: usize,
    pub moving: bool,
    pub weapon: Option<usize>,
}

struct Step {
    frame: usize,
    hand: Vec2,
    sway: f32,
}

fn step(face: usize, moving: bool, t: f32) -> Step {
    let phase = if moving { t * 9. } else { 0. };
    let frame = if moving { 1 + (phase as usize % 2) } else { 0 };
    // directions.png 中每格 32×40，脚底 (16,38)。侧面只跟随近臂，不能在两只手之间跳换。
    let (x, y) = match face {
        1 => [(17., 28.), (22., 29.), (12., 29.)][frame],
        2 => [(15., 28.), (10., 29.), (20., 29.)][frame],
        _ => [(23., 28.), (23., 27.), (22., 29.)][frame],
    };
    Step {
        frame,
        hand: (vec2(x, y) - vec2(16., 38.)) * 2.,
        // 在每帧中点达到最大偏转，收步时不残留抖动。
        sway: ((phase % 2.) * PI).sin(),
    }
}

/// 96×96 图标坐标。relics.py 的弓把中心是 xy(14,0)，其余三类握在柄缠带 xy(-34,0)。
fn grip(id: usize) -> Vec2 {
    match id {
        30..=39 | 64..=66 | 284 => vec2(27., 72.),
        // 鱼尾和空心饰品的透明区域不同，改为托住鱼腹或戒圈下缘。
        102..=221 => vec2(36., 58.),
        28 => vec2(29., 65.),
        360 => vec2(21., 75.),
        363 => vec2(29., 67.),
        361 | 362 | 364 | 365 => vec2(27., 69.),
        _ if combat::style(id) == 3 => vec2(58.5, 38.5),
        _ if gear::weapon(id) => vec2(24.5, 72.5),
        _ => vec2(33., 62.),
    }
}

/// 先在贴图坐标内镜像握点，再映射到屏幕；旋转轴始终是同一个掌心。
fn origin(hand: Vec2, id: usize, left: bool, size: f32) -> Vec2 {
    let mut handle = grip(id);
    if left {
        handle.x = 96. - handle.x;
    }
    hand - handle * (size / 96.)
}

impl Pose {
    pub(crate) fn draw(
        self,
        walk: &Texture2D,
        icons: &Texture2D,
        p: Vec2,
        t: f32,
        tint: Color,
        action: (&Island, usize),
    ) {
        let (d, seat) = action;
        let snap = self
            .weapon
            .filter(|&id| gear::weapon(id) || gear::axe(id))
            .and_then(|id| {
                d.wild
                    .swings
                    .iter()
                    .rev()
                    .find(|s| s.seat == seat && s.style == combat::style(id))
            })
            .map_or(0., |s| {
                let life = if s.heavy { 0.32 } else { 0.21 };
                (((d.time - s.t) / life).clamp(0., 1.).sqrt() * PI).sin()
            });
        self.paint(walk, icons, p, t, tint, (snap, 0.));
    }

    pub(super) fn paint(
        self,
        walk: &Texture2D,
        icons: &Texture2D,
        p: Vec2,
        t: f32,
        tint: Color,
        motion: (f32, f32),
    ) {
        let (snap, lift) = motion;
        let step = step(self.face, self.moving, t);
        let row = (self.character * 4 + self.face) as f32 * 40.;
        draw_texture_ex(
            walk,
            p.x - 32.,
            p.y - 76.,
            tint,
            DrawTextureParams {
                source: Some(Rect::new(step.frame as f32 * 32., row, 32., 40.)),
                dest_size: Some(vec2(64., 80.)),
                ..Default::default()
            },
        );
        let Some(id) = self.weapon.filter(|&id| id < crate::items::LIMIT) else {
            return;
        };
        // 采集工具和鱼竿共用斜柄握点；战斗风格依旧仅由武器决定。
        let style = if matches!(id, 30..=39 | 64..=66 | 284) {
            5
        } else {
            combat::style(id)
        };
        let side = if self.face == 1 { -1. } else { 1. };
        let profile = matches!(self.face, 1 | 2);
        let (size, base, arc) = match style {
            _ if id == 360 => (56., -0.28, 2.12),
            _ if matches!(id, 361 | 365) => (62., 0.27, 0.40),
            _ if matches!(id, 362 | 364) => (58., -0.42, 2.45),
            _ if id == 363 => (48., FRAC_PI_4, -0.24),
            0 => (46., 0.1, 1.5),
            1 => (50., 0.32, 0.54),
            2 => (46., 0.08, 1.8),
            // 正背面斜放，避免弓梢横跨脸部；侧面弓身保持竖直。
            4 => (33., 0., 0.),
            5 => (48., 0.16, 1.55),
            _ => (
                46.,
                if profile { FRAC_PI_4 } else { FRAC_PI_4 - 0.60 },
                0.16,
            ),
        };
        let carry = if profile && !matches!(style, 3 | 4) {
            base + 0.36
        } else {
            base
        };
        let angle = side * (carry + step.sway * 0.27 * (1. - snap) + arc * snap);
        let hand = if lift > 0. && crate::food::eat_seconds(id).is_some() {
            p + step.hand.lerp(vec2(side * if profile { 12. } else { 3. }, -39.), lift)
        } else {
            p + step.hand
        };
        let pos = origin(hand, id, side < 0., size);
        draw_texture_ex(
            icons,
            pos.x,
            pos.y,
            tint,
            DrawTextureParams {
                source: Some(ui::source(id)),
                dest_size: Some(Vec2::splat(size)),
                flip_x: side < 0.,
                pivot: Some(hand),
                rotation: angle,
                ..Default::default()
            },
        );
        // 将角色自己的手指压回握把前部；从正面静止帧取色，背向时不把长发贴到指尖。
        draw_texture_ex(
            walk,
            hand.x - 4.,
            hand.y - 2.,
            tint,
            DrawTextureParams {
                source: Some(Rect::new(21., self.character as f32 * 160. + 27., 4., 3.)),
                dest_size: Some(vec2(8., 6.)),
                flip_x: side < 0.,
                ..Default::default()
            },
        );
    }
}

#[test]
fn atlas_anchors_follow_the_visible_hand() {
    let img = ::image::load_from_memory(include_bytes!("../../assets/directions.png"))
        .unwrap()
        .to_rgba8();
    for face in 0..4 {
        let rest = step(face, false, 123.);
        let a = step(face, true, 0.5 / 9.);
        let b = step(face, true, 1.5 / 9.);
        assert_eq!([rest.frame, a.frame, b.frame], [0, 1, 2]);
        assert_eq!(rest.sway, 0.);
        assert!(a.hand.distance(b.hand) >= 4. && a.sway > 0.99 && b.sway < -0.99);
        for s in [rest, a, b] {
            let pos = s.hand / 2. + vec2(16., 38.);
            for model in 0..4 {
                let x = pos.x as u32 + (s.frame * 32) as u32;
                let y = pos.y as u32 + ((model * 4 + face) * 40) as u32;
                // 金发角色背面的辫子遮住了一帧右手，握点仍需在人物轮廓内。
                let c = img.get_pixel(x - 1, y);
                assert_eq!(c[3], 255);
                if !(model == 2 && face == 3 && s.frame == 1) {
                    assert!(
                        c[0] == 255 && c[1] >= 190,
                        "{model}/{face}/{}: {c:?}",
                        s.frame
                    );
                }
            }
        }
    }
}

#[test]
fn tools_and_dishes_touch_the_palm() {
    let sheets: &[(&[u8], &[usize])] = &[
        (
            include_bytes!("../../assets/gathering.png"),
            &[30, 31, 32, 34, 35, 36, 37, 38, 39],
        ),
        (include_bytes!("../../assets/rods.png"), &[33, 64, 65, 66]),
        (
            include_bytes!("../../assets/kitchen.png"),
            &(292..=318).collect::<Vec<_>>(),
        ),
        (
            include_bytes!("../../assets/orchard.png"),
            &(319..=366).collect::<Vec<_>>(),
        ),
    ];
    for &(bytes, ids) in sheets {
        let img = ::image::load_from_memory(bytes).unwrap().into_rgba8();
        let cols = img.width() / 96;
        for (i, &id) in ids.iter().enumerate() {
            let anchor = grip(id);
            let x = i as u32 % cols * 96 + anchor.x as u32;
            let y = i as u32 / cols * 96 + anchor.y as u32;
            assert!(img.get_pixel(x, y)[3] > 180, "{id}");
        }
    }
}

#[test]
fn all_weapon_tiles_grip_at_the_palm_after_mirroring() {
    let img = ::image::load_from_memory(super::RELICS).unwrap().to_rgba8();
    for id in 222..=241 {
        let style = combat::style(id);
        let anchor = grip(id);
        let x = style as u32 * 96 + anchor.x as u32;
        let y = ((id - 222) / 4) as u32 * 96 + anchor.y as u32;
        assert_eq!(img.get_pixel(x, y)[3], 255);
        if style == 3 {
            assert_eq!(anchor, vec2(58.5, 38.5));
        }
        for face in 0..4 {
            for phase in [0., 0.5, 1.5] {
                let hand = step(face, phase > 0., phase / 9.).hand;
                let pos = origin(hand, id, face == 1, 50.);
                let mut uv = (hand - pos) * (96. / 50.);
                if face == 1 {
                    uv.x = 96. - uv.x;
                }
                assert!(uv.distance(anchor) < 0.001);
            }
        }
    }
}

/// 与实机共用绘制路径。每组三列为站立、前后两步，底行为非弓武器对照。
pub(crate) fn preview(art: &super::Art, u: &Ui) {
    clear_background(Color::from_hex(0x0d3043));
    for face in 0..4 {
        let left = 12. + face as f32 * 315.;
        u.text(
            ["向下", "向左", "向右", "向上"][face],
            vec2(left + 153., 33.),
            24,
            ui::GOLD,
            270.,
        );
        for row in 0..6 {
            let y = 58. + row as f32 * 108.;
            u.boxy(
                Rect::new(left, y, 310., 104.),
                if row == 5 { 0x28626a } else { 0x1d4e5b },
            );
            for f in 0..3 {
                let p = vec2(left + 49. + f as f32 * 103., y + 87.);
                let id = if row == 5 { 222 + face } else { 225 + row * 4 };
                let pose = Pose {
                    character: (row + face) % 4,
                    face,
                    moving: f != 0,
                    weapon: Some(id),
                };
                draw_ellipse(p.x, p.y, 20., 6., 0., Color::new(0., 0., 0., 0.2));
                pose.paint(&art.walk, &art.icons, p, (f as f32 - 0.5) / 9., WHITE, (0., 0.));
            }
        }
    }
}
