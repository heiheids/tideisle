//! 远洋速查只使用当前世界的真实岛心。复用原有临时航线，切换岛型、结束导航
//! 或更换世界时不需要另外保存游标，也不向存档、联机状态写入任何数据。
use super::*;

pub(crate) fn button(kind: u8) -> Rect {
    rect(898. + 96. * f32::from(kind - 1), 480., 92., 36.)
}

/// 地图 Y 轴向南。低于半个单位时读数已四舍五入为零，不再指示虚假的正东。
pub(super) fn bearing(delta: Vec2, en: bool) -> &'static str {
    if delta.length_squared() < 0.25 {
        return if en { "Here" } else { "此处" };
    }
    let sector = (delta.y.atan2(delta.x) / std::f32::consts::FRAC_PI_4).round() as i32;
    let names = if en {
        ["E", "SE", "S", "SW", "W", "NW", "N", "NE"]
    } else {
        ["东", "东南", "南", "西南", "西", "西北", "北", "东北"]
    };
    names[sector.rem_euclid(8) as usize]
}

/// 优先浮于指针上方；靠近图框上沿时翻到下方，不覆盖当前命中的徽章。
pub(super) fn tooltip(cursor: Vec2, width: f32, height: f32) -> Vec2 {
    let x = cursor
        .x
        .clamp(CHART.x + width * 0.5 + 4., CHART.right() - width * 0.5 - 4.);
    let offset = height * 0.5 + 16.;
    let y = if cursor.y - height - 16. >= CHART.y + 4. {
        cursor.y - offset
    } else {
        cursor.y + offset
    };
    vec2(x, y)
}

pub(super) fn distance(delta: Vec2, en: bool) -> String {
    format!("{} · {:.0} px", bearing(delta, en), delta.length())
}

/// 仅在点击或悬停按钮时排序；同距保留世界生成顺序，保证下一座有确定含义。
fn next(d: &Island, kind: u8, selected: Option<Vec2>) -> Option<(Vec2, usize, usize)> {
    let start = route::origin(d);
    let mut islands: Vec<_> = d
        .world
        .isles
        .iter()
        .filter(|i| i.special() == kind && d.explored.contains(i.p))
        .map(|i| i.p)
        .collect();
    if islands.is_empty() {
        return None;
    }
    islands.sort_by(|a, b| {
        a.distance_squared(start)
            .total_cmp(&b.distance_squared(start))
    });
    let count = islands.len();
    let index = islands
        .iter()
        .position(|&p| Some(p) == selected)
        .map_or(0, |i| (i + 1) % count);
    Some((islands[index], index + 1, count))
}

impl Maps {
    pub(super) fn offshore_click(&mut self, d: &Island, cursor: Vec2) -> bool {
        if self.hunts {
            return false;
        }
        let Some(kind) = (1..=3).find(|&k| button(k).contains(cursor)) else {
            return false;
        };
        if let Some((goal, _, _)) = next(d, kind, self.route) {
            self.plot(d, goal);
        }
        true
    }

