//! 生产线统一采用“先预留全部产物，再扣料”的事务。断电、断油、堵塞不会吞料。
use super::*;
use crate::items::{self, Recipe};
use std::sync::LazyLock;

fn one(out: usize, n: u32, cost: &[(usize, u32)]) -> Recipe {
    Recipe {
        out,
        n,
        cost: cost.to_vec(),
    }
}
pub(super) fn recipes(id: usize) -> &'static [Recipe] {
    static TABLE: LazyLock<Vec<Vec<Recipe>>> = LazyLock::new(|| {
        let mut t = vec![Vec::new(); END];
        t[STILL] = vec![one(FUEL, 8, &[(OIL, 1)])];
        t[KILN] = vec![one(CHARCOAL, 6, &[(0, 4)])];
        t[PUMP] = vec![one(OIL, 1, &[(BARREL, 1)])];
        t[MINER] = [
            12,
            11,
            13,
            10,
            1,
            14,
            15,
            16,
            17,
            339,
            340,
            341,
            342,
            343,
            344,
            345,
            items::CLAY_ORE,
        ]
        .into_iter()
        .map(|id| {
            one(
                id,
                match id {
                    1 => 6,
                    10 => 5,
                    _ => 3,
                },
                &[],
            )
        })
        .collect();
        t[SMELTER] = items::recipes(2);
        for r in &mut t[SMELTER] {
            r.cost.retain(|&(id, _)| id != 10);
        }
        t[PROCESSOR] = items::recipes(3);
        // 不开放手持装备、铁匠的概率加工，亦不能由组装机绕过第一台机床。
        // 存档按索引记录当前配方。新增的工作台制泥土配方放到整张旧表之后。
        let mut clay = None;
        for station in [0, 1, 4] {
            for r in items::recipes(station) {
                if r.out == 285 && r.cost == [(items::CLAY_ORE, 1)] {
                    clay = Some(r);
                    continue;
                }
                if !matches!(r.out,25|52..=55|57..=63|250..=267|279|285..=287|292|346..=359|367..=383|BEARING|GEAR..=BARREL|RUBBER|ROAD|STILL..=FARM)
                {
                    continue;
                }
                if !t[ASSEMBLER]
                    .iter()
                    .any(|a| a.out == r.out && a.cost == r.cost)
                {
                    t[ASSEMBLER].push(r);
                }
            }
        }
        t[ASSEMBLER].extend(clay);
        t
    });
    TABLE.get(id).map_or(&[], Vec::as_slice)
}
fn active(u: &Unit) -> Option<&'static Recipe> {
    recipes(u.id).get(u.recipe)
}
pub(super) fn accepts(u: &Unit, id: usize) -> bool {
    capacity(u, id) > 0
}
pub(super) fn capacity(u: &Unit, id: usize) -> u32 {
    if id == LUBE && mechanical(u.id) && u.id != STORAGE {
        return items::STACK_LIMIT.saturating_sub(u.lube.n);
    }
    if (u.id == GENERATOR && id == FUEL) || (u.id == LOGGER && id == 8) {
        return items::STACK_LIMIT.saturating_sub(items::count(&u.input, id));
    }
    active(u)
        .and_then(|r| {
            r.cost
                .iter()
                .find(|&&(k, _)| id == k || (k == 3 && (102..222).contains(&id)))
        })
        .map_or(0, |&(k, n)| {
            (n * 8).saturating_sub(items::count(&u.input, k))
        })
}
pub(super) fn mechanical(id: usize) -> bool {
    matches!(id,MINER..=SMELTER|STORAGE..=PROCESSOR)
}
pub(super) fn duration(u: &Unit) -> f32 {
    let out = active(u).map_or(0, |r| r.out);
    match u.id {
        LOGGER => 4.,
        PUMP => 12.,
        KILN => 18.,
        STILL => 10.,
        MINER => {
            if matches!(out, 14..=17 | 341) {
                32.
            } else {
                10.
            }
        }
        SMELTER => {
            if out == ALLOY {
                24.
            } else if out >= 20 {
                12.
            } else {
                6.
            }
        }
        ASSEMBLER => {
            if out >= STILL || matches!(out, 267 | 279) {
                65.
            } else if out >= BEARING || matches!(out, 255 | 263) {
                22.
            } else {
                6.
            }
        }
        PROCESSOR => {
            if crate::food::oven(out) {
                35.
            } else {
                12.
            }
        }
        STORAGE => f32::from(u.interval) * 0.2,
        _ => 1.,
    }
}
/// 石矿的地表节点编号是 3，不能把同名物品编号 1 当成矿点（那是树）。
pub(super) fn vein(w: &World, u: &Unit) -> bool {
    let Some(r) = active(u) else { return false };
    let kind = if r.out == 1 { 3 } else { r.out };
    w.nodes
        .iter()
        .any(|n| n.kind == kind && n.p.distance_squared(u.p) <= 320. * 320.)
}
fn process(w: &mut World, u: &mut Unit, t: f32) -> bool {
    let Some(r) = active(u) else { return false };
    if u.id == MINER && !vein(w, u) {
        return false;
    }

    let mut out = u.output.clone();
    let quantity = if u.id == MINER && r.out == 10 {
        // 空间不足时等到整批可以放下，不能每拍重抽直到只产出最小值。
        if !items::fits(&out, 10, 10) {
            return false;
        }
        rand::gen_range(5, 11)
    } else {
        r.n
    };
    if !items::add(&mut out, r.out, quantity) {
        return false;
    }
    if u.id == STILL
        && ![(LUBE, 12), (ASPHALT, 3), (BARREL, 1)]
            .into_iter()
            .all(|(id, n)| items::add(&mut out, id, n))
    {
        return false;
    }
    let mut input = u.input.clone();
    if !r.cost.iter().all(|&(id, n)| items::take(&mut input, id, n)) {
        return false;
    }
    if u.id == PUMP && !resources::pump(&mut w.factory.resources, u.p, t) {
        return false;
    }
    u.input = input;
    u.output = out;
    true
}

