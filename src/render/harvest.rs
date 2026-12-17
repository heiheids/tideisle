//! 作业提示只读当前背包，不自动换工具。落点碎屑按击次解析生成，无逐粒子状态。
use super::*;
use crate::{
    game::{Chip, REACH, can_hit, minimum_tool},
    items,
};
fn hint(g: &Game, k: usize, near: bool) -> (usize, String) {
    let en = g.data.en;
    if can_hit(g.hand(), k) {
        let msg = match (en, near) {
            (_, true) if crate::ui::touch_hints() => ["点按采集 · 长按中止", "Tap to gather · Hold to stop"][en as usize],
            (_, false) if crate::ui::touch_hints() => ["靠近后点按采集", "Move closer, then tap"][en as usize],
            (false, true) => "左键采集 · 右键中止",
            (false, false) => "靠近后左键采集",
            (true, true) => "Click to gather · RMB cancels",
            (true, false) => "Move closer, then click",
        };
        return (g.hand().unwrap(), msg.into());
    }
    let bag = &g.data.bag;
    let fits = |s: &items::Stack| s.n > 0 && can_hit(Some(s.id), k);
    if let Some(i) = bag[56..].iter().position(fits) {
        let name = items::name(bag[56 + i].id, en);
        return (
            bag[56 + i].id,
            if crate::ui::touch_hints() {
                if en { format!("Tap {name} on hotbar") } else { format!("点按底栏的{name}") }
            } else if en {
                format!("Press {} · {name}", i + 1)
            } else {
                format!("按 {} 切换到{name}", i + 1)
            },
        );
    }
    if let Some(s) = bag[..56].iter().find(|s| fits(s)) {
        let name = items::name(s.id, en);
        return (
            s.id,
            if en {
                format!("Move {name} to hotbar")
            } else {
                format!("将背包里的{name}放入工具栏")
            },
        );
    }
    let id = minimum_tool(k);
    let name = items::name(id, en);
    (
        id,
        if en {
            format!("Craft {name} or better")
        } else {
            format!("制作{name}或更高等级工具")
        },
    )
}
pub(super) fn hover(g: &Game, n: crate::world::Node, u: &Ui) {
    let id = match n.kind {
        0 | 1 => 0,
        3 => 1,
        5 => 2,
        k => k,
    };
    let near = n.p.distance(g.data.player) <= REACH;
    let fruit = if n.kind < 2 {
        g.data.world.fruit_tree(n.p)
    } else {
        None
    };
    let (tool, msg) = if let Some(tree) = fruit.filter(|t| t.left == 0.) {
        let tip = match (u.en, near) {
            (_, true) if crate::ui::touch_hints() => u.tr("长按摘 2–6 个 · 斧可砍伐", "Hold for 2–6 · Axe to fell"),
            (_, false) if crate::ui::touch_hints() => u.tr("走近后长按摘果", "Move closer, then hold"),
            (true, true) => "Pick 2–6 · Axe to fell",
            (true, false) => "Move closer to pick",
            (false, true) => "可摘 2–6 个 · 用斧可砍伐",
            (false, false) => "走近后右键摘果",
        };
        (tree.fruit, tip.to_owned())
    } else {
        hint(g, n.kind, near)
    };
    let c = u.cursor;
    let p = vec2(
        c.x.clamp(155., 1125.),
        if c.y < 139. { c.y + 53. } else { c.y - 52. },
    );
    u.boxy(Rect::new(p.x - 104., p.y - 22., 208., 44.), ui::INK);
    u.icon(tool, p - vec2(84., 0.), 29.);
    let label = if let Some(tree) = fruit {
        tree.label(u.en)
    } else if n.kind < 2 {
        let count = g
            .data
            .world
            .shakes
            .iter()
            .find(|s| s.p == n.p)
            .map_or(0, |s| s.count);
        if crate::ui::touch_hints() {
            format!("{} {count}/3", u.tr("木材 · 长按摇树枝", "Wood · Hold for twig"))
        } else if g.data.en {
            format!("Wood · RMB: twig {count}/3")
        } else {
            format!("木材 · 右键摇树枝 {count}/3")
        }
    } else {
        items::name(id, g.data.en).to_owned()
    };
    u.text(&label, p + vec2(14., -8.), 14, ui::PAPER, 160.);
    u.text(
        &msg,
        p + vec2(14., 8.),
        13,
        if fruit
            .filter(|t| t.left == 0.)
            .map_or_else(|| can_hit(g.hand(), n.kind), |_| near)
        {
            0x93edbd
        } else {
            0xffce63
        },
        160.,
    );
}
pub(super) fn burst(c: &Chip, o: Vec2) {
    let wood = c.kind <= 1;
    let sand = c.kind == 5;
    let hue = match c.kind {
        0 | 1 => 0xffb459,
        5 => 0xffda86,
        10 => 0x747998,
        11 => 0xff8547,
        12 => 0xacc5d9,
        13 => 0x6bc7cc,
        14 => 0xeafaff,
        15 => 0xffc331,
        16 => 0xb899ff,
        17 => 0xff75ff,
        k if crate::stone::resource(k) => crate::stone::color(k),
        _ => 0xbdb7ad,
    };
    let at = o + c.at - vec2(0., if sand { 9. } else { 27. });
    let t = c.age;
    let fade = (1. - t / 0.38).clamp(0., 1.);
    let final_hit = c.hit == 3;
    let base = Color::from_hex(hue);
    if t < 0.13 {
        let a = 1. - t / 0.13;
        draw_circle(
            at.x,
            at.y,
            if final_hit { 34. } else { 22. },
            Color {
                a: a * 0.32,
                ..base
            },
        );
        if !wood && !sand {
            for v in [Vec2::X, Vec2::Y] {
                let r = v * 16. * a;
                draw_line(
                    at.x - r.x,
                    at.y - r.y,
                    at.x + r.x,
                    at.y + r.y,
                    3.,
                    Color { a, ..WHITE },
                );
            }
        }
    }
    for j in 0..if final_hit { 18 } else { 10 } {
        let angle = 3.35 + ((j * 37 + c.hit as usize * 13) % 89) as f32 * 0.03;
        let speed = 205. + (j * 47 % 140) as f32;
        let p = at + Vec2::from_angle(angle) * speed * t + vec2(0., 420. * t * t);
        let dir = Vec2::from_angle(angle + t * 8.);
        let r = if sand {
            1.6
        } else if wood {
            5.
        } else {
            3.
        };
        let color = Color {
            a: (fade * 2.).min(1.),
            ..if j % 4 == 0 {
                Color::from_hex(0xffefc8)
            } else {
                base
            }
        };
        let tip = p + dir * r;
        let back = p - dir * r;
        draw_line(
            back.x + 1.,
            back.y + 1.,
            tip.x + 1.,
            tip.y + 1.,
            4.,
            Color {
                a: fade,
                ..Color::from_hex(ui::INK)
            },
        );
        draw_line(
            back.x,
            back.y,
            tip.x,
            tip.y,
            if wood || sand { 2. } else { 4. },
            color,
        );
    }
}
#[test]
fn hint_tracks_real_inventory() {
    let mut g = Game::default();
    g.data.bag.fill(Default::default());
    g.data.selected = 0;
    g.data.en = false;
    assert_eq!(hint(&g, 16, true).0, 38);
    let pick = items::Stack {
        id: 38,
        n: 1,
        ..Default::default()
    };
    g.data.bag[2] = pick;
    assert!(hint(&g, 16, true).1.contains("背包"));
    g.data.bag.swap(2, 63);
    assert!(hint(&g, 16, true).1.contains('8'));
    g.data.selected = 7;
    assert!(hint(&g, 16, false).1.contains("靠近"));
    g.data.en = true;
    assert!(hint(&g, 16, true).1.contains("RMB"));
}
