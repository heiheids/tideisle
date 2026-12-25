use super::*;

fn drop_at(p: Vec2, id: usize) -> loot::Drop {
    loot::Drop::new(
        p,
        items::Stack {
            id,
            n: 1,
            ..Default::default()
        },
        0.,
    )
}

fn finish(g: &mut Game) {
    for _ in 0..160 {
        let Some(p) = g.walk_next() else { return };
        let v = (p - g.data.player).clamp_length_max(4.);
        for step in [vec2(v.x, 0.), vec2(0., v.y)] {
            let next = g.data.player + step;
            assert!(!settlement::blocked(&g.data.world, next));
            assert!(shore::land(&g.data.world, next, g.data.time));
            g.data.player = next;
        }
    }
    panic!("自动寻路未停止");
}

#[test]
fn released_click_keeps_walking_and_keyboard_cancels_it() {
    use crate::input::Controls;
    let mut g = Game::default();
    g.data.world.nodes.clear();
    g.data.world.orchard.clear();
    g.data.wild = crate::wild::Wild::quiet();
    g.data.settings.follow = false;
    let goal = g.data.player + Vec2::X * 155.;
    let click = Controls {
        right: true,
        right_held: true,
        pointer: g.origin() + goal,
        ..Default::default()
    };
    g.update(&click, 0.05);
    let after_click = g.data.player;
    g.update(&Controls::default(), 0.05);
    assert!(g.data.player.x > after_click.x);
    g.update(
        &Controls {
            axis: Vec2::Y,
            ..Default::default()
        },
        0.05,
    );
    let manual = g.data.player;
    g.update(&Controls::default(), 0.05);
    assert_eq!(g.data.player, manual);
    assert!(g.walk.target.is_none());
    g.data.loot.push(drop_at(goal, 6));
    g.update(
        &Controls {
            pointer: g.origin() + goal,
            ..click
        },
        0.05,
    );
    for _ in 0..32 {
        g.update(&Controls::default(), 0.05);
    }
    assert_eq!(items::count(&g.data.bag, 6), 1);
    assert!(g.data.loot.is_empty() && !g.moving);
}

#[test]
fn plan_walks_around_a_wall_and_stops_at_clicked_ground() {
    let mut g = Game::default();
    g.data.world.nodes.clear();
    let start = g.data.player;
    let goal = start + Vec2::X * 132.;
    g.data.world.built.push(crate::craft::Site {
        p: start + Vec2::X * 64.,
        id: 256,
        since: 0.,
        vertical: false,
        chest: vec![],
    });
    for mode in [crate::rules::Mode::Survival, crate::rules::Mode::Creative] {
        g.data.rules = mode;
        g.data.player = start;
        g.walk_to(goal);
        finish(&mut g);
        assert!(g.data.player.distance(goal) <= 1.);
        assert!(g.walk.target.is_none());
    }
}

#[test]
fn left_click_walks_to_loot_but_does_not_steal_mining() {
    use crate::input::Controls;
    let mut g = Game::default();
    g.data.world.nodes.clear();
    g.data.wild = crate::wild::Wild::quiet();
    g.data.bag.fill(items::Stack::default());
    let p = g.data.player + Vec2::X * 125.;
    let click = Controls {
        pressed: true,
        pointer: g.origin() + p,
        ..Default::default()
    };
    g.data.loot.push(drop_at(p, 5));
    g.update(&click, 0.01);
    assert_eq!(items::count(&g.data.bag, 5), 0);
    finish(&mut g);
    assert_eq!(items::count(&g.data.bag, 5), 1);
    assert!(g.data.loot.is_empty());
    let q = g.data.player + Vec2::X * 48.;
    g.data.world.nodes.push(world::Node {
        p: q,
        kind: 3,
        cooldown: 0.,
    });
    g.data.bag[56] = items::Stack {
        id: 31,
        n: 1,
        ..Default::default()
    };
    g.data.loot.push(drop_at(q, 6));
    g.update(
        &Controls {
            pointer: g.origin() + q,
            ..click
        },
        0.01,
    );
    assert!(g.work.is_some() && g.walk.target.is_none());
    assert_eq!(g.data.loot.len(), 1);
}

#[test]
fn left_click_collects_a_twig_but_does_not_walk_to_bare_ground() {
    let mut g = Game::default();
    g.data.wild = crate::wild::Wild::quiet();
    g.data.bag.fill(items::Stack::default());
    let start = g.data.player;
    let p = start + Vec2::X * 36.;
    g.data.world.nodes = vec![world::Node {
        p,
        kind: 4,
        cooldown: 0.,
    }];
    for goal in [p - vec2(0., 14.), start + vec2(120., 0.)] {
        g.update(
            &crate::input::Controls {
                pointer: g.origin() + goal,
                pressed: true,
                ..Default::default()
            },
            0.01,
        );
        assert!(g.walk.target.is_none());
        assert_eq!(g.data.player, start);
        assert_eq!(items::count(&g.data.bag, 5), 2);
    }
}

#[test]
fn clicked_drop_survives_index_change_and_does_not_take_neighbour() {
    let mut g = Game::default();
    let p = g.data.player + Vec2::X * 148.;
    let other = drop_at(p, 5);
    let clicked = drop_at(p, 6);
    g.data.loot = vec![drop_at(g.data.player, 7), other, clicked];
    assert!(g.walk_loot(p + vec2(48., -16.)));
    g.data.loot.swap_remove(0);
    finish(&mut g);
    assert_eq!(g.data.loot, vec![other]);
    assert_eq!(items::count(&g.data.bag, 6), 1);
    assert!(g.dirty);
}

#[test]
fn expiry_and_full_inventory_never_redirect_pickup() {
    let mut g = Game::default();
    let p = g.data.player + Vec2::X * 148.;
    g.data.loot.push(drop_at(p, 5));
    assert!(g.walk_loot(p));
    g.data.time = 601.;
    assert!(g.walk_next().is_none());
    assert!(g.walk.target.is_none());
    g.data.time = 0.;
    g.data.bag.fill(items::Stack {
        id: 222,
        n: 1,
        ..Default::default()
    });
    g.data.player = p;
    assert!(g.walk_loot(p));
    assert_eq!(g.data.loot.len(), 1);
    assert_eq!(items::count(&g.data.bag, 5), 0);
    assert!(g.walk.target.is_none());
}

#[test]
fn ground_material_targets_exact_node_even_when_someone_else_collects_it() {
    let mut g = Game::default();
    let p = g.data.player + Vec2::X * 122.;
    g.data.world.nodes = vec![
        world::Node {
            p: p - Vec2::X * 38.,
            kind: 4,
            cooldown: 0.,
        },
        world::Node {
            p,
            kind: 8,
            cooldown: 0.,
        },
    ];
    g.walk_to(p);
    g.data.world.nodes[1].cooldown = 1.;
    assert!(g.walk_next().is_none());
    g.data.world.nodes[1].cooldown = 0.;
    g.walk_to(p);
    finish(&mut g);
    assert_eq!(items::count(&g.data.bag, 7), 2);
    assert_eq!(g.data.world.nodes[0].cooldown, 0.);
    assert!(g.data.world.nodes[1].cooldown > 0.);
}
