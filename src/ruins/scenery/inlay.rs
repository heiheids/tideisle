//! 首领厅石嵌画。局部坐标分别沿花瓣轴向与切向，镜像雕刻两侧。
//! 不使用动画、红色填充或大面积实心地贴，以保留前摇预警的对比度。
use super::*;

pub(super) fn petal(b: Biome, h: &Theme, at: impl Fn(f32, f32) -> Vec2) {
    let dark = Color { a: 0.52, ..h.deep };
    let light = Color { a: 0.42, ..h.glow };
    let stone = Color { a: 0.38, ..h.rock };
    let tint = Color { a: 0.16, ..h.glow };
    for side in [-1., 1.] {
        let p = |x, y| at(x, y * side);
        let carve = |a: Vec2, z: Vec2| {
            draw_line(a.x, a.y, z.x, z.y, 5., dark);
            draw_line(a.x, a.y - 1., z.x, z.y - 1., 1.5, light);
        };
        match b {
            Dune => {
                // 双层阶梯与羽片沿日轮四面排列。
                draw_triangle(p(47., 0.), p(92., 41.), p(92., 0.), stone);
                for j in 0..4 {
                    let x = 62. + j as f32 * 13.;
                    carve(p(x, 5.), p(x + 14., 17. + j as f32 * 7.));
                }
                carve(p(111., 40.), p(111., 12.));
                carve(p(111., 12.), p(151., 12.));
                draw_triangle(p(117., 0.), p(134., 8.), p(149., 0.), tint);
            }
            Mangrove => {
                draw_triangle(
                    p(47., 0.),
                    p(94., 22.),
                    p(164., 0.),
                    if side > 0. { tint } else { stone },
                );
                for j in 0..4 {
                    let x = 66. + j as f32 * 19.;
                    carve(p(x, 3.), p(x + 19., [16., 21., 17., 10.][j]));
                }
                carve(p(133., 0.), p(157., 0.));
            }
            Caldera => {
                // 冷却的黑曜石断面，尖端偏向喷流旋转方向。
                let a = p(53., 0.);
                let z = p(87., 29.);
                let m = p(93., 0.);
                draw_triangle(a, m, z, if side > 0. { tint } else { stone });
                carve(a, z);
                carve(z, m);
                if side < 0. {
                    let tip = p(147., 25.);
                    draw_triangle(m, p(114., -13.), tip, tint);
                    carve(m, tip);
                    carve(tip, p(114., -13.));
                }
            }
            Snow => {
                // 六棱冰花，主脉两侧为成对晶枝。
                draw_triangle(p(52., 0.), p(95., 14.), p(156., 0.), tint);
                for x in [74., 104., 134.] {
                    carve(p(x, 0.), p(x + 23., 20.));
                    carve(p(x + 23., 20.), p(x + 23., 32.));
                }
            }
            Grove => {
                draw_triangle(p(42., 0.), p(102., 43.), p(146., 0.), tint);
                carve(p(50., 0.), p(95., 22.));
                carve(p(95., 22.), p(137., 14.));
                carve(p(87., 0.), p(115., 10.));
            }
            Cedar | Meadow => {
                draw_triangle(
                    p(46., 0.),
                    p(83., 17.),
                    p(122., 0.),
                    if side > 0. { tint } else { stone },
                );
                carve(p(54., 0.), p(83., 17.));
                carve(p(83., 17.), p(117., 0.));
                carve(p(122., 0.), p(104., 24.));
                carve(p(104., 24.), p(104., 37.));
                carve(p(143., 0.), p(124., 18.));
            }
        }
        // 每瓣末端两片断开的嵌边，不构成可误读为技能范围的闭合圆环。
        let len = match b {
            Dune => 103.,
            Mangrove => 51.,
            Caldera => 86.,
            _ => 70.,
        };
        let a = p(189., 17.);
        let z = p(189., len);
        carve(a, z);
        carve(z, p(179., len + 10.));
        draw_triangle(p(195., 17.), p(195., len), p(203., len), stone);
        carve(p(184., 22.), p(184., len - 7.));
    }
}
