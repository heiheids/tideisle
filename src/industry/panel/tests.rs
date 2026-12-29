use super::*;

fn click(rect: Rect) -> Controls {
    Controls {
        pointer: rect.center(),
        pressed: true,
        ..Default::default()
    }
}

#[test]
fn all_200_slots_hit_their_own_cell_and_preserve_affixes() {
    let mut d = Island::default();
    let mut m = Unit::new(CONTAINER, Vec2::ZERO);
    assert_eq!(m.input.len(), 200);
    for i in 0..200 {
        let p = Grid::Cargo.cell(i).center();
        assert_eq!(Grid::Cargo.hit(&m.input, p), Some(i));
        assert!(Grid::Bag.hit(&d.bag, p).is_none());
    }
    let gear = Stack {
        id: 222,
        n: 1,
        reforges: 1,
        roll: crate::gear::Roll {
            grade: 1,
            mods: [2, 0, 0],
        },
    };
    m.input[199] = gear;
    d.world.factory.units.push(m);
    assert!(!update(&mut d, 0, &click(Grid::Cargo.cell(199))));
    assert_eq!(d.bag[0], gear);
    assert!(!update(&mut d, 0, &click(Grid::Bag.cell(0))));
    assert_eq!(d.world.factory.units[0].input[0], gear);
    assert!(d.bag.iter().all(|s| s.n == 0));
    assert!(update(&mut d, 1, &Controls::default()));
}

#[test]
fn sweep_crosses_skipped_cells_without_reversing() {
    let mut d = Island::default();
    d.world.factory.units.push(Unit::new(CONTAINER, Vec2::ZERO));
    let mut sweep = Sweep::default();
    for i in 0..8 {
        d.bag[i] = Stack {
            id: i,
            n: 7,
            ..Default::default()
        };
    }
    let mut c = Controls {
        shift: true,
        right: true,
        right_held: true,
        pointer: Grid::Bag.cell(0).center(),
        ..Default::default()
    };
    sweep.update(&mut d, 0, &c);
    assert_eq!(d.bag[0].n, 0);
    c.right = false;
    c.pointer = Grid::Cargo.cell(0).center();
    sweep.update(&mut d, 0, &c);
    assert!(d.bag.iter().all(|s| s.n == 0));
    for i in 0..8 {
        assert_eq!(items::count(&d.world.factory.units[0].input, i), 7);
    }
    sweep.update(&mut d, 0, &Controls::default());
    c.right = true;
    sweep.update(&mut d, 0, &c);
    assert_eq!(items::count(&d.bag, 0), 7);
}

#[test]
fn full_inventory_rolls_back_and_single_right_click_succeeds() {
    let mut d = Island::default();
    let mut m = Unit::new(KILN, Vec2::ZERO);
    let batch = Stack {
        id: CHARCOAL,
        n: 6,
        ..Default::default()
    };
    m.output[0] = batch;
    d.bag.fill(Stack { n: 500, ..batch });
    d.bag[63].n = 499;
    d.world.factory.units.push(m);
    let mut c = click(Grid::Output.cell(0));
    assert!(!update(&mut d, 0, &c));
    assert_eq!(d.world.factory.units[0].output[0], batch);
    assert_eq!(d.bag[63].n, 499);
    c.right = true;
    c.pressed = false;
    assert!(!update(&mut d, 0, &c));
    assert_eq!(d.world.factory.units[0].output[0].n, 5);
    assert_eq!(d.bag[63].n, 500);
}

#[test]
fn lathe_uses_inventory_and_tray_has_no_window() {
    let mut d = Island::default();
    d.world.factory.units.push(Unit::new(LATHE, Vec2::ZERO));
    let first = &items::recipes(4)[0];
    for &(id, n) in &first.cost {
        assert!(items::add(&mut d.bag, id, n));
    }
    let make = Controls {
        pointer: vec2(MID, 502.),
        pressed: true,
        ..Default::default()
    };
    assert!(!update(&mut d, 0, &make));
    assert_eq!(items::count(&d.bag, first.out), first.n);
    d.world.factory.units[0] = Unit::new(FARM, Vec2::ZERO);
    assert!(update(&mut d, 0, &make));
}

#[test]
fn machine_specific_storage_and_oil_are_independent() {
    for (id, input, output) in [
        (MINER, 0, 12),
        (PUMP, 1, 12),
        (LOGGER, 1, 12),
        (SMELTER, 4, 4),
        (ASSEMBLER, 12, 4),
        (PROCESSOR, 12, 4),
        (GENERATOR, 1, 0),
    ] {
        let mut d = Island::default();
        let m = Unit::new(id, Vec2::ZERO);
        assert_eq!((m.input.len(), m.output.len()), (input, output));
        d.world.factory.units.push(m);
        d.bag[0] = Stack {
            id: LUBE,
            n: items::STACK_LIMIT,
            ..Default::default()
        };
        update(&mut d, 0, &click(Grid::Bag.cell(0)));
        let u = &d.world.factory.units[0];
        assert_eq!((u.lube.n, d.bag[0].n), (500, 0), "{id}");
        assert!(crate::industry::buffers::valid(u));
        for i in 0..input {
            assert!(!input_grid(id).cell(i).overlaps(&oil_grid(id).cell(0)));
        }
        for i in 0..output {
            assert!(!output_grid(id).cell(i).overlaps(&oil_grid(id).cell(0)));
        }
        update(&mut d, 0, &click(oil_grid(id).cell(0)));
        assert_eq!(items::count(&d.bag, LUBE), 500);
    }
}

#[test]
fn storage_clicks_set_a_filter_and_old_oil_can_be_reclaimed() {
    let mut d = Island::default();
    let mut u = Unit::new(STORAGE, Vec2::ZERO);
    u.oil = 42.;
    u.lube = Stack {
        id: LUBE,
        n: 3,
        ..Default::default()
    };
    let old = serde_json::to_value(u).unwrap();
    assert!(old.get("filter").is_none());
    d.world
        .factory
        .units
        .push(serde_json::from_value(old).unwrap());
    assert!(crate::industry::valid(&d.world));
    assert_eq!(d.world.factory.units[0].filter, None);
    d.bag[0] = Stack {
        id: 0,
        n: 2,
        ..Default::default()
    };
    let before = d.bag.clone();
    update(&mut d, 0, &click(Grid::Bag.cell(0)));
    assert_eq!(d.bag, before);
    let u: Unit =
        serde_json::from_value(serde_json::to_value(&d.world.factory.units[0]).unwrap()).unwrap();
    assert_eq!(u.filter, Some(0));
    assert_eq!(production::capacity(&u, LUBE), 0);
    update(&mut d, 0, &click(Grid::Service.cell(0)));
    assert_eq!(items::count(&d.bag, LUBE), 3);
    assert_eq!(d.world.factory.units[0].lube, Stack::default());
    d.world.factory.units[0].filter = Some(items::LIMIT);
    assert!(!crate::industry::valid(&d.world));
}
