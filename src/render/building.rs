//! 单株图标与世界贴图共用；只在鼠标周围绘制将要占用的格子，不遮挡整张地图。
use super::*;
use crate::{settlement, world::BLOCK};

pub(super) const CROPS: &[u8] = include_bytes!("../../assets/crops.png");
const KITCHEN: &[u8] = include_bytes!("../../assets/kitchen.png");

const ORCHARD: &[u8] = include_bytes!("../../assets/orchard.png");

const INDUSTRY: &[u8] = include_bytes!("../../assets/industry.png");

// 原图集末两行是野生动植物，厨房、果园、工业依次追加 2、3、4 行。手持、掉落与界面共用。
pub(super) fn inventory() -> Texture2D {
    let mut base = Image::from_file_with_format(include_bytes!("../../assets/inventory.png"), None)
        .expect("物品图集");
    for bytes in [KITCHEN, ORCHARD, INDUSTRY] {
        let extra = Image::from_file_with_format(bytes, None).expect("物品扩展图集");
        assert_eq!(base.width, extra.width);
        base.height += extra.height;
        base.bytes.extend_from_slice(&extra.bytes);
    }
    Texture2D::from_image(&base)
}

impl Art {
    pub(super) fn hearth(
        &self,
        p: Vec2,
        tint: Color,
        oven: bool,
        lit: bool,
        ready: Option<usize>,
        t: f32,
    ) {
        if !oven && lit {
            self.prop(7, p, 1.75, tint);
        } else {
            let id = match (oven, lit) {
                (false, _) => 1416,
                (true, false) => settlement::OVEN,
                (true, true) => 1417 + (t * 7.) as usize % 2,
            };
            let size = if oven { 80. } else { 76. };
            draw_texture_ex(
                &self.icons,
                p.x - size * 0.5,
                p.y - size * 0.92,
                tint,
                DrawTextureParams {
                    source: Some(ui::source(id)),
                    dest_size: Some(Vec2::splat(size)),
                    ..Default::default()
                },
            );
        }
        if lit {
            let vent = if oven {
                p + vec2(18., -68.)
            } else {
                p - vec2(0., 37.)
            };
            for i in 0..5 {
                let f = (t * 0.65 + i as f32 * 0.2).fract();
                draw_rectangle(
                    vent.x + (f * 8.).sin() * 8.,
                    vent.y - f * 45.,
                    3.,
                    4.,
                    Color::new(1., 0.8, 0.3, (1. - f) * tint.a),
                );
            }
        }
        if let Some(id) = ready {
            let y = if oven {
                96.
            } else if lit {
                78.
            } else {
                57.
            };
            finished(&self.icons, id, p - vec2(0., y), t, tint);
        }
    }
}

// 成品不依赖余火。截取同一图标的横条做错位碎影，保留正片，避免误认成多份掉落。
fn finished(icons: &Texture2D, id: usize, p: Vec2, t: f32, tint: Color) {
    let center = p + vec2(0., (t * 2.7).sin() * 3.5);
    let q = center - Vec2::splat(19.);
    let src = ui::source(id);
    draw_ellipse(
        p.x,
        p.y + 22.,
        13.,
        3.,
        0.,
        Color::new(0.08, 0.1, 0.14, 0.32 * tint.a),
    );
    for i in 0..6 {
        let mut stripe = src;
        stripe.y += i as f32 * 16.;
        stripe.h = 16.;
        let shift = (t * 3. + i as f32 * 2.1).sin() * 6.;
        draw_texture_ex(
            icons,
            q.x + shift,
            q.y + 4. + i as f32 * 38. / 6.,
            Color::new(0.36, 0.95, 1., 0.44 * tint.a),
            DrawTextureParams {
                source: Some(stripe),
                dest_size: Some(vec2(38., 38. / 6.)),
                ..Default::default()
            },
        );
    }
    draw_texture_ex(
        icons,
        q.x,
        q.y,
        tint,
        DrawTextureParams {
            source: Some(src),
            dest_size: Some(Vec2::splat(38.)),
            ..Default::default()
        },
    );
    let color = match crate::food::dominant(id) {
        3 | 269 => 0x8cf5ff,
        75 | 76 => 0xffb1a4,
        268 => 0x91fcb1,
        _ => ui::GOLD,
    };
    for i in 0..3 {
        let v = Vec2::from_angle(t * 1.2 + i as f32 * 2.094);
        let s = center + v * 22.;
        let mut c = Color::from_hex(color);
        c.a = tint.a * (0.7 + 0.3 * (t * 5. + i as f32).sin());
        draw_rectangle(s.x - 3., s.y - 1., 6., 2., c);
        draw_rectangle(s.x - 1., s.y - 3., 2., 6., c);
    }
}

