//! 地板直接取物品图的面材，不把等距图中的侧边和投影铺进地面。
use super::*;

fn material(id: usize) -> usize {
    match id {
        371..=376 => id - 371 + 250,
        377..=383 => id - 377 + 353,
        _ => id,
    }
}

pub fn draw_floor(id: usize, p: Vec2, u: &Ui, tint: Color) {
    draw_floor_scaled(id, p, u, tint, 1.);
}

fn projected_half(id: usize, scale: f32) -> f32 {
    half(id) * scale
}

pub fn draw_floor_scaled(id: usize, p: Vec2, u: &Ui, tint: Color, scale: f32) {
    let h = projected_half(id, scale);
    let tile = material(id);
    let src = crate::ui::source(tile);
    let q = p - Vec2::splat(h);
    if tile <= 255 {
        // 木纹、青苔和四角铆钉原样保留，只去除图标的透明圆角。
        let (x, y, w) = match tile {
            250 => (8., 10., 80.),
            251 => (7., 9., 82.),
            _ => (10., 10., 76.),
        };
        draw_texture_ex(
            u.icons,
            q.x,
            q.y,
            tint,
            DrawTextureParams {
                source: Some(Rect::new(src.x + x, src.y + y, w, w)),
                dest_size: Some(Vec2::splat(h * 2.)),
                ..Default::default()
            },
        );
    } else {
        // 菱形上表面反投影到正方形；四块石砖的拼缝和高光随尺寸一起缩放。
        let vertex = |x: f32, y: f32, a: f32, b: f32| {
            Vertex::new(
                p.x + h * x,
                p.y + h * y,
                0.,
                (src.x + a) / u.icons.width(),
                (src.y + b) / u.icons.height(),
                tint,
            )
        };
        draw_mesh(&Mesh {
            vertices: vec![
                vertex(-1., -1., 48., 21.),
                vertex(1., -1., 84., 39.),
                vertex(1., 1., 48., 57.),
                vertex(-1., 1., 12., 39.),
            ],
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: Some(u.icons.clone()),
        });
    }
}

#[test]
fn chart_floors_follow_grid_at_every_zoom() {
    let fit = 248. / crate::world::LIMIT;
    for scale in [fit, fit * 19.5, 0.02, 0.165, 0.55, 1., 1.1] {
        for (i, id) in (250..=255).chain(353..=359).enumerate() {
            assert_eq!(2. * projected_half(id, scale), CELL * scale);
            assert_eq!(2. * projected_half(371 + i, scale), crate::world::BLOCK * scale);
        }
    }
}

#[test]
fn pairs_share_material_not_footprint() {
    for (i, id) in (250..=255).chain(353..=359).enumerate() {
        let big = 371 + i;
        assert_eq!(material(big), id);
        assert!(floor(big) && aligned(big, false) && aligned(id, false));
        assert_eq!(half(big), 2. * half(id));
    }
}
