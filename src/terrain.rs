//! 地形快照与按需烘焙。地图无固定贴图边界；每个像素的取样只依赖世界坐标。
//! 重建 Sea 即丢弃旧缓存，填海与切换存档不需要另外维护失效列表。
use crate::world::{self, World};
use macroquad::prelude::*;
use std::{cell::RefCell, collections::HashMap};

const RAW_FILL: usize = usize::MAX;
const GRASS_FILL: usize = usize::MAX - 2;
#[test]
fn irregular_bays_match_collision_and_map() {
    let w = World::seeded(73);
    let sea = Sea::bake(&w);
    for s in &w.isles {
        // 同一图块内 48 条射线共享一次筛选，保留全部采样断言。
        let mut tiles = HashMap::new();
        for spoke in 0..48 {
            let axis = Vec2::from_angle(spoke as f32 * std::f32::consts::TAU / 48.);
            for j in 0..24 {
                let p = s.p + axis * s.r * j as f32 * 0.05;
                let tile = (p / TILE).floor() * TILE;
                let field = tiles
                    .entry(tile.as_ivec2())
                    .or_insert_with(|| Field::around(&sea.discs, tile));
                // 海图在采样点应用 Isle::distance；若有开挖或填海，另由对应测试验证。
                let map = s.distance(p);
                if map < 55. {
                    assert!((map - w.distance(p)).abs() < 0.01);
                    assert_eq!(w.region(p), Some(s));
                }
                assert!((field.sample(p).0 - w.distance(p).min(DEEP)).abs() < 0.01);
            }
        }
    }
}
#[test]
fn inlet_samples_match_walk_surface() {
    let mut w = crate::save::Island::default().world;
    for p in [vec2(240., 0.), w.isles[0].p + Vec2::X * 100.] {
        w.inlets.push(p);
        let sea = Sea::bake(&w);
        let field = Field::around(&sea.discs, p - Vec2::splat(64.));
        for x in -60..60 {
            for y in -60..60 {
                let q = p + vec2(x as f32, y as f32);
                assert!((field.sample(q).0 - w.distance(q)).abs() < 0.01);
            }
        }
    }
}
#[test]
fn grid_holes_and_refill_follow_collision() {
    let mut w = World::new();
    let p = vec2(260., 20.);
    w.digs.extend([p, p - Vec2::X * world::BLOCK]);
    for filled in [false, true] {
        if filled {
            assert!(w.place(287, p, 0.));
        }
        let sea = Sea::bake(&w);
        let field = Field::around(&sea.discs, p - Vec2::splat(120.));
        for x in -120..60 {
            for y in -60..60 {
                let q = p + vec2(x as f32, y as f32);
                assert!((field.sample(q).0 - w.distance(q)).abs() < 0.01);
            }
        }
    }
}
#[test]
fn mixed_grid_and_loam_change_together() {
    let mut w = World::new();
    w.nodes.clear();
    let p = vec2(260., 20.);
    let q = vec2(200., 0.);
    let gravel = q + Vec2::Y * 40.;
    w.digs.extend([p, q, gravel]);
    assert!(w.valid_digs());
    assert!(w.place(368, p, 15.));
    assert!(w.place(369, q, 15.));
    assert!(w.place(370, gravel, 15.));
    let mut w: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
    for (time, green) in [(254.99, false), (255., true)] {
        w.settle(time);
        let sea = Sea::bake(&w);
        let field = Field::around(&sea.discs, q - Vec2::splat(80.));
        for x in -60..110 {
            for y in -45..85 {
                let point = q + vec2(x as f32, y as f32);
                assert!((field.sample(point).0 - w.distance(point)).abs() < 0.01);
            }
        }
        assert_eq!(w.fill_item(0), if green { 63 } else { 368 });
        assert_eq!(w.fill_item(1), if green { 367 } else { 369 });
        assert_eq!(w.fill_item(2), 370);
        for at in [p, q] {
            assert_eq!(field.sample(at).1, if green { GRASS_FILL } else { 368 });
        }
        assert_eq!(field.sample(gravel).1, 286);
    }
}
#[test]
fn fill_texture_survives_settling() {
    let mut w = crate::save::Island::default().world;
    let p = vec2(660., 20.);
    w.patches.push(p - Vec2::X * 80.);
    w.isles.clear();
    let materials = [286, 287, 346, 347, 348, 349, 350, 351, 352];
    let centers = |i: usize| p + Vec2::X * (i as f32 * 80.);
    for (i, item) in materials.into_iter().enumerate() {
        assert!(w.place(item, centers(i), 0.));
    }
    for time in [0., 300.] {
        w.settle(time);
        let sea = Sea::bake(&w);
        for (i, item) in materials.into_iter().enumerate() {
            let center = centers(i);
            let field = Field::around(&sea.discs, center);
            assert_eq!(field.sample(center), (w.distance(center), item));
        }
    }
}
#[test]
fn soil_greens_after_exactly_one_day_and_keeps_a_beach() {
    for placed in [0., 120., 120.01, 219.] {
        let dawn = placed + 240.;
        let mut w = crate::save::Island::default().world;
        let p = vec2(660., 20.);
        w.patches.push(p - Vec2::X * 80.); // 旧圆岸旁续建方块
        assert!(w.place(11, p, placed));
        let rim = p + Vec2::X * 45.;
        assert!(w.walkable(p) && !w.walkable(rim));
        let mut w: World = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        assert!(!w.settle(dawn - 0.01));
        let raw = Sea::bake(&w);
        assert_eq!(
            Field::around(&raw.discs, p).sample(rim),
            (w.distance(rim), RAW_FILL)
        );
        assert!(w.settle(dawn) && w.walkable(rim));
        assert!(!w.settle(dawn + 240.));
        let mature = Sea::bake(&w);
        let field = Field::around(&mature.discs, p);
        for point in [p, p + Vec2::splat(40.), rim] {
            let (depth, material) = field.sample(point);
            assert_eq!((depth, material), (w.distance(point), GRASS_FILL));
            let c = inland(point, depth, material, 0.5, 0.5, 0.5);
            assert_eq!(c.y > c.x, point != rim, "{point:?}: {c:?}");
        }
        let old = serde_json::to_value(&w).unwrap();
        assert!(old.get("settling").is_none());
        assert!(serde_json::from_value::<World>(old).unwrap().walkable(rim));
    }
}
#[test]
fn build_from_home_and_cross_block_seams_at_high_tide() {
    let mut w = crate::save::Island::default().world;
    let mut starts = 0;
    for y in -4..=4 {
        for x in -6..=6 {
            let p = vec2(x as f32, y as f32) * 80. + Vec2::splat(20.);
            if w.valid(11, p) {
                starts += 1;
            }
        }
    }
    assert!(starts >= 4, "{starts}");
    let p = vec2(660., 20.);
    w.patches.push(p - Vec2::X * 80.);
    for offset in [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::ONE] {
        let q = p + offset * 80.;
        assert!(w.place(11, q, 0.));
        assert!(!w.place(11, q, 0.));
        for x in [-20., 20.] {
            for y in [-20., 20.] {
                let s = q + vec2(x, y);
                assert_eq!(crate::settlement::snap(250, s), s);
                assert!(w.place(250, s, 0.));
            }
        }
    }
    for t in [60., 300.] {
        w.settle(t);
        let sea = Sea::bake(&w);
        let field = Field::around(&sea.discs, p);
        for x in 0..=80 {
            for y in 0..=80 {
                let s = p + vec2(x as f32, y as f32);
                assert!(crate::shore::land(&w, s, t));
                assert_eq!(field.sample(s).0, w.distance(s));
            }
        }
    }
}
const SIDE: i32 = 128; // 每纹素占 2×2 世界单位
const TILE: f32 = (SIDE * 2) as f32;
const DEEP: f32 = 220.; // 在此距离外海色与岸线完全无关
const HALO: i32 = 6; // 最高草叶 5 像素，另留 1 像素花瓣

