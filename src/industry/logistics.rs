//! 每 200ms 由房主调用一次。先把可交货的末端卸空，再沿空位逆向补货；
//! 每个带格只入队一次，刚运到的货不会穿过下一格，满载闭环也不会递归死循环。
use super::{Transfer, Unit, catalog::*, production};
use crate::items::{self, Stack};
use std::collections::{HashMap, VecDeque};

fn lane(id: usize) -> bool {
    matches!(id, BELT | PIPE)
}
fn machine(id: usize) -> bool {
    matches!(
        id,
        LATHE
            | STILL
            | KILN
            | MINER
            | PUMP
            | LOGGER
            | GENERATOR
            | SMELTER
            | ASSEMBLER
            | PROCESSOR
            | FARM
    )
}
fn liquid(id: usize) -> bool {
    matches!(id, OIL | FUEL | LUBE)
}

// 按最大建筑边长分桶。只查相邻九桶，再用接触面与朝向筛选，兼容大机器错半格接驳。
fn bucket(u: &Unit) -> (i32, i32) {
    let v = (u.p / 80.).floor();
    (v.x as i32, v.y as i32)
}
fn ahead(u: &Unit, v: &Unit) -> bool {
    (v.p - u.p).dot(u.forward()) == u.half() + v.half()
}

/// 只校验接线，不依赖当前搬运拍或下游余量。侧向带也能从设备取货。
pub(super) fn output_link(m: &Unit, units: &[Unit]) -> bool {
    units.iter().any(|v| {
        m.touches(v)
            && match v.id {
                BELT => !ahead(v, m),
                STORAGE => {
                    v.transfer == Transfer::Import
                        && ahead(v, m)
                        && units.iter().any(|c| {
                            c.id == CONTAINER
                                && v.touches(c)
                                && (v.p - c.p).dot(v.forward()) == v.half() + c.half()
                        })
                }
                _ => false,
            }
    })
}

#[derive(Clone, Copy)]
struct Route {
    from: usize,
    to: usize,
    storage: Option<usize>,
}

fn due(u: &mut Unit) -> bool {
    if u.transfer == Transfer::Off || !u.powered {
        return false;
    }
    // 存档和面板使用秒，计算用整数拍数，避免累计浮点误差导致长周期提早或延后。
    let ticks = (u.progress * 5.).round() as u32;
    if ticks.saturating_add(1) < u32::from(u.interval.clamp(1, 7500)) {
        u.progress = (ticks + 1) as f32 / 5.;
        false
    } else {
        u.progress = 0.;
        true
    }
}

/// 每轮重新索引，拆除、旋转、换岛和读档都无需同步缓存失效通知。
fn routes(units: &mut [Unit]) -> Vec<Route> {
    let mut grid = HashMap::<_, Vec<usize>>::new();
    for (i, u) in units.iter().enumerate() {
        if !matches!(u.id, ROAD | CABLE | RUBBER_TREE) {
            grid.entry(bucket(u)).or_default().push(i);
        }
    }
    let mut routes = Vec::new();
    for i in 0..units.len() {
        if !lane(units[i].id) && (units[i].id != STORAGE || !due(&mut units[i])) {
            continue;
        }
        let u = &units[i];
        let (x, y) = bucket(u);
        let (mut front, mut back) = (None, None);
        for dx in -1..=1 {
            for dy in -1..=1 {
                let Some(near) = grid.get(&(x + dx, y + dy)) else {
                    continue;
                };
                for &j in near {
                    let v = &units[j];
                    if !u.touches(v) {
                        continue;
                    }
                    if u.id == STORAGE {
                        if v.id == CONTAINER && (u.p - v.p).dot(u.forward()) == u.half() + v.half()
                        {
                            back = Some(j);
                        } else if ahead(u, v)
                            && (machine(v.id) && v.id != FARM
                                || lane(v.id) && ahead(v, u) == (u.transfer == Transfer::Import))
                        {
                            front = Some(j);
                        }
                    } else if ahead(u, v) {
                        // 带格之间由上游发起；相向的两个出口不能互相倒灌。
                        if machine(v.id) || lane(v.id) && !ahead(v, u) {
                            routes.push(Route {
                                from: i,
                                to: j,
                                storage: None,
                            });
                        }
                    } else if machine(v.id) {
                        // 后方和两侧允许从生产设备出料口取货，正面只交货。
                        routes.push(Route {
                            from: j,
                            to: i,
                            storage: None,
                        });
                    }
                }
            }
        }
        if let (Some(port), Some(container)) = (front, back) {
            let (from, to) = if u.transfer == Transfer::Import {
                (port, container)
            } else {
                (container, port)
            };
            routes.push(Route {
                from,
                to,
                storage: Some(i),
            });
        }
    }
    routes
}

