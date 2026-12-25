//! 伐木机只结算一次作业，供电、润滑和物流由生产调度统一处理。
use super::Unit;
use crate::{
    items,
    settlement::CELL,
    world::{BLOCK, SAPLING_SECONDS, World},
};
use macroquad::prelude::*;

const REACH: f32 = 4. * BLOCK;
const SAPLING: usize = 8;

/// 空地由近及远依次试种，四大格是圆形覆盖半径，不把角落超距格算进去。
/// 大格中心与小格中心相差半格；偏移表对所有伐木机相同。
fn offsets() -> &'static [Vec2] {
    static OFFSETS: std::sync::OnceLock<Vec<Vec2>> = std::sync::OnceLock::new();
    OFFSETS.get_or_init(|| {
        let n = (REACH / CELL) as i32;
        let mut cells = Vec::new();
        for y in -n..n {
            for x in -n..n {
                let v = (vec2(x as f32, y as f32) + Vec2::splat(0.5)) * CELL;
                if v.length_squared() <= REACH * REACH && v.abs().max_element() > CELL {
                    cells.push(v);
                }
            }
        }
        cells.sort_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
        cells
    })
}

/// 生产时设施暂时移出了 World；占地快照补齐碰撞，不能把树种到邻接的传送带上。
fn expand(
    w: &mut World,
    u: &mut Unit,
    time: f32,
    occupied: &[(Vec2, f32)],
    water: &crate::water::Water,
) -> bool {
    let bag = if items::count(&u.input, SAPLING) > 0 {
        &mut u.input
    } else {
        &mut u.output
    };
    if items::count(bag, SAPLING) == 0 {
        return false;
    }
    for &offset in offsets() {
        let p = u.p + offset;
        if occupied
            .iter()
            .any(|&(q, h)| (q - p).abs().max_element() < h + CELL * 0.5)
            || w.farmland.contains(&p)
            || w.nodes.iter().any(|n| (n.p - p).abs().max_element() < CELL)
            || water.overlaps(p, CELL * 0.5)
        {
            continue;
        }
        if w.place(12, p, time) {
            return items::take(bag, SAPLING, 1);
        }
    }
    false
}

/// 每次优先选一棵成树。按周期轮换扫描起点，避免前排长成后总抢走后排的机会。
pub(super) fn log(
    w: &mut World,
    u: &mut Unit,
    time: f32,
    occupied: &[(Vec2, f32)],
    water: &crate::water::Water,
) -> bool {
    let len = w.nodes.len();
    let start = u.cursor % len.max(1);
    let target = (start..len).chain(0..start).find(|&i| {
        let n = &w.nodes[i];
        n.kind < 2 && n.cooldown <= 0. && n.p.distance_squared(u.p) <= REACH * REACH
    });
    let Some(i) = target else {
        return expand(w, u, time, occupied, water);
    };
    let p = w.nodes[i].p;
    let fruit = w.orchard.iter().position(|t| t.p == p);
    let seed = fruit.map_or(SAPLING, |k| w.orchard[k].sapling());
    // 与手砍的基础掉落一致，扣掉原位回种的一株。先在副本装全三类掉落再改动世界。
    let mut output = u.output.clone();
    if !items::add(&mut output, 0, 4)
        || !items::add(&mut output, 5, rand::gen_range(5, 11))
        || !items::add(&mut output, seed, rand::gen_range(1, 4))
    {
        return false;
    }
    u.output = output;
    u.cursor = i + 1;
    // 复用原树根及节点下标，避免扰动正在采集其它资源的玩家、挪动旧档野树。
    w.nodes[i].kind = 9;
    w.nodes[i].cooldown = SAPLING_SECONDS;
    w.shakes.retain(|s| s.p != p);
    if let Some(k) = fruit {
        w.orchard[k].restart();
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        industry::catalog::LOGGER,
        items::Stack,
        orchard, settlement,
        water::Water,
        world::{Node, Shake},
    };

    fn full() -> Stack {
        Stack {
            id: 1,
            n: crate::items::STACK_LIMIT,
            ..Default::default()
        }
    }

    fn logger() -> (World, Unit, Water) {
        let mut w = World::new();
        w.nodes.clear();
        w.orchard.clear();
        (w, Unit::new(LOGGER, Vec2::splat(20.)), Water::default())
    }

    #[test]
    fn ripe_fruit_tree_is_replanted_only_after_all_drops_fit() {
        let (mut w, mut u, water) = logger();
        let p = vec2(80., 40.);
        w.nodes.push(Node {
            p,
            kind: 1,
            cooldown: 0.,
        });
        w.orchard.push(orchard::Tree::plant(p, 328));
        w.orchard[0].left = 0.;
        w.shakes.push(Shake {
            p,
            at: 0.,
            count: 2,
        });
        u.output.fill(full());
        u.output[..2].fill(Stack::default());
        let before = u.output.clone();
        assert!(!log(&mut w, &mut u, 0., &[], &water));
        assert_eq!(u.output, before);
        assert_eq!(w.nodes[0].kind, 1);
        assert_eq!(w.orchard[0].left, 0.);
        assert_eq!(w.shakes.len(), 1);
        u.output[2] = Stack::default();
        assert!(log(&mut w, &mut u, 4., &[], &water));
        assert_eq!(w.nodes[0].kind, 9);
        assert_eq!(w.nodes[0].cooldown, SAPLING_SECONDS);
        assert_eq!(items::count(&u.output, 0), 4);
        assert!((5..=10).contains(&items::count(&u.output, 5)));
        assert!((1..=3).contains(&items::count(&u.output, 328)));
        assert!(w.shakes.is_empty());
        assert!(orchard::valid(&w) && w.orchard[0].left > 0.);
        assert_eq!(w.orchard[0].sapling(), 328);
    }

    #[test]
    fn log_checks_radius_then_expands_only_on_free_cells() {
        let (mut w, mut u, water) = logger();
        for distance in [REACH + 1., REACH] {
            w.nodes.push(Node {
                p: u.p + Vec2::X * distance,
                kind: 0,
                cooldown: 0.,
            });
        }
        assert!(items::add(&mut u.input, SAPLING, 1));
        assert!(log(&mut w, &mut u, 4., &[], &water));
        assert_eq!(w.nodes[0].kind, 0);
        assert_eq!(w.nodes[1].kind, 9);
        assert_eq!(items::count(&u.input, SAPLING), 1);
        let covered = [(u.p, REACH)];
        assert!(!log(&mut w, &mut u, 8., &covered, &water));
        assert_eq!(items::count(&u.input, SAPLING), 1);
        let first = u.p + offsets()[0];
        w.farmland.push(first);
        let belt = u.p + offsets()[1];
        assert!(log(&mut w, &mut u, 12., &[(belt, 20.)], &water));
        assert_eq!(items::count(&u.input, SAPLING), 0);
        let root = w.nodes[2].p;
        assert_eq!(root, settlement::snap(12, root));
        assert!(root.distance(u.p) <= REACH && root != first && root != belt);
        assert_eq!(w.nodes[2].kind, 9);
    }
}
