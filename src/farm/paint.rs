//! 耕地放在地表层，锄头预览放在交互层。两层都以小格中心为基准。
use super::*;
use crate::ui::Ui;

pub fn draw(w: &World, origin: Vec2) {
    let bounds = crate::viewport::expanded(Rect::new(-20., -20., 1320., 760.));
    for &p in &w.farmland {
        let q = p + origin;
        if !bounds.contains(q) {
            continue;
        }
        let x = q.x - CELL * 0.5;
        let y = q.y - CELL * 0.5;
        draw_rectangle(x, y, CELL, CELL, Color::from_hex(0x57382d));
        draw_rectangle(
            x + 1.,
            y + 1.,
            CELL - 2.,
            CELL - 2.,
            Color::from_hex(0x965c3d),
        );
        // 每道垄沟上明下暗，错开两端，连续耕地仍能看清每一格。
        for i in 0..4 {
            let top = y + 4. + i as f32 * 9.;
            let left = x + 3. + (i % 2) as f32 * 2.;
            draw_rectangle(left, top, 32., 2., Color::from_hex(0xc18a57));
            draw_rectangle(left + 1., top + 4., 31., 3., Color::from_hex(0x71422f));
        }
    }
}

pub fn preview(g: &Game, origin: Vec2, u: &Ui) {
    let cursor = u.cursor - origin;
    if let Some((i, planted)) = rake_target(g, cursor) {
        let q = g.data.world.farmland[i] + origin - Vec2::splat(CELL * 0.5);
        let color = Color::from_hex(if planted { 0xff8869 } else { 0x8dffba });
        draw_rectangle_lines(q.x, q.y, CELL, CELL, 3., color);
        return;
    }
    let Some(cells) = plan(g, cursor) else { return };
    let mut ready = 0;
    for (p, ok) in cells {
        if ok {
            ready += 1;
        }
        let q = p + origin - Vec2::splat(CELL * 0.5);
        let c = Color::from_hex(if ok { 0x8dffba } else { 0xff8869 });
        draw_rectangle(q.x, q.y, CELL, CELL, Color { a: 0.2, ..c });
        draw_rectangle_lines(q.x, q.y, CELL, CELL, 2., c);
    }
    let (label, color) = if ready > 0 {
        (
            format!("{} · {ready}", u.gesture("右键翻耕", "RMB to till", "长按翻耕", "Hold to till")),
            0x8dffba,
        )
    } else {
        (
            u.tr("请选择空闲泥土地", "Choose clear soil").to_owned(),
            0xffaa87,
        )
    };
    let q = center(cursor) + origin;
    let bounds = crate::viewport::bounds();
    let mid = vec2(
        q.x.clamp(bounds.x + 111., bounds.x + bounds.w - 111.),
        q.y + if q.y < bounds.y + 100. { 82. } else { -82. },
    );
    u.boxy(Rect::new(mid.x - 106., mid.y - 14., 212., 28.), 0x163343);
    u.text(&label, mid, 16, color, 196.);
}
