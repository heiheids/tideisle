//! 地表 0..4 与 9 温和，5..7 昼间狩猎，8 与 10..12 夜间刷新。地牢守卫独立结算。
#[cfg(test)]
mod balance;
mod chief;
#[cfg(test)]
pub(crate) mod creative;
mod effects;
mod encounter;
mod spawn;
mod venom;
pub(crate) use encounter::visit;
mod charge;
mod challenge;
mod follow;
mod foragers;
mod frostwing;
mod guest;
mod omen;
mod plates;
pub mod pulse;
mod recoil;
mod release;
pub(crate) use release::{can_release, release};
mod ranch;
pub(crate) use ranch::{assist_target, draw_leads, lead, leading};
mod swarm;
mod swing;
use crate::ruins::{self, region};
use crate::{gear, items, save::Island, settlement, ui::Ui};
use macroquad::prelude::*;
pub use omen::bar;
use serde::{Deserialize, Serialize};
pub(crate) use swarm::raid_preview;
#[derive(Clone, Serialize, Deserialize)]
struct Beast {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lead: Option<ranch::Lead>,
    // 与实际剩余血量一起保存，避免读档、换代和切换难度重复乘算。
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    challenge: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chief: Option<chief::Chief>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    strain: Option<chief::Strain>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    recoil: Option<recoil::Recoil>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    follow: Option<follow::Follow>,
    #[serde(default)]
    chill: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    venom: Option<venom::Venom>,
    #[serde(default)]
    stun: f32,
    #[serde(default)]
    combo: u8,
    // 仅带步行动画的物种同步步距，休眠时保持姿态，旧档默认从首帧开始。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stride: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    routine: Option<foragers::Routine>,
    #[serde(default)]
    habitat: crate::biome::Biome,
    #[serde(skip)]
    owner: usize,
    #[serde(default)]
    level: u8,
    #[serde(default)]
    rank: u8,
    #[serde(default)]
    windup: Option<(Vec2, f32)>,
    kind: usize,
    p: Vec2,
    hp: f32,
    next: f32,
    left: bool,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Wild {
    animals: Vec<Beast>,
    #[serde(skip)]
    pens: ranch::Pens,
    /// 岛序与上次有玩家在场的时刻。清空房间也保留记录，避免读档或换人重复刷怪。
    #[serde(default)]
    visits: Vec<(usize, f32)>,
    spawn: f32,
    /// 共享的群岛时钟，不参与 swap_clock 的席位交换。
    #[serde(default)]
    next_night: f32,
    #[serde(skip)]
    surveyed: bool,
    swing: f32,
    #[serde(default)]
    pub hits: Vec<crate::combat::Hit>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub swings: Vec<swing::Swing>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pulses: Vec<pulse::Wave>,
}
#[test]
fn vault_guard_must_have_clear_path() {
    let mut d = Island::default();
    d.player = d
        .world
        .isles
        .iter()
        .find_map(|i| ruins::enter(&d.world, i.p, i.p))
        .unwrap();
    visit(&mut d);
    let mut r = ruins::at(&d.world, d.player).unwrap();
    let p = r.vault();
    d.player = p;
    // 隔出一格墙，保证两端仍可站立，且守卫到宝匣的距离保持不变。
    let guard = p + vec2(130., 0.);
    d.wild.animals.truncate(1);
    d.wild.animals[0].p = guard;
    assert!(d.wild.guarding(&r, p));
    r.unlock(&mut d, p).unwrap();
    assert!(d.loot.is_empty());
    let q = (p + vec2(74., 0.) - r.offset) / crate::dungeon::TILE;
    r.plan = std::rc::Rc::new(crate::dungeon::Plan::generate(&r.isle, 0));
    std::rc::Rc::get_mut(&mut r.plan)
        .expect("independent plan")
        .floor[q.y as usize * crate::dungeon::SIDE + q.x as usize] = false;
    assert!(r.fits(guard) && r.fits(p));
    assert!(!d.wild.guarding(&r, p));
    r.unlock(&mut d, p).unwrap();
    assert_eq!(d.loot.len(), 2 + usize::from(r.vein(&d.world)));
}
impl Wild {
    pub(crate) fn occupied_rooms(&self) -> impl Iterator<Item = usize> + '_ {
        self.animals
            .iter()
            .filter_map(|a| region(a.p))
            .chain(self.visits.iter().map(|v| v.0))
    }
    #[cfg(test)]
    pub fn quiet() -> Self {
        Self {
            spawn: f32::MAX,
            next_night: f32::MAX,
            ..Default::default()
        }
    }
    /// 与地牢索敌共用通路检测。先按距离筛选，避免为远处或其他副本的敌人采样。
    pub(crate) fn guarding(&self, room: &ruins::Interior, p: Vec2) -> bool {
        self.animals.iter().any(|a| {
            a.hp > 0.
                && hostile(a.kind)
                && a.p.distance_squared(p) < 220. * 220.
                && room.clear(p, a.p)
        })
    }
    pub fn valid(&self) -> bool {
        // 地表最多 128 只；每个群系内外两座遗迹，各有八个守卫。
        let rooms = crate::biome::ALL.len() * 2;
        self.next_night.is_finite()
            && self.animals.len() <= 128 + rooms * (7 * 3 + 1) + 3 * swarm::POPULATION
            && self.visits.len() <= rooms + 3
            && self.visits.iter().all(|(_, t)| t.is_finite())
            && self
                .animals
                .iter()
                .filter(|a| region(a.p).is_none())
                .count()
                <= 128
            && self.animals.iter().all(|a| {
                a.lead.as_ref().is_none_or(|l| l.valid(a))
                    && a.follow.is_none_or(follow::Follow::valid)
                    && a.recoil.is_none_or(recoil::Recoil::valid)
                    && a.windup.is_none_or(|(p, t)| p.is_finite() && t.is_finite())
                    && (a.kind < 13
                        || a.kind <= 24
                            && region(a.p).is_some()
                            && a.rank == if a.kind >= 22 { 2 } else { 0 })
                    && a.level <= 12
                    && a.rank <= 2
                    && a.valid_chief()
                    && a.p.is_finite()
                    && a.hp.is_finite()
                    && a.stun.is_finite()
                    && a.chill.is_finite()
                    && a.next.is_finite()
            })
    }
}
pub(crate) fn hostile(k: usize) -> bool {
    matches!(k,5..=8|10..=24)
}
// 以群岛半径确定基础等级。普通、精英、首领的生命值和尺寸共用同一组参数。
fn zone(w: &crate::world::World, p: Vec2) -> u8 {
    if let Some(i) = w.region(p) {
        return match i.ore {
            11..=13 => 1,
            14..=15 => 4,
            _ => 7,
        };
    }
    if p.length() > 2350. {
        7
    } else if p.length() > 1550. {
        4
    } else {
        1
    }
}
fn safe(p: Vec2) -> bool {
    p.length() < 800.
}
impl Beast {
    fn max_hp(&self) -> f32 {
        self.base_hp() * if self.challenge { 3. } else { 1. }
    }
    fn base_hp(&self) -> f32 {
        if self.kind >= 13 {
            return swarm::stats(self).hp;
        }
        let base = match self.kind {
            10 => 95.,
            11 => 56.,
            12 => 69.,
            8 => 55.,
            5..=7 => 34.,
            _ => 18.,
        };
        (base + self.level as f32 * 9.) * [1., 1.65, 3.][self.rank as usize]
    }
    fn skill(&self) -> (f32, f32, f32) {
        let m = crate::moves::pattern(self.kind, self.habitat);
        let delay = m.windup(self.rank, self.level);
        (
            m.radius,
            delay,
            m.power * [0.58, 0.78, 1.][self.rank as usize],
        )
    }
    fn advance(&mut self) {
        self.combo = (self.combo + 1) % 4;
    }
    fn phase(&self) -> usize {
        (self.combo as usize + if self.rank == 2 { 3 } else { 0 }) % 4
    }
    fn skin(&self) -> Option<usize> {
        let k = match self.kind {
            0 => 0,
            2 => 1,
            5 => 2,
            6 => 3,
            _ => return None,
        };
        self.habitat.art().map(|base| base + 16 + k)
    }
    fn size(&self) -> f32 {
        if self.kind >= 13 {
            return swarm::species(self.kind).size;
        }
        let base = match self.kind {
            8 | 10 => 82.,
            11 => 50.,
            12 => 68.,
            _ => 54.,
        };
        base + self.level as f32 * 2. + self.rank as f32 * 16.
    }
    fn tint(&self) -> Color {
        use crate::biome::Biome::*;
        match self.habitat {
            Snow => Color::from_hex(0xb9e8ff),
            Grove => Color::from_hex(0xffbfce),
            _ => WHITE,
        }
    }
    fn name(&self, en: bool) -> &'static str {
        if self.kind >= 13 {
            return swarm::species(self.kind).name[en as usize];
        }
        use crate::biome::Biome::*;
        if let Some(s) = self.strain {
            return s.name(self.rank == 2, en);
        }
        // 名称随栖息地而非图集索引变化；复用外形不代表同一种敌人。
        let local = match (self.habitat, self.kind, self.rank == 2) {
            (Snow, 0, _) => ["霜绒兔", "Rime hare"],
            (Snow, 2, _) => ["雪原鹿", "Snow stag"],
            (Snow, 5, _) => ["雪牙狼", "Snow wolf"],
            (Snow, 6, _) => ["白岭熊", "Alpine bear"],
            (Snow, 8, _) => ["极夜兽", "Polar stalker"],
            (Snow, 10, false) => ["寒晶岩卫", "Ice sentinel"],
            (Snow, 10, true) => ["冰川巨像", "Glacier titan"],
            (Grove, 0, _) => ["樱羽鸟", "Bloom bird"],
            (Grove, 2, _) => ["枫溪獭", "Maple otter"],
            (Grove, 5, _) => ["枫鳞鳄", "Maple croc"],
            (Grove, 6, _) => ["樱壳蟹", "Bloom crab"],
            (Grove, 8, _) => ["暮花兽", "Dusk prowler"],
            (Grove, 11, false) => ["落樱灵", "Petal spirit"],
            (Grove, 11, true) => ["花潮灵王", "Bloom sovereign"],
            _ => ["", ""],
        };
        if !local[0].is_empty() {
            return local[en as usize];
        }
        if self.owl() {
            return ["霜角夜枭", "Frostwing"][en as usize];
        }
        if let Some(id) = self.skin() {
            return [
                ["耳廓狐", "Fennec"],
                ["沙龟", "Tortoise"],
                ["金甲蝎", "Scorpion"],
                ["角蝰", "Horned viper"],
                ["火烈鸟", "Flamingo"],
                ["水獭", "Otter"],
                ["湾鳄", "Crocodile"],
                ["赤钳蟹", "Crab"],
                ["岩羊", "Ibex"],
                ["火蜥蜴", "Gecko"],
                ["熔牙野猪", "Lava boar"],
                ["熔岩蛇", "Magma snake"],
                ["雪兔", "Snow hare"],
                ["驯鹿", "Stag"],
                ["冰脊狼", "Ice wolf"],
                ["霜熊", "Frost bear"],
            ][id - 336][en as usize];
        }
        let boss = self.rank == 2;
        match (self.kind, boss, en) {
            (10, true, false) => "岩脊巨像",
            (11, true, false) => "沼泽之王",
            (12, true, false) => "熔心领主",
            (10, true, true) => "Colossus",
            (11, true, true) => "Bog King",
            (12, true, true) => "Inferno",
            (_, _, false) => {
                ["野猪", "毒蛇", "狼", "夜行兽", "", "石怪", "泥怪", "火焰怪"][self.kind - 5]
            }
            _ => [
                "Boar", "Viper", "Wolf", "Walker", "", "Golem", "Slime", "Ember",
            ][self.kind - 5],
        }
    }
}
fn night(t: f32) -> bool {
    !(60.0..180.).contains(&((t + 80.) % 240.))
}
/// 联机时每个生物只由最近的玩家结算一次，远处群岛独立模拟。
pub fn tick(d: &mut Island, dt: f32) -> Option<String> {
    // 房主开始本帧时固定归属。动物跨越两位玩家的中线后，下一帧才会换目标。
    if d.seat == 0 {
        ranch::tick(d, dt);
        if !d.wild.surveyed {
            d.wild.animals.retain(|a| {
                !hostile(a.kind) || region(a.p).is_some() || !spawn::protected(&d.world, a.p)
            });
            d.wild.surveyed = true;
        }
        chief::retire_remote(d);
        spawn::replenish(d);
        d.wild.pulses.retain(|p| p.alive(d.time));
        d.wild.hits.retain(|h| d.time - h.t < 0.55);
        d.wild.swings.retain(|s| d.time - s.t < 0.55);
        for a in &mut d.wild.animals {
            a.rotate(d.time, &d.world);
            a.follow = a.follow.filter(|f| f.age(d.time).is_some());
            a.recoil = a.recoil.filter(|r| r.age(d.time).is_some());
            // 离线和单席位无需为数千个休眠实体重复计算目标归属。
            if d.online.len() <= 1 {
                a.owner = 0;
                continue;
            }
            let area = region(a.p);
            a.owner = d
                .online
                .iter()
                .enumerate()
                .filter(|(_, p)| region(**p) == area)
                .min_by(|(_, p), (_, q)| {
                    p.distance_squared(a.p).total_cmp(&q.distance_squared(a.p))
                })
                .map_or(0, |(i, _)| i);
        }
    }
    simulate(d, dt)
}
impl Wild {
    pub fn swap_clock(&mut self, spawn: &mut f32, swing: &mut f32) {
        std::mem::swap(spawn, &mut self.spawn);
        std::mem::swap(swing, &mut self.swing);
    }
}
fn simulate(d: &mut Island, dt: f32) -> Option<String> {
    let mut msg = venom::tick(d);
    let dark = night(d.time);
    let defense = gear::defense(d);
    visit(d);
    let peaceful = d.rules.peaceful();
    spawn::local(d, dark);
    let w = &mut d.wild;
    let interior = ruins::at(&d.world, d.player);
    let clear = |a, b| {
        interior
            .as_ref()
            .map_or_else(|| settlement::clear_path(&d.world, a, b), |r| r.clear(a, b))
    };
    // 移动与攻击共用实体边界，但被新建围墙压住的生物可以向外脱离。
    let can_move = |a, b| {
        // 创造模式也可以在遗迹内建墙；房间本身可走并不代表没有围挡。
        settlement::can_move(&d.world, a, b)
            && interior.as_ref().is_none_or(|r| r.clear(a, b))
    };
    let land = |p: Vec2| {
        interior.as_ref().map_or_else(
            || d.world.distance(p) < -8. && !d.water.fresh(p, d.time),
            |r| r.fits(p),
        )
    };
    w.animals.retain(|a| {
        if region(a.p).is_some() || a.owner != d.seat || a.lead.is_some() {
            return true;
        }
        let dist = a.p.distance(d.player);
        if !hostile(a.kind) && dist > spawn::range(a.kind) && w.pens.enclosed(a.p) {
            return true;
        }
        if a.rank == 2 && dist > spawn::range(a.kind) {
            return true;
        }
        if a.rank != 2 && (dist > spawn::range(a.kind) || spawn::monster(a.kind) && !dark) {
            return false;
        }
        // 远处休眠只做距离检查。接近时再校验地表，村界已在读档、生成和移动时检查。
        spawn::asleep(a.kind, dist) || land(a.p) && (!hostile(a.kind) || !safe(a.p))
    });
    let s = &mut d.stats;
    if s.venom > 0. {
        s.venom = (s.venom - dt).max(0.);
        let multiplier = challenge::incoming(d.challenge, s.venom_boss, &d.name);
        s.hp = (s.hp - dt * 0.8 * multiplier).max(0.);
        if s.venom == 0. {
            s.venom_boss = false;
        }
    }
    let area = region(d.player);
    for (i, a) in w.animals.iter_mut().enumerate() {
        if a.owner != d.seat || region(a.p) != area || a.lead.is_some() {
            continue;
        }
        // 休眠判定优先用距离平方，避免为满图小怪计算开方或通路。
        if let Some(r) = &interior
            && !encounter::awake(r, a.p, d.player)
        {
            if a.windup.take().is_some() {
                a.advance();
                a.next = d.time + 1.55;
            }
            continue;
        }
        if a.stun > d.time {
            continue;
        }
        let delta = d.player - a.p;
        let dist = delta.length();
        if interior.is_none()
            && (spawn::asleep(a.kind, dist) || a.rank == 2 && dist > spawn::range(a.kind))
        {
            continue;
        }
        // 休闲与创造不执行任何攻击分支，命中后朝攻击者的反方向逃离。
        if peaceful {
            a.windup = None;
            if let Some(foragers::Routine::Flee(dir)) = a.routine
                && d.time < a.next
            {
                let direct = dir * dt * 120.;
                let move_by = if interior.is_none() {
                    crate::shore::slide(&d.world, a.p, direct, -8.)
                } else {
                    direct
                };
                if move_by == Vec2::ZERO {
                    continue;
                }
                for heading in [move_by, move_by.perp(), -move_by.perp()] {
                    let next = a.p + heading;
                    if land(next)
                        && can_move(a.p, next)
                        && (hostile(a.kind) || ranch::clear(&d.world, a.p, next))
                        && (!hostile(a.kind) || !spawn::protected(&d.world, next))
                    {
                        a.walk(a.p.distance(next));
                        a.p = next;
                        if heading.x.abs() > heading.length() * 0.15 {
                            a.left = heading.x < 0.;
                        }
                        break;
                    }
                }
                continue;
            }
        }
        if swarm::small(a.kind) {
            if !peaceful && let Some(room) = &interior {
                d.combat_until[0] = d.time + 0.45;
                if let Some(mut hit) = swarm::pursue(a, room, d.player, d.time, dt, defense) {
                    hit.damage *= challenge::incoming(d.challenge, false, &d.name);
                    s.hp = (s.hp + hit.damage).max(0.);
                    if a.kind == 14 && s.venom < 2. {
                        s.venom = 2.;
                        s.venom_boss = false;
                    }
                    w.hits.push(hit);
                }
            }
            continue;
        }
        let hunt = !peaceful
            && (interior.is_some()
                || hostile(a.kind)
                    && !safe(d.player)
                    && land(d.player)
                    && (dist
                        < if a.strain.is_some() {
                            if a.rank == 2 || a.hp < a.max_hp() {
                                465.
                            } else {
                                235.
                            }
                        } else if a.kind == 8 {
                            850.
                        } else if a.hp < a.max_hp() {
                            465.
                        } else if a.kind >= 10 {
                            310.
                        } else if !dark {
                            158.
                        } else {
                            0.
                        }));
        if !peaceful && hostile(a.kind) {
            let pattern = crate::moves::pattern(a.kind, a.habitat);
            let phase = a.phase();
            let action = pattern.actions[phase];
            let (radius, delay, base) = a.skill();
            let empowered = phase == 3;
            let reach = if empowered {
                if crate::moves::centered(a.kind) {
                    radius + 22.
                } else {
                    315.
                }
            } else {
                action.reach() + a.rank as f32 * 9.
            };
            let ready = hunt && dist <= reach && clear(a.p, d.player);
            if hunt || a.windup.is_some() {
                d.combat_until[usize::from(a.rank == 2)] = d.time + 0.45;
            }
            let mut hit = None;
            if let Some((point, end)) = a.windup {
                if d.time < end {
                    continue;
                }
                a.windup = None;
                if omen::seasonal(a) {
                    a.follow = Some(follow::Follow::released(d.time, action, delta, point));
                }
                if d.player.distance(point) <= radius && !safe(d.player) && clear(a.p, d.player) {
                    hit = Some(base + a.level as f32);
                }
                a.next = d.time + if a.kind == 10 { 2.25 } else { 1.55 };
                a.advance();
            } else if ready && a.next <= d.time {
                // 近身停步时也要转向。起手后锁定朝向，避免玩家绕背令蓄力左右闪烁。
                if delta.x.abs() > 2. {
                    a.left = delta.x < 0.;
                }
                if empowered {
                    a.windup = Some((
                        if crate::moves::centered(a.kind) {
                            a.p
                        } else {
                            d.player
                        },
                        d.time + delay,
                    ));
                    continue;
                }
                let base = if a.kind >= 22 {
                    swarm::species(a.kind).power
                } else {
                    [7., 4., 9., 12., 0., 16., 6., 10.][a.kind - 5]
                        + a.level as f32 * 1.6
                        + a.rank as f32 * 3.
                };
                hit = Some(base * action.scale());
                a.next = d.time + if a.kind == 10 { 2.15 } else { 1.66 };
                a.advance();
            }
            if let Some(raw) = hit {
                use crate::moves::Action::*;
                let damage = raw * a.offense() / defense
                    * challenge::incoming(d.challenge, a.rank == 2, &d.name);
                s.hp = (s.hp - damage).max(0.);
                let old_venom = s.venom;
                action.apply(s, empowered);
                if s.venom > old_venom {
                    s.venom_boss = a.rank == 2;
                }
                if a.ice() {
                    s.cold = s.cold.max(if empowered { 5. } else { 3.5 });
                    if !empowered {
                        a.follow = Some(follow::Follow::released(d.time, action, delta, d.player));
                    }
                } else if !empowered || !omen::seasonal(a) {
                    a.follow = Some(follow::Follow::new(d.time, action, delta));
                }
                let from = a.p;
                if matches!(action, Rush | Leap) && dist > 40. {
                    let next = a.p + delta.normalize_or_zero() * (dist - 31.).min(125.);
                    if land(next) && !spawn::protected(&d.world, next) && can_move(a.p, next) {
                        a.p = next;
                    }
                }
                w.hits.push(crate::combat::Hit {
                    from,
                    at: d.player,
                    t: d.time,
                    damage: -damage,
                    arc: false,
                    interrupt: false,
                    elements: match action {
                        Frost => [0, 1, 0],
                        Scorch => [0, 0, 1],
                        _ => [0; 3],
                    },
                    style: action.hit_style(),
                });
                msg = Some(format!("{}  -{:.0} HP", a.name(d.en), damage));
                continue;
            }
            if ready && dist < 48. {
                continue;
            }
        }
        let v = if hunt {
            delta.normalize_or_zero()
                * match a.kind {
                    8 => 114.,
                    10 => 54.,
                    11 => 96. + (d.time * 5.).sin() * 60.,
                    12 => 76.,
                    22..=24 => {
                        swarm::species(a.kind).speed
                            * if a.hp < a.max_hp() * 0.5 { 1.32 } else { 1. }
                    }
                    _ => 82.,
                }
        } else {
            foragers::steer(a, delta, d.time, &d.world.nodes)
                .unwrap_or_else(|| Vec2::from_angle(i as f32 * 2.3 + d.time * 0.49) * 16.)
        };
        if v == Vec2::ZERO {
            continue;
        }
        // 沿岸绕开淡水坑；每只动物保持同一侧绕行，避免两边反复抖动。
        let dt = dt * if a.chill > d.time { 0.42 } else { 1. };
        let v = if interior.is_none() {
            crate::shore::slide(&d.world, a.p, v * dt, -8.)
        } else {
            v * dt
        };
        if v.length_squared() < 0.00001 {
            continue;
        }
        let side = if i % 2 == 0 { 1. } else { -1. };
        for step in [
            v,
            v.perp() * side,
            (v.perp() * side - v) * 0.707,
            -v.perp() * side,
        ] {
            let next = a.p + step;
            if land(next)
                && can_move(a.p, next)
                && (hostile(a.kind) || ranch::clear(&d.world, a.p, next))
                && (!hostile(a.kind) || !spawn::protected(&d.world, next))
            {
                a.walk(next.distance(a.p));
                a.p = next;
                if step.x.abs() > step.length() * 0.15 {
                    a.left = step.x < 0.;
                }
                break;
            }
        }
    }
    msg
}
pub fn attack(d: &mut Island, p: Vec2) -> Option<String> {
    strike(d, p, None)
}
// None 为鼠标，Some 为键盘（true 重击）。键盘与左键共用角色出手时钟。
pub fn strike(d: &mut Island, p: Vec2, key: Option<bool>) -> Option<String> {
    let interior = ruins::at(&d.world, d.player);
    let clear = |a, b| {
        interior
            .as_ref()
            .map_or_else(|| settlement::clear_path(&d.world, a, b), |r| r.clear(a, b))
    };
    let hand = d.bag[56 + d.selected];
    let outfit = gear::Loadout::current(d);
    let (damage, _, period) = outfit.strike(d);
    let weapon = if hand.n > 0 && (gear::weapon(hand.id) || gear::axe(hand.id)) {
        hand.id
    } else {
        0
    };
    let style = crate::combat::style(weapon);
    if key == Some(true) && gear::axe(weapon) {
        return None;
    }
    let heavy = key == Some(true) && weapon != 0;
    if weapon == 0
        && !d.wild.animals.iter().any(|a| {
            region(a.p) == region(d.player)
                && (a.p - p - vec2(0., a.size() * 0.34)).length() < a.size() * 0.55
        })
    {
        return None;
    }
    // T 可插入连续普攻；独立技能时钟不让普通挥击把 T 键吞掉。
    if if heavy {
        d.heavy_until > d.time
    } else {
        d.wild.swing > d.time
    } {
        return Some("…".into());
    }
    // 入口保护双向生效，避免站在安全区无伤消耗首领。
    if interior
        .as_ref()
        .is_some_and(|r| r.gate().distance(d.player) <= 120.)
    {
        return Some(
            if d.en {
                "Step away from the gate to fight"
            } else {
                "离开石门保护范围后才能战斗"
            }
            .into(),
        );
    }
    let skill = crate::skills::attack(weapon, heavy);
    let (mut event, indices) = swing::Swing::aim(d, p, weapon, heavy, interior.as_ref(), &outfit);
    let elements = event.elements;
    let procs = event.procs;
    let w = &mut d.wild;
    let blocked = indices.iter().any(|&i| hostile(w.animals[i].kind))
        && interior.is_none()
        && !crate::shore::footing(d.rules, &d.world, d.player, d.time);
    if blocked && style != 3 || weapon == 0 && indices.is_empty() {
        return Some(
            if d.en {
                "Blocked or too far"
            } else {
                "距离过远或有阻挡"
            }
            .into(),
        );
    }
    if !blocked {
        event.impact = indices.first().map(|&i| w.animals[i].p);
    }
    w.swings.push(event);
    w.swing = d.time + period * if heavy { 1.16 } else { 1. };
    if heavy {
        d.heavy_until = d.time + skill.cooldown(&outfit);
    }
    let Some(&i) = indices.first().filter(|_| !blocked) else {
        return Some(String::new());
    };
    let target = w.animals[i].p;
    let secondary = if heavy {
        0.85
    } else {
        [0.56, 0.80, 0.68, 1., 1.][style]
    };
    let mut targets: Targets = indices
        .into_iter()
        .map(|j| (j, if j == i { 1. } else { secondary }, d.player, false))
        .collect();
    // 直接命中与爆炎重叠时取较高倍率，每个目标只结算一次。
    if elements[2] > 0 {
        let radius = crate::combat::blast(elements[2]);
        for (j, b) in w.animals.iter().enumerate() {
            if i == j
                || !hostile(b.kind)
                || b.p.distance(target) >= radius
                || !clear(target, b.p)
                || !clear(d.player, b.p)
            {
                continue;
            }
            let ratio = 0.35 + elements[2] as f32 * 0.075;
            if let Some(t) = targets.iter_mut().find(|t| t.0 == j) {
                t.1 = t.1.max(ratio);
            } else {
                targets.push((j, ratio, target, false));
            }
        }
    }
    chain(&d.wild, &mut targets, target, elements[0], clear);
    // 引爆最后追加倍率，不抢占雷链的跳跃目标。
    effects::explode(d, &mut targets, Some(i), procs);
    resolve(
        d,
        targets,
        Some(i),
        style,
        damage * skill.mult,
        elements,
        procs,
    )
}
// 每次攻击只共享一条闪电链；直击和已跳过的目标都不再参与选取。
type Targets = Vec<(usize, f32, Vec2, bool)>;
fn chain(
    w: &Wild,
    targets: &mut Targets,
    mut previous: Vec2,
    rank: u8,
    clear: impl Fn(Vec2, Vec2) -> bool,
) {
    for jump in 0..crate::combat::jumps(rank) {
        let next = w
            .animals
            .iter()
            .enumerate()
            .filter(|(j, b)| {
                hostile(b.kind)
                    && b.p.distance(previous) < 195.
                    && !targets.iter().any(|t| t.0 == *j)
                    && clear(previous, b.p)
            })
            .min_by(|(_, a), (_, b)| {
                a.p.distance_squared(previous)
                    .total_cmp(&b.p.distance_squared(previous))
            });
        let Some((j, b)) = next else { break };
        let ratio = f32::from(crate::combat::arc_percent(rank, jump)) / 100.;
        targets.push((j, ratio, previous, true));
        previous = b.p;
    }
}
// 普攻和主动技能共用打断时限、冰缚、硬直、经验及个人掉落，避免分支规则漂移。
fn resolve(
    d: &mut Island,
    targets: Vec<(usize, f32, Vec2, bool)>,
    primary: Option<usize>,
    style: usize,
    damage: f32,
    elements: [u8; 3],
    procs: [u8; 6],
) -> Option<String> {
    let w = &mut d.wild;
    let hand = d.bag[56 + d.selected];
    // 只有武器普攻（含溅射和连锁）带主目标。震潮即便手持武器也单独算伤害。
    // 使用每个目标的实际余血，照常走经验、掉落、打断和死亡反馈。
    let finish = d.rules.creative() && primary.is_some() && hand.n > 0 && gear::weapon(hand.id);
    let mut interrupted = false;
    let mut dead = vec![];
    for (j, ratio, from, arc) in targets {
        let b = &mut w.animals[j];
        let hit = effects::damage(b, style, damage * ratio, finish, procs);
        if primary.is_some() && hand.id == 364 && hand.n > 0 && hit > 0. && b.hp > hit {
            venom::apply(b, d.seat, d.time, hit);
        }
        if elements[1] > 0 {
            // 同一只怪由所有玩家共享。只延长到期时刻，不累加时长，也不让弱冰缚覆盖强冰缚。
            b.chill = b.chill.max(d.time + crate::combat::chill(elements[1]));
        }
        // 输入可能先于本帧 AI 结算到达；到点的读条留给 tick，不能再被迟到命中取消。
        let interrupt = b.windup.is_some_and(|(_, end)| d.time < end);
        if interrupt {
            b.windup = None;
            b.advance();
            b.next = d.time + 1.35;
            interrupted = true;
        }
        effects::drain(&mut d.stats.hp, b.hp, hit, procs);
        b.hp -= hit;
        // 记录受击实体与击退方向，确保隔壁的生物不会被别人的伤害吓跑。
        if d.rules.peaceful() {
            b.routine = Some(foragers::Routine::Flee(
                (b.p - from).try_normalize().unwrap_or(Vec2::X),
            ));
            b.next = d.time + 1.25;
        }
        d.combat_until[usize::from(b.rank == 2)] = d.time + 1.6;
        let event = crate::combat::Hit {
            t: d.time,
            from,
            at: b.p,
            style: if primary == Some(j) { style } else { 4 },
            elements,
            damage: hit,
            interrupt,
            arc,
        };
        recoil::Recoil::record(&mut b.recoil, &event);
        w.hits.push(event);
        effects::apply(b, from, hit, procs, &d.world, &d.water, d.time);
        if b.hp <= 0. {
            dead.push(j);
        }
    }
    let mut msg = if interrupted {
        if d.en {
            "Interrupted!"
        } else {
            "已打断蓄力"
        }
        .to_owned()
    } else {
        String::new()
    };
    dead.sort_unstable();
    for j in dead.into_iter().rev() {
        msg = defeated(d, j);
    }
    Some(msg)
}
// 三级地牢怪潮先判定是否掉装备，再由地牢掉落表独立判定品质。
fn swarm_drops(ticket: u8) -> bool {
    ticket < 25
}

