use super::*;
fn island() -> Island {
    let mut d = Island::default();
    d.bag.fill(Default::default());
    d.world.fires = vec![d.player, d.player + Vec2::X * 100.];
    d
}
fn fires() -> Vec<Recipe> {
    food::recipes()
        .into_iter()
        .filter(|r| !food::oven(r.out))
        .collect()
}
#[test]
fn charcoal_is_campfire_only_and_not_a_dish() {
    let mut d = island();
    let p = d.player;
    assert_eq!(food::recipes().len(), 58);
    assert!(food::recipes().iter().all(|r| r.out != CHARCOAL));
    assert_eq!(food::eat_seconds(CHARCOAL), None);
    assert!(items::add(&mut d.bag, WOOD, 3));
    let mut selected = 0;
    let mut click = |d: &mut Island, x, y| {
        input(
            d,
            Mode::Kitchen(0),
            &mut selected,
            &Controls {
                pressed: true,
                pointer: vec2(x, y),
                ..Default::default()
            },
        );
    };
    click(&mut d, 330., 609.); // 第二页第三行，旧篝火菜序不变。
    click(&mut d, 110., 248.);
    click(&mut d, 450., 600.);
    assert_eq!(items::count(&d.bag, WOOD), 2);
    tick(&mut d, 30.);
    assert_eq!(display(&d, p), (false, None));
    click(&mut d, 1110., 138.); // 另添一根木柴，余下一根按“最多”入炉。
    click(&mut d, 640., 600.);
    assert_eq!(items::count(&d.bag, WOOD), 0);
    tick(&mut d, 29.);
    assert_eq!(display(&d, p), (true, None));
    let data = serde_json::to_vec(&d.kitchens).unwrap();
    d.kitchens = serde_json::from_slice(&data).unwrap();
    assert!(valid(&d));
    assert!(!find(&d, p).unwrap().valid(true, &stove_recipes()));
    tick(&mut d, 1.);
    assert_eq!(display(&d, p), (true, Some(CHARCOAL)));
    tick(&mut d, 30.);
    click(&mut d, 920., 600.);
    assert_eq!(items::count(&d.bag, CHARCOAL), 2);
    assert!(food::eat(&mut d, 0).is_none());
    assert_eq!(items::count(&d.bag, CHARCOAL), 2);
    assert!(!busy(&d, p));
}

#[test]
fn garden_crops_support_multiple_dishes_and_batch_cooking() {
    for (crop, dish, duration) in [
        (425, 90, 24.),
        (425, 100, 58.),
        (427, 88, 24.),
        (427, 314, 140.),
    ] {
        let mut d = island();
        let p = d.player + Vec2::Y * 80.;
        crate::village::preview_learn(&mut d, dish);
        let recipe = food::recipes().into_iter().find(|r| r.out == dish).unwrap();
        assert!(food::oven(dish));
        assert_eq!(food::seconds(dish), duration);
        for en in [false, true] {
            assert!(food::hint(crop, d.id, en).contains(food::name(dish, en)));
        }
        for &(id, count) in &recipe.cost {
            if id != crop {
                assert!(items::add(&mut d.bag, id, count * 2));
            }
        }
        assert!(!queue(&mut d, p, &recipe, 2));
        assert!(items::add(&mut d.bag, crop, 2));
        assert!(queue(&mut d, p, &recipe, 2));
        assert_eq!(items::count(&d.bag, crop), 0);
        assert!(items::add(&mut d.bag, WOOD, 1));
        assert!(fuel(&mut d, p));
        tick(&mut d, duration * 2.);
        assert_eq!(collect(&mut d, p, None), 2);
        assert_eq!(items::count(&d.bag, dish), 2);
    }
}