    pub(super) fn draw_offshore(&self, d: &Island, ui: &Ui) {
        let selected = self
            .target(d)
            .and_then(|p| d.world.isles.iter().find(|i| i.p == p))
            .map(|i| i.special());
        let mut hint = ui
            .tr(
                "点击导航最近岛 · 再点换下一座",
                "Click for nearest · Repeat for next",
            )
            .to_owned();
        for (kind, label) in [
            (1, ui.tr("蛇岛", "Serpent")),
            (2, ui.tr("森林岛", "Forest")),
            (3, ui.tr("冰山岛", "Iceberg")),
        ] {
            let r = button(kind);
            let active = selected == Some(kind);
            let hover = r.contains(ui.cursor);
            ui.boxy(
                r,
                if active {
                    GOLD
                } else if hover {
                    0xfffef0
                } else {
                    PAPER
                },
            );
            emblem(r.center() - vec2(31., 0.), kind);
            ui.text(label, r.center() + vec2(10., 0.), 15, INK, 61.);
            if hover {
                hint = match next(d, kind, self.route) {
                    Some((goal, n, count)) => format!(
                        "{} {n}/{count} · {}",
                        if active {
                            ui.tr("下一座", "Next")
                        } else {
                            ui.tr("最近", "Nearest")
                        },
                        distance(goal - route::origin(d), ui.en)
                    ),
                    None => ui.tr("尚未探索此类岛屿", "Not discovered yet").to_owned(),
                };
            }
        }
        ui.text(&hint, vec2(1040., 535.), 15, GOLD, 280.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn click(m: &mut Maps, d: &mut Island, r: Rect) {
        assert!(!m.update(
            d,
            &Controls {
                pressed: true,
                pointer: r.center(),
                ..Default::default()
            },
            true
        ));
    }

    #[test]
    fn nearest_then_cycle_in_distance_order_without_touching_pins() {
        let mut m = Maps::default();
        let mut d = Island {
            player: vec2(-54000., 51000.),
            marks: vec![Vec2::ONE],
            ..Default::default()
        };
        for i in &d.world.isles {
            d.explored.reveal(i.p);
        }
        for kind in 1..=3 {
            let count = d.world.isles.iter().filter(|i| i.special() == kind).count();
            assert!(count > 1);
            let mut visited = vec![];
            let mut previous = 0.;
            for _ in 0..count {
                click(&mut m, &mut d, button(kind));
                let goal = m.target(&d).unwrap();
                assert!(
                    d.world
                        .isles
                        .iter()
                        .any(|i| i.special() == kind && i.p == goal)
                );
                assert!(!visited.contains(&goal));
                visited.push(goal);
                let dist = goal.distance_squared(d.player);
                assert!(dist >= previous);
                previous = dist;
                for p in [goal, d.player] {
                    assert!(CHART.contains(m.view.screen(p)));
                }
            }
            click(&mut m, &mut d, button(kind));
            assert_eq!(m.target(&d), Some(visited[0]));
        }
        click(&mut m, &mut d, route::STOP);
        assert!(m.route.is_none());
        assert_eq!(d.marks, [Vec2::ONE]);
    }

    #[test]
    fn missing_kind_and_hidden_controls_do_not_override_other_routes() {
        let mut m = Maps::default();
        let mut d = Island::default();
        click(&mut m, &mut d, button(3));
        assert!(m.route.is_none());
        let known = d.world.isles.iter().find(|i| i.special() == 3).unwrap().p;
        d.explored.reveal(known);
        assert_eq!(next(&d, 3, None), Some((known, 1, 1)));
        click(&mut m, &mut d, button(3));
        let previous = m.target(&d).unwrap();
        click(&mut m, &mut d, button(1));
        assert_eq!(m.target(&d), Some(previous));
        click(&mut m, &mut d, hunts::HUNT);
        assert!(!m.offshore_click(&d, button(2).center()));
        assert_eq!(m.target(&d), Some(previous));
    }

    #[test]
    fn tooltip_keeps_corners_visible_and_does_not_obscure_hover() {
        for x in [CHART.x, CHART.center().x, CHART.right()] {
            for y in [CHART.y, CHART.center().y, CHART.bottom()] {
                let cursor = vec2(x, y);
                for size in [vec2(252., 110.), vec2(234., 56.), vec2(234., 32.)] {
                    let center = tooltip(cursor, size.x, size.y);
                    assert!(CHART.contains(center - size * 0.5));
                    assert!(CHART.contains(center + size * 0.5));
                    assert!((center.y - y).abs() >= size.y * 0.5 + 15.);
                }
            }
        }
    }

    #[test]
    fn bearings_follow_chart_axes_and_localize() {
        for (x, y, zh, en) in [
            (1., 0., "东", "E"),
            (1., 1., "东南", "SE"),
            (0., 1., "南", "S"),
            (-1., 1., "西南", "SW"),
            (-1., 0., "西", "W"),
            (-1., -1., "西北", "NW"),
            (0., -1., "北", "N"),
            (1., -1., "东北", "NE"),
            (0., 0., "此处", "Here"),
        ] {
            assert_eq!(bearing(vec2(x, y), false), zh);
            assert_eq!(bearing(vec2(x, y), true), en);
        }
        assert_eq!(distance(vec2(3000., -4000.), true), "NE · 5000 px");
    }
}
