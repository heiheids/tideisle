//! 从真实 Controls 驱动世界，不依赖窗口、字体、音频设备或玩家存档。
use crate::{
    game::Game,
    input::Controls,
    inventory::Mode,
    items::{self, Stack, count},
    save,
    world::{Node, SPAWN},
};
use macroquad::prelude::*;

const DT: f32 = 0.05;

// 保留真实海岸和岛群，只隔离会争抢鼠标命中或 F 拾取优先级的资源。
fn scene() -> Game {
    let mut g = Game::default();
    g.data.world.nodes.clear();
    g.data.world.orchard.clear();
    g.data.wild = crate::wild::Wild::quiet();
    g
}
fn resource(g: &mut Game, kind: usize, p: Vec2) {
    g.data.world.nodes.push(Node {
        p,
        kind,
        cooldown: 0.,
    });
}
fn hand(g: &mut Game, id: usize) {
    g.data.bag[56 + g.data.selected] = Stack {
        id,
        n: 1,
        ..Default::default()
    };
}
fn click(g: &mut Game, p: Vec2, right: bool) {
    let pointer = g.origin() + p;
    let build = !right && g.placing().is_some();
    g.update(
        &Controls {
            pointer,
            alt: build,
            right: right || build,
            pressed: !right && !build,
            held: !right && !build,
            ..Default::default()
        },
        DT,
    );
}
fn idle(g: &mut Game, frames: usize) {
    for _ in 0..frames {
        g.update(&Controls::default(), DT);
    }
}
#[test]
fn berries_need_a_full_cycle_before_second_pick() {
    let mut g = scene();
    resource(&mut g, 2, SPAWN + vec2(60., 0.));
    let input = Controls {
        sweep: true,
        ..Default::default()
    };
    let start = count(&g.data.bag, 75);
    g.update(&input, DT);
    assert_eq!(count(&g.data.bag, 75), start + 2);
    let frames = (crate::world::respawn(2) / DT) as usize;
    idle(&mut g, frames - 15);
    g.update(&input, DT);
    assert_eq!(count(&g.data.bag, 75), start + 2);
    idle(&mut g, 20);
    g.update(&input, DT);
    assert_eq!(count(&g.data.bag, 75), start + 4);
}
#[test]
fn orchard_plant_pick_refruit_and_fell() {
    let mut g = scene();
    let p = SPAWN - Vec2::X * 75.;
    hand(&mut g, 330);
    assert_eq!(g.placing(), Some(330));
    click(&mut g, p, false);
    assert_eq!(g.hand(), None);
    let tree = g.data.world.orchard[0];
    assert_eq!((tree.fruit, tree.sapling()), (324, 330));
    assert!((480. ..=720.).contains(&tree.left));
    assert!(g.target(tree.p).is_none());
    g.data.world.grow(tree.left - 1.);
    click(&mut g, tree.p, true);
    assert_eq!(count(&g.data.bag, 324), 0);
    g.data.world.grow(2.);
    let bag = g.data.bag.clone();
    g.data.bag.fill(Stack {
        id: 1,
        n: 100,
        ..Default::default()
    });
    click(&mut g, tree.p, true);
    assert_eq!(g.data.world.orchard[0].left, 0.);
    g.data.bag = bag;
    click(&mut g, tree.p - vec2(0., 80.), true);
    let first = count(&g.data.bag, 324);
    assert!((2..=6).contains(&first));
    assert!((479.9..=720.).contains(&g.data.world.orchard[0].left));
    click(&mut g, tree.p, true);
    assert_eq!(count(&g.data.bag, 324), first);
    g.data.world.grow(721.);
    click(&mut g, tree.p, true);
    assert!((2..=6).contains(&(count(&g.data.bag, 324) - first)));
    hand(&mut g, 30);
    click(&mut g, tree.p, false);
    idle(&mut g, 30);
    assert!(g.data.world.nodes.is_empty() && g.data.world.orchard.is_empty());
    assert!(count(&g.data.bag, 0) > 0 && (2..=4).contains(&count(&g.data.bag, 330)));
}

