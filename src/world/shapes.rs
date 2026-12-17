//! 岸线、海图、资源定位和碰撞共用一个距离场。0..=255 是旧版本的固定编号；
//! 新岛直接存储噪声键，不依赖全局随机流、生成顺序或读档时的随机数。
#[cfg(test)]
mod survey;
use super::*;
pub fn shoreline(b: crate::biome::Biome, shape: u32, phase: f32, r: f32, delta: Vec2) -> f32 {
    if shape == 0 {
        return crate::biome::coast(b, phase, r, delta);
    }
    let p = Vec2::from_angle(phase).rotate(delta) / r;
    if shape >= 4 {
        // 随离中心的距离扭转岸线，形成弯曲的岬角和深入陆地的湾口。扭转保持面积。
        let rho = p.length();
        let twist = if shape <= 255 {
            (rho - 0.7) * ((shape as f32 * 0.618).fract() - 0.5) * 0.39
        } else {
            (rho - 0.7) * ((shape >> 24) as f32 * (0.34 / 255.) - 0.17)
        };
        let angle = p.y.atan2(p.x) / std::f32::consts::TAU + twist;
        return (rho - radius(angle, shape)) * r;
    }
    let path = |a: Vec2, b: Vec2| {
        let v = b - a;
        (p - a - v * ((p - a).dot(v) / v.length_squared()).clamp(0., 1.)).length()
    };
    let dist = match shape {
        1 => {
            // 月牙，原点位于西侧陆桥
            let q = p - vec2(0.31, 0.);
            (p.length() - 0.94)
                .max(0.49 - (q - vec2(0.28, 0.)).length())
                .max((p.x - 0.33).min(0.36 - p.y.abs()))
        }
        2 => {
            path(vec2(-0.67, -0.44), vec2(0.67, -0.44)).min(path(vec2(0., -0.43), vec2(0., 0.71)))
                - 0.255
        }
        _ => {
            let points = [
                vec2(0.38, -0.63),
                vec2(-0.27, -0.63),
                vec2(-0.53, -0.35),
                vec2(-0.31, -0.10),
                vec2(0.31, 0.10),
                vec2(0.53, 0.35),
                vec2(0.27, 0.63),
                vec2(-0.38, 0.63),
            ];
            points
                .windows(2)
                .map(|w| path(w[0], w[1]))
                .fold(f32::INFINITY, f32::min)
                - 0.206
        }
    };
    (dist.min(p.length() - 0.205) + 0.017 * ((p.x * 17. + phase).sin() + (p.y * 21.).cos())) * r
}
// 周期噪声在首尾使用同一个控制点。低频控制半岛和海湾，高频只刻画碎石岸。
fn noise(turn: f32, n: i32, key: u32) -> f32 {
    let x = turn * n as f32;
    let k = x.floor() as i32;
    let f = x - x.floor();
    let sample = |i: i32| {
        let mut v =
            (i.rem_euclid(n) as u32 ^ key.wrapping_mul(0x9e3779b9)).wrapping_mul(0x85ebca6b);
        v = (v ^ (v >> 16)).wrapping_mul(0xc2b2ae35);
        (v ^ (v >> 13)) as f32 * (2. / u32::MAX as f32) - 1.
    };
    let a = sample(k);
    a + (sample(k + 1) - a) * f * f * (3. - 2. * f)
}
fn radius(turn: f32, shape: u32) -> f32 {
    if shape > 255 {
        // 三层独立连续噪声与不同长宽比，避免把岛形绑定到群系或字母模板。
        // 最小 0.39r 留出村落及遗迹，最大 1.136r 小于各处 1.16r 的剔除包围圆。
        let aspect = 0.14 + 0.24 * ((shape >> 16) & 255) as f32 / 255.;
        // 湾口方位不与长轴锁定。退潮时外缘跟随半径扭转，内湾向腹地弯折。
        let bearing = (shape & 1023) as f32 / 1024.;
        let mouth = ((turn - bearing + 0.5).rem_euclid(1.) - 0.5).abs();
        let inlet = (1. - mouth * (7. + ((shape >> 10) & 7) as f32)).max(0.);
        let inlet = inlet * inlet * (3. - 2. * inlet);
        let bays = noise(turn, 5 + (shape % 6) as i32, shape);
        let rim = noise(turn, 13 + ((shape >> 8) % 5) as i32, shape ^ 0x73299b17);
        let capes = noise(turn, 31, shape ^ 0x927a01d5);
        let rocks = noise(turn, 59, shape ^ 0xa2ac3093);
        let width =
            0.82 + 0.33 * bays + 0.14 * rim + aspect * (turn * std::f32::consts::TAU * 2.).cos();
        return (width.clamp(0.46, 1.066) - inlet * 0.55).max(0.46) + 0.05 * capes + 0.02 * rocks;
    }
    let key = shape;
    let freq = 5 + (shape % 5) as i32;
    let bays = noise(turn, freq, key);
    let shore = noise(turn, 13, key + 333);
    let detail = noise(turn, 29, key + 711) * 0.054 + noise(turn, 61, key + 51) * 0.022;
    let width =
        0.81 + 0.23 * bays + 0.114 * shore + 0.11 * (turn * std::f32::consts::TAU * 2.).cos();
    width.clamp(0.42, 1.06) + detail
}
fn rms(shape: u32) -> f32 {
    let sum = (0..192)
        .map(|j| radius(j as f32 / 192., shape).powi(2))
        .sum::<f32>();
    (sum / 192.).sqrt()
}
impl World {
    pub(super) fn reshape(&mut self, seed: u64) {
        let mut rng = OceanSeed(seed ^ 0xa37c);
        let original = self.isles.clone();
        let nodes = self.nodes.clone();
        // 按面积分档。每圈都有大小岛，以等面积圆半径换算实际尺度，避免细长的岛看似很大却没有腹地。
        for (start, count, range) in [(0, 6, 1900.), (6, 8, 3700.), (14, 10, 5900.)] {
            let base = self.isles[start].p.to_angle();
            let mut tiers: Vec<_> = (0..count).map(|i| i % 4).collect();
            for i in (1..count).rev() {
                let j = (rng.unit() * (i + 1) as f32) as usize;
                tiers.swap(i, j);
            }
            let mut elongated = true;
            for (i, tier) in tiers.into_iter().enumerate() {
                let s = &mut self.isles[start + i];
                let turn = (i as f32 + (rng.unit() - 0.5) * 0.12) / count as f32;
                // 内圈同环最小中心距 2×1810×sin(0.88π/6)>1609；相邻圈至少 1620。
                // 两座最大岛即使退潮仍需 2×(656×1.136+38)<1567，保留航道。
                let jitter = if start == 14 { 320. } else { 90. };
                s.p = Vec2::from_angle(base + std::f32::consts::TAU * turn)
                    * (range + jitter * (2. * rng.unit() - 1.));
                let effective = [239., 315., 397., 480.][tier] + 5. * rng.unit();
                loop {
                    let high = (rng.unit() * 65536.) as u32;
                    let low = (rng.unit() * 65536.) as u32;
                    s.shape = (high << 16) | low;
                    if s.shape <= 255 {
                        continue;
                    }
                    s.r = effective / rms(s.shape);
                    if !(266.0..656.0).contains(&s.r) {
                        continue;
                    }
                    // 大岛必须同时有深湾和长岬；每圈首座大岛还要求两向跨度显著不同。
                    if tier == 3 {
                        let radii =
                            std::array::from_fn::<_, 64, _>(|j| radius(j as f32 / 64., s.shape));
                        let spans = (0..32).map(|k| radii[k] + radii[k + 32]);
                        let ratio =
                            spans.clone().fold(0., f32::max) / spans.fold(f32::INFINITY, f32::min);
                        if ratio < if elongated { 1.95 } else { 1.55 }
                            || !radii.iter().any(|&r| r < 0.48)
                            || !radii.iter().any(|&r| r > 1.06)
                        {
                            continue;
                        }
                        elongated = false;
                    }
                    break;
                }
            }
        }
        let towns: Vec<_> = crate::village::towns(self).collect();
        // 从候选点里取离其它资源最远的一处，避免凹岸将矿点推到同一格。
        for (i, old) in original.iter().enumerate() {
            let s = self.isles[i];
            let mut placed = vec![s.p];
            for (index, source) in nodes.iter().enumerate() {
                if source.p.distance(old.p) >= old.r * 1.17 {
                    continue;
                }
                let mut best = s.p;
                let mut score = -1.;
                for trial in 0..256 {
                    if trial >= 96 && score >= 60. {
                        break;
                    }
                    let p = s.p
                        + Vec2::from_angle(rng.unit() * std::f32::consts::TAU)
                            * s.r
                            * (0.12 + 0.85 * rng.unit());
                    if s.distance(p) > -22. {
                        continue;
                    }
                    if towns.contains(&i) && crate::village::reserved_on(self, i, p) {
                        continue;
                    }
                    let gap = placed
                        .iter()
                        .map(|q: &Vec2| q.distance(p))
                        .fold(f32::INFINITY, f32::min);

                    if gap > score {
                        score = gap;
                        best = p;
                    }
                }
                self.nodes[index].p = best;
                placed.push(best);
            }
        }
    }
}
#[test]
fn shapes_and_sizes() {
    for seed in 0..128 {
        let w = World::seeded(seed);
        // 四档等面积半径约束对应原有三圈；远洋采用连续分布。
        let effective = w.isles[..24].iter().map(|i| i.r * rms(i.shape));
        let ratio = (effective.clone().fold(0., f32::max)
            / effective.fold(f32::INFINITY, f32::min))
        .powi(2);
        assert!((3.7..=4.2).contains(&ratio));
        assert!(
            w.isles
                .iter()
                .all(|s| s.shape >= 4 && s.distance(s.p) < -90.)
        );
        for (i, s) in w.isles.iter().enumerate() {
            assert!(
                w.isles[..i]
                    .iter()
                    .all(|o| o.p.distance(s.p) > (o.r + s.r) * 1.14 + 78.)
            );
        }
    }
}
#[test]
fn measured_land_area() {
    for seed in [0, 1, 42, 2380007, u64::MAX] {
        let w = World::seeded(seed);
        let areas = w.isles[..24].iter().map(|s| {
            let mut n = 0;
            for x in -80..=80 {
                for y in -80..=80 {
                    if s.distance(s.p + vec2(x as f32, y as f32) * 10.) < 0. {
                        n += 1
                    }
                }
            }
            n as f32 * 100.
        });
        let min = areas.clone().fold(f32::INFINITY, f32::min);
        let max = areas.fold(0., f32::max);
        println!("seed={seed}  min={min}  max={max}  ratio={:.3}", max / min);
        assert!((3.7..4.25).contains(&(max / min)));
    }
}
