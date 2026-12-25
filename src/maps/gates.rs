//! 生存海图仅标示探索过的地牢，创造海图显示全部。徽章布局仅使用屏幕像素，
//! 不生成地牢、不开雾，也不占用玩家的标记槽。只有悬停时才读取蓝图名。
use super::*;
use crate::{dungeon, ruins, world::Isle};

const HIT: f32 = 12.;

/// 未知入口仅提示八方位；精确航线只能指向已探索的门，不以坐标或标记揭雾。
fn guidance(d: &Island, selected: Option<Vec2>) -> (Option<Vec2>, Option<&'static str>) {
    let origin = route::origin(d);
    let mut gates: Vec<_> = d
        .world
        .isles
        .iter()
        .filter(|i| dungeon::site(&d.world.isles, i))
        .map(|i| i.p)
        .collect();
    gates.sort_by(|a, b| {
        a.distance_squared(origin)
            .total_cmp(&b.distance_squared(origin))
    });
    let dir = gates
        .iter()
        .find(|&&p| !d.explored.contains(p))
        .map(|&p| offshore::bearing(p - origin, d.en));
    gates.retain(|&p| d.explored.contains(p));
    let next = gates
        .iter()
        .position(|&p| Some(p) == selected)
        .map_or(0, |i| i + 1);
    (gates.get(next).or_else(|| gates.first()).copied(), dir)
}

impl Maps {
    pub(super) fn gate_click(&mut self, d: &Island, p: Vec2) -> bool {
        // 与创造模式的“显示全图”共用位置，两者互斥。
        if self.hunts || d.rules.creative() || !pins::REVEAL.contains(p) {
            return false;
        }
        if let Some(goal) = guidance(d, self.route).0 {
            self.plot(d, goal);
        }
        true
    }

    pub(super) fn draw_gate_guide(&self, d: &Island, ui: &Ui) {
        let (next, bearing) = guidance(d, self.route);
        if next.is_some() {
            ui.button(
                pins::REVEAL,
                ui.tr("已知地牢 · 再点换下一座", "Known gates · Tap to cycle"),
                false,
            );
        } else {
            ui.text(
                ui.tr("寻找地牢", "Find a dungeon"),
                pins::REVEAL.center(),
                19,
                GOLD,
                272.,
            );
        }
        let hint = match bearing {
            Some(dir) if ui.en => format!("New gate: sail {dir} · Numbers = tiers"),
            Some(dir) => format!("往{dir}寻找新入口 · 数字为等级"),
            None => ui
                .tr("地牢全部探明 · 数字为等级", "All charted · Numbers = tiers")
                .to_owned(),
        };
        ui.text(&hint, vec2(1040., 314.), 16, MINT, 282.);
    }
}

pub(crate) fn reset_status(d: &Island, isle: &Isle, en: bool) -> String {
    let rule = [
        "全队离开满10分钟后再进刷新",
        "All out for 10 min, then re-enter",
    ];
    let Some(id) = d.world.isles.iter().position(|s| s.p == isle.p) else {
        return rule[en as usize].into();
    };
    // 不把离线角色当作仍在地牢中的队友。
    if std::iter::once(&d.player)
        .chain(&d.online)
        .any(|&p| ruins::region(p) == Some(id))
    {
        return [
            "有人在内 · 全队离开后计时10分钟",
            "Occupied · 10 min once all leave",
        ][en as usize]
            .into();
    }
    match d.wild.reset_remaining(id, d.time) {
        // 快照不携带队友坐标；队友留在副本时访问记录会持续更新。
        // 头一秒显示全队离场规则，避免把停在 10:00 的数字误作正在倒数。
        None | Some(600) => rule[en as usize].into(),
        Some(0) => ["再次进入即可刷新", "Re-enter to reset"][en as usize].into(),
        Some(t) => format!(
            "{:02}:{:02} {}",
            t / 60,
            t % 60,
            [
                "后再进刷新 · 提前进入重新计时",
                "until reset · Entry restarts timer"
            ][en as usize]
        ),
    }
}

pub(super) struct Badge {
    island: Isle,
    anchor: Vec2,
    center: Vec2,
    level: u8,
}

