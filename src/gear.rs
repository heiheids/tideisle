//! 单件装备的随机属性直接随 Stack 保存。制造预览不掷骰，移动、熔炼不重掷。
use crate::{
    items::{self, Stack},
    save::Island,
};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
#[derive(Default, Clone, Copy, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Roll {
    pub grade: u8,
    pub mods: [u8; 3],
}
mod marks;
mod reforge;
pub use reforge::{REFORGE_LIMIT, price, reforge, salvage, salvage_batch};
mod procs;
#[cfg(test)]
mod tests;
pub use marks::badges;
pub use procs::{
    CRIT_MULTIPLIER, DETONATE_RADIUS, crit, detonate, leech, pierce, proc_desc, push, stun,
};

// 旧档：1..=30 基础、31..=45 元素。只在末尾追加六组触发词条，不改变原编号。
const MAX_MOD: u8 = 45 + procs::NAMES.len() as u8 * 5;
impl Roll {
    // 单件角标与战斗共用解码，固定按雷、冰、火排列，与镶嵌顺序无关。
    fn merge_elements(self, levels: &mut [u8; 3]) {
        for v in self.mods.into_iter().filter(|v| (31..=45).contains(v)) {
            let k = kind(v) - 6;
            levels[k] = levels[k].max(rank(v));
        }
    }
    pub fn empty(&self) -> bool {
        *self == Self::default()
    }
}
pub const COLORS: [u32; 5] = [0xe2e7ed, 0x76ee94, 0x62cdff, 0xd597ff, 0xffbd49];
pub const GRADES: [[&str; 2]; 5] = [
    ["普通", "Common"],
    ["精良", "Fine"],
    ["稀有", "Rare"],
    ["史诗", "Epic"],
    ["传说", "Legend"],
];
const AFFIX: [[&str; 2]; 6] = [
    ["强攻", "Power"],
    ["坚韧", "Guard"],
    ["轻盈", "Speed"],
    ["节食", "Satiety"],
    ["节水", "Hydration"],
    ["幸运", "Luck"],
];
pub fn axe(id: usize) -> bool {
    matches!(id, 30 | 34 | 37)
}
pub fn weapon(id: usize) -> bool {
    matches!(id, 222..=241 | 360..=365)
}
pub fn equipment(id: usize) -> bool {
    weapon(id) || items::slot(id).is_some()
}
pub fn unique(id: usize) -> bool {
    equipment(id) || id == 274
}
pub fn cap(s: Stack) -> usize {
    1 + s.roll.grade as usize / 2
}
pub fn level(id: usize) -> usize {
    match id {
        222..=241 => 1 + (id - 222) / 4,
        360..=363 => 5,
        364 | 365 => 6,
        40..=43 => 1,
        242..=245 => 2,
        44..=47 => 3,
        246..=249 => 4,
        48..=51 => 5,
        275..=278 => 6,
        _ => 1,
    }
}
pub fn armor(s: Stack) -> f32 {
    if s.n > 0 && matches!(items::slot(s.id), Some(0..=3)) {
        level(s.id) as f32 * 2. + s.roll.grade as f32
    } else {
        0.
    }
}
pub fn valid(s: Stack) -> bool {
    if s.id == items::CANTEEN {
        return s.n == 1 && s.reforges <= 5 && s.roll.empty();
    }
    if s.reforges > REFORGE_LIMIT || s.reforges != 0 && (!weapon(s.id) || s.n != 1) {
        return false;
    }
    let r = s.roll;
    if !unique(s.id) {
        return r == Roll::default();
    }
    if r.grade > 4 || s.n > 1 && !matches!(s.id,27..=29|40..=51) {
        return false;
    }
    if s.id == 274 {
        return (1..=MAX_MOD).contains(&r.mods[0])
            && r.mods[1..] == [0, 0]
            && r.grade == rank(r.mods[0]) - 1;
    }
    r.mods.iter().enumerate().all(|(i, &v)| {
        v == 0
            || v <= MAX_MOD
                && i < cap(s)
                && !r.mods[..i].iter().any(|&x| x > 0 && kind(x) == kind(v))
    })
}
// 编号 0 空槽，1..=75 分成十五组，每组五个先天等级。
fn kind(v: u8) -> usize {
    (v as usize - 1) / 5
}
fn rank(v: u8) -> u8 {
    (v - 1) % 5 + 1
}
pub fn affix_name(v: u8, en: bool) -> &'static str {
    match v {
        1..=30 => AFFIX[kind(v)][en as usize],
        31..=45 => [
            ["连锁雷电", "Chain lightning"],
            ["冰缚", "Chill"],
            ["爆炎", "Nova"],
        ][kind(v) - 6][en as usize],
        46..=MAX_MOD => procs::NAMES[kind(v) - 9][en as usize],
        _ => "—",
    }
}
pub fn label(v: u8, en: bool) -> String {
    let name = affix_name(v, en);
    if !(1..=MAX_MOD).contains(&v) {
        return name.into();
    }
    if kind(v) >= 6 {
        return format!("{name} Lv.{}", rank(v));
    }
    format!(
        "{name} Lv.{} +{}%",
        rank(v),
        [4., 4., 2.5, 5., 5., 8.][kind(v)] * rank(v) as f32
    )
}
pub fn roll(id: usize, rare: bool) -> Roll {
    let grade = if rare {
        rand::gen_range(3, 5)
    } else {
        rand::gen_range(0, 3)
    };
    let mut mods = [0; 3];
    let count = if rare { 2 } else { 1 };
    for i in 0..count {
        loop {
            let k = if i == 0
                && (weapon(id) || rare)
                && rand::gen_range(0, 100) < if rare { 72 } else { 45 }
            {
                rand::gen_range(6, 9)
            } else if rand::gen_range(0, 3) == 0 {
                // 保留首槽的原元素概率；非元素池的三分之一可出触发词条。
                // 因此普通锻造也能获得 I、II 阶，稀有掉落可出 III 至 V 阶。
                rand::gen_range(9, 9 + procs::NAMES.len())
            } else {
                rand::gen_range(0, 6)
            };
            if mods[..i].iter().all(|&x| kind(x) != k) {
                mods[i] = k as u8 * 5
                    + rand::gen_range(if rare { 3 } else { 1 }, if rare { 6 } else { 3 });
                break;
            }
        }
    }
    debug_assert!(equipment(id));
    Roll { grade, mods }
}
/// 试穿只复制七件装备和当前手持物，比较与战斗使用同一套公式。
pub struct Loadout([Stack; 8]);
impl Loadout {
    pub(crate) fn weapon_only(hand: Stack) -> Self {
        let mut slots = [Stack::default(); 8];
        slots[7] = hand;
        Self(slots)
    }
    pub fn current(d: &Island) -> Self {
        let mut slots = [Stack::default(); 8];
        slots[..7].copy_from_slice(&d.gear);
        let hand = d.bag[56 + d.selected];
        if weapon(hand.id) || axe(hand.id) {
            slots[7] = hand;
        }
        Self(slots)
    }
    pub fn trial(&self, item: Stack) -> Self {
        let mut slots = self.0;
        if let Some(i) = items::slot(item.id) {
            slots[i] = item;
        } else if weapon(item.id) {
            slots[7] = item;
        }
        Self(slots)
    }
    // 同一元素只取最高阶，避免多件叠加令战斗失去节奏。
    pub fn elements(&self) -> [u8; 3] {
        // 霜晶戟的固有冰缚不占符槽，也不会随重铸、提取消失。
        let mut levels = if self.0[7].id == 365 && self.0[7].n > 0 {
            [0, 4, 0]
        } else {
            [0; 3]
        };
        for s in self.0.iter().filter(|s| s.n > 0) {
            s.roll.merge_elements(&mut levels);
        }
        levels
    }
    pub fn bonus(&self, key: usize) -> f32 {
        let value: u32 = self
            .0
            .iter()
            .filter(|s| s.n > 0)
            .flat_map(|s| s.roll.mods)
            .filter(|&v| v > 0 && kind(v) == key)
            .map(|v| rank(v) as u32)
            .sum();
        (value as f32 * [0.04, 0.04, 0.025, 0.05, 0.05, 0.08][key]).min(0.8)
    }
    pub fn guard(&self, d: &Island) -> f32 {
        (1. + self.0.iter().map(|s| armor(*s)).sum::<f32>() / 40. + self.bonus(1))
            * d.stats.defense()
            * d.record.defense()
            * (1. + d.bonds.bonus(2, d.time))
    }
    /// 轻盈缩短动作间隔和技能冷却；只在穿戴结算时生效，配方仍显示原始数值。
    pub fn delay(&self, base: f32) -> f32 {
        base * (1. - self.bonus(2))
    }
    pub fn strike(&self, d: &Island) -> (f32, f32, f32) {
        let (base, reach, period) = profile(self.0[7]);
        (
            base * d.stats.power()
                * (1. + self.bonus(0))
                * d.record.power()
                * (1. + d.bonds.bonus(1, d.time)),
            reach,
            self.delay(period),
        )
    }
    pub fn movement(&self, d: &Island) -> f32 {
        d.stats.speed()
            * (1. + d.bonds.bonus(3, d.time))
            * (1. + self.0[4].n as f32 * 0.18 + self.bonus(2))
    }
    pub fn luck(&self, d: &Island) -> f32 {
        d.stats.luck() + self.bonus(5) + self.0[6].n as f32 * 0.25
    }
    pub fn satiety(&self) -> f32 {
        self.bonus(3) + self.0[5].n as f32 * 0.12
    }
}
pub fn defense(d: &Island) -> f32 {
    Loadout::current(d).guard(d)
}
// 游戏数值：伤害、逻辑像素距离、动作间隔。
pub fn profile(s: Stack) -> (f32, f32, f32) {
    if s.n > 0 && axe(s.id) {
        let damage = match s.id {
            30 => 14.,
            34 => 16.,
            _ => 18.,
        };
        return (damage, 110., 0.52);
    }
    if s.n == 0 || !weapon(s.id) {
        return (12., 105., 0.38);
    }
    // 编号按剑、矛、锤、弓排列；出手由快到慢是剑、弓、矛、锤。
    // 同材质、同品质下，越慢单击越重；远程的持续伤害略低于贴身快剑。
    let (base, range, delay) = match s.id {
        360 => (36., 143., 0.66),
        361 => (30., 194., 0.60),
        362 => (24., 132., 0.48),
        363 => (32., f32::INFINITY, 0.68),
        364 => (23., 145., 0.49),
        365 => (31., 205., 0.63),
        _ => [
            (19., 115., 0.34),
            (28., 175., 0.56),
            (37., 108., 0.72),
            (20., f32::INFINITY, 0.40),
        ][(s.id - 222) % 4],
    };
    (
        base * (1. + 0.29 * (level(s.id) - 1) as f32 + 0.11 * s.roll.grade as f32),
        range,
        delay,
    )
}
pub fn border(s: Stack, r: Rect) {
    if s.n > 0 && unique(s.id) {
        draw_rectangle_lines(
            r.x + 2.,
            r.y + 2.,
            r.w - 4.,
            r.h - 4.,
            5.,
            Color::from_hex(COLORS[s.roll.grade as usize]),
        );
    }
}
/// 选择背包内的一件装备，提取到独立符文，或消耗指定符文。先校验再写入。
pub fn forge(b: &mut [Stack], index: usize, slot: usize, rune: Option<usize>) -> bool {
    let Some(&s) = b.get(index) else {
        return false;
    };
    if !equipment(s.id) || s.n != 1 || !valid(s) || slot >= cap(s) {
        return false;
    }
    let v = s.roll.mods[slot];
    if let Some(j) = rune {
        let Some(&r) = b.get(j) else {
            return false;
        };
        if v != 0
            || r.id != 274
            || r.n != 1
            || !valid(r)
            || s.roll
                .mods
                .iter()
                .any(|&x| x > 0 && kind(x) == kind(r.roll.mods[0]))
        {
            return false;
        }
        b[index].roll.mods[slot] = r.roll.mods[0];
        b[j] = Stack::default();
    } else {
        let Some(j) = b.iter().position(|x| x.n == 0) else {
            return false;
        };
        if v == 0 {
            return false;
        }
        b[j] = Stack {
            id: 274,
            n: 1,
            reforges: 0,
            roll: Roll {
                grade: rank(v) - 1,
                mods: [v, 0, 0],
            },
        };
        b[index].roll.mods[slot] = 0;
    }
    true
}
