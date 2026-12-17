//! 主岛和远岛共用树冠动画。树根固定，摇幅向树梢放大，房主时钟决定相位。
use super::*;
use crate::biome::{ALL, Biome};
pub(super) const SHEET: &[u8] = include_bytes!("../../assets/seasons.png");
fn style(b: Biome, k: usize, p: Vec2) -> Option<(Rect, f32)> {
    let col = ALL.iter().position(|&other| other == b)?;
    let x = p.x.round() as i32 as u32;
    let y = p.y.round() as i32 as u32;
    let h = x.wrapping_mul(0x9e3779b1) ^ y.wrapping_mul(0x85ebca77);
    let row = k * 2 + ((h >> 16) & 1) as usize;
    let scale = 1.27 + ((h >> 23) % 10) as f32 * 0.012;
    Some((
        Rect::new(96. * col as f32, 112. * row as f32, 96., 112.),
        scale,
    ))
}
pub(super) fn draw(
    atlas: &Art,
    d: &crate::save::Island,
    k: usize,
    p: Vec2,
    pos: Vec2,
    tint: Color,
) {
    // 果树移植后保持树形，不因栽到雪岛就长成针叶树。
    let tree = d.world.fruit_tree(p);
    let canopy = if let Some(t) = tree {
        let (biome, row) = match t.fruit {
            319 => (Biome::Mangrove, 0),
            320 => (Biome::Mangrove, 1),
            321 => (Biome::Dune, 1),
            322 => (Biome::Dune, 0),
            323 => (Biome::Grove, 1),
            _ => (Biome::Caldera, 0),
        };
        style(biome, row, p)
    } else {
        d.world.region(p).and_then(|i| style(i.biome, k, p))
    };
    let (tex, src, scale, root) = match canopy {
        Some((src, s)) => (&atlas.canopy, src, s, 106.),
        None => (
            &atlas.props,
            Rect::new(k as f32 * 64., 0., 64., 80.),
            1.95,
            77.,
        ),
    };
    let now = f64::from(d.time) + d.residual;
    let phase = d.world.shakes.iter().find(|s| s.p == p).map_or(1., |s| {
        ((now - s.at) / crate::world::SHAKE_INTERVAL).clamp(0., 1.) as f32
    });
    let angle = (phase * std::f32::consts::TAU * 3.).sin() * (1. - phase) * 0.098;
    draw_texture_ex(
        tex,
        pos.x - src.w * scale * 0.5,
        pos.y - root * scale,
        tint,
        DrawTextureParams {
            source: Some(src),
            dest_size: Some(vec2(src.w, src.h) * scale),
            pivot: Some(pos),
            rotation: angle,
            ..Default::default()
        },
    );
    // 成熟时挂上实际采收物的缩略图，果实和树冠共用透明度与树根锚点。
    if let Some(t) = tree.filter(|t| t.left == 0.) {
        let anchors: &[(f32, f32)] = if matches!(t.fruit, 321 | 322) {
            &[(-12., 61.), (8., 62.), (0., 51.)]
        } else {
            &[(-19., 58.), (15., 64.), (1., 78.), (4., 50.)]
        };
        for &(x, y) in anchors {
            let center = pos + Vec2::from_angle(angle).rotate(vec2(x, -y) * scale);
            let size = 18. * scale;
            draw_texture_ex(
                &atlas.icons,
                center.x - size * 0.5,
                center.y - size * 0.5,
                tint,
                DrawTextureParams {
                    source: Some(ui::source(t.fruit)),
                    dest_size: Some(Vec2::splat(size)),
                    rotation: angle,
                    ..Default::default()
                },
            );
        }
    }
    // 轻叶沿树冠两侧飘落，随树冠一起变透明，不挡住树后的角色。
    if phase < 1. {
        for (x, y) in [(-27., 85.), (19., 109.), (33., 76.), (-9., 98.)] {
            let spin = x + phase * 9.;
            draw_ellipse(
                pos.x + x + spin.sin() * 6.,
                pos.y - y + 55. * phase,
                3.6,
                1.6,
                spin.to_degrees(),
                Color::new(0.78, 0.9, 0.41, tint.a * (1. - phase)),
            );
        }
    }
}
#[test]
fn all_canopies_reachable_and_rooted() {
    let img = ::image::load_from_memory(SHEET).unwrap().to_rgba8();
    assert_eq!(img.dimensions(), (576, 448));
    let mut seen = std::collections::HashSet::new();
    for b in ALL {
        for k in 0..2 {
            for x in -8..8 {
                let (rect, s) = style(b, k, vec2(x as f32 * 73., -987.)).unwrap();
                assert!((1.26..1.39).contains(&s));
                let crop = ::image::imageops::crop_imm(&img, rect.x as u32, rect.y as u32, 96, 112)
                    .to_image();
                assert!(crop.get_pixel(48, 94)[3] > 0);
                seen.insert(crop.into_raw());
            }
        }
    }
    assert_eq!(seen.len(), 24);
}

pub(super) const RUBBER: &[u8] = include_bytes!("../../assets/rubber.png");
/// 与早期乔木同样将树根固定在场景坐标上，取胶只改变接胶杯，不切换树姿。
pub(super) fn rubber(tex: &Texture2D, p: Vec2, pos: Vec2, growth: f32, ready: bool, tint: Color) {
    let shape = (((p.x / 40.).round() as i32) ^ ((p.y / 40.).round() as i32)) & 1;
    let state = if growth < 1. {
        0
    } else if ready {
        2
    } else {
        1
    };
    let s = 1.22 * crate::industry::rubber_scale(growth);
    draw_ellipse(
        pos.x,
        pos.y,
        22. * s,
        5. * s,
        0.,
        Color::new(0.10, 0.14, 0.08, 0.27),
    );
    draw_texture_ex(
        tex,
        pos.x - 48. * s,
        pos.y - 106. * s,
        tint,
        DrawTextureParams {
            source: Some(Rect::new(
                shape as f32 * 96.,
                state as f32 * 112.,
                96.,
                112.,
            )),
            dest_size: Some(vec2(96., 112.) * s),
            ..Default::default()
        },
    );
}

#[test]
fn rubber_tap_state_preserves_canopy_and_roots() {
    let img = ::image::load_from_memory(RUBBER).unwrap().to_rgba8();
    assert_eq!(img.dimensions(), (192, 336));
    for x in [0, 96] {
        for row in [0, 112, 224] {
            assert_eq!(img.get_pixel(x + 48, row + 97)[3], 255);
        }
        let part = |row, h| ::image::imageops::crop_imm(&img, x, row, 96, h).to_image();
        assert_eq!(part(112, 70), part(224, 70));
        assert_ne!(part(112 + 82, 15), part(224 + 82, 15));
    }
}
