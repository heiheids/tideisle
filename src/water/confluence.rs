//! 成熟水体按世界坐标合并。窄河呈青绿，宽阔水面逐渐转蓝，交界不画独立坑沿。
use super::*;
use std::{cell::RefCell, collections::HashMap};
type Pool = (Vec2, Vec2);
#[test]
fn river_into_lake() {
    let mut d = Island::default();
    d.world.nodes.clear();
    d.world.built.clear();
    d.world.fires.clear();
    d.bag[56] = crate::items::Stack {
        id: 32,
        n: 1,
        ..Default::default()
    };
    let start = vec2(-50., 40.);
    d.player = start;
    for x in 0..=5 {
        let p = start + vec2(x as f32 * 30., 0.);
        d.player = p;
        dig(&mut d, p);
    }
    assert_eq!(d.water.pits.len(), 6);
    d.time = 30.;
    for x in 3..=5 {
        for y in [-24., 24.] {
            dig(&mut d, start + vec2(x as f32 * 30., y));
        }
    }
    assert_eq!(d.water.pits.len(), 12);
    let w: Water = serde_json::from_slice(&serde_json::to_vec(&d.water).unwrap()).unwrap();
    let lake = start + Vec2::X * 120.;
    assert!(!w.fresh(lake + Vec2::Y * 24., 509.));
    let pools: Vec<_> = w.basins(510.).collect();
    for x in 0..=150 {
        let p = start + Vec2::X * x as f32;
        assert!(w.fresh(p, 510.));
        assert!(color(p, &pools).b > 0.5);
    }
    assert!(breadth(start + Vec2::X * 30., &pools) < 0.3);
    assert!(breadth(lake, &pools) > 0.8);
    assert!((40..110).any(|x| (0.35..0.75).contains(&breadth(start + Vec2::X * x as f32, &pools))));
    if let Ok(path) = std::env::var("RIVER_SAMPLE") {
        let mut img = image::RgbaImage::new(120, 60);
        for (x, y, c) in img.enumerate_pixels_mut() {
            let p = start + vec2(x as f32 * 2. - 44., y as f32 * 2. - 60.);
            let a = color(p, &pools);
            *c = image::Rgba(if a.a == 0. {
                [142, 190, 86, 255]
            } else {
                a.into()
            });
        }
        image::imageops::resize(&img, 720, 360, image::imageops::FilterType::Nearest)
            .save(path)
            .unwrap();
    }
}
const SIDE: i32 = 128;
#[test]
fn cached_tiles_match_shore_on_both_sides_of_zero() {
    let water = Water {
        soil: vec![],
        pits: (-2..=2)
            .map(|i| Basin {
                p: vec2(i as f32 * 30., 32.),
                dug: 0.,
            })
            .collect(),
    };
    let pools: Vec<_> = water.basins(FILL).collect();
    let mut joins = 0;
    for x0 in [-128., 0.] {
        let start = vec2(x0, 0.);
        let img = raster_block(start, &pools);
        for y in 0..64 {
            for x in 0..64 {
                let p = start + vec2(x as f32, y as f32) * 2. + Vec2::ONE;
                let actual = img.get_pixel(x, y);
                let expected = color(p, &pools);
                assert_eq!(<[u8; 4]>::from(actual), <[u8; 4]>::from(expected));
                let wet = water.fresh(p, FILL);
                assert_eq!(wet, actual.b > 0.5);
                if wet && pools.iter().all(|&(c, r)| shore(p - c, r) > 0.) {
                    joins += 1;
                }
            }
        }
    }
    assert!(joins > 0);
}
type Cache = HashMap<(i32, i32), (Vec<Pool>, Texture2D)>;
thread_local! {static CACHE:RefCell<Cache>=RefCell::new(HashMap::new());}

