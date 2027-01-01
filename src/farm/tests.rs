use super::*;
use crate::{
    input::Controls,
    items::{self, Stack},
};

fn field() -> Game {
    let mut g = Game::default();
    let d = &mut g.data;
    d.player = Vec2::ZERO;
    d.world.nodes.clear();
    d.world.orchard.clear();
    d.world.fires.clear();
    d.world.built.clear();
    d.bag.fill(Stack::default());
    d.selected = 0;
    g
}

fn equip(g: &mut Game, id: usize) {
    g.data.bag[56] = Stack {
        id,
        n: 1,
        ..Default::default()
    };
}

#[test]
fn rake_restores_one_empty_cell_without_terrain_or_inventory_changes() {
    let mut g = field();
    let p = vec2(40., 0.);
    let other = vec2(80., 0.);
    let far = vec2(160., 0.);
    let w = &mut g.data.world;
    w.blocks_from = Some(0);
    w.patches.push(p);
    w.fill_materials.push((0,367));
    w.farmland.extend([p, other, far]);
    assert!(w.construct(4, other, 0., false));
    equip(&mut g, items::RAKE);
    let before = g.data.bag.clone();
    assert!(!rake(&mut g, far));
    assert!(!rake(&mut g, Vec2::NAN));
    assert!(rake(&mut g, other));
    assert_eq!(g.data.world.farmland.len(), 3);
    let c = Controls { right: true, pointer: g.origin() + p + vec2(-19., 19.), ..Default::default() };
    g.update(&c, 0.01);
    assert!(!rake(&mut g, p));
    assert!(g.data.world.farmland.contains(&other) && g.data.world.farmland.contains(&far));
    assert_eq!(g.data.world.farmland.len(), 2);
    assert_eq!(g.data.world.fill_item(0), 367);
    assert_eq!(g.data.world.patches, [p]);
    assert_eq!(g.data.bag, before);
    assert!(g.data.world.digs.is_empty());
    assert!(valid(&g.data.world));
}

#[test]
fn hoe_patterns_share_preview_and_commit_checks() {
    let mut g = field();
    for (id, count) in [(384, 1), (385, 3), (386, 5), (387, 9)] {
        g.data.world.farmland.clear();
        equip(&mut g, id);
        let cursor = vec2(-19., 19.);
        let preview: Vec<_> = plan(&g, cursor)
            .unwrap()
            .filter_map(|(p, ok)| ok.then_some(p))
            .collect();
        assert_eq!(preview.len(), count);
        assert!(g.data.world.farmland.is_empty());
        assert!(till(&mut g, cursor));
        assert_eq!(g.data.world.farmland, preview);
        assert!(till(&mut g, cursor));
        assert_eq!(g.data.world.farmland.len(), count);
        assert_eq!(g.hand(), Some(id));
        assert!(valid(&g.data.world));
    }
    assert!(!till(&mut g, vec2(REACH + 1., 0.)));
    assert!(!till(&mut g, Vec2::NAN));
    equip(&mut g, 32);
    assert!(!till(&mut g, Vec2::ZERO));
}

#[test]
fn till_skips_non_soil_and_occupied_cells() {
    let mut g = field();
    equip(&mut g, 387);
    let w = &mut g.data.world;
    w.blocks_from = Some(0);
    w.patches = vec![Vec2::ZERO, vec2(40., 0.)];
    w.fill_materials = vec![(0, 368), (1, 367)];
    assert!(w.construct(12, vec2(-40., 0.), 0., true));
    assert!(w.construct(250, vec2(0., -40.), 0., true));
    assert!(till(&mut g, Vec2::ZERO));
    let land = &g.data.world.farmland;
    assert!(!land.contains(&Vec2::ZERO));
    assert!(land.contains(&vec2(40., 0.)));
    assert!(!land.contains(&vec2(-40., 0.)));
    assert!(!land.contains(&vec2(0., -40.)));
}

