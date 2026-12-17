//! 从快捷栏走完整输入链：不要手工塞入 Site，物品 57 实际放下的是建筑 5。
use super::*;

fn click(g: &mut Game, at: Vec2, alt: bool, right: bool) {
    g.update(
        &Controls {
            pointer: at + g.origin(),
            alt,
            right,
            right_held: right,
            pressed: !right,
            ..Default::default()
        },
        0.016,
    );
}

#[test]
fn built_fence_line_blocks_real_steps_until_gate_opens() {
    for mode in [Mode::Creative, Mode::Survival] {
        for vertical in [false, true] {
            let mut g = Game::default();
            g.data.wild = crate::wild::Wild::quiet();
            g.data.rules = mode;
            g.data.settings.snap = false;
            g.data.world.nodes.clear();
            let (axis, along) = if vertical {
                (Vec2::X, Vec2::Y)
            } else {
                (Vec2::Y, Vec2::X)
            };
            let mid = g.data.player + axis * 64.5;
            hand(&mut g, 57);
            if vertical {
                click(&mut g, mid, true, false);
            }
            for (i, item) in [57, 261, 57].into_iter().enumerate() {
                hand(&mut g, item);
                let q = mid + along * ((i as f32 - 1.) * 40.);
                let aim = if i == 0 {
                    q
                } else {
                    q + along * 11. + axis * 7.
                };
                click(&mut g, aim, true, true);
                assert_eq!(g.data.world.built.len(), i + 1, "{mode:?} at {aim:?}");
                let s = &g.data.world.built[i];
                assert_eq!(
                    (s.id, s.p, s.vertical),
                    (if i == 1 { 261 } else { 5 }, q, vertical)
                );
                assert!(settlement::solid(s));
            }
            let walk = |g: &mut Game| {
                for _ in 0..65 {
                    g.update(
                        &Controls {
                            axis,
                            ..Default::default()
                        },
                        1. / 60.,
                    );
                }
            };
            for offset in [-40., -20., 20., 40., 0.] {
                g.data.player = mid - axis * 60. + along * offset;
                walk(&mut g);
                let depth = (mid - g.data.player).dot(axis);
                assert!((23.0..30.).contains(&depth), "{offset}, {depth}");
            }
            click(&mut g, mid, false, true);
            assert!(!settlement::solid(&g.data.world.built[1]));
            walk(&mut g);
            assert!((g.data.player - mid).dot(axis) > 25.);
            g.data.player = mid + axis * 45.;
            click(&mut g, mid, true, false);
            let door = &g.data.world.built[1];
            assert_eq!(door.vertical, !vertical);
            assert!(!settlement::solid(door));
            click(&mut g, mid, false, true);
            assert!(settlement::blocked(&g.data.world, mid));
        }
    }
}

#[test]
fn local_chain_wins_over_grid_and_keeps_gate_clear_for_guest() {
    let mut g = Game::default();
    g.data.rules = Mode::Creative;
    let mid = g.data.player + vec2(96.25, -14.5);
    hand(&mut g, 263);
    click(&mut g, mid, true, true);
    for dir in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
        for grid in [false, true] {
            let raw = mid + dir * 54. + dir.perp() * 14.;
            let q = settlement::join(&g.data.world, raw, grid);
            assert_eq!(q, mid + dir * 40.);
            assert!(g.data.world.free_site(259, q));
        }
    }
    click(&mut g, mid, false, true);
    g.data.others.push(crate::save::Hero {
        player: mid,
        ..Default::default()
    });
    click(&mut g, mid, false, true);
    assert!(!settlement::blocked(&g.data.world, mid));
    g.data.others[0].player += Vec2::Y * 45.;
    click(&mut g, mid, false, true);
    assert!(settlement::blocked(&g.data.world, mid));
}

#[test]
fn corner_snaps_in_both_orders_and_stops_diagonal_steps() {
    for axis in [Vec2::X, Vec2::Y] {
        let mut g = Game::default();
        g.data.rules = Mode::Creative;
        let p = g.data.player + vec2(90.25, 64.5);
        for (offset, vertical) in [
            (axis * 40., axis == Vec2::Y),
            (Vec2::ZERO, axis == Vec2::Y),
            (axis.perp().abs() * 40., axis == Vec2::X),
        ] {
            hand(&mut g, 259);
            g.data.barrier_vertical = vertical;
            click(&mut g, p + offset, true, true);
        }
        let mut c = settlement::Corners::default();
        assert_eq!(g.data.world.built.len(), 3);
        for s in &g.data.world.built {
            c.add(s.p, s.vertical);
        }
        assert_eq!(c.row(259, p, axis == Vec2::Y), 12);
        assert!(!settlement::can_move(
            &g.data.world,
            p + Vec2::splat(50.),
            p - Vec2::splat(50.)
        ));
    }
}

#[test]
fn rotation_roundtrip_and_old_save_default() {
    let mut g = Game::default();
    g.data.rules = Mode::Creative;
    let q = g.data.player + Vec2::X * 95.;
    for item in [57, 256, 257, 258, 259, 260, 261, 262, 263] {
        g.data.world.built.clear();
        hand(&mut g, item);
        g.data.barrier_vertical = true;
        click(&mut g, q, true, true);
        let site = &g.data.world.built[0];
        let mut json = serde_json::to_value(site).unwrap();
        assert_eq!(json["vertical"], true);
        json.as_object_mut().unwrap().remove("vertical");
        assert!(
            !serde_json::from_value::<craft::Site>(json)
                .unwrap()
                .vertical
        );
        click(&mut g, q, true, false);
        assert!(!g.data.barrier_vertical && !g.data.world.built[0].vertical);
    }
}
