//! 门体在角色前绘制，操作说明在场景完成后绘制，落点处不会把玩家盖住。
use super::*;
use crate::{biome::TYPES, ruins::GATE_RANGE, world::Isle};
pub(super) const SHEET: &[u8] = include_bytes!("../../assets/gates.png");
pub(super) struct Gate {
    pub p: Vec2,
    pub isle: Isle,
    pub back: bool,
}
impl Gate {
    pub fn draw(&self, tex: &Texture2D, t: f32) {
        // 图集固定四列，新群系沿用门体轮廓，以石材颜色和浮光区分。
        use crate::biome::Biome::*;
        let (model, tint, spark) = match self.isle.biome {
            Snow => (Cedar, Color::from_hex(0xc4deff), Some(0xe3fbff)),
            Grove => (Dune, Color::from_hex(0xffafcf), Some(0xff9cba)),
            b => (b, WHITE, None),
        };
        let Some(col) = TYPES.iter().position(|&b| b == model) else {
            return;
        };
        let p = self.p;
        draw_ellipse(p.x, p.y, 44., 11., 0., Color::from_rgba(10, 15, 31, 150));
        draw_texture_ex(
            tex,
            p.x - 48.,
            p.y - 84.,
            tint,
            DrawTextureParams {
                source: Some(Rect::new(
                    96. * col as f32,
                    if self.back { 96. } else { 0. },
                    96.,
                    96.,
                )),
                ..Default::default()
            },
        );
        let theme = crate::dungeon::Theme::of(&self.isle);
        if let Some(theme) = theme {
            let n = [6, 4, 12][theme as usize];
            let color = Color::from_hex(theme.accent());
            for (x, y) in [(0., -75.), (-35., -40.), (35., -40.)] {
                let r = if x == 0. { 14. } else { 9. };
                draw_poly(p.x + x, p.y + y, n, r, 0., Color::from_hex(0x1e2030));
                draw_poly_lines(p.x + x, p.y + y, n, r, 0., 4., color);
                draw_poly(p.x + x, p.y + y, n, r * 0.45 + (t * 2.).sin(), 0., color);
            }
        }
        let spark = theme.map(crate::dungeon::Theme::accent).or(spark);
        for j in 0..6 {
            let f = (t * 0.42 + j as f32 / 6.).fract();
            let mut c = if self.back {
                GOLD
            } else {
                Color::from_hex(spark.unwrap_or([0x44fff2, 0x54ffc9, 0xff6827, 0x69eaff][col]))
            };
            c.a = (f * std::f32::consts::PI).sin();
            draw_circle(
                p.x + 14. * (j as f32 * 2.4 + f).cos(),
                p.y - 6. - f * 45.,
                1.5,
                c,
            );
        }
    }
    pub fn hint(&self, player: Vec2, d: &crate::save::Island, u: &Ui) {
        if self.p.distance(player) >= GATE_RANGE {
            return;
        }
        let tier = crate::ruins::tier(&self.isle, crate::dungeon::Theme::of(&self.isle));
        let label = crate::ruins::tier_label(tier, u.en);
        let action = if self.back {
            u.tr("右键返回岛屿", "RMB to leave")
        } else if tier == 3 {
            u.tr(
                "右键 · 战斗 8 级 / 武器 4 阶 / 护甲 32",
                "RMB · Combat 8 / Weapon 4 / Armor 32",
            )
        } else {
            u.tr("右键石门进入", "RMB to enter")
        };
        let text = format!("{label} · {}", crate::ui::guide_text(action));
        let at = self.p - vec2(0., 106.);
        let w = if tier == 3 && !self.back { 480. } else { 290. };
        u.boxy(Rect::new(at.x - w * 0.5, at.y - 14., w, 28.), 0x132334);
        u.text(&text, at, 16, 0xffdf9e, w - 10.);
        let status = crate::maps::gates::reset_status(d, &self.isle, u.en);
        let center = at - vec2(0., 28.);
        u.boxy(
            Rect::new(center.x - 168., center.y - 13., 336., 26.),
            0x132334,
        );
        u.text(&status, center, 15, 0x8de6c5, 324.);
    }
}
#[test]
fn separate_arrival_and_return_art() {
    let img = ::image::load_from_memory(SHEET).unwrap().to_rgba8();
    assert_eq!(img.dimensions(), (384, 192));
    let mut seen = std::collections::HashSet::new();
    for i in 0..8 {
        let tile = ::image::imageops::crop_imm(&img, i % 4 * 96, i / 4 * 96, 96, 96).to_image();
        assert!(seen.insert(tile.into_raw()));
    }
}