#[test]
fn felled_tree_leaves_free_land_until_manually_replanted() {
    let mut g = scene();
    let a = SPAWN + vec2(70., 0.);
    resource(&mut g, 0, a);
    click(&mut g, a, true);
    assert_eq!(g.data.world.shakes.len(), 1);
    hand(&mut g, 30);
    click(&mut g, a, false);
    idle(&mut g, 27);
    assert!(g.data.world.nodes.is_empty() && g.data.world.shakes.is_empty());
    g.data.world.grow(3600.);
    assert!(g.target(a).is_none());
    assert!(g.data.world.place(12, a, g.data.time));
    assert!(g.target(a).is_none());
    click(&mut g, a, true);
    assert!(g.data.world.shakes.is_empty());
    idle(&mut g, (crate::world::SAPLING_SECONDS / DT) as usize + 2);
    assert_eq!(g.target(a), Some(0));
}
fn craft(g: &mut Game, station: usize, out: usize) {
    let recipe = items::recipes(station)
        .into_iter()
        .find(|r| r.out == out)
        .unwrap();
    assert!(recipe.make(&mut g.data.bag), "无法制作物品 {out}");
}

#[test]
fn right_follow_turn_release_and_left_never_walks() {
    let mut g = scene();
    let mut c = Controls {
        pointer: vec2(790., 375.),
        pressed: true,
        held: true,
        ..Default::default()
    };
    for _ in 0..6 {
        g.update(&c, DT);
        c.pressed = false;
    }
    assert_eq!(g.data.player, SPAWN);
    assert!(g.dest.is_none());
    c.held = false;
    c.right = true;
    c.right_held = true;
    g.update(&c, DT);
    assert!(g.data.player.x > SPAWN.x && g.facing == 2);
    c.right = false;
    c.pointer = vec2(640., 110.);
    g.update(&c, DT);
    assert_eq!(g.facing, 3);
    let pos = g.data.player;
    idle(&mut g, 1);
    assert_eq!(g.data.player, pos);
    assert!(g.dest.is_none() && !g.moving);
    g.data.settings.follow = false;
    g.update(&c, DT);
    assert_eq!(g.data.player, pos);
    g.update(
        &Controls {
            pack: true,
            ..Default::default()
        },
        DT,
    );
    assert_eq!(g.mode, Some(Mode::Bag));
    assert!(g.dest.is_none());
}

#[test]
fn right_follow_with_melee_click_normal_and_heavy() {
    for (left, normal, heavy) in [
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        let mut g = scene();
        hand(&mut g, 222);
        let mut c = Controls {
            right: true,
            right_held: true,
            pointer: vec2(915., 375.),
            pressed: left,
            held: left,
            normal,
            heavy,
            ..Default::default()
        };
        g.update(&c, DT);
        assert_eq!(g.data.wild.swings.len(), 1);
        assert_eq!(g.data.wild.swings[0].heavy, heavy);
        assert!(g.data.player.x > SPAWN.x && g.moving);
        c.right = false;
        c.pressed = false;
        c.pointer = vec2(290., 375.);
        g.update(&c, DT);
        assert!(g.data.player.x <= SPAWN.x + 0.1 && g.moving);
        c.right_held = false;
        let old = g.data.player;
        g.update(&c, DT);
        assert_eq!(g.data.player, old);
    }
}

#[test]
fn held_heavy_does_not_starve_left_attack() {
    let mut g = scene();
    hand(&mut g, 222);
    let mut c = Controls {
        pressed: true,
        held: true,
        heavy: true,
        pointer: vec2(915., 375.),
        ..Default::default()
    };
    g.update(&c, DT);
    assert!(g.data.wild.swings[0].heavy);
    c.pressed = false;
    let end = g.data.heavy_until;
    for _ in 0..90 {
        g.update(&c, DT);
        if g.data.wild.swings.iter().any(|s| !s.heavy) {
            assert!(g.data.time < end);
            return;
        }
    }
    panic!("连续普攻被冷却中的重击阻塞");
}
#[test]
fn right_follow_does_not_steal_drinking_or_cancelled_fishing() {
    let mut g = scene();
    let lake = g.data.water.basins(g.data.time).next().unwrap().0;
    let edge = lake + Vec2::X * 95.;
    g.data.player = edge;
    g.data.stats.thirst = 15.;
    let mut c = Controls {
        pointer: lake + g.origin(),
        right: true,
        right_held: true,
        ..Default::default()
    };
    g.update(&c, DT);
    assert!((14.9..=15.0).contains(&g.data.stats.thirst));
    c.right = false;
    c.pointer = vec2(850., 375.);
    g.update(&c, DT);
    assert_eq!(g.data.player, edge);
    hand(&mut g, 33);
    click(&mut g, lake, false);
    assert!(g.line.active());
    c.right = true;
    g.update(&c, DT);
    assert!(!g.line.active());
    c.right = false;
    g.update(&c, DT);
    assert_eq!(g.data.player, edge);
    c.right = true;
    g.update(&c, DT);
    assert!(g.data.player.x > edge.x);
}

