//! 不额外存储生长进度：共享资源的剩余冷却即所有玩家的果丛时钟。
use super::*;
use crate::{biome::Biome, world};
pub(super) const SHEET: &[u8] = include_bytes!("../../assets/season_berries.png");
fn stage(left: f32) -> usize {
    if left <= 0. {
        2
    } else if left <= world::respawn(2) * 0.3 {
        1
    } else {
        0
    }
}
fn source(b: Biome, left: f32) -> Rect {
    sprite_rect(b, stage(left))
}
fn sprite_rect(b: Biome, row: usize) -> Rect {
    let col = match b {
        Biome::Meadow => 0,
        Biome::Dune => 1,
        Biome::Mangrove => 2,
        Biome::Caldera => 3,
        Biome::Cedar => 4,
        Biome::Snow => 5,
        Biome::Grove => 6,
    };
    Rect::new(64. * col as f32, 64. * row as f32, 64., 64.)
}
/// 栽培果丛使用农田的阶段时钟和四分格占地，野生果丛仍按资源时钟绘制。
pub(super) fn plant(tex: &Texture2D, b: Biome, p: Vec2, row: usize, tint: Color) {
    let size = crate::settlement::CELL;
    draw_texture_ex(
        tex,
        p.x - size * 0.5,
        p.y - size + 6.,
        tint,
        DrawTextureParams {
            source: Some(sprite_rect(b, row)),
            dest_size: Some(Vec2::splat(size)),
            ..Default::default()
        },
    );
}
pub(super) fn draw(tex: &Texture2D, b: Biome, p: Vec2, left: f32, tint: Color) {
    draw_texture_ex(
        tex,
        p.x - 32.,
        p.y - 59.,
        tint,
        DrawTextureParams {
            source: Some(source(b, left)),
            dest_size: Some(Vec2::splat(64.)),
            ..Default::default()
        },
    );
}
pub(super) fn hover(g: &Game, u: &Ui) {
    let d = &g.data;
    let at = u.cursor - g.origin() + vec2(0., 24.);
    let planted = at - vec2(0., 10.);
    let (pos, row, left, near) = if let Some(site) =
        d.world.built.iter().find(|s| {
            s.id == crate::settlement::BERRIES && (s.p - planted).abs().max_element() < 20.
        }) {
        (
            site.p,
            site.stage(d.time),
            site.remaining(d.time).unwrap_or_default(),
            site.p.distance(d.player) < 76.,
        )
    } else if let Some(n) = d
        .world
        .nodes
        .iter()
        .filter(|n| n.kind == 2 && n.p.distance_squared(at) < 29. * 29.)
        .min_by_key(|n| n.p.distance_squared(at) as i32)
    {
        (
            n.p,
            stage(n.cooldown),
            n.cooldown,
            n.p.distance(d.player) <= 70.,
        )
    } else {
        return;
    };
    let key = if crate::ui::touch_hints() { u.tr("「拾取」", "Gather") } else { d.settings.keys.label(crate::input::Bind::Action) };
    let s = left.ceil() as u32;
    let msg = match (row, d.en, near) {
        (0, false, _) => format!("浆果丛 · 再生中 {s} 秒"),
        (0, true, _) => format!("Berries · Regrowing {s}s"),
        (1, false, _) => format!("浆果丛 · 花期剩余 {s} 秒"),
        (1, true, _) => format!("Berries · Flowering {s}s"),
        (_, false, true) => format!("[{key}] 采摘浆果"),
        (_, true, true) => format!("[{key}] Pick berries"),
        (_, false, false) => format!("浆果 · 靠近后按 {key} 采摘"),
        (_, true, false) => format!("Move closer · [{key}] Pick berries"),
    };
    let pos = pos + g.origin();
    let p = vec2(
        pos.x.clamp(130., 1150.),
        if pos.y < 151. {
            pos.y + 24.
        } else {
            pos.y - 76.
        },
    );
    u.boxy(Rect::new(p.x - 91., p.y - 12., 182., 24.), ui::INK);
    u.text(&msg, p, 13, if s == 0 { 0xffda77 } else { ui::PAPER }, 170.);
}
#[test]
fn berry_cycle_and_sprites() {
    let img = ::image::load_from_memory(SHEET).unwrap().to_rgba8();
    assert_eq!(img.dimensions(), (448, 192));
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
        for (row, left) in [world::respawn(2), 0.01, 0.].into_iter().enumerate() {
            let r = source(b, left);
            assert_eq!(row, stage(left));
            let crop = ::image::imageops::crop_imm(&img, r.x as u32, r.y as u32, 64, 64).to_image();
            assert!(
                crop.enumerate_pixels()
                    .all(|(x, y, p)| p[3] == 0 || ((1..63).contains(&x) && (1..63).contains(&y)))
            );
            assert!(seen.insert(crop.into_raw()));
        }
    }
}