#[test]
fn swarm_drop_rate_is_one_quarter() {
    assert_eq!((0..100).filter(|&ticket| swarm_drops(ticket)).count(), 25);
}

/// 普攻、技能和持续伤害共用一次击杀结算。
fn defeated(d: &mut Island, j: usize) -> String {
    let killed = d.wild.animals.swap_remove(j);
    let xp = if hostile(killed.kind) {
        crate::progress::victory(d, killed.kind, killed.level, killed.rank, killed.p)
    } else {
        String::new()
    };
    if killed.rank == 0 && swarm::small(killed.kind) && !swarm_drops(rand::gen_range(0, 100)) {
        return format!("{}{xp}", if d.en { "Swarm kill" } else { "击退怪潮" });
    }
    let item = crate::loot::trophy(
        d,
        killed.kind,
        killed.level,
        killed.rank,
        killed.p,
        killed.trophy(),
    );
    format!(
        "{} · {}{xp}",
        if d.en { "Loot" } else { "战利品" },
        items::name(item, d.en)
    )
}
/// 只供 --preview 使用，演示数据不进入真实存档。
pub fn preview_isle(d: &mut Island) {
    spawn::local(d, false);
    for _ in 0..16 {
        if d.wild.animals.iter().any(|a| a.rank == 2) {
            break;
        }
        chief::populate(d);
    }
}
pub fn preview(d: &mut Island) {
    d.wild.animals.clear();
    for (k, x, y, r) in [(10, -121., 0., 2), (11, 65., 97., 1), (12, 125., -50., 2)] {
        let mut a = Beast {
            lead: None,
            challenge: d.challenge,
            chief: None,
            strain: None,
            venom: None,
            chill: 0.,
            stun: 0.,
            combo: 0,
            stride: None,
            routine: None,
            habitat: Default::default(),
            owner: 0,
            windup: None,
            recoil: None,
            follow: None,
            kind: k,
            p: d.player + vec2(x, y),
            level: 7 + r,
            rank: r,
            hp: 1.,
            next: 0.,
            left: false,
        };
        a.hp = a.max_hp();
        d.wild.animals.push(a);
    }
    d.wild.preview_strength(d.time);
}
pub fn draw(d: &Island, o: Vec2, u: &Ui) {
    thread_local! {static ATLAS:Texture2D={let t=Texture2D::from_file_with_format(include_bytes!("../assets/wild.png"),None);t.set_filter(FilterMode::Nearest);t};}
    ATLAS.with(|tex| {
        // 先绘普通生物，最后画首领，避免紧贴首领的随从遮住动作预警。
        let area = region(d.player);
        let visible = |boss| d.wild.animals.iter().filter(move |a| (a.rank == 2) == boss && region(a.p) == area);
        let bounds = crate::viewport::bounds();
        for a in visible(false).chain(visible(true)) {
            let q = o + a.p;
            if a.kind >= 13 {
                let s = a.size();
                if q.x < bounds.x - s || q.x > bounds.right() + s || q.y < bounds.y - s || q.y > bounds.bottom() + s {
                    continue;
                }
            }
            let size = a.size();
            if a.chill>d.time{draw_ellipse_lines(q.x,q.y,size*0.42,9.,0.,3.,SKYBLUE);}
            if a.venom.is_some() {
                for i in 0..4 {
                    let t = (d.time * 0.85 + i as f32 * 0.25).fract();
                    let p = q + vec2((t * 7. + i as f32).sin() * size * 0.53, -size * t);
                    draw_circle_lines(p.x, p.y, 4. - 2. * t, 1.5, LIME);
                }
            }
            if a.stun>d.time{effects::stars(q-Vec2::Y*(size*0.85+10.),d.time);}
            let foot=q;
            let q=charge::draw(a,d.time,foot);
            let q=q+a.motion(d.time);
            if a.kind >= 13 {
                swarm::draw(a, q, d.time, o + d.player);
                continue;
            }
            if chief::draw(a,q,foot,d.time) || foragers::draw(a,q,foot,d.time) || frostwing::draw(a,d,q,foot) { continue; }
            if let Some(id)=a.skin(){
 let size=if a.kind==2 && matches!(a.habitat,crate::biome::Biome::Cedar | crate::biome::Biome::Snow){size*1.35}else{size};
 let bounce=(d.time*6.+a.p.x*0.04).sin();
 draw_ellipse(foot.x,foot.y,size*0.32,5.,0.,Color::new(0.,0.,0.,0.27));
 draw_texture_ex(u.icons,q.x-size*0.5,q.y-size*0.85+bounce*2.,a.tint(),DrawTextureParams{source:Some(crate::ui::habitat_source(id)),dest_size:Some(Vec2::splat(size)),flip_x:!a.left,..Default::default()});
 continue;
 }
            if a.kind>=10{
 thread_local!{static ELEMENTS:Texture2D={let t=Texture2D::from_file_with_format(include_bytes!("../assets/elementals.png"),None);t.set_filter(FilterMode::Nearest);t};}
 let row=a.kind-10+if a.rank==2{3}else{0};let f=(d.time*7.)as usize%6;
 draw_ellipse(foot.x,foot.y,size*0.33,6.,0.,Color::new(0.,0.,0.,0.26));
 ELEMENTS.with(|tex|draw_texture_ex(tex,q.x-size*0.5,q.y-size*0.88,a.tint(),DrawTextureParams{source:Some(Rect::new(f as f32*48.,row as f32*48.,48.,48.)),dest_size:Some(Vec2::splat(size)),flip_x:a.left,..Default::default()}));
 continue;
 }
            draw_ellipse(foot.x, foot.y, 16., 5., 0., Color::new(0., 0., 0., 0.23));
            draw_texture_ex(
                tex,
                q.x - size / 2.,
                q.y - size * 0.88,
                a.tint(),
                DrawTextureParams {
                    source: Some(Rect::new(
                        ((d.time * 6.) as usize % 6) as f32 * 32.,
                        a.kind as f32 * 32.,
                        32.,
                        32.,
                    )),
                    dest_size: Some(Vec2::splat(size)),
                    flip_x: a.left,
                    ..Default::default()
                },
            );
        }
    });
}
/// 范围标记贴地，人物、怪物和装备都在上层绘制。
pub fn warnings(d: &Island, o: Vec2) {
    let area = region(d.player);
    for a in &d.wild.animals {
        if !swarm::small(a.kind)
            && region(a.p) == area
            && (a.rank == 2 || a.windup.is_some() || a.follow.is_some())
        {
            omen::floor(a, d, o);
        }
    }
}