#[test]
fn f_collects_and_e_opens_bag() {
    let mut g = scene();
    resource(&mut g, 4, SPAWN);
    resource(&mut g, 7, SPAWN + Vec2::X * 40.);
    resource(&mut g, 8, SPAWN + Vec2::X * 55.);
    let goal = SPAWN + Vec2::X * 120.;
    let mut e = Controls {
        right_held: true,
        action: true,
        ..Default::default()
    };
    for id in 5..=7 {
        e.pointer = goal + g.origin();
        let before = g.data.player;
        g.update(&e, DT);
        assert!(g.data.player.x > before.x && g.moving);
        assert_eq!(g.dest, Some(goal));
        assert_eq!(g.mode, None);
        assert_eq!(count(&g.data.bag, id), 2);
    }
    assert!(g.data.world.nodes.iter().all(|n| n.cooldown > 0.));
    e.pointer = goal + g.origin();
    g.update(&e, DT);
    assert_eq!(g.mode, None);
    assert_eq!(g.dest, Some(goal));
    resource(&mut g, 4, goal);
    for _ in 0..9 {
        g.update(
            &Controls {
                pointer: goal + g.origin(),
                right_held: true,
                sweep: true,
                ..Default::default()
            },
            DT,
        );
    }
    assert_eq!(count(&g.data.bag, 5), 4);
    idle(&mut g, 16);
    g.update(
        &Controls {
            bag: true,
            ..Default::default()
        },
        DT,
    );
    assert_eq!(g.mode, Some(Mode::Bag));
    assert!(g.dest.is_none());
}

#[test]
fn tree_shaking_needs_three_distinct_half_second_clicks() {
    let mut g = scene();
    let tree = SPAWN + vec2(60., 0.);
    let crown = tree - vec2(0., 90.);
    resource(&mut g, 0, tree);
    resource(&mut g, 1, SPAWN - vec2(60., 0.));
    resource(&mut g, 1, SPAWN + vec2(130., 0.));
    click(&mut g, SPAWN + vec2(130., 0.), true);
    assert!(g.data.world.shakes.is_empty());
    click(&mut g, crown, true);
    click(&mut g, SPAWN - vec2(60., 0.), true);
    assert_eq!(g.data.world.shakes.len(), 1);
    idle(&mut g, 7);
    click(&mut g, crown, true); // 0.45 秒，忽略。
    assert_eq!(g.data.world.shakes[0].count, 1);
    click(&mut g, crown, true); // 0.5 秒，恰好生效。
    assert_eq!(g.data.world.shakes[0].count, 2);
    assert_eq!(count(&g.data.bag, 5), 0);
    // 房主快照保留共享进度和冷却，换人也不能连续结算。
    g = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
    click(&mut g, crown, true);
    assert_eq!(count(&g.data.bag, 5), 0);
    idle(&mut g, 8);
    let bag = g.data.bag.clone();
    g.data.bag.fill(Stack {
        id: 1,
        n: 100,
        ..Default::default()
    });
    click(&mut g, crown, true);
    assert_eq!(g.data.world.shakes[0].count, 2);
    g.data.bag = bag;
    click(&mut g, crown, true);
    assert_eq!(count(&g.data.bag, 5), 1);
    assert_eq!(g.data.world.shakes[0].count, 0);
    assert_eq!(g.data.world.nodes.len(), 3);
}

#[test]
fn tree_work_tracks_original_root_after_another_player_fells_a_tree() {
    let mut g = scene();
    let tree = SPAWN + vec2(60., 0.);
    resource(&mut g, 0, SPAWN);
    resource(&mut g, 1, tree);
    hand(&mut g, 30);
    click(&mut g, tree, false);
    idle(&mut g, 10);
    g.data.world.nodes.remove(0);
    idle(&mut g, 1);
    let work = g.work.as_ref().unwrap();
    assert_eq!((work.index, work.at), (0, tree));
    assert!(work.progress > 1.);
    g.data.world.nodes.clear();
    idle(&mut g, 20);
    assert!(g.work.is_none() && g.drops.is_empty());
}

