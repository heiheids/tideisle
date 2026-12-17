//! 图标上层标记：避开左上按键，独立形状辅助色觉辨识。只读取这一件，不混入已穿戴效果。
use super::*;

// 7×9 像素字模，最高位在左。每段连续亮点一次绘制。
const SIGNS: [[u8; 9]; 3] = [
    [6, 12, 24, 62, 30, 12, 24, 16, 32],
    [8, 42, 28, 8, 127, 8, 28, 42, 8],
    [8, 12, 14, 46, 63, 119, 119, 62, 28],
];
const TINT: [u32; 3] = [0xffed65, 0x75f4ff, 0xff8649];

pub fn badges(s: Stack, r: Rect) {
    if s.n != 1 || !unique(s.id) {
        return;
    }
    let ink = Color::from_hex(0x071627);
    let right = (r.x + r.w).round();
    let top = r.y.round();
    let grade = s.roll.grade;
    if grade > 0 {
        let w = grade as f32 * 5. + 1.;
        draw_rectangle(right - w - 4., top + 3., w, 6., ink);
        for n in 0..grade {
            draw_rectangle(
                right - 8. - 5. * n as f32,
                top + 4.,
                3.,
                4.,
                Color::from_hex(COLORS[grade as usize]),
            );
        }
    }
    // 固有毒性是独立标记，避开底部最多三个符石角标。
    if s.id == 364 {
        let x = right - 9.;
        let y = top + 16.;
        draw_circle(x, y, 6., ink);
        draw_circle_lines(x, y, 4., 2., Color::from_hex(0xb4ff56));
        draw_circle(x, y, 1., WHITE);
    }
    let mut ranks = if s.id == 365 { [0, 4, 0] } else { [0; 3] };
    s.roll.merge_elements(&mut ranks);
    let count = ranks.iter().filter(|&&v| v > 0).count();
    if count == 0 {
        return;
    }
    let mut x = right - 4. - 11. * count as f32;
    let y = (r.y + r.h).round() - 15.;
    draw_rectangle(x - 1., y - 2., 11. * count as f32 + 2., 13., ink);
    for (i, v) in ranks.into_iter().enumerate() {
        if v == 0 {
            continue;
        }
        let c = Color::from_hex(TINT[i]);
        for (j, &bits) in SIGNS[i].iter().enumerate() {
            let mut start = 0;
            for k in 0..8 {
                if (bits << k) & 64 == 0 {
                    if start < k {
                        draw_rectangle(
                            x + 2. + start as f32,
                            y + j as f32,
                            (k - start) as f32,
                            1.,
                            c,
                        );
                    }
                    start = k + 1;
                }
            }
        }
        x += 11.;
    }
}

#[test]
fn elements_are_stable_across_socket_order_and_gear() {
    for (mods, want) in [
        ([1, 26, 30], [0, 0, 0]),
        ([45, 31, 39], [1, 4, 5]),
        ([36, 41, 35], [5, 1, 1]),
        ([40, 0, 0], [0, 5, 0]),
    ] {
        let mut actual = [0; 3];
        Roll { grade: 4, mods }.merge_elements(&mut actual);
        assert_eq!(actual, want);
        Roll {
            grade: 4,
            mods: [33, 37, 42],
        }
        .merge_elements(&mut actual);
        assert_eq!(actual, [want[0].max(3), want[1].max(2), want[2].max(2)]);
    }
}
