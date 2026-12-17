//! 图集由 tools/season_trim.py 生成。按地砖编号取样，与镜头、动画时间和战斗 RNG 无关。
use super::*;
const BYTES: &[u8] = include_bytes!("../../../assets/season_trim.png");
fn stamp(b: Biome, row: u32, key: u32, p: Vec2, flip: bool) {
    thread_local! {static TEX:Texture2D={let tex=Texture2D::from_file_with_format(BYTES,None);tex.set_filter(FilterMode::Nearest);tex};}
    let y = row + if b == Grove { 3 } else { 0 };
    TEX.with(|tex| {
        draw_texture_ex(
            tex,
            p.x.round(),
            p.y.round(),
            WHITE,
            DrawTextureParams {
                source: Some(Rect::new((key % 4) as f32 * 32., y as f32 * 32., 32., 32.)),
                dest_size: Some(Vec2::splat(64.)),
                flip_x: flip,
                ..Default::default()
            },
        )
    });
}
// 灯芯以放大后的像素为单位。第二格仅有藤蔓，不发光。
const WICKS: [Option<(u32, u32)>; 4] = [Some((24, 36)), None, Some((32, 34)), Some((28, 38))];
pub(super) fn fringe(b: Biome, k: usize, p: Vec2, t: f32) {
    let key = (k as u32).wrapping_mul(2654435769) >> 16;
    let anchor = p + vec2(0., TILE - 3.);
    let flip = key & 4 != 0;
    if b == Grove
        && let Some((x, y)) = WICKS[(key % 4) as usize]
    {
        let center = anchor + vec2(if flip { 64 - x } else { x } as f32, y as f32);
        let phase = t * 2.7 + k as f32;
        haze(
            center,
            39. + phase.sin() * 3. + (phase * 2.3).sin(),
            Color::from_hex(0xff8131),
        );
    }
    stamp(b, 1, key, anchor, flip);
}
pub(super) fn tile(b: Biome, f: &[bool], k: usize, p: Vec2) {
    if !matches!(b, Snow | Grove) {
        return;
    }
    let key = (k as u32).wrapping_mul(2654435769) >> 12;
    if key % 7 < 2 {
        stamp(b, 2, key, p, key & 8 != 0);
    }
    // 枝干和晶簇只伸向平台外；一格窄缝留空，以免两侧的装饰相交。
    let x = k % SIDE;
    // 转角上方可能已有垂挂物，下方可能是高墙。
    let free = |i: usize| !f[i] && (i < SIDE || !f[i - SIDE]) && f.get(i + SIDE) != Some(&true);
    if key % 5 < 2 && x >= 2 && free(k - 1) && !f[k - 2] {
        stamp(b, 0, key >> 3, p - vec2(60., 4.), false);
    }
    if key % 7 < 3 && x + 2 < SIDE && free(k + 1) && !f[k + 2] {
        stamp(b, 0, key >> 5, p + vec2(52., -4.), true);
    }
}
#[test]
fn complete_atlas() {
    let img = image::load_from_memory(BYTES).unwrap().to_rgba8();
    assert_eq!(img.dimensions(), (128, 192));
    for (col, wick) in WICKS.into_iter().enumerate() {
        let mut pixels = Vec::new();
        for x in 0..32 {
            for y in 0..32 {
                if img.get_pixel(col as u32 * 32 + x, 128 + y).0 == [255, 245, 177, 255] {
                    pixels.push((x * 2 + 1, y * 2 + 1));
                }
            }
        }
        let n = pixels.len() as u32;
        assert_eq!(
            wick,
            (n > 0).then(|| (
                pixels.iter().map(|p| p.0).sum::<u32>() / n,
                pixels.iter().map(|p| p.1).sum::<u32>() / n
            ))
        );
    }
    for y in 0..6 {
        for x in 0..4 {
            assert!(
                image::imageops::crop_imm(&img, x * 32, y * 32, 32, 32)
                    .to_image()
                    .pixels()
                    .any(|c| c[3] > 0)
            );
        }
    }
}