/// 箱子的进出共用 input。首次收货前记录各格原有数量，后续出货只能扣原有份额。
/// 机器的输入、输出互相独立，传送格由空位队列保证单步，无须复制这些库存。
type Remaining = HashMap<usize, Vec<u32>>;

fn deliver(units: &mut [Unit], r: Route, remaining: &mut Remaining) -> bool {
    let (src, dst) = (&units[r.from], &units[r.to]);
    if src.id == FARM && (!src.powered || dst.id != BELT) {
        return false;
    }
    let stock = if src.id == CONTAINER {
        &src.input
    } else {
        &src.output
    };
    let (start, limit) = match r.storage {
        Some(i) => (units[i].cursor, units[i].amount.clamp(1, 100)),
        None => (0, if lane(src.id) { 100 } else { 1 }),
    };
    for offset in 0..stock.len() {
        let index = (start % stock.len() + offset) % stock.len();
        let mut cargo = stock[index];
        if cargo.n == 0
            || r.storage
                .and_then(|i| units[i].filter)
                .is_some_and(|id| id != cargo.id)
            || (src.id == PIPE || dst.id == PIPE) && !liquid(cargo.id)
        {
            continue;
        }
        if machine(dst.id) {
            cargo.n = cargo.n.min(production::capacity(dst, cargo.id));
        }
        let available = remaining.get(&r.from).map_or(cargo.n, |old| old[index]);
        cargo.n = cargo
            .n
            .min(available)
            .min(limit)
            .min(items::stack_limit(cargo.id));
        if cargo.n == 0 {
            continue;
        }
        let len = stock.len();
        let source_box = src.id == CONTAINER;
        if dst.id == CONTAINER {
            remaining
                .entry(r.to)
                .or_insert_with(|| dst.input.iter().map(|s| s.n).collect());
        }
        // put 先检查整批容量，并保留装备原词条和重铸次数。只有投递成功才扣来源。
        let dest = &mut units[r.to];
        let slots = if lane(dest.id) {
            &mut dest.output
        } else {
            dest.intake(cargo.id)
        };
        if !items::put(slots, cargo) {
            return false;
        }
        let src = &mut units[r.from];
        let slot = if source_box {
            &mut src.input[index]
        } else {
            &mut src.output[index]
        };
        slot.n -= cargo.n;
        if slot.n == 0 {
            *slot = Stack::default();
        }
        if let Some(old) = remaining.get_mut(&r.from) {
            old[index] -= cargo.n;
        }
        // 只有成功交接才驱动滚轴、管内流光和箱口指示，不把空转计时当作交货。
        for i in [r.from, r.to] {
            if lane(units[i].id) {
                units[i].work_ticks = 1;
            }
        }
        if let Some(i) = r.storage {
            units[i].work_ticks = 1;
            units[i].cursor = (index + 1) % len;
        }
        return true;
    }
    false
}

pub(super) fn tick(units: &mut [Unit]) {
    if !units.iter().any(|u| matches!(u.id, BELT | PIPE | STORAGE)) {
        return;
    }
    let mut remaining = Remaining::new();
    let mut incoming = vec![Vec::new(); units.len()];
    for r in routes(units) {
        if lane(units[r.to].id) {
            incoming[r.to].push(r);
        } else {
            deliver(units, r, &mut remaining);
        }
    }
    let mut queue = VecDeque::new();
    let mut queued = vec![false; units.len()];
    for (i, u) in units.iter().enumerate() {
        if lane(u.id) && u.output.first().is_some_and(|s| s.n == 0) {
            queue.push_back(i);
            queued[i] = true;
        }
    }
    while let Some(to) = queue.pop_front() {
        let inputs = &incoming[to];
        for step in 0..inputs.len() {
            let k = (units[to].cursor % inputs.len() + step) % inputs.len();
            let r = inputs[k];
            if queued[r.from] || !deliver(units, r, &mut remaining) {
                continue;
            }
            // 只在成功后轮换；堵塞或空的输入不会饿死另外一路。
            units[to].cursor = (k + 1) % inputs.len();
            if lane(units[r.from].id) && units[r.from].output[0].n == 0 {
                queued[r.from] = true;
                queue.push_back(r.from);
            }
            break;
        }
    }
}

#[cfg(test)]
mod tests;
