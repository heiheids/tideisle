//! 创造海图上的地牢层。坐标来自入口岛；徽章布局仅使用屏幕像素，
//! 不生成地牢、不开雾，也不占用玩家的标记槽。只有悬停时才读取蓝图名。
use super::*;
use crate::{dungeon, ruins, world::Isle};

const HIT: f32 = 12.;

pub(super) struct Badge {
    island: Isle,
    anchor: Vec2,
    center: Vec2,
    level: u8,
}

/// 总览时近海十二岛可能挤进几十像素。沿岛心向外找最近空位，
/// 优先避开岛心、玩家和手动标记；最后仍给地牢留位置，避免密集插旗吞掉徽章。
pub(super) fn layout(v: Projection, d: &Island) -> Vec<Badge> {
    if !d.rules.creative() {
        return Vec::new();
    }
    let sites: Vec<_> = d
        .world
        .isles
        .iter()
        .filter_map(|isle| {
            let p = v.screen(isle.p);
            (v.area.contains(p) && dungeon::site(&d.world.isles, isle)).then_some((*isle, p))
        })
        .collect();
    let mut badges: Vec<Badge> = Vec::with_capacity(sites.len());
    let safe = inset(v.area, HIT + 2.);
    let player = v.screen(route::origin(d));
    let pins: Vec<_> = d
        .marks
        .iter()
        .map(|&p| v.screen(p))
        .filter(|&p| v.area.contains(p))
        .map(|p| {
            let r = inset(v.area, 18.);
            p.clamp(r.point(), r.point() + r.size()) + vec2(3., -5.)
        })
        .collect();
    for &(island, anchor) in &sites {
        let start = island.p.to_angle();
        let mut fallback = None;
        let free = (0..10).find_map(|ring| {
            let r = 21. + ring as f32 * 13.;
            (0..24).find_map(|i| {
                let turn = ((i + 1) / 2) as f32 * if i % 2 == 0 { 1. } else { -1. };
                let p = anchor + Vec2::from_angle(start + turn * std::f32::consts::TAU / 24.) * r;
                if !safe.contains(p)
                    || rect(812., 111., 52., 64.).contains(p)
                    || badges
                        .iter()
                        .any(|b| b.center.distance_squared(p) < 26. * 26.)
                    || sites.iter().any(|(_, q)| q.distance_squared(p) < 16. * 16.)
                {
                    return None;
                }
                fallback.get_or_insert(p);
                (player.distance_squared(p) > 22. * 22.
                    && pins.iter().all(|q| q.distance_squared(p) > 31. * 31.))
                .then_some(p)
            })
        });
        if let Some(center) = free.or(fallback) {
            badges.push(Badge {
                island,
                anchor,
                center,
                level: ruins::tier(&island, dungeon::Theme::of(&island)),
            });
        }
    }
    badges
}

pub(crate) fn is_button(p: Vec2) -> bool {
    crate::maps::route::STOP.contains(p) || [1,2,3].into_iter().any(|k| crate::maps::offshore::button(k).contains(p))
}
pub(super) fn hit(badges: &[Badge], cursor: Vec2) -> Option<Isle> {
    badges
        .iter()
        .find(|b| b.center.distance_squared(cursor) <= HIT * HIT)
        .map(|b| b.island)
}

/// 徽章可在黑雾上，直接移到真实岛岸也能命中；生存模式仍走原探索检查。
pub(super) fn hover(v: Projection, d: &Island, badges: &[Badge], cursor: Vec2) -> Option<Isle> {
    if !d.rules.creative() || !v.area.contains(cursor) {
        return None;
    }
    hit(badges, cursor).or_else(|| {
        d.world
            .region(v.world(cursor))
            .filter(|i| dungeon::site(&d.world.isles, i))
            .copied()
    })
}

pub(super) fn draw(badges: &[Badge], ui: &Ui) {
    let hovered = hit(badges, ui.cursor);
    for b in badges {
        let a = b.anchor;
        let p = b.center;
        let color = if hovered == Some(b.island) {
            PAPER
        } else {
            0x85acb4
        };
        draw_line(a.x, a.y, p.x, p.y, 3., col(INK));
        draw_line(a.x, a.y, p.x, p.y, 1.5, col(color));
        if inset(CHART, 3.).contains(a) {
            draw_circle(a.x, a.y, 2., col(GOLD));
        }
    }
    for b in badges {
        let p = b.center;
        let accent = [MINT, GOLD, CORAL][b.level as usize - 1];
        let sides = if b.level == 3 { 6 } else { 12 };
        draw_poly(p.x, p.y, sides, 12., 0., col(INK));
        draw_poly(
            p.x,
            p.y,
            sides,
            10.,
            0.,
            col(if hovered == Some(b.island) {
                PAPER
            } else {
                accent
            }),
        );
        ui.text(["1", "2", "3"][b.level as usize - 1], p, 16, INK, 16.);
    }
}

