//! 两位客人同时点选同一条限量竿，房主必须只扣一份款且只下发一件商品。
use super::*;
#[test]
fn shared_special_is_atomic() {
    let (mut room, mut g) = host();
    let mut clients = [
        connect(&mut room, &mut g, "Ivy"),
        connect(&mut room, &mut g, "Ren"),
    ];
    crate::village::preview(&mut g, 234);
    let mode = g.mode.take().unwrap();
    let crate::inventory::Mode::Trade(i, n) = mode else {
        panic!()
    };
    let cost = crate::village::offer(&g.data, i, n, 3).unwrap().1;
    for h in &mut g.data.others {
        h.player = g.data.player;
        h.coins = 800;
    }
    for (peer, c) in room.peers.iter_mut().zip(&mut clients) {
        peer.actor.mode = Some(mode);
        c.send(&Input {
            keys: Controls {
                pressed: true,
                shift: true,
                pointer: crate::village::row(n, 3).center(),
                ..Default::default()
            },
            mode: Some(mode),
            paused: false,
            ..Default::default()
        })
        .unwrap();
    }
    for _ in 0..4 {
        turn(&mut room, &mut g);
        for c in &mut clients {
            let (v, _, _, _) = rewards::receive(c);
            assert!(v.data.others.is_empty());
            assert!(save::valid(&v.data));
        }
    }
    assert_eq!(
        g.data.others.iter().map(|h| h.coins).sum::<u32>(),
        1600 - cost
    );
    assert_eq!(
        g.data
            .others
            .iter()
            .map(|h| items::count(&h.bag, 284))
            .sum::<u32>(),
        1
    );
    assert_eq!(g.data.coins, 568);
}

#[test]
fn shift_trade_changes_only_the_guest_once() {
    let (mut room, mut g) = host();
    let mut client = connect(&mut room, &mut g, "Ivy");
    crate::village::preview(&mut g, 234);
    let mode = g.mode.take().unwrap();
    let crate::inventory::Mode::Trade(i, n) = mode else {
        panic!()
    };
    let (id, price) = crate::village::offer(&g.data, i, n, 4).unwrap();
    let guest = &mut g.data.others[0];
    guest.player = g.data.player;
    guest.coins = 0;
    assert!(items::add(&mut guest.bag, id, items::STACK_LIMIT + 37));
    room.peers[0].actor.mode = Some(mode);
    client
        .send(&Input {
            keys: Controls {
                pressed: true,
                shift: true,
                pointer: crate::village::row(n, 4).center(),
                ..Default::default()
            },
            mode: Some(mode),
            paused: false,
            ..Default::default()
        })
        .unwrap();
    for _ in 0..4 {
        turn(&mut room, &mut g);
        let (v, _, _, _) = rewards::receive(&mut client);
        assert!(save::valid(&v.data));
    }
    let guest = &g.data.others[0];
    assert_eq!(guest.coins, items::STACK_LIMIT * price);
    assert_eq!(items::count(&guest.bag, id), 37);
    assert_eq!(g.data.coins, 568);
}

#[test]
fn guest_chef_purchase_is_private_and_replicated() {
    let (mut room, mut g) = host();
    let mut client = connect(&mut room, &mut g, "Ivy");
    crate::village::preview(&mut g, 380);
    let mode = g.mode.take().unwrap();
    let crate::inventory::Mode::Trade(i, n) = mode else {
        panic!()
    };
    let (id, cost) = crate::village::offer(&g.data, i, n, 1).unwrap();
    let guest = &mut g.data.others[0];
    guest.player = g.data.player;
    guest.coins = 800;
    room.peers[0].actor.mode = Some(mode);
    client
        .send(&Input {
            keys: Controls {
                pressed: true,
                shift: true,
                pointer: crate::village::row(n, 1).center(),
                ..Default::default()
            },
            mode: Some(mode),
            paused: false,
            ..Default::default()
        })
        .unwrap();
    let mut received = false;
    for _ in 0..4 {
        turn(&mut room, &mut g);
        let (v, _, _, _) = rewards::receive(&mut client);
        assert!(save::valid(&v.data));
        received |= crate::village::learned(&v.data, id);
    }
    assert!(received);
    assert!(!crate::village::learned(&g.data, id));
    assert_eq!(g.data.coins, 568);
    assert_eq!(g.data.others[0].coins, 800 - cost);
    assert_eq!(items::count(&g.data.others[0].bag, id), 0);
}

#[test]
fn guests_share_one_stove_clock_and_cannot_collect_twice() {
    use crate::{inventory::Mode, kitchen};
    use macroquad::prelude::vec2;
    let (mut r, mut g) = host();
    let mut clients = [
        connect(&mut r, &mut g, "Cook"),
        connect(&mut r, &mut g, "Baker"),
    ];
    let p = SPAWN + vec2(72., 0.);
    g.data.world.fires.clear();
    let dish = kitchen::fixture(&mut g.data, p);
    kitchen::tick(&mut g.data, crate::food::seconds(dish) - 0.125);
    for peer in &mut r.peers {
        peer.actor.mode = Some(Mode::Kitchen(0));
        peer.actor.station_at = Some(p);
    }
    for i in 0..3 {
        turn(&mut r, &mut g);
        for c in &mut clients {
            let (a, _, _, _) = rewards::receive(c);
            assert_eq!(a.mode, Some(Mode::Kitchen(0)));
            assert_eq!(
                kitchen::display(&a.data, p),
                (i < 2, (i == 2).then_some(dish))
            );
        }
    }
    for c in &mut clients {
        c.send(&Input {
            keys: Controls {
                pressed: true,
                pointer: vec2(930., 600.),
                ..Default::default()
            },
            mode: Some(Mode::Kitchen(0)),
            paused: false,
            ..Default::default()
        })
        .unwrap();
    }
    for _ in 0..4 {
        turn(&mut r, &mut g);
        for c in &mut clients {
            rewards::receive(c);
        }
    }
    assert_eq!(
        g.data
            .others
            .iter()
            .map(|h| items::count(&h.bag, dish))
            .sum::<u32>(),
        1
    );
    assert!(!kitchen::busy(&g.data, p));
    // 拆除第一座炉子后相邻炉子被换到索引 0，旧面板必须关闭。
    let q = SPAWN - vec2(70., 0.);
    kitchen::fixture(&mut g.data, q);
    g.data.world.fires.swap_remove(0);
    turn(&mut r, &mut g);
    for c in &mut clients {
        assert!(rewards::receive(c).0.mode.is_none());
    }
    assert!(kitchen::busy(&g.data, q));
}
