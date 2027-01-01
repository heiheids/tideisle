use super::*;
use crate::rules::Mode;

mod barriers;

fn hand(g: &mut Game, item: usize) {
    g.data.selected = 0;
    g.data.bag[56] = Stack {
        id: item,
        n: 1,
        ..Default::default()
    };
}

#[test]
fn raft_launch_uses_water_target_and_boards_without_spending_or_teleporting() {
    let mut g = Game::default();
    g.data.rules = Mode::Survival;
    g.data.settings.snap = true;
    g.data.wild = crate::wild::Wild::quiet();
    g.data.world.built.clear();
    g.data.world.nodes.clear();
    let start = vec2(375., 0.);
    let sea = vec2(562., 7.);
    g.data.player = start;
    hand(&mut g, RAFT);
    assert_eq!(g.placing(), Some(RAFT));
    let click = Controls {
        right: true,
        alt: true,
        pointer: g.origin() + sea,
        ..Default::default()
    };
    assert!(!g.preview_site(RAFT, g.origin() + start).1);
    assert!(!g.preview_site(RAFT, click.pointer + Vec2::X * 80.).1);
    g.data.world.built.push(craft::Site {
        p: start + Vec2::X * 40.,
        id: 261,
        since: 0.,
        vertical: false,
        chest: vec![],
    });
    assert!(!g.preview_site(RAFT, click.pointer).1);
    g.update(&click, 0.025);
    g.update(&Controls::default(), 0.025);
    assert_eq!(g.data.player, start);
    g.data.world.built[0].since = -1.;
    assert_eq!(g.preview_site(RAFT, click.pointer), (sea, true));
    g.update(&click, 0.025);
    assert_eq!(g.data.player, start);
    for _ in 0..80 {
        g.update(&Controls::default(), 0.025);
    }
    assert!(g.data.player.distance(sea) <= 1., "{:?}", g.data.player);
    assert!(!crate::shore::land(
        &g.data.world,
        g.data.player,
        g.data.time
    ));
    assert_eq!(g.hand(), Some(RAFT));
    assert_eq!(g.data.world.built.len(), 1);
}

#[test]
fn ranch_fence_snaps_underfoot_and_never_blocks_players() {
    use crate::items::RANCH_FENCE;
    let mut g = Game::default();
    g.data.id = 161;
    g.data.name = "Ranch".into();
    g.data.wild = crate::wild::Wild::quiet();
    g.data.player = Vec2::ZERO;
    g.data.settings.snap = false;
    g.data.world.nodes.clear();
    g.data.world.orchard.clear();
    g.data.world.built.clear();
    // 同一圈连续放置；格心即使有角色也允许建造。
    for off in [-1., 0., 1.] {
        let p = vec2(off * settlement::CELL, 0.);
        hand(&mut g, RANCH_FENCE);
        let pointer = g.origin() + p + vec2(9., 4.);
        assert_eq!(g.placing(), Some(RANCH_FENCE));
        assert_eq!(g.preview_site(RANCH_FENCE, pointer), (p, true));
        g.update(
            &Controls {
                pointer,
                right: true,
                alt: true,
                ..Default::default()
            },
            0.016,
        );
        assert_eq!(g.hand(), None);
        let w = &g.data.world;
        let site = &w.built[settlement::pick(w, p).unwrap()];
        assert_eq!((site.id, site.p), (RANCH_FENCE, p));
        assert!(!settlement::solid(site) && !settlement::blocked(w, p));
        assert!(!w.free_site(RANCH_FENCE, p));
    }
    let center = g.origin();
    g.update(
        &Controls {
            pressed: true,
            alt: true,
            pointer: center,
            ..Default::default()
        },
        0.016,
    );
    assert!(g.data.world.built[1].vertical);
    let mut saved: Island = serde_json::from_slice(&serde_json::to_vec(&g.data).unwrap()).unwrap();
    assert!(crate::save::valid(&saved));
    let start = vec2(0., -50.);
    assert!(settlement::clear_path(&saved.world, start, -start));
    assert!(settlement::can_move(&saved.world, start, -start));
    assert!(settlement::recover(&mut saved, Vec2::ZERO).is_some());
    assert_eq!(items::count(&saved.bag, RANCH_FENCE), 1);
    assert!(settlement::recover(&mut saved, Vec2::ZERO).is_none());
    g.data.player = start;
    for _ in 0..60 {
        g.update(
            &Controls {
                axis: Vec2::Y,
                ..Default::default()
            },
            1. / 60.,
        );
    }
    assert!(g.data.player.y > settlement::WALL_RADIUS);
}

