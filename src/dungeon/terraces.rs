//! 仅向原地图增补地板：旧档角色、怪物和掉落不会落入新墙。
//! 房间中心相隔 11 格；相邻房间之间的第 5、6 格留给既有桥梁。
use super::*;

pub(super) fn expand(plan: &mut Plan, isle: &Isle, seed: u64) {
    // 单独播种，不改变原有怪物、设施和首领房的选择。
    let mut rng = OceanSeed(seed ^ 0x9f16_495a_d96c_4eb3);
    let mut bridge = |x: usize, y: usize, vertical: bool| {
        let index = |along: usize, across: isize| {
            if vertical {
                (y + along) * SIDE + x.checked_add_signed(across).unwrap()
            } else {
                y.checked_add_signed(across).unwrap() * SIDE + x + along
            }
        };
        // 原来没有桥的位置永不打通，尤其不能给首领房开后门。
        if !plan.floor[index(5, 0)] {
            return;
        }
        let side = if rng.unit() < 0.5 { -1 } else { 1 };
        let wide = rng.unit() < 0.5;
        for k in 4..=7 {
            let mid = k == 5 || k == 6;
            let (left, right) = match isle.biome {
                // 王陵：桥边方台；水窟：错位河岸；熔井：单边避让台；回廊：对称扩厅。
                Dune => (if wide { 2 } else { 1 }, 3),
                Mangrove => {
                    if k <= 5 {
                        (3, 1)
                    } else {
                        (1, 3)
                    }
                }
                Caldera => (1, if mid { if wide { 4 } else { 3 } } else { 2 }),
                // 裂窟在断面处留单侧冰台；庭院用两端收窄的赏花台。
                Snow => {
                    if mid {
                        (1, 2)
                    } else {
                        (2, 3)
                    }
                }
                Grove => {
                    if mid {
                        (3, 3)
                    } else {
                        (2, 2)
                    }
                }
                _ => {
                    let r = if mid && wide { 3 } else { 2 };
                    (r, r)
                }
            };
            for d in -left..=right {
                plan.floor[index(k, d * side)] = true;
            }
        }
    };
    for i in 0..9 {
        let (x, y) = cell(i);
        if i % 3 < 2 {
            bridge(x, y, false);
        }
        if i < 6 {
            bridge(x, y, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn terraces_preserve_floor_and_all_closed_passages() {
        for seed in 0..16 {
            let w = crate::world::World::seeded(seed);
            for isle in w.isles.iter().filter(|i| site(&w.isles, i)) {
                for run in 0..4 {
                    let old = Plan::layout(isle, run);
                    let new = Plan::legacy(isle, run);
                    assert_eq!(old.guards, new.guards);
                    assert_eq!(old.start, new.start);
                    assert!(old.floor.iter().zip(new.floor).all(|(&a, b)| !a || b));
                    assert_ne!(old.floor, new.floor);
                    // 每条旧桥的中线不变，未搭桥的边界全宽保持封闭。
                    for i in 0..9 {
                        let (x, y) = cell(i);
                        for (valid, step, cross) in [(i % 3 < 2, 1, SIDE), (i < 6, SIDE, 1)] {
                            if !valid {
                                continue;
                            }
                            let center = y * SIDE + x + 5 * step;
                            if !old.floor[center] {
                                for k in 0..=8 {
                                    assert!(!new.floor[center + k * cross - 4 * cross]);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
