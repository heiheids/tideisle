//! 读条与范围提示只读取权威战斗时钟，不额外推进动画计时器。
use super::{Beast, Island, Ui};
use macroquad::prelude::*;
use std::f32::consts::TAU;

/// 冷却结束后仍有距离和视线要求，因此不把冷却显示成必定命中的倒计时。
pub(super) fn intent(a: &Beast, now: f32, en: bool) -> (String, u32) {
    use crate::moves;
    let m = moves::pattern(a.kind, a.habitat);
    let i = a.phase();
    let name = |k: usize| {
        if k == 3 {
            m.ultimate[en as usize]
        } else {
            moves::label(m.actions[k], en)
        }
    };
    if let Some((_, end)) = a.windup {
        let tip = if end <= now {
            ["结算中", "Resolving"]
        } else if moves::centered(a.kind) {
            ["命中打断或远离首领", "Interrupt or back away"]
        } else {
            ["命中打断或移出红圈", "Interrupt or leave the circle"]
        };
        return (format!("{} · {}", name(3), tip[en as usize]), 0xff9890);
    }
    if i == 3 {
        let delay = a.skill().1;
        let n = name(i);
        return (
            if en {
                format!("Next: {n} · {delay:.2}s wind-up")
            } else {
                format!("下一招：{n} · 前摇 {delay:.2} 秒")
            },
            0xffcc79,
        );
    }
    let prefix = ["下一招", "Next"][en as usize];
    (
        format!("{prefix} · {}  >  {}", name(i), name(i + 1)),
        if i == 2 { 0xffcc79 } else { 0xadede3 },
    )
}
fn accent(a: &Beast) -> Color {
    use crate::biome::Biome::*;
    Color::from_hex(match a.habitat {
        Cedar => 0x8deaff,
        Snow => 0xbbbaff,
        Grove => 0xff9bb8,
        Mangrove => 0x6affb1,
        Caldera => 0xff874c,
        _ => 0xffd474,
    })
}
mod season;
pub(super) fn seasonal(a: &Beast) -> bool {
    use crate::biome::Biome::*;
    // 普通守卫的绝招同样需要落点反馈，闪避成功也应显示释放动画。
    matches!((a.kind, a.habitat), (10, Snow) | (11, Grove))
}
pub(super) fn floor(a: &Beast, d: &Island, o: Vec2) {
    if seasonal(a)
        && let Some((p, t)) = a.follow.and_then(|f| f.burst(d.time))
    {
        season::draw(a.habitat, p + o, a.skill().0, t, true);
    }
    let c = accent(a);
    if a.rank == 2 {
        let p = a.p + o;
        for i in 0..12 {
            let dir = Vec2::from_angle(i as f32 * TAU / 12. + d.time * 0.6);
            let q = p + dir * vec2(a.size() * 0.42, 14.);
            draw_poly(q.x, q.y, 4, if i % 3 == 0 { 4. } else { 2. }, 0., c);
        }
    }
    let Some((p, end)) = a.windup else { return };
    let (r, delay, _) = a.skill();
    let left = ((end - d.time) / delay).clamp(0., 1.);
    let b = p + o;
    draw_circle(
        b.x,
        b.y,
        r,
        Color::new(1., 0.08, 0.02, 0.07 + 0.08 * (1. - left)),
    );
    if seasonal(a) {
        season::draw(a.habitat, b, r, 1. - left, false);
    }
    // 红边始终对应真实伤害半径。沿外围顺时针点亮刻度，避免收缩线被误读为安全区。
    draw_circle_lines(b.x, b.y, r + 1.5, 6., Color::from_hex(0x50222c));
    draw_circle_lines(b.x, b.y, r, 3., Color::from_hex(0xff5947));
    for i in 0..24 {
        let dir = Vec2::from_angle(TAU * (i as f32 / 24. - 0.25));
        let q = b + dir * (r + 5.);
        let ink = if (i + 1) as f32 <= 24. * (1. - left) {
            Color::from_hex(0xffefab)
        } else {
            Color::from_hex(0x793b39)
        };
        let size = if i % 3 == 0 { 4. } else { 2.5 };
        draw_poly(q.x, q.y, 4, size, 0., ink);
    }
}

pub(super) fn caption(a: &Beast, d: &Island, o: Vec2, scale: f32, u: &Ui, used: &mut Vec<Vec2>) {
    let Some((p, end)) = a.windup else { return };
    let center = o + p * scale;
    let radius = a.skill().0 * scale;
    let Some(b) = super::plates::caption_slot(center, radius, used, pinned(d).is_some()) else {
        return;
    };
    used.push(b);
    let label = crate::moves::pattern(a.kind, a.habitat).ultimate[d.en as usize];
    let y = b.y;
    u.boxy(Rect::new(b.x - 106., y - 14., 212., 28.), 0x421f29);
    u.text(
        &format!(
            "{} · {}",
            label,
            if end > d.time {
                u.tr("击中打断", "Hit to break")
            } else {
                u.tr("结算中", "Resolving")
            }
        ),
        vec2(b.x, y),
        17,
        0xfff0c7,
        200.,
    );
}

/// 置顶栏和场上名牌共享同一目标。多个首领同场只省略实际置顶的那一只。
pub(super) fn pinned(d: &Island) -> Option<&Beast> {
    let area = crate::ruins::region(d.player)?;
    d.wild.animals.iter().find(|a| {
        a.rank == 2
            && a.p.distance_squared(d.player) < 390. * 390.
            && crate::ruins::region(a.p) == Some(area)
    })
}

/// 地牢首领进入交战距离后置顶显示，四颗菱形从左到右对应三招普通技与绝招。
pub fn bar(d: &Island, u: &Ui) {
    let Some(a) = pinned(d) else { return };
    let hp = (a.hp / a.max_hp()).clamp(0., 1.);
    let c = accent(a);
    u.boxy(Rect::new(432., 72., 416., 80.), 0x192433);
    let (text, ink) = intent(a, d.time, d.en);
    u.text(&text, vec2(640., 136.), 16, ink, 382.);
    u.text(
        &format!(
            "{}  ·  {}  LV{}",
            u.tr("首领", "Boss"),
            a.name(d.en),
            a.display_level()
        ),
        vec2(584., 90.),
        18,
        0xffd581,
        244.,
    );
    for i in 0..4 {
        let x = 738. + i as f32 * 24.;
        let col = if i == 3 { Color::from_hex(0xff624e) } else { c };
        draw_poly(x, 90., 4, 8., 0., col);
        if a.phase() != i {
            draw_poly(x, 90., 4, 6., 0., Color::from_hex(0x192433));
        }
    }
    draw_rectangle(446., 106., 388., 10., Color::from_hex(0x080f18));
    draw_rectangle(446., 106., 388. * hp, 10., Color::from_hex(0xc63843));
    draw_rectangle(446., 106., 388. * hp, 2., Color::from_hex(0xff9182));
    for i in 1..10 {
        draw_rectangle(
            446. + 38.8 * i as f32,
            106.,
            2.,
            10.,
            Color::from_hex(0x192433),
        );
    }
    if let Some((_, end)) = a.windup {
        draw_rectangle(
            446.,
            119.,
            388. * ((end - d.time) / a.skill().1).clamp(0., 1.),
            3.,
            c,
        );
    }
}
