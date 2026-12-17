//! 等级只依赖入口，不随首领换代或联机角色切换而改变。
use super::{Interior, Isle};
use crate::{dungeon::Theme, gear, save::Island};

pub fn tier(isle: &Isle, theme: Option<Theme>) -> u8 {
    if theme.is_some() {
        3
    } else if isle.ore >= 16 {
        2
    } else {
        1
    }
}

pub fn tier_label(tier: u8, en: bool) -> &'static str {
    (match tier {
        1 => ["地牢 1 级 · 初期", "Tier 1 · Early"],
        2 => ["地牢 2 级 · 中期", "Tier 2 · Midgame"],
        _ => ["地牢 3 级 · 大后期", "Tier 3 · Endgame"],
    })[en as usize]
}

impl Interior {
    pub fn tier(&self) -> u8 {
        tier(&self.isle, self.plan.theme)
    }

    /// 只在通过入口时查当前角色，不要求拿着武器点门，也不会锁住出口。
    pub fn admission(&self, d: &Island) -> Result<String, String> {
        let tier = self.tier();
        let label = tier_label(tier, d.en);
        if tier == 3 && !d.rules.creative() {
            let level = d.record.level();
            let weapon = d
                .bag
                .iter()
                .filter(|s| s.n > 0 && gear::weapon(s.id))
                .map(|s| gear::level(s.id))
                .max()
                .unwrap_or(0);
            let armor = d.gear.iter().copied().map(gear::armor).sum::<f32>() as u32;
            // Only this hero's unexpired death drops in this exact room count.
            let recovery = d.loot.iter().any(|drop| {
                drop.death && drop.expires > d.time && super::region(drop.p) == super::region(self.gate())
            });
            if level < 8 || (!recovery && (weapon < 4 || armor < 32)) {
                return Err(if d.en {
                    format!(
                        "Tier 3 locked · Combat {level}/8 · Weapon {weapon}/4 · Armor {armor}/32"
                    )
                } else {
                    format!(
                        "3 级地牢未解锁 · 战斗 {level}/8 级 · 携带武器 {weapon}/4 阶 · 穿戴护甲 {armor}/32"
                    )
                });
            }
        }
        let exit = if crate::ui::touch_hints() {
            ["长按金色石门返回", "Hold the gold gate to leave"][d.en as usize]
        } else if d.en {
            "Right-click the gold gate to leave"
        } else {
            "右键金色石门返回"
        };
        Ok(format!(
            "{label} · {} · {exit}",
            self.plan.name[d.en as usize]
        ))
    }
}

#[test]
fn admission_is_personal_and_rescue_keeps_access() {
    use crate::{game::Game, input::Controls, items::Stack, save::Hero, world::SPAWN};
    let mut g = Game::default();
    let w = &g.data.world;
    let site = *w
        .isles
        .iter()
        .find(|i| Theme::of(i).is_some() && crate::dungeon::site(&w.isles, i))
        .unwrap();
    let room = super::at(w, super::enter(w, site.p, site.p).unwrap()).unwrap();
    let click = Controls {
        right: true,
        pointer: macroquad::prelude::vec2(640., 351.),
        ..Default::default()
    };
    g.data.player = site.p;
    g.data.en = true;
    g.update(&click, 0.016);
    assert_eq!(g.data.player, site.p);
    assert!(g.message.contains("Tier 3 locked"));
    let item = |id| Stack {
        id,
        n: 1,
        ..Default::default()
    };
    g.data.record.xp = 1110;
    g.data.bag[0] = item(234);
    for (i, slot) in g.data.gear.iter_mut().take(4).enumerate() {
        *slot = item(246 + i);
    }
    g.data.gear[0] = item(44);
    assert!(room.admission(&g.data).is_err());
    g.data.gear[0] = item(246);
    g.data.bag[0] = item(230);
    assert!(room.admission(&g.data).is_err());
    g.data.bag[0] = item(234);
    g.data.record.xp -= 1;
    assert!(room.admission(&g.data).is_err());
    g.data.record.xp += 1;
    g.data.others.push(Hero::default());
    assert!(g.data.swap_hero(1));
    assert!(room.admission(&g.data).is_err());
    assert!(g.data.swap_hero(1));
    g.update(&click, 0.016);
    assert_eq!(g.data.player, room.gate());
    assert!(g.message.contains("Tier 3 · Endgame"));
    let prize = item(238);
    let point = room.vault();
    g.data
        .loot
        .push(crate::loot::Drop::new(point, prize, g.data.time));
    g.data.stats.hp = 0.;
    g.update(&Default::default(), 0.016);
    assert_eq!(g.data.player, SPAWN);
    let drops = std::mem::take(&mut g.data.loot);
    let gear = std::mem::take(&mut g.data.gear);
    assert!(room.admission(&g.data).is_err());
    let mut drop = crate::loot::Drop::death(site.p, prize, g.data.time);
    g.data.loot.push(drop);
    assert!(room.admission(&g.data).is_err());
    drop.p = room.gate();
    g.data.loot[0] = drop;
    assert!(room.admission(&g.data).is_ok());
    g.data.loot[0].expires = g.data.time;
    assert!(room.admission(&g.data).is_err());
    g.data.gear = gear;
    g.data.loot = drops;
    g.data.player = site.p;
    g.update(&click, 0.016);
    assert_eq!(g.data.player, room.gate());
    g.data.player = point;
    assert_eq!(crate::loot::pickup(&mut g.data), Some(prize));
    g.data.player = room.gate();
    g.data.gear[0] = Default::default();
    g.update(&click, 0.016);
    assert_eq!(g.data.player, site.p);
}
