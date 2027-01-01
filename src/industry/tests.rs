use super::*;
use crate::items::{add, count};
fn line(id: usize) -> Island {
    let mut d = Island::default();
    let mut g = Unit::new(GENERATOR, vec2(20., 20.));
    assert!(add(&mut g.input, FUEL, 1) && add(g.intake(LUBE), LUBE, 1));
    let mut m = Unit::new(id, vec2(180., 20.));
    assert!(add(m.intake(LUBE), LUBE, 1));
    d.world.factory.units = vec![
        g,
        Unit::new(CABLE, vec2(80., 0.)),
        Unit::new(CABLE, vec2(120., 0.)),
        m,
    ];
    d
}
#[test]
fn work_pulse_tracks_real_progress_instead_of_stale_progress_or_power() {
    let mut d = line(PUMP);
    production::step(&mut d);
    assert_eq!(d.world.factory.units[3].work_ticks, 0);
    assert!(add(&mut d.world.factory.units[3].input, BARREL, 1));
    production::step(&mut d);
    let m = &d.world.factory.units[3];
    assert_eq!(m.work_ticks, 1);
    let snapshot = serde_json::to_vec(m).unwrap();
    assert_eq!(
        serde_json::from_slice::<Unit>(&snapshot)
            .unwrap()
            .work_ticks,
        1
    );
    d.world.factory.units[3].oil = 0.;
    production::step(&mut d);
    let m = &d.world.factory.units[3];
    assert!(m.powered && m.progress > 0. && m.work_ticks == 0);
    let old = serde_json::to_value(m).unwrap();
    assert!(old.get("work_ticks").is_none());
    assert_eq!(serde_json::from_value::<Unit>(old).unwrap().work_ticks, 0);
}

#[test]
fn lanes_stop_when_cargo_cannot_advance() {
    for id in [BELT, PIPE] {
        let mut d = Island::default();
        let mut a = Unit::new(id, Vec2::ZERO);
        assert!(add(&mut a.output, FUEL, 1));
        d.world.factory.units = vec![a, Unit::new(id, vec2(40., 0.))];
        production::step(&mut d);
        assert!(d.world.factory.units.iter().all(|s| s.work_ticks == 1));
        production::step(&mut d);
        assert!(d.world.factory.units.iter().all(|s| s.work_ticks == 0));
        assert_eq!(count(&d.world.factory.units[1].output, FUEL), 1);
    }
}