pub fn feedback(d: &Island, o: Vec2, u: &Ui) {
    for event in &d.wild.swings {
        if region(event.from) == region(d.player) {
            event.draw(o, d.time);
        }
    }
    let area = region(d.player);
    if d.wild
        .animals
        .iter()
        .any(|a| hostile(a.kind) && !swarm::small(a.kind) && region(a.p) == area)
    {
        crate::viewport::annotations(|scale| {
            let center = crate::viewport::DESIGN * 0.5;
            let origin = center + (o - center) * scale;
            let mut labels = Vec::new();
            let pinned = omen::pinned(d);
            for a in &d.wild.animals {
                if a.windup.is_some()
                    && region(a.p) == area
                    && !pinned.is_some_and(|b| std::ptr::eq(a, b))
                {
                    omen::caption(a, d, origin, scale, u, &mut labels);
                }
            }
            let ui = Ui {
                cursor: center + (u.cursor - center) * scale,
                ..*u
            };
            plates::draw(d, origin, scale, &ui, &labels, pinned);
        });
    }
    for hit in &d.wild.hits {
        hit.draw(o, d.time, u);
    }
}

#[test]
fn day_hunt_venom_night_pursuit_and_dawn() {
    let mut d = Island::default();
    d.wild.spawn = 1000.;
    d.player = spawn::test_coast(&d);
    let animal = |kind, p| Beast {
        lead: None,
        challenge: false,
        chief: None,
        strain: None,
        venom: None,
        chill: 0.,
        stun: 0.,
        combo: 0,
        stride: None,
        routine: None,
        habitat: Default::default(),
        owner: 0,
        windup: None,
        recoil: None,
        follow: None,
        kind,
        level: 1,
        rank: 0,
        p,
        hp: 34.,
        next: 0.,
        left: false,
    };
    d.wild.animals.push(animal(0, d.player));
    tick(&mut d, 0.1);
    assert_eq!(d.stats.hp, 100.);
    d.wild.animals.push(animal(6, d.player));
    tick(&mut d, 0.1);
    assert!(d.stats.hp < 100. && d.stats.venom > 0.);
    d.time = 140.;
    // 首岛可能有村落。选一段远离庇护区、淡水和岸线的追击路线。
    let (player, start) = d
        .world
        .isles
        .iter()
        .find_map(|s| {
            (0..16)
                .map(|i| Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.))
                .find(|dir| {
                    (0..=10).all(|i| {
                        let p = s.p + *dir * (i as f32 * 10.);
                        d.world.distance(p) < -12.
                            && !safe(p)
                            && !d.water.fresh(p, d.time)
                            && !crate::village::sanctuary(&d.world, p)
                    })
                })
                .map(|dir| (s.p, s.p + dir * 100.))
        })
        .unwrap();
    d.player = player;
    let mut hunter = animal(8, start);
    hunter.next = d.time + 1.; // 只验证追击，不让技能起手替代移动。
    d.wild.animals = vec![hunter];
    let dist = d.player.distance(d.wild.animals[0].p);
    tick(&mut d, 0.1);
    assert!(d.player.distance(d.wild.animals[0].p) < dist);
    d.time = 220.;
    tick(&mut d, 0.1);
    assert!(d.wild.animals.iter().all(|a| a.rank == 2));
}