#[test]
fn every_placement_obeys_snap_and_distance_after_rounding() {
    let mut g = Game::default();
    let view = Controls::default().visible();
    let raw = vec2(43., 57.);
    let far = g.data.player + vec2(217., 214.);
    for mode in [Mode::Survival, Mode::Hardcore, Mode::Relaxed] {
        g.data.rules = mode;
        for item in (52..=63)
            .chain(71..=75)
            .chain(250..=267)
            .chain(325..=330)
            .chain(346..=359)
            .chain(367..=383)
            .chain([8, 271, 272, 273, 279, 286, 287, 289, 290, 291, 292])
        {
            hand(&mut g, item);
            let id = g.placing().unwrap();
            assert!(matches!(
                g.plan(id, far + g.origin(), view, false).1,
                Some(Blocked::Range)
            ));
            let small = matches!(id,4|5|12..=16|18|250..=263|325..=330|353..=359|367|369|370);
            let snapped = if small {
                Vec2::splat(40.)
            } else {
                Vec2::splat(20.)
            };
            let fixed = matches!(item, 8 | 56 | 63 | 71..=75 | 250..=255 | 286 | 287 | 325..=330 | 346..=359 | 367..=383);
            for snap in [false, true] {
                let (p, _) = g.plan(id, raw + g.origin(), view, snap);
                assert_eq!(p, if fixed || snap { snapped } else { raw }, "item {item}");
            }
        }
        let edge = g.origin() + g.data.player + vec2(REACH, 0.);
        assert!(g.plan(0, edge, view, false).1.is_none());
        assert!(matches!(
            g.plan(0, edge, view, true).1,
            Some(Blocked::Range)
        ));
        assert!(matches!(
            g.plan(0, edge + Vec2::X, view, false).1,
            Some(Blocked::Range)
        ));
    }
}

#[test]
fn only_alt_right_places_even_with_food_in_hand() {
    let mut g = Game::default();
    g.data.world.nodes.clear();
    hand(&mut g, 75);
    for (left, right, alt) in [
        (true, false, false),
        (true, false, true),
        (false, true, false),
        (false, true, true),
    ] {
        g.update(
            &Controls {
                pointer: g.origin(),
                pressed: left,
                right,
                right_held: right,
                alt,
                ..Default::default()
            },
            0.02,
        );
        assert_eq!(g.data.world.built.len(), usize::from(alt && right));
        assert_eq!(g.data.bag[56].n, u32::from(!(alt && right)));
    }
    assert!(g.meal_progress().is_none() && g.dest.is_none());
}

#[test]
fn four_plants_per_tile_leave_independent_tilled_cells() {
    for mode in [Mode::Creative, Mode::Survival] {
        let mut g = Game::default();
        g.data.rules = mode;
        g.data.world.nodes.clear();
        for (i, item) in [56, 71, 72, 73, 74].into_iter().enumerate() {
            hand(&mut g, item);
            let id = g.placing().unwrap();
            let expected = vec2((i % 2) as f32 * 40., (i / 2 % 2) as f32 * 40.);
            if i < 4 {
                g.data.world.farmland.push(expected);
            }
            let c = Controls {
                pointer: g.origin() + expected + vec2(8., -11.),
                right: true,
                alt: true,
                ..Default::default()
            };
            assert_eq!(g.preview_site(id, c.pointer), (expected, i < 4));
            g.update(&c, 0.01);
            assert_eq!(g.data.world.built.len(), (i + 1).min(4));
            assert_eq!(g.data.bag[56].n, u32::from(mode.creative() || i == 4));
        }
        g.data.time = 150.;
        g.data.player = vec2(39., 39.);
        assert!(g.pick());
        assert_eq!(
            g.data
                .world
                .built
                .iter()
                .filter(|s| s.ripe(g.data.time))
                .count(),
            3
        );
        assert_eq!(g.data.world.built[3].id, settlement::VACANT);
        assert!(g.data.world.farmland.contains(&vec2(40., 40.)));
    }
}

