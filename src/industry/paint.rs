//! 工业设施只读世界快照。方向和连接取自物流、供电使用的同一组格心，不保存动画状态。
use super::{Transfer, Unit, catalog::*, production};
use crate::{save::Island, ui::Ui, viewport};
use macroquad::prelude::*;
use std::collections::HashSet;

mod chassis;
mod effects;

fn line(a: Vec2, b: Vec2, width: f32, hex: u32) {
    draw_line(a.x, a.y, b.x, b.y, width, Color::from_hex(hex));
}
fn square(p: Vec2, h: f32, hex: u32) {
    draw_rectangle(p.x - h, p.y - h, h * 2., h * 2., Color::from_hex(hex));
}
fn outline(p: Vec2, h: f32, width: f32, hex: u32) {
    draw_rectangle_lines(
        p.x - h,
        p.y - h,
        h * 2.,
        h * 2.,
        width,
        Color::from_hex(hex),
    );
}

/// 大型机器占四个小格，电缆接到任一格都应有接头。只索引屏幕及其外一圈。
fn contacts(grid: &mut HashSet<IVec2>, s: &Unit) {
    if matches!(s.id, CABLE | FARM) || production::mechanical(s.id) {
        if s.half() == 20. {
            grid.insert(s.p.as_ivec2());
        } else {
            for x in [-20, 20] {
                for y in [-20, 20] {
                    grid.insert(s.p.as_ivec2() + ivec2(x, y));
                }
            }
        }
    }
}

pub(super) fn draw_cables(d: &Island, o: Vec2) {
    let units = &d.world.factory.units;
    if units.is_empty() {
        return;
    }
    let visible = viewport::expanded(Rect::new(-120., -120., 1520., 960.));
    let near = units.iter().filter(|s| visible.contains(s.p + o));
    let mut grid = HashSet::new();
    for s in near.clone() {
        contacts(&mut grid, s);
    }
    for s in near.filter(|s| s.id == CABLE) {
        cable(s, s.p + o, &grid);
    }
}

pub(super) fn draw(d: &Island, o: Vec2, u: &Ui, t: f32, crops: &Texture2D) {
    let units = &d.world.factory.units;
    if units.is_empty() {
        return;
    }
    let visible = viewport::expanded(Rect::new(-120., -120., 1520., 960.));
    for s in units.iter().filter(|s| visible.contains(s.p + o)) {
        let p = s.p + o;
        match s.id {
            ROAD => {
                square(p, 20., 0x444557);
                outline(p, 20., 1., 0x383948);
                for (x, y) in [(-11., 7.), (3., -9.), (12., 12.), (-14., -14.)] {
                    square(p + vec2(x, y), 1., 0x5a5864);
                }
            }
            BELT | PIPE => lane(s, p, u, t),
            FARM => {
                super::tray::draw(s, p, u, Some(crops));
                effects::irrigation(s, p, t);
            }
            CABLE => (),
            _ => machine(s, p, u, t),
        }
    }
    // 只画最终会响应点击的那一格，边界像素与 pick 保持一致。
    if let Some(i) = super::pick(&d.world, u.cursor - o) {
        let s = &units[i];
        outline(s.p + o, s.half(), 5., 0x122535);
        outline(s.p + o, s.half(), 2., 0xffe78f);
    }
    // 空手或持线时可定位被工厂盖住的线缆，取线不需要先拆机器。
    let hand = d.bag[56 + d.selected];
    if (hand.n == 0 || hand.id == CABLE)
        && let Some(i) = super::cable_at(&d.world, u.cursor - o)
    {
        let s = &units[i];
        outline(
            s.p + o,
            17.,
            2.,
            if s.powered { 0xffd760 } else { 0xcb8157 },
        );
    }
}

fn arrow(p: Vec2, dir: Vec2, hex: u32) {
    let side = vec2(-dir.y, dir.x);
    for sign in [-1., 1.] {
        let a = p - dir * 3. + side * sign * 5.;
        let b = p + dir * 3.;
        line(a, b, 4., 0x142637);
        line(a, b, 2., hex);
    }
}

