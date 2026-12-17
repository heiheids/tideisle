//! 末席施法也必须出现在首席收到的同一帧里；不发送完整角色档案。
use super::*;
#[test]
fn creative_guest_steps_at_high_tide_and_defeats_coastal_boss() {
    let (mut r, mut g) = host();
    g.data.rules = crate::rules::Mode::Creative;
    let mut c = connect(&mut r, &mut g, "Walker");
    let (sea, target) = crate::wild::creative::coast(&mut g.data);
    let guest = &mut g.data.others[0];
    guest.player = sea;
    guest.selected = 0;
    guest.bag[56] = items::Stack {
        id: 222,
        n: 1,
        ..Default::default()
    };
    assert_eq!(items::count(&guest.bag, 26), 0);
    c.send(&Input {
        keys: Controls {
            pressed: true,
            axis: Vec2::X,
            pointer: target - sea.round() + Vec2::new(640., 375.),
            ..Default::default()
        },
        ..Default::default()
    })
    .unwrap();
    for _ in 0..8 {
        r.begin(&mut g);
        g.update(&Controls::default(), 0.05);
        r.step(&mut g, 0.05);
        let (v, _, party, seat) = rewards::receive(&mut c);
        if v.data.record.kills == 0 {
            continue;
        }
        assert!(v.data.rules.creative());
        assert_eq!(v.data.record.kills, 1);
        assert!(v.data.loot.len() >= 2);
        assert_eq!(v.data.player, party[seat].pos);
        assert!(v.data.player.x > sea.x + 20.);
        assert_eq!(g.data.others[0].player, v.data.player);
        assert_eq!(g.data.record.kills, 0);
        assert!(save::valid(&g.data));
        return;
    }
    panic!("访客未在海上击败首领");
}
#[test]
fn guest_heavy_miss_is_visible_without_a_target() {
    let (mut r, mut g) = host();
    g.data.wild = crate::wild::Wild::quiet();
    let mut c = connect(&mut r, &mut g, "Archer");
    let guest = &mut g.data.others[0];
    guest.selected = 0;
    guest.bag[56] = items::Stack {
        id: 225,
        n: 1,
        ..Default::default()
    };
    c.send(&Input {
        keys: Controls {
            heavy: true,
            pointer: Vec2::new(280., 353.),
            ..Default::default()
        },
        ..Default::default()
    })
    .unwrap();
    for _ in 0..8 {
        r.begin(&mut g);
        g.update(&Controls::default(), 0.05);
        r.step(&mut g, 0.05);
        let (v, _, _, seat) = rewards::receive(&mut c);
        if let Some(s) = v.data.wild.swings.first() {
            assert!(s.heavy && s.seat == seat && s.dir.x < -0.99 && s.style == 3);
            assert_eq!(g.data.wild.swings.len(), 1);
            return;
        }
    }
    panic!("未收到访客的远程重击");
}
#[test]
fn eight_seats_share_tide_phase_not_cooldowns() {
    let (mut r, mut g) = host();
    g.data.world.built.clear();
    let mut clients: Vec<_> = (1..8)
        .map(|i| connect(&mut r, &mut g, &format!("Runner{i}")))
        .collect();
    let caster = &mut g.data.others[6];
    caster.selected = 0;
    caster.bag[56] = items::Stack {
        id: 222,
        n: 1,
        reforges: 0,
        roll: crate::gear::Roll {
            grade: 4,
            mods: [35, 40, 45],
        },
    };
    let origin = caster.player;
    for (i, c) in clients.iter_mut().enumerate() {
        c.send(&Input {
            keys: Controls {
                axis: Vec2::X,
                tide: i % 2 == 0,
                pulse: i == 6,
                ..Default::default()
            },
            ..Default::default()
        })
        .unwrap();
    }
    for frame in 0..28 {
        r.begin(&mut g);
        g.update(
            &Controls {
                tide: frame == 4,
                pulse: frame == 4,
                ..Default::default()
            },
            0.05,
        );
        r.step(&mut g, 0.05);
        for (i, c) in clients.iter_mut().enumerate() {
            let (v, _, party, seat) = rewards::receive(c);
            assert_eq!(seat, i + 1);
            assert!(v.data.others.is_empty());
            assert_eq!(party.len(), 8);
            assert_eq!(party[7].weapon, Some(222));
            assert!(party[1..7].iter().all(|a| a.weapon.is_none()));
            // 在实际解码的世界中检查瞬时事件，不能把跟随角色的光环误作定点爆发。
            let world = serde_json::to_value(&v.data.wild).unwrap();
            if frame == 2 || frame == 5 {
                let waves = world["pulses"].as_array().unwrap();
                assert_eq!(waves.len(), if frame == 2 { 1 } else { 2 });
                assert_eq!(waves[0]["e"], serde_json::json!([5, 5, 5]));
                assert_eq!(waves[0]["at"], serde_json::json!(origin));
                assert_ne!(party[7].pos, origin);
                assert_eq!(v.data.stats.pulse > 0., i == 6);
            }
            if frame >= 14 {
                assert!(world.get("pulses").is_none());
            }
            assert_eq!(party[seat].pos, v.data.player);
            assert_eq!(party[seat].tide_phase, v.data.stats.tide_phase());
            assert_eq!(party[0].tide_phase, g.data.stats.tide_phase());
            for (m, h) in party[1..].iter().zip(&g.data.others) {
                assert_eq!(m.pos, h.player);
                assert_eq!(m.tide_phase, h.stats.tide_phase());
            }
            if frame == 2 {
                assert!(party[7].moving && party[7].pos.x > SPAWN.x);
                assert!(party[7].tide_phase.is_some());
                assert!(party[0].tide_phase.is_none());
                assert!(party[7].pos.x > party[6].pos.x);
            }
            if frame == 27 {
                assert!(party[0].tide_phase.is_some());
                assert!(party[7].tide_phase.is_none());
                if i % 2 == 0 {
                    assert!((6.6..6.8).contains(&v.data.stats.tide));
                } else {
                    assert_eq!(v.data.stats.tide, 0.);
                }
            }
        }
    }
}
