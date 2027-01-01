use super::*;
use crate::{
    craft::Site,
    wild::{self, Wild, spawn},
};
fn fence(p: Vec2) -> Site {
    Site {
        id: items::RANCH_FENCE,
        p,
        vertical: false,
        since: 0.,
        chest: vec![],
    }
}
fn island() -> Island {
    let mut d = Island {
        wild: Wild::quiet(),
        player: Vec2::ZERO,
        name: "牧人".into(),
        profile: 75,
        ..Default::default()
    };
    d.bag[56 + d.selected] = items::Stack {
        id: items::LEASH,
        n: 1,
        ..Default::default()
    };
    d.world.built.clear();
    d
}
fn pen(w: &mut World, p: Vec2) {
    for y in -2i32..=2 {
        for x in -2i32..=2 {
            if x.abs() == 2 || y.abs() == 2 {
                w.built.push(fence(p + ivec2(x, y).as_vec2() * 40.));
            }
        }
    }
}
#[test]
fn animal_crosses_only_while_led_then_survives_save_and_travel() {
    let mut d = island();
    pen(&mut d.world, Vec2::ZERO);
    let start = vec2(119., 0.);
    d.player = vec2(101., 0.);
    d.wild.animals.push(spawn::create(&d, 0, start));
    assert!(!clear(&d.world, start, Vec2::ZERO));
    assert!(settlement::can_move(&d.world, start, Vec2::ZERO));
    assert!(lead(&mut d, start, false).is_some() && leading(&d));
    let mut d: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
    assert!(leading(&d));
    d.player = Vec2::ZERO;
    for _ in 0..20 {
        wild::tick(&mut d, 0.05);
    }
    let p = d.wild.animals[0].p;
    assert!(p.length() < 40., "{p:?}");
    lead(&mut d, p, true).unwrap();
    assert!(!leading(&d));
    // 自由活动和受惊逃跑都不能越过闭合栏，玩家自己仍能离开。
    d.player = vec2(130., 0.);
    for _ in 0..400 {
        d.time += 0.05;
        wild::tick(&mut d, 0.05);
        assert!(d.wild.animals[0].p.abs().max_element() < 60.);
    }
    let mut d: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
    d.player = vec2(3600., 1800.);
    wild::tick(&mut d, 0.05);
    assert_eq!(d.wild.animals.len(), 1);
    d.world.built.retain(|s| s.p != vec2(80., 0.));
    wild::tick(&mut d, 0.05);
    assert!(d.wild.animals.is_empty());
}
#[test]
fn separate_pens_do_not_confuse_gaps_and_swept_corners() {
    let mut d = island();
    let second = vec2(440., -240.);
    pen(&mut d.world, Vec2::ZERO);
    pen(&mut d.world, second);
    d.world.built.retain(|s| s.p != second + vec2(0., -80.));
    let mut pens = Pens::default();
    pens.refresh(&d.world);
    assert!(pens.enclosed(Vec2::ZERO));
    assert!(!pens.enclosed(second));
    assert!(!pens.enclosed(vec2(200., 0.)));
    assert!(!clear(&d.world, Vec2::ZERO, vec2(200., 200.)));
    assert!(!clear(&d.world, vec2(56., 20.), vec2(150., 20.)));
    assert!(clear(&d.world, second, second - Vec2::Y * 160.));
    assert!(clear(&d.world, Vec2::ZERO, vec2(45., 42.)));
}
#[test]
fn lead_is_private_single_and_releases_when_owner_leaves() {
    let mut d = island();
    let p = vec2(45., 0.);
    let other = vec2(-40., 0.);
    for (kind, at) in [(0, p), (2, other), (6, vec2(0., 80.))] {
        d.wild.animals.push(spawn::create(&d, kind, at));
    }
    lead(&mut d, vec2(0., 80.), false).unwrap();
    assert!(!leading(&d));
    lead(&mut d, p, false).unwrap();
    lead(&mut d, other, false).unwrap();
    assert!(d.wild.animals[1].lead.is_none());
    let mut h = crate::save::Hero {
        name: "·客人".into(),
        profile: 46,
        present: true,
        ..Default::default()
    };
    h.bag[56 + h.selected] = d.bag[56 + d.selected];
    h.player = Vec2::ZERO;
    d.others.push(h);
    d.swap_hero(1);
    lead(&mut d, p, true).unwrap();
    assert!(d.wild.animals[0].lead.is_some() && !leading(&d));
    lead(&mut d, other, false).unwrap();
    assert!(leading(&d));
    d.swap_hero(1);
    tick(&mut d, 0.05);
    assert!(d.wild.animals[1].lead.is_some());
    d.others[0].present = false;
    tick(&mut d, 0.05);
    assert!(d.wild.animals[1].lead.is_none() && leading(&d));
    d.bag[56 + d.selected] = Default::default();
    tick(&mut d, 0.05);
    assert!(!leading(&d));
}
#[test]
fn assist_aim_ignores_pets_obstacles_and_remote_targets() {
    let mut d = island();
    d.bag[56 + d.selected].id = 222;
    for (kind, at) in [
        (0, vec2(10., 0.)),
        (6, vec2(78., 0.)),
        (7, vec2(-90., 0.)),
        (10, vec2(-280., 0.)),
    ] {
        d.wild.animals.push(spawn::create(&d, kind, at));
    }
    assert_eq!(assist_target(&d), Some(vec2(78., -22.)));
    d.world.built.push(Site {
        id: 5,
        ..fence(vec2(40., 0.))
    });
    assert_eq!(assist_target(&d), Some(vec2(-90., -22.)));
    d.wild.animals.remove(2);
    assert_eq!(assist_target(&d), None);
}

#[test]
fn real_controls_never_attack_a_leashed_animal() {
    use crate::{game::Game, input::Controls};
    let mut g = Game {
        data: island(),
        ..Default::default()
    };
    let p = vec2(45., 0.);
    g.data.wild.animals.push(spawn::create(&g.data, 0, p));
    let hp = g.data.wild.animals[0].hp;
    for release in [false, false, true] {
        let c = Controls {
            pointer: g.origin() + g.data.wild.animals[0].p - Vec2::Y * 16.,
            pressed: !release,
            right: release,
            ..Default::default()
        };
        g.update(&c, 0.02);
        assert_eq!(leading(&g.data), !release);
        assert_eq!(g.data.wild.animals[0].hp, hp);
        assert!(g.data.wild.swings.is_empty());
    }
    assert_eq!(items::count(&g.data.bag, items::LEASH), 1);
}
