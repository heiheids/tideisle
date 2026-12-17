//! 触发型词条：战斗和悬停描述共享数值。0 阶表示没有此效果，百分比返回整数。
use super::{Loadout, kind, rank};

pub(super) const NAMES: [[&str; 2]; 6] = [
    ["眩晕", "Stun"],
    ["吸血", "Leech"],
    ["击退", "Knockback"],
    ["引爆", "Detonate"],
    ["暴击", "Crit"],
    ["破甲", "Pierce"],
];
pub const DETONATE_RADIUS: f32 = 100.;
pub const CRIT_MULTIPLIER: f32 = 1.5;

pub fn stun(rank: u8) -> f32 {
    0.12 * f32::from(rank.min(5))
}
pub fn leech(rank: u8) -> u8 {
    2 * rank.min(5)
}
pub fn push(rank: u8) -> f32 {
    12. * f32::from(rank.min(5))
}
pub fn detonate(rank: u8) -> u8 {
    8 * rank.min(5)
}
pub fn crit(rank: u8) -> u8 {
    5 * rank.min(5)
}
pub fn pierce(rank: u8) -> u8 {
    20 * rank.min(5)
}

impl Loadout {
    /// 与 NAMES 同序：眩晕、吸血、击退、引爆、暴击、破甲。相同效果只取全身最高阶。
    pub fn procs(&self) -> [u8; 6] {
        let mut levels = [0; 6];
        for v in self.0.iter().filter(|s| s.n > 0).flat_map(|s| s.roll.mods) {
            if (46..=75).contains(&v) {
                let level = &mut levels[kind(v) - 9];
                *level = (*level).max(rank(v));
            }
        }
        levels
    }
}

/// 仅返回效果说明；词条名与阶数由 label 统一生成。
pub fn proc_desc(v: u8, en: bool) -> String {
    if !(46..=75).contains(&v) {
        return String::new();
    }
    let r = rank(v);
    match (kind(v), en) {
        (9, _) => format!("{:.2} s", stun(r)),
        (10, false) => format!("实际伤害的 {}% 转为生命", leech(r)),
        (10, true) => format!("Heal {}% of damage", leech(r)),
        (11, _) => format!("{:.0} px", push(r)),
        (12, false) => format!("半径 {DETONATE_RADIUS} px · {}%伤害", detonate(r)),
        (12, true) => format!("{}% in {DETONATE_RADIUS} px", detonate(r)),
        (13, false) => format!("{}%概率 ×{CRIT_MULTIPLIER}", crit(r)),
        (13, true) => format!("{}% for ×{CRIT_MULTIPLIER}", crit(r)),
        (14, false) => format!("无视 {}% 护甲", pierce(r)),
        (14, true) => format!("Ignore {}% armor", pierce(r)),
        _ => unreachable!(),
    }
}
