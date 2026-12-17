//! 副本占用海图边界外的独立坐标段。沿用角色、联机位置和个人物品坐标，
//! 不复制背包；每个岛的静态地形按需重建，入口索引和存档岛序一致。
mod cache;
mod cavern;
mod great;
mod guide;
mod paving;
mod recall;
mod recovery;
#[cfg(test)]
mod routes;
mod scenery;
mod spring;
mod tier;
pub use tier::{tier, tier_label};
mod vault;
mod vein;
use crate::{
    dungeon::{self, Plan, SIDE, TILE},
    ui::Ui,
    world::{Isle, World},
};
use macroquad::prelude::*;
use std::rc::Rc;
// 旧遗迹坐标现在位于东海，所有旧档中与副本相关的位置需一起平移。
const FIRST: f32 = 64000.;
pub(crate) fn migrate_point(p: &mut Vec2) {
    const OLD: f32 = 12000.;
    if p.x >= OLD {
        p.x += FIRST - OLD;
    }
}
const STRIDE: f32 = 4096.;
pub struct Interior {
    pub offset: Vec2,
    pub isle: Isle,
    pub plan: Rc<Plan>,
}
/// 不生成蓝图即可判断两个位置是否处于同一地图。地表统一返回 None。
pub fn region(p: Vec2) -> Option<usize> {
    (p.x >= FIRST).then(|| ((p.x - FIRST) / STRIDE) as usize)
}
fn offset(index: usize) -> Vec2 {
    vec2(FIRST + STRIDE * index as f32, 0.)
}
/// 顺序是存档协议的一部分，不依赖群系展示顺序。
pub(crate) fn slot(i: &Isle) -> usize {
    if let Some(theme) = dungeon::Theme::of(i) {
        return 12 + theme as usize;
    }
    use crate::biome::Biome::*;
    let base = match i.biome {
        Dune => 0,
        Mangrove => 1,
        Caldera => 2,
        Cedar => 3,
        // 前八槽保留旧档顺序，新增群系从第九槽开始。
        Snow => return 8 + 2 * usize::from(i.ore >= 16),
        Grove => return 9 + 2 * usize::from(i.ore >= 16),
        Meadow => unreachable!("草甸没有遗迹"),
    };
    base + 4 * usize::from(i.ore >= 16)
}
/// 保留旧轮次坐标，包括未登录角色和他们的个人掉落。
pub(crate) fn preserve_rooms(d: &mut crate::save::Island) {
    let positions = std::iter::once(d.player)
        .chain(d.others.iter().map(|h| h.player))
        .chain(
            d.loot
                .iter()
                .chain(d.others.iter().flat_map(|h| &h.loot))
                .map(|v| v.p),
        );
    for i in positions.filter_map(region).chain(d.wild.occupied_rooms()) {
        if let Some(isle) = d.world.isles.get(i)
            && !isle.outer()
            && dungeon::site(&d.world.isles, isle)
        {
            d.world.legacy_rooms |= 1 << slot(isle);
        }
    }
}
/// 按存档岛序定位，非地牢特色岛不能当作入口。
pub fn theme(w: &World, index: usize) -> Option<dungeon::Theme> {
    let isle = w.isles.get(index)?;
    dungeon::Theme::of(isle).filter(|_| dungeon::site(&w.isles, isle))
}
pub fn plan(w: &World, isle: &Isle) -> Rc<Plan> {
    cache::get(w, isle)
}
/// 清空旧轮次后，同一区域内的离线角色也必须回到新石门，不能保留旧走廊坐标。
pub(crate) fn renew(d: &mut crate::save::Island, id: usize) {
    let isle = &d.world.isles[id];
    let run = &mut d.world.runs[slot(isle)];
    *run = run.wrapping_add(1);
    let keep = !(1u16 << slot(isle));
    d.world.legacy_rooms &= keep;
    let gate = offset(id) + plan(&d.world, isle).start;
    d.player = gate;

    d.springs &= keep;
    d.vaults &= keep;
    for h in &mut d.others {
        h.springs &= keep;
        h.vaults &= keep;
        if region(h.player) == Some(id) {
            h.player = gate;
        }
    }
    for p in &mut d.online {
        if region(*p) == Some(id) {
            *p = gate;
        }
    }
}
pub fn at(w: &World, p: Vec2) -> Option<Interior> {
    if p.x < FIRST || !p.is_finite() {
        return None;
    }
    let index = ((p.x - FIRST) / STRIDE) as usize;
    let isle = *w.isles.get(index)?;
    dungeon::site(&w.isles, &isle).then(|| Interior {
        offset: offset(index),
        isle,
        plan: plan(w, &isle),
    })
}
pub fn enter(w: &World, player: Vec2, cursor: Vec2) -> Option<Vec2> {
    let (i, isle) = w
        .isles
        .iter()
        .enumerate()
        .find(|(_, v)| gate_hit(v.p, player, cursor) && dungeon::site(&w.isles, v))?;
    Some(offset(i) + plan(w, isle).start)
}
impl Interior {
    /// 帮助手册只读取当前角色的使用记录；不把未使用误报为守卫已清除。
    pub fn used_facilities(&self, d: &crate::save::Island) -> (bool, bool) {
        (self.spent(d), self.opened(d))
    }
    pub fn gate(&self) -> Vec2 {
        self.offset + self.plan.start
    }
    fn floor(&self, p: Vec2) -> bool {
        let q = (p - self.offset) / TILE;
        q.min_element() >= 0.
            && q.max_element() < SIDE as f32
            && self.plan.floor[q.y as usize * SIDE + q.x as usize]
    }
    pub fn fits(&self, p: Vec2) -> bool {
        [-11., 11.]
            .into_iter()
            .all(|x| [-9., 9.].into_iter().all(|y| self.floor(p + vec2(x, y))))
    }
    pub fn clear(&self, a: Vec2, b: Vec2) -> bool {
        let n = (a.distance(b) / 8.).ceil().max(1.) as usize;
        n <= 512 && (1..=n).all(|i| self.fits(a.lerp(b, i as f32 / n as f32)))
    }
    pub fn exit(&self, w: &World, player: Vec2, cursor: Vec2) -> Option<Vec2> {
        if !gate_hit(self.gate(), player, cursor) {
            return None;
        }
        // 旧档可能在遗迹上盖过房子；避免返回后卡进墙体。
        for r in 0..8 {
            for i in 0..16 {
                let p = self.isle.p
                    + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.) * (r as f32 * 20.);
                if self.isle.distance(p) < -12. && !crate::settlement::blocked(w, p) {
                    return Some(p);
                }
            }
        }
        Some(crate::world::SPAWN)
    }
    pub fn draw(&self, o: Vec2, t: f32, tex: &Texture2D) {
        if let Some(theme) = self.plan.theme {
            great::draw(self, o + self.offset, theme, t);
            return;
        }
        if let Some(kind) = self.plan.cave {
            cavern::draw(self, o + self.offset, kind, t);
            scenery::mosaic(self, o + self.offset);
            return;
        }
        scenery::depths(self.isle.biome, o + self.offset, t);
        paving::draw(self, o + self.offset, tex);
        scenery::mosaic(self, o + self.offset);
        scenery::walls(self, o + self.offset, t);
    }
    pub fn map(&self, d: &crate::save::Island, u: &Ui, big: bool) {
        let p = d.player;
        let cells = if self.plan.theme.is_some() {
            SIDE
        } else {
            dungeon::OLD_SIDE
        } as f32;
        let side = if big { 525. } else { 122.5 };
        let scale = side / cells;
        let center = if big {
            vec2(640., 365.)
        } else {
            vec2(111., 112.)
        };
        let start = center - Vec2::splat(side * 0.5);
        u.boxy(
            Rect::new(start.x - 22., start.y - 34., side + 44., side + 43.),
            0x122534,
        );
        let mut title = if big {
            format!(
                "{} · {}",
                tier_label(self.tier(), u.en),
                self.plan.name[u.en as usize]
            )
        } else {
            format!(
                "{}{} · {}",
                u.tr("级别 ", "T"),
                self.tier(),
                self.plan.name[u.en as usize]
            )
        };
        if big && let Some(kind) = self.plan.cave {
            title.push_str(" · ");
            title.push_str(kind.title(u.en));
        }
        u.text(
            &title,
            center - vec2(0., side * 0.5 + 17.),
            17,
            0xffd177,
            side + 24.,
        );
        let color = Color::from_hex(match self.plan.cave {
            Some(dungeon::Cave::Clay) => 0x9e6847,
            Some(dungeon::Cave::Lava) => 0x716575,
            _ => self.plan.theme.map_or(0x526c78, dungeon::Theme::accent),
        });
        if self.plan.cave == Some(dungeon::Cave::Lava) {
            draw_rectangle(start.x, start.y, side, side, Color::from_hex(0x8b301e));
        }
        let rows = self.plan.floor.as_chunks::<SIDE>().0;
        for (y, row) in rows.iter().take(cells as usize).enumerate() {
            paving::runs(&row[..cells as usize], |x, len| {
                let q = start + vec2(x as f32, y as f32) * scale;
                draw_rectangle(q.x, q.y, len as f32 * scale, scale, color);
            });
        }
        if big {
            self.guide(d, u, start, scale);
        }
        let return_site = self.opened(d) && !self.spent(d);
        if !self.opened(d) || return_site {
            let q = start + (self.vault() - self.offset) / TILE * scale;
            draw_poly(
                q.x,
                q.y,
                4,
                if big { 12. } else { 5. },
                0.,
                Color::from_hex(if return_site { 0x86f5ff } else { 0xff9b61 }),
            );
            if return_site {
                draw_poly(
                    q.x,
                    q.y,
                    4,
                    if big { 7. } else { 2. },
                    0.,
                    Color::from_hex(0x122534),
                );
            }
        }
        if !self.spent(d) {
            let s = start + (self.spring() - self.offset) / TILE * scale;
            let a = if big { 10. } else { 4. };
            for rot in [0., 90.] {
                draw_rectangle_ex(
                    s.x,
                    s.y,
                    a * 2.,
                    a * 0.62,
                    DrawRectangleParams {
                        offset: vec2(0.5, 0.5),
                        rotation: rot * std::f32::consts::PI / 180.,
                        color: Color::from_hex(0x64ffd6),
                    },
                );
            }
        }
        let gate = start + self.plan.start / TILE * scale;
        draw_circle(gate.x, gate.y, scale * 0.8 + 2., GOLD);
        let q = start + (p - self.offset) / TILE * scale;
        draw_circle(q.x, q.y, scale * 0.4 + 2., WHITE);
        if big {
            u.boxy(Rect::new(290., 648., 700., 44.), 0x122534);
            u.text(
                if return_site {u.gesture("白点：自己   金点：出口   绿十字：泉   青菱形：回程匣   粉三角：首领厅   Esc 关闭", "White: you   Gold: exit   Green: spring   Cyan: return vault   Pink: boss   Esc: close", "白点：自己   金点：出口   绿十字：泉   青菱形：回程匣   粉三角：首领厅", "White: you   Gold: exit   Green: spring   Cyan: return vault   Pink: boss")}else{u.gesture("白点：自己   金点：出口   绿十字：泉   橙菱形：宝匣   粉三角：首领厅   Esc 关闭", "White: you   Gold: exit   Green: spring   Orange: vault   Pink: boss hall   Esc: close", "白点：自己   金点：出口   绿十字：泉   橙菱形：宝匣   粉三角：首领厅", "White: you   Gold: exit   Green: spring   Orange: vault   Pink: boss hall")},
                vec2(640., 670.),
                18,
                0xffdc90,
                650.,
            );
        }
    }
}
/// 点击区包含拱顶宝石和两侧立柱，保留原有门槛下沿。进出使用同一判定。
pub const GATE_RANGE: f32 = 108.;
fn gate_hit(p: Vec2, player: Vec2, cursor: Vec2) -> bool {
    let v = cursor - p;
    player.distance(p) < GATE_RANGE && v.x.abs() < 42. && (-82.0..18.).contains(&v.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::Game, input::Controls, save};
    #[test]
    fn gate_accepts_keystone_but_not_distant_clicks() {
        let p = vec2(-2130., 441.);
        for v in [
            vec2(0., -69.),
            vec2(-30., -27.),
            vec2(30., -27.),
            Vec2::ZERO,
        ] {
            assert!(gate_hit(p, p, p + v));
        }
        assert!(!gate_hit(p, p + vec2(108., 0.), p));
        assert!(!gate_hit(p, p, p + vec2(43., 0.)));
    }
    #[test]
    fn round_trip_through_controls_and_save() {
        let mut g = Game::default();
        g.data.id = 1;
        g.data.name = "Explorer".into();
        let islands = g.data.world.isles.clone();
        for isle in islands.iter().filter(|i| dungeon::site(&islands, i)) {
            let click = Controls {
                right: true,
                pointer: vec2(640., 351.),
                ..Default::default()
            };
            g.data.player = isle.p;
            let large = dungeon::Theme::of(isle).is_some();
            if large {
                g.data.rules = crate::rules::Mode::Creative;
            }
            g.update(&click, 0.016);
            let r = at(&g.data.world, g.data.player).unwrap();
            assert!(g.message.contains(tier_label(r.tier(), g.data.en)));
            g.data.rules = crate::rules::Mode::Survival;
            assert_eq!(r.gate(), g.data.player);
            assert!(save::valid(&g.data));
            let bytes = serde_json::to_vec(&g.data).unwrap();
            g.data = serde_json::from_slice(&bytes).unwrap();
            assert!(save::valid(&g.data));
            g.update(
                &Controls {
                    axis: Vec2::X,
                    ..Default::default()
                },
                0.05,
            );
            assert!(g.data.player.x > r.gate().x);
            assert!(!r.clear(g.data.player, r.offset));
            g.data.player = r.offset;
            assert!(!save::valid(&g.data));
            g.data.player = r.gate();
            g.update(&click, 0.016);
            assert_eq!(g.data.player, isle.p);
            assert!(save::valid(&g.data));
        }
    }
}