/// 电缆按小格四连通。每个发电机只向所在的线网送电，不能隔空或通过其他机器转接。
fn power(units: &mut [Unit]) {
    use std::collections::{HashMap, VecDeque};
    // 背景线和地表用电器可共用格心。分层索引，不让后放的实体覆盖线网。
    let mut grid = HashMap::<IVec2, [Option<usize>; 2]>::new();
    let mut live = VecDeque::new();
    for (i, u) in units.iter_mut().enumerate() {
        u.powered = !mechanical(u.id) && !matches!(u.id, CABLE | FARM);
        if u.id == GENERATOR {
            if u.fuel > 0. || items::count(&u.input, FUEL) > 0 {
                refill(u);
            }
            if u.oil > 0. && u.fuel <= 0. && items::take(&mut u.input, FUEL, 1) {
                u.fuel = DRUM_SECONDS;
            }
            u.powered = u.fuel > 0. && u.oil > 0.;
            if u.powered {
                live.push_back(i);
            }
        }
        if matches!(u.id, CABLE | FARM) || mechanical(u.id) {
            let base = (u.p - Vec2::splat(u.half() - 20.)).as_ivec2();
            for x in 0..(u.half() as i32 / 20) {
                for y in 0..(u.half() as i32 / 20) {
                    let cell = grid.entry(base + ivec2(x, y) * 40).or_default();
                    cell[usize::from(u.id == CABLE)] = Some(i);
                }
            }
        }
    }
    while let Some(i) = live.pop_front() {
        let origin = units[i].p.as_ivec2();
        let h = units[i].half() as i32;
        // 机器覆盖的每一小格均可向同格电缆接电；不允许对角接线或设备串供。
        let adjacent = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y]
            .into_iter()
            .flat_map(|axis| {
                ((20 - h)..h)
                    .step_by(40)
                    .map(move |offset| origin + axis * (h + 20) + ivec2(axis.y, axis.x) * offset)
            });
        let under = ((20 - h)..h)
            .step_by(40)
            .flat_map(|x| ((20 - h)..h).step_by(40).map(move |y| origin + ivec2(x, y)));
        for p in adjacent.chain(under) {
            let Some(cell) = grid.get(&p) else { continue };
            for &j in cell.iter().flatten() {
                if units[j].powered
                    || units[j].id == GENERATOR
                    || (units[i].id == GENERATOR && units[j].id != CABLE)
                {
                    continue;
                }
                units[j].powered = true;
                if units[j].id == CABLE {
                    live.push_back(j);
                }
            }
        }
    }
}

pub(super) const DRUM_SECONDS: f32 = 600.;
fn refill(u: &mut Unit) {
    if u.oil <= 0. && items::take(std::slice::from_mut(&mut u.lube), LUBE, 1) {
        u.oil = DRUM_SECONDS;
    }
}
/// 以五分之一秒的整数拍计数，确保满桶恰好供给 3000 拍。
fn spend(seconds: f32) -> f32 {
    ((seconds * 5.).round() - 1.).max(0.) / 5.
}

pub(super) fn step(d: &mut Island) {
    let w = &mut d.world;
    let mut units = std::mem::take(&mut w.factory.units);
    power(&mut units);
    for u in &mut units {
        u.work_ticks = u.work_ticks.saturating_sub(1);
    }
    logistics::tick(&mut units);
    let occupied: Vec<_> = units
        .iter()
        .filter(|u| u.id != CABLE)
        .map(|u| (u.p, u.half()))
        .collect();
    for i in 0..units.len() {
        if !units[i].powered {
            continue;
        }
        if units[i].id == LOGGER && !logistics::output_link(&units[i], &units) {
            continue;
        }
        let u = &mut units[i];
        if u.id == STORAGE {
            continue;
        }
        if u.id == GENERATOR {
            u.fuel = spend(u.fuel);
            u.oil = spend(u.oil);
            continue;
        }
        if u.id == FARM {
            tray::grow(u, d.time);
            continue;
        }
        if u.id != LOGGER {
            let Some(r) = active(u) else { continue };
            if !r
                .cost
                .iter()
                .all(|&(id, n)| items::count(&u.input, id) >= n)
            {
                continue;
            }
        }
        if u.id == MINER && u.progress == 0. && !vein(w, u) {
            continue;
        }
        let period = duration(u);
        if mechanical(u.id) {
            refill(u);
            if u.oil <= 0. {
                continue;
            }
            if u.progress < period {
                u.oil = spend(u.oil);
            }
        }
        u.progress = (u.progress + 0.2).min(period);
        if u.progress + 0.0001 < period {
            u.work_ticks = 1;
            continue;
        }
        let done = if u.id == LOGGER {
            forestry::log(w, u, d.time, &occupied, &d.water)
        } else {
            process(w, u, d.time)
        };
        u.work_ticks = u8::from(done);
        if done || u.id == LOGGER {
            u.progress = 0.;
        }
    }
    w.factory.units = units;
}