type Key = (i32, i32);
fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x as u32)
        .wrapping_mul(374761393)
        .wrapping_add((y as u32).wrapping_mul(668265263));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}
pub(crate) fn sandy_shore(p: Vec2, distance: f32) -> bool {
    distance > -24. - noise(p / 39.) * 17.
}

fn noise(p: Vec2) -> f32 {
    let q = p.floor();
    let (x, y) = (q.x as i32, q.y as i32);
    let f = p - q;
    let a = hash(x, y) * (1. - f.x) + hash(x + 1, y) * f.x;
    let b = hash(x, y + 1) * (1. - f.x) + hash(x + 1, y + 1) * f.x;
    a + (b - a) * f.y
}
fn rgb(c: u32) -> Vec3 {
    vec3((c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32)
}
fn paint(img: &mut Image, x: i32, y: i32, c: Vec3) {
    if (0..SIDE).contains(&x) && (0..SIDE).contains(&y) {
        let k = ((y * SIDE + x) * 4) as usize;
        img.bytes[k..k + 4].copy_from_slice(&[c.x as u8, c.y as u8, c.z as u8, 255]);
    }
}

#[derive(Clone, Copy)]
struct Disc {
    square: bool,
    biome: crate::biome::Biome,
    phase: f32,
    shape: u32,
    center: Vec2,
    radius: f32,
    ore: usize,
}

/// 每块只评估可能影响本块的距离场。主岛的各个变形椭圆全部在此矩形内；
/// x 轴压缩为 0.83，裁剪时需要以相应比例增加水色过渡带。
struct Field {
    home: bool,
    nearby: Vec<Disc>,
    cuts: Vec<Vec2>,
    digs: Vec<Vec2>,
    fill_start: usize,
}
impl Field {
    fn around(discs: &[Disc], start: Vec2) -> Self {
        let min = start - Vec2::splat(2. * HALO as f32);
        let max = start + Vec2::splat(TILE + 2. * HALO as f32);
        let nearest = Vec2::ZERO.clamp(min, max).abs();
        let home = nearest.x < 480. + DEEP / 0.83 && nearest.y < 300. + DEEP;
        let mut nearby: Vec<_> = discs
            .iter()
            .copied()
            .filter(|d| {
                d.center.distance_squared(d.center.clamp(min, max))
                    <= (DEEP + d.radius * if d.square { 1.42 } else { 1.16 }).powi(2)
            })
            .collect();
        let fill_start = nearby
            .iter()
            .position(|d| d.ore == usize::MAX - 1)
            .unwrap_or(nearby.len());
        let mut cuts = Vec::new();
        let mut digs = Vec::new();
        nearby.retain(|d| {
            if d.ore == usize::MAX - 1 {
                if d.square {
                    digs.push(d.center);
                } else {
                    cuts.push(d.center);
                }
                false
            } else {
                true
            }
        });
        Self {
            home,
            nearby,
            cuts,
            digs,
            fill_start,
        }
    }
    fn excavated(&self, dist: f32, p: Vec2) -> f32 {
        world::excavate_grid(world::excavate(dist, p, &self.cuts), p, &self.digs)
    }
    fn sample(&self, p: Vec2) -> (f32, usize) {
        let mut dist = if self.home {
            world::base(p).min(DEEP)
        } else {
            DEEP
        };
        let mut ore = 0;
        for (i, d) in self.nearby.iter().enumerate() {
            if i == self.fill_start {
                dist = self.excavated(dist, p);
            }
            let delta = if d.square {
                world::patch_distance(p - d.center, d.radius, true)
            } else {
                world::shoreline(d.biome, d.shape, d.phase, d.radius, p - d.center)
            };
            if delta < dist {
                dist = delta;
                ore = d.ore;
            }
        }
        if self.fill_start == self.nearby.len() && !(self.cuts.is_empty() && self.digs.is_empty()) {
            dist = self.excavated(dist, p);
        }
        (dist, ore)
    }
}

/// 开阔海面的长条细波与大尺度海流共用一个连续噪声场，无平铺接缝。
fn ocean(p: Vec2, d: f32, n: f32, m: f32) -> Vec3 {
    if d < 3.5 {
        return rgb(0xfffadd);
    }
    if d < 9. {
        return rgb(0x9aead1);
    }
    let depth = d + 34. * (n - 0.5) + 15. * (m - 0.5);
    let shade = noise(p * vec2(0.043, 0.23));
    let current = noise(p * vec2(0.004, 0.009));
    let deep = rgb(0x19598e).lerp(rgb(0x2988aa), current);
    rgb(0x83e5c5)
        .lerp(rgb(0x30bbba), (depth / 77.).clamp(0., 1.))
        .lerp(deep, ((depth - 53.) / 125.).clamp(0., 1.))
        + Vec3::splat((shade - 0.5) * 18. + n * 7.)
}

fn inland(p: Vec2, d: f32, ore: usize, n: f32, m: f32, r: f32) -> Vec3 {
    // 沙砾用散落石子，石头用冷灰色裂纹岩板，固结后仍保留材质。
    if ore == 286 {
        let c = if r > 0.80 || m > 0.70 {
            rgb(0x81756b)
        } else {
            rgb(0xcba36d)
        };
        return c + Vec3::splat((n * 5.).floor() * 5. + r * 26.);
    }
    if ore == 287 {
        let vein = (noise(p / 27.) + m * 0.15 - 0.55).abs();
        let c = if vein < 0.028 {
            rgb(0x505968)
        } else if vein < 0.063 {
            rgb(0x98acba)
        } else {
            rgb(0x70839a)
        };
        return c + Vec3::splat((n * 5.).floor() * 6. + r * 12.);
    }
    if (346..=352).contains(&ore) {
        // 页岩顺层理断开，大理石以浅色脉络穿过石面，黑曜石有棱角反光。
        let base = rgb(crate::stone::color(ore));
        let vein = (noise(p / 32.) + m * 0.13 - 0.57).abs();
        let glint = match ore {
            352 if (p.y * 0.08 + n * 0.42).rem_euclid(1.) < 0.17 => -32.,
            349..=351 if vein < 0.036 => 48.,
            348 if (p.x + p.y + m * 3.).rem_euclid(37.) < 2. => 50.,
            346 if r > 0.91 => 34.,
            _ if vein < 0.018 => -25.,
            _ => 0.,
        };
        return base + Vec3::splat((n * 5.).floor() * 5. + r * 12. + glint - 16.);
    }
    if ore == GRASS_FILL {
        // 海岸压实带宽 10；内侧接缝同样深 10，故只在更浅的真实外沿留沙。
        if d > -9. {
            return rgb(0xe8b86c).lerp(rgb(0xffe196), m) + Vec3::splat(r * 10.);
        }
        return rgb(0x488449).lerp(rgb(0xbacf54), (n * 6. + m).floor() / 7.) + Vec3::splat(r * 10.);
    }
    if ore == 368 {
        // 新铺的沙土有暖色土底和浅色砂粒，恰好一天后改用草皮。
        return rgb(0xb17a49).lerp(rgb(0xf3d490), (m + r * 0.5).min(1.))
            + Vec3::splat((n - 0.5) * 19.);
    }
    if ore == RAW_FILL {
        // 夯土和碎石代替尚未沉积的沙带，潮水仍按真实边缘绘制。
        let c = if d > -6. {
            rgb(0x594439)
        } else if m > 0.68 {
            rgb(0x8c8781)
        } else {
            rgb(0x976849)
        };
        return c + Vec3::splat((n * 4.).floor() * 6. + r * 16.);
    }
    // 变体保留原群系的标志纹理，仅在内陆叠加局部色带。材质号只在烘焙时使用。
    if (31..=36).contains(&ore) {
        let base = inland(p, d, ore - 10, n, m, r);
        let tint = match ore {
            31 => 0xc54f27,
            32 => 0x11a4a4,
            33 => 0xae68ef,
            34 => 0x71aa31,
            35 => 0x479ada,
            _ => 0xff8bb2,
        };
        return base.lerp(rgb(tint), (0.19 + 0.35 * m) * (-d / 28.).min(1.));
    }
    if (41..=43).contains(&ore) {
        let band = (noise(p / 63.) * 6.).floor() / 6.;
        let c = match ore {
            41 => rgb(0x443052).lerp(rgb(0xb99586), band),
            42 => rgb(0x184c37).lerp(rgb(0x81ba46), band),
            _ => {
                let fault = (n + m * 0.12 - 0.54).abs();
                if fault < 0.024 {
                    return rgb(0x499dc8);
                }
                rgb(0x75c8e4).lerp(rgb(0xedffff), band)
            }
        };
        return c + Vec3::splat(25. * m + 11. * r);
    }
    // 群系纹理跟随世界坐标，跨区块时沙纹、潮沟和岩脉保持连续。
    // 霜雪沿海为冰蓝岩架，内陆以顺风向的阶梯明暗表现积雪。
    if ore == 25 {
        let drift = (p.y * 0.078 + p.x * 0.025 + n * 4.).sin() * 0.09 + n * 0.62 + m * 0.24;
        if d > -14. - m * 12. {
            return rgb(0x618ea8).lerp(rgb(0xb4e4ee), n) + Vec3::splat(r * 12.);
        }
        return rgb(0xa4bedf).lerp(rgb(0xf5faff), (drift * 6.).round() / 6.) + Vec3::splat(r * 7.);
    }
    if ore == 26 && d < -19. - n * 9. {
        let leaf = noise(p / 71.);
        if r > 0.965 && m > 0.38 {
            return rgb(if leaf > 0.49 { 0xffb6bb } else { 0xf39446 });
        }
        let c = if leaf > 0.58 {
            rgb(0xca795e)
        } else {
            rgb(0x728647)
        };
        return c.lerp(rgb(0xe8bc6c), (n * 5. + m).floor() / 6.) + Vec3::splat(12. * r);
    }
    if ore == 23 {
        if d > -9. {
            return rgb(0x32253c) + Vec3::splat(r * 28.);
        }
        let crack = (noise(p / 54.) + n * 0.19 + m * 0.04 - 0.66).abs();
        if d < -35. && crack < 0.035 {
            return rgb(if crack < 0.011 { 0xffcb59 } else { 0xe95629 });
        }
        return rgb(0x342c44).lerp(rgb(0x936060), (n * 5.).floor() / 5.)
            + Vec3::splat(m * 22. + r * 10.);
    }
    if ore == 21 && d < -12. {
        let dune =
            ((p.x * 0.022 + p.y * 0.09 + n * 2.7).sin() * 0.5 + 0.5) * 0.64 + m * 0.16 + r * 0.12;
        return rgb(0xd28742).lerp(rgb(0xffedaa), (dune * 7.).floor() / 7.);
    }
    if ore == 22 && d < -8. {
        if n * 0.83 + m * 0.17 > 0.64 {
            return rgb(0x206154).lerp(rgb(0x64a68b), m);
        }
        return rgb(0x514136).lerp(rgb(0x78b556), (noise(p / 89.) * 6.).floor() / 6.)
            + Vec3::splat(r * 15.);
    }
    if ore == 24 && d < -22. {
        return rgb(0x366478).lerp(rgb(0xabe4dc), (n * 4. + m).floor() / 5.) + Vec3::splat(r * 13.);
    }
    if d > -6. {
        return rgb(0xb17645) + Vec3::splat(r * 26.);
    }
    if d > -24. - n * 17. {
        return rgb(0xe8b86c).lerp(rgb(0xffe196), m) + Vec3::splat(r * 10.);
    }
    if ore == 0 && p.x.abs() < 460. {
        let trail = (p.y - 17. - (p.x * 0.031).sin() * 20.).abs() + p.x.abs() * 0.072;
        if trail < 22. + n * 14. + r * 5. {
            return rgb(0xc5a259).lerp(rgb(0xeacc7b), m) + Vec3::splat(r * 10.);
        }
    }
    // 矿岛有不同草色与裸露的砾岩斑，颜色由矿脉而非数组顺序决定。
    let (shadow, sun, rock) = match ore {
        10 | 12 => (0x456f51, 0xaeb868, 0x756e65),
        11 | 15 => (0x62803e, 0xceca60, 0xaf704b),
        13 | 14 => (0x357964, 0xa6c873, 0x849195),
        16 | 17 => (0x437568, 0x91c79a, 0x88779a),
        _ => (0x488449, 0xbacf54, 0x978169),
    };
    if ore != 0 && n * 0.75 + m * 0.25 > 0.69 {
        return rgb(rock) * (0.78 + (m * 4.).floor() * 0.14 + r * 0.12);
    }
    let t = (noise(p / 132.) * 1.36 + n * 0.35 + m * 0.15 + r * 0.09 - 0.45).clamp(0., 1.);
    rgb(shadow).lerp(rgb(sun), (t * 8.).floor() / 8.) + Vec3::splat(r * 10.)
}

#[derive(Default)]
struct Detail {
    beach: Vec<(Vec2, f32, f32)>,
    ripples: Vec<(Vec2, f32, bool)>,
    blades: Vec<Vec2>,
}

/// 先在 CPU 上生成地形与动态点位，最后一次性上传。额外绘制相邻块的草叶
/// 但不重复收集动态点位，确保跨分块的花朵、光斑都只显示一次。
fn raster(discs: &[Disc], climate: &[crate::ocean_zone::Source], start: Vec2) -> (Image, Detail) {
    let field = Field::around(discs, start);
    let sea = crate::ocean_zone::Field::new(climate, start + Vec2::splat(TILE / 2.), TILE * 0.71);
    let mut img = Image::gen_image_color(SIDE as u16, SIDE as u16, WHITE);
    let mut detail = Detail::default();
    let offset = (start * 0.5).as_ivec2() + ivec2(440, 300);
    for j in 0..SIDE + HALO {
        for i in -HALO..SIDE + HALO {
            let visible = j < SIDE && (0..SIDE).contains(&i);
            let (x, y) = (i + offset.x, j + offset.y);
            let r = hash(x, y);
            if !visible && r >= 0.024 {
                continue;
            }
            let p = start + vec2((i * 2) as f32, (j * 2) as f32);
            let (dist, ore) = field.sample(p);
            let n = noise(p / 39.);
            let m = noise(p / 11.);
            if visible && i % 2 == 0 && j % 2 == 0 && (-5.0..42.).contains(&dist) {
                detail.beach.push((p, dist, r));
            }
            let d = dist + r * 2. + m * 3.;
            if d > 0. {
                if visible {
                    if (r < 0.009 && d > 18.) || (d > 4. && d < 9. && r < 0.13) {
                        detail.ripples.push((p, hash(y, x), d < 10.));
                    }
                    let mut c = ocean(p, d, n, m);
                    if d >= 3.5 {
                        c += sea.tint(p) * (0.42 + 0.58 * (d / 120.).min(1.));
                    }
                    paint(&mut img, i, j, c);
                }
                continue;
            }
            // 草地边界按物理岸线判断，避免噪声把相邻方块的接缝画成沙沟。
            let fill = ore == GRASS_FILL;
            let c = inland(p, if fill { dist } else { d }, ore, n, m, r);
            paint(&mut img, i, j, c);
            if d < (if fill { -22. } else { -49. })
                && r < 0.024
                && c.y > c.x
                && n > 0.28
                && !matches!(ore, 25 | 35 | 43 | 287 | 346..=352)
            {
                let h = (hash(y, x) * 3.999) as i32 + 2;
                for dy in 0..h {
                    for dx in [-1, 0, 1] {
                        let a = i + dx * (1 + dy / 2);
                        paint(&mut img, a, j - dy, c * 0.70);
                        paint(&mut img, a + 1, j - dy, c * 1.12);
                    }
                }
                if visible && r > 0.019 {
                    detail.blades.push(p);
                }
                if r < 0.003 {
                    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                        paint(
                            &mut img,
                            i + dx,
                            j - h + dy,
                            if h == 3 { rgb(0xff9480) } else { rgb(0xfffbd8) },
                        );
                    }
                    paint(&mut img, i, j - h, rgb(0xffba30));
                }
            } else if r < 0.018 && d < -9. && c.x > c.y {
                paint(&mut img, i, j, c * 0.78);
                paint(&mut img, i, j - 1, c * 1.1);
            }
        }
    }
    (img, detail)
}