#[test]
fn creative_view_includes_wide_extensions_but_not_offscreen() {
    let mut g = Game::default();
    g.data.rules = Mode::Creative;
    for (i, item) in [63, 286, 287].into_iter().enumerate() {
        hand(&mut g, item);
        let mut c = Controls {
            pointer: vec2(1450., 300. + i as f32 * 80.),
            right: true,
            alt: true,
            ..Default::default()
        };
        let old = g.data.world.patches.len();
        g.update(&c, 0.01);
        assert_eq!(g.data.world.patches.len(), old);
        c.viewport = vec2(1920., 1080.);
        g.update(&c, 0.01);
        assert_eq!(g.data.world.patches.len(), old + 1);
        assert_eq!(
            g.data.world.patches[old],
            settlement::snap(11, c.pointer - g.origin())
        );
        assert!(g.dirty);
    }
}

#[test]
fn negative_coords_and_snapped_floor_recovery() {
    let mut g = Game::default();
    g.data.world.nodes.clear();
    for n in -180..180 {
        let p = Vec2::splat(n as f32);
        assert_eq!(
            settlement::snap(11, p),
            settlement::snap(11, settlement::snap(4, p))
        );
    }
    hand(&mut g, 250);
    let p = vec2(69., 19.);
    let c = Controls {
        right: true,
        alt: true,
        pointer: g.origin() + p,
        ..Default::default()
    };
    let p = vec2(80., 0.);
    assert_eq!(g.preview_site(250, c.pointer), (p, true));
    g.update(&c, 0.01);
    assert_eq!(g.data.world.built[0].p, p);
    assert!(settlement::recover(&mut g.data, p + Vec2::splat(14.)).is_some());
    assert_eq!(g.data.world.built[0].id, settlement::VACANT);
}

#[test]
fn adjacent_sites_hit_visible_pixels_and_obey_depth() {
    let mut g = Game::default();
    let w = &mut g.data.world;
    w.nodes.clear();
    assert!(w.place(0, Vec2::ZERO, 0.));
    assert!(w.place(8, vec2(80., 0.), 0.));
    // 箱子左上方透明，能点击后方工作台；重叠的像素只选前方箱子。
    assert_eq!(settlement::pick(w, vec2(48., -54.)), Some(0));
    assert_eq!(settlement::pick(w, vec2(48., -48.)), Some(1));
    assert_eq!(settlement::pick(w, vec2(80., -85.)), None);
    assert!(w.place(10, vec2(0., 80.), 0.));
    assert_eq!(settlement::pick_fire(w, vec2(0., 60.)), Some(0));
    assert_eq!(settlement::pick(w, vec2(0., 60.)), None);
}

#[test]
fn both_modes_respect_tile_edges_and_layers() {
    for free in [false, true] {
        let mut g = Game::default();
        let w = &mut g.data.world;
        w.nodes.clear();
        assert!(w.construct(371, Vec2::ZERO, 0., free));
        assert_eq!(w.built[0].p, Vec2::splat(20.));
        for p in [Vec2::ZERO, Vec2::X * 40., Vec2::Y * 40., Vec2::splat(40.)] {
            assert!(!w.construct(250, p, 0., free));
        }
        assert!(w.construct(250, vec2(80., 0.), 0., free));
        assert_eq!(
            settlement::recoverable_floor(w, vec2(59., 0.), Vec2::ZERO),
            Some(0)
        );
        assert_eq!(
            settlement::recoverable_floor(w, vec2(60., 0.), Vec2::ZERO),
            Some(1)
        );
        assert!(w.construct(0, Vec2::ZERO, 0., free));
        assert_eq!(
            settlement::recoverable_floor(w, vec2(59., 0.), Vec2::ZERO),
            None
        );
        for id in [0, 7, 8, 10, 279, settlement::OVEN] {
            assert!(!w.construct(id, vec2(79., 79.), 0., free));
        }
        assert!(w.construct(10, vec2(80., 0.), 0., free));
        assert!(!w.construct(8, vec2(110., 0.), 0., free));
    }
}

