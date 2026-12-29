//! 中键只读取画面命中对象；物品由房主按世界状态生成，不删除原对象。
use super::*;
use crate::{industry, settlement};
fn block(id: usize) -> usize {
    match id {
        4 => 4,
        0..=10 => 52 + id,
        12 => 8,
        13..=16 => id + 54,
        19..=21 => id + 403,
        settlement::BERRIES => 75,
        _ => id,
    }
}
fn target(d: &Island, p: Vec2) -> Option<Stack> {
    let w = &d.world;
    let item = |id| {
        Some(Stack {
            id,
            ..Default::default()
        })
    };
    if let Some(i) = crate::lighting::hit(d, p) {
        return item(w.lights[i].id);
    }
    if let Some(drop) = crate::loot::clicked(d, p) {
        return Some(drop.item);
    }
    if let Some(h) = settlement::hit(w, p) {
        return item(block(h.id));
    }
    if let Some(crop) = industry::tray::sample(w, p) {
        return item(crop);
    }
    if let Some(i) = industry::pick(w, p) {
        return item(w.factory.units[i].id);
    }
    if let Some(&(_, id)) = d.strand.finds.iter().find(|(q, _)| q.distance(p) < 19.) {
        return item(id);
    }
    if let Some(id) = industry::sample(w, p, d.time) {
        return item(id);
    }
    if let Some(n) = w
        .nodes
        .iter()
        .filter(|n| n.cooldown <= 0.)
        .filter(|n| {
            if matches!(n.kind, 339..=345 | items::CLAY_ORE) {
                let v = n.p - p;
                return v.x.abs() < 40. && (-9. ..51.).contains(&v.y);
            }
            let h = match n.kind {
                0 | 1 => 96.,
                2 | 3 | 9..=17 => 40.,
                _ => 12.,
            };
            let v = n.p - p;
            v.x.abs() <= if h > 50. { 38. } else { 21. } && (-10.0..=h).contains(&v.y)
        })
        .max_by(|a, b| a.p.y.total_cmp(&b.p.y))
    {
        return item(match n.kind {
            0 | 1 => w.fruit_tree(n.p).map_or(8, |t| t.sapling()),
            2 => 75,
            3 => 1,
            4 => 5,
            5 => 2,
            7 => 6,
            8 => 7,
            id => id,
        });
    }
    if let Some(s) = w
        .built
        .iter()
        .find(|s| settlement::floor(s.id) && (p - s.p).abs().max_element() < settlement::half(s.id))
    {
        return item(s.id);
    }
    w.fill_at(p).and_then(|i| item(w.fill_item(i)))
        .or_else(|| industry::cable_at(w, p).and_then(|_| item(industry::catalog::CABLE)))
}
pub(crate) fn copy(d: &mut Island, s: Stack, full: bool) -> bool {
    if !d.rules.creative() || s.id >= items::LIMIT {
        return false;
    }
    if s.n > 0 && crate::gear::unique(s.id) {
        return items::put(&mut d.bag, Stack { n: 1, ..s });
    }
    items::add(
        &mut d.bag,
        s.id,
        if full { items::stack_limit(s.id) } else { 1 },
    )
}
impl Game {
    pub(super) fn sample(&mut self, p: Vec2, c: &Controls) {
        let full = c.shift;
        let hit = if let Some(i) = c.sample_slot.filter(|&i| i < 8).or_else(|| {
            (c.viewport == Vec2::ZERO)
                .then(|| (0..8).find(|&i| crate::hud::cell_in(i, c.visible()).contains(c.pointer)))
                .flatten()
        }) {
            let slot = self.data.bag[56 + i];
            (slot.n > 0).then_some(slot)
        } else {
            target(&self.data, p)
        };
        if let Some(s) = hit {
            if copy(&mut self.data, s, full) {
                self.say(
                    format!(
                        "{} +{}",
                        items::name(s.id, self.data.en),
                        if full { items::stack_limit(s.id) } else { 1 }
                    ),
                    Cue::Pickup,
                );
            } else {
                self.warn("背包空间不足", "Bag full");
            }
        }
    }
}

#[test]
fn creative_sampler_follows_rocks_and_rubber_growth() {
    let mut d = Island::default();
    d.world.nodes.clear();
    d.time = 22.;
    crate::industry::rubber_preview(&mut d.world, d.time);
    let crown = vec2(-77., -135.);
    assert!(target(&d, crown).is_none());
    d.time += 100.;
    assert_eq!(
        target(&d, crown).unwrap().id,
        industry::catalog::RUBBER_TREE
    );
    d.world.nodes.push(crate::world::Node {
        p: vec2(0., 65.),
        kind: 343,
        cooldown: 0.,
    });
    assert_eq!(target(&d, vec2(20., 26.)).unwrap().id, 343);
    d.world.nodes[0].kind = items::CLAY_ORE;
    assert_eq!(target(&d, vec2(20., 26.)).unwrap().id, items::CLAY_ORE);
    let p = vec2(0., 40.);
    d.world.factory.units.push(industry::Unit::new(industry::catalog::CABLE, p));
    assert_eq!(target(&d, p).unwrap().id, items::CLAY_ORE);
    d.world.nodes.clear();
    assert_eq!(target(&d, p).unwrap().id, industry::catalog::CABLE);
}