#[test]
fn tree_requires_axe_locks_for_three_hits_and_can_cancel() {
    let mut g = scene();
    let tree = SPAWN + vec2(60., 0.);
    resource(&mut g, 1, tree);
    resource(&mut g, 3, SPAWN - vec2(60., 0.));
    click(&mut g, tree, false);
    assert!(g.work.is_none());
    hand(&mut g, 31);
    click(&mut g, tree, false);
    assert!(g.work.is_none());
    hand(&mut g, 30);
    click(&mut g, tree, false);
    idle(&mut g, 9);
    assert!(g.work.as_ref().unwrap().progress >= 1.);
    click(&mut g, tree, true);
    assert!(g.work.is_none());
    assert_eq!(count(&g.data.bag, 0), 0);
    click(&mut g, tree, false);
    let competing = Controls {
        hot: Some(1),
        axis: Vec2::Y,
        pressed: true,
        pointer: g.origin() + g.data.world.nodes[1].p,
        ..Default::default()
    };
    // 石斧 2.45 击/秒，9 帧和 17 帧分别跨过第 1、2 击，尚不能结算。
    for frame in 1..=24 {
        g.update(&competing, DT);
        let w = g.work.as_ref().unwrap();
        assert_eq!((w.index, w.tool, g.data.selected), (0, 30, 0));
        assert_eq!(g.data.player, SPAWN);
        if frame == 9 || frame == 17 {
            assert_eq!(w.progress.floor() as usize, if frame == 9 { 1 } else { 2 });
        }
        assert_eq!(count(&g.data.bag, 0), 0);
    }
    idle(&mut g, 1);
    assert!(g.work.is_none());
    assert_eq!(count(&g.data.bag, 0), 5);
    assert!((5..=10).contains(&count(&g.data.bag, 5)));
    assert!((2..=4).contains(&count(&g.data.bag, 8)));
    assert_eq!(g.data.world.nodes.len(), 1);
    assert_eq!(g.data.world.nodes[0].kind, 3);
    assert_eq!(g.data.world.nodes[0].cooldown, 0.);
    assert_eq!(g.drops.len(), 3);
    assert_eq!(g.chip.as_ref().unwrap().hit, 3);
    idle(&mut g, 8);
    assert!(g.chip.is_none());
}

#[test]
fn full_bag_rejects_the_entire_wood_and_sapling_drop() {
    let mut g = scene();
    resource(&mut g, 0, SPAWN);
    g.data.bag.fill(Stack {
        id: 1,
        n: 100,
        ..Default::default()
    });
    g.data.bag[0] = Stack {
        id: 0,
        n: 95,
        ..Default::default()
    };
    // 木材、树枝都能叠入，唯独树苗没空间；整次砍伐必须回滚。
    g.data.bag[1] = Stack {
        id: 5,
        n: 90,
        ..Default::default()
    };
    hand(&mut g, 30);
    let before = g.data.bag.clone();
    click(&mut g, SPAWN, false);
    assert!(g.work.is_some());
    idle(&mut g, 30);
    assert!(g.work.is_none() && g.drops.is_empty());
    assert!(g.chip.as_ref().is_none_or(|c| c.hit < 3));
    assert_eq!(g.data.bag, before);
    assert_eq!(g.data.world.nodes[0].cooldown, 0.);
}

#[test]
fn craft_place_and_right_click_stations() {
    let mut g = scene();
    for offset in [-20., 20.] {
        resource(&mut g, 4, SPAWN + vec2(offset, 0.));
        g.update(
            &Controls {
                action: true,
                ..Default::default()
            },
            DT,
        );
    }
    craft(&mut g, 0, 52);
    assert_eq!(g.hand(), Some(52));
    assert!(g.data.world.built.is_empty());
    click(&mut g, SPAWN, true);
    assert_eq!(g.mode, None);
    click(&mut g, vec2(520., 0.), false);
    assert_eq!(g.hand(), Some(52));
    click(&mut g, SPAWN, false);
    assert_eq!(g.hand(), None);
    assert_eq!(g.data.world.built[0].id, 0);
    let hit = SPAWN - Vec2::Y * 36.;
    g.data.player = vec2(-170., 0.);
    click(&mut g, hit, true);
    assert_eq!(g.mode, None);
    g.data.player = SPAWN;
    click(&mut g, hit, true);
    assert_eq!(g.mode.take(), Some(Mode::Bench));
    assert!(items::add(&mut g.data.bag, 1, 5));
    assert!(items::add(&mut g.data.bag, 0, 2));
    craft(&mut g, 1, 59);
    click(&mut g, SPAWN, false);
    assert_eq!(g.hand(), Some(59)); // 与工作台重叠，不能扣物品。
    let furnace = SPAWN - Vec2::X * 90.;
    click(&mut g, furnace, false);
    click(&mut g, furnace, true);
    assert_eq!(g.mode, Some(Mode::Furnace(1)));
}

