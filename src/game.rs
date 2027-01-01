//! 只在世界层处理输入。拾取不改变移动意图；重动作有独占目标和三次落点。
use crate::{
    climate, fishing, food,
    input::Controls,
    inventory::Mode,
    items::{self, Stack},
    save::Island,
    sound::Cue,
    treasure, water, wild, world,
};
use macroquad::prelude::*;
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Loot {
    pub from: Vec2,
    pub item: usize,
    pub count: u32,
    pub life: f32,
}
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Work {
    pub at: Vec2,
    pub index: usize,
    pub progress: f32,
    pub tool: usize,
}
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Chip {
    pub at: Vec2,
    pub kind: usize,
    pub hit: u8,
    pub age: f32,
}
mod eating;
pub(crate) mod placement;
pub(crate) mod reclaim;
pub(crate) mod sample;
pub(crate) mod tide;
mod trees;
mod walk;
pub const REACH: f32 = 123.;
pub fn minimum_tool(kind: usize) -> usize {
    match kind {
        0 | 1 => 30,
        5 => 32,
        k => match world::required(k) {
            3 => 38,
            2 => 35,
            _ => 31,
        },
    }
}
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Game {
    pub data: Island,
    pub message: String,
    pub ttl: f32,
    pub sweep_delay: f32,
    // 房主为每个角色保留按下时的工具栏槽位和物品；不把输入锁存写进快照。
    #[serde(skip)]
    pub(crate) firing: Option<(usize, Option<usize>)>,
    pub line: fishing::Line,
    // 快照中保留最近一次成功事件，访客以游戏时间去重，不写入 Island。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trophy: Option<(f32, fishing::Trophy)>,
    pub facing: usize,
    pub moving: bool,
    pub drops: Vec<Loot>,
    pub step: f32,
    #[serde(skip)]
    pub cue: Option<Cue>,
    pub dirty: bool,
    pub dest: Option<Vec2>,
    #[serde(skip)]
    pub(crate) walk: walk::Walk,
    #[serde(skip)]
    pub(crate) dig_large: bool,
    #[serde(skip)]
    pub(crate) drag_light: Option<(Vec2, Vec2)>,
    #[serde(skip)]
    pub(crate) drag_start: Option<Vec2>,
    pub(crate) feed: crate::feed::Feed,
    // 同一手势若已操作设施、取消动作或打开界面，必须先松开再跟随。
    #[serde(skip)]
    pub(crate) right_used: bool,
    // 同一角色连续两次点地时才提示食用方式，不影响寻路。
    #[serde(skip)]
    pub(crate) meal_miss: Option<f32>,
    #[serde(skip)]
    pub(crate) shake_until: f64,
    /// 进食手势只在本次游戏内有效，随房主快照同步，不写进岛屿存档。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) eating: Option<eating::Bite>,
    pub work: Option<Work>,
    // 联机只同步最近一次落点；粒子在各客户端据此重建，不进入岛屿存档。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chip: Option<Chip>,
    pub mode: Option<Mode>,
    // 拆除会交换数组索引。面板绑定打开时的坐标，不能操作补位的另一台灶。
    #[serde(skip)]
    pub(crate) station_at: Option<Vec2>,
}
impl Game {
    pub(crate) fn station_matches(&self) -> bool {
        let Some(p) = self.station_at else {
            return true;
        };
        match self.mode {
            Some(Mode::Kitchen(i)) => self.data.world.fires.get(i) == Some(&p),
            Some(Mode::Machine(i)) => self
                .data
                .world
                .factory
                .units
                .get(i)
                .is_some_and(|s| s.p == p),
            Some(Mode::Bench) => self.data.world.built.iter().any(|s| s.p == p && s.id == 0),
            Some(
                m @ (Mode::Furnace(i)
                | Mode::Oven(i)
                | Mode::Sleep(i)
                | Mode::Chest(i)
                | Mode::Waystone(i)),
            ) => self.data.world.built.get(i).is_some_and(|s| {
                s.p == p
                    && matches!(
                        (m, s.id),
                        (Mode::Furnace(_), 7)
                            | (Mode::Oven(_), 292)
                            | (Mode::Sleep(_), 1)
                            | (Mode::Chest(_), 8)
                            | (Mode::Waystone(_), 279)
                    )
            }),
            _ => true,
        }
    }
    pub fn origin(&self) -> Vec2 {
        vec2(640., 375.) - self.data.player.round()
    }
    pub fn say(&mut self, s: impl Into<String>, cue: Cue) {
        self.message = s.into();
        self.feed.push(None, &self.message);
        self.ttl = 1.65;
        self.cue = Some(cue)
    }
    fn warn(&mut self, z: &str, e: &str) {
        self.say(if self.data.en { e } else { z }, Cue::Fail)
    }
    pub fn hand(&self) -> Option<usize> {
        let s = self.data.bag[56 + self.data.selected];
        (s.n > 0).then_some(s.id)
    }
    pub fn placing(&self) -> Option<usize> {
        if !self.data.rules.creative()
            && crate::ruins::at(&self.data.world, self.data.player).is_some()
        {
            return None;
        }
        match self.hand() {
            Some(i)
                if crate::lighting::lamp(i)
                    || crate::industry::placeable(i)
                    || crate::settlement::placeable(i)
                    || matches!(i, 289..=291) =>
            {
                Some(i)
            }
            Some(2 | 285) => Some(367), // 原料只借用小格预览，施工时限于回填坑洞。
            Some(placement::RAFT) => Some(placement::RAFT),
            Some(8) => Some(12),
            Some(i @ 325..=330) => Some(i),
            Some(75) => Some(18),
            Some(id) if crate::farm::seed(id).is_some() => crate::farm::seed(id),
            Some(i @ 71..=74) => Some(i - 58),
            Some(i @ 52..=63) => Some(i - 52),
            Some(i) if items::fill(i) => Some(i),
            _ => None,
        }
    }
    pub fn stop(&mut self) {
        self.drag_light = None;
        self.cancel_walk();
        self.drag_start = None;
        self.eating = None;
        self.firing = None;
        self.dest = None;
        self.moving = false;
        self.line = Default::default();
        self.work = None
    }
    fn face(&mut self, v: Vec2) {
        self.facing = if v.x.abs() > v.y.abs() {
            if v.x < 0. { 1 } else { 2 }
        } else if v.y < 0. {
            3
        } else {
            0
        }
    }
    // 先在副本上装入所有掉落。满包时不吞树苗、不重置资源计时。
    fn grant(&mut self, p: Vec2, rewards: &[(usize, u32)]) -> bool {
        let mut bag = self.data.bag.clone();
        if !rewards.iter().all(|&(id, n)| items::add(&mut bag, id, n)) {
            self.warn("背包空间不足", "Backpack full");
            return false;
        }
        self.data.bag = bag;
        let mut lines = vec![];
        for &(item, count) in rewards {
            self.drops.push(Loot {
                from: p,
                item,
                count,
                life: 0.82,
            });
            lines.push(format!("+{} {}", count, items::name(item, self.data.en)))
        }
        self.say(lines.join("   "), Cue::Pickup);
        true
    }
    fn pick(&mut self) -> bool {
        if let Some(s) = crate::loot::pickup(&mut self.data) {
            self.say(
                format!("+{} {}", s.n, items::name(s.id, self.data.en)),
                Cue::Pickup,
            );
            return true;
        }

        if !self.data.rules.creative()
            && crate::ruins::at(&self.data.world, self.data.player).is_some()
        {
            return false;
        }
        if let Some(msg) = crate::shore::pickup(&mut self.data) {
            self.say(msg, Cue::Pickup);
            return true;
        }
        let d = &self.data;
        let closest = d
            .world
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| {
                n.cooldown <= 0. && matches!(n.kind, 2 | 4 | 7 | 8) && n.p.distance(d.player) <= 70.
            })
            .min_by_key(|(_, n)| n.p.distance(d.player) as i32);
        if let Some((i, &n)) = closest {
            let id = match n.kind {
                2 => 75,
                4 => 5,
                7 => 6,
                _ => 7,
            };
            // 野草附带一份可直接播种的作物，不再从木材制作种苗。
            let mut drops = vec![(id, 2 + self.data.gear[5].n)];
            if id == 7 {
                drops.push((
                    [4, 67, 68, 69, 70, 422, 423, 424][rand::gen_range(0, 8usize)],
                    1,
                ));
            }
            if self.grant(n.p, &drops) {
                self.data.world.nodes[i].cooldown = world::respawn(n.kind)
            }
            return true;
        }
        if let Some(i) = d
            .world
            .built
            .iter()
            .enumerate()
            .filter(|(_, s)| s.ripe(d.time) && s.p.distance(d.player) < 76.)
            .min_by(|(_, a), (_, b)| {
                a.p.distance_squared(d.player)
                    .total_cmp(&b.p.distance_squared(d.player))
            })
            .map(|(i, _)| i)
        {
            let site = &d.world.built[i];
            let pair = crate::farm::produce::harvest(site.id, site.p, site.since);
            let single = [site.yield_at(d.time)];
            let rewards = pair.as_ref().map_or(single.as_slice(), |p| p.as_slice());
            if self.grant(site.p, rewards) {
                crate::farm::reap(&mut self.data.world, i, self.data.time);
            }
            return true;
        }
        false
    }
    fn interact(&mut self, p: Vec2) {
        self.right_used = true;
        if crate::farm::rake(self, p) {
            return;
        }
        if let Some((i, n)) = crate::village::talk(&self.data, p) {
            self.stop();
            self.mode = Some(Mode::Trade(i, n));
            return;
        }
        if crate::industry::tray::location(&self.data.world, p) {
            self.stop();
            return;
        }
        if matches!(self.hand(), Some(32 | 36 | 39))
            && let Some(msg) = crate::settlement::recover(&mut self.data, p)
        {
            self.stop();
            self.say(msg, Cue::Build);
            return;
        }
        if crate::settlement::toggle(&mut self.data, p) {
            self.stop();
            self.cue = Some(Cue::Tap);
            return;
        }
        if let Some(text) =
            water::drink(&mut self.data, p).or_else(|| treasure::claim(&mut self.data, p))
        {
            self.say(text, Cue::Tap);
            return;
        }
        if let Some(index) = crate::settlement::pick_fire(&self.data.world, p) {
            let fire = self.data.world.fires[index];
            if fire.distance(self.data.player) > 148. {
                self.right_used = false;
                return self.warn("走近篝火再烹饪", "Move closer to the fire");
            }
            self.stop();
            self.station_at = Some(self.data.world.fires[index]);
            self.mode = Some(Mode::Kitchen(index));
            self.cue = Some(Cue::Tap);
            return;
        }
        let Some((i, s)) = crate::settlement::pick(&self.data.world, p)
            .map(|i| (i, &self.data.world.built[i]))
            .filter(|(_, s)| matches!(s.id, 0 | 1 | 7 | 8 | 279 | 292))
        else {
            if let Some(i) = crate::industry::pick(&self.data.world, p)
                && !crate::industry::road(&self.data.world, p)
            {
                let pos = self.data.world.factory.units[i].p;
                if pos.distance(self.data.player) > 148. && !self.data.rules.creative() {
                    self.right_used = false;
                    return self.warn("请靠近机器", "Move closer");
                }
                self.stop();
                self.station_at = Some(pos);
                self.mode = Some(Mode::Machine(i));
                self.cue = Some(Cue::Tap);
                return;
            }
            let hand = self.hand();
            if let Some(msg) = crate::industry::interact(&mut self.data, p, hand) {
                self.stop();
                self.say(msg, Cue::Tap);
                return;
            }
            if self.shake_tree(p) {
                return;
            }
            if crate::farm::till(self, p) {
                return;
            }
            if self.coast_hint(p).is_some() {
                self.remove_fill(p);
            } else {
                self.right_used = false;
            }
            return;
        };
        if s.p.distance(self.data.player) > 148. {
            self.right_used = false;
            self.warn("请走近设施", "Move closer");
            return;
        }
        if s.id == 8 && !self.data.world.walkable(self.data.player) {
            self.warn("请先靠岸再打开箱子", "Land before opening a chest");
            return;
        }
        self.station_at = Some(s.p);
        self.mode = Some(match s.id {
            0 => Mode::Bench,
            1 => Mode::Sleep(i),
            292 => Mode::Oven(i),
            7 => Mode::Furnace(i),
            279 => Mode::Waystone(i),
            _ => Mode::Chest(i),
        });
        self.stop();
        self.cue = Some(Cue::Tap)
    }
    // 鼠标命中精灵下部，优先选手中工具所对应的目标。
    pub fn target(&self, p: Vec2) -> Option<usize> {
        self.data
            .world
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| {
                if n.kind < 2 {
                    return trees::hit(n, p);
                }
                if n.cooldown > 0.
                    || !(matches!(n.kind, 3 | 5 | 10..=17) || crate::stone::resource(n.kind))
                {
                    return false;
                }
                let v = n.p - p;
                let h = if n.kind == 5 { 23. } else { 51. };
                v.x.abs() < if n.kind == 5 { 29. } else { 40. } && (-9.0..h).contains(&v.y)
            })
            .min_by_key(|(_, n)| {
                ((n.p - p - vec2(0., 19.)).length() as i32)
                    + if can_hit(self.hand(), n.kind) { 0 } else { 80 }
            })
            .map(|(i, _)| i)
    }
    fn begin(&mut self, i: usize) {
        let n = self.data.world.nodes[i];
        if !can_hit(self.hand(), n.kind) {
            let req = minimum_tool(n.kind);
            let label = items::name(req, self.data.en);
            self.say(
                if self.data.en {
                    format!("Requires {label} or better")
                } else {
                    format!("需要{label}或更高等级工具")
                },
                Cue::Fail,
            );
            return;
        }
        self.stop();
        self.face(n.p - self.data.player);
        self.work = Some(Work {
            index: i,
            at: n.p,
            progress: 0.,
            tool: self.hand().unwrap(),
        })
    }
    fn strike(&mut self, dt: f32) {
        let armor: u32 = self.data.gear[..4]
            .iter()
            .filter(|s| s.n > 0)
            .map(|s| crate::gear::level(s.id) as u32)
            .sum();
        let w = self.work.as_mut().unwrap();
        // 同伴砍树或铺地板会压缩数组。只重新定位原目标，不把进度转给下一株。
        let nodes = &self.data.world.nodes;
        let same =
            |n: &world::Node| n.p == w.at && n.cooldown <= 0. && can_hit(Some(w.tool), n.kind);
        if !nodes.get(w.index).is_some_and(same) {
            let Some(index) = nodes.iter().position(same) else {
                self.stop();
                return;
            };
            w.index = index;
        }
        let prev = w.progress as usize;
        let tier = items::tier(w.tool);
        w.progress += dt
            * (2.45 + 0.45 * (tier - 1) as f32)
            * (1. + armor as f32 * 0.03)
            * self.data.stats.harvest();
        if w.progress as usize == prev {
            return;
        }
        let index = w.index;
        let n = self.data.world.nodes[index];
        let cue = match n.kind {
            0 | 1 => Cue::Wood,
            5 => Cue::Sand,
            _ => Cue::Rock,
        };
        let chip = Chip {
            at: n.p,
            kind: n.kind,
            hit: (w.progress as u8).min(3),
            age: 0.,
        };
        if w.progress < 3. {
            self.chip = Some(chip);
            self.cue = Some(cue);
            return;
        }
        self.work = None;
        let extra = tier as u32 + self.data.gear[5].n;
        let rewards = if crate::industry::has_tree(&self.data.world, n.p) {
            vec![
                (crate::industry::catalog::RUBBER, 2),
                (0, 4 + extra),
                (5, 1),
                (
                    crate::industry::catalog::RUBBER_TREE,
                    rand::gen_range(1, 4usize) as u32,
                ),
            ]
        } else {
            match n.kind {
                0 | 1 => trees::rewards(extra, self.data.world.fruit_tree(n.p)),
                3 => vec![(1, 4 + extra)],
                5 => vec![(
                    2,
                    4 + extra + u32::from(climate::tide(self.data.time) < 0.3) * 2,
                )],
                10 => vec![(10, rand::gen_range(5, 11))],
                id => vec![(id, 2 + extra)],
            }
        };
        if self.grant(n.p, &rewards) {
            self.chip = Some(chip);
            if n.kind < 2 {
                if crate::industry::has_tree(&self.data.world, n.p) {
                    crate::industry::cut_tree(&mut self.data.world, n.p);
                }
                self.data.world.nodes.remove(index);
                self.data.world.shakes.retain(|s| s.p != n.p);
                self.data.world.orchard.retain(|s| s.p != n.p);
            } else {
                self.data.world.nodes[index].cooldown = world::respawn(n.kind);
            }
            self.cue = Some(cue)
        }
    }
    // 只接受光标点中的水域，超距由钓竿等级拒绝，不自动吸附到附近海水。
    fn cast(&mut self, p: Vec2, rod: usize, fresh: bool) {
        self.stop();
        self.face(p - self.data.player);
        match self.line.cast(&self.data, p, rod, fresh) {
            Ok(()) => self.cue = Some(Cue::Fish),
            Err(e) => self.say(e, Cue::Fail),
        }
    }
    /// 攻击只负责瞄准和出手，不能改写键盘或右键的移动意图。
    fn try_attack(&mut self, p: Vec2, repeat: bool, key: Option<bool>) -> bool {
        let before = self.data.wild.swings.len();
        let Some(msg) = (match key {
            Some(heavy) => wild::strike(&mut self.data, p, Some(heavy)),
            None => wild::attack(&mut self.data, p),
        }) else {
            return false;
        };
        if msg != "…" && (!repeat || self.data.wild.swings.len() > before) {
            let cue = match self.hand().map(crate::combat::style) {
                Some(3) => Cue::Bow,
                Some(2) => Cue::Smash,
                _ => Cue::Slash,
            };
            if msg.is_empty() {
                self.cue = Some(cue);
            } else {
                self.say(msg, cue);
            }
        }
        true
    }
    fn death_drop_and_respawn(&mut self) {
        let p = self.data.player;
        let d = &mut self.data;
        if d.marks.len() < crate::maps::MAX_PINS {
            d.pin_labels.resize(d.marks.len(), Default::default());
            d.marks.push(p);
            d.pin_labels.push(crate::maps::Label::death());
        }

        let cause = if d.stats.hunger <= 0. {
            ["饿死", "Starved"]
        } else if d.stats.thirst <= 0. {
            ["渴死", "Died of thirst"]
        } else {
            ["阵亡", "Defeated"]
        };
        let before = d.loot.len();
        // 武器实际存放在背包（含快捷栏），与穿戴栏共同抽取一次，不二次抽取武器。
        let mut equipment: Vec<_> = d
            .gear
            .iter_mut()
            .filter(|s| s.n > 0)
            .chain(
                d.bag
                    .iter_mut()
                    .filter(|s| s.n > 0 && crate::gear::weapon(s.id)),
            )
            .collect();
        if !equipment.is_empty() {
            let slot = equipment.swap_remove(rand::gen_range(0, equipment.len()));
            d.loot
                .push(crate::loot::Drop::death(p, std::mem::take(slot), d.time));
        }
        let mut supplies: Vec<_> = d
            .bag
            .iter_mut()
            .filter(|s| s.n > 0 && !crate::gear::weapon(s.id))
            .collect();
        for _ in 0..rand::gen_range(1, 4) {
            if supplies.is_empty() {
                break;
            }
            let i = rand::gen_range(0, supplies.len());
            let slot = &mut *supplies[i];
            d.loot
                .push(crate::loot::Drop::death(p, Stack { n: 1, ..*slot }, d.time));
            slot.n -= 1;
            if slot.n == 0 {
                *slot = Stack::default();
                supplies.swap_remove(i);
            }
        }
        let count = d.loot.len() - before;
        d.player = crate::rest::respawn(d);
        d.stats = Default::default();
        self.dirty = true;
        self.warn(
            &format!("{} · 已重生 · 掉落 {count} 件，保留 20 分钟", cause[0]),
            &format!("{} · Respawned · {count} drops, 20 min", cause[1]),
        );
        self.ttl = 4.;
    }

    pub fn update(&mut self, c: &Controls, dt: f32) {
        self.dig_large = c.shift;
        if self.data.spirit {
            return;
        }
        if self.data.rules == crate::rules::Mode::Hardcore && self.data.stats.hp <= 0. {
            self.stop();
            self.mode = None;
            self.data.spirit = true;
            return;
        }
        if let Some(p) = c.teleport
            && self.data.rules.creative()
            && p.is_finite()
            && p.abs().max_element() <= world::LIMIT
        {
            self.stop();
            let target = p.clamp(
                Vec2::splat(-crate::horizon::PASSAGE),
                Vec2::splat(crate::horizon::PASSAGE),
            );
            if !crate::settlement::blocked(&self.data.world, target) {
                self.data.player = target;
            }
            return;
        }
        if crate::rest::active(&self.data) {
            self.stop();
            self.mode = None;
            if self.data.seat == 0 {
                let before = self.data.time;
                crate::rest::tick(&mut self.data, dt);
                self.dirty |= self.data.time != before;
            }
            return;
        }
        self.ttl -= dt;
        if let Some(c) = &mut self.chip {
            c.age += dt;
            if c.age >= 0.38 {
                self.chip = None;
            }
        }
        if self.data.seat == 0 {
            let now = f64::from(self.data.time) + self.data.residual + f64::from(dt);
            self.data.time = now as f32;
            self.dirty |= self.data.world.settle(self.data.time);
            crate::loot::expire(&mut self.data);
            crate::kitchen::tick(&mut self.data, dt);
            crate::industry::tick(&mut self.data, dt);
            crate::inventory::smelt::tick(&mut self.data);
            self.data.residual = now - f64::from(self.data.time);

            self.data.world.grow(dt);
        }
        self.step -= dt;
        for l in &mut self.drops {
            l.life -= dt
        }
        self.drops.retain(|l| l.life > 0.);
        if self.data.rules.creative() {
            let s = &mut self.data.stats;
            s.hp = 100.;
            s.thirst = 100.;
            s.hunger = 100.;
            s.venom = 0.;
        } else {
            food::tick(&mut self.data, dt, self.moving);
        }
        if !c.right_held || c.right {
            self.right_used = false;
            if c.right {
                self.eating = None;
            }
        }
        let cast = !c.back
            && !c.bag
            && !c.pack
            && self.work.is_none()
            && !self.line.active()
            && self.mode.is_none();
        self.dirty |= self.data.stats.step_tide(dt, cast && c.tide);
        self.data.stats.pulse = (self.data.stats.pulse - dt).max(0.);
        if self.data.seat == 0 {
            treasure::tick(&mut self.data, c.visible());
        }
        crate::shore::tick(&mut self.data);
        if let Some(s) = crate::village::visit(&mut self.data) {
            self.say(s, Cue::Pickup);
        }
        if let Some(s) = wild::tick(&mut self.data, dt) {
            self.say(s, Cue::Fail)
        }
        if self.data.stats.hp <= 0. || self.data.stats.hunger <= 0. || self.data.stats.thirst <= 0.
        {
            self.stop();
            self.mode = None;
            if self.data.rules == crate::rules::Mode::Hardcore {
                self.data.spirit = true;
                return;
            }
            self.death_drop_and_respawn();
            return;
        }
        if c.pack || c.bag {
            self.stop();
            self.mode = Some(Mode::Bag);
            return;
        }
        if self.work.is_some() {
            if c.right || c.back {
                self.right_used = c.right;
                self.stop()
            } else {
                self.strike(dt)
            }
            return;
        }
        if let Some(i) = c.hot {
            self.data.selected = i;
            self.line = Default::default();
            if c.hot_held == Some(i)
                && self
                    .hand()
                    .is_some_and(|id| food::eat_seconds(id).is_some())
            {
                self.eat_slot(56 + i);
            }
        } else if c.wheel != 0. {
            self.data.selected = (self.data.selected + if c.wheel > 0. { 7 } else { 1 }) % 8;
            self.line = Default::default()
        }
        let p = c.pointer - self.origin();
        if self.line.active() {
            if c.axis != Vec2::ZERO || c.back || c.right {
                self.stop();
            } else {
                if let Some(msg) = self.line.update(&mut self.data, c, dt) {
                    if let Some(fish) = self.line.take_trophy() {
                        self.trophy = Some((self.data.time, fish));
                    }
                    self.say(msg, Cue::Fish);
                }
                return;
            }
            if c.right || c.back {
                self.right_used = c.right;
                return;
            }
        }
        if cast
            && c.pulse
            && let Some(msg) = wild::pulse::cast(&mut self.data)
        {
            self.dirty = true;
            if msg.is_empty() {
                self.cue = Some(Cue::Smash)
            } else {
                self.say(msg, Cue::Smash)
            }
        }
        if c.middle_pressed && self.data.rules.creative() && c.visible().contains(c.pointer) {
            return self.sample(p, c);
        }
        if self.rotate_barrier(c, p) {
            return;
        }
        if !c.alt && (c.pressed || c.right) && self.hand() == Some(items::LEASH)
            && let Some(msg) = wild::lead(&mut self.data, p, c.right)
        {
            self.stop();
            self.right_used = c.right;
            return self.say(msg, Cue::Tap);
        }
        if !c.alt && c.shift && c.pressed && self.hand().is_none()
            && let Some(msg) = crate::industry::recover_cable(&mut self.data, p)
        {
            self.stop();
            return self.say(msg, Cue::Pickup);
        }
        if crate::lighting::gesture(self, c, p) {
            return;
        }
        let interior = crate::ruins::at(&self.data.world, self.data.player);
        let armed = self.hand().is_some_and(crate::gear::weapon);
        let combat_key = (c.normal || c.heavy) && armed;
        let aim = if combat_key && c.auto_aim {
            wild::assist_target(&self.data).unwrap_or(p)
        } else { p };
        let attacking = combat_key || (armed && (c.pressed || (c.held && self.firing.is_some())));
        if c.right || c.axis != Vec2::ZERO || c.back {
            self.cancel_walk();
            self.drag_start = None;
        }
        if c.right
            && c.alt
            && let Some(id) = self.placing()
        {
            self.stop();
            self.right_used = true;
            return self.place(id, c);
        }
        if c.right && !attacking {
            let w = &self.data.world;
            let arrival = match &interior {
                Some(r) => r.exit(w, self.data.player, p),
                None => crate::ruins::enter(w, self.data.player, p),
            };
            // A death pile on the gate must not intercept a valid exit click.
            if (interior.is_none() || arrival.is_none()) && self.walk_loot(p) {
                self.right_used = true;
                return;
            }
            if let Some(q) = arrival {
                self.right_used = true;
                self.stop();
                let message = if interior.is_none() {
                    let Some(room) = crate::ruins::at(&self.data.world, q) else {
                        return;
                    };
                    match room.admission(&self.data) {
                        Ok(text) => text,
                        Err(text) => return self.say(text, Cue::Fail),
                    }
                } else if self.data.en {
                    "Back on the island".to_owned()
                } else {
                    "已返回地表".to_owned()
                };
                self.data.player = q;
                if interior.is_none() {
                    wild::visit(&mut self.data);
                }
                self.drops.clear();
                self.dirty = true;
                self.say(message, Cue::Start);
                return;
            }
            if let Some(r) = &interior {
                let before = self.data.player;
                if let Some(msg) = r
                    .recall(&mut self.data, p)
                    .or_else(|| r.drink(&mut self.data, p))
                    .or_else(|| r.unlock(&mut self.data, p))
                {
                    if before != self.data.player {
                        self.stop();
                    }
                    self.dirty = true;
                    self.say(msg, Cue::Start);
                    self.right_used = true;
                } else if self.data.rules.creative() {
                    self.interact(p)
                }
            } else {
                self.interact(p);
            }
            if self.right_used {
                self.dest = None;
                self.moving = false;
                return;
            }
        }
        if self.hold_to_eat(c, dt) {
            return;
        }
        if c.eat {
            let slot = 56 + self.data.selected;
            self.eat_slot(slot);
        }
        // F 只拾取；持续按住既不重设目标也不会触发背包。
        self.sweep_delay -= dt;
        if c.action || (c.sweep && self.sweep_delay <= 0.) {
            self.sweep_delay = if self.pick() { 0.17 } else { 0.04 };
        }
        let weapon = (self.data.selected, self.hand());
        if !c.held || c.pressed || c.back || self.firing != Some(weapon) {
            self.firing = None;
        }
        if combat_key && c.pressed && c.held && !c.back {
            self.firing = Some(weapon);
        }
        let mut aiming = false;
        if combat_key && !c.back {
            // 同时按住两种攻击：T 就绪时优先施放，冷却中仍可用左键/R 连击。
            let basic = c.normal || self.firing.is_some();
            let heavy = c.heavy && (!basic || self.data.heavy_until <= self.data.time);
            aiming = self.try_attack(aim, false, Some(heavy));
        } else if self.firing.is_some() {
            // 连击不会误触采集或建造。
            aiming = self.try_attack(p, true, None);
        }
        if c.pressed && !combat_key {
            if c.shift && interior.is_none() && self.shift_recover(p) {
                return;
            }
            if interior.is_none() && !c.alt && !c.right {
                if let Some(id) = self.direct_seed(p) {
                    self.stop();
                    return self.place(id, c);
                }
                if self.hand().is_some_and(crate::gear::axe) && self.uproot(p) {
                    return;
                }
            }
            // 除已翻耕的田地外，普通左键不消耗建筑材料。
            let fresh = self.data.water.fresh(p, self.data.time);
            if interior.is_none()
                && let Some(rod @ (33 | 64..=66 | 284)) = self.hand()
                && (fresh
                    || (!crate::shore::land(&self.data.world, p, self.data.time)
                        && !self.data.treasure.land(p)))
            {
                return self.cast(p, rod, fresh);
            }
            // 矿石、树木和动物重叠时优先使用匹配的采集工具。
            let target = interior
                .is_none()
                .then(|| self.target(p))
                .flatten()
                .filter(|&i| self.data.world.nodes[i].p.distance(self.data.player) <= REACH);
            // 斧子指向任何可交互的世界资源时始终进入砍伐/采集流程；
            // 不能把树木或矿点当作普通攻击目标。begin 会给出所需工具提示。
            if let Some(i) = target
                && (can_hit(self.hand(), self.data.world.nodes[i].kind)
                    || self.hand().is_some_and(crate::gear::axe))
            {
                return self.begin(i);
            }
            if self.try_attack(p, false, None) {
                aiming = true;
                if c.held {
                    self.firing = Some(weapon);
                }
            } else {
                if let Some(i) = target {
                    return self.begin(i);
                }
                if interior.is_none()
                    && matches!(self.hand(), Some(32 | 36 | 39))
                    && self.data.world.walkable(p)
                    && !fresh
                {
                    self.stop();
                    let msg = water::dig(&mut self.data, p);
                    self.say(msg, Cue::Sand);
                    return;
                }
                // 只接管没有被攻击、播种、采集或工具占用的点按；按具体掉落物寻路。
                if !c.alt && !c.shift && !c.right && c.axis == Vec2::ZERO {
                    if self.walk_loot(p) {
                        return;
                    }
                    self.walk_material(p);
                }
            }
        }
        // 单击锁定世界落点，拖动超过死区才切到实时跟随；方向键始终优先。
        let follow = !c.no_follow && (self.data.seat != 0 || self.data.settings.follow);
        if c.right && !attacking && !self.right_used && c.axis == Vec2::ZERO {
            self.walk_to(p);
            self.right_used = true;
            self.drag_start = Some(c.pointer);
        } else if !c.right_held {
            self.drag_start = None;
        } else if follow
            && self
                .drag_start
                .is_some_and(|start| start.distance(c.pointer) > 10.)
        {
            self.cancel_walk();
            self.drag_start = None;
            self.right_used = false;
        }
        self.dest = self.walk_next().or_else(|| {
            (c.right_held
                && !c.no_follow
                && !self.right_used
                && (self.data.seat != 0 || self.data.settings.follow)
                && c.axis == Vec2::ZERO
                && p.distance_squared(self.data.player) > 4.)
                .then_some(p)
        });
        if aiming {
            self.face(aim - self.data.player);
        }
        let old = self.data.player;
        let raft = items::count(&self.data.bag, 26) > 0;
        let speed =
            dt * if self.data.rules.creative() {
                520.
            } else if interior.is_none()
                && raft
                && !crate::shore::land(&self.data.world, old, self.data.time)
                && !self.data.treasure.land(old)
            {
                325.
            } else {
                if crate::industry::road(&self.data.world, old) {
                    320.
                } else {
                    184.
                }
            } * crate::gear::Loadout::current(&self.data).movement(&self.data);
        let step = self
            .dest
            .map_or(c.axis * speed, |p| (p - old).clamp_length_max(speed));
        let step = if interior.is_none()
            && !raft
            && !self.data.rules.creative()
            && !self.data.world.deck(old + step)
        {
            crate::shore::slide(
                &self.data.world,
                old,
                step,
                crate::shore::width(self.data.time),
            )
        } else {
            step
        };
        // 岸线切向移动先整体判定，斜岸拆成横纵两步会误判中间点落水。
        let whole = interior.is_none()
            && !raft
            && !self.data.rules.creative()
            && crate::horizon::allows(old, old + step)
            && crate::shore::land(&self.data.world, old + step, self.data.time)
            && crate::settlement::can_move(&self.data.world, old, old + step)
            && !self.data.water.fresh(old + step, self.data.time);
        if whole {
            self.data.player += step;
        } else {
            for v in [vec2(step.x, 0.), vec2(0., step.y)] {
                let next = self.data.player + v;
                if let Some(r) = &interior {
                    if r.clear(self.data.player, next)
                        && crate::settlement::can_move(&self.data.world, self.data.player, next)
                    {
                        self.data.player = next;
                    }
                } else if crate::horizon::allows(self.data.player, next)
                    && crate::settlement::can_move(&self.data.world, self.data.player, next)
                    && (self.data.rules.creative()
                        || ((raft || crate::shore::land(&self.data.world, next, self.data.time))
                            && (!self.data.water.fresh(next, self.data.time)
                                || self.data.water.fresh(self.data.player, self.data.time))))
                {
                    self.data.player = next
                }
            }
        }
        self.moving = self.data.player.distance(old) > 0.1;
        if self.moving {
            if !aiming {
                self.face(step);
            }
            if self.step <= 0. {
                let sailing = crate::render::aboard(&self.data, self.data.player, self.hand());
                self.step = if sailing { 0.68 } else { 0.33 };
                if self.cue.is_none() {
                    self.cue = Some(if sailing { Cue::Paddle } else { Cue::Step })
                }
            }
        } else {
            self.dest = None
        }
    }
}
pub(crate) fn can_hit(tool: Option<usize>, kind: usize) -> bool {
    match (kind, tool) {
        (0 | 1, Some(30 | 34 | 37)) | (5, Some(32 | 36 | 39)) => true,
        (k, Some(id @ (31 | 35 | 38))) if matches!(k, 3 | 10..=17) || crate::stone::resource(k) => {
            items::tier(id) >= world::required(kind)
        }
        _ => false,
    }
}
