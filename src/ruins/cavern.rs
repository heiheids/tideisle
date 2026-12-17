//! 洞壁与熔池直接读取碰撞蓝图。碎石、根须和气泡只影响外观，随地砖固定。
use super::{Interior, SIDE, TILE};
use crate::dungeon::Cave;
use macroquad::prelude::*;

fn rock(p: Vec2, w: f32, h: f32, palette: [u32; 3]) {
    let [shade, body, lit] = palette.map(Color::from_hex);
    draw_rectangle(p.x + 3., p.y + 3., w - 6., h - 2., shade);
    draw_rectangle(p.x, p.y + 5., w, h - 9., shade);
    draw_rectangle(p.x + 2., p.y + 4., w - 4., h - 10., body);
    draw_rectangle(p.x + 5., p.y + 1., w - 10., h - 8., body);
    draw_rectangle(p.x + 5., p.y, w * 0.52, 3., lit);
    draw_rectangle(p.x + 2., p.y + 3., 4., 4., lit);
}
fn pool(p: Vec2, h: u32, t: f32) {
    let phase = h as f32 * 0.000013 + t * 1.7;
    for j in 0..4 {
        let a = phase + j as f32 * 2.4;
        let q = p + vec2(15. + a.cos() * 14., 6. + j as f32 * 13.);
        let color = if a.sin() > 0.3 { 0xf36725 } else { 0xbb341b };
        draw_rectangle(q.x, q.y, 16. + a.sin() * 7., 4., Color::from_hex(color));
        draw_rectangle(q.x + 8., q.y + 4., 14., 2., Color::from_hex(color));
    }
    if h.is_multiple_of(3) {
        let r = (phase.sin() + 1.) * 3.;
        draw_circle(p.x + 28., p.y + 26., r + 1., Color::from_hex(0xfa8522));
        draw_circle(p.x + 27., p.y + 25., r * 0.65, Color::from_hex(0xffdc62));
    }
}
fn outcrop(p: Vec2, h: u32, k: Cave) {
    if k == Cave::Clay {
        // 高低错开的土层，夹杂树根和小石粒。
        for j in 0..4 {
            let n = h.rotate_left(j * 5);
            let y = p.y + j as f32 * 14. - (n % 6) as f32;
            let x = p.x - (n / 13 % 10) as f32;
            let shade = [0x472531, 0x5d302d, 0x673632, 0x512632][(n / 61 % 4) as usize];
            draw_rectangle(x, y, 66., 15., Color::from_hex(shade));
            draw_rectangle(x + 6., y, 40., 3., Color::from_hex(shade + 0x1a1309));
            draw_rectangle(
                x + 12. + (n / 43 % 21) as f32,
                y + 7.,
                18.,
                3.,
                Color::from_hex(0x381e26),
            );
        }
    } else {
        for i in 0..3 {
            let n = h.rotate_left(i * 7);
            let q = p + vec2((i % 2) as f32 * 24., i as f32 * 15.)
                - vec2((n % 10) as f32, (n / 11 % 10) as f32);
            let w = 28. + (n % 25) as f32;
            let height = 24. + (n / 11 % 17) as f32;
            let shade = [0x273249, 0x20283d, 0x343b50][(n / 19 % 3) as usize];
            rock(q, w, height, [0x101323, shade, 0x56617a]);
            draw_triangle(
                q + vec2(6., 4.),
                q + vec2(w - 6., 4.),
                q + vec2(w * 0.28, height * 0.6),
                Color::from_hex(shade + 0x0a1016),
            );
        }
    }
    if h.is_multiple_of(if k == Cave::Clay { 3 } else { 9 }) {
        if k == Cave::Rock {
            for (x, y) in [(12., 23.), (22., 11.), (33., 19.)] {
                let a = p + vec2(x, y);
                let b = p + vec2(x - 4., 40.);
                let c = p + vec2(x + 6., 38.);
                draw_triangle(a, b, c, Color::from_hex(0x3386a6));
                draw_triangle(a, b, (b + c) * 0.5, Color::from_hex(0x8ce0ed));
            }
        } else {
            let mut q = p + vec2(10. + (h % 29) as f32, 0.);
            for i in 0..6 {
                let b = q + vec2((h.rotate_left(i * 4) % 19) as f32 - 9., 9.);
                draw_line(
                    q.x,
                    q.y,
                    b.x,
                    b.y,
                    11. - i as f32,
                    Color::from_hex(0x341824),
                );
                draw_line(q.x, q.y, b.x, b.y, 7. - i as f32, Color::from_hex(0xb07a45));
                if i % 2 == 0 {
                    draw_line(q.x, q.y, q.x + 12., q.y + 6., 3., Color::from_hex(0x90522f));
                }
                q = b;
            }
        }
    }
}
pub(super) fn draw(room: &Interior, o: Vec2, k: Cave, t: f32) {
    let (deep, ground, fleck, rim) = match k {
        Cave::Rock => (0x111527, 0x53617a, 0x707e93, 0x9baabb),
        Cave::Clay => (0x23161c, 0x965b3a, 0xb6784d, 0xd99453),
        Cave::Lava => (0xd74619, 0x483944, 0x634950, 0xffad39),
    };
    let b = crate::viewport::bounds();
    draw_rectangle(
        b.x,
        b.y,
        b.w,
        b.h,
        Color::from_hex(if k == Cave::Lava { 0x230f1c } else { deep }),
    );
    let origin = o.round();
    let f = &room.plan.floor;
    // 先画低处，地面覆盖外溢的石块；在实际通行边界描一层窄边。
    for pass in [false, true] {
        use crate::dungeon::OLD_SIDE;
        for cell in 0..OLD_SIDE * OLD_SIDE {
            let (x, y) = (cell % OLD_SIDE, cell / OLD_SIDE);
            let i = y * SIDE + x;
            let open = f[i];
            if open != pass {
                continue;
            }
            let p = origin + vec2(x as f32, y as f32) * TILE;
            if p.x + 72. < b.x || p.y + 72. < b.y || p.x > b.right() + 12. || p.y > b.bottom() + 12.
            {
                continue;
            }
            let mut h = (cell as u32 + 3 + room.isle.p.x.abs() as u32).wrapping_mul(0x9e3779b9);
            h = (h ^ (h >> 16)).wrapping_mul(0x85ebca6b) >> 8;
            if !open {
                if k == Cave::Lava {
                    draw_rectangle(p.x, p.y, TILE, TILE, Color::from_hex(deep));
                    pool(p, h, t);
                } else {
                    outcrop(p, h, k);
                }
                continue;
            }
            draw_rectangle(p.x, p.y, TILE, TILE, Color::from_hex(ground));
            for j in 0..6 {
                let n = h.rotate_left(j * 5);
                let q = p + vec2((n % 39) as f32, (n / 41 % 46) as f32);
                let w = 4. + (n % 12) as f32;
                draw_rectangle(
                    q.x,
                    q.y,
                    w,
                    3.,
                    Color::from_hex(if j % 3 == 0 { fleck } else { ground - 0x070607 }),
                );
                if j == 1 {
                    draw_rectangle(q.x + 3., q.y + 3., w * 0.6, 2., Color::from_hex(fleck));
                }
            }
            if h.is_multiple_of(4) {
                rock(
                    p + vec2(5. + (h % 31) as f32, 7. + (h / 31 % 29) as f32),
                    16.,
                    13.,
                    [ground - 0x171417, ground - 0x070607, fleck],
                );
            }
            for (neighbor, axis, off) in [
                (i - SIDE, Vec2::Y, Vec2::ZERO),
                (i + SIDE, -Vec2::Y, Vec2::Y),
                (i - 1, Vec2::X, Vec2::ZERO),
                (i + 1, -Vec2::X, Vec2::X),
            ] {
                if f[neighbor] {
                    continue;
                }
                let base = p + off * TILE;
                // 从边界向内衰减的投影与熔岩反光。
                for (width, opacity) in [(21., 0.08), (14., 0.14), (10., 0.20)] {
                    let corner = base + axis.min(Vec2::ZERO) * width;
                    let size = axis.abs() * width + axis.perp().abs() * TILE;
                    let tint = if k == Cave::Lava {
                        Color::new(1., 0.35, 0.03, opacity)
                    } else {
                        Color::new(0.05, 0.02, 0.12, opacity)
                    };
                    draw_rectangle(corner.x, corner.y, size.x, size.y, tint);
                }
                for (width, color) in [(7., ground - 0x20191a), (3., rim)] {
                    let corner = base + axis.min(Vec2::ZERO) * width;
                    let size = axis.abs() * width + axis.perp().abs() * TILE;
                    draw_rectangle(corner.x, corner.y, size.x, size.y, Color::from_hex(color));
                }
            }
        }
    }
}
