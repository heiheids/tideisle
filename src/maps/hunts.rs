//! 海图寻宝：只列出真实存在的地牢入口，词条名从掉落模块获取，不单独维护映射表。
use super::*;
use crate::{
    biome::{ALL, Biome},
    dungeon, loot,
};
pub(super) const KEY: Rect = rect(898., 119., 136., 36.);
pub(super) const HUNT: Rect = rect(1045., 119., 133., 36.);
fn option(row: usize, outer: bool) -> Rect {
    rect(
        if outer { 1046. } else { 900. },
        190. + row as f32 * 58.,
        134.,
        29.,
    )
}
pub(crate) fn is_button(p: Vec2) -> bool {
    let row = ((p.y - 190.) / 58.).floor();
    let in_row = p.y >= 190. && (((p.y - 190.) % 58.) <= 29. || !(p.y - 190.).is_finite());
    KEY.contains(p) || HUNT.contains(p) || in_row && row.is_finite() && (0. ..3.).contains(&row) && [option(row as usize,false), option(row as usize,true)].iter().any(|r|r.contains(p)) || GREAT.iter().any(|&t| great_button(t).contains(p))
}
fn gate(d: &Island, biome: Biome, outer: bool) -> Option<Vec2> {
    let islands = &d.world.isles;
    islands
        .iter()
        .find(|i| {
            i.special() == 0
                && i.biome == biome
                && (i.ore >= 16) == outer
                && d.explored.contains(i.p)
                && dungeon::site(islands, i)
        })
        .map(|i| i.p)
}
use dungeon::Theme::{self, Hive, Necropolis, Palace};
const GREAT: [Theme; 3] = [Hive, Necropolis, Palace];
fn great_button(t: Theme) -> Rect {
    rect(1046., 514. + 35. * t as usize as f32, 134., 32.)
}
fn great_gate(d: &Island, t: Theme) -> Option<Vec2> {
    d.world
        .isles
        .iter()
        .enumerate()
        .find(|(index, i)| {
            Theme::of(i) == Some(t)
                && d.explored.contains(i.p)
                && crate::ruins::theme(&d.world, *index) == Some(t)
        })
        .map(|(_, i)| i.p)
}
impl Maps {
    pub(super) fn hunt_click(&mut self, d: &Island, p: Vec2) -> bool {
        if KEY.contains(p) || HUNT.contains(p) {
            self.hunts = HUNT.contains(p);
            return true;
        }
        if !self.hunts {
            return false;
        }
        for (row, b) in ALL.into_iter().enumerate() {
            for outer in [false, true] {
                if option(row, outer).contains(p) {
                    if let Some(goal) = gate(d, b, outer) {
                        self.plot(d, goal);
                    }
                    return true;
                }
            }
        }
        for t in GREAT {
            if great_button(t).contains(p) {
                if let Some(goal) = great_gate(d, t) {
                    self.plot(d, goal);
                }
                return true;
            }
        }
        false
    }
    pub(super) fn draw_hunts(&self, d: &Island, ui: &Ui) {
        for (row, b) in ALL.into_iter().enumerate() {
            let y = 162. + row as f32 * 58.;
            ui.boxy(rect(893., y, 294., 57.), 0x153d4a);
            let accent = b.palette()[0];
            draw_circle(912., y + 16., 9., col(0xffdb8c));
            draw_circle(912., y + 16., 7., col(accent));
            ui.text(b.name(ui.en), vec2(978., y + 16.), 17, PAPER, 106.);
            ui.text(
                &loot::favored(b, ui.en),
                vec2(1107., y + 16.),
                17,
                MINT,
                146.,
            );
            for outer in [false, true] {
                let r = option(row, outer);
                let Some(goal) = gate(d, b, outer) else {
                    ui.text(ui.tr("尚未探索", "Unknown"), r.center(), 16, PAPER, 125.);
                    continue;
                };
                let tier = if outer { "II" } else { "I" };
                let dist = route::origin(d).distance(goal);
                let label = format!("{tier} · {dist:.0}");
                ui.button(r, &label, self.route == Some(goal));
            }
        }
        for t in GREAT {
            let r = great_button(t);
            ui.text(
                t.name()[ui.en as usize],
                vec2(967., r.center().y),
                16,
                t.accent(),
                141.,
            );
            if let Some(goal) = great_gate(d, t) {
                let label = format!("III · {:.0}", route::origin(d).distance(goal));
                ui.button(r, &label, self.route == Some(goal));
            } else {
                let hint = if ui.en {
                    ["Serpent isle", "Wildwood", "Iceberg isle"]
                } else {
                    ["蛇岛", "森林岛", "冰山岛"]
                };
                ui.text(hint[t as usize], r.center(), 16, PAPER, 125.);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn click(map: &mut Maps, d: &mut Island, r: Rect) {
        assert!(!map.update(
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
    fn all_hunt_buttons_plot_real_gates() {
        let mut m = Maps::default();
        let mut d = Island::default();
        click(&mut m, &mut d, HUNT);
        click(&mut m, &mut d, option(0, false));
        assert!(m.route.is_none());
        for seed in 0..32 {
            d.world = crate::world::World::seeded(seed);
            for i in &d.world.isles {
                d.explored.reveal(i.p);
            }
            for t in GREAT {
                click(&mut m, &mut d, great_button(t));
                let pos = m.target(&d).unwrap();
                let index = d.world.isles.iter().position(|i| i.p == pos).unwrap();
                assert_eq!(crate::ruins::theme(&d.world, index), Some(t));
            }
            for (row, b) in ALL.into_iter().enumerate() {
                assert!(!loot::favored(b, true).is_empty());
                for outer in [false, true] {
                    click(&mut m, &mut d, option(row, outer));
                    let pos = m.target(&d).unwrap();
                    let i = d.world.isles.iter().find(|i| i.p == pos).unwrap();
                    assert_eq!(i.biome, b);
                    assert_eq!(i.ore >= 16, outer);
                    assert!(dungeon::site(&d.world.isles, i));
                }
            }
        }
        let last = m.route;
        click(&mut m, &mut d, KEY);
        click(&mut m, &mut d, option(0, false));
        assert_eq!(m.route, last);
        d.world.isles.clear();
        click(&mut m, &mut d, HUNT);
        click(&mut m, &mut d, option(0, false));
        assert!(m.target(&d).is_none());
    }
}