fn lane(s: &Unit, p: Vec2, u: &Ui, t: f32) {
    let dir = s.forward();
    let side = vec2(-dir.y, dir.x);
    let pipe = s.id == PIPE;
    let rail = if pipe { 0x509dad } else { 0x998877 };
    let start = p - dir * 20.;
    let end = p + dir * 20.;
    line(start, end, if pipe { 24. } else { 36. }, 0x1c2b38);
    line(start, end, if pipe { 20. } else { 32. }, rail);
    line(
        start,
        end,
        if pipe { 13. } else { 25. },
        if pipe { 0x17485d } else { 0x39434c },
    );
    let shift = if s.work_ticks > 0 {
        (t * 40.).rem_euclid(8.)
    } else {
        0.
    };
    if pipe {
        for v in [-15., 15.] {
            let q = p + dir * v;
            line(q - side * 11., q + side * 11., 4., 0x92bfc7);
        }
    } else {
        for j in 0..5 {
            let q = start + dir * ((8. * j as f32 + shift).clamp(1., 39.));
            line(q - side * 11., q + side * 11., 2., 0x5a636b);
        }
    }
    if let Some(item) = s.output.first().filter(|v| v.n > 0) {
        // 货物不凭渲染时间跨格移动，堵塞时仍停在真实所在格。
        let q = p - dir * 3.;
        draw_circle(q.x, q.y, 12., Color::from_hex(0x122334));
        u.icon(item.id, q, 22.);
    }
    if s.work_ticks > 0 {
        for sign in [-1., 1.] {
            let q = p + side * sign * if pipe { 9. } else { 15. } + dir * (shift * 4. - 16.);
            line(
                q - dir * 3.,
                q + dir * 3.,
                3.,
                if pipe { 0x99ffff } else { 0xffdb78 },
            );
        }
    }
    arrow(p + dir * 14., dir, if pipe { 0x8ff5ff } else { 0xffce6f });
}

fn cable(s: &Unit, p: Vec2, grid: &HashSet<IVec2>) {
    let copper = if s.powered { 0xffd760 } else { 0x9b6643 };
    for dir in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
        if grid.contains(&(s.p.as_ivec2() + dir * 40)) {
            let end = p + dir.as_vec2() * 20.;
            line(p, end, 10., 0x1c2c38);
            line(p, end, 4., copper);
        }
    }
    square(p, 8., 0x152737);
    square(p, 6., 0x546071);
    square(p, 3., copper);
}

fn machine(s: &Unit, p: Vec2, u: &Ui, t: f32) {
    let h = s.half();
    let face = chassis::draw(s, p, u);
    effects::machine(s, face, t);

    if production::mechanical(s.id) {
        // 上方左起依次为供电和润滑。红灯缺电，橙灯缺油，正常时分别亮绿和蓝。
        // 小机箱留出中间的纵向流向标和箱侧挡板，灯改放两角。
        let small = h == 20.;
        let a = p + if small {
            vec2(-13., -14.)
        } else {
            vec2(-30., -34.)
        };
        for (offset, color) in [
            (0., if s.powered { 0x63f39d } else { 0xff6158 }),
            (
                if small { 26. } else { 9. },
                if s.oil > 0. || s.lube.n > 0 {
                    0x7edbff
                } else {
                    0xffab3b
                },
            ),
        ] {
            if s.id == STORAGE && offset != 0. {
                continue;
            }
            let q = a + Vec2::X * offset;
            square(q, if small { 3. } else { 4. }, 0x102732);
            square(q, if small { 2. } else { 2.5 }, color);
        }
    }
    if h == 40. && s.progress > 0. {
        let progress = (s.progress / production::duration(s).max(0.2)).clamp(0., 1.);
        let a = p + vec2(-27., 34.);
        line(a, a + Vec2::X * 54., 5., 0x102632);
        line(a, a + Vec2::X * (54. * progress), 3., 0x7fe2a2);
    }
}

/// 施工预览与实体共用朝向和底座，尤其避免静态图上的双箭头干扰入库方向。
pub fn preview(d: &Island, id: usize, p: Vec2, u: &Ui, t: f32) {
    let mut s = Unit::new(id, Vec2::ZERO);
    match id {
        BELT | PIPE => {
            if id == BELT {
                s.direction = d.belt_direction;
            }
            lane(&s, p, u, t);
        }
        FARM => super::tray::draw(&s, p, u, None),
        ROAD | CABLE => u.icon(id, p, 38.),
        _ => {
            chassis::draw(&s, p, u);
        }
    }
}
