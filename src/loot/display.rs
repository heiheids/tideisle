//! 为每件物品分配独立的世界空间图标；不改实际落点、拾取半径与归属。
use super::*;
use crate::ui::Ui;
use std::collections::HashMap;

const GAP: f32 = 48.;
const HALF: f32 = 21.;
struct Icon {
    p: Vec2,
    index: usize,
}

/// 逐圈从左右两侧展开。首件保留实际坐标；同一簇按加入顺序排布，
/// 不随鼠标、角色拾取优先级、浮动动画或不同联机窗口尺寸改变位置。
fn slots(d: &Island) -> Vec<Icon> {
    let mut out = vec![];
    let mut occupied = HashMap::new();
    let key = |q: Vec2| (q / 45.).floor().as_ivec2();
    let mut next_slot = HashMap::new();
    for (index, drop) in d.loot.iter().enumerate() {
        if drop.expires <= d.time
            || crate::ruins::region(drop.p) != crate::ruins::region(d.player)
            || (drop.p - d.player).abs().max_element() > 2900.
        {
            continue;
        }
        let center = drop.p - Vec2::Y * 16.;
        let mut free = |dx: i32, dy: i32| {
            let q = center + vec2(dx as f32, dy as f32) * GAP;
            let k = key(q);
            for y in -1..=1 {
                for x in -1..=1 {
                    if occupied
                        .get(&(k + ivec2(x, y)))
                        .is_some_and(|a: &Vec2| (*a - q).abs().max_element() < 45.)
                    {
                        return None;
                    }
                }
            }
            occupied.insert(k, q);
            Some(q)
        };
        let p = free(0, 0).unwrap_or_else(|| {
            let next = next_slot
                .entry((center.x.to_bits(), center.y.to_bits()))
                .or_insert(1);
            loop {
                let r = *next;
                if let Some(q) = (0..r)
                    .flat_map(|i| {
                        [
                            (r, i),
                            (-r, -i),
                            (i, -r),
                            (-i, r),
                            (r, -i - 1),
                            (-r, i + 1),
                            (-i - 1, -r),
                            (i + 1, r),
                        ]
                    })
                    .find_map(|(x, y)| free(x, y))
                {
                    break q;
                }
                *next += 1;
            }
        });
        out.push(Icon { p, index });
    }
    out
}

pub(crate) fn clicked(d: &Island, cursor: Vec2) -> Option<Drop> {
    slots(d)
        .into_iter()
        .find(|g| (g.p - cursor).abs().max_element() <= HALF)
        .map(|g| d.loot[g.index])
}

fn beacon(p: Vec2, grade: u8, t: f32) {
    if grade < 2 {
        return;
    }
    let tint = Color::from_hex(gear::COLORS[grade as usize]);
    let color = |a| Color { a, ..tint };
    let h = 42. + grade as f32 * 19. + 4. * (t * 3.).sin();
    for (w, alpha) in [(17., 0.13), (8., 0.25), (3., 0.49)] {
        draw_triangle(
            p - vec2(w, 0.),
            p + vec2(w, 0.),
            p - vec2(0., h),
            color(alpha),
        );
    }
    draw_ellipse(p.x, p.y + 18., 29., 9., 0., color(0.26));
    draw_ellipse_lines(p.x, p.y + 18., 26., 8., 0., 1.6, color(0.92));
    for i in 0..grade * 2 {
        let a = i as f32 * 2.4;
        let f = (t * 0.55 + a).fract();
        let x = p.x + 16. * (a + t).sin();
        let y = p.y - 20. - f * (h - 20.);
        draw_rectangle(x, y, 2., 4., color(0.91));
    }
}

