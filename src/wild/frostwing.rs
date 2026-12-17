//! 守卫与首领共用四行六帧规格。受创优先于出击，打断后不再播放蓄力。
const CRYSTAL: &[u8] = include_bytes!("../../assets/sentinel.png");
const PETALS: &[u8] = include_bytes!("../../assets/petal.png");
use crate::biome::Biome;
const ICE: &[u8] = include_bytes!("../../assets/glacier.png");
const FLOWER: &[u8] = include_bytes!("../../assets/bloom.png");
#[derive(Debug, PartialEq, Eq)]
enum Skin {
    Owl,
    Ridge,
    Glacier,
    Bloom,
    Sentinel,
    Petal,
    Wolf,
    Bear,
    Croc,
    Crab,
}
const CROC: &[u8] = include_bytes!("../../assets/maple_croc.png");
const CRAB: &[u8] = include_bytes!("../../assets/bloom_crab.png");
const WOLF: &[u8] = include_bytes!("../../assets/snowfang.png");
const BEAR: &[u8] = include_bytes!("../../assets/alpine.png");
impl Beast {
    // 每帧对应的世界距离；蟹正面横行，也需要步距驱动。
    fn step_length(&self) -> Option<f32> {
        match skin(self.rank, self.kind, self.habitat) {
            Some(Skin::Wolf) => Some(6.),
            Some(Skin::Bear) => Some(8.),
            Some(Skin::Croc) => Some(5.),
            Some(Skin::Crab) => Some(4.),
            _ => super::foragers::species(self.habitat, self.kind).map(|(_, step, _)| step),
        }
    }
    // 按通过碰撞检测后的实际步距推进，冰缓减速会自然反映到步频。
    pub(super) fn walk(&mut self, dist: f32) {
        if let Some(step) = self.step_length() {
            self.stride = Some((self.stride.unwrap_or_default() + dist / step) % 6.);
        }
    }
}
// 同种族精英、野怪不借用首领图集，避免仅靠 kind 选错群系。
fn skin(rank: u8, kind: usize, b: Biome) -> Option<Skin> {
    match (rank, kind, b) {
        (0 | 1, 5, Biome::Grove) => Some(Skin::Croc),
        (0 | 1, 6, Biome::Grove) => Some(Skin::Crab),
        (0 | 1, 5, Biome::Snow) => Some(Skin::Wolf),
        (0 | 1, 6, Biome::Snow) => Some(Skin::Bear),
        (0 | 1, 10, Biome::Snow) => Some(Skin::Sentinel),
        (0 | 1, 11, Biome::Grove) => Some(Skin::Petal),
        (2, 8, Biome::Cedar) => Some(Skin::Owl),
        (2, 10, Biome::Dune) => Some(Skin::Ridge),
        (2, 10, Biome::Snow) => Some(Skin::Glacier),
        (2, 11, Biome::Grove) => Some(Skin::Bloom),
        _ => None,
    }
}
const RIDGE: &[u8] = include_bytes!("../../assets/ridge.png");
use super::{Beast, Island};
use macroquad::prelude::*;
const SHEET: &[u8] = include_bytes!("../../assets/frostwing.png");
impl Beast {
    pub(super) fn owl(&self) -> bool {
        self.kind == 8 && self.rank == 2 && self.habitat == crate::biome::Biome::Cedar
    }
}
fn pose(a: &Beast, d: &Island) -> (usize, usize) {
    if let Some((_, end)) = a.windup {
        return (
            1,
            ((1. - (end - d.time) / a.skill().1) * 6.).clamp(0., 5.) as usize,
        );
    }
    if let Some(dt) = a.recoil.and_then(|r| r.age(d.time)) {
        return (3, ((dt * 25.) as usize).min(5));
    }
    if let Some(dt) = a.follow.and_then(|f| f.age(d.time)) {
        return (2, ((dt * 25.) as usize).min(5));
    }
    if a.step_length().is_some() {
        return (0, a.stride.unwrap_or_default() as usize % 6);
    }
    (0, (d.time * 7.) as usize % 6)
}
pub(super) fn draw(a: &Beast, d: &Island, p: Vec2, foot: Vec2) -> bool {
    fn texture(bytes: &[u8]) -> Texture2D {
        let t = Texture2D::from_file_with_format(bytes, None);
        t.set_filter(FilterMode::Nearest);
        t
    }
    thread_local! {
        static MAPLE:Texture2D=texture(CROC);
        static SHELL:Texture2D=texture(CRAB);
        static FANG:Texture2D=texture(WOLF);
        static ALPINE:Texture2D=texture(BEAR);
        static OWL:Texture2D=texture(SHEET);
        static GIANT:Texture2D=texture(RIDGE);
        static GLACIER:Texture2D=texture(ICE);
        static BLOOM:Texture2D=texture(FLOWER);
        static SENTINEL:Texture2D=texture(CRYSTAL);
        static PETAL:Texture2D=texture(PETALS);
    }
    let atlas = match skin(a.rank, a.kind, a.habitat) {
        Some(Skin::Croc) => &MAPLE,
        Some(Skin::Crab) => &SHELL,
        Some(Skin::Wolf) => &FANG,
        Some(Skin::Bear) => &ALPINE,
        Some(Skin::Owl) => &OWL,
        Some(Skin::Ridge) => &GIANT,
        Some(Skin::Glacier) => &GLACIER,
        Some(Skin::Bloom) => &BLOOM,
        Some(Skin::Sentinel) => &SENTINEL,
        Some(Skin::Petal) => &PETAL,
        None => return false,
    };
    let (row, f) = pose(a, d);
    let size = a.size();
    draw_ellipse(
        foot.x,
        foot.y,
        size * 0.28,
        6.,
        0.,
        Color::new(0., 0., 0., 0.32),
    );
    let q = p - vec2(0.5, 0.89) * size;
    atlas.with(|tex| {
        draw_texture_ex(
            tex,
            q.x,
            q.y,
            if row == 3 && f < 2 { PINK } else { WHITE },
            DrawTextureParams {
                source: Some(Rect::new(f as f32 * 64., row as f32 * 64., 64., 64.)),
                flip_x: a.step_length().is_some() && a.left,
                dest_size: Some(Vec2::splat(size)),
                ..Default::default()
            },
        )
    });
    true
}
#[test]
fn stride_tracks_distance_not_clock() {
    let mut d = Island::default();
    let mut a: Beast =
        serde_json::from_str(r#"{"kind":5,"p":[0,0],"hp":42,"next":0,"left":false}"#).unwrap();
    a.habitat = Biome::Snow;
    a.walk(12.);
    assert_eq!(pose(&a, &d), (0, 2));
    d.time += 10.;
    assert_eq!(pose(&a, &d), (0, 2));
    a.walk(24.);
    assert_eq!(pose(&a, &d), (0, 0));
    a.kind = 6;
    a.walk(24.);
    assert_eq!(pose(&a, &d), (0, 3));
    let copy: Beast = serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
    assert_eq!(pose(&copy, &d), (0, 3));
}
#[test]
fn grove_steps_are_species_specific() {
    let d = Island::default();
    for (kind, frame) in [(5, 4), (6, 5)] {
        let mut a: Beast =
            serde_json::from_str(r#"{"kind":5,"p":[0,0],"hp":42,"next":0,"left":false}"#).unwrap();
        a.kind = kind;
        a.habitat = Biome::Mangrove;
        a.walk(20.);
        assert_eq!(a.stride, None);
        a.habitat = Biome::Grove;
        a.walk(20.);
        assert_eq!(pose(&a, &d), (0, frame));
        a.walk(0.);
        assert_eq!(pose(&a, &d), (0, frame));
    }
}
#[test]
fn seasonal_sheets() {
    for (rank, kind, b, expected, bytes) in [
        (0, 5, Biome::Grove, Skin::Croc, CROC),
        (0, 6, Biome::Grove, Skin::Crab, CRAB),
        (0, 5, Biome::Snow, Skin::Wolf, WOLF),
        (0, 6, Biome::Snow, Skin::Bear, BEAR),
        (2, 10, Biome::Snow, Skin::Glacier, ICE),
        (2, 11, Biome::Grove, Skin::Bloom, FLOWER),
        (0, 10, Biome::Snow, Skin::Sentinel, CRYSTAL),
        (0, 11, Biome::Grove, Skin::Petal, PETALS),
    ] {
        assert_eq!(skin(rank, kind, b), Some(expected));
        if rank == 0 {
            assert_eq!(skin(1, kind, b), skin(0, kind, b));
        }
        check_frames(bytes);
        let sheet = image::load_from_memory(bytes).unwrap().into_rgba8();
        for y in 0..4 {
            let unique: std::collections::HashSet<_> = (0..6)
                .map(|x| {
                    image::imageops::crop_imm(&sheet, x * 64, y * 64, 64, 64)
                        .to_image()
                        .into_raw()
                })
                .collect();
            assert_eq!(unique.len(), 6);
        }
    }
    assert_eq!(skin(2, 10, Biome::Dune), Some(Skin::Ridge));
    assert_eq!(skin(2, 11, Biome::Mangrove), None);
}
#[test]
fn atlas_has_complete_poses() {
    check_frames(SHEET);
}
#[test]
fn giant_has_complete_poses() {
    check_frames(RIDGE);
}
#[cfg(test)]
fn check_frames(bytes: &[u8]) {
    let sheet = image::load_from_memory(bytes).unwrap().into_rgba8();
    assert_eq!(sheet.dimensions(), (384, 256));
    for y in 0..4 {
        for x in 0..6 {
            let frame = image::imageops::crop_imm(&sheet, x * 64, y * 64, 64, 64).to_image();
            assert!(frame.pixels().filter(|p| p[3] > 0).count() > 600);
            for (i, j, p) in frame.enumerate_pixels() {
                if i == 0 || j == 0 || i == 63 || j == 63 {
                    assert_eq!(p[3], 0);
                }
            }
        }
    }
}