#[test]
fn right_click_tills_and_alt_sows_the_food_itself() {
    let mut g = field();
    let mut click = Controls {
        pointer: g.origin(),
        right: true,
        ..Default::default()
    };
    equip(&mut g, 384);
    g.update(&click, 0.01);
    assert_eq!(g.data.world.farmland, [Vec2::ZERO]);
    assert!(g.dest.is_none());
    for (item, id) in [(4, 4), (67, 13), (68, 14), (69, 15), (70, 16)] {
        equip(&mut g, item);
        assert_eq!(g.placing(), Some(id));
        let other = vec2(40., 0.);
        assert!(!g.data.world.valid(id, other));
        assert!(!g.data.world.free_site(id, other));
        click.alt = true;
        g.update(&click, 0.01);
        assert_eq!(g.hand(), None);
        assert_eq!(g.data.world.built.len(), 1);
        let site = &g.data.world.built[0];
        assert_eq!(site.id, id);
        g.data.time = site.since + 120.;
        let (kind, count) = site.yield_at(g.data.time);
        assert_eq!(kind, item);
        assert!((2..=4).contains(&count));
        let action = Controls {
            action: true,
            ..Default::default()
        };
        g.data.bag.fill(Stack {
            id: 0,
            n: items::STACK_LIMIT,
            ..Default::default()
        });
        g.update(&action, 0.01);
        assert!(g.data.world.built[0].ripe(g.data.time));
        g.data.bag.fill(Stack::default());
        g.update(&action, 0.01);
        g.update(&action, 0.01);
        assert_eq!(items::count(&g.data.bag, item), count);
        assert_eq!(g.data.world.built[0].id, VACANT);
        assert_eq!(g.data.world.farmland, [Vec2::ZERO]);
    }
}

#[test]
fn tap_sows_only_on_tilled_soil_and_consumes_once() {
    for (item, crop) in [
        (4, 4),
        (56, 4),
        (67, 13),
        (71, 13),
        (422, 19),
        (423, 20),
        (424, 21),
    ] {
        let mut g = field();
        equip(&mut g, item);
        g.data.bag[56].n = 2;
        let click = Controls {
            pointer: g.origin() + vec2(8., -7.),
            pressed: true,
            ..Default::default()
        };
        g.update(&click, 0.01);
        assert!(g.data.world.built.is_empty());
        assert_eq!(g.data.bag[56].n, 2);
        g.data.world.farmland.push(Vec2::ZERO);
        assert_eq!(g.direct_seed(click.pointer - g.origin()), Some(crop));
        g.update(&click, 0.01);
        g.update(&click, 0.01);
        assert_eq!(g.data.world.built.len(), 1);
        assert_eq!(g.data.world.built[0].id, crop);
        assert_eq!(g.data.bag[56].n, 1);
    }
}

#[test]
fn guest_taps_share_the_tray_placement_and_range_checks() {
    use crate::industry::{Unit, catalog::FARM, tray};
    let mut g = field();
    g.data.seat = 1;
    let home = vec2(20., 20.);
    let cell = tray::center(home, 3);
    g.data.world.factory.units = vec![Unit::new(FARM, home)];
    equip(&mut g, 422);
    g.data.bag[56].n = 2;
    let tap = |g: &mut Game| {
        let c = Controls {
            pressed: true,
            pointer: g.origin() + cell,
            ..Default::default()
        };
        let wire = serde_json::to_vec(&c).unwrap();
        g.update(&serde_json::from_slice(&wire).unwrap(), 0.01);
    };
    g.data.player = vec2(-230., 0.);
    tap(&mut g);
    assert_eq!(g.data.bag[56].n, 2);
    assert!(tray::sample(&g.data.world, cell).is_none());
    g.data.player = Vec2::ZERO;
    tap(&mut g);
    tap(&mut g);
    assert_eq!(tray::sample(&g.data.world, cell), Some(422));
    assert_eq!(g.data.bag[56].n, 1);
    assert!(g.mode.is_none());
}

#[test]
fn axe_returns_only_planted_berry_and_keeps_slot_indices() {
    let mut g = field();
    assert!(g.data.world.construct(BERRIES, Vec2::ZERO, 0., false));
    assert!(g.data.world.construct(8, vec2(80., 0.), 0., true));
    let click = Controls {
        pointer: g.origin(),
        pressed: true,
        ..Default::default()
    };
    equip(&mut g, 31);
    g.update(&click, 0.01);
    assert_eq!(g.data.world.built[0].id, BERRIES);
    g.data.bag.fill(Stack {
        id: 75,
        n: items::STACK_LIMIT,
        ..Default::default()
    });
    equip(&mut g, 30);
    g.update(&click, 0.01);
    assert_eq!(g.data.world.built[0].id, BERRIES);
    g.data.bag[0] = Stack::default();
    g.update(&click, 0.01);
    g.update(&click, 0.01);
    assert_eq!(g.data.world.built[0].id, VACANT);
    assert_eq!(g.data.world.built[1].id, 8);
    assert_eq!((g.data.bag[0].id, g.data.bag[0].n), (75, 1));
}