#[test]
fn independent_shared_heat_and_resume() {
    let mut d = island();
    let p = d.player;
    let q = d.world.fires[1];
    let rs = fires();
    for r in &rs[..2] {
        for &(id, n) in &r.cost {
            assert!(items::add(&mut d.bag, id, n * 3));
        }
    }
    assert!(items::add(&mut d.bag, WOOD, 3));
    assert!(fuel(&mut d, q));
    tick(&mut d, 900.);
    assert_eq!(find(&d, q).unwrap().fuel, BURN);
    assert!(queue(&mut d, p, &rs[0], 2));
    tick(&mut d, 900.);
    assert_eq!(display(&d, p), (false, None));
    assert!(queue(&mut d, p, &rs[1], 2));
    assert!(fuel(&mut d, p));
    ensure(&mut d, p).fuel = 3.;
    tick(&mut d, 20.);
    assert_eq!(display(&d, p), (false, None));
    assert!(find(&d, p).unwrap().batches().all(|b| b.elapsed == 3.));
    assert!(queue(&mut d, q, &rs[0], 1));
    assert!(fuel(&mut d, p));
    let data = serde_json::to_vec(&d.kitchens).unwrap();
    d.kitchens = serde_json::from_slice(&data).unwrap();
    d.world.fires.swap(0, 1);
    tick(&mut d, 1000.);
    assert!(valid(&d));
    let slow = food::seconds(rs[0].out).max(food::seconds(rs[1].out));
    assert_eq!(find(&d, p).unwrap().fuel, BURN + 3. - 2. * f64::from(slow));
    assert_eq!(collect(&mut d, p, None), 4);
    assert!(!busy(&d, p));
    remove(&mut d, p);
    assert!(find(&d, p).is_none());
    assert_eq!(display(&d, q), (false, Some(rs[0].out)));
    assert_eq!(collect(&mut d, q, None), 1);
}
#[test]
fn six_slots_and_twenty_servings_include_ready() {
    let mut d = island();
    let p = d.player;
    let rs = fires();
    d.rules = crate::rules::Mode::Creative;
    for r in &rs[..6] {
        assert!(queue(&mut d, p, r, 3));
    }
    assert!(!queue(&mut d, p, &rs[6], 1));
    assert!(fuel(&mut d, p));
    tick(&mut d, 100.);
    assert!(queue(&mut d, p, &rs[0], 2));
    assert!(!queue(&mut d, p, &rs[1], 1));
    assert!(valid(&d));
    assert_eq!(collect(&mut d, p, Some(0)), 3);
    assert!(busy(&d, p));
    assert!(!queue(&mut d, p, &rs[6], 1));
    assert_eq!(collect(&mut d, p, Some(1)), 3);
    assert!(queue(&mut d, p, &rs[6], 1));
    assert_eq!(find(&d, p).unwrap().total(), 15);
    assert!(valid(&d));
}
#[test]
fn full_bag_and_invalid_devices_are_safe() {
    let mut d = island();
    let p = d.player;
    let id = fixture(&mut d, p);
    tick(&mut d, 300.);
    d.bag.fill(items::Stack {
        id: 1,
        n: 100,
        ..Default::default()
    });
    assert_eq!(collect(&mut d, p, None), 0);
    assert_eq!(display(&d, p), (false, Some(id)));
    assert!(busy(&d, p));
    d.kitchens.push(d.kitchens[0].clone());
    assert!(!valid(&d));
    d.kitchens.pop();
    ensure(&mut d, p).slots[0].as_mut().unwrap().queued = u32::MAX;
    assert!(!valid(&d));
    ensure(&mut d, p).slots[0].as_mut().unwrap().queued = 0;
    assert!(valid(&d));
    d.world.fires.clear();
    assert!(!valid(&d));
    assert!(!active(&d, Mode::Kitchen(0)));
}
#[test]
fn fruit_and_ice_are_reachable_on_both_last_pages() {
    let mut d = island();
    let oven = d.world.built.len();
    d.world.built.push(crate::craft::Site {
        p: d.player + Vec2::Y * 100.,
        id: OVEN,
        since: 0.,
        vertical: false,
        chest: vec![],
    });
    for (mode, pages, last, id) in [
        (Mode::Kitchen(0), 2, 11, 334),
        (Mode::Oven(oven), 5, 45, 366),
    ] {
        let mut selected = 0;
        let mut click = |x, y| {
            let c = Controls {
                pressed: true,
                pointer: vec2(x, y),
                ..Default::default()
            };
            input(&mut d, mode, &mut selected, &c);
        };
        for _ in 0..pages {
            click(330., 609.);
        }
        click(110., 160. + 44. * (last % 10) as f32);
        assert_eq!(selected, last);
        let p = station(&d, mode).unwrap();
        let r = food::recipes().into_iter().find(|r| r.out == id).unwrap();
        crate::village::preview_learn(&mut d, id);
        for &(raw, n) in &r.cost {
            assert!(items::add(&mut d.bag, raw, n));
        }
        input(
            &mut d,
            mode,
            &mut selected,
            &Controls {
                pressed: true,
                pointer: vec2(450., 600.),
                ..Default::default()
            },
        );
        assert!(items::add(&mut d.bag, WOOD, 1));
        assert!(fuel(&mut d, p));
        tick(&mut d, food::seconds(id));
        assert!(valid(&d));
        assert_eq!(display(&d, p), (false, Some(id)));
        assert_eq!(collect(&mut d, p, None), 1);
    }
}
#[test]
fn oven_selection_lock_costs_and_distance() {
    let mut d = island();
    let p = d.player + Vec2::Y * 100.;
    let mode = Mode::Oven(d.world.built.len());
    d.world.built.push(crate::craft::Site {
        p,
        id: OVEN,
        since: 0.,
        vertical: false,
        chest: vec![],
    });
    let r = food::recipes()
        .into_iter()
        .filter(|r| food::oven(r.out))
        .nth(10)
        .unwrap();
    let mut selected = 0;
    let click = |x, y| Controls {
        pressed: true,
        pointer: vec2(x, y),
        ..Default::default()
    };
    input(&mut d, mode, &mut selected, &click(330., 609.));
    assert_eq!(selected, 10);
    for &(id, n) in &r.cost {
        assert!(items::add(&mut d.bag, id, n));
    }
    assert!(!queue(&mut d, p, &r, 1));
    crate::village::preview_learn(&mut d, r.out);
    assert!(!queue(&mut d, p, &r, 2));
    input(&mut d, mode, &mut selected, &click(450., 600.));
    assert!(d.bag.iter().all(|s| s.n == 0));
    assert!(valid(&d));
    assert!(busy(&d, p));
    d.player += Vec2::X * 300.;
    assert!(!active(&d, mode));
}
