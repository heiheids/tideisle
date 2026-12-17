//! --season-preview：通过正常进房、首领 AI 和按键结算截取固定时间点，不依赖渲染帧率。
use crate::{biome::Biome, game::Game, gear, input::Controls, items, ruins, wild, world::World};
use macroquad::prelude::*;
#[test]
fn both_seasonal_encounters_have_two_outcomes() {
    let mut g = Game::default();
    for start in [213, 216, 219, 222] {
        scene(&mut g, start);
        let before = g.data.stats.hp;
        scene(&mut g, start + 1);
        assert_eq!(g.data.stats.hp, before);
        assert!(g.data.wild.hits.iter().any(|h| h.interrupt));
        scene(&mut g, start + 2);
        assert!(g.data.stats.hp < before);
        assert!(g.data.wild.hits.iter().any(|h| h.damage < 0.));
        if start >= 219 {
            assert!(g.data.wild.guard_burst(g.data.time));
        }
    }
}
#[test]
fn guards_show_release_even_when_evaded() {
    let mut g = Game::default();
    for frame in [219, 222] {
        scene(&mut g, frame);
        let hp = g.data.stats.hp;
        let start = g.data.player;
        for _ in 0..150 {
            g.update(
                &Controls {
                    axis: Vec2::Y,
                    ..Default::default()
                },
                0.01,
            );
            if g.data.wild.guard_burst(g.data.time) {
                break;
            }
        }
        assert!(g.data.wild.guard_burst(g.data.time));
        assert!(g.data.player.distance(start) > 91.);
        assert_eq!(g.data.stats.hp, hp);
    }
}
#[test]
fn moving_pulse_interrupts_both_flanks() {
    let mut g = Game::default();
    for start in [225, 228] {
        scene(&mut g, start);
        assert!(g.data.wild.pair_ready());
        let p = g.data.player;
        let hp = g.data.stats.hp;
        scene(&mut g, start + 1);
        assert!(g.data.player.y > p.y + 10.);
        assert_eq!(g.data.wild.hits.iter().filter(|h| h.interrupt).count(), 2);
        for _ in 0..60 {
            g.update(&Controls::default(), 0.01);
        }
        assert_eq!(g.data.stats.hp, hp);
        scene(&mut g, start + 2);
        assert!(g.data.stats.hp < hp);
    }
}
pub fn scene(g: &mut Game, frame: u32) {
    *g = Game::default();
    let d = &mut g.data;
    d.character = 2;
    d.name = "青禾".into();
    d.world = World::seeded(73);
    d.time = 22.;
    d.bag[56] = items::Stack {
        id: 222,
        n: 1,
        reforges: 0,
        roll: gear::Roll {
            grade: 4,
            mods: [35, 40, 45],
        },
    };
    d.selected = 0;
    let biome = if (frame - 213) % 6 < 3 {
        Biome::Snow
    } else {
        Biome::Grove
    };
    let gate = d
        .world
        .isles
        .iter()
        .filter(|i| i.biome == biome)
        .find_map(|i| ruins::enter(&d.world, i.p, i.p))
        .unwrap();
    let r = ruins::at(&d.world, gate).unwrap();
    let boss = r.offset + r.plan.guards.iter().find(|g| g.rank == 2).unwrap().p;
    d.player = boss + vec2(72., 20.);
    wild::visit(d);
    d.wild.preview_strength(d.time);
    let guard = frame >= 219;
    if guard {
        d.wild.preview_guard();
    }
    let steps = if frame >= 225 {
        d.player = boss;
        d.wild.preview_pair(boss, d.time);
        48
    } else if guard {
        110
    } else {
        80
    };
    for _ in 0..steps {
        g.update(&Controls::default(), 0.01);
    }
    match frame % 3 {
        0 => (),
        1 => {
            for i in 0..12 {
                g.update(
                    &Controls {
                        axis: Vec2::Y,
                        tide: i == 0,
                        pulse: i == 0,
                        ..Default::default()
                    },
                    0.01,
                );
            }
        }
        _ => {
            // 两种首领前摇时长不同，以实际受击为准，不把预警误截为释放。
            let hp = g.data.stats.hp;
            for _ in 0..160 {
                g.update(&Controls::default(), 0.01);
                if g.data.stats.hp < hp {
                    break;
                }
            }
            for _ in 0..7 {
                g.update(&Controls::default(), 0.01);
            }
        }
    }
}