#[test]
fn mining_progression_uses_real_ores_bars_and_tools() {
    let mut g = scene();
    assert!(items::add(&mut g.data.bag, 5, 2));
    assert!(items::add(&mut g.data.bag, 6, 3));
    assert!(items::add(&mut g.data.bag, 0, 2));
    craft(&mut g, 1, 31);
    let mine = |g: &mut Game, kind, allowed| {
        g.data.world.nodes.clear();
        resource(g, kind, SPAWN);
        let before = count(&g.data.bag, kind);
        click(g, SPAWN, false);
        assert_eq!(g.work.is_some(), allowed, "矿种 {kind}");
        idle(g, 30);
        assert_eq!(count(&g.data.bag, kind) > before, allowed);
        assert_eq!(g.data.world.nodes[0].cooldown > 0., allowed);
    };
    mine(&mut g, 13, false);
    // 每次 5–10 份，三次保底满足下方 15 次熔炼。
    for _ in 0..3 {
        let before = count(&g.data.bag, 10);
        mine(&mut g, 10, true);
        assert!((5..=10).contains(&(count(&g.data.bag, 10) - before)));
    }
    let coal = count(&g.data.bag, 10);
    for kind in [11, 12, 12] {
        mine(&mut g, kind, true);
    }
    for _ in 0..6 {
        craft(&mut g, 2, 19);
    }
    craft(&mut g, 1, 35);
    g.update(
        &Controls {
            wheel: -1.,
            ..Default::default()
        },
        DT,
    );
    assert_eq!(g.hand(), Some(35));
    mine(&mut g, 13, true);
    mine(&mut g, 16, false);
    for _ in 0..3 {
        for id in [18, 20, 24] {
            craft(&mut g, 2, id);
        }
    }
    craft(&mut g, 1, 38);
    g.update(
        &Controls {
            hot: Some(2),
            ..Default::default()
        },
        DT,
    );
    assert_eq!(g.hand(), Some(38));
    mine(&mut g, 16, true);
    mine(&mut g, 17, true);
    assert_eq!(count(&g.data.bag, 10), coal - 15);
    g.data.gear[5] = Stack {
        id: 28,
        n: 1,
        ..Default::default()
    };
    for _ in 0..6 {
        let before = count(&g.data.bag, 10);
        mine(&mut g, 10, true);
        assert!((5..=10).contains(&(count(&g.data.bag, 10) - before)));
    }
}

#[test]
fn chests_are_independent_and_planted_tree_finishes_after_reload() {
    let mut g = scene();
    let second = SPAWN + vec2(100., 0.);
    for (i, p) in [SPAWN, second].into_iter().enumerate() {
        hand(&mut g, 60);
        click(&mut g, p, false);
        click(&mut g, p, true);
        assert_eq!(g.mode.take(), Some(Mode::Chest(i)));
        assert_eq!(g.data.world.built[i].chest.len(), 100);
    }
    let stack = Stack {
        id: 17,
        n: 23,
        ..Default::default()
    };
    g.data.world.built[0].chest[99] = stack;
    hand(&mut g, 8);
    click(&mut g, SPAWN, false);
    assert_eq!(g.hand(), Some(8));
    let tree = SPAWN - Vec2::X * 75.;
    click(&mut g, tree, false);
    assert_eq!(g.hand(), None);
    idle(&mut g, 200);
    let remaining = g.data.world.nodes[0].cooldown;
    assert!((99.9..100.1).contains(&remaining));
    let root = std::env::temp_dir();
    let dir = root.join(format!(
        "tide-v3-game-{}-{}",
        std::process::id(),
        save::new_id(&root)
    ));
    g.data.id = save::new_id(&dir);
    g.data.name = "青禾".into();
    save::store(&dir, &g.data).unwrap();
    let mut loaded = scene();
    loaded.data = save::load(&dir, g.data.id).unwrap();
    assert_eq!(dir.parent(), Some(root.as_path()));
    assert!(dir.join("青禾/island.json").is_file());
    std::fs::remove_dir_all(dir.join("青禾")).unwrap();
    std::fs::remove_dir(&dir).unwrap();
    assert_eq!(loaded.data.world.built[0].chest[99], stack);
    assert_eq!(loaded.data.world.built[1].chest[99], Stack::default());
    assert_eq!(loaded.data.world.nodes[0].cooldown, remaining);
    assert_eq!(loaded.data.world.nodes[0].kind, 9);
    idle(&mut loaded, 2010);
    assert_eq!(loaded.data.world.nodes[0].kind, 1);
    hand(&mut loaded, 30);
    click(&mut loaded, tree, false);
    idle(&mut loaded, 30);
    assert!((2..=4).contains(&count(&loaded.data.bag, 8)));
    assert!((5..=10).contains(&count(&loaded.data.bag, 5)));
    assert!(loaded.data.world.nodes.is_empty());
}

