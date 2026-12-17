//! 固定首领厅场景走真实命中流程，不依赖野外刷新或装备随机数。
use super::*;

fn chamber() -> (Island, Vec2) {
    let mut d = Island::default();
    d.player = d
        .world
        .isles
        .iter()
        .find_map(|v| ruins::enter(&d.world, v.p, v.p))
        .unwrap();
    visit(&mut d);
    let room = ruins::at(&d.world, d.player).unwrap();
    let center = room.offset + room.plan.guards.iter().find(|g| g.rank == 2).unwrap().p;
    d.time = 10.;
    d.wild.animals.truncate(1);
    let a = &mut d.wild.animals[0];
    a.kind = 5;
    a.p = center;
    a.hp = 1000.;
    a.rank = 0;
    // 距主目标 95，侧方 75 的目标在扇形范围外；正前方 20 的目标恰在剑的边界。
    d.player = center - vec2(95., 0.);
    (d, center)
}

fn equip(d: &mut Island, id: usize, mods: [u8; 3]) {
    d.bag[56 + d.selected] = items::Stack {
        id,
        n: 1,
        reforges: 0,
        roll: gear::Roll { grade: 4, mods },
    };
}

#[test]
fn innate_effects_survive_empty_sockets_and_last_tick_kills_only_once() {
    for id in [364, 365] {
        let (mut d, p) = chamber();
        equip(&mut d, id, [0; 3]);
        let aim = p - vec2(0., d.wild.animals[0].size() * 0.34);
        attack(&mut d, aim).unwrap();
        if id == 365 {
            assert_eq!(d.wild.animals[0].chill, d.time + crate::combat::chill(4));
            strike(&mut d, aim, Some(true)).unwrap();
            assert_eq!(d.wild.animals[0].chill, d.time + crate::combat::chill(5));
        } else {
            let hit = 1000. - d.wild.animals[0].hp;
            assert!(hit > 0.);
            d.wild.animals[0].hp = hit * 0.25;
            d.time += 2.;
            assert!(venom::tick(&mut d).is_none());
            d.time += 1.;
            assert!(venom::tick(&mut d).is_some());
            assert!(d.wild.animals.is_empty());
            assert!(venom::tick(&mut d).is_none());
        }
    }
}

#[test]
fn chill_keeps_longest_expiry_across_heroes() {
    let (mut d, p) = chamber();
    let cursor = p - vec2(0., d.wild.animals[0].size() * 0.34);
    equip(&mut d, 238, [40, 0, 0]);
    attack(&mut d, cursor);
    let end = d.wild.animals[0].chill;
    assert!((end - 11.27).abs() < 0.001);
    d.others.push(crate::save::Hero {
        player: d.player,
        ..Default::default()
    });
    assert!(d.swap_hero(1));
    d.wild.swap_clock(&mut 0., &mut 0.);
    equip(&mut d, 238, [36, 0, 0]);
    d.time = 10.1;
    attack(&mut d, cursor);
    assert_eq!(d.wild.hits.len(), 2);
    assert_eq!(d.wild.animals[0].chill, end);
    d.time = 11.;
    attack(&mut d, cursor);
    assert!((d.wild.animals[0].chill - 11.51).abs() < 0.001);
}

#[test]
fn overlapping_blast_splash_and_chain_hit_once() {
    for id in 222..=241 {
        for rank in 1..=5 {
            let (mut d, p) = chamber();
            let a = d.wild.animals[0].clone();
            let radius = 67. + 9. * rank as f32;
            // 沿攻击方向的近目标可能同时被基础范围和爆炎覆盖，侧方目标卡在爆炎边界外。
            for offset in [vec2(20., 0.), vec2(0., radius - 1.), vec2(0., radius)] {
                d.wild.animals.push(Beast {
                    p: p + offset,
                    ..a.clone()
                });
            }
            equip(&mut d, id, [35, 35 + rank, 40 + rank]);
            let dmg = gear::Loadout::current(&d).strike(&d).0;
            attack(&mut d, p - vec2(0., a.size() * 0.34));
            let blast = 0.35 + 0.075 * rank as f32;
            // 锤普攻只覆盖 108，115 处由爆炎波及，不再越过显示边界。
            let splash = [0.56f32, 0.8, 0., 0.][(id - 222) % 4];
            assert_eq!(d.wild.hits.len(), 4);
            for (i, ratio) in [1., blast.max(splash), blast, 0.64].into_iter().enumerate() {
                let b = &d.wild.animals[i];
                let h = &d.wild.hits[i];
                assert_eq!(h.at, b.p);
                assert_eq!(h.arc, i == 3);
                assert!((1000. - b.hp - dmg * ratio).abs() < 0.001);
                assert!((b.chill - d.time - 0.32 - 0.19 * rank as f32).abs() < 0.001);
            }
        }
    }
}

#[test]
fn chain_progression_all_styles_and_tiers() {
    let (mut d, center) = chamber();
    d.player = center + vec2(-180., -60.);
    let offsets = [(-90., -60.), (-90., 70.), (40., 70.), (40., -60.)];
    // 让次目标都在基础攻击形状外，保留第二次跳跃的转角。
    let positions = offsets.map(|(x, y)| center + vec2(x, y));
    let mut target = d.wild.animals[0].clone();
    target.kind = 5;
    target.hp = 1000.;
    let cursor = positions[0] - vec2(0., target.size() * 0.34);
    for id in 222..=241 {
        let mut last = 0.;
        for (rank, expected) in [
            [0, 0, 0],
            [48, 0, 0],
            [52, 0, 0],
            [56, 46, 0],
            [60, 50, 0],
            [64, 54, 44],
        ]
        .into_iter()
        .enumerate()
        {
            d.wild.animals = positions
                .map(|p| Beast {
                    p,
                    ..target.clone()
                })
                .to_vec();
            d.wild.hits.clear();
            d.wild.swing = 0.;
            d.bag[56 + d.selected] = items::Stack {
                id,
                n: 1,
                reforges: 0,
                roll: gear::Roll {
                    grade: 4,
                    mods: [if rank == 0 { 0 } else { 30 + rank as u8 }, 0, 0],
                },
            };
            let damage = gear::Loadout::current(&d).strike(&d).0;
            attack(&mut d, cursor);
            let hits = &d.wild.hits;
            assert_eq!(hits.len(), 1 + rank.div_ceil(2), "id={id} rank={rank}");
            assert_eq!(hits[0].damage, damage);
            for (i, h) in hits.iter().skip(1).enumerate() {
                assert!(h.arc);
                assert!((h.damage / damage * 100. - expected[i] as f32).abs() < 0.001);
            }
            let total = hits.iter().map(|h| h.damage).sum::<f32>();
            assert!(total > last);
            last = total;
        }
    }
}
