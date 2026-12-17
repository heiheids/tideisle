//! 远洋验收场景。用实际生成、绘制和交易路径，不调用玩家存档读写。
use crate::{
    game::Game,
    gear, horizon,
    input::Controls,
    inventory::{Inventory, Mode},
    items::Stack,
    village, wild,
};
use macroquad::prelude::*;

pub fn scene(g: &mut Game, inv: &mut Inventory, f: u32) {
    let d = &mut g.data;
    if f == 390 {
        rand::srand(124);
        d.name = "云帆".into();
        d.time = 45.;
        for (i, id) in (360..=365).enumerate() {
            d.bag[56 + i] = Stack {
                id,
                n: 1,
                roll: gear::roll(id, true),
                reforges: i as u8,
            };
        }
        let tree = d.world.orchard.iter_mut().find(|t| t.fruit == 319).unwrap();
        tree.left = 0.;
        d.player = tree.p + vec2(72., 36.);
    }
    if matches!(f, 393 | 396 | 399) {
        d.wild = Default::default();
        let special = ((f - 390) / 3) as u8;
        d.player = d
            .world
            .isles
            .iter()
            .find(|s| s.special() == special)
            .unwrap()
            .p;
        wild::preview_isle(d);
    }
    if f == 402 {
        d.player = vec2(horizon::PASSAGE - 84., 60.);
        d.rules = crate::rules::Mode::Creative;
    }
    if f == 405 {
        d.player = Vec2::ZERO;
        d.rules = Default::default();
    }
    d.en = f == 405;
    if f == 415 {
        let i = village::towns(&d.world).next().unwrap();
        d.player = d.world.isles[i].p;
        d.selected = 5;
        let m = Mode::Trade(i, 2);
        g.mode = Some(m);
        inv.update(
            d,
            m,
            &Controls {
                pressed: true,
                pointer: vec2(960., 650.),
                ..Default::default()
            },
        );
    }
    if f == 417 {
        g.mode = None;
    }
}
/// 用真实的「显示全图」和「定位自己」操作验证总览避让与近景命中。
pub fn chart(map: &mut crate::maps::Maps, d: &mut crate::save::Island, f: u32) {
    d.rules = crate::rules::Mode::Creative;
    if f == 418 {
        *map = Default::default();
        map.open(d);
    } else {
        d.player = d
            .world
            .isles
            .iter()
            .enumerate()
            .find(|(i, _)| crate::ruins::theme(&d.world, *i).is_some())
            .unwrap()
            .1
            .p;
    }
    map.update(
        d,
        &Controls {
            pressed: true,
            pointer: if f == 418 {
                vec2(1040., 279.)
            } else {
                vec2(640., 73.)
            },
            ..Default::default()
        },
        true,
    );
}

pub fn shot(f: u32) -> Option<&'static str> {
    Some(match f {
        392 => "apple.png",
        395 => "snakes.png",
        398 => "forest.png",
        401 => "iceberg.png",
        404 => "mist.png",
        405 => "chart-en.png",
        406 => "ocean.png",
        407 => "navigate.png",
        410 => "island-guide.png",
        414 => "mini-route.png",
        413 => "yield.png",
        416 => "smith.png",
        417 => "backup.png",
        418 => "overview-dungeons.png",
        419 => "large-dungeon.png",
        _ => return None,
    })
}