#[test]
fn logger_requires_an_outgoing_lane() {
    let mut d = line(LOGGER);
    let mut b = Unit::new(BELT, vec2(240., 0.));
    b.direction = 2;
    d.world.factory.units.push(b);
    production::step(&mut d);
    assert_eq!(d.world.factory.units[3].progress, 0.);
    d.world.factory.units[4].direction = 0;
    production::step(&mut d);
    assert_eq!(d.world.factory.units[3].progress, 0.2);
    d.world.factory.units[4] = Unit::new(STORAGE, vec2(240., 0.));
    production::step(&mut d);
    assert_eq!(d.world.factory.units[3].progress, 0.2);
}
#[test]
fn four_inputs_make_ten_belts_in_one_cycle() {
    let mut d = line(ASSEMBLER);
    let units = &mut d.world.factory.units;
    units[3].recipe = production::recipes(ASSEMBLER)
        .iter()
        .position(|r| r.out == BELT)
        .unwrap();
    for (x, y, dir, id, n) in [
        (160., -40., 1, RUBBER, 2),
        (200., -40., 1, BEARING, 2),
        (160., 80., 3, 19, 2),
        (200., 80., 3, 18, 1),
    ] {
        let mut b = Unit::new(BELT, vec2(x, y));
        b.direction = dir;
        assert!(add(&mut b.output, id, n));
        units.push(b);
    }
    for _ in 0..326 {
        production::step(&mut d);
    }
    let units = &d.world.factory.units;
    assert_eq!(count(&units[3].output, BELT), 10);
    assert!(units[3].input.iter().all(|s| s.n == 0));
    assert!(units[4..].iter().all(|u| u.output[0].n == 0));
    assert!(valid(&d.world));
}
#[test]
fn only_rock_nodes_supply_stone() {
    let mut d = line(MINER);
    let u = &mut d.world.factory.units[3];
    u.recipe = production::recipes(MINER)
        .iter()
        .position(|r| r.out == 1)
        .unwrap();
    d.world.nodes = vec![crate::world::Node {
        p: u.p + vec2(320., 0.),
        kind: 1,
        cooldown: 0.,
    }];
    for _ in 0..60 {
        production::step(&mut d);
    }
    assert_eq!(d.world.factory.units[3].progress, 0.);
    assert_eq!(count(&d.world.factory.units[3].output, 1), 0);
    d.world.nodes[0].kind = 3;
    for _ in 0..50 {
        production::step(&mut d);
    }
    assert_eq!(count(&d.world.factory.units[3].output, 1), 6);
}
#[test]
fn smelter_pauses_on_broken_wire_and_full_output() {
    let mut d = line(SMELTER);
    let m = &mut d.world.factory.units[3];
    m.recipe = production::recipes(SMELTER)
        .iter()
        .position(|r| r.out == ALLOY)
        .unwrap();
    let capacity = m.output.len() as u32 * crate::items::STACK_LIMIT;
    assert!(
        add(&mut m.input, 19, 1) && add(&mut m.input, 20, 1) && add(&mut m.output, 1, capacity)
    );
    production::step(&mut d);
    assert!(d.world.factory.units[3].powered);
    assert_eq!(d.world.factory.units[3].work_ticks, 1);
    d.world.factory.units[1].p.y = 80.;
    for _ in 0..125 {
        production::step(&mut d);
    }
    assert_eq!(d.world.factory.units[3].progress, 0.2);
    assert_eq!(d.world.factory.units[3].work_ticks, 0);
    d.world.factory.units[1].p.y = 0.;
    for _ in 0..125 {
        production::step(&mut d);
    }
    let m = &mut d.world.factory.units[3];
    assert_eq!(count(&m.input, 19), 1);
    assert_eq!(m.work_ticks, 0);
    m.output[0] = Stack::default();
    production::step(&mut d);
    let m = &d.world.factory.units[3];
    assert_eq!(
        (
            count(&m.input, 19),
            count(&m.input, 20),
            count(&m.output, ALLOY)
        ),
        (0, 0, 1)
    );
    assert!(valid(&d.world));
}
#[test]
fn coal_miner_yields_five_to_ten_per_batch() {
    let mut d = line(MINER);
    d.world.nodes = vec![crate::world::Node {
        p: vec2(180., 180.),
        kind: 10,
        cooldown: 0.,
    }];
    d.world.factory.units[3].recipe = production::recipes(MINER)
        .iter()
        .position(|r| r.out == 10)
        .unwrap();
    for _ in 0..8 {
        let before = count(&d.world.factory.units[3].output, 10);
        for _ in 0..50 {
            production::step(&mut d);
        }
        let mined = count(&d.world.factory.units[3].output, 10) - before;
        assert!((5..=10).contains(&mined));
    }
}
#[test]
fn mine_to_belt_to_smelter_runs_on_local_vein() {
    let mut d = line(MINER);
    d.world.nodes = vec![crate::world::Node {
        p: vec2(180., 180.),
        kind: 12,
        cooldown: 100.,
    }];
    let mut furnace = Unit::new(SMELTER, vec2(340., 20.));
    furnace.recipe = 1;
    furnace.oil = 500.;
    let units = &mut d.world.factory.units;
    units.extend([
        Unit::new(BELT, vec2(240., 0.)),
        Unit::new(BELT, vec2(280., 0.)),
        furnace,
    ]);
    for x in 3..=8 {
        units.push(Unit::new(CABLE, vec2(x as f32 * 40., -40.)));
    }
    for _ in 0..149 {
        production::step(&mut d);
    }
    let units = &d.world.factory.units;
    assert_eq!(count(&units[6].output, 19), 3);
    assert_eq!(d.world.nodes[0].cooldown, 100.);
    assert!(valid(&d.world));
}
#[test]
fn distillation_is_atomic_and_returns_barrel() {
    let mut d = Island::default();
    let mut s = Unit::new(STILL, vec2(20., 20.));
    let capacity = s.output.len() as u32 * crate::items::STACK_LIMIT;
    assert!(add(&mut s.input, OIL, 1) && add(&mut s.output, 1, capacity));
    d.world.factory.units.push(s);
    for _ in 0..52 {
        production::step(&mut d);
    }
    let s = &mut d.world.factory.units[0];
    assert_eq!(count(&s.input, OIL), 1);
    assert_eq!(count(&s.output, FUEL), 0);
    s.output.fill(Stack::default());
    production::step(&mut d);
    let s = &d.world.factory.units[0];
    assert_eq!(
        [FUEL, LUBE, ASPHALT, BARREL].map(|i| count(&s.output, i)),
        [8, 12, 3, 1]
    );
}
#[test]
fn sparse_container_round_trip_and_slot_checks() {
    let mut d = Island::default();
    let mut c = Unit::new(CONTAINER, vec2(20., 20.));
    c.input[199] = Stack {
        id: 18,
        n: 500,
        ..Default::default()
    };
    let bytes = serde_json::to_vec(&c).unwrap();
    assert!(bytes.len() < 1024);
    d.world
        .factory
        .units
        .push(serde_json::from_slice(&bytes).unwrap());
    assert!(valid(&d.world));
    assert_eq!(d.world.factory.units[0].input, c.input);
    d.world.factory.units[0].input[199].n = 501;
    assert!(!valid(&d.world));
    d.world.factory.units[0] = c.clone();
    d.world.factory.units.push(c);
    assert!(!valid(&d.world));
}

