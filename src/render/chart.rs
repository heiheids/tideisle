use super::Art;
use crate::{biome::Biome, save::Island, ui::Ui};
use macroquad::prelude::*;

fn sprite(tex: &Texture2D, src: Rect, p: Vec2, size: Vec2) {
    draw_texture_ex(tex, p.x - size.x * 0.5, p.y - size.y * 0.82, WHITE,
        DrawTextureParams { source: Some(src), dest_size: Some(size), ..Default::default() });
}
fn biome_col(b: Biome) -> usize { match b { Biome::Meadow=>0, Biome::Dune=>1, Biome::Mangrove=>2, Biome::Caldera=>3, Biome::Cedar=>4, Biome::Snow=>5, Biome::Grove=>6 } }
impl Art {
    pub fn chart_objects(&self, d: &Island, _ui: &Ui, area: Rect, screen: Rect, scale: f32, big: bool, reveal: bool) {
        let detail = (scale * if big { 1.0 } else { 0.82 }).clamp(0.22, 1.25);
        let show = |p: Vec2| area.contains(p) && (reveal || d.explored.contains(p));
        let to = |p: Vec2| screen.point() + (p - area.point()) * scale;
        for n in &d.world.nodes {
            if !show(n.p) { continue; }
            let p = to(n.p);
            let biome = || d.world.region(n.p).map(|r| r.biome).unwrap_or(Biome::Meadow);
            match n.kind {
                0 | 1 => sprite(&self.canopy, Rect::new(96. * biome_col(biome()) as f32, 112. * (n.kind * 2) as f32, 96., 112.), p, vec2(58., 68.) * detail),
                2 => sprite(&self.berries, Rect::new(64. * biome_col(biome()) as f32, 64. * if n.cooldown <= 0. { 0. } else { 1. }, 64., 64.), p, vec2(34., 34.) * detail),
                3 => sprite(&self.props, Rect::new(3. * 64., 0., 64., 80.), p, vec2(40., 50.) * detail),
                4 | 7 | 8 => { let id = if n.kind == 4 { 5 } else { n.kind - 1 }; sprite(&self.icons, crate::ui::source(id), p, vec2(34., 34.) * detail); }
                10..=17 => sprite(&self.ores, Rect::new(64. * (n.kind - 10) as f32, 80. * (biome_col(biome()).min(2) * 3) as f32, 64., 80.), p, vec2(42., 52.) * detail),
                331 => sprite(&self.icons, crate::ui::habitat_source(335), p, vec2(44., 44.) * detail),
                crate::items::CLAY_ORE => sprite(&self.icons, crate::ui::source(n.kind), p, vec2(48., 40.) * detail),
                339..=345 => sprite(&self.stones, Rect::new(64. * (n.kind - 339) as f32, 0., 64., 80.), p, vec2(42., 52.) * detail),
                _ => {}
            }
        }
        for s in &d.world.built {
            if !show(s.p) || s.id == crate::settlement::VACANT || crate::craft::water(s.id) { continue; }
            let p = to(s.p);
            // 地板是地形，按投影后的实际占地绘制，不能套用图标的最小缩放。
            if crate::settlement::floor(s.id) { crate::settlement::draw_floor_scaled(s.id, p, _ui, WHITE, scale); }
            else if s.id == crate::items::RANCH_FENCE {
                let h = (crate::settlement::CELL * scale).max(1.);
                draw_rectangle(p.x - h * 0.5, p.y - h * 0.5, h, h, Color::from_hex(0x39bd9a));
            }
            else if crate::settlement::barrier(s.id) { crate::settlement::draw(s, p, _ui); }
            else { sprite(&self.icons, crate::ui::source(s.id), p, vec2(48., 48.) * detail); }
        }
        for tree in &d.world.orchard { if show(tree.p) { let p=to(tree.p); sprite(&self.canopy, Rect::new(96. * biome_col(Biome::Grove) as f32, 112., 96., 112.), p, vec2(58.,68.)*detail); } }
        for &p0 in &d.world.farmland { if show(p0) { let p=to(p0); let h=(20.*scale).max(2.); draw_rectangle(p.x-h,p.y-h,h*2.,h*2.,Color::from_hex(0x965c3d)); } }
    }
}