#[test]
fn coast_raft_fishing_and_harvest() {
    let mut g = scene();
    let south = Controls {
        axis: Vec2::Y,
        ..Default::default()
    };
    for _ in 0..60 {
        g.update(&south, DT);
    }
    assert!(
        g.data.player.y > SPAWN.y && crate::shore::land(&g.data.world, g.data.player, g.data.time)
    );
    let cast = Controls {
        pressed: true,
        pointer: g.origin() + g.data.player + Vec2::Y * 120.,
        ..Default::default()
    };
    g.update(&cast, DT);
    assert!(!g.line.active());
    hand(&mut g, 33);
    g.update(&cast, DT);
    assert!(g.line.active());
    idle(&mut g, 24);
    assert!(g.line.active());
    assert_eq!(count(&g.data.bag, 3), 0);
    assert!(items::add(&mut g.data.bag, 26, 1));
    for _ in 0..10 {
        g.update(&south, DT);
    }
    assert!(g.data.world.distance(g.data.player) > 0.);
    g.data.player = SPAWN;
    g.data
        .world
        .farmland
        .push(crate::settlement::snap(4, SPAWN));
    hand(&mut g, 4);
    click(&mut g, SPAWN, false);
    g.data.time += 46.;
    let harvest = Controls {
        action: true,
        ..Default::default()
    };
    g.update(&harvest, DT);
    g.update(&harvest, DT);
    assert!((2..=4).contains(&count(&g.data.bag, 4)));
}