#[test]
fn mainland_and_illuminated_outpost_keep_spawns_safe() {
    let mut d = Island::default();
    for hour in 0..48 {
        d.time = hour as f32 * 10.;
        tick(&mut d, 0.05);
        assert!(d.wild.animals.iter().all(|a| !hostile(a.kind)
            || spawn::monster(a.kind) && a.p.distance(d.player) > 15. * crate::world::BLOCK));
    }
    d.player = d
        .world
        .isles
        .iter()
        .find(|s| !crate::village::sanctuary(&d.world, s.p) && d.world.distance(s.p) < -50.)
        .unwrap()
        .p;
    assert!(d.world.place(273, d.player, d.time));
    // 新岛可能比灯光范围大：光照阻止圈内刷新，不阻止圈外敌人走入。
    // 每轮独立生成且不推进移动，熄灯后以同一范围为对照。
    let radius = settlement::radius(273);
    for lit in [true, false] {
        if !lit {
            d.world.built.clear();
        }
        let mut inside = false;
        for _ in 0..50 {
            d.time += 19.;
            d.wild.animals.clear();
            tick(&mut d, 0.);
            inside |= d
                .wild
                .animals
                .iter()
                .any(|a| hostile(a.kind) && a.p.distance(d.player) < radius);
        }
        assert_eq!(inside, !lit);
    }
}
#[test]
fn boss_telegraph_dodge_and_armor() {
    for kind in 10..=12 {
        let mut d = Island {
            time: 120.,
            ..Default::default()
        };
        let p = spawn::test_coast(&d);
        d.player = p;
        d.wild.spawn = 500.;
        d.wild.animals.push(Beast {
            lead: None,
            challenge: false,
            chief: None,
            strain: None,
            venom: None,
            chill: 0.,
            stun: 0.,
            combo: 0,
            stride: None,
            routine: None,
            habitat: Default::default(),
            owner: 0,
            kind,
            level: 9,
            rank: 2,
            p: p + vec2(18., 0.),
            next: 0.,
            left: true,
            hp: 500.,
            windup: None,
            recoil: None,
            follow: None,
        });
        tick(&mut d, 0.05);
        assert_eq!(d.stats.hp, 100.);
        let (_, end) = d.wild.animals[0].windup.unwrap();
        d.time = end + 0.01;
        d.player = p - vec2(115., 0.);
        tick(&mut d, 0.05);
        assert_eq!(d.stats.hp, 100.);
        d.player = p;
        d.wild.animals[0].combo = 0;
        d.time += 3.;
        tick(&mut d, 0.05);
        d.time += 2.;
        tick(&mut d, 0.05);
        // 高级首领可能造成过量伤害；比较原始命中而非被生命上限截断的差。
        let damage = -d.wild.hits.last().unwrap().damage;
        assert!(damage / d.wild.animals[0].offense() > 20.);
        for (i, slot) in d.gear.iter_mut().take(4).enumerate() {
            *slot = items::Stack {
                id: 48 + i,
                n: 1,
                ..Default::default()
            };
        }
        d.stats = Default::default();
        d.wild.animals[0].combo = 0;
        d.time += 3.;
        tick(&mut d, 0.05);
        d.time += 2.;
        tick(&mut d, 0.05);
        assert!((100. - d.stats.hp - damage / 2.).abs() < 0.01);
    }
}
#[test]
fn crafted_rolls_and_boss_loot_stay_in_tier() {
    let mut d = Island::default();
    d.player = d.world.isles[20].p;
    for _ in 0..256 {
        let crafted = gear::roll(222, false);
        assert!(crafted.grade < 3 && crafted.mods[0] > 0 && (crafted.mods[0] - 1) % 5 < 2);
        d.bag.fill(Default::default());
        d.time += 1.;
        d.wild.animals.push(Beast {
            lead: None,
            challenge: false,
            chief: None,
            strain: None,
            venom: None,
            chill: 0.,
            stun: 0.,
            combo: 0,
            stride: None,
            routine: None,
            habitat: Default::default(),
            owner: 0,
            kind: 12,
            level: 10,
            rank: 2,
            p: d.player,
            next: 0.,
            hp: 1.,
            left: true,
            windup: None,
            recoil: None,
            follow: None,
        });
        let p = d.player;
        assert!(attack(&mut d, p).is_some());
        let s = &d.loot[d.loot.len() - 2].item;
        assert!(matches!(s.id,27..=29|238..=241|275..=278|360..=363));
        assert!(gear::valid(*s));
        assert!(s.roll.grade >= 3);
    }
}

