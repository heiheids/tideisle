//! 首领强度和区域等级分开存：后者仍驱动招式前摇、基础血量和原有掉落表。
use super::*;
use crate::biome::Biome::{Caldera, Dune, Meadow, Snow};
mod art;
#[cfg(test)]
mod tests;
pub(super) use art::draw;

const LIFE: f32 = 2. * 240.;
#[derive(Clone, Copy, Serialize, Deserialize)]
pub(super) struct Chief {
    born: f32,
    tier: u8,
    power: u8,
    armor: u8,
}

impl Chief {
    pub(super) fn spawn(rank: u8, now: f32) -> Option<Self> {
        Self::in_room(rank, now, 0)
    }
    pub(super) fn in_room(rank: u8, now: f32, tier: u8) -> Option<Self> {
        let first = tier.saturating_sub(1) * 2 + 1;
        (rank == 2).then(|| Self {
            born: now,
            tier: rand::gen_range(first, if tier == 0 { 10 } else { first + 3 }),
            power: rand::gen_range(95, 106),
            armor: rand::gen_range(95, 106),
        })
    }
    fn valid(self) -> bool {
        self.born.is_finite()
            && self.born >= 0.
            && (1..=9).contains(&self.tier)
            && (95..=105).contains(&self.power)
            && (95..=105).contains(&self.armor)
    }
    // 每一级两项独立浮动，八九级专门拉开与常规首领的差距。
    fn attack(self) -> f32 {
        [0.78, 0.89, 1., 1.14, 1.31, 1.53, 1.82, 2.4, 2.85][self.tier as usize - 1]
            * self.power as f32
            / 100.
    }
    fn defense(self) -> f32 {
        [0.78, 0.89, 1., 1.19, 1.42, 1.8, 2.4, 3.8, 5.2][self.tier as usize - 1] * self.armor as f32
            / 100.
    }
}

/// 专属种群保存在个体上，不能靠击杀位置猜测，避免普通冰川巨像掉出冰岛武器。
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Strain {
    Jade,
    Sand,
    Coral,
    Ice,
}
use Strain::*;
impl Strain {
    fn snake(i: usize) -> Self {
        [Jade, Sand, Coral][i % 3]
    }
    fn habitat(self) -> crate::biome::Biome {
        match self {
            Jade => Meadow,
            Sand => Dune,
            Coral => Caldera,
            Ice => Snow,
        }
    }
    pub(super) fn name(self, boss: bool, en: bool) -> &'static str {
        (match (self, boss) {
            (Jade, false) => ["翠竹蛇", "Jade viper"],
            (Sand, false) => ["金沙蝰", "Sand asp"],
            (Coral, false) => ["珊瑚蛇", "Coral snake"],
            (Jade, true) => ["碧毒蛇王", "Jade king"],
            (Sand, true) => ["金冠蛇王", "Crown asp"],
            (Coral, true) => ["赤环蛇后", "Coral queen"],
            (Ice, _) => ["裂霜冰人", "Frost giant"],
        })[en as usize]
    }
}
impl Beast {
    fn strength(&self) -> Option<Chief> {
        self.chief.filter(|_| self.rank == 2)
    }
    pub(super) fn display_level(&self) -> u8 {
        if self.rank == 2 {
            self.strength().map_or(self.level.clamp(1, 9), |v| v.tier)
        } else {
            self.level
        }
    }
    pub(super) fn guard(&self) -> f32 {
        self.strength().map_or(1., |v| 1. / v.defense())
    }
    pub(super) fn offense(&self) -> f32 {
        self.strength().map_or(1., Chief::attack)
    }
    pub(super) fn ice(&self) -> bool {
        self.strain == Some(Ice)
    }
    pub(super) fn trophy(&self) -> Option<usize> {
        self.strain
            .filter(|_| self.rank == 2)
            .map(|s| if s == Ice { 365 } else { 364 })
    }
    pub(super) fn valid_chief(&self) -> bool {
        self.chief.is_none_or(|c| self.rank == 2 && c.valid())
            && self.strain.is_none_or(|s| {
                region(self.p).is_none()
                    && self.habitat == s.habitat()
                    && if s == Ice {
                        self.kind == 10 && self.rank == 2
                    } else {
                        self.kind == 6
                    }
            })
    }
    /// 仅房主推进。旧档首次载入补强度，不治疗；换代则彻底清空旧个体战斗状态。
    pub(super) fn rotate(&mut self, now: f32, world: &crate::world::World) {
        if self.rank != 2 {
            return;
        }
        let tier = region(self.p)
            .and_then(|i| world.isles.get(i))
            .map_or(0, |isle| {
                crate::ruins::tier(isle, crate::dungeon::Theme::of(isle))
            });
        let Some(old) = self.chief.as_mut() else {
            self.chief = Chief::in_room(2, now, tier);
            return;
        };
        // 旧档已生成的首领只收窄强度，不回血也不重置招式。
        let first = tier.saturating_sub(1) * 2 + 1;
        let span = if tier == 0 { 9 } else { 3 };
        old.tier = old.tier.clamp(first, first + span - 1);
        if now - old.born < LIFE {
            return;
        }
        let mut c = Chief::in_room(2, now, tier).unwrap();
        if c.tier == old.tier {
            c.tier = (old.tier - first + rand::gen_range(1, span)) % span + first;
        }
        self.chief = Some(c);
        if self.strain.is_some() && !self.ice() {
            let species = Strain::snake(rand::gen_range(0, 3));
            self.strain = Some(species);
            self.habitat = species.habitat();
        }
        self.hp = self.max_hp();
        self.chill = 0.;
        self.stun = 0.;
        self.combo = 0;
        self.next = now + 1.;
        self.routine = None;
        self.venom = None;
        self.windup = None;
        self.recoil = None;
        self.follow = None;
    }
}
impl Wild {
    /// 季节预览的前摇、打断、受击三帧需使用同一强度；否则最高级可秒杀并切换重生画面。
    pub(crate) fn preview_strength(&mut self, now: f32) {
        for a in self.animals.iter_mut().filter(|a| a.rank == 2) {
            a.chief = Some(Chief {
                born: now,
                tier: 3,
                armor: 100,
                power: 100,
            });
        }
    }
    pub(crate) fn room_boss_level(&self, hall: Vec2) -> Option<u8> {
        self.animals
            .iter()
            .find(|a| a.rank == 2 && region(a.p) == region(hall))
            .map(Beast::display_level)
    }
    pub(crate) fn migrate_rooms(&mut self) {
        for a in &mut self.animals {
            crate::ruins::migrate_point(&mut a.p);
            if let Some((target, _)) = &mut a.windup {
                crate::ruins::migrate_point(target);
            }
            a.follow = None;
            a.recoil = None;
        }
        self.hits.clear();
        self.swings.clear();
        self.pulses.clear();
    }
}