/// 总览时近海十二岛可能挤进几十像素。沿岛心向外找最近空位，
/// 优先避开岛心、玩家和手动标记；最后仍给地牢留位置，避免密集插旗吞掉徽章。
pub(super) fn layout(v: Projection, d: &Island) -> Vec<Badge> {
    let sites: Vec<_> = d
        .world
        .isles
        .iter()
        .filter_map(|isle| {
            let p = v.screen(isle.p);
            (v.area.contains(p)
                && (d.rules.creative() || d.explored.contains(isle.p))
                && dungeon::site(&d.world.isles, isle))
            .then_some((*isle, p))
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
    pins::REVEAL.contains(p)
        || route::STOP.contains(p)
        || [1, 2, 3]
            .into_iter()
            .any(|k| offshore::button(k).contains(p))
}
pub(super) fn hit(badges: &[Badge], cursor: Vec2) -> Option<Isle> {
    badges
        .iter()
        .find(|b| b.center.distance_squared(cursor) <= HIT * HIT)
        .map(|b| b.island)
}

/// 徽章可在黑雾上，直接移到真实岛岸也能命中；生存模式仍走原探索检查。
pub(super) fn hover(v: Projection, d: &Island, badges: &[Badge], cursor: Vec2) -> Option<Isle> {
    if !v.area.contains(cursor) {
        return None;
    }
    let known = |i: &Isle| d.rules.creative() || d.explored.contains(i.p);
    hit(badges, cursor).filter(known).or_else(|| {
        if !d.rules.creative() && !d.explored.contains(v.world(cursor)) {
            return None;
        }
        d.world
            .region(v.world(cursor))
            .filter(|i| known(i) && dungeon::site(&d.world.isles, i))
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
    let point = offshore::tooltip(ui.cursor, 312., 162.);
    ui.boxy(rect(point.x - 156., point.y - 81., 312., 162.), INK);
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
        (reset_status(d, isle, ui.en), GOLD, 15),
    ]
    .into_iter()
    .enumerate()
    {
        ui.text(
            &line,
            point + vec2(0., j as f32 * 25. - 62.),
            font,
            color,
            296.,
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
    fn directions_do_not_plot_hidden_gates_and_known_gates_cycle() {
        let mut d = Island::default();
        let mut m = Maps::default();
        let mut sites: Vec<_> = d
            .world
            .isles
            .iter()
            .filter(|i| dungeon::site(&d.world.isles, i))
            .copied()
            .collect();
        sites.sort_by(|a, b| {
            a.p.distance_squared(d.player)
                .total_cmp(&b.p.distance_squared(d.player))
        });
        let click = Controls {
            pointer: pins::REVEAL.center(),
            pressed: true,
            ..Default::default()
        };
        assert!(is_button(click.pointer));
        for en in [false, true] {
            d.en = en;
            assert_eq!(
                guidance(&d, None),
                (None, Some(offshore::bearing(sites[0].p - d.player, en)))
            );
            assert!(!m.update(&mut d, &click, true));
            assert!(m.target(&d).is_none() && layout(m.view, &d).is_empty());
        }
        for i in [2, 4] {
            d.explored.reveal(sites[i].p);
        }
        let before = d.explored.clone();
        let badges = layout(m.view, &d);
        assert_eq!(badges.len(), 2);
        for b in &badges {
            assert_eq!(hover(m.view, &d, &badges, b.center), Some(b.island));
        }
        for i in [2, 4, 2] {
            assert!(!m.update(&mut d, &click, true));
            assert_eq!(m.target(&d), Some(sites[i].p));
            assert_eq!(d.explored, before);
            assert!(d.marks.is_empty());
        }
        for i in sites {
            d.explored.reveal(i.p);
        }
        assert!(guidance(&d, None).1.is_none());
    }

    #[test]
    fn countdown_uses_real_visits_and_reentry_not_wall_time() {
        let mut d = Island::default();
        let isle = *d
            .world
            .isles
            .iter()
            .find(|i| dungeon::site(&d.world.isles, i))
            .unwrap();
        let gate = ruins::enter(&d.world, isle.p, isle.p).unwrap();
        let visits = d.world.runs;
        assert!(reset_status(&d, &isle, false).contains("全队离开"));
        d.time = 12.;
        d.player = gate;
        crate::wild::visit(&mut d);
        assert!(reset_status(&d, &isle, true).contains("Occupied"));
        d.player = isle.p;
        d.time += 59.5;
        assert!(reset_status(&d, &isle, false).starts_with("09:01"));
        d.online.push(gate);
        assert!(reset_status(&d, &isle, false).contains("有人在内"));
        d.online.clear();
        d.player = gate;
        crate::wild::visit(&mut d);
        d.player = isle.p;
        d.time += 599.5;
        assert!(reset_status(&d, &isle, true).starts_with("00:01"));
        d.time += 0.5;
        assert_eq!(reset_status(&d, &isle, true), "Re-enter to reset");
        assert_eq!(d.world.runs, visits);
        d.player = gate;
        crate::wild::visit(&mut d);
        assert_eq!(
            d.world.runs[ruins::slot(&isle)],
            visits[ruins::slot(&isle)] + 1
        );
    }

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