#[test]
fn drums_last_exactly_three_thousand_steps_and_auto_refill() {
    let mut d = Island::default();
    let mut g = Unit::new(GENERATOR, vec2(20., 20.));
    assert!(add(&mut g.input, FUEL, 2) && add(g.intake(LUBE), LUBE, 2));
    d.world.factory.units.push(g);
    for _ in 0..2999 {
        production::step(&mut d);
    }
    let u = &d.world.factory.units[0];
    assert_eq!((u.fuel, u.oil, u.lube.n, u.input[0].n), (0.2, 0.2, 1, 1));
    production::step(&mut d);
    let u = &d.world.factory.units[0];
    assert_eq!((u.fuel, u.oil), (0., 0.));
    production::step(&mut d);
    let u = &d.world.factory.units[0];
    assert_eq!(
        (u.fuel, u.oil, u.lube.n, u.input[0].n),
        (599.8, 599.8, 0, 0)
    );
    assert!(u.powered && u.output.is_empty());
}

#[test]
fn clay_is_a_continuous_quarry_recipe_and_can_be_assembled_into_soil() {
    let mut d = line(MINER);
    let mine = &mut d.world.factory.units[3];
    mine.recipe = production::recipes(MINER).len() - 1;
    let clay = crate::items::CLAY_ORE;
    assert_eq!(production::recipes(MINER)[mine.recipe].out, clay);
    assert_eq!(production::duration(mine), 10.);
    d.world.nodes = vec![crate::world::Node {
        p: mine.p + Vec2::X * 320.,
        kind: clay,
        cooldown: 90.,
    }];
    for _ in 0..100 {
        production::step(&mut d);
    }
    assert_eq!(count(&d.world.factory.units[3].output, clay), 6);
    assert_eq!(d.world.nodes[0].cooldown, 90.);
    let recipes = production::recipes(ASSEMBLER);
    let last = recipes.last().unwrap();
    assert_eq!((last.out, last.n), (285, 1));
    assert_eq!(last.cost, [(clay, 1)]);
    assert!(
        recipes[..recipes.len() - 1]
            .iter()
            .all(|r| r.cost != [(clay, 1)])
    );
}

#[test]
fn overlap_power_grid_is_order_independent_and_never_relays_through_machines() {
    for reverse in [false, true] {
        let mut d = Island::default();
        let mut generator = Unit::new(GENERATOR, vec2(20., 20.));
        generator.oil = 5.;
        generator.fuel = 5.;
        let mut storage = Unit::new(STORAGE, vec2(120., 0.));
        storage.lube = Stack {
            id: LUBE,
            n: 3,
            ..Default::default()
        };
        d.world.factory.units = vec![
            generator,
            storage,
            Unit::new(BELT, vec2(80., 0.)),
            Unit::new(CABLE, vec2(40., 0.)),
            Unit::new(CABLE, vec2(80., 0.)),
            Unit::new(CABLE, vec2(120., 0.)),
            Unit::new(CABLE, vec2(160., 0.)),
            Unit::new(FARM, vec2(180., 20.)),
            Unit::new(CABLE, vec2(240., 0.)),
        ];
        if reverse {
            d.world.factory.units.reverse();
        }
        assert!(valid(&d.world));
        production::step(&mut d);
        let units = &d.world.factory.units;
        let m = units.iter().find(|u| u.id == STORAGE).unwrap();
        assert_eq!((m.powered, m.oil, m.lube.n, m.progress), (true, 0., 3, 0.2));
        assert!(units.iter().find(|u| u.id == FARM).unwrap().powered);
        for cable in units.iter().filter(|u| u.id == CABLE) {
            assert_eq!(cable.powered, cable.p.x < 240.);
        }
    }
}
