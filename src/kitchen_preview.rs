//! --cooking-preview：只在内存中造景；通过实际交互驱动进食、摇树和过夜。
use crate::{
    craft::Site, game::Game, input::Controls, inventory::Mode, items::Stack, kitchen, rest,
    village, world::Node,
};
use macroquad::prelude::*;

fn right(g: &mut Game, p: Vec2) {
    g.update(
        &Controls {
            right: true,
            right_held: true,
            pointer: g.origin() + p,
            ..Default::default()
        },
        0.05,
    );
}
fn prepare(g: &mut Game) {
    let d = &mut g.data;
    d.name = "青禾".into();
    d.time = 83.;
    d.selected = 0;
    d.world.nodes.retain(|n| n.p.distance(d.player) > 210.);
    d.world.nodes.push(Node {
        kind: 1,
        p: d.player + vec2(-97., 20.),
        cooldown: 0.,
    });
    d.world.built.clear();
    for (id, x, y) in [
        (292, 103., -7.),
        (1, -112., -81.),
        (18, 178., 50.),
        (18, 213., 50.),
    ] {
        d.world.built.push(Site {
            id,
            p: d.player + vec2(x, y),
            since: 0.,
            vertical: false,
            chest: vec![],
        });
    }
    d.world.fires = vec![d.player + vec2(32., -102.)];
    for (slot, id) in [293, 75, 8, 76, 4, 0, 292, 318].into_iter().enumerate() {
        d.bag[56 + slot] = Stack {
            id,
            n: 3,
            ..Default::default()
        };
    }
    kitchen::preview(d, Mode::Oven(0));
    kitchen::preview(d, Mode::Kitchen(0));
}
pub fn scene(g: &mut Game, f: u32) {
    match f {
        360 => {
            prepare(g);
            g.mode = Some(Mode::Oven(0));
        }
        362 => g.data.en = true,
        364 => {
            g.data.en = false;
            g.mode = Some(Mode::Kitchen(0));
        }
        366 => {
            g.mode = None;
            g.data.stats.hunger = 41.;
            right(g, g.data.player);
            for _ in 0..10 {
                g.update(
                    &Controls {
                        right_held: true,
                        ..Default::default()
                    },
                    0.05,
                );
            }
        }
        368 => {
            g.data.selected = 1;
            right(g, g.data.player + vec2(-97., -24.));
        }
        370 => {
            g.data.time = 148.;
            right(g, g.data.player + vec2(-112., -102.));
        }
        372 => {
            rest::input(
                &mut g.data,
                1,
                &Controls {
                    pressed: true,
                    pointer: vec2(758., 464.),
                    ..Default::default()
                },
            );
            g.mode = None;
            rest::tick(&mut g.data, 0.9);
        }
        374 => rest::tick(&mut g.data, 0.2),
        376 => rest::tick(&mut g.data, 1.),
        378 => {
            g.mode = Some(Mode::Bag);
            g.data.selected = 0;
        }
        380 => {
            g.mode = None;
            village::preview(g, 380);
        }
        _ => (),
    }
}
pub fn shot(f: u32) -> Option<&'static str> {
    Some(match f {
        361 => "oven.png",
        363 => "oven-en.png",
        365 => "camp-kitchen.png",
        367 => "eating.png",
        369 => "shake.png",
        371 => "sleep.png",
        373 => "night.png",
        375 => "dawn.png",
        377 => "morning.png",
        379 => "food-bag.png",
        382 => "chef.png",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stove_context_replaces_eating_and_sleep_cooks() {
        let mut g = Game::default();
        prepare(&mut g);
        for (mode, point) in [
            (Mode::Kitchen(0), g.data.world.fires[0]),
            (Mode::Oven(0), g.data.world.built[0].p),
            (Mode::Sleep(1), g.data.world.built[1].p),
        ] {
            g.mode = None;
            right(&mut g, point - vec2(0., 20.));
            assert!(g.mode == Some(mode));
            assert!(g.eating.is_none());
            assert!(g.station_matches());
        }
        let p = g.data.world.built[0].p;
        assert!(kitchen::display(&g.data, p).0);
        scene(&mut g, 372);
        scene(&mut g, 374);
        scene(&mut g, 376);
        assert_eq!(g.data.time, 220.);
        assert!(!kitchen::display(&g.data, p).0);
        right(&mut g, p);
        g.data.world.built[0].p.x += 1.;
        assert!(!g.station_matches());
    }
}
