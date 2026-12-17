use super::*;
use crate::{
    game::Game,
    items::{Stack, count},
};

fn scene() -> Island {
    let mut d = Game::default().data;
    init(&mut d.world);
    d.bag.fill(Stack::default());
    d.selected = 0;
    d
}

#[test]
fn oil_is_shared_with_pumps_and_resets_at_midnight() {
    let mut d = scene();
    let p = d.world.factory.resources.wells[0].p;
    d.player = p;
    d.time = 159.9;
    d.bag[56] = Stack {
        id: BARREL,
        n: 4,
        ..Default::default()
    };
    assert!(!pump(
        &mut d.world.factory.resources,
        p + vec2(121., 0.),
        d.time
    ));
    assert!(pump(
        &mut d.world.factory.resources,
        p + vec2(120., 0.),
        d.time
    ));
    for _ in 0..3 {
        interact(&mut d, p, Some(BARREL)).unwrap();
    }
    assert_eq!(count(&d.bag, OIL), 2);
    assert_eq!(count(&d.bag, BARREL), 2);
    let json = serde_json::to_string(&d.world.factory.resources).unwrap();
    let mut r: Resources = serde_json::from_str(&json).unwrap();
    assert!(!pump(&mut r, p, d.time));
    assert!(pump(&mut r, p, 160.));
    assert_eq!(r.wells[0].left(160.), 2);
}

#[test]
fn full_bag_is_atomic_and_last_empty_drum_reuses_its_slot() {
    let mut d = scene();
    let p = d.world.factory.resources.wells[0].p;
    d.player = p;
    d.bag.fill(Stack {
        id: BARREL,
        n: 2,
        ..Default::default()
    });
    interact(&mut d, p, Some(BARREL)).unwrap();
    assert_eq!(d.bag[56].n, 2);
    assert_eq!(d.world.factory.resources.wells[0].used, 0);
    d.bag[56].n = 1;
    interact(&mut d, p, Some(BARREL)).unwrap();
    assert_eq!(d.bag[56].id, OIL);
    assert_eq!(d.world.factory.resources.wells[0].used, 1);
}

#[test]
fn rubber_requires_hot_soil_and_regrows_after_tapping() {
    let mut d = scene();
    let w = &mut d.world;
    assert!(valid(w));
    assert!(
        w.factory
            .resources
            .trees
            .iter()
            .all(|v| w.region(v.p).is_some_and(hot))
    );
    assert!(!can_plant(w, Vec2::ZERO));
    let p = w.factory.resources.trees.pop().unwrap().p;
    assert!(plant(w, p, 0.));
    assert!(!plant(w, p, 0.));
    assert!(overlap(w, p, 20.));
    assert!(valid(w));
    let n = w.factory.resources.trees.len();
    init(w);
    assert_eq!(n, w.factory.resources.trees.len());
    d.player = p;
    d.time = SAPLING_SECONDS - 1.;
    d.bag[56] = Stack {
        id: TAP,
        n: 1,
        ..Default::default()
    };
    interact(&mut d, p, Some(TAP)).unwrap();
    assert_eq!(count(&d.bag, LATEX), 0);
    d.time += 1.;
    interact(&mut d, p, None).unwrap();
    assert_eq!(count(&d.bag, LATEX), 0);
    for _ in 0..2 {
        interact(&mut d, p, Some(TAP)).unwrap();
    }
    assert_eq!(count(&d.bag, LATEX), 2);
    assert_eq!(count(&d.bag, RUBBER_TREE), 1);
    d.time += REGROW;
    interact(&mut d, p, Some(TAP)).unwrap();
    assert_eq!(count(&d.bag, LATEX), 4);
}