#[test]
fn tool_recovery_preserves_nonempty_chests_and_slot_indices() {
    let mut g = Game::default();
    g.data.world.nodes.clear();
    g.data.bag.fill(Stack::default());
    let p = vec2(80., 0.);
    assert!(g.data.world.place(8, p, 0.));
    assert!(g.data.world.place(0, Vec2::ZERO, 0.));
    hand(&mut g, 4);
    assert!(!g.shift_recover(p));
    hand(&mut g, 30);
    g.data.world.built[0].chest[0] = Stack {
        id: 1,
        n: 1,
        ..Default::default()
    };
    assert!(g.shift_recover(p));
    assert_eq!(g.data.world.built[0].id, 8);
    assert_eq!(items::count(&g.data.bag, 60), 0);
    g.data.world.built[0].chest[0] = Stack::default();
    g.update(
        &Controls {
            pointer: g.origin() + p,
            pressed: true,
            shift: true,
            ..Default::default()
        },
        0.01,
    );
    assert_eq!(g.data.world.built[0].id, settlement::VACANT);
    assert!(g.data.world.built[0].chest.is_empty());
    assert_eq!(g.data.world.built[1].id, 0);
    assert_eq!(items::count(&g.data.bag, 60), 1);
}

#[test]
fn harvest_and_replant_the_same_berry_item() {
    let mut g = Game::default();
    g.data.world.nodes.clear();
    g.data.bag.fill(Stack::default());
    hand(&mut g, 75);
    let plant = |g: &mut Game, p| {
        let c = Controls {
            pointer: g.origin() + p,
            right: true,
            alt: true,
            ..Default::default()
        };
        assert_eq!(g.placing(), Some(settlement::BERRIES));
        g.update(&c, 0.01);
    };
    plant(&mut g, vec2(6., -5.));
    assert_eq!(g.data.bag[56].n, 0);
    let s = &g.data.world.built[0];
    assert_eq!(s.p, Vec2::ZERO);
    assert_eq!(s.stage(s.since + 31.), 1);
    assert!(!s.ripe(s.since + 59.));
    g.data.time = s.since + 61.;
    let (item, n) = s.yield_at(g.data.time);
    assert_eq!(item, 75);
    assert!(n >= 3);
    // 满包采摘不应消耗本茬果实。
    g.data.bag.fill(Stack {
        id: 0,
        n: items::STACK_LIMIT,
        ..Default::default()
    });
    assert!(g.pick());
    assert!(g.data.world.built[0].ripe(g.data.time));
    g.data.bag.fill(Stack::default());
    assert!(g.pick());
    assert_eq!(g.data.world.built[0].stage(g.data.time), 0);
    let idx = g
        .data
        .bag
        .iter()
        .position(|s| s.id == item && s.n == n)
        .unwrap();
    g.data.bag.swap(idx, 56);
    plant(&mut g, vec2(41., 2.));
    assert_eq!(g.data.bag[56].n, n - 1);
    assert_eq!(g.data.world.built[1].p, vec2(40., 0.));
    assert!(!g.data.world.free_site(4, vec2(40., 0.)));
}

#[test]
fn kitchen_recovery_requires_empty_station_and_bag_space() {
    for (item, id, other) in [(62, 10, 292), (292, 292, 10)] {
        let mut g = Game::default();
        g.data.world.nodes.clear();
        g.data.world.fires.clear();
        g.data.bag.fill(Stack::default());
        hand(&mut g, item);
        let p = vec2(80., 0.);
        assert_eq!(g.placing(), Some(id));
        g.data.settings.snap = false;
        let c = Controls {
            pointer: g.origin() + p,
            right: true,
            alt: true,
            ..Default::default()
        };
        g.update(&c, 0.01);
        assert_eq!(g.data.bag[56].n, 0);
        assert!(!g.data.world.free_site(other, p));
        crate::kitchen::fixture(&mut g.data, p);
        let point = p - vec2(0., 17.);
        assert!(settlement::recover(&mut g.data, point).is_some());
        assert!(crate::kitchen::busy(&g.data, p));
        assert_eq!(crate::items::count(&g.data.bag, item), 0);
        crate::kitchen::tick(&mut g.data, 300.);
        assert!(crate::kitchen::display(&g.data, p).1.is_some());
        assert!(settlement::recover(&mut g.data, point).is_some());
        assert_eq!(crate::items::count(&g.data.bag, item), 0);
        g.data.kitchens.clear();
        g.data.bag.fill(Stack {
            id: 0,
            n: items::STACK_LIMIT,
            ..Default::default()
        });
        assert!(settlement::recover(&mut g.data, point).is_some());
        assert!(!g.data.world.free_site(other, p));
        g.data.bag[0] = Stack::default();
        assert!(settlement::recover(&mut g.data, point).is_some());
        assert_eq!(crate::items::count(&g.data.bag, item), 1);
        assert!(g.data.world.free_site(other, p));
        assert!(settlement::recover(&mut g.data, point).is_none());
    }
}