pub(crate) fn draw(d: &Island, o: Vec2, u: &Ui, t: f32) -> Option<(items::Stack, Rect)> {
    let focus = focus(d);
    let view = crate::viewport::expanded(Rect::new(-30., -30., 1340., 890.));
    let groups: Vec<_> = slots(d)
        .into_iter()
        .filter(|g| view.contains(g.p + o))
        .collect();
    for g in &groups {
        beacon(g.p + o, d.loot[g.index].item.roll.grade, t);
    }
    let mut hint = None;
    let mut hovered = None;
    for g in &groups {
        let p = g.p + o;
        let s = d.loot[g.index].item;
        let r = Rect::new(p.x - HALF, p.y - HALF, 42., 42.);
        let tint = gear::COLORS[s.roll.grade as usize];
        u.boxy(r, tint);
        draw_rectangle(r.x + 4., r.y + 4., 34., 34., Color::from_hex(0x193446));
        u.icon(s.id, p, 36.);
        gear::badges(s, r);
        if s.n > 1 {
            let b = Rect::new(r.x, r.y, 23., 16.);
            u.boxy(b, 0x142836);
            u.text(&s.n.to_string(), b.center(), 13, 0xffffff, 20.);
        }
        if r.contains(u.cursor) {
            if gear::unique(s.id) {
                hovered = Some((s, r));
            }
            hint = Some((g, p));
        } else if hint.is_none() && focus.is_some_and(|f| f.0 == g.index) {
            hint = Some((g, p));
        }
    }
    if let Some((g, p)) = hint {
        let v = &d.loot[g.index];
        let sec = (v.expires - d.time).ceil() as u32;
        let s = v.item;
        let full = !items::fits(&d.bag, s.id, s.n);
        let status = if full {
            u.tr("背包已满", "Bag full").to_owned()
        } else if crate::ui::touch_hints() && focus.is_some_and(|f| f.0 == g.index) {
            u.tr("轻点物品或按住「拾取」", "Tap item or hold Gather").to_owned()
        } else if focus.is_some_and(|f| f.0 == g.index) {
            format!(
                "[{}] {}",
                d.settings.keys.label(crate::input::Bind::Action),
                u.tr("拾取 / 点击", "Take / Click")
            )
        } else {
            u.gesture("点击走近拾取", "Click to walk & take", "轻点走近拾取", "Tap to walk & take").to_owned()
        };
        let grade = s.roll.grade as usize;
        let name = items::name(s.id, d.en);
        let title = if gear::equipment(s.id) {
            format!("{} · {name}", gear::GRADES[grade][d.en as usize])
        } else {
            format!("{name} ×{}", s.n)
        };
        let bounds = crate::viewport::bounds();
        let x = p.x.clamp(bounds.x + 132., bounds.x + bounds.w - 132.);
        let y = [64., 120., -58., -116., 168., -168.]
            .into_iter()
            .map(|dy| p.y + dy)
            .filter(|y| (bounds.y + 95.0..=bounds.y + bounds.h - 130.).contains(y))
            .min_by_key(|y| {
                groups
                    .iter()
                    .filter(|other| {
                        let delta = (other.p + o - vec2(x, *y)).abs();
                        delta.x < 150. && delta.y < 50.
                    })
                    .count()
            })
            .unwrap_or(540.);
        u.boxy(Rect::new(x - 98., y - 21., 196., 42.), 0x112737);
        u.text(&title, vec2(x, y - 8.), 14, gear::COLORS[grade], 182.);
        let info = format!("{status}   {}:{:02}", sec / 60, sec % 60);
        u.text(
            &info,
            vec2(x, y + 8.),
            13,
            if sec <= 30 || full {
                0xff9275
            } else {
                0xe0faff
            },
            182.,
        );
    }
    hovered
}

#[test]
fn separated_icons_match_world_clicks_and_keep_pickup_order() {
    let mut d = Island::default();
    let p = d.player;
    for (x, grade) in [(26., 4), (0., 1), (74., 2), (1., 3)] {
        let item = items::Stack {
            id: 222,
            n: 1,
            reforges: 0,
            roll: gear::Roll {
                grade,
                mods: [0; 3],
            },
        };
        d.loot.push(Drop::new(p + vec2(x, 0.), item, d.time));
    }
    d.loot[3].expires = d.time;
    let groups = slots(&d);
    assert_eq!(groups.len(), 3);
    for g in &groups {
        assert_eq!(clicked(&d, g.p), Some(d.loot[g.index]));
        assert!(
            groups
                .iter()
                .all(|h| h.index == g.index || (h.p - g.p).abs().max_element() >= 45.)
        );
    }
    assert_eq!(pickup(&mut d).unwrap().roll.grade, 1);
    assert_eq!(pickup(&mut d).unwrap().roll.grade, 4);
    assert_eq!(pickup(&mut d).unwrap().roll.grade, 2);
    assert!(pickup(&mut d).is_none());
}
