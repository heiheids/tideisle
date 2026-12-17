//! 临时岛不写入永久地形或海图。用游戏时间计时，切角色不能重置宝箱。
use crate::{items, save::Island, ui::Ui};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Treasure {
    center: Option<Vec2>,
    expires: f32,
    claimed: bool,
    day: u32,
}
impl Treasure {
    pub fn valid(&self) -> bool {
        self.center.is_none_or(|p| p.is_finite()) && self.expires.is_finite()
    }
    pub fn land(&self, p: Vec2) -> bool {
        self.center.is_some_and(|q| p.distance(q) < 86.)
    }
}
pub fn tick(d: &mut Island, view: Rect) {
    let t = &mut d.treasure;
    if d.time >= t.expires {
        t.center = None;
    }
    let day = ((d.time + 80.) / 240.) as u32;
    if day <= t.day {
        return;
    }
    t.day = day;
    if t.center.is_some() || rand::gen_range(0, 15) != 0 {
        return;
    }
    // 按本帧可见矩形把候选点移到画外，额外预留岛屿半径和角色脚底偏移。
    for _ in 0..48 {
        let dir = Vec2::from_angle(rand::gen_range(0., std::f32::consts::TAU));
        let edge = (vec2(view.w, view.h) * 0.5 + Vec2::splat(114.)) / dir.abs();
        let p = d.player + dir * (edge.min_element().max(850.) + rand::gen_range(0., 200.));
        if p.abs().max_element() < crate::horizon::PASSAGE - 120.
            && d.world.distance(p) > 150.
            && d.world
                .built
                .iter()
                .all(|s| s.id == crate::settlement::VACANT || s.p.distance(p) > 160.)
        {
            t.center = Some(p);
            t.expires = d.time + 600.;
            t.claimed = false;
            break;
        }
    }
}
pub fn claim(d: &mut Island, p: Vec2) -> Option<String> {
    let t = &mut d.treasure;
    let q = t.center?;
    if t.claimed || p.distance(q) > 48. {
        return None;
    }
    let msg = if d.player.distance(q) > 110. {
        ["请走近宝箱", "Move closer"]
    } else {
        let mut b = d.bag.clone();
        if items::add(&mut b, 77, 1) && items::add(&mut b, 24, 2) {
            d.bag = b;
            t.claimed = true;
            ["远古珍珠 ×1 · 合金 ×2", "Ancient pearl ×1 · Alloy ×2"]
        } else {
            ["背包已满", "Bag full"]
        }
    };
    Some(msg[d.en as usize].into())
}
pub fn draw(d: &Island, o: Vec2, u: &Ui) {
    if let Some(p) = d.treasure.center {
        let q = o + p;
        for (r, c) in [
            (94., 0x73dec8),
            (89., 0xf6d690),
            (73., 0x9cc66c),
            (62., 0x78ac64),
        ] {
            draw_circle(q.x, q.y, r, Color::from_hex(c));
        }
        for i in 0..8 {
            let a = q + Vec2::from_angle(i as f32 * 0.8) * 60.;
            u.icon(if i % 2 == 0 { 8 } else { 6 }, a, 30.);
        }
        if !d.treasure.claimed {
            u.icon(60, q, 62.);
        }
    }
}

#[test]
fn single_claim_persists_until_expiry() {
    let mut d = Island::default();
    let p = d.player;
    d.treasure = Treasure {
        center: Some(p),
        expires: 600.,
        ..Default::default()
    };
    d.bag.fill(items::Stack {
        id: 7,
        n: 100,
        ..Default::default()
    });
    claim(&mut d, p);
    assert!(!d.treasure.claimed);
    d.bag.fill(Default::default());
    claim(&mut d, p);
    let mut d: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
    assert!(claim(&mut d, p).is_none());
    assert_eq!(items::count(&d.bag, 77), 1);
    d.time = 600.;
    d.treasure.day = 2;
    tick(&mut d, crate::viewport::bounds());
    assert!(!d.treasure.land(p));
}
