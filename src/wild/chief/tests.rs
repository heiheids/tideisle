use super::*;

#[test]
fn measured_dungeon_curve() {
    // 无词条、药剂、羁绊和技能。按真实 15 个首领的血量、强度两端估算持续普攻时间。
    let mut d = Island::default();
    let mut counts = [0; 3];
    let mut seconds = [(f32::MAX, 0f32); 3];
    for isle in d.world.isles.clone() {
        let Some(p) = ruins::enter(&d.world, isle.p, isle.p) else {
            continue;
        };
        d.player = p;
        d.wild = Default::default();
        visit(&mut d);
        let room = ruins::at(&d.world, p).unwrap();
        let i = room.tier() as usize - 1;
        counts[i] += 1;
        let (xp, sword, suit, grade) =
            [(40, 226, 242, 0), (540, 230, 44, 1), (3290, 238, 48, 3)][i];
        d.record.xp = xp;
        let item = |id| items::Stack {
            id,
            n: 1,
            roll: gear::Roll {
                grade,
                mods: [0; 3],
            },
            ..Default::default()
        };
        d.bag[56 + d.selected] = item(sword);
        for (k, slot) in d.gear.iter_mut().take(4).enumerate() {
            *slot = item(suit + k);
        }
        let (hit, _, period) = gear::Loadout::current(&d).strike(&d);
        let dps = hit / period;
        let guard = gear::defense(&d);
        let boss = d.wild.animals.iter_mut().find(|a| a.rank == 2).unwrap();
        let first = 1 + 2 * i as u8;
        for n in 1..=6 {
            let old = boss.display_level();
            assert!((first..=first + 2).contains(&old));
            boss.rotate(n as f32 * LIFE, &d.world);
            assert_ne!(old, boss.display_level());
        }
        for (tier, roll) in [(first, 95), (first + 2, 105)] {
            boss.chief = Some(Chief {
                tier,
                born: 0.,
                armor: roll,
                power: roll,
            });
            let time = boss.max_hp() / (dps * boss.guard());
            seconds[i].0 = seconds[i].0.min(time);
            seconds[i].1 = seconds[i].1.max(time);
        }
        if counts[i] == 1 {
            eprintln!(
                "T{} Lv{} sword {sword}, hit {hit:.1}, DPS {dps:.1}, defense {guard:.3}",
                i + 1,
                d.record.level()
            );
        }
    }
    eprintln!("Continuous boss attack seconds: {seconds:?}");
    assert_eq!(counts, [6, 6, 3]);
    assert!(seconds[0].1 < 10. && seconds[1].1 < 13.);
    assert!(seconds[2].0 > seconds[1].0 && seconds[2].1 < 24.);
}

#[test]
fn strength_survives_reload_and_rotates_without_rewards() {
    let mut d = Island::default();
    let p = spawn::test_coast(&d);
    let mut a = spawn::create(&d, 10, p);
    a.rank = 2;
    a.chief = None;
    a.hp = 1.;
    a.rotate(40., &d.world);
    let tier = a.display_level();
    assert!((1..=9).contains(&tier));
    a.windup = Some((p, 520.1));
    a.stun = 550.;
    let mut a: Beast = serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
    a.rotate(519.99, &d.world);
    assert_eq!(a.display_level(), tier);
    assert_eq!(a.hp, 1.);
    d.wild.animals.push(a);
    d.wild.spawn = f32::MAX;
    d.time = 520.;
    d.player = vec2(4000., 4000.);
    tick(&mut d, 0.);
    let a = &d.wild.animals[0];
    assert_ne!(a.display_level(), tier);
    assert_eq!(a.hp, a.max_hp());
    assert!(a.windup.is_none() && a.stun == 0.);
    assert!(d.loot.is_empty() && d.record.kills == 0);
    for tier in 1..=9 {
        let c = Chief {
            born: 0.,
            tier,
            armor: 95,
            power: 95,
        };
        assert!(c.valid());
        if tier >= 8 {
            assert!(c.attack() > 2. && c.defense() > 3.5);
        }
    }
    assert!(
        !Chief {
            born: 0.,
            tier: 10,
            power: 100,
            armor: 100
        }
        .valid()
    );
}

#[test]
fn remote_budget_preserves_young_nearby_and_special_bosses() {
    let mut d = Island::default();
    let p = vec2(21000., 13000.);
    let mut a = spawn::create(&d, 10, p);
    a.rank = 2;
    a.chief = Chief::spawn(2, 0.);
    d.wild.animals = vec![a; spawn::SURFACE_CAP];
    d.time = LIFE - 1.;
    retire_remote(&mut d);
    assert_eq!(d.wild.animals.len(), spawn::SURFACE_CAP);
    d.online.push(p + Vec2::X * 5000.);
    d.wild.animals[0].p = d.online[0];
    d.wild.animals[1].strain = Some(Ice);
    d.wild.animals[2].chief = Chief::spawn(2, 1.);
    d.time = LIFE;
    retire_remote(&mut d);
    assert_eq!(d.wild.animals.len(), 3);
}

#[test]
fn snake_isolation_and_guaranteed_personal_weapons() {
    let mut d = Island::default();
    let s = *d.world.isles.iter().find(|s| s.special() == 1).unwrap();
    d.player = s.p;
    spawn::local(&mut d, false);
    for snake in [Jade, Sand, Coral] {
        assert!(d.wild.animals.iter().any(|a| a.strain == Some(snake)));
    }
    assert!(d.wild.animals.iter().all(|a| a.kind == 6));
    d.wild.animals.clear();
    d.player = s.p + Vec2::X * 1550.;
    d.time = 140.;
    spawn::replenish(&mut d);
    assert!(d.wild.animals.iter().all(|a| s.distance(a.p) > 0.));
    d.others.push(crate::save::Hero {
        present: true,
        ..Default::default()
    });
    for (strain, id) in [(Jade, 364), (Sand, 364), (Coral, 364), (Ice, 365)] {
        d.wild.animals.clear();
        d.loot.clear();
        d.others[0].loot.clear();
        let mut a = spawn::create(&d, if strain == Ice { 10 } else { 6 }, s.p);
        a.strain = Some(strain);
        a.rank = 2;
        a.habitat = strain.habitat();
        d.wild.animals.push(a);
        defeated(&mut d, 0);
        for loot in [&d.loot, &d.others[0].loot] {
            assert_eq!(loot[0].item.id, id);
            assert!(loot[0].item.roll.grade >= 3 && gear::valid(loot[0].item));
        }
    }
}

#[test]
fn ice_slam_shatters_and_applies_deep_chill() {
    let mut d = Island::default();
    d.player = d.world.isles.iter().find(|s| s.special() == 3).unwrap().p;
    populate(&mut d);
    populate(&mut d);
    assert_eq!(d.wild.animals.len(), 1);
    let a = &mut d.wild.animals[0];
    assert!(a.ice() && a.valid_chief());
    d.player = a.p;
    a.windup = Some((a.p, 0.));
    d.wild.spawn = f32::MAX;
    tick(&mut d, 0.);
    assert_eq!(d.stats.cold, 5.);
    assert_eq!(
        d.wild.animals[0].follow.unwrap().burst(d.time),
        Some((d.player, 0.))
    );
}
