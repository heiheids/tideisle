//! 每个旧槽只迁移一次入口，不重排岛屿，不改变矿物、居民、地形或副本坐标。
use crate::{
    biome::Biome,
    ruins,
    save::Island,
    world::{LIMIT, World},
};
use macroquad::prelude::*;

pub(crate) fn upgrade(d: &mut Island) {
    if d.world.isles.first().is_none_or(|s| s.gate.is_some()) {
        return;
    }
    // 访问记录包含已通关的空房；不能只看现存怪物，否则离线角色可能无路返回。
    let pinned: Vec<_> = d
        .wild
        .occupied_rooms()
        .chain(
            std::iter::once(d.player)
                .chain(d.others.iter().map(|h| h.player))
                .chain(d.world.built.iter().map(|b| b.p))
                .chain(d.world.fires.iter().copied())
                .chain(
                    d.loot
                        .iter()
                        .chain(d.others.iter().flat_map(|h| &h.loot))
                        .map(|v| v.p),
                )
                .filter_map(ruins::region),
        )
        .collect();
    assign(&mut d.world, &pinned);
}

pub(crate) fn assign(w: &mut World, pinned: &[usize]) {
    if !w.isles.iter().any(|s| s.outer()) {
        return;
    }
    let towns: Vec<_> = crate::village::towns(w).collect();
    let mut choices: [Vec<usize>; 15] = Default::default();
    let mut old = [None; 15];
    for (i, s) in w.isles.iter().enumerate() {
        if s.biome == Biome::Meadow || (s.special() == 0 && s.ore < 14) {
            continue;
        }
        let k = ruins::slot(s);
        if super::legacy_site(&w.isles, s) {
            old[k] = Some(i);
        }
        if s.outer()
            && !towns.contains(&i)
            && !w
                .built
                .iter()
                .any(|b| b.p.distance_squared(s.p) < 128. * 128.)
        {
            choices[k].push(i);
        }
    }
    // 起步保留一座近海初级地牢。其余按地图面积划分目标区，优先满足岛型稀少的槽。
    let starter = (0..12)
        .find(|&k| old[k].is_some_and(|i| w.isles[i].ore < 16 && pinned.contains(&i)))
        .or_else(|| (0..12).find(|&k| old[k].is_some_and(|i| w.isles[i].ore < 16)));
    let mut selected = [None; 15];
    let mut targets: Vec<_> = (0..16)
        .map(|i| vec2((i % 4) as f32 - 1.5, (i / 4) as f32 - 1.5) * (LIMIT / 2.))
        .collect();
    let mut order: Vec<_> = (0..15).filter(|&k| old[k].is_some()).collect();
    order.sort_by_key(|&k| choices[k].len());
    for &k in &order {
        let i = old[k].unwrap();
        if Some(k) == starter
            || choices[k].is_empty()
            || pinned.contains(&i)
            || w.legacy_rooms & (1 << k) != 0
            || w.runs[k] != 0
        {
            selected[k] = Some(i);
            let nearest = (0..targets.len())
                .min_by_key(|&j| targets[j].distance_squared(w.isles[i].p).to_bits())
                .unwrap();
            targets.swap_remove(nearest);
        }
    }
    for k in order {
        if selected[k].is_some() {
            continue;
        }
        let mut best = (f32::INFINITY, 0, 0);
        for &i in &choices[k] {
            let p = w.isles[i].p;
            let clearance = selected
                .iter()
                .flatten()
                .map(|&id| w.isles[id].p.distance(p))
                .fold(LIMIT, f32::min);
            for (j, t) in targets.iter().enumerate() {
                let cost = p.distance(*t) + 2.5 * (23000. - clearance).max(0.);
                if cost < best.0 {
                    best = (cost, i, j);
                }
            }
        }
        selected[k] = Some(best.1);
        targets.swap_remove(best.2);
    }
    for (i, s) in w.isles.iter_mut().enumerate() {
        s.gate = Some(selected.contains(&Some(i)));
    }
}

#[test]
fn coverage_and_legacy() {
    let mut d = Island::default();
    for seed in 0..128 {
        d.world = World::seeded(seed);
        let gates: Vec<_> = d
            .world
            .isles
            .iter()
            .filter(|s| s.gate == Some(true))
            .collect();
        assert_eq!(gates.len(), 15);
        let mut counts = [0; 4];
        for s in &gates {
            counts[usize::from(s.p.x > 0.) + 2 * usize::from(s.p.y > 0.)] += 1;
        }
        assert!(counts.iter().all(|&n| n >= 1), "{seed} {counts:?}");
        assert!(
            gates
                .iter()
                .filter(|s| s.p.abs().max_element() > 32000.)
                .count()
                >= 6,
            "{seed}"
        );
        assert!(gates.iter().any(|s| !s.outer() && s.ore < 16));
        assert!(crate::village::towns(&d.world).all(|i| d.world.isles[i].gate == Some(false)));
        for s in &mut d.world.isles {
            s.gate = None;
        }
        let original = *d
            .world
            .isles
            .iter()
            .rev()
            .find(|s| super::site(&d.world.isles, s))
            .unwrap();
        d.player = ruins::enter(&d.world, original.p, original.p).unwrap();
        let plan = ruins::plan(&d.world, &original);
        upgrade(&mut d);
        assert_eq!(*ruins::at(&d.world, d.player).unwrap().plan, *plan);
        let after = d.world.isles.clone();
        upgrade(&mut d);
        assert_eq!(after, d.world.isles);
    }
}