#[test]
fn industry_tiles_match_inventory() {
    let sheet = ::image::load_from_memory(INDUSTRY).unwrap().into_rgba8();
    assert_eq!(sheet.dimensions(), (16 * 96, 4 * 96));
    let mut seen = std::collections::HashSet::new();
    for (i, id) in (367..crate::items::LIMIT).enumerate() {
        let x = i as u32 % 16 * 96;
        let y = i as u32 / 16 * 96;
        let src = ui::source(id);
        assert_eq!((src.x as u32, src.y as u32), (x, 27 * 96 + y));
        let tile = ::image::imageops::crop_imm(&sheet, x, y, 96, 96).to_image();
        assert!(tile.pixels().filter(|p| p[3] > 0).count() > 1000, "{id}");
        assert!(
            tile.enumerate_pixels()
                .all(|(x, y, p)| { p[3] == 0 || ((2..94).contains(&x) && (2..94).contains(&y)) })
        );
        assert!(seen.insert(tile.into_raw()), "重复图标 {id}");
    }
}

#[test]
fn kitchen_tiles_match_inventory() {
    let sheet = ::image::load_from_memory(KITCHEN).unwrap().into_rgba8();
    let base = ::image::load_from_memory(include_bytes!("../../assets/inventory.png")).unwrap();
    assert_eq!(sheet.dimensions(), (base.width(), 192));
    let mut seen = std::collections::HashSet::new();
    for (i, id) in (292..=318).chain(1416..=1418).enumerate() {
        let src = ui::source(id);
        let x = (i % 16) as u32 * 96;
        let y = (i / 16) as u32 * 96;
        assert_eq!((src.x as u32, src.y as u32), (x, base.height() + y));
        let tile = ::image::imageops::crop_imm(&sheet, x, y, 96, 96).to_image();
        assert!(tile.pixels().filter(|p| p[3] > 0).count() > 1000);
        assert!(
            tile.enumerate_pixels()
                .all(|(x, y, p)| p[3] == 0 || ((2..94).contains(&x) && (2..94).contains(&y)))
        );
        assert!(seen.insert(tile.into_raw()), "{id}");
    }
}

pub(super) fn upload_crops(t: &Texture2D) {
    let sheet = Image::from_file_with_format(CROPS, None).expect("单株作物");
    for (i, id) in [56, 71, 72, 73, 74].into_iter().enumerate() {
        let tile = sheet.sub_image(Rect::new(((i * 3 + 2) * 96) as f32, 0., 96., 96.));
        let pos = ui::source(id);
        t.update_part(&tile, pos.x as i32, pos.y as i32, 96, 96);
    }
}

pub(super) fn guide(g: &Game, id: usize, p: Vec2, o: Vec2, c: Color) {
    let d = &g.data;
    if id == crate::game::placement::RAFT || (!d.rules.creative() && id != crate::lighting::FLOAT) {
        let a = d.player + o;
        draw_circle_lines(
            a.x,
            a.y,
            crate::game::placement::REACH,
            2.,
            Color::new(1., 1., 0.9, 0.35),
        );
    }
    if id == crate::game::placement::RAFT {
        return;
    }
    let aligned = settlement::aligned(id, d.settings.snap);
    if !aligned && !settlement::small(id) {
        return;
    }
    let unit = if settlement::small(id) {
        settlement::CELL
    } else {
        BLOCK
    };
    let q = p + o - Vec2::splat(unit * 0.5);
    if aligned && (unit < BLOCK || fill(id)) {
        let center = settlement::snap(11, p) + o;
        let corner = center - Vec2::splat(BLOCK * 0.5);
        let line = Color::new(1., 1., 0.9, 0.63);
        draw_rectangle_lines(corner.x, corner.y, BLOCK, BLOCK, 1.5, line);
        draw_line(corner.x, center.y, corner.x + BLOCK, center.y, 1., line);
        draw_line(center.x, corner.y, center.x, corner.y + BLOCK, 1., line);
    }
    draw_rectangle(q.x, q.y, unit, unit, Color::new(c.r, c.g, c.b, 0.18));
    draw_rectangle_lines(q.x, q.y, unit, unit, 3., c);
}
