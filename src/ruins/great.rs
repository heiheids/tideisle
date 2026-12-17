//! 远洋遗迹按视口绘制地表，三种地板与不可走区域使用同一套碰撞格。
use super::{Interior, SIDE, TILE};
use crate::dungeon::Theme::{self, *};
use macroquad::prelude::*;

fn tile(q: Vec2, theme: Theme, h: u32, t: f32, open: bool) {
    let col = Color::from_hex;
    let shade = match theme {
        Hive => [0x29181f, 0x704330, 0x784a35, 0x955838],
        Necropolis => [0x161629, 0x474258, 0x514a66, 0x615878],
        Palace => [0x071c38, 0x165468, 0x205d70, 0x357784],
    };
    let pulse = (t * 1.6 + (h % 83) as f32).sin();
    if open {
        draw_rectangle(q.x - 28., q.y - 28., TILE, TILE, col(shade[1]));
        draw_rectangle(q.x - 27., q.y - 27., 54., 54., col(shade[2]));
        match theme {
            Hive => {
                draw_poly_lines(q.x, q.y, 6, 25., 30., 3., col(shade[3]));
                if h.is_multiple_of(5) {
                    draw_poly(q.x, q.y, 6, 12., 30., col(0x865034));
                    draw_poly(q.x, q.y, 6, 6., 30., col(0xb37237));
                }
            }
            Necropolis => {
                draw_rectangle(q.x - 27., q.y - 27., 54., 3., col(shade[3]));
                draw_rectangle(q.x - 27., q.y + 23., 54., 4., col(0x3c374d));
                if h.is_multiple_of(4) {
                    draw_poly_lines(q.x, q.y, 4, 19., 0., 3., col(shade[3]));
                    draw_rectangle(q.x - 2., q.y - 9., 4., 18., col(0x867497));
                    draw_rectangle(q.x - 6., q.y - 4., 12., 3., col(0x867497));
                }
            }
            Palace => {
                for dir in [-1., 1.] {
                    draw_line(
                        q.x,
                        q.y + 12.,
                        q.x + dir * 28.,
                        q.y - 12.,
                        2.,
                        col(shade[3]),
                    );
                }
                if h.is_multiple_of(5) {
                    draw_poly(q.x, q.y - 3., 4, 5. + pulse, 0., col(0x49a7ac));
                }
            }
        }
        return;
    }
    match theme {
        Hive => {
            draw_poly(q.x, q.y, 6, 27., 30., col(0x48252a));
            draw_poly(q.x, q.y, 6, 21., 30., col(0x1c131f));
            if h.is_multiple_of(3) {
                for dx in [-8., 8.] {
                    draw_ellipse(q.x + dx, q.y, 7., 12. + pulse, 0., col(0xbd692f));
                    draw_ellipse(q.x + dx - 2., q.y - 4., 3., 5., 0., col(0xffcc74));
                }
            }
        }
        Necropolis => {
            if h.is_multiple_of(3) {
                draw_rectangle(q.x - 17., q.y + 14., 34., 7., col(0x473e60));
                draw_rectangle(q.x - 11., q.y - 14., 22., 28., col(0x342e48));
                draw_triangle(
                    q + vec2(-11., -14.),
                    q + vec2(11., -14.),
                    q - Vec2::Y * 22.,
                    col(0x564967),
                );
                draw_rectangle(q.x - 2., q.y - 10., 4., 17., col(0x9572a3));
                draw_rectangle(q.x - 6., q.y - 6., 12., 3., col(0x9572a3));
            } else if h.is_multiple_of(7) {
                draw_circle(
                    q.x,
                    q.y,
                    9. + pulse * 3.,
                    Color::from_rgba(92, 252, 201, 38),
                );
                draw_poly(q.x, q.y - 3. * pulse, 4, 4., 0., col(0x78ebc6));
            }
        }
        Palace => {
            let x = q.x + (h % 31) as f32 - 15.;
            let y = q.y + 22. - (t * 11. + (h % 47) as f32) % 44.;
            draw_circle_lines(x, y, 3. + (h % 6) as f32, 1.5, col(0x22557d));
            draw_circle(x - 2., y - 2., 1.5, col(0x5492a8));
            if h.is_multiple_of(5) {
                draw_ellipse(q.x, q.y, 18. + pulse, 3., 0., col(0x173d60));
            }
        }
    }
}

pub(super) fn draw(room: &Interior, origin: Vec2, theme: Theme, t: f32) {
    let b = crate::viewport::bounds();
    let o = origin.round();
    let dark = match theme {
        Hive => 0x29181f,
        Necropolis => 0x161629,
        Palace => 0x071c38,
    };
    draw_rectangle(b.x, b.y, b.w, b.h, Color::from_hex(dark));
    let lo = ((b.point() - o) / TILE).floor().max(Vec2::ZERO).as_uvec2();
    let hi = ((b.point() + b.size() - o) / TILE)
        .ceil()
        .min(Vec2::splat(SIDE as f32))
        .as_uvec2();
    let f = &room.plan.floor;
    for y in lo.y..hi.y {
        for x in lo.x..hi.x {
            let k = y as usize * SIDE + x as usize;
            let p = o + vec2(x as f32, y as f32) * TILE;
            let h = (k as u32).wrapping_mul(0x9e3779b9);
            let h = (h ^ (h >> 16)).wrapping_mul(0x85ebca6b) >> 8;
            tile(p + Vec2::splat(TILE / 2.), theme, h, t, f[k]);
            if !f[k] {
                continue;
            }
            for (next, delta, axis) in [
                (k - 1, Vec2::ZERO, Vec2::X),
                (k + 1, Vec2::X, -Vec2::X),
                (k - SIDE, Vec2::ZERO, Vec2::Y),
                (k + SIDE, Vec2::Y, -Vec2::Y),
            ] {
                if f[next] {
                    continue;
                }
                for (w, shade) in [(8., dark), (4., theme.accent())] {
                    let q = p + delta * (TILE - w);
                    let size = axis.abs() * w + axis.perp().abs() * TILE;
                    draw_rectangle(q.x, q.y, size.x, size.y, Color::from_hex(shade));
                }
            }
        }
    }
    let Some(boss) = room.plan.guards.iter().find(|g| g.rank == 2) else {
        return;
    };
    let c = o + boss.p;
    let n = match theme {
        Hive => 6,
        Necropolis => 4,
        Palace => 12,
    };
    let mut color = Color::from_hex(theme.accent());
    color.a = 0.68;
    for r in [192., 206., 245.] {
        draw_poly_lines(c.x, c.y, n, r, 0., 6., color);
    }
    for i in 0..n {
        let a = std::f32::consts::TAU * i as f32 / n as f32;
        let q = c + Vec2::from_angle(a) * 224.;
        draw_poly(q.x, q.y, 4, 11., a.to_degrees(), color);
    }
}