// 沿八个方向量到外岸的距离，而不是量到单坑边缘。短轴控制水色，避免长河误判为湖。
fn breadth(p: Vec2, pools: &[Pool]) -> f32 {
    let wet = |q: Vec2| bank(q, pools.iter().copied()).0 <= 0.;
    let reach = |v: Vec2| {
        (1..=10)
            .take_while(|&k| wet(p + v * (k as f32 * 4.)))
            .count()
    };
    let width = [Vec2::X, Vec2::Y, vec2(0.707, 0.707), vec2(0.707, -0.707)]
        .map(|v| (reach(v) + reach(-v)) as f32);
    let narrow = width.iter().copied().fold(20., f32::min);
    let k = ((narrow * 0.6 + width.iter().sum::<f32>() * 0.1 - 8.) / 9.).clamp(0., 1.);
    k * k * (3. - 2. * k)
}
#[cfg(test)]
fn color(p: Vec2, pools: &[Pool]) -> Color {
    shade(p, pools, |v| breadth(v, pools))
}
fn shade(p: Vec2, pools: &[Pool], depth: impl Fn(Vec2) -> f32) -> Color {
    let (s, south) = bank(p, pools.iter().copied());
    if s > 5. {
        return BLANK;
    }
    if s > 0. {
        return Color::from_hex(if s < 1.3 {
            0x51413b
        } else if s > 3.7 {
            0x85ae54
        } else if south {
            0xe6ba71
        } else {
            0x88633e
        });
    }
    // 在 16 单位世界网格上双线性混色，河口突然变宽时也不产生直线色阶。
    let base = (p / 16.).floor() * 16.;
    let f = (p - base) / 16.;
    let row = |v: Vec2| depth(v) * (1. - f.x) + depth(v + Vec2::X * 16.) * f.x;
    let deep = row(base) * (1. - f.y) + row(base + Vec2::Y * 16.) * f.y;
    let band = (p.y * 0.43 + (p.x * 0.21).cos()).sin();
    let ripple = if band > 0.48 { 0.045 } else { 0. };
    let water = vec3(0.08, 0.75, 0.60).lerp(vec3(0.055, 0.44, 0.69), deep) + Vec3::splat(ripple);
    let c = water.lerp(vec3(0.56, 0.97, 0.82), (1. + s / 5.).clamp(0., 1.));
    Color::new(c.x, c.y, c.z, 1.)
}
// 每个纹理块只需 9×9 个宽度样本。相邻块共用边界坐标，负坐标也对齐。
fn raster_block(start: Vec2, pools: &[Pool]) -> Image {
    const N: usize = SIDE as usize / 16 + 1;
    let grid: [f32; N * N] =
        std::array::from_fn(|i| breadth(start + vec2((i % N) as f32, (i / N) as f32) * 16., pools));
    let depth = |v: Vec2| {
        let k = ((v - start) / 16.).as_uvec2();
        grid[k.y as usize * N + k.x as usize]
    };
    let n = SIDE as u16 / 2;
    let mut img = Image::gen_image_color(n, n, BLANK);
    for y in 0..n {
        for x in 0..n {
            let p = start + vec2(x as f32, y as f32) * 2. + Vec2::ONE;
            img.set_pixel(x.into(), y.into(), shade(p, pools, depth));
        }
    }
    img
}
fn bake(start: Vec2, pools: &[Pool]) -> Texture2D {
    let tex = Texture2D::from_image(&raster_block(start, pools));
    tex.set_filter(FilterMode::Nearest);
    tex
}
pub(super) fn draw(d: &Island, o: Vec2) {
    let pools: Vec<_> = d
        .water
        .basins(d.time)
        .filter(|&(c, _)| {
            ((o + c - vec2(640., 360.)).abs() - vec2(640., 360.)).max_element() < 320.
        })
        .collect();
    if d.water.basins(d.time).nth(1).is_none() {
        for (p, r) in pools {
            tile(o + p, if r == LAKE { 3 } else { 2 }, d.time, true);
        }
        return;
    }
    CACHE.with_borrow_mut(|cache| {
        let side = SIDE as f32;
        let first = (-o / side).floor().as_ivec2();
        cache.retain(|&(x, y), _| {
            (first.x..=first.x + 10).contains(&x) && (first.y..=first.y + 6).contains(&y)
        });
        for y in first.y..=first.y + 6 {
            for x in first.x..=first.x + 10 {
                let start = vec2(x as f32, y as f32) * side;
                let distance = |c: Vec2, r: Vec2| {
                    ((c - c.clamp(start, start + Vec2::splat(side))).abs() - r).max_element()
                };
                if !pools.iter().any(|&(c, r)| distance(c, r) < 15.) {
                    continue;
                }
                let local: Vec<_> = pools
                    .iter()
                    .copied()
                    .filter(|&(c, r)| distance(c, r) <= 72.)
                    .collect();
                if !cache.get(&(x, y)).is_some_and(|(old, _)| *old == local) {
                    let tex = bake(start, &local);
                    cache.insert((x, y), (local, tex));
                }
                let p = o + start;
                draw_texture_ex(
                    &cache[&(x, y)].1,
                    p.x,
                    p.y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(Vec2::splat(side)),
                        ..Default::default()
                    },
                );
            }
        }
    });
    for (p, r) in pools {
        tile(o + p, if r == LAKE { 3 } else { 2 }, d.time, false);
    }
}
