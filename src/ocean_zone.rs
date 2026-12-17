//! 天然岛的等效岸距决定海域。填海、潮汐、开挖均不改变气候；旧档无需迁移。
use crate::{biome::Biome, world::World};
use macroquad::prelude::*;

pub fn name(zone: usize, en: bool) -> &'static str {
    [
        ["寒带海域", "Polar sea"],
        ["温带海域", "Temperate sea"],
        ["亚热带海域", "Subtropical sea"],
        ["热带海域", "Tropical sea"],
    ][zone][en as usize]
}

pub fn zone(b: Biome) -> usize {
    match b {
        Biome::Snow => 0,
        Biome::Meadow | Biome::Cedar => 1,
        Biome::Grove | Biome::Dune => 2,
        Biome::Mangrove | Biome::Caldera => 3,
    }
}

pub const CHART: [u32; 4] = [0x456698, 0x18506a, 0x177d87, 0x118367];
pub const RIM: [u32; 4] = [0xbde7ff, 0x81cafd, 0x65ebec, 0x78f2b8];
// 在现有深浅水与海流明暗细节上着色，保留泡沫的白色。
const TINT: [Vec3; 4] = [
    vec3(40., -4., 38.),
    Vec3::ZERO,
    vec3(-15., 28., 18.),
    vec3(-20., 47., -18.),
];
const FADE: f32 = 320.;

#[derive(Clone, Copy, PartialEq)]
pub struct Source {
    center: Vec2,
    radius: f32,
    zone: usize,
}
impl Source {
    fn distance(self, p: Vec2) -> f32 {
        self.center.distance(p) - self.radius
    }
}
pub fn sources(w: &World) -> impl Iterator<Item = Source> + '_ {
    std::iter::once(Source {
        center: Vec2::ZERO,
        radius: 410.,
        zone: 1,
    })
    .chain(w.isles.iter().map(|s| Source {
        center: s.p,
        radius: s.r,
        zone: zone(s.biome),
    }))
}

pub fn at(w: &World, p: Vec2) -> usize {
    nearest(sources(w), p).0
}

// 两个岸距之差最多随移动改变两倍路程。海图可安全跳过同色区间。
fn nearest(list: impl Iterator<Item = Source>, p: Vec2) -> (usize, f32) {
    let mut best = f32::INFINITY;
    let mut next = f32::INFINITY;
    let mut z = 1;
    for s in list {
        let d = s.distance(p);
        if d < best {
            if s.zone != z {
                next = best;
            }
            best = d;
            z = s.zone;
        } else if s.zone != z {
            next = next.min(d);
        }
    }
    (z, (next - best) * 0.5)
}

/// 每个图块或地图视口只筛一次；远海也必须有来源，不能截断为固定搜索半径。
pub struct Field {
    local: Vec<Source>,
    solid: Option<usize>,
}
impl Field {
    pub fn new(list: &[Source], center: Vec2, radius: f32) -> Self {
        let (z, reach) = nearest(list.iter().copied(), center);
        if reach > radius + FADE * 0.5 + 1. {
            return Self {
                local: Vec::new(),
                solid: Some(z),
            };
        }
        let best = list
            .iter()
            .map(|s| s.distance(center))
            .fold(f32::INFINITY, f32::min);
        let limit = best + 2. * radius + FADE + 1.;
        let local = list
            .iter()
            .copied()
            .filter(|s| s.distance(center) <= limit)
            .collect();
        Self { local, solid: None }
    }
    pub fn chart(&self, p: Vec2) -> (usize, f32) {
        match self.solid {
            Some(z) => (z, f32::INFINITY),
            None => nearest(self.local.iter().copied(), p),
        }
    }
    pub fn tint(&self, p: Vec2) -> Vec3 {
        if let Some(z) = self.solid {
            return TINT[z];
        }
        // 只取每种气候的最近来源；三海交界平滑过渡，不按同类岛屿数叠色。
        let mut dist = [f32::INFINITY; 4];
        let mut best = f32::INFINITY;
        for s in &self.local {
            let d = s.distance(p);
            dist[s.zone] = dist[s.zone].min(d);
            best = best.min(d);
        }
        let mut tint = Vec3::ZERO;
        let mut total = 0.;
        for (d, c) in dist.into_iter().zip(TINT) {
            let t = (1. - (d - best) / FADE).max(0.);
            let weight = t * t * (3. - 2. * t);
            tint += c * weight;
            total += weight;
        }
        tint / total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_climates_have_fishable_shores() {
        let w = World::seeded(73);
        assert_eq!(at(&w, Vec2::ZERO), 1);
        let mut found = [false; 4];
        for s in &w.isles {
            let z = zone(s.biome);
            assert_eq!(at(&w, s.p), z);
            let p = s.p + Vec2::X * (s.r * 1.16 + 40.);
            if w.distance(p) > 35. && at(&w, p) == z {
                found[z] = true;
            }
        }
        assert!(found.into_iter().all(|x| x));
    }

    #[test]
    fn cold_warm_front_is_smooth_and_deterministic() {
        let list = [
            Source {
                center: vec2(-900., 0.),
                radius: 450.,
                zone: 0,
            },
            Source {
                center: vec2(800., 0.),
                radius: 350.,
                zone: 3,
            },
        ];
        let field = Field::new(&list, Vec2::ZERO, 500.);
        assert_eq!(field.chart(Vec2::ZERO).0, 0);
        assert_eq!(field.chart(Vec2::X).0, 3);
        assert_eq!(field.tint(Vec2::ZERO), (TINT[0] + TINT[3]) / 2.);
        let left = Field::new(&list, vec2(-128., 0.), 182.);
        let right = Field::new(&list, vec2(128., 0.), 182.);
        for x in -250..250 {
            let p = Vec2::X * x as f32;
            let tile = if x < 0 { &left } else { &right };
            assert_eq!(tile.tint(p), field.tint(p));
            assert!(field.tint(p).distance(field.tint(p + Vec2::X)) < 1.);
        }
    }

    #[test]
    fn local_tiles_match_full_world_even_in_open_water() {
        let w = World::seeded(17);
        let list: Vec<_> = sources(&w).collect();
        let all = Field {
            local: list.clone(),
            solid: None,
        };
        let mut max_count = 0;
        for i in 0..500 {
            let center = vec2(((i * 769) % 115200) as f32, ((i * 4759) % 115200) as f32)
                - Vec2::splat(57600.);
            let tile = Field::new(&list, center, 182.);
            max_count = max_count.max(tile.local.len());
            for delta in [Vec2::ZERO, Vec2::ONE, -Vec2::ONE, vec2(1., -1.)] {
                let p = center + delta * 128.;
                assert_eq!(tile.chart(p).0, at(&w, p));
                assert_eq!(tile.tint(p), all.tint(p));
            }
        }
        assert!(max_count < 24, "{max_count}");
    }
}
