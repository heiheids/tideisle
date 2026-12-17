use super::*;

fn scene() -> (Island, Isle) {
    let mut d = Island {
        time: 100.,
        ..Default::default()
    };
    d.wild.spawn = f32::MAX;
    let s = *d
        .world
        .isles
        .iter()
        .find(|s| s.ore < 14 && !protected(&d.world, s.p) && s.r < 400.)
        .unwrap();
    d.player = s.p + Vec2::Y * 1600.;
    (d, s)
}

fn on(d: &Island, s: Isle) -> Vec<&Beast> {
    d.wild
        .animals
        .iter()
        .filter(|a| s.distance(a.p) < 0.)
        .collect()
}

#[test]
fn night_cadence_sleep_refill_and_dawn() {
    let (mut d, s) = scene();
    d.time = 99.;
    tick(&mut d, 0.);
    assert!(d.wild.animals.is_empty());
    d.time = 100.;
    tick(&mut d, 0.);
    assert_eq!(on(&d, s).len(), 1);
    let first = on(&d, s)[0].p;
    let deadline = d.wild.next_night;
    assert!((127.0..=133.).contains(&deadline));
    d.wild = serde_json::from_slice(&serde_json::to_vec(&d.wild).unwrap()).unwrap();
    d.time = deadline - 0.1;
    tick(&mut d, 0.05);
    assert_eq!(on(&d, s).len(), 1);
    assert_eq!(on(&d, s)[0].p, first);
    for _ in 0..2 {
        d.time = d.wild.next_night;
        tick(&mut d, 0.05);
        assert_eq!(on(&d, s).len(), budget(&s));
        assert!(on(&d, s).iter().any(|a| a.kind == element(s.biome)));
    }
    d.wild.animals.retain(|a| a.p != first);
    tick(&mut d, 0.05);
    assert_eq!(on(&d, s).len(), 1);
    d.time = d.wild.next_night;
    tick(&mut d, 0.05);
    assert_eq!(on(&d, s).len(), 2);
    d.time = 220.;
    tick(&mut d, 0.05);
    // 邻岛可能随机刷出首领；它们保留到满两日，而非跟随普通夜怪消失。
    assert!(on(&d, s).is_empty());
    assert!(d.wild.animals.iter().all(|a| a.rank == 2));
}

#[test]
fn all_seats_darkness_and_loading_ring() {
    let (mut d, s) = scene();
    let remote = d.player;
    assert!(point(&d, &s, &[remote, s.p]).is_none());
    assert!(point(&d, &s, &[s.p + Vec2::Y * 3000.]).is_none());
    d.online = vec![d.player, s.p];
    replenish(&mut d);
    assert!(on(&d, s).is_empty());
    // 密铺火堆覆盖整座岛，再撤去所有亮度作为对照。
    for y in -5..=5 {
        for x in -5..=5 {
            d.world.fires.push(s.p + vec2(x as f32, y as f32) * 100.);
        }
    }
    assert!(point(&d, &s, &[remote]).is_none());
    d.world.fires.clear();
    let players = [s.p + Vec2::Y * MIN, remote];
    let mut hits = 0;
    for _ in 0..100 {
        if let Some(p) = point(&d, &s, &players) {
            assert!(players.iter().all(|q| p.distance(*q) > 15. * BLOCK));
            assert!(players.iter().any(|q| p.distance(*q) <= 25. * BLOCK));
            assert!(!lit(&d.world, p) && dry(&d, p));
            hits += 1;
        }
    }
    assert!(hits > 50);
}

#[test]
fn old_save_village_headland_and_caps() {
    let (mut d, s) = scene();
    let mut json = serde_json::to_value(&d.wild).unwrap();
    json.as_object_mut().unwrap().remove("next_night");
    d.wild = serde_json::from_value(json).unwrap();
    let town = village::towns(&d.world).next().unwrap();
    d.world.isles[town].r = 650.;
    let headland = d.world.isles[town].p + Vec2::X * 330.;
    assert!(d.world.isles[town].distance(headland) < 0.);
    assert!(!village::sanctuary(&d.world, headland));
    assert!(protected(&d.world, headland));
    d.player = headland;
    for kind in [5, 6, 7, 8, 10, 11, 12] {
        d.wild.animals.push(create(&d, kind, headland));
    }
    tick(&mut d, 0.);
    assert!(
        d.wild
            .animals
            .iter()
            .all(|a| d.world.isles[town].distance(a.p) > 0.)
    );
    d.player = s.p + Vec2::Y * 1600.;
    for (kind, cap) in [(8, NIGHT_CAP), (0, SURFACE_CAP)] {
        d.wild.animals = vec![create(&d, kind, s.p); cap];
        d.wild.next_night = 0.;
        replenish(&mut d);
        assert_eq!(d.wild.animals.len(), cap);
    }
}
