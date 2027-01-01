//! 鼠标使用世界坐标，不受界面缩放影响；点击、描边、回收共用同一个遮挡顺序。
use super::*;
use std::sync::OnceLock;

#[derive(Clone, Copy)]
pub struct Hit {
    pub id: usize,
    pub i: usize,
    pub p: Vec2,
    vertical: bool,
}

// 原建筑图集的透明留白很大。只解码一次 CPU 像素，联机房主无需读回 GPU 纹理。
struct Mask {
    pixels: Vec<bool>,
    edges: Vec<(Vec2, Vec2)>,
}
impl Mask {
    fn contains(&self, x: i32, y: i32) -> bool {
        (0..96).contains(&x) && (0..96).contains(&y) && self.pixels[(x + y * 96) as usize]
    }
    fn new(sheet: &Image, slot: usize) -> Self {
        let mut m = Self {
            pixels: Vec::with_capacity(96 * 96),
            edges: vec![],
        };
        let width = sheet.width as usize;
        let cols = width / 96;
        let origin = (slot / cols * width + slot % cols) * 96;
        for y in 0..96 {
            for x in 0..96 {
                m.pixels
                    .push(sheet.bytes[4 * (origin + y * width + x) + 3] >= 96);
            }
        }
        // 每段沿像素边界，而非外包矩形，屋顶、烟囱和箱盖可精确显形。
        for y in 0..96 {
            for x in 0..96 {
                if !m.contains(x, y) {
                    continue;
                }
                let p = vec2(x as f32, y as f32);
                for (dx, dy, a, b) in [
                    (-1, 0, Vec2::ZERO, Vec2::Y),
                    (1, 0, Vec2::X, Vec2::ONE),
                    (0, -1, Vec2::ZERO, Vec2::X),
                    (0, 1, Vec2::Y, Vec2::ONE),
                ] {
                    if !m.contains(x + dx, y + dy) {
                        m.edges.push((p + a, p + b));
                    }
                }
            }
        }
        m
    }
}
fn mask(id: usize) -> Option<&'static Mask> {
    if id == OVEN {
        static OVEN_MASK: OnceLock<Mask> = OnceLock::new();
        return Some(OVEN_MASK.get_or_init(|| {
            let sheet =
                Image::from_file_with_format(include_bytes!("../../assets/kitchen.png"), None)
                    .expect("烤箱轮廓");
            Mask::new(&sheet, 0)
        }));
    }
    if barrier(id) {
        return None;
    }
    if matches!(id,264..=267|271..=273|279) {
        static ICONS: OnceLock<Vec<(usize, Mask)>> = OnceLock::new();
        return ICONS
            .get_or_init(|| {
                let sheet = Image::from_file_with_format(
                    include_bytes!("../../assets/inventory.png"),
                    None,
                )
                .expect("装饰轮廓");
                (264..=267)
                    .chain(271..=273)
                    .chain([279])
                    .map(|n| (n, Mask::new(&sheet, n)))
                    .collect()
            })
            .iter()
            .find(|(n, _)| *n == id)
            .map(|(_, m)| m);
    }
    if id > 9 || crop(id) {
        return None;
    }
    static MASKS: OnceLock<Vec<Mask>> = OnceLock::new();
    let masks = MASKS.get_or_init(|| {
        let sheet =
            Image::from_file_with_format(include_bytes!("../../assets/buildings.png"), None)
                .expect("建筑轮廓");
        let furnace =
            Image::from_file_with_format(include_bytes!("../../assets/furnace.png"), None)
                .expect("熔炉轮廓");
        (0..10)
            .map(|i| {
                if i == 7 {
                    Mask::new(&furnace, 0)
                } else {
                    Mask::new(&sheet, i)
                }
            })
            .collect()
    });
    masks.get(id)
}
impl Hit {
    fn transform(self) -> (Vec2, f32) {
        if self.id == OVEN {
            return (self.p - vec2(40., 80. * 0.92), 80. / 96.);
        }
        if self.id >= 250 {
            let (y, size) = match self.id {
                279 => (34., 79.),
                250..=263 => (16., 50.),
                _ => (16., 48.),
            };
            return (
                (self.p - vec2(0., y) - Vec2::splat(size / 2.)).round(),
                size / 96.,
            );
        }
        (
            self.p
                - vec2(
                    96.,
                    if crate::craft::water(self.id) {
                        137.
                    } else {
                        186.
                    },
                ),
            2.,
        )
    }
    fn bounds(self) -> Rect {
        let (r, top, bottom) = match self.id {
            10 => (30., 49., 4.),
            OVEN => (34., 70., 4.),
            crate::travel::STONE => (35., 70., 4.),
            // 牧栏根据邻格自动转角，整格均可点按，避免竖段末端选不中。
            RANCH_FENCE => (CELL * 0.5, CELL * 0.5, CELL * 0.5),
            i if barrier(i) && self.vertical => (11., 20., 20.),
            i if barrier(i) => (20., 32., 5.),
            i if crop(i) => (20., 32., 8.),
            i if floor(i) => (half(i), half(i), half(i)),
            _ => (20., 37., 5.),
        };
        Rect::new(self.p.x - r, self.p.y - top, r * 2., top + bottom)
    }
    fn covers(self, p: Vec2) -> bool {
        let d = p - self.p;
        if d.x.abs() > 96. || !(-186.0..56.).contains(&d.y) {
            return false;
        }
        if let Some(m) = mask(self.id) {
            let (origin, scale) = self.transform();
            let q = ((p - origin) / scale).floor();
            // 保留脚点的一小段，兼容旧存档与键鼠点击建筑中心的习惯。
            return m.contains(q.x as i32, q.y as i32) || (d.x.abs() < 15. && d.y.abs() <= 4.);
        }
        let r = self.bounds();
        p.x >= r.x && p.x < r.right() && p.y >= r.y && p.y < r.bottom()
    }
    fn order(self, cursor: Vec2) -> (bool, bool, i32, bool, usize) {
        // 前排木屋的屋顶可完全盖住后方篝火。给火堆中心保留一个可长按的区域，
        // 不扩大原命中框；火焰边缘仍按前后层级选取，屋门和屋身可独立操作。
        let fire_core =
            self.id == 10 && (cursor.x - self.p.x).abs() <= 20. && cursor.y >= self.p.y - 34.;
        // 桥面和装饰先绘制；其余实体依脚点排序，同一行篝火在建筑之后。
        let sorted =
            barrier(self.id) || self.id == OVEN || (self.id < 250 && !crate::craft::water(self.id));
        (
            fire_core,
            sorted,
            if sorted { self.p.y as i32 } else { 0 },
            self.id == 10,
            self.i,
        )
    }
    pub fn outline(self, o: Vec2) {
        let c = Color::from_hex(0xffea90);
        if let Some(m) = mask(self.id) {
            let (origin, scale) = self.transform();
            let q = o + origin;
            for &(a, b) in &m.edges {
                let (a, b) = (q + a * scale, q + b * scale);
                draw_line(a.x, a.y, b.x, b.y, 2.4, c);
            }
        } else {
            let r = self.bounds();
            draw_rectangle_lines(r.x + o.x, r.y + o.y, r.w, r.h, 2.5, c);
        }
    }
}

