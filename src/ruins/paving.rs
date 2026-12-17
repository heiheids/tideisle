//! 图集每个象限覆盖整张蓝图。合并同行连续地板，避免逐格绘制时产生亮缝。
use super::{Interior, SIDE, TILE};
use crate::biome::Biome::{self, *};
use crate::dungeon::OLD_SIDE;
use macroquad::prelude::*;
const CELL: f32 = TILE / 2.;
fn quadrant(b: Biome) -> Vec2 {
    (match b {
        Dune | Grove => Vec2::ZERO,
        Mangrove => Vec2::X,
        Caldera => Vec2::Y,
        Snow | Cedar | Meadow => Vec2::ONE,
    }) * (OLD_SIDE as f32 * CELL)
}
pub(super) fn runs(row: &[bool], mut paint: impl FnMut(usize, usize)) {
    let mut start = None;
    for (x, open) in row.iter().copied().chain([false]).enumerate() {
        if open {
            start.get_or_insert(x);
        } else if let Some(left) = start.take() {
            paint(left, x - left);
        }
    }
}
pub(super) fn draw(room: &Interior, origin: Vec2, tex: &Texture2D) {
    let base = quadrant(room.isle.biome);
    let origin = origin.round();
    let b = crate::viewport::bounds();
    let rows = room.plan.floor.as_chunks::<SIDE>().0.iter();
    for (y, row) in rows.enumerate() {
        let top = origin.y + y as f32 * TILE;
        if top + TILE <= b.y || top >= b.y + b.h {
            continue;
        }
        runs(row, |x, len| {
            let left = origin.x + x as f32 * TILE;
            let width = len as f32 * TILE;
            if left >= b.x + b.w || left + width <= b.x {
                return;
            }
            let src = base + vec2(x as f32, y as f32) * CELL;
            draw_texture_ex(
                tex,
                left,
                top,
                match room.isle.biome {
                    Snow => Color::from_hex(0xc8edff),
                    Grove => Color::from_hex(0xffb3d6),
                    _ => WHITE,
                },
                DrawTextureParams {
                    source: Some(Rect::new(src.x, src.y, width / 2., CELL)),
                    dest_size: Some(vec2(width, TILE)),
                    ..Default::default()
                },
            );
            for col in x..x + len {
                if y == 0 || !room.plan.floor[(y - 1) * SIDE + col] {
                    let px = origin.x + col as f32 * TILE;
                    for (i, a) in [0.25, 0.15, 0.08].into_iter().enumerate() {
                        draw_rectangle(
                            px,
                            top + i as f32 * 4.,
                            TILE,
                            4.,
                            Color::new(0., 0., 0., a),
                        );
                    }
                }
            }
        });
    }
}
#[test]
fn atlas_and_floor_coverage() {
    let img = ::image::load_from_memory(include_bytes!("../../assets/ruin_paving.png"))
        .unwrap()
        .to_rgb8();
    let side = OLD_SIDE as u32 * CELL as u32;
    assert_eq!(img.dimensions(), (side * 2, side * 2));
    for (i, b) in [Dune, Mangrove, Caldera, Cedar].into_iter().enumerate() {
        assert_eq!(
            quadrant(b),
            vec2((i % 2) as f32, (i / 2) as f32) * side as f32
        );
    }
    assert_eq!(quadrant(Snow), quadrant(Cedar));
    assert_eq!(quadrant(Grove), quadrant(Dune));
    for bits in 0..256 {
        let row: [bool; 8] = std::array::from_fn(|i| bits & (1 << i) != 0);
        let mut count = [0; 8];
        runs(&row, |x, n| {
            for v in &mut count[x..x + n] {
                *v += 1;
            }
        });
        assert_eq!(count, row.map(u8::from));
    }
}
