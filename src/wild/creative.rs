//! 创造模式回归测试。不替换掉落和结算；只布置确定的目标和站位。
use super::*;
use crate::{game::Game, input::Controls, rules::Mode, shore};

/// 在同一条外岛岸线两侧布置水上角色与陆地首领，供单机与 TCP 共用。
pub(crate) fn coast(d: &mut Island) -> (Vec2, Vec2) {
    d.time = 180.; // 夜间高潮，地表首领尚未在晨曦中消散。
    let sea = d
        .world
        .isles
        .iter()
        .flat_map(|s| (0..900).map(move |x| s.p + Vec2::X * x as f32))
        .find(|&p| {
            let boss = p - Vec2::X * 80.;
            d.world.distance(p) > 28.
                && d.world.distance(boss) < -12.
                && !spawn::protected(&d.world, boss)
                && !d.water.fresh(boss, d.time)
        })
        .unwrap();
    let p = sea - Vec2::X * 80.;
    preview(d);
    d.wild.spawn = 1000.;
    d.wild.animals.truncate(1);
    let a = &mut d.wild.animals[0];
    a.p = p;
    assert!(!shore::land(&d.world, sea, d.time));
    assert!(shore::land(&d.world, p, d.time));
    (sea, p - Vec2::Y * a.size() * 0.34)
}
fn weapon(id: usize) -> items::Stack {
    items::Stack {
        id,
        n: 1,
        ..Default::default()
    }
}
#[test]
fn creative_stops_at_fence_but_still_walks_and_saves_at_sea() {
    let mut g = Game::default();
    g.data.rules = Mode::Creative;
    g.data.id = 99;
    g.data.name = "Sail".into();
    g.data.world.built.push(crate::craft::Site {
        id: 256,
        p: g.data.player + Vec2::X * 26.,
        since: 0.,
        vertical: false,
        chest: vec![],
    });
    assert_eq!(items::count(&g.data.bag, 26), 0);
    assert!(shore::land(&g.data.world, g.data.player, 0.));
    let walk = Controls {
        axis: Vec2::X,
        ..Default::default()
    };
    let before = g.data.player;
    g.update(&walk, 0.05);
    assert_eq!(g.data.player, before);
    g.data.world.built.pop();
    for _ in 0..26 {
        let old = g.data.player;
        g.update(&walk, 0.05);
        assert!(g.data.player.x > old.x + 20.);
    }
    let sea = g.data.player;
    assert!(g.data.world.distance(sea) > 100.);
    let mut loaded: Island = serde_json::from_slice(&serde_json::to_vec(&g.data).unwrap()).unwrap();
    assert!(crate::save::valid(&loaded));
    loaded.time = 60.;
    shore::tick(&mut loaded);
    assert_eq!(loaded.player, sea);
    loaded.rules = Mode::Survival;
    assert!(!crate::save::valid(&loaded));
    // 涨潮回退只在距岸 96 以内可观察，深海原地不动不能证明豁免。
    let (near, _) = coast(&mut loaded);
    loaded.player = near;
    loaded.rules = Mode::Creative;
    shore::tick(&mut loaded);
    assert_eq!(loaded.player, near);
    loaded.rules = Mode::Survival;
    shore::tick(&mut loaded);
    assert_ne!(loaded.player, near);
}
#[test]
fn creative_weapon_not_fists_or_pulse() {
    let mut d = Island::default();
    let (sea, target) = coast(&mut d);
    d.player = sea;
    d.selected = 0;
    d.bag[56] = weapon(222);
    let full = d.wild.animals[0].hp;
    attack(&mut d, target);
    assert_eq!(d.wild.animals[0].hp, full);
    assert!(pulse::cast(&mut d).is_none());
    d.rules = Mode::Creative;
    pulse::cast(&mut d);
    let after = d.wild.animals[0].hp;
    assert!(after > 0. && after < full);
    d.bag[56] = Default::default();
    attack(&mut d, target);
    let hp = d.wild.animals[0].hp;
    assert!(hp > 0. && hp < after);
    d.bag[56] = weapon(222);
    attack(&mut d, target);
    assert_eq!(d.wild.animals[0].hp, hp);
    d.time += 1.;
    attack(&mut d, target);
    assert!(d.wild.animals.is_empty());
    assert_eq!(d.wild.hits.last().unwrap().damage, hp);
}
#[test]
fn creative_every_weapon_on_real_outer_boss() {
    let mut d = Island {
        rules: Mode::Creative,
        ..Default::default()
    };
    d.player = d
        .world
        .isles
        .iter()
        .filter(|s| s.ore >= 16)
        .find_map(|s| ruins::enter(&d.world, s.p, s.p))
        .unwrap();
    visit(&mut d);
    let boss = d
        .wild
        .animals
        .iter()
        .find(|a| a.rank == 2 && a.level == 12)
        .unwrap()
        .clone();
    d.player = boss.p + Vec2::X * 28.;
    d.selected = 5;
    for id in (222..=241).chain(360..=365) {
        d.bag[61] = weapon(id);
        d.time += 1.;
        d.wild.animals = vec![boss.clone()];
        d.loot.clear();
        d.record = Default::default();
        attack(&mut d, boss.p - Vec2::Y * boss.size() * 0.34).unwrap();
        assert!(d.wild.animals.is_empty(), "weapon {id}");
        assert_eq!(d.wild.hits.last().unwrap().damage, boss.hp);
        assert_eq!(d.record.kills, 1);
        assert_eq!(d.record.bosses[boss.kind - 10], 1);
        assert!(d.record.xp > 0);
        assert!(d.loot.iter().any(|drop| drop.item.id == crate::travel::GEM));
        assert!(d.loot.len() >= 2 && d.loot.iter().all(|drop| drop.expires == d.time + 600.));
    }
}