impl Detail {
    fn draw(&self, origin: Vec2, t: f32, width: f32) {
        if width > 0. {
            for &(p, h, r) in &self.beach {
                let q = origin + p;
                if h <= width && Rect::new(-5., -5., 1290., 730.).contains(q) {
                    let c = if h > width - 3. {
                        0xfff6dc
                    } else if r < 0.05 {
                        0xd4a276
                    } else if h > width - 10. {
                        0xd6b784
                    } else if r < 0.4 {
                        0xe5bf88
                    } else {
                        0xf0cc94
                    };
                    draw_rectangle(q.x, q.y, 4., 4., Color::from_hex(c));
                }
            }
        }
        for &p in &self.blades {
            let q = origin + p;
            let lean = (t * 2.4 + p.x * 0.032 + p.y * 0.017).sin() * 3.;
            draw_line(
                q.x,
                q.y,
                q.x + lean,
                q.y - 7.,
                2.,
                Color::from_hex(0xb7da5c),
            );
            draw_rectangle(q.x + lean, q.y - 8., 2., 2., Color::from_hex(0xe7e981));
        }
        for &(p, r, foam) in &self.ripples {
            let q = origin + p;
            if !crate::viewport::expanded(Rect::new(-22., -10., 1308., 740.)).contains(q) {
                continue;
            }
            let v = (t * 2.1 + r * 46.).sin();
            let k = if foam { 0.65 } else { (v - 0.26).max(0.) * r };
            if k > 0.04 {
                let a = q + vec2(4. * v, (t * 1.6 + p.x * 0.023).sin() * 3.);
                draw_rectangle(a.x, a.y, 4. + 12. * k, 2., Color::new(1., 1., 0.96, k));
                if k > 0.61 && !foam {
                    draw_rectangle(a.x + 5., a.y - 4., 2., 10., WHITE);
                }
            }
        }
    }
}

