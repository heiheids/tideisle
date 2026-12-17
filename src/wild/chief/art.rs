//! 用相对坐标绘制鳞节与冰晶切面。只读世界时钟，联机不消耗战斗随机数。
use super::*;

pub(in crate::wild) fn draw(a: &Beast, q: Vec2, foot: Vec2, time: f32) -> bool {
    let Some(strain) = a.strain else { return false };
    let size = a.size();
    let dir = if a.left { -1. } else { 1. };
    let point = |x, y: f32| q + vec2(x * dir, -y) * size;
    draw_ellipse(
        foot.x,
        foot.y,
        size * 0.37,
        size * 0.054,
        0.,
        Color::new(0., 0., 0., 0.32),
    );
    if strain == Ice {
        let rim = Color::from_hex(0x164567);
        let crystal = |p: Vec2, r: f32| {
            let r = r * size;
            draw_poly(p.x, p.y, 6, r + 2., -25., rim);
            draw_poly(p.x, p.y, 6, r, -25., Color::from_hex(0x64cceb));
            draw_triangle(
                p - Vec2::Y * r * 0.97,
                p + vec2(-0.91, -0.39) * r,
                p + vec2(-0.82, 0.52) * r,
                WHITE,
            );
            draw_triangle(
                p,
                p + vec2(0.82, -0.52) * r,
                p + vec2(0.1, 0.94) * r,
                Color::from_hex(0x3585c9),
            );
        };
        for side in [-1., 1.] {
            crystal(point(side * 0.15, 0.1), 0.12);
            let p = point(side * 0.21, 0.51);
            draw_triangle(
                p - Vec2::X * size * 0.09,
                p + Vec2::X * size * 0.09,
                point(side * 0.36, 0.81),
                SKYBLUE,
            );
        }
        crystal(point(0., 0.4), 0.255);
        crystal(point(0., 0.67), 0.166);
        for side in [-1., 1.] {
            crystal(point(side * 0.277, 0.5), 0.127);
            let lift = if a.windup.is_some() {
                0.67
            } else {
                0.27 + 0.02 * (time * 4.).sin()
            };
            crystal(point(side * 0.343, lift), 0.142);
            let eye = point(0.023 + side * 0.055, 0.667);
            draw_rectangle(eye.x - 5., eye.y - 3., 10., 7., rim);
            draw_rectangle(eye.x - 3., eye.y - 2., 6., 3., WHITE);
        }
        draw_poly(q.x, q.y - size * 0.4, 4, size * 0.076, 0., WHITE);
        return true;
    }
    let (base, band) = match strain {
        Jade => (0x21874e, 0x9fea6b),
        Sand => (0xc47a2c, 0xffde73),
        _ => (0xd44b44, 0x292542),
    };
    let ink = Color::from_hex(0x22293e);
    let wave = (time * 5. + a.p.x).sin();
    for n in 0..24 {
        let t = n as f32 / 23.;
        let p = if n < 15 {
            point(-0.41 + t * 1.1, 0.09 + (t * 15. + wave).sin() * 0.057)
        } else {
            point(
                0.14 + 0.1 * (t * 16.).sin() + wave * 0.05,
                0.1 + (t - 0.65) * 1.39,
            )
        };
        let r = size * (0.025 + t.min(0.5) * 0.122);
        draw_poly(p.x, p.y, 8, r + 1.6, 0., ink);
        draw_poly(
            p.x,
            p.y,
            8,
            r,
            0.,
            Color::from_hex(if n % 4 == 1 { band } else { base }),
        );
    }
    let head = point(0.16 + wave * 0.05, 0.594);
    if a.rank == 2 {
        draw_poly(
            head.x,
            head.y + size * 0.076,
            6,
            size * 0.212,
            0.,
            Color::from_hex(band),
        );
        for side in [-1., 0., 1.] {
            let p = head + vec2(side * 0.076, -0.1) * size;
            draw_triangle(
                p - Vec2::X * 5.,
                p + Vec2::X * 5.,
                p + vec2(side * 4., -14.),
                GOLD,
            );
        }
    }
    draw_ellipse(head.x, head.y, size * 0.175, size * 0.123, 0., ink);
    draw_ellipse(
        head.x,
        head.y,
        size * 0.158,
        size * 0.104,
        0.,
        Color::from_hex(base),
    );
    let eye = head + vec2(dir * 0.065, -0.024) * size;
    draw_circle(eye.x, eye.y, 0.041 * size, YELLOW);
    draw_rectangle(eye.x - 1., eye.y - 2., 2., 5., ink);
    let tip = head + vec2(dir * 0.15, 0.032) * size;
    draw_line(
        tip.x,
        tip.y,
        tip.x + dir * size * 0.116,
        tip.y + wave * 3.,
        2.,
        PINK,
    );
    true
}
