//! 码头与木桥：以北、东、南、西四位选连边。只读取已放置的水面建筑，
//! 不修改建造、通行或存档。图集由 tools/wharfs.py 生成。
use super::*;

pub(super) const SHEET: &[u8] = include_bytes!("../../assets/wharfs.png");

/// 自由铺设允许错位，不能仅按固定网格查邻居。按 X 排序后只查附近一列范围。
pub(super) struct Decks(Vec<(Vec2, usize)>);

impl Decks {
    pub(super) fn new(sites: &[Site], area: Rect, origin: Vec2) -> Self {
        let near = Rect::new(area.x - 101., area.y - 101., area.w + 202., area.h + 202.);
        let mut decks: Vec<_> = sites
            .iter()
            .filter(|s| water(s.id) && near.contains(origin + s.p))
            .map(|s| (s.p, s.id))
            .collect();
        decks.sort_unstable_by(|a, b| a.0.x.total_cmp(&b.0.x).then(a.0.y.total_cmp(&b.0.y)));
        Self(decks)
    }

    fn mask(&self, p: Vec2) -> usize {
        let first = self.0.partition_point(|(q, _)| q.x < p.x - 100.);
        let mut mask = 0;
        for &(q, _) in &self.0[first..] {
            let delta = q - p;
            if delta.x > 100. {
                break;
            }
            let d = delta.abs();
            if d.max_element() > 100. || d.min_element() >= 44. || p == q {
                continue;
            }
            mask |= if d.x > d.y {
                if delta.x > 0. { 2 } else { 8 }
            } else if delta.y > 0. {
                4
            } else {
                1
            };
        }
        mask
    }

    pub(super) fn draw(&self, tex: &Texture2D, origin: Vec2, area: Rect) {
        for &(p, id) in &self.0 {
            if area.contains(origin + p) {
                self.tile(tex, id, p, origin, WHITE);
            }
        }
    }

    pub(super) fn tile(&self, tex: &Texture2D, id: usize, p: Vec2, origin: Vec2, tint: Color) {
        let pos = origin + p - Vec2::splat(64.);
        draw_texture_ex(
            tex,
            pos.x,
            pos.y,
            tint,
            DrawTextureParams {
                source: Some(Rect::new(
                    self.mask(p) as f32 * 64.,
                    (id - 2) as f32 * 64.,
                    64.,
                    64.,
                )),
                dest_size: Some(Vec2::splat(128.)),
                ..Default::default()
            },
        );
    }
}

#[test]
fn mixed_free_placed_connections() {
    let decks = Decks(vec![
        (vec2(-100., 43.), 2),
        (vec2(0., 0.), 3),
        (vec2(0., 100.), 2),
        (vec2(80., -44.), 3),
    ]);
    assert_eq!(decks.mask(Vec2::ZERO), 8 | 4);
    assert_eq!(decks.mask(vec2(-100., 43.)), 2);
    assert_eq!(decks.mask(vec2(0., 100.)), 1);
    assert_eq!(decks.mask(vec2(80., -44.)), 0);
}

#[test]
fn connected_planks_reach_tile_boundary() {
    let atlas = ::image::load_from_memory(SHEET).unwrap().into_rgba8();
    assert_eq!(atlas.dimensions(), (1024, 128));
    for id in 0..2 {
        for mask in 0..16 {
            for (flag, x, y) in [(1, 32, 7), (2, 56, 32), (4, 32, 56), (8, 7, 32)] {
                if mask & flag != 0 {
                    assert_eq!(atlas.get_pixel(mask * 64 + x, id * 64 + y)[3], 255);
                }
            }
        }
    }
}
