//! 矿脉只依赖世界坐标选形，不使用相机坐标、物件顺序或游戏随机数。
use super::*;
use crate::biome::Biome;
pub(super) const SHEET: &[u8] = include_bytes!("../../assets/season_outcrops.png");
pub(super) const STONES: &[u8] = include_bytes!("../../assets/stone_beds.png");
fn source(b: Biome, kind: usize, p: Vec2) -> Rect {
    let x = p.x.round() as i32 as u32;
    let y = p.y.round() as i32 as u32;
    let hash = x.wrapping_mul(0x9e3779b1) ^ y.wrapping_mul(0x85ebca77);
    let row = (hash ^ (hash >> 16)) % 3;
    // 七种岩石专用图集和旧矿床共用足点、朝向变化及像素比例。
    if (339..=345).contains(&kind) {
        return Rect::new((kind - 339) as f32 * 64., row as f32 * 80., 64., 80.);
    }
    // 只给矿脉切换气候外观，末列的旧群系石点不再使用。
    debug_assert!((10..=17).contains(&kind));
    let band = match b {
        Biome::Snow => 1,
        Biome::Grove => 2,
        _ => 0,
    };
    let col = kind - 10;
    Rect::new(col as f32 * 64., (row + band * 3) as f32 * 80., 64., 80.)
}
/// 旧雾杉林第 4 格是蓝色冰柱，只分配给真正掉落冰块的节点。
/// 335 为群系图集物理格，不是背包物品编号。
pub(super) fn iceberg(icons: &Texture2D, pos: Vec2, tint: Color) {
    let size = 89.;
    draw_texture_ex(
        icons,
        pos.x - size * 0.5,
        pos.y - size * 0.93,
        tint,
        DrawTextureParams {
            source: Some(ui::habitat_source(335)),
            dest_size: Some(Vec2::splat(size)),
            ..Default::default()
        },
    );
}
/// 粘土矿图标取自背包图集而不是旧矿床编号，地表轮廓与采集命中区一致。
pub(super) fn clay(icons: &Texture2D, pos: Vec2, tint: Color) {
    draw_texture_ex(
        icons,
        pos.x - 43.,
        pos.y - 55.,
        tint,
        DrawTextureParams {
            source: Some(ui::source(crate::items::CLAY_ORE)),
            dest_size: Some(vec2(86., 64.)),
            ..Default::default()
        },
    );
}

// 低矮矿床不沿用树冠的遮挡高度；只有接近角色时才逐渐淡出。
pub(super) fn tint(kind: usize, p: Vec2, player: Vec2) -> Color {
    let delta = p - player;
    let height = match kind {
        17 => 96.,
        16 => 84.,
        _ => 74.,
    };
    let fade =
        ((height - delta.y) / 18.).clamp(0., 1.) * ((54. - delta.x.abs()) / 16.).clamp(0., 1.);
    Color {
        a: if delta.y >= 0. { 1. - fade * 0.48 } else { 1. },
        ..WHITE
    }
}
#[test]
fn nearby_low_rocks_remain_visible() {
    assert_eq!(tint(15, vec2(-51., 99.), Vec2::ZERO).a, 1.);
    assert!(tint(17, vec2(0., 50.), Vec2::ZERO).a < 0.6);
}
pub(super) fn draw(tex: &Texture2D, b: Biome, kind: usize, p: Vec2, pos: Vec2, tint: Color) {
    let scale = 1.43;
    let origin = pos - vec2(32., 77.) * scale;
    draw_texture_ex(
        tex,
        origin.x,
        origin.y,
        tint,
        DrawTextureParams {
            source: Some(source(b, kind, p)),
            dest_size: Some(vec2(64., 80.) * scale),
            ..Default::default()
        },
    );
}
#[test]
fn world_points_reach_all_unique_outcrops() {
    let img = ::image::load_from_memory(SHEET).unwrap().into_rgba8();
    assert_eq!(img.dimensions(), (576, 720));
    let mut seen = std::collections::HashSet::new();
    for (band, b) in [Biome::Meadow, Biome::Snow, Biome::Grove]
        .into_iter()
        .enumerate()
    {
        for kind in 10..=17 {
            let mut rows = [false; 3];
            for n in -48..48 {
                let p = vec2(n as f32 * 121., n as f32 * 54.);
                let r = source(b, kind, p);
                assert_eq!(r.x, (kind - 10) as f32 * 64.);
                let row = r.y as usize / 80 - band * 3;
                if rows[row] {
                    continue;
                }
                rows[row] = true;
                let cell =
                    ::image::imageops::crop_imm(&img, r.x as u32, r.y as u32, 64, 80).to_image();
                assert!(cell.pixels().filter(|p| p[3] != 0).count() > 900);
                assert!(
                    cell.enumerate_pixels().all(
                        |(x, y, p)| p[3] == 0 || ((1..63).contains(&x) && (1..79).contains(&y))
                    ),
                    "{kind} {row}"
                );
                assert!(seen.insert(cell.into_raw()));
            }
            assert_eq!(rows, [true; 3]);
        }
    }
}

#[test]
fn each_stone_has_three_footed_shapes() {
    let img = ::image::load_from_memory(STONES).unwrap().to_rgba8();
    assert_eq!(img.dimensions(), (448, 240));
    let mut unique = std::collections::HashSet::new();
    for kind in 339..=345 {
        for row in 0..3 {
            let cell =
                ::image::imageops::crop_imm(&img, (kind - 339) * 64, row * 80, 64, 80).to_image();
            assert!(cell.pixels().filter(|p| p[3] > 0).count() > 850);
            assert!(
                cell.enumerate_pixels()
                    .all(|(x, y, p)| p[3] == 0 || ((1..63).contains(&x) && (1..79).contains(&y))),
                "{kind} {row}"
            );
            assert!(unique.insert(cell.into_raw()));
        }
    }
}