pub(super) fn tooltip(d: &Island, ui: &Ui, isle: &Isle) {
    let plan = ruins::plan(&d.world, isle);
    let level = ruins::tier(isle, plan.theme);
    let size = if plan.theme.is_some() {
        ui.tr("大型地牢", "Large dungeon")
    } else {
        ui.tr("小型地牢", "Small dungeon")
    };
    let tier = if ui.en {
        format!("Tier {level}")
    } else {
        format!("{level} 级")
    };
    let point = offshore::tooltip(ui.cursor, 276., 136.);
    ui.boxy(rect(point.x - 138., point.y - 68., 276., 136.), INK);
    for (j, (line, color, font)) in [
        (plan.name[ui.en as usize].to_owned(), GOLD, 20),
        (format!("{size} · {tier}"), MINT, 17),
        (isle.title(ui.en).to_owned(), PAPER, 16),
        (crate::loot::hint(isle.biome, ui.en).to_string(), MINT, 15),
        (
            offshore::distance(isle.p - route::origin(d), ui.en),
            PAPER,
            15,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        ui.text(
            &line,
            point + vec2(0., j as f32 * 25. - 50.),
            font,
            color,
            260.,
        );
    }
}

impl Maps {
    /// 实机验收复用正常投影：第一张为完整总览，第二张在放大后命中三级徽章。
    pub(crate) fn preview_cursor(&self, d: &Island, frame: u32) -> Vec2 {
        if frame == 418 {
            return Vec2::ZERO;
        }
        layout(self.view, d)
            .iter()
            .find(|b| b.level == 3)
            .unwrap()
            .center
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::Mode;

    #[test]
    fn fifteen_distinct_badges_match_real_islands_and_never_reveal_fog() {
        let m = Maps::default();
        let mut d = Island {
            rules: Mode::Creative,
            ..Default::default()
        };
        let explored = d.explored.clone();
        for seed in 0..12 {
            d.world = crate::world::World::seeded(seed);
            let badges = layout(m.view, &d);
            let mut counts = [0; 3];
            for (i, b) in badges.iter().enumerate() {
                counts[b.level as usize - 1] += 1;
                assert!(inset(CHART, HIT).contains(b.center));
                assert!(
                    badges[..i]
                        .iter()
                        .all(|q| q.center.distance(b.center) > 2. * HIT)
                );
                assert_eq!(hover(m.view, &d, &badges, b.anchor), Some(b.island));
                assert_eq!(
                    hover(m.view, &d, &badges, b.center + Vec2::X * 7.),
                    Some(b.island)
                );
                assert_eq!(
                    m.destination(
                        &d,
                        &Controls {
                            right: true,
                            pointer: b.center,
                            ..Default::default()
                        }
                    ),
                    Some(b.island.p)
                );
            }
            assert_eq!(counts, [6, 6, 3]);
            d.rules = Mode::default();
            assert!(layout(m.view, &d).is_empty());
            assert!(hover(m.view, &d, &badges, badges[0].anchor).is_none());
            assert!(hover(m.view, &d, &badges, badges[0].center).is_none());
            d.rules = Mode::Creative;
        }
        assert!(d.marks.is_empty());
        assert!(d.explored == explored);
    }

    #[test]
    fn preview_zoom_avoids_player_and_pin_without_intercepting_pin_mode() {
        let mut m = Maps::default();
        let mut d = Island::default();
        crate::ocean_preview::chart(&mut m, &mut d, 418);
        assert!(m.show_all);
        assert_eq!(layout(m.view, &d).len(), 15);
        crate::ocean_preview::chart(&mut m, &mut d, 419);
        let cursor = m.preview_cursor(&d, 419);
        d.marks.push(m.view.world(cursor));
        let next = m.preview_cursor(&d, 419);
        assert!(next.distance(cursor) > 20.);
        assert!(next.distance(m.view.screen(d.player)) > 20.);
        assert_eq!(
            hover(m.view, &d, &layout(m.view, &d), next).unwrap().p,
            d.player
        );
        m.shape = Some(pins::Shape::Home);
        assert!(
            m.destination(
                &d,
                &Controls {
                    right: true,
                    pointer: next,
                    ..Default::default()
                }
            )
            .is_none()
        );
    }
}
