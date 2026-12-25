//! 战斗经历随角色保存。经验是累计值，等级由一张表推导，方便平衡调整。
use crate::save::Island;
use macroquad::prelude::Vec2;
use serde::{Deserialize, Serialize};

const THRESHOLDS: [u32; 12] = [0, 40, 110, 210, 350, 540, 790, 1110, 1510, 2000, 2590, 3290];
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub xp: u32,
    pub kills: u32,
    pub elites: u32,
    pub bosses: [u32; 3],
}
impl Record {
    pub fn level(self) -> usize {
        THRESHOLDS.partition_point(|x| *x <= self.xp)
    }
    pub fn power(self) -> f32 {
        1. + (self.level() - 1) as f32 * 0.02
    }
    pub fn defense(self) -> f32 {
        1. + (self.level() - 1) as f32 * 0.01
    }
    pub fn bar(self) -> (u32, u32) {
        let i = self.level();
        let floor = THRESHOLDS[i - 1];
        (
            self.xp - floor,
            THRESHOLDS.get(i).copied().unwrap_or(floor) - floor,
        )
    }
    fn credit(&mut self, kind: usize, level: u8, rank: u8) -> u32 {
        let value = if rank == 0 && (13..=21).contains(&kind) {
            1 // 怪潮按群计量，避免一轮直接刷满战斗等级。
        } else {
            (6 + level as u32 * 3) * [1, 2, 5][rank as usize]
        };
        self.kills = self.kills.saturating_add(1);
        if rank == 1 {
            self.elites = self.elites.saturating_add(1);
        }
        if rank == 2 && (10..=12).contains(&kind) {
            let count = &mut self.bosses[kind - 10];
            *count = count.saturating_add(1);
        }
        self.xp = self.xp.saturating_add(value).min(THRESHOLDS[11]);
        value
    }
}
/// 当前角色始终在 Island 顶层。访客行动时，被交换进对应在线槽的房主也可以参与。
pub fn victory(d: &mut Island, kind: usize, level: u8, rank: u8, p: Vec2) -> String {
    if rank == 2 {
        crate::achievements::boss(d);
    }
    for h in &mut d.others {
        if h.present && h.player.distance(p) <= 520. && h.stats.hp > 0. {
            h.record.credit(kind, level, rank);
        }
    }
    let before = d.record.level();
    let xp = d.record.credit(kind, level, rank);
    if before != d.record.level() {
        format!(
            "  ·  {} Lv.{}",
            if d.en { "Combat" } else { "战斗升级" },
            d.record.level()
        )
    } else if before < 12 {
        format!("  ·  +{xp} XP")
    } else {
        String::new()
    }
}

#[test]
fn shared_victory_stays_personal() {
    let mut d = Island {
        name: "Host".into(),
        ..Default::default()
    };
    for i in 0..3 {
        d.others.push(crate::save::Hero {
            name: format!("Crew{i}"),
            present: i != 2,
            ..Default::default()
        });
    }
    d.others[1].player = Vec2::splat(1200.);
    d.swap_hero(1);
    let p = d.player;
    victory(&mut d, 10, 8, 2, p);
    assert_eq!(d.record.level(), 3);
    assert_eq!(d.record.bosses, [1, 0, 0]);
    assert_eq!(d.others[0].record, d.record);
    assert_eq!(d.others[1].record.xp, 0);
    assert_eq!(d.others[2].record.xp, 0);
    d.swap_hero(1);
    for _ in 0..500 {
        d.record.credit(7, 10, 1);
    }
    assert_eq!(d.record.bar(), (0, 0));
    assert!(d.record.power() < 1.23 && d.record.defense() < 1.12);
    let loaded: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
    assert_eq!(loaded.record, d.record);
    assert!(!loaded.others[0].present);
    assert_eq!(loaded.others[0].record.level(), 3);
}