struct Chunk {
    tex: Texture2D,
    detail: Detail,
}
fn corner((x, y): Key) -> Vec2 {
    vec2(x as f32, y as f32) * TILE
}
fn index(p: Vec2) -> IVec2 {
    (p / TILE).floor().as_ivec2()
}

pub struct Sea {
    climate: Vec<crate::ocean_zone::Source>,
    discs: Vec<Disc>,
    cache: RefCell<HashMap<Key, Chunk>>,
}
impl Sea {
    pub fn bake(w: &World) -> Self {
        let mut discs: Vec<_> = w
            .isles
            .iter()
            .map(|i| Disc {
                square: false,
                biome: i.biome,
                phase: i.phase,
                shape: i.shape,
                center: i.p,
                radius: i.r,
                ore: i.surface(),
            })
            .collect();
        // 顺序与 World::modified 一致：天然岛 → 挖除 → 人工填海。
        discs.extend(w.inlets.iter().map(|&center| Disc {
            square: false,
            biome: Default::default(),
            phase: 0.,
            shape: 0,
            center,
            radius: world::INLET,
            ore: usize::MAX - 1,
        }));
        discs.extend(w.digs.iter().map(|&center| Disc {
            square: true,
            biome: Default::default(),
            phase: 0.,
            shape: 0,
            center,
            radius: world::PATCH_RADIUS,
            ore: usize::MAX - 1,
        }));
        discs.extend(w.patches.iter().enumerate().map(|(i, &center)| Disc {
            square: w.block(i),
            biome: Default::default(),
            phase: 0.,
            shape: 0,
            center,
            radius: w.patch_radius(i),
            ore: match w.fill_item(i) {
                id @ (286 | 287 | 346..=352) => id,
                370 => 286,
                368 | 369 => 368,
                367 if w.settling_at(i) => 368,
                _ if w.settling_at(i) => RAW_FILL,
                _ if w.block(i) => GRASS_FILL,
                _ => 0,
            },
        }));
        Self {
            climate: crate::ocean_zone::sources(w).collect(),
            discs,
            cache: RefCell::new(HashMap::new()),
        }
    }
    fn chunk(&self, key: Key) -> Chunk {
        let (img, detail) = raster(&self.discs, &self.climate, corner(key));
        let tex = Texture2D::from_image(&img);
        tex.set_filter(FilterMode::Nearest);
        Chunk { tex, detail }
    }
    pub fn draw(&self, origin: Vec2, t: f32, width: f32) {
        clear_background(Color::from_hex(0x216ba0));
        let origin = origin.round();
        // 动态光点可能越界 22 单位。额外保留一圈分块，逐帧预取，避免驶过整列时卡顿。
        let b = crate::viewport::bounds();
        let min = index(vec2(b.x, b.y) - origin - Vec2::splat(24.));
        let max = index(vec2(b.x + b.w, b.y + b.h) - origin + Vec2::splat(24.));
        let mut cache = self.cache.borrow_mut();
        cache.retain(|&(x, y), _| {
            (min.x - 1..=max.x + 1).contains(&x) && (min.y - 1..=max.y + 1).contains(&y)
        });
        let mut prefetch = true;
        for y in min.y - 1..=max.y + 1 {
            for x in min.x - 1..=max.x + 1 {
                let key = (x, y);
                if x < min.x || x > max.x || y < min.y || y > max.y {
                    if prefetch
                        && let std::collections::hash_map::Entry::Vacant(v) = cache.entry(key)
                    {
                        v.insert(self.chunk(key));
                        prefetch = false;
                    }
                    continue;
                }
                let chunk = cache.entry(key).or_insert_with(|| self.chunk(key));
                let p = origin + corner(key);
                draw_texture_ex(
                    &chunk.tex,
                    p.x,
                    p.y,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(Vec2::splat(TILE)),
                        ..Default::default()
                    },
                );
            }
        }
        // 全部地表画完再叠加漂出分块的光点，避免被下一块地表裁断。
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                cache[&(x, y)].detail.draw(origin, t, width);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn negative_coordinates_and_distant_reclamation() {
        assert_eq!(index(vec2(-1., -257.)), ivec2(-1, -2));
        let center = vec2(-2380., 1830.);
        let reclaimed = center + vec2(195., 0.);
        let discs = [
            Disc {
                square: false,
                biome: Default::default(),
                phase: 0.,
                shape: 0,
                center,
                radius: 170.,
                ore: 16,
            },
            Disc {
                square: false,
                biome: Default::default(),
                phase: 0.,
                shape: 0,
                center: reclaimed,
                radius: world::PATCH_RADIUS,
                ore: 0,
            },
        ];
        let field = Field::around(&discs, corner(index(reclaimed).into()));
        assert_eq!(field.sample(center), (-170., 16));
        assert_eq!(field.sample(reclaimed), (-world::PATCH_RADIUS, 0));
        assert_eq!(
            field.sample(reclaimed + Vec2::X * world::PATCH_RADIUS).0,
            0.
        );
    }
    #[test]
    fn culled_distance_agrees_with_gameplay() {
        let mut w = World::seeded(724);
        w.patches
            .extend(w.isles.iter().map(|i| i.p + Vec2::X * (i.r + 27.)));
        let sea = Sea::bake(&w);
        for y in -29..=28 {
            for x in -29..=28 {
                let start = corner((x, y));
                let field = Field::around(&sea.discs, start);
                for dx in [0., 66., 128., 190., 254.] {
                    for dy in [0., 66., 128., 190., 254.] {
                        let p = start + vec2(dx, dy);
                        assert_eq!(field.sample(p).0, w.distance(p).min(DEEP), "{p:?}");
                    }
                }
            }
        }
    }
    #[test]
    fn raster_is_independent_of_tile_boundaries() {
        // 将窗口平移半块，同一世界范围必须逐字节一致（包括从块外伸进来的草叶）。
        let disc = Disc {
            square: false,
            biome: Default::default(),
            phase: 0.,
            shape: 0,
            center: vec2(2050., -1810.),
            radius: 164.,
            ore: 11,
        };
        let climate: Vec<_> = crate::ocean_zone::sources(&World::new()).collect();
        for start in [vec2(-128., -128.), vec2(1856., -1920.), vec2(3040., 3040.)] {
            let (left, _) = raster(&[disc], &climate, start);
            let (right, _) = raster(&[disc], &climate, start + Vec2::splat(TILE / 2.));
            let stride = SIDE as usize * 4;
            for row in 0..SIDE as usize / 2 {
                let a = (row + SIDE as usize / 2) * stride + stride / 2;
                let b = row * stride;
                assert_eq!(
                    &left.bytes[a..a + stride / 2],
                    &right.bytes[b..b + stride / 2]
                );
            }
        }
    }
}