#[test]
fn mixed_trees_share_four_slots_in_one_large_tile() {
    for free in [false, true] {
        let mut g = field();
        let w = &mut g.data.world;
        for (id, p) in [
            (12, Vec2::ZERO),
            (325, vec2(40., 0.)),
            (330, vec2(0., 40.)),
            (12, Vec2::splat(40.)),
        ] {
            assert!(w.construct(id, p + vec2(8., -9.), 0., free));
            assert_eq!(w.nodes.last().unwrap().p, p);
            assert!(!w.construct(12, p - Vec2::splat(13.), 0., free));
            assert!(!w.construct(326, p + Vec2::splat(13.), 0., free));
        }
        assert_eq!(w.nodes.len(), 4);
        assert!(crate::orchard::valid(w));
        w.grow(900.);
        assert!(!w.construct(12, Vec2::ZERO, 901., free));
    }
}

#[test]
fn legacy_trees_count_by_root_even_on_negative_tiles() {
    let mut g = field();
    let w = &mut g.data.world;
    let corner = Vec2::splat(-80.);
    let opposite = Vec2::splat(-40.);
    for offset in [1., 4., 7., 10.] {
        w.nodes.push(crate::world::Node {
            p: corner - Vec2::splat(offset),
            kind: 0,
            cooldown: 0.,
        });
    }
    assert!(!w.free_site(12, opposite));
    w.nodes.pop();
    assert!(w.free_site(12, opposite));
    assert!(!w.free_site(12, corner));
}

#[test]
fn farmland_loads_legacy_and_rejects_duplicate_or_invalid_centers() {
    let mut g = field();
    let w = &mut g.data.world;
    w.farmland = vec![vec2(-40., 0.), Vec2::ZERO];
    let mut json = serde_json::to_value(&*w).unwrap();
    let mut loaded: World = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(loaded.farmland, w.farmland);
    for bad in [Vec2::ZERO, Vec2::ONE, Vec2::NAN, Vec2::splat(1e8)] {
        loaded.farmland.push(bad);
        assert!(!valid(&loaded));
        loaded.farmland.pop();
    }
    json.as_object_mut().unwrap().remove("farmland");
    let legacy: World = serde_json::from_value(json).unwrap();
    assert!(legacy.farmland.is_empty() && valid(&legacy));
}

#[test]
fn separate_seeds_require_two_free_slots_and_do_not_reroll() {
    for seed in 422..=424 {
        let mut g = field();
        let p = Vec2::ZERO;
        g.data.world.farmland.push(p);
        equip(&mut g, seed);
        let click = Controls {
            pointer: g.origin(),
            alt: true,
            right: true,
            ..Default::default()
        };
        g.update(&click, 0.01);
        assert!(g.hand().is_none());
        let crop = &g.data.world.built[0];
        assert_eq!(crop.id, seed - 403);
        let expected = produce::harvest(crop.id, p, crop.since).unwrap();
        g.data.time = crop.since + 121.;
        g.data.bag.fill(Stack {
            id: 0,
            n: items::STACK_LIMIT,
            ..Default::default()
        });
        g.data.bag[0] = Stack::default();
        let pick = Controls {
            action: true,
            ..Default::default()
        };
        g.update(&pick, 0.01);
        assert_eq!(items::count(&g.data.bag, seed + 3), 0);
        assert!(g.data.world.built[0].ripe(g.data.time));
        g.data = serde_json::from_slice(&serde_json::to_vec(&g.data).unwrap()).unwrap();
        g.data.bag[1] = Stack::default();
        g.update(&pick, 0.01);
        for (item, n) in expected {
            assert_eq!(items::count(&g.data.bag, item), n);
        }
        assert_eq!(g.data.world.built[0].id, VACANT);
        assert!(crate::food::eat_seconds(seed + 3).is_some());
        assert!(crate::food::eat_seconds(seed).is_none());
    }
}
#[test]
fn harvest_ranges_cover_all_outcomes() {
    for site in 19..=21 {
        let mut outcomes = std::collections::HashSet::new();
        for i in 0..512 {
            let [(fruit, a), (seed, b)] = produce::harvest(site, vec2(40., 80.), i as f32).unwrap();
            assert_eq!(seed + 3, fruit);
            assert_eq!(self::seed(seed), Some(site));
            assert!(self::seed(fruit).is_none());
            if site == 19 {
                assert!((2..=4).contains(&a) && (2..=4).contains(&b));
            } else {
                assert_eq!(a, 1);
                assert!((2..=3).contains(&b));
            }
            outcomes.insert((a, b));
        }
        assert_eq!(outcomes.len(), if site == 19 { 9 } else { 2 });
    }
}