#[test]
fn light_gestures_and_middle_click_use_the_actual_world() {
    let mut g = Game::default();
    g.data.world.nodes.clear();
    g.data.player = Vec2::ZERO;
    let run = |g: &mut Game, p: Vec2, mut c: Controls| {
        c.pointer = g.origin() + p;
        g.update(&c, 0.02);
    };
    let place = Controls {
        right: true,
        alt: true,
        ..Default::default()
    };
    let grab = Controls {
        pressed: true,
        held: true,
        ..Default::default()
    };
    let take = Controls {
        pressed: true,
        shift: true,
        ..Default::default()
    };
    let copy = Controls {
        middle_pressed: true,
        ..Default::default()
    };
    hand(&mut g, crate::lighting::TORCH);
    let ground = vec2(80., 40.);
    run(&mut g, ground + vec2(5., 4.), place);
    assert_eq!(g.data.world.lights[0].p, ground);
    assert!(settlement::lit(&g.data.world, ground));
    assert!(!settlement::blocked(&g.data.world, ground));
    run(&mut g, ground, copy);
    assert_eq!(items::count(&g.data.bag, 420), 0);
    run(&mut g, ground, take);
    assert!(g.data.world.lights.is_empty());
    assert_eq!(items::count(&g.data.bag, 420), 1);
    hand(&mut g, 421);
    let ocean = vec2(530., 152.);
    run(&mut g, ocean, place);
    assert_eq!(g.data.world.lights[0].p, ocean);
    run(&mut g, ocean, grab);
    run(
        &mut g,
        ground,
        Controls {
            held: true,
            ..Default::default()
        },
    );
    assert_eq!(g.data.world.lights[0].p, ground);
    run(&mut g, ocean, Controls::default());
    assert_eq!(g.data.world.lights[0].p, ground);
    run(&mut g, ground, take);
    assert_eq!(items::count(&g.data.bag, 421), 1);
    assert!(g.data.world.lights.is_empty());
    g.data.rules = Mode::Creative;
    let id = crate::industry::catalog::MINER;
    let machine = vec2(100., 100.);
    g.data
        .world
        .factory
        .units
        .push(crate::industry::Unit::new(id, machine));
    for shift in [false, true] {
        let c = Controls { shift, ..copy };
        let msg = serde_json::to_string(&c).unwrap();
        run(&mut g, machine, serde_json::from_str(&msg).unwrap());
        assert_eq!(
            items::count(&g.data.bag, id),
            if shift { items::STACK_LIMIT + 1 } else { 1 }
        );
    }
    assert_eq!(g.data.world.factory.units.len(), 1);
}
#[test]
fn shovel_and_raw_backfill_use_one_material_per_quarter() {
    for large in [false, true] {
        let mut g = Game::default();
        g.data.rules = Mode::Survival;
        g.data.world.nodes.clear();
        g.data.world.built.clear();
        g.data.world.fires.clear();
        let p = if large {
            vec2(260., -60.)
        } else {
            vec2(240., -40.)
        };
        g.data.player = p - Vec2::X * 80.;
        hand(&mut g, 32);
        g.update(
            &Controls {
                right: true,
                shift: large,
                pointer: p + g.origin(),
                ..Default::default()
            },
            0.02,
        );
        assert_eq!(g.data.world.digs, vec![p]);
        assert_eq!(items::count(&g.data.bag, 285), if large { 4 } else { 1 });
        let cells = if large {
            vec![
                p + vec2(-20., -20.),
                p + vec2(20., -20.),
                p + vec2(-20., 20.),
                p + vec2(20., 20.),
            ]
        } else {
            vec![p]
        };
        for (i, &cell) in cells.iter().enumerate() {
            hand(&mut g, if i % 2 == 0 { 2 } else { 285 });
            let id = g.placing().unwrap();
            let pointer = cell + g.origin();
            assert!(g.preview_site(id, pointer).1);
            let click = Controls {
                right: true,
                alt: true,
                pointer: pointer,
                ..Default::default()
            };
            g.update(&click, 0.02);
            assert!(g.hand().is_none());
            assert!(g.data.world.valid_digs());
            assert!(g.data.world.walkable(cell));
            assert_eq!(g.data.world.digs.len(), cells.len() - i - 1);
            hand(&mut g, 2);
            assert!(!g.preview_site(id, pointer).1);
            g.update(&click, 0.02);
            assert_eq!(g.hand(), Some(2));
        }
    }
}