#[test]
fn shared_world_private_inventory_and_survival_round_trip() {
    let root = std::env::temp_dir();
    let id = save::new_id(&root);
    let dir = root.join(format!("tide-heroes-{id}"));
    let mut d = save::Island {
        id,
        name: "小满".into(),
        ..Default::default()
    };
    d.world.nodes.clear();
    d.world.orchard.clear();
    assert!(d.world.place(8, SPAWN, 0.));
    d.world.built[0].chest[3] = Stack {
        id: 77,
        n: 1,
        ..Default::default()
    };
    d.bag[0] = Stack {
        id: 75,
        n: 5,
        ..Default::default()
    };
    d.stats.hp = 43.;
    assert!(d.add_hero("渔夫".into(), 2));
    assert_eq!(d.stats.hp, 100.);
    assert_eq!(count(&d.bag, 75), 0);
    assert_eq!(d.world.built[0].chest[3].id, 77);
    d.bag[1] = Stack {
        id: 64,
        n: 1,
        ..Default::default()
    };
    d.time = 40.;
    let rice = crate::settlement::snap(4, SPAWN + vec2(112., 0.));
    d.world.farmland.push(rice);
    assert!(d.world.place(13, rice, 40.));
    save::store(&dir, &d).unwrap();
    let mut loaded = save::load(&dir, id).unwrap();
    assert_eq!(save::list(&dir)[0].name, "小满");
    assert!(loaded.swap_hero(1));
    assert_eq!(loaded.name, "小满");
    assert_eq!(loaded.stats.hp, 43.);
    assert_eq!(count(&loaded.bag, 75), 5);
    assert_eq!(count(&loaded.bag, 64), 0);
    assert_eq!(loaded.time, 40.);
    assert!(loaded.swap_hero(1));
    assert_eq!(count(&loaded.bag, 64), 1);
    assert!(dir.join(d.slot_title()).join("island.json").is_file());
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn migrate_v3_once() {
    use std::fs;
    let root = std::env::temp_dir();
    let id = save::new_id(&root);
    let dir = root.join(format!("tide-import-{id}"));
    let old = dir.join("v3");
    let new = dir.join("v13");
    fs::create_dir_all(&old).unwrap();
    let mut value = serde_json::to_value(save::Island {
        id,
        name: "海岛".into(),
        ..Default::default()
    })
    .unwrap();
    value["version"] = 3.into();
    value["settings"].as_object_mut().unwrap().remove("keys");
    for k in [
        "stats", "angler", "water", "wild", "treasure", "title", "others",
    ] {
        value.as_object_mut().unwrap().remove(k);
    }
    let bytes = serde_json::to_vec(&value).unwrap();
    let file = old.join(format!("{id}.json"));
    fs::write(&file, &bytes).unwrap();
    save::import_old(&new, &old, 3).unwrap();
    let mut d = save::load(&new, id).unwrap();
    assert_eq!(d.version, 18);
    d.time = 555.;
    save::store(&new, &d).unwrap();
    save::import_old(&new, &old, 3).unwrap();
    assert_eq!(save::load(&new, id).unwrap().time, 555.);
    assert_eq!(fs::read(&file).unwrap(), bytes);
    for p in [
        file,
        new.join("海岛/island.json"),
        new.join("海岛/island.bak"),
        new.join("海岛/world.id"),
    ] {
        fs::remove_file(p).unwrap();
    }
    for p in [new.join("海岛"),old, new, dir] {
        fs::remove_dir(p).unwrap();
    }
}

#[test]
fn grass_to_rope_in_both_stations() {
    let mut g = scene();
    for i in 0..3 {
        resource(&mut g, 8, SPAWN + Vec2::X * i as f32);
    }
    for _ in 0..3 {
        g.update(
            &Controls {
                action: true,
                ..Default::default()
            },
            DT,
        );
    }
    assert_eq!(count(&g.data.bag, 7), 6);
    for m in [Mode::Bag, Mode::Bench] {
        let mut inv = crate::inventory::Inventory::default();
        inv.update(
            &mut g.data,
            m,
            &Controls {
                pressed: true,
                pointer: vec2(842., 154.),
                ..Default::default()
            },
        );
    }
    assert_eq!(count(&g.data.bag, 7), 0);
    assert_eq!(count(&g.data.bag, 25), 2);
}
#[test]
fn all_items_have_sources_and_uses() {
    let mut d = save::Island::default();
    for en in [true, false] {
        d.en = en;
        for id in 0..items::LIMIT {
            let (a, b) = crate::catalog::describe(
                Stack {
                    id,
                    n: 1,
                    ..Default::default()
                },
                &d,
            );
            assert!(a.contains(items::name(id, en)) && !b.is_empty(), "{id}");
        }
    }
    for station in 0..4 {
        assert!(
            items::recipes(station)
                .iter()
                .all(|r| !matches!(r.out,27..=29|238..=241|275..=278|360..=365))
        );
    }
}
#[test]
fn floor_cover_gate_and_light() {
    use crate::settlement::*;
    let mut g = scene();
    let p = vec2(80., 0.);
    resource(&mut g, 3, p);
    let w = &mut g.data.world;
    assert!(w.place(250, p, 0.));
    assert!(w.nodes.is_empty());
    assert!(w.place(261, p, 0.));
    assert!(blocked(w, p));
    assert!(toggle(&mut g.data, p));
    assert!(!blocked(&g.data.world, p));
    assert!(toggle(&mut g.data, p));
    let w = &mut g.data.world;
    assert!(!clear_path(w, p - Vec2::X * 50., p + Vec2::X * 50.));
    assert!(w.place(273, Vec2::ZERO, 0.));
    assert!(lit(w, Vec2::X * 1079.));
    assert!(!lit(w, Vec2::X * 1081.));
}
#[test]
fn rune_extraction_keeps_level_and_rejects_duplicates() {
    use crate::gear::*;
    let mut b = [Stack::default(); 4];
    b[0] = Stack {
        id: 240,
        n: 1,
        reforges: 0,
        roll: Roll {
            grade: 4,
            mods: [5, 10, 0],
        },
    };
    b[1] = Stack {
        id: 44,
        n: 1,
        reforges: 0,
        roll: Roll {
            grade: 2,
            mods: [1, 0, 0],
        },
    };
    assert!(forge(&mut b, 0, 0, None));
    assert_eq!(b[2].roll.mods[0], 5);
    assert!(!forge(&mut b, 1, 1, Some(2)));
    assert!(forge(&mut b, 0, 1, None));
    assert!(forge(&mut b, 1, 1, Some(3)));
    assert_eq!(b[1].roll.mods, [1, 10, 0]);
    assert!(!forge(&mut b, 1, 2, Some(2)));
    assert!(b.into_iter().all(valid));
}
#[test]
fn beach_recedes_and_returns_without_duplicate_loot() {
    let mut g = scene();
    crate::shore::tick(&mut g.data);
    let a = serde_json::to_string(&g.data.strand).unwrap();
    assert!(a.len() > 150);
    let coast = (0..550)
        .map(|x| Vec2::X * x as f32)
        .find(|&p| g.data.world.distance(p) > 18.)
        .unwrap();
    assert!(crate::shore::land(&g.data.world, coast, 0.));
    assert!(!crate::shore::land(&g.data.world, coast, 60.));
    g.data.player = coast;
    g.data.time = 60.;
    crate::shore::tick(&mut g.data);
    assert!(g.data.world.walkable(g.data.player));
    assert_eq!(a, serde_json::to_string(&g.data.strand).unwrap());
}

#[test]
fn original_map_to_workbench_rope_and_raft() {
    // 不发放材料，直接使用新世界的天然采集点。跳过往返跑图时间。
    let mut g = Game::default();
    g.data.wild = crate::wild::Wild::quiet();
    let targets: Vec<Vec2> = g
        .data
        .world
        .nodes
        .iter()
        .filter(|n| n.p.length() < 500. && matches!(n.kind, 4 | 7 | 8))
        .map(|n| n.p)
        .collect();
    for p in targets {
        g.data.player = p;
        g.update(
            &Controls {
                action: true,
                ..Default::default()
            },
            DT,
        );
    }
    assert!(count(&g.data.bag, 7) >= 3);
    craft(&mut g, 0, 25);
    craft(&mut g, 0, 52);
    craft(&mut g, 1, 30);
    let tree = g.data.world.nodes.iter().find(|n| n.kind == 0).unwrap().p;
    g.data.player = tree;
    g.data.selected = g.data.bag[56..].iter().position(|s| s.id == 30).unwrap();
    click(&mut g, tree, false);
    idle(&mut g, 30);
    craft(&mut g, 1, 26);
    assert_eq!(count(&g.data.bag, 26), 1);
}
#[test]
fn gate_recovery_does_not_move_open_chest() {
    let mut g = scene();
    let wall = vec2(100., 0.);
    g.data.player = SPAWN;
    assert!(g.data.world.place(261, wall, 0.));
    assert!(g.data.world.place(8, SPAWN, 0.));
    hand(&mut g, 32);
    click(&mut g, wall, true);
    assert_eq!(count(&g.data.bag, 261), 1);
    assert_eq!(g.data.world.built[1].id, 8);
    assert!(g.data.world.place(259, wall, 0.));
    assert_eq!(g.data.world.built.len(), 2);
}

#[test]
#[ignore = "加速模拟一个百日存档，每天序列化一次"]
fn hundred_day_soak() {
    let mut g = Game::default();
    g.data.id = 7;
    g.data.name = "Long".into();
    for _ in 0..100 {
        for _ in 0..4800 {
            g.update(&Controls::default(), DT);
        }
        g.data = serde_json::from_slice(&serde_json::to_vec(&g.data).unwrap()).unwrap();
        assert!(save::valid(&g.data));
    }
    println!("100 days: t={}", g.data.time);
    assert!((g.data.time - 24000.).abs() < 0.1);
}

#[test]
fn return_to_saves_commits_only_on_request() {
    use crate::pause::{Action, Pause, Screen};
    use std::fs;
    let root = std::env::temp_dir();
    let id = save::new_id(&root);
    let dir = root.join(format!("tide-save-choice-{id}"));
    let mut g = Game::default();
    g.data.id = id;
    g.data.name = "航海家".into();
    assert!(crate::persist(&mut g, &dir, false));
    let mut hub = Pause::default();
    hub.screen = Screen::Menu;
    let click = |y| Controls {
        pressed: true,
        pointer: vec2(630., y),
        ..Default::default()
    };
    g.data.coins = 7;
    for (y, expected) in [(422., false), (356., true)] {
        hub.screen = Screen::Menu;
        assert_eq!(hub.update(&click(488.), false), Action::Stay);
        let Action::Return(save_first) = hub.update(&click(y), false) else {
            panic!()
        };
        assert_eq!(save_first, expected);
        if save_first {
            assert!(crate::persist(&mut g, &dir, false));
        }
        assert_eq!(
            save::load(&dir, id).unwrap().coins,
            if expected { 7 } else { 0 }
        );
    }
    hub.screen = Screen::Menu;
    g.data.coins = 25;
    assert_eq!(hub.update(&click(554.), false), Action::Quit);
    assert!(crate::persist(&mut g, &dir, false));
    assert_eq!(save::load(&dir, id).unwrap().coins, 25);
    save::delete(&dir, id).unwrap();
    fs::remove_file(dir.join(".deleted").join(id.to_string())).unwrap();
    fs::remove_dir(dir.join(".deleted")).unwrap();
    fs::remove_dir(dir).unwrap();
}