/// 远航数百岛后，不能让旧夜兽首领永久挤满地表。仅在名额紧张、寿命已满且
/// 全员离开时让普通地表首领退场，由下一轮夜间生态补位；特色岛和遗迹仍原地换代。
pub(super) fn retire_remote(d: &mut Island) {
    if d.wild.animals.len() < spawn::SURFACE_CAP / 2 || spawn::surface(d) < spawn::SURFACE_CAP / 2 {
        return;
    }
    d.wild.animals.retain(|a| {
        a.strain.is_some()
            || region(a.p).is_some()
            || a.chief.is_none_or(|c| d.time - c.born < LIFE)
            || std::iter::once(&d.player)
                .chain(&d.online)
                .any(|p| p.distance(a.p) <= spawn::range(a.kind))
    });
}

/// 按岛限额而非按玩家；联机不同席位在同一帧靠岸也不会重复刷王。
pub(super) fn populate(d: &mut Island) {
    let Some(s) = d.world.region(d.player) else {
        return;
    };
    let ice = s.special() == 3;
    if !ice && s.special() != 1 {
        return;
    }
    let on_isle = |a: &&Beast| a.strain.is_some() && s.distance(a.p) < 60.;
    let mut slots = spawn::SURFACE_CAP.saturating_sub(spawn::surface(d));
    let existing = d.wild.animals.iter().filter(on_isle);
    let boss = !existing.clone().any(|a| a.rank == 2) && (ice || rand::gen_range(0, 3) == 0);
    let count = existing.filter(|a| a.rank < 2).count();
    let goal = if ice { 0 } else { 5 + s.variant() as usize };
    for i in (count..goal).map(Some).chain(boss.then_some(None)) {
        if slots == 0 {
            break;
        }
        let strain = if ice {
            Ice
        } else {
            Strain::snake(i.unwrap_or_else(|| rand::gen_range(0, 3)) + s.variant() as usize)
        };
        for _ in 0..48 {
            let p = s.p
                + Vec2::from_angle(rand::gen_range(0., std::f32::consts::TAU))
                    * s.r
                    * rand::gen_range(0.12, 0.92);
            if s.distance(p) >= -8.
                || p.distance(d.player) < 135.
                || d.online.iter().any(|q| p.distance(*q) < 135.)
                || d.wild
                    .animals
                    .iter()
                    .any(|a| a.p.distance_squared(p) < 52. * 52.)
                || !spawn::dry(d, p)
                || spawn::protected(&d.world, p)
                || spawn::lit(&d.world, p)
            {
                continue;
            }
            let mut a = spawn::create(d, if ice { 10 } else { 6 }, p);
            a.habitat = strain.habitat();
            a.strain = Some(strain);
            if i.is_none() {
                a.rank = 2;
                a.level = 11;
                a.chief = Chief::spawn(2, d.time);
            }
            a.hp = a.max_hp();
            d.wild.animals.push(a);
            slots -= 1;
            break;
        }
    }
}