#[test]
fn fill_under_surface_buildings_preserves_both_layers() {
    let mut w = world::World::new();
    let p = vec2(260., -60.);
    w.nodes.clear();
    w.built.clear();
    w.digs.push(p);
    assert!(w.construct(0, p, 0., true));
    assert!(w.free_site(11, p));
    assert!(w.place(11, p, 0.));
    assert_eq!(w.built[0].id, 0);
    assert_eq!(w.built[0].p, p);
    assert!(!w.place(11, p, 0.));
    assert!(!w.free_site(11, p));
}

#[test]
fn both_small_pits_take_one_pile_and_green_at_next_midnight() {
    let mut g = Game::default();
    g.data.world.nodes.clear();
    let p = vec2(40., 10.);
    g.data.player = p;
    g.data.time = 100.;
    hand(&mut g, 32);
    let click = Controls {
        pointer: p + g.origin(),
        pressed: true,
        ..Default::default()
    };
    g.update(&click, 0.02);
    assert_eq!(items::count(&g.data.bag, 367), 1);
    assert_eq!(items::count(&g.data.bag, 285), 0);
    assert!(g.data.water.blocked(p));
    g.data.selected = g.data.bag[56..].iter().position(|s| s.id == 367).unwrap();
    g.update(
        &Controls {
            pointer: click.pointer,
            right: true,
            alt: true,
            ..Default::default()
        },
        0.02,
    );
    assert!(!g.data.water.blocked(p));
    assert_eq!(items::count(&g.data.bag, 367), 0);
    let q = vec2(240., -40.);
    let w = &mut g.data.world;
    w.digs.push(q);
    assert!(w.place(367, q, 100.));
    let index = w.fill_at(q).unwrap();
    assert!(w.walkable(q));
    let r = w.patch_radius(index);
    assert!(!w.settle(159.9));
    assert!(w.settle(160.));
    assert_eq!(r, w.patch_radius(index));
    assert_eq!(w.fill_item(index), 367);
}

#[test]
fn paddle_only_when_moving_at_sea() {
    use crate::sound::Cue;
    let mut g = Game::default();
    g.data.rules = Mode::Survival;
    g.data.wild = crate::wild::Wild::quiet();
    g.data.world.built.clear();
    g.data.world.nodes.clear();
    hand(&mut g, RAFT);
    for (pos, axis, water) in [
        (Vec2::ZERO, Vec2::X, false),
        (vec2(562., 7.), Vec2::X, true),
        (vec2(562., 7.), Vec2::ZERO, true),
    ] {
        g.data.player = pos;
        g.cue = None;
        g.step = 0.;
        g.update(
            &Controls {
                axis,
                ..Default::default()
            },
            0.025,
        );
        assert_eq!(crate::ui::raft_in_use(&g.data), water);
        assert_eq!(
            crate::render::visible_hand(g.hand(), water),
            (!water).then_some(RAFT)
        );
        assert_eq!(crate::render::visible_hand(Some(30), water), Some(30));
        assert_eq!(g.hand(), Some(RAFT));
        if axis == Vec2::ZERO {
            assert!(g.cue.is_none());
        } else if water {
            assert!(matches!(g.cue, Some(Cue::Paddle)));
        } else {
            assert!(matches!(g.cue, Some(Cue::Step)));
        }
    }
}
