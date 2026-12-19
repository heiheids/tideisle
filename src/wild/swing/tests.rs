use super::*;
use crate::{game::Game, input::Controls};

fn equip(id: usize) -> Island {
    let mut d = Island {
        wild: Wild::quiet(),
        ..Default::default()
    };
    d.bag[56 + d.selected] = items::Stack {
        id,
        n: 1,
        ..Default::default()
    };
    d.world.built.clear();
    d
}
#[test]
fn axes_hit_without_skills_or_weapon_attributes() {
    for id in [30, 34, 37] {
        let mut d = equip(id);
        preview(&mut d);
        let p = d.player + vec2(60., -22.);
        d.wild.animals.truncate(1);
        let a = &mut d.wild.animals[0];
        a.p = d.player + Vec2::X * 60.;
        a.kind = 0;
        a.hp = 300.;
        assert!(!gear::weapon(id));
        assert!(strike(&mut d, p, Some(true)).is_none());
        attack(&mut d, p).unwrap();
        let hit = &d.wild.swings[0];
        assert!(!hit.heavy);
        assert_eq!(hit.elements, [0; 3]);
        assert!(hit.procs.iter().all(|&n| n == 0));
        let damage = 300. - d.wild.animals[0].hp;
        assert!(damage > 0. && damage <= 20., "{id}: {damage}");
    }
}
#[test]
fn bow_shoots_empty_space_and_holds_while_strafing() {
    let mut g = Game {
        data: equip(225),
        ..Default::default()
    };
    let mut c = Controls {
        pressed: true,
        held: true,
        pointer: vec2(920., 353.),
        ..Default::default()
    };
    g.update(&c, 0.02);
    assert!(g.dest.is_none() && g.data.wild.hits.is_empty());
    let shot = &g.data.wild.swings[0];
    assert!(shot.length > 5000. && shot.dir.x > 0.99 && !shot.heavy);
    c.pressed = false;
    c.axis = Vec2::X;
    c.pointer = vec2(230., 353.);
    for _ in 0..30 {
        g.update(&c, 0.02);
    }
    assert!(g.moving && g.data.wild.swings.last().unwrap().dir.x < -0.99);
}
#[test]
fn nearest_inline_beyond_cursor_and_wall_clips_miss() {
    let mut d = equip(225);
    preview(&mut d);
    for (a, dist) in d.wild.animals.iter_mut().zip([1500., 1000., -100.]) {
        a.kind = 0;
        a.hp = 300.;
        a.p = d.player + Vec2::X * dist;
    }
    let aim = d.player + vec2(40., -22.);
    attack(&mut d, aim).unwrap();
    assert!(d.wild.animals[1].hp < 300.);
    assert_eq!(d.wild.animals[0].hp, 300.);
    d.time += 1.;
    d.world.built.push(crate::craft::Site {
        id: 5,
        since: 0.,
        p: d.player + Vec2::X * 320.,
        vertical: false,
        chest: Vec::new(),
    });
    attack(&mut d, aim).unwrap();
    assert_eq!(d.wild.hits.len(), 1);
    assert_eq!(d.wild.swings.last().unwrap().length, 297.);
}
#[test]
fn keyboard_attacks_without_click_and_does_not_move() {
    for id in 222..=225 {
        for heavy in [false, true] {
            let mut g = Game {
                data: equip(id),
                ..Default::default()
            };
            let keys = Controls {
                normal: true,
                heavy,
                pointer: vec2(140., 353.),
                ..Default::default()
            };
            g.update(&keys, 0.01);
            g.update(&keys, 0.01);
            assert!(g.dest.is_none() && !g.moving);
            assert_eq!(g.data.wild.swings.len(), 1);
            let event = &g.data.wild.swings[0];
            assert!(event.dir.x < -0.99 && event.heavy == heavy);
        }
    }
}
#[test]
fn all_skills_can_interrupt_basic_and_cannot_reset_by_switching() {
    for id in (222..=241).chain(360..=365) {
        let mut d = equip(id);
        preview(&mut d);
        d.wild.animals.truncate(1);
        let a = &mut d.wild.animals[0];
        a.hp = 10000.;
        a.kind = 5;
        a.p = d.player + Vec2::X * 72.;
        let aim = a.p - LIFT;
        attack(&mut d, aim).unwrap();
        strike(&mut d, aim, Some(true)).unwrap();
        assert_eq!(d.wild.hits.len(), 2, "{id}");
        assert!(d.wild.swings[1].heavy);
        let cd = d.heavy_until;
        assert!((1.0..=5.0).contains(&(cd - d.time)));
        d.bag[56 + d.selected].id = 222;
        d.time = d.wild.swing;
        assert_eq!(strike(&mut d, aim, Some(true)).unwrap(), "…");
        assert_ne!(attack(&mut d, aim).unwrap(), "…");
        d.others.push(crate::save::Hero::default());
        assert!(d.swap_hero(1));
        assert_eq!(d.heavy_until, 0.);
        assert!(d.swap_hero(1));
        assert_eq!(d.heavy_until, cd);
        d.time = cd;
        assert_ne!(strike(&mut d, aim, Some(true)).unwrap(), "…");
    }
}
#[test]
fn heavy_beats_normal_and_shares_clock() {
    for id in 222..=225 {
        let play = |heavy| {
            let mut d = equip(id);
            preview(&mut d);
            d.wild.animals.truncate(1);
            let a = &mut d.wild.animals[0];
            a.hp = 300.;
            a.kind = 0;
            a.p = d.player + Vec2::X * 75.;
            let aim = a.p - LIFT;
            let start = d.time;
            strike(&mut d, aim, Some(heavy)).unwrap();
            assert_eq!(attack(&mut d, aim).unwrap(), "…");
            (300. - d.wild.animals[0].hp, d.wild.swing - start)
        };
        let (hit, wait) = play(false);
        let (big, slow) = play(true);
        assert!(hit > 0. && big > hit && slow > wait);
    }
}
