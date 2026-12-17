//! 每座遗迹按四轮一组抽一次矿脉，固定在开匣前，重连、换人不会重抽。
use super::{Interior, slot};
use crate::{
    items,
    world::{OceanSeed, World},
};
use macroquad::prelude::*;

impl Interior {
    pub fn vein(&self, w: &World) -> bool {
        let run = w.runs[slot(&self.isle)];
        let p = self.isle.p;
        let salt = ((p.x.to_bits() as u64) << 32) | p.y.to_bits() as u64;
        let mut rng = OceanSeed(salt ^ u64::from(run / 4) ^ 0x54e3_dc92);
        run % 4 == (rng.unit() * 4.) as u32
    }
    pub(super) fn mineral(&self) -> items::Stack {
        items::Stack {
            id: self.isle.ore,
            n: 1,
            ..Default::default()
        }
    }
    pub(super) fn vein_hint(&self, en: bool) -> String {
        let name = items::name(self.isle.ore, en);
        if en {
            format!("Gear + rune + {name}")
        } else {
            format!("装备 + 符文 + {name}")
        }
    }
}

// 装饰不改变红色守卫封印；只在未开匣时显示。
pub(super) fn crystals(p: Vec2, t: f32) {
    for (dx, h) in [(-14., 14.), (13., 18.), (0., 25.)] {
        let a = p + vec2(dx, -42.);
        let tip = a + vec2(dx * 0.35, -h);
        let mid = a.lerp(tip, 0.58);
        for (side, col) in [(-1., 0x9bffed), (1., 0x329ebd)] {
            let edge = mid + Vec2::X * side * 7.;
            draw_triangle(a, edge, tip, Color::from_hex(col));
            draw_triangle(a, edge, a + Vec2::X * side * 5., Color::from_hex(0x277c95));
        }
        draw_circle(tip.x, tip.y, 1.7 + (t * 4. + dx).sin(), WHITE);
    }
}

#[test]
fn vein_cycle_and_private_pickup() {
    use crate::{
        loot, ruins,
        save::{Hero, Island},
    };
    let mut d = Island::default();
    let gate = d
        .world
        .isles
        .iter()
        .find_map(|i| ruins::enter(&d.world, i.p, i.p))
        .unwrap();
    let r = ruins::at(&d.world, gate).unwrap();
    let key = slot(&r.isle);
    let mut seen = [false; 4];
    for block in 0..256 {
        let mut n = 0;
        for j in 0..4 {
            d.world.runs[key] = 4 * block + j;
            if r.vein(&d.world) {
                n += 1;
                seen[j as usize] = true;
            }
        }
        assert_eq!(n, 1);
    }
    assert_eq!(seen, [true; 4]);
    while !r.vein(&d.world) {
        d.world.runs[key] += 1;
    }
    let r = ruins::at(&d.world, gate).unwrap();
    let p = r.vault();
    d.player = p;
    d.others.push(Hero {
        player: p,
        ..Default::default()
    });
    for _ in 0..2 {
        assert!(d.loot.is_empty());
        r.unlock(&mut d, p).unwrap();
        r.unlock(&mut d, p).unwrap();
        assert_eq!(d.loot.len(), 3);
        assert_eq!(d.loot[2].item, r.mineral());
        d.swap_hero(1);
    }
    let mut copy: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
    assert!(r.vein(&copy.world));
    let before = items::count(&copy.bag, r.isle.ore);
    for _ in 0..3 {
        loot::pickup(&mut copy).unwrap();
    }
    assert_eq!(items::count(&copy.bag, r.isle.ore), before + 1);
    assert_eq!(copy.others[0].loot.len(), 3);
    copy.time += 600.;
    loot::expire(&mut copy);
    assert!(copy.others[0].loot.is_empty());
}
