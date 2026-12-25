//! 地面火把与悬浮灯共享光源和回收逻辑。灯具坐标独立于固体建筑和地板。
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
pub const TORCH: usize = crate::industry::catalog::END;
pub const FLOAT: usize = TORCH + 1;
pub const RANGE_GAIN: f32 = 3.0;
const RANGE_SCALE: f32 = 4.0 * RANGE_GAIN;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Light {
    pub p: Vec2,
    pub id: usize,
}

use crate::{game::Game, input::Controls, items, save::Island, sound::Cue, ui::Ui, world::World};
pub fn lamp(id: usize) -> bool {
    matches!(id, TORCH | FLOAT)
}
pub fn radius(id: usize) -> f32 {
    if id == FLOAT {
        225. * RANGE_SCALE
    } else {
        116. * RANGE_SCALE
    }
}
pub fn lit(w: &World, p: Vec2) -> bool {
    w.lights
        .iter()
        .any(|l| l.p.distance_squared(p) < radius(l.id).powi(2))
}
fn inside(p: Vec2) -> bool {
    p.is_finite() && p.abs().max_element() <= crate::world::LIMIT
}
pub fn valid(w: &World) -> bool {
    w.lights.iter().all(|l| {
        inside(l.p) && lamp(l.id) && (l.id == FLOAT || l.p == crate::settlement::snap(TORCH, l.p))
    })
}
/// 灯具独立于建筑层，火把只检查脚下极小区域，不影响通行和铺装。
pub fn fits(d: &Island, id: usize, p: Vec2) -> bool {
    inside(p)
        && (id == FLOAT
            || ((d.rules.creative() || d.world.walkable(p))
                && !crate::settlement::occupied(&d.world, p, 3.)
                && !crate::industry::overlap(&d.world, p, 3.)
                && !d.world.lights.iter().any(|l| l.id == TORCH && l.p == p)))
}
fn center(l: &Light, t: f32) -> Vec2 {
    if l.id == FLOAT {
        l.p + vec2(2. * (t * 1.2).sin(), -13. + 4. * (t * 1.7).sin())
    } else {
        l.p - Vec2::Y * 10.
    }
}
pub fn hit(d: &Island, p: Vec2) -> Option<usize> {
    d.world
        .lights
        .iter()
        .rposition(|l| center(l, d.time).distance(p) < 19. || l.p.distance(p) < 9.)
}
/// 房主只保留被拖灯的坐标和抓取偏移，避免其他玩家回收后误挪另一盏。
pub fn gesture(g: &mut Game, c: &Controls, p: Vec2) -> bool {
    if !c.held || c.pressed {
        g.drag_light = None;
    }
    if !c.visible().contains(c.pointer) || !inside(p) {
        return false;
    }
    if let Some((from, offset)) = g.drag_light {
        if let Some(l) = g
            .data
            .world
            .lights
            .iter_mut()
            .find(|l| l.id == FLOAT && l.p == from)
        {
            if inside(p + offset) {
                l.p = p + offset;
                g.drag_light = Some((l.p, offset));
            }
            return true;
        }
        g.drag_light = None;
    }
    if !c.pressed {
        return false;
    }
    let Some(i) = hit(&g.data, p) else {
        return false;
    };
    let l = &g.data.world.lights[i];
    if c.shift {
        if g.data.rules.creative() || items::add(&mut g.data.bag, l.id, 1) {
            g.data.world.lights.remove(i);

            g.cue = Some(Cue::Pickup);
        } else {
            g.say(
                if g.data.en {
                    "Bag full"
                } else {
                    "背包已满"
                },
                Cue::Fail,
            );
        }
        return true;
    }
    if l.id != FLOAT {
        return false;
    }
    let from = l.p;
    g.stop();
    g.drag_light = Some((from, from - p));
    true
}
pub fn draw(d: &Island, o: Vec2, u: &Ui, lights: &mut Vec<(Vec2, f32)>) {
    for l in &d.world.lights {
        // 光圈可覆盖屏幕，即使灯具本身已经离开可见区。
        let r = radius(l.id);
        let bounds = crate::viewport::bounds();
        let screen = l.p + o;
        let nearest = screen.clamp(
            vec2(bounds.x, bounds.y),
            vec2(bounds.right(), bounds.bottom()),
        );
        if screen.distance_squared(nearest) < r * r {
            lights.push((l.p, r));
        }
        let q = center(l, d.time);
        if !crate::viewport::expanded(Rect::new(-250., -250., 1780., 1220.)).contains(q + o) {
            continue;
        }
        let floating = l.id == FLOAT;
        let p = (q + o).round();
        let k = (d.time * 7. + l.p.y).sin();
        let foot = o + l.p + Vec2::Y * 7.;
        draw_ellipse(foot.x, foot.y, 10., 3., 0., Color::from_rgba(5, 26, 39, 93));
        let halo = if floating {
            Color::from_rgba(92, 255, 243, 39)
        } else {
            Color::from_rgba(255, 184, 56, 52)
        };
        draw_circle(p.x, p.y - 6., 18. + k, halo);
        u.icon(l.id, p, if floating { 42. } else { 38. });
        if !floating {
            draw_rectangle(
                p.x - 1.,
                p.y - 22. - k * 3.,
                2.,
                3.,
                Color::from_hex(0xffdd65),
            );
        }
    }
}

#[test]
fn torch_batch_powers_a_hover_lantern_and_can_be_saved() {
    let mut d = Island::default();
    let b = &mut d.bag;
    b.fill(Default::default());
    let craft = |station, out| {
        items::recipes(station)
            .into_iter()
            .find(|r| r.out == out)
            .unwrap()
    };
    for id in [5, 10] {
        assert!(items::add(b, id, 1));
    }
    assert!(craft(0, TORCH).make(b));
    assert_eq!(items::count(b, TORCH), 4);
    for id in [17, 18] {
        assert!(items::add(b, id, 2));
    }
    assert!(craft(1, FLOAT).make(b));
    assert_eq!((items::count(b, TORCH), items::count(b, FLOAT)), (3, 1));
    d.world.lights.push(Light {
        id: FLOAT,
        p: vec2(1200.5, 251.5),
    });
    let loaded: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
    let l = &loaded.world.lights[0];
    assert!(valid(&loaded.world));
    assert_ne!(center(l, 0.), center(l, 1.));
    assert!(lit(&loaded.world, l.p + Vec2::X * 220.));
    assert_eq!(radius(TORCH), 1392.);
    assert_eq!(radius(FLOAT), 2700.);
    assert!(lit(&loaded.world, l.p + Vec2::X * 2699.));
    assert!(!lit(&loaded.world, l.p + Vec2::X * 2700.));
}
