//! 地表小景。气泡数和收胶杯直接显示可采状态；鼠标悬停再展示详细读数。
use super::*;
use crate::ui::Ui;

pub fn draw(d: &Island, o: Vec2, t: f32) {
    let visible = crate::viewport::expanded(Rect::new(-32., -32., 1344., 832.));
    for well in &d.world.factory.resources.wells {
        let p = o + well.p;
        if visible.contains(p) {
            pit(p, well.left(d.time), t);
        }
    }
}

/// 树冠进入场景的深度排序，悬停提示留在最上层。
pub(crate) fn hints(d: &Island, o: Vec2, u: &Ui) {
    let r = &d.world.factory.resources;
    let visible = crate::viewport::expanded(Rect::new(-32., -32., 1344., 832.));
    let cursor = u.cursor - o;
    let mut hint = None;
    for well in &r.wells {
        let p = o + well.p;
        if !visible.contains(p) {
            continue;
        }
        let left = well.left(d.time);

        if well.p == snap(4, cursor) {
            let text = if u.en {
                format!("Oil well · {left}/3 · RMB: empty drum")
            } else {
                format!("油井 · 今日剩余 {left}/3 · 空油桶右键")
            };
            hint = Some((p - vec2(0., 37.), text));
        }
    }
    if hint.is_none()
        && let Some(i) = tree_at(r, cursor, d.time)
    {
        let tree = &r.trees[i];
        let p = o + tree.p;
        let growth = tree_growth(tree.mature, d.time);
        let left = (tree.ready - d.time).ceil().max(0.) as u32;
        let text = match (u.en, left) {
            (true, 0) => "Rubber tree · RMB: tapping knife".into(),
            (false, 0) => "橡胶树 · 割胶刀右键采集".into(),
            (true, _) => format!("Rubber tree · Ready in {left}s"),
            (false, _) => format!("橡胶树 · {left} 秒后可割胶"),
        };
        hint = Some((p - vec2(0., 66. + growth * 82.), text));
    }
    if let Some((p, text)) = hint {
        let b = crate::viewport::bounds();
        let pos = p.clamp(
            vec2(b.x + 137., b.y + 16.),
            vec2(b.x + b.w - 137., b.y + b.h - 16.),
        );
        u.boxy(Rect::new(pos.x - 135., pos.y - 14., 270., 28.), 0x203b43);
        u.text(&text, pos, 16, 0xffedb9, 254.);
    }
}

fn pit(p: Vec2, left: u8, t: f32) {
    let c = Color::from_hex;
    for (dy, rx, ry, color) in [
        (2., 21., 14., 0x694437),
        (0., 21., 13., 0xba8154),
        (-1., 18., 11., 0x302a38),
        (1., 16., 9., 0x080811),
    ] {
        draw_ellipse(p.x, p.y + dy, rx, ry, 0., c(color));
    }
    draw_ellipse(p.x - 6., p.y + 4., 6., 1.3, 13., c(0x464967));
    for i in 0..left {
        let x = p.x - 8. + i as f32 * 8.;
        let y = p.y - 2. - (t * 2.4 + i as f32 * 3.9).sin() * 2.;
        draw_circle(x, y, 3.2, c(0x3e405a));
        draw_circle(x - 0.8, y - 1., 1.3, c(0xb5d3ed));
    }
}
