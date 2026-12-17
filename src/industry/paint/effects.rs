//! 不使用全局随机数。机械臂跟随真实生产进度，缺电、缺油和满仓时不会空转。
use super::*;

// 对齐图集的 48 格逻辑画布，所有局部动效都锚在抬高的机盖而非占地中心。
fn at(face: Vec2, x: f32, y: f32) -> Vec2 {
    face + (vec2(x, y) - Vec2::splat(23.5)) * (80. / 56.)
}

fn bolt(face: Vec2, t: f32) {
    let light = 0.5 + 0.5 * (t * 8.).sin();
    let q = at(face, 34., 25.);
    draw_circle(
        q.x,
        q.y,
        9. + light * 2.,
        Color::new(1., 0.86, 0.24, light * 0.23),
    );
    let color = Color::new(1., 0.72 + light * 0.28, 0.12 + light * 0.84, 1.);
    let a = at(face, 28., 27.);
    let b = at(face, 37., 16.);
    let c = at(face, 34., 23.);
    let d = at(face, 40., 23.);
    let e = at(face, 29., 34.);
    let f = at(face, 32., 27.);
    for (i, j, k) in [(a, b, c), (a, c, f), (c, d, f), (d, e, f)] {
        draw_triangle(i, j, k, color);
    }
    for y in [20., 24., 28.] {
        line(
            at(face, 11., y),
            at(face, 11. + light * 9., y),
            2.,
            0x78fff1,
        );
    }
}

fn fire(q: Vec2, t: f32) {
    let flicker = (t * 12.).sin();
    draw_circle(q.x, q.y - 4., 11. + flicker, Color::new(1., 0.39, 0., 0.34));
    for i in -1..=1 {
        let a = q + Vec2::X * (i as f32 * 4.);
        let height = 13. - 4. * (i as f32).abs() + 3. * (t * 10. + i as f32 * 2.).sin();
        draw_triangle(
            a - Vec2::X * 4.,
            a + vec2(2. * flicker, -height),
            a + Vec2::X * 4.,
            Color::from_hex(0xffaf28),
        );
    }
    line(q - Vec2::X * 4., q + Vec2::X * 4., 4., 0xfffad0);
    for i in [0., 0.5] {
        let rise = (1.3 * t + i).rem_euclid(1.);
        square(
            q + vec2(5. * (rise * 5. + i * 6.).sin(), -9. - 21. * rise),
            1.8 - rise,
            0xffed78,
        );
    }
}

fn rotor(q: Vec2, t: f32) {
    for i in 0..3 {
        let angle = t * 3. + i as f32 * std::f32::consts::TAU / 3.;
        let axis = vec2(angle.cos(), angle.sin());
        line(q + axis * 3., q + axis * 11., 4., 0x804126);
        line(q + axis * 3., q + axis * 10., 2., 0xffef8b);
    }
    square(q, 2., 0xfffae4);
}

fn generating(s: &Unit) -> bool {
    // 最后一拍先扣空桶、下一拍才自动换桶，备料充足时闪电不应在换桶处中断。
    s.powered
        && (s.oil > 0. || s.lube.n > 0)
        && (s.fuel > 0. || crate::items::count(&s.input, FUEL) > 0)
}

