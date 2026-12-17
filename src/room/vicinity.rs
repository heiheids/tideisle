//! 只裁剪访客快照，不裁剪权威模拟。只裁剪访客快照，不裁剪权威模拟。海图不再自动标矿，资源与植被只需发送附近数据。
use super::Game;
pub(super) fn with_view<T>(g: &mut Game, send: impl FnOnce(&Game) -> T) -> T {
    let player = g.data.player;
    let near = |p: macroquad::prelude::Vec2| p.distance_squared(player) <= 2600. * 2600.;
    let w = &mut g.data.world;
    let nodes = std::mem::take(&mut w.nodes);
    let trees = std::mem::take(&mut w.orchard);
    let shakes = std::mem::take(&mut w.shakes);
    w.nodes.extend(nodes.iter().copied().filter(|n| near(n.p)));
    w.orchard
        .extend(trees.iter().copied().filter(|t| near(t.p)));
    w.shakes
        .extend(shakes.iter().copied().filter(|s| near(s.p)));
    // 不删除设备，面板仍按房主下标寻址。远处集装箱只发送空格布局，避免大仓库撑大每帧快照。
    let mut distant = Vec::new();
    for (i, u) in w.factory.units.iter_mut().enumerate() {
        if u.id == crate::industry::catalog::CONTAINER
            && !near(u.p)
            && g.mode != Some(crate::inventory::Mode::Machine(i))
        {
            distant.push((
                i,
                std::mem::replace(&mut u.input, vec![Default::default(); 200]),
            ));
        }
    }
    let restore = g.data.wild.limit_raids(player);
    let result = send(g);
    restore(&mut g.data.wild);
    let w = &mut g.data.world;
    for (i, bag) in distant {
        w.factory.units[i].input = bag;
    }
    w.nodes = nodes;
    w.orchard = trees;
    w.shakes = shakes;
    result
}
#[test]
fn three_raids_share_world_but_not_guest_bandwidth() {
    use crate::{dungeon::Theme, ruins, wild};
    let mut g = Game::default();
    g.data.id = 785;
    g.data.name = "访客".into();
    let home = g.data.player;
    for theme in [Theme::Hive, Theme::Necropolis, Theme::Palace] {
        let w = &g.data.world;
        g.data.player = w
            .isles
            .iter()
            .filter(|i| Theme::of(i) == Some(theme))
            .find_map(|i| ruins::enter(w, i.p, i.p))
            .unwrap();
        wild::visit(&mut g.data);
    }
    let full = serde_json::to_vec(&g.data.wild).unwrap();
    let count = |bytes: &[u8]| {
        serde_json::from_slice::<serde_json::Value>(bytes).unwrap()["animals"]
            .as_array()
            .unwrap()
            .len()
    };
    assert_eq!(count(&full), 2880);
    for (player, expected) in [(g.data.player, 960), (home, 0)] {
        g.data.player = player;
        with_view(&mut g, |view| {
            assert!(crate::save::valid(&view.data));
            assert_eq!(
                count(&serde_json::to_vec(&view.data.wild).unwrap()),
                expected
            );
            let raw = serde_json::to_vec(view).unwrap();
            let compressed = miniz_oxide::deflate::compress_to_vec(&raw, 1);
            eprintln!(
                "guest: {expected} mobs, {} bytes, compressed {}",
                raw.len(),
                compressed.len()
            );
            assert!(raw.len() < crate::wire::MAX_FRAME && compressed.len() < 128 * 1024);
        });
        assert_eq!(full, serde_json::to_vec(&g.data.wild).unwrap());
    }
}

