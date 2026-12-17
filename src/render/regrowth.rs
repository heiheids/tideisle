//! 仅显示仍在生长的树苗。旧图集的第零行保留但不再使用。
use super::*;
use crate::{biome::Biome, world};
pub(super) const SHEET: &[u8] = include_bytes!("../../assets/season_regrowth.png");
fn stage(left: f32) -> usize {
    if left > world::SAPLING_SECONDS * 0.5 {
        1
    } else {
        2
    }
}
fn source(b: Biome, row: usize) -> Rect {
    let col = match b {
        Biome::Meadow => 0,
        Biome::Dune => 1,
        Biome::Mangrove => 2,
        Biome::Caldera => 3,
        Biome::Cedar => 4,
        Biome::Snow => 5,
        Biome::Grove => 6,
    };
    Rect::new(64. * col as f32, 80. * row as f32, 64., 80.)
}
pub(super) fn draw(tex: &Texture2D, b: Biome, pos: Vec2, left: f32, tint: Color) {
    let row = stage(left);
    let scale = if row == 2 { 1.18 } else { 1.0 };
    let art_row = if row == 2 && matches!(b, Biome::Meadow | Biome::Snow | Biome::Grove) {
        3
    } else {
        row
    };
    draw_texture_ex(
        tex,
        pos.x - 32. * scale,
        pos.y - 76. * scale,
        if row == 2 { tint } else { WHITE },
        DrawTextureParams {
            source: Some(source(b, art_row)),
            dest_size: Some(vec2(64., 80.) * scale),
            ..Default::default()
        },
    );
}
/// 仅在光标覆住树苗时提供倒计时，不抢成熟资源的采集提示。
pub(super) fn hover(g: &Game, u: &Ui) -> bool {
    let cursor = u.cursor - g.origin();
    let Some(n) = g.data.world.nodes.iter().find(|n| {
        let v = n.p - cursor;
        let (w, h) = if stage(n.cooldown) == 1 {
            (18., 42.)
        } else {
            (30., 85.)
        };
        n.kind == 9 && v.x.abs() < w && (0. ..h).contains(&v.y)
    }) else {
        return false;
    };
    let label = if let Some(t) = g.data.world.fruit_tree(n.p) {
        crate::items::name(t.sapling(), u.en)
    } else {
        match (u.en, stage(n.cooldown)) {
            (true, 1) => "Sprout",
            (true, _) => "Young tree",
            (false, 1) => "嫩芽",
            (false, _) => "幼树",
        }
    };
    let s = n.cooldown.ceil() as u32;
    let msg = if u.en {
        format!("{label} · Mature in {}:{:02}", s / 60, s % 60)
    } else {
        format!("{label} · 距可砍伐 {}:{:02}", s / 60, s % 60)
    };
    let p = vec2(
        u.cursor.x.clamp(140., 1140.),
        u.cursor.y + if u.cursor.y < 132. { 46. } else { -40. },
    );
    u.boxy(Rect::new(p.x - 98., p.y - 12., 196., 24.), ui::INK);
    u.text(&msg, p, 13, ui::PAPER, 184.);
    true
}
#[test]
fn cycle_and_atlas() {
    assert_eq!(stage(world::SAPLING_SECONDS), 1);
    assert_eq!(stage(0.01), 2);
    let img = ::image::load_from_memory(SHEET).unwrap().to_rgba8();
    assert_eq!(img.dimensions(), (448, 320));
    let mut seen = std::collections::HashSet::new();
    for b in [
        Biome::Meadow,
        Biome::Dune,
        Biome::Mangrove,
        Biome::Caldera,
        Biome::Cedar,
        Biome::Snow,
        Biome::Grove,
    ] {
        for row in 0..if matches!(b, Biome::Meadow | Biome::Snow | Biome::Grove) {
            4
        } else {
            3
        } {
            let r = source(b, row);
            let crop = ::image::imageops::crop_imm(&img, r.x as u32, r.y as u32, 64, 80).to_image();
            assert!(
                crop.enumerate_pixels()
                    .all(|(x, y, p)| p[3] == 0 || ((1..63).contains(&x) && (1..79).contains(&y)))
            );
            assert!(seen.insert(crop.into_raw()));
        }
    }
}