pub(super) fn machine(s: &Unit, p: Vec2, t: f32) {
    if s.id == GENERATOR {
        if generating(s) {
            bolt(p.round(), t);
        }
        return;
    }
    if s.id == LOGGER {
        arm(s, p);
    }
    if s.work_ticks == 0 {
        return;
    }
    let p = p.round(); // 与机身贴图的像素取整一致，移动镜头时不在贴图上滑动。
    let wave = (t * 7.).sin();
    match s.id {
        KILN => fire(at(p, 24., 33.), t),
        SMELTER => fire(at(p, 21., 30.), t),
        ASSEMBLER => rotor(at(p, 26., 17.), t),
        LATHE => rotor(at(p, 25., 30.), t * 2.),
        MINER => {
            for i in 0..3 {
                let y = 16. + i as f32 * 4. + (t * 12.).rem_euclid(4.);
                let w = (33. - y) * 0.46;
                line(
                    at(p, 23.5 - w, y + 1.),
                    at(p, 23.5 + w, y - 1.),
                    2.5,
                    0xdbfeff,
                );
            }
            for side in [-1., 1.] {
                square(
                    at(p, 23.5 + side * (6. + wave * 3.), 33. - wave.abs() * 3.),
                    2.,
                    0xffcb63,
                );
            }
        }
        PUMP | STILL => {
            // 泵的竖管向上压送；蒸馏器顶管从锅炉流向冷凝罐。
            for i in [0., 0.5] {
                let flow = (t * 1.25 + i).rem_euclid(1.);
                let q = if s.id == PUMP {
                    at(p, 36., 31. - 13. * flow)
                } else {
                    at(p, 11. + 24. * flow, 7.)
                };
                square(q, 2.4, 0xffffbf);
            }
            if s.id == PUMP {
                let q = at(p, 17., 10.);
                draw_circle(q.x, q.y, 6., Color::from_hex(0xd9edf7));
                line(q, q + vec2(5. * wave, -4.), 2.5, 0xd23732);
            }
        }
        PROCESSOR => {
            for i in 0..3 {
                let angle = t * 5. + i as f32 * 2.1;
                let q = at(p, 24. + angle.cos() * 7., 20. + angle.sin() * 4.);
                draw_circle(q.x, q.y, 3., Color::from_hex(0xe4512e));
                square(q - Vec2::ONE, 1.5, 0xffea96);
            }
        }
        STORAGE => {
            if let Some((dir, _)) = chassis::flow(s) {
                square(
                    p + vec2(1., 2.) + dir * ((t * 5.).rem_euclid(1.) * 16. - 8.),
                    2.5,
                    0xffffff,
                );
            }
        }
        _ => {}
    }
}

pub(super) fn irrigation(s: &Unit, p: Vec2, t: f32) {
    if !s.powered {
        return;
    }
    for (k, bed) in s.plants.iter().enumerate() {
        if bed.crop != 0 && bed.ticks > 0 && s.output[k].n == 0 {
            let center = super::super::tray::center(Vec2::ZERO, k) * 0.88;
            let drop = (t * 1.3 + k as f32 * 0.37).rem_euclid(1.);
            let q = p + center + vec2(-12., drop * 23. - 11.);
            line(q - Vec2::Y * 3., q, 3., 0x49dafa);
            square(q, 1.5, 0xe4ffff);
        }
    }
}

#[test]
fn bolt_needs_generation_not_just_stock_or_a_stale_power_bit() {
    let mut s = Unit::new(GENERATOR, Vec2::ZERO);
    s.oil = 1.;
    s.fuel = 1.;
    assert!(!generating(&s));
    s.powered = true;
    assert!(generating(&s));
    s.fuel = 0.;
    assert!(!generating(&s));
    assert!(crate::items::add(&mut s.input, FUEL, 1));
    assert!(generating(&s));
    s.oil = 0.;
    assert!(!generating(&s));
    assert!(crate::items::add(s.intake(LUBE), LUBE, 1));
    assert!(generating(&s));
}

fn arm(s: &Unit, p: Vec2) {
    let cycle = (s.progress / production::duration(s)).clamp(0., 1.);
    let reach = (std::f32::consts::PI * cycle).sin();
    let hinge = p + vec2(1., 6.);
    let joint = p + vec2(4. + reach * 15., -26. + reach * 7.);
    let claw = p + vec2(18. + reach * 13., -7. + reach * 21.);
    for (a, b) in [(hinge, joint), (joint, claw)] {
        line(a, b, 9., 0x142d3b);
        line(a, b, 5., 0xf5ab46);
    }
    for v in [hinge, joint, claw] {
        draw_circle(v.x, v.y, 5., Color::from_hex(0x243c4a));
        draw_circle(v.x, v.y, 2.5, Color::from_hex(0xc7d2ca));
    }
    for sign in [-1., 1.] {
        let finger = claw + vec2(sign * 5., 4.);
        let tip = claw + vec2(sign * (4. - reach * 3.), 10.);
        line(claw, finger, 3., 0x96afbc);
        line(finger, tip, 3., 0x96afbc);
    }
}