#[test]
fn distant_container_keeps_index_and_authoritative_contents() {
    use crate::industry::{Unit, catalog::CONTAINER};
    let mut g = Game::default();
    let mut c = Unit::new(CONTAINER, macroquad::prelude::vec2(8020., 20.));
    assert!(crate::items::add(&mut c.input, 1, 20000));
    g.data.world.factory.units.push(c);
    let read = |v: &Game| crate::items::count(&v.data.world.factory.units[0].input, 1);
    assert_eq!(with_view(&mut g, read), 0);
    assert_eq!(read(&g), 20000);
    g.data.player = g.data.world.factory.units[0].p;
    assert_eq!(with_view(&mut g, read), 20000);
}
#[test]
fn offshore_snapshot_budget_and_restore() {
    let mut g = Game::default();
    g.data.id = 763;
    g.data.name = "访客".into();
    g.data.player = g.data.world.orchard.last().unwrap().p;
    let all = serde_json::to_vec(&g).unwrap();
    let timer = std::time::Instant::now();
    let (raw, zipped) = with_view(&mut g, |view| {
        assert!(view.data.world.fruit_tree(view.data.player).is_some());
        assert!(crate::save::valid(&view.data));
        let raw = serde_json::to_vec(view).unwrap();
        let zipped = miniz_oxide::deflate::compress_to_vec(&raw, 1);
        (raw.len(), zipped.len())
    });
    eprintln!(
        "400 islands: full={} bytes, guest={}, compressed={}, elapsed={:?}",
        all.len(),
        raw,
        zipped,
        timer.elapsed()
    );
    assert!(raw < all.len() && raw < crate::wire::MAX_FRAME && zipped < 128 * 1024);
    assert_eq!(all, serde_json::to_vec(&g).unwrap());
}

#[test]
fn distant_orchard_survives_twelve_dawns_and_mid_rest_reloads() {
    use crate::{input::Controls, rest, save, world::Shake};
    let tmp = std::env::temp_dir();
    let dir = tmp.join(format!("tide-offshore-rest-{}", save::new_id(&tmp)));
    std::fs::create_dir(&dir).unwrap();
    let mut g = Game::default();
    let d = &mut g.data;
    d.id = 763;
    d.name = "远航".into();
    d.time = 0.;
    d.world.built = vec![crate::craft::Site {
        id: 1,
        p: d.player,
        since: 0.,
        vertical: false,
        chest: vec![],
    }];
    let home = d.player;
    let far = d.world.orchard.last_mut().unwrap();
    far.left = 720.;
    let root = far.p;
    assert!(root.distance(home) > 5200.);
    d.world.shakes.push(Shake {
        p: root,
        count: 1,
        at: 0.,
    });
    let confirm = Controls {
        pressed: true,
        pointer: macroquad::prelude::vec2(700., 460.),
        ..Default::default()
    };
    let roots = d.world.orchard.len();
    for day in 0..12 {
        assert!(rest::input(&mut g.data, 0, &confirm));
        assert!(rest::active(&g.data));
        // 轮流在跳时前和跳时后保存，既不能丢掉一次结算，也不能多跳一天。
        let elapsed = if day % 2 == 0 { 0.5 } else { 1.5 };
        g.update(&Controls::default(), elapsed);
        let sent = with_view(&mut g, |view| {
            assert!(view.data.world.fruit_tree(root).is_none());
            assert!(view.data.world.shakes.is_empty());
            Err::<(), _>(std::io::ErrorKind::BrokenPipe)
        });
        assert_eq!(sent, Err(std::io::ErrorKind::BrokenPipe));
        save::store(&dir, &g.data).unwrap();
        g.data = save::load(&dir, g.data.id).unwrap();
        g.update(&Controls::default(), 2. - elapsed);
        assert!(!rest::active(&g.data));
        let wake = 220. + day as f32 * 240.;
        assert_eq!(g.data.time, wake);
        assert_eq!(g.data.world.orchard.len(), roots);
        // 远处休眠时也要长果；换到远景后摇树、树根、剩余时间要能一起还原。
        g.data.player = root;
        with_view(&mut g, |view| {
            assert!(save::valid(&view.data));
            let w = &view.data.world;
            assert_eq!(w.shakes.len(), 1);
            assert_eq!(w.shakes[0].p, root);
            assert_eq!(w.fruit_tree(root).unwrap().left, (720. - wake).max(0.));
        });
        g.data.player = home;
    }
    std::fs::remove_dir_all(dir).unwrap();
}