pub fn hit(w: &World, p: Vec2) -> Option<Hit> {
    if !p.is_finite() {
        return None;
    }
    let sites = w
        .built
        .iter()
        .enumerate()
        .filter(|(_, s)| s.id != VACANT && !floor(s.id))
        .map(|(i, s)| Hit {
            id: s.id,
            i,
            p: s.p,
            vertical: s.vertical,
        });
    let fires = w.fires.iter().enumerate().map(|(i, &p)| Hit {
        id: 10,
        i,
        p,
        vertical: false,
    });
    sites
        .chain(fires)
        .filter(|s| s.covers(p))
        .max_by_key(|s| s.order(p))
}
pub fn pick(w: &World, p: Vec2) -> Option<usize> {
    hit(w, p).filter(|s| s.id != 10).map(|s| s.i)
}
pub fn pick_fire(w: &World, p: Vec2) -> Option<usize> {
    hit(w, p).filter(|s| s.id == 10).map(|s| s.i)
}

#[test]
fn house_roof_leaves_a_target_for_the_campfire_behind_it() {
    let mut g = crate::game::Game::default();
    let w = &mut g.data.world;
    let fire = vec2(0., -96.);
    let core = fire - vec2(0., 20.);
    let edge = core + vec2(26., 0.);
    w.built.push(Site {
        id: 1,
        p: Vec2::ZERO,
        since: 0.,
        vertical: false,
        chest: vec![],
    });
    // 先确认这些点确实命中屋顶，而不是穿过透明像素。
    assert_eq!(pick(w, core), Some(0));
    assert_eq!(pick(w, edge), Some(0));
    w.fires.push(fire);
    for p in [fire, core] {
        assert_eq!(pick_fire(w, p), Some(0));
        assert_eq!(pick(w, p), None);
    }
    for p in [edge, Vec2::ZERO] {
        assert_eq!(pick(w, p), Some(0));
        assert_eq!(pick_fire(w, p), None);
    }
    w.built.clear();
    assert_eq!(pick_fire(w, edge), Some(0));
    assert_eq!(pick_fire(w, fire + vec2(0., 5.)), None);
}
