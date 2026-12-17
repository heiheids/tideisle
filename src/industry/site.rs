//! 与普通建筑共享格心和层级。面板和回收共用半开矩形，边界只属于一格。
use super::*;
use crate::{items, settlement};
pub fn placeable(id: usize) -> bool {
    (RUBBER_TREE..END).contains(&id)
}
pub fn pick(w: &World, p: Vec2) -> Option<usize> {
    w.factory.units.iter().position(|s| {
        let h = s.half();
        Rect::new(s.p.x - h, s.p.y - h, 2. * h, 2. * h).contains(p)
            && p.x < s.p.x + h
            && p.y < s.p.y + h
    })
}
pub fn can_place(d: &Island, id: usize, p: Vec2) -> bool {
    let w = &d.world;
    let h = half(id);
    if !placeable(id)
        || !p.is_finite()
        || p.abs().max_element() > crate::horizon::PASSAGE - 50.
        || settlement::snap(if h == 20. { 4 } else { 11 }, p) != p
        || d.water.fresh(p, d.time)
    {
        return false;
    }
    if id == RUBBER_TREE {
        return resources::can_plant(w, p);
    }
    if overlap(w, p, h)
        || settlement::occupied(w, p, h)
        || crate::village::reserved(w, p)
        || w.farmland
            .iter()
            .any(|a| (*a - p).abs().max_element() < h + 20.)
    {
        return false;
    }
    if w.nodes
        .iter()
        .any(|n| !matches!(n.kind, 4 | 7 | 8) && (n.p - p).abs().max_element() < h + 5.)
    {
        return false;
    }
    let e = h - 20.;
    d.rules.creative()
        || [-e, e].into_iter().all(|x| {
            [-e, e]
                .into_iter()
                .all(|y| w.distance(p + vec2(x, y)) < -12.)
        })
}
pub fn place(d: &mut Island, id: usize, p: Vec2) -> bool {
    if !can_place(d, id, p) {
        return false;
    }
    if id == RUBBER_TREE {
        return resources::plant(&mut d.world, p, d.time);
    }
    let mut unit = Unit::new(id, p);
    if id == BELT {
        unit.direction = d.belt_direction % 4;
    }
    d.world.factory.units.push(unit);
    true
}
pub fn recover(d: &mut Island, p: Vec2) -> Option<String> {
    let i = pick(&d.world, p)?;
    let u = &d.world.factory.units[i];
    let text = if u.p.distance(d.player) > 148. && !d.rules.creative() {
        ["请靠近机器", "Move closer"]
    } else if u.id == FARM {
        if tray::recover(d, i) {
            ["已收回种植盘和作物", "Tray and crops recovered"]
        } else {
            ["背包已满", "Bag full"]
        }
    } else if u.lube.n > 0
        || !u.returns.is_empty()
        || u.input.iter().chain(&u.output).any(|s| s.n > 0)
    {
        ["先取出设备内的物品", "Empty this unit first"]
    } else if !d.rules.creative() && !items::add(&mut d.bag, u.id, 1) {
        ["背包已满", "Bag full"]
    } else {
        d.world.factory.units.swap_remove(i);
        ["已回收设施", "Unit recovered"]
    };
    Some(text[d.en as usize].into())
}
pub fn road(w: &World, p: Vec2) -> bool {
    pick(w, p).is_some_and(|i| w.factory.units[i].id == ROAD)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn belt_heading_follows_the_builder_not_the_island() {
        let mut d = Island {
            rules: crate::rules::Mode::Creative,
            belt_direction: 2,
            ..Default::default()
        };
        d.others.push(Default::default());
        let vacant = |d: &Island| {
            (1..100)
                .map(|x| vec2(40. * x as f32, 0.))
                .find(|&p| can_place(d, BELT, p))
                .unwrap()
        };
        for (seat, id, expected) in [(0, BELT, 2), (1, BELT, 0), (1, PIPE, 0), (1, BELT, 3)] {
            assert!(d.swap_hero(seat));
            let p = vacant(&d);
            assert!(place(&mut d, id, p));
            assert_eq!(d.world.factory.units.last().unwrap().direction, expected);
            if seat == 1 && id == BELT && expected == 0 {
                // 访客实际点面板旋转房主的第一段带子，不能改变房主的下次铺设方向。
                let turn = crate::input::Controls {
                    pointer: vec2(925., 60.),
                    pressed: true,
                    ..Default::default()
                };
                assert!(!panel::update(&mut d, 0, &turn));
                assert_eq!(d.world.factory.units[0].direction, 3);
            }
            assert!(d.swap_hero(seat));
            assert_eq!(d.belt_direction, 2);
        }
        let bytes = serde_json::to_vec(&d).unwrap();
        let mut loaded: Island = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(loaded.belt_direction, 2);
        assert!(loaded.swap_hero(1));
        assert_eq!(loaded.belt_direction, 3);
    }
}
