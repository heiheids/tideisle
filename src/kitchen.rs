//! 烹饪属于世界而非个人：位置绑定设备，席位切换、睡眠和关面板都不会重置进度。
//! 同一格同种菜逐份完成，六格共享火力并行烹饪；入炉时即预留成品容量。
use crate::{
    food,
    industry::catalog::CHARCOAL,
    input::Controls,
    inventory::Mode,
    items::{self, Recipe},
    save::Island,
};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
mod panel;
pub use panel::{close, draw, input};
#[cfg(test)]
mod tests;

const SLOTS: usize = 6;
const CAP: u32 = 20;
const WOOD: usize = 0;
const BURN: f64 = 300.;
const OVEN: usize = 292;

// 木炭只借用篝火的排队和火力，不加入菜谱、厨师解锁或营养表。
// 追加在末尾，保留已发布的菜品选择索引；存档校验也使用同一张加工表。
fn stove_recipes() -> Vec<Recipe> {
    let mut recipes = food::recipes();
    recipes.push(Recipe {
        out: CHARCOAL,
        n: 1,
        cost: vec![(WOOD, 1)],
    });
    recipes
}
fn seconds(id: usize) -> f64 {
    if id == CHARCOAL {
        30.
    } else {
        f64::from(food::seconds(id))
    }
}
fn unlocked(d: &Island, id: usize) -> bool {
    id == CHARCOAL || crate::village::learned(d, id)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Batch {
    id: usize,
    queued: u32,
    ready: u32,
    // f64 防止逐帧从数分钟的储备中扣除时明显漂移。
    elapsed: f64,
}
impl Batch {
    fn new(id: usize) -> Self {
        Self {
            id,
            queued: 0,
            ready: 0,
            elapsed: 0.,
        }
    }
    fn duration(&self) -> f64 {
        seconds(self.id)
    }
    fn remaining(&self) -> f64 {
        self.duration() * f64::from(self.queued) - self.elapsed
    }
    fn advance(&mut self, seconds: f64) {
        if self.queued == 0 {
            return;
        }
        self.elapsed += seconds;
        let duration = self.duration();
        // 一次长帧可跨过多份，做完的空格不再累计时间。
        let done = ((self.elapsed / duration) as u32).min(self.queued);
        self.ready += done;
        self.queued -= done;
        self.elapsed = if self.queued == 0 {
            0.
        } else {
            (self.elapsed - duration * f64::from(done)).max(0.)
        };
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stove {
    p: Vec2,
    fuel: f64,
    slots: [Option<Batch>; SLOTS],
}
impl Stove {
    pub(crate) fn migrate_room(&mut self) {
        crate::ruins::migrate_point(&mut self.p);
    }
    fn new(p: Vec2) -> Self {
        Self {
            p,
            fuel: 0.,
            slots: Default::default(),
        }
    }
    fn batches(&self) -> impl Iterator<Item = &Batch> {
        self.slots.iter().flatten()
    }
    fn total(&self) -> u32 {
        self.batches().map(|b| b.queued + b.ready).sum()
    }
    fn slot(&self, id: usize) -> Option<usize> {
        self.slots
            .iter()
            .position(|v| v.as_ref().is_some_and(|b| b.id == id))
            .or_else(|| self.slots.iter().position(Option::is_none))
    }
    fn lit(&self) -> bool {
        self.fuel > 0. && self.batches().any(|b| b.queued > 0)
    }
    fn advance(&mut self, dt: f64) {
        if !self.lit() {
            return;
        }
        // 最慢一格完成即熄火，六格同时做菜不按六倍消耗木材。
        let active = self.batches().map(Batch::remaining).fold(0., f64::max);
        let used = dt.min(self.fuel).min(active);
        self.fuel -= used;
        for b in self.slots.iter_mut().flatten() {
            b.advance(used);
        }
    }
    fn valid(&self, oven: bool, recipes: &[Recipe]) -> bool {
        if !self.p.is_finite() || !(0.0..=BURN * f64::from(u32::MAX)).contains(&self.fuel) {
            return false;
        }
        let mut total = 0;
        let mut ids = Vec::with_capacity(SLOTS);
        for b in self.batches() {
            if !recipes.iter().any(|r| r.out == b.id)
                || food::oven(b.id) != oven
                || ids.contains(&b.id)
                || b.queued > CAP
                || b.ready > CAP
                || b.queued + b.ready == 0
                || !(0.0..b.duration()).contains(&b.elapsed)
                || (b.queued == 0 && b.elapsed != 0.)
            {
                return false;
            }
            ids.push(b.id);
            total += b.queued + b.ready;
        }
        total <= CAP
    }
}
fn station(d: &Island, mode: Mode) -> Option<Vec2> {
    let p = match mode {
        Mode::Kitchen(i) => *d.world.fires.get(i)?,
        Mode::Oven(i) => d.world.built.get(i).filter(|s| s.id == OVEN)?.p,
        _ => return None,
    };
    (p.distance(d.player) <= 148.).then_some(p)
}
pub fn active(d: &Island, mode: Mode) -> bool {
    station(d, mode).is_some()
}
fn find(d: &Island, p: Vec2) -> Option<&Stove> {
    d.kitchens.iter().find(|s| s.p == p)
}
fn ensure(d: &mut Island, p: Vec2) -> &mut Stove {
    let i = d.kitchens.iter().position(|s| s.p == p).unwrap_or_else(|| {
        d.kitchens.push(Stove::new(p));
        d.kitchens.len() - 1
    });
    &mut d.kitchens[i]
}
pub fn valid(d: &Island) -> bool {
    if d.kitchens.is_empty() {
        return true;
    }
    if d.kitchens.len() > d.world.fires.len() + d.world.built.len() {
        return false;
    }
    let recipes = stove_recipes();
    d.kitchens.iter().enumerate().all(|(i, s)| {
        let fire = d.world.fires.contains(&s.p);
        let oven = d.world.built.iter().any(|a| a.p == s.p && a.id == OVEN);
        fire != oven && !d.kitchens[..i].iter().any(|a| a.p == s.p) && s.valid(oven, &recipes)
    })
}
pub fn tick(d: &mut Island, dt: f32) {
    if dt.is_finite() && dt > 0. {
        for s in &mut d.kitchens {
            s.advance(f64::from(dt));
        }
    }
}
pub fn display(d: &Island, p: Vec2) -> (bool, Option<usize>) {
    find(d, p).map_or((false, None), |s| {
        (s.lit(), s.batches().find(|b| b.ready > 0).map(|b| b.id))
    })
}
pub fn busy(d: &Island, p: Vec2) -> bool {
    find(d, p).is_some_and(|s| s.total() > 0)
}
/// 空炉允许回收；剩余火力不返还木材，也不留给重建的炉子。
pub fn remove(d: &mut Island, p: Vec2) {
    d.kitchens.retain(|s| s.p != p || s.total() > 0);
}

/// 只给画面预览配置演示数据，不参与正式存档生成。
pub fn preview(d: &mut Island, mode: Mode) {
    let Some(p) = station(d, mode) else {
        return;
    };
    let oven = matches!(mode, Mode::Oven(_));
    let mut s = Stove::new(p);
    s.fuel = 235.;
    items::add(&mut d.bag, WOOD, 4);
    for (i, r) in food::recipes()
        .into_iter()
        .filter(|r| food::oven(r.out) == oven)
        .take(4)
        .enumerate()
    {
        crate::village::preview_learn(d, r.out);
        for (id, n) in r.cost {
            items::add(&mut d.bag, id, n * 4);
        }
        if i >= 3 {
            break;
        }
        let mut b = Batch::new(r.out);
        if i != 1 {
            b.ready = 2;
        }
        if i != 2 {
            b.queued = 3;
            b.elapsed = b.duration() * (0.4 + i as f64 * 0.3);
        }
        s.slots[i] = Some(b);
    }
    *ensure(d, p) = s;
}
fn available(d: &Island, p: Vec2, r: &Recipe) -> u32 {
    if !unlocked(d, r.out) || (r.out == CHARCOAL && !d.world.fires.contains(&p)) {
        return 0;
    }
    let room = find(d, p).map_or(CAP, |s| {
        if s.slot(r.out).is_some() {
            CAP - s.total()
        } else {
            0
        }
    });
    if d.rules.creative() {
        return room;
    }
    r.cost
        .iter()
        .fold(room, |n, &(id, qty)| n.min(items::count(&d.bag, id) / qty))
}
/// 事务式扣料，允许满包入炉、按通用鱼配方消耗实际鱼种。点击“最多”也整体提交。
fn queue(d: &mut Island, p: Vec2, r: &Recipe, n: u32) -> bool {
    if n == 0 || n > available(d, p, r) {
        return false;
    }
    if !d.rules.creative() {
        let mut bag = d.bag.clone();
        if !r
            .cost
            .iter()
            .all(|&(id, qty)| items::take(&mut bag, id, qty * n))
        {
            return false;
        }
        d.bag = bag;
    }
    let s = ensure(d, p);
    let i = s.slot(r.out).expect("已预留烤位");
    s.slots[i].get_or_insert_with(|| Batch::new(r.out)).queued += n;
    true
}
fn fuel(d: &mut Island, p: Vec2) -> bool {
    if find(d, p).is_some_and(|s| s.fuel > BURN * f64::from(u32::MAX - 1))
        || (!d.rules.creative() && !items::take(&mut d.bag, WOOD, 1))
    {
        return false;
    }
    ensure(d, p).fuel += BURN;
    true
}
/// 成品逐份提交；满包只留下未领取部分，不影响同一格继续烹饪。
fn collect(d: &mut Island, p: Vec2, slot: Option<usize>) -> u32 {
    let Some(stove) = d.kitchens.iter_mut().find(|s| s.p == p) else {
        return 0;
    };
    let mut count = 0;
    for (i, cell) in stove.slots.iter_mut().enumerate() {
        if slot.is_some_and(|j| i != j) {
            continue;
        }
        let Some(b) = cell else {
            continue;
        };
        while b.ready > 0 && items::add(&mut d.bag, b.id, 1) {
            b.ready -= 1;
            count += 1;
        }
        if b.ready + b.queued == 0 {
            *cell = None;
        }
    }
    count
}
#[cfg(test)]
pub(crate) fn fixture(d: &mut Island, p: Vec2) -> usize {
    let oven = d.world.built.iter().any(|s| s.id == OVEN && s.p == p);
    if !oven && !d.world.fires.contains(&p) {
        d.world.fires.push(p);
    }
    let id = food::recipes()
        .into_iter()
        .find(|r| food::oven(r.out) == oven)
        .unwrap()
        .out;
    let s = ensure(d, p);
    s.fuel = BURN;
    s.slots[0] = Some(Batch {
        queued: 1,
        ..Batch::new(id)
    });
    id
}