#[test]
fn shared_spawn_budget() {
    let mut d = Island::default();
    d.online = vec![d.player; 8];
    for cycle in 0..10 {
        d.time = cycle as f32 * 19.;
        for seat in 0..8 {
            d.seat = seat;
            d.wild.spawn = 0.;
            tick(&mut d, 0.05);
        }
        assert!(
            d.wild
                .animals
                .iter()
                .filter(|a| !spawn::monster(a.kind))
                .count()
                <= 8,
            "cycle {cycle}: {}",
            d.wild.animals.len()
        );
    }
}

#[test]
fn protected_town_radius() {
    let mut d = Island::default();
    for i in crate::village::towns(&d.world).collect::<Vec<_>>() {
        d.player = d.world.isles[i].p;
        for _ in 0..120 {
            d.time += 19.;
            tick(&mut d, 0.04);
            assert!(d.wild.animals.iter().all(|a| !hostile(a.kind)
                || !crate::village::sanctuary(&d.world, a.p)
                    && d.world.isles[i].distance(a.p) >= 60.));
        }
    }
}
pub fn preview_fauna(d: &mut Island) {
    preview(d);
    for (j, a) in d.wild.animals.iter_mut().enumerate() {
        a.kind = j;
        a.level = 1;
        a.rank = 0;
        a.hp = a.max_hp();
    }
}

#[test]
fn peaceful_rules_override_attacks_and_counterattacks() {
    for mode in [crate::rules::Mode::Relaxed, crate::rules::Mode::Creative] {
        let mut d = Island {
            rules: mode,
            ..Default::default()
        };
        d.time = 120.;
        d.player = spawn::test_coast(&d);
        d.wild.spawn = 999.;
        preview(&mut d);
        d.wild.animals.truncate(1);
        let a = &mut d.wild.animals[0];
        a.p = d.player + Vec2::X * 22.;
        a.windup = Some((d.player, 0.));
        let p = a.p - Vec2::Y * a.size() * 0.34;
        attack(&mut d, p).unwrap();
        assert!(d.combat_until[1] > 0.);
        for _ in 0..6 {
            d.time += 0.05;
            tick(&mut d, 0.05);
        }
        assert!(d.wild.animals[0].p.distance(d.player) > 38.);
        for _ in 0..120 {
            d.time += 0.05;
            d.wild.animals[0].p = d.player;
            tick(&mut d, 0.05);
        }
        assert_eq!(d.stats.hp, 100.);
        assert!(d.wild.animals[0].windup.is_none());
    }
}
