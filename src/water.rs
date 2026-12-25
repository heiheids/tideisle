//! 主岛泉和人工集水坑。水面轮廓同时用于取水、抛竿与像素着色，
//! 土坑只记录开挖时刻，跨角色、读档和暂停均不重新开始计时。
use crate::{craft, save::Island, ui::Ui};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::cell::OnceCell;
mod confluence;

const SPRING: Vec2 = vec2(-166., -62.);
const LAKE: Vec2 = vec2(67., 43.);
const PIT: Vec2 = vec2(26., 17.);
const FILL: f32 = 2. * 240.;
const REACH: f32 = 123.;

#[derive(Clone, Serialize, Deserialize)]
struct Basin {
    p: Vec2,
    dug: f32,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Water {
    pits: Vec<Basin>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    soil: Vec<(Vec2, f32)>,
}

// 岸线作小幅双向扰动。返回近似的世界像素距离，而非归一化半径。
fn shore(q: Vec2, r: Vec2) -> f32 {
    let k = q / r;
    let drift = vec2((k.y * 5. + k.x * 3.).sin(), (k.x * 6. - k.y * 2.).sin()) * 0.051;
    ((k + drift).length() - 1.) * r.y
}
/// 仅混合最近的两段岸线，避免密集挖掘时水面无限外扩。返回距离和向阳岸标志。
fn bank(p: Vec2, pools: impl Iterator<Item = (Vec2, Vec2)>) -> (f32, bool) {
    let mut first = 30.;
    let mut second = 30.;
    let mut south = false;
    for (c, r) in pools {
        let q = p - c;
        if (q.abs() - r).max_element() > 32. {
            continue;
        }
        let a = shore(q, r);
        if a < first {
            second = first;
            first = a;
            south = q.y > 0.;
        } else if a < second {
            second = a;
        }
    }
    // 二次平滑并集，接缝最多拓宽 3 单位，不改变单独水坑的边缘。
    let overlap = (12. - (second - first)).max(0.);
    (first - overlap * overlap / 48., south)
}
impl Water {
    pub(crate) fn pit(&self, p: Vec2) -> Option<Vec2> {
        self.pits
            .iter()
            .filter(|b| shore(p - b.p, PIT) <= 4.)
            .min_by(|a, b| a.p.distance_squared(p).total_cmp(&b.p.distance_squared(p)))
            .map(|b| b.p)
    }
    pub(crate) fn backfill(&mut self, p: Vec2, t: f32) -> bool {
        let Some(i) = self.pits.iter().position(|b| b.p == p) else {
            return false;
        };
        self.pits.swap_remove(i);
        self.soil.retain(|&(q, due)| due > t && q != p);
        self.soil.push((p, crate::climate::midnight(t)));
        true
    }
    pub fn valid(&self) -> bool {
        self.soil.iter().all(|(p, t)| {
            p.is_finite() && p.abs().max_element() <= crate::world::LIMIT && t.is_finite()
        }) && self.pits.iter().all(|b| {
            b.p.is_finite()
                && b.p.abs().max_element() <= crate::world::LIMIT - 50.
                && b.dug.is_finite()
                && b.dug >= 0.
        })
    }
    pub fn basins(&self, t: f32) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
        std::iter::once((SPRING, LAKE)).chain(
            self.pits
                .iter()
                .filter(move |b| t >= b.dug + FILL)
                .map(|b| (b.p, PIT)),
        )
    }
    pub fn fresh(&self, p: Vec2, t: f32) -> bool {
        bank(p, self.basins(t)).0 <= 0.
    }
    /// 预留岸沿；建造与挖坑从第一天就不能覆盖尚未集满水的坑。
    pub fn overlaps(&self, p: Vec2, r: f32) -> bool {
        let hits = |q: Vec2, size: Vec2| (q / (size + Vec2::splat(r + 8.))).length_squared() <= 1.;
        hits(p - SPRING, LAKE) || self.pits.iter().any(|b| hits(p - b.p, PIT))
    }
    pub fn blocked(&self, p: Vec2) -> bool {
        self.overlaps(p, 24.)
    }
}

pub fn dig(d: &mut Island, p: Vec2) -> String {
    let say = |zh: &str, en: &str| if d.en { en.to_owned() } else { zh.to_owned() };
    let tool = d.bag[56 + d.selected];
    if tool.n == 0 || !matches!(tool.id, 32 | 36 | 39) {
        return say("请先选中铲子", "Select a shovel first");
    }
    if !p.is_finite() || d.player.distance(p) > REACH {
        return say("请走近一些再挖坑", "Move closer to dig");
    }
    let p = p.round();
    let w = &d.world;
    // 距离场不是标准圆：逐点检查边沿，避免填海接缝或曲折岸线使海水灌入。
    let dry = p.abs().max_element() <= crate::horizon::PASSAGE - 50.
        && w.distance(p) < -23.
        && (0..16).all(|i| {
            let edge = p + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.)
                * (PIT + Vec2::splat(6.));
            w.distance(edge) < -4.
        });
    if !dry {
        return say(
            "请在远离海岸的陆地上挖坑",
            "Dig on land away from the shore",
        );
    }
    // 允许坑沿相交，但不能在同一个坑底反复挖。建造仍遵守原有护岸距离。
    if shore(p - SPRING, LAKE) < 0.
        || d.water
            .pits
            .iter()
            .any(|b| ((p - b.p) / PIT).length_squared() < 1.)
        || w.nodes.iter().any(|n| n.p.distance(p) < 36.)
        || w.built.iter().any(|s| {
            s.id != crate::settlement::VACANT && s.p.distance(p) < craft::radius(s.id) + 32.
        })
        || w.fires.iter().any(|f| f.distance(p) < 50.)
    {
        return say("这里没有足够的空地", "Find an open patch of soil");
    }
    // 仅成功的新坑产出泥土；先检查容量，以免背包满时丢失资源。
    if !crate::items::add(&mut d.bag, 367, 1) {
        return say("背包已满，无法收取泥土", "Bag full · no room for soil");
    }
    d.water.soil.retain(|&(q, due)| due > d.time && q != p);
    d.water.pits.push(Basin { p, dug: d.time });
    say(
        "小堆泥土 +1 · 两天后就能取淡水",
        "Soil pile +1 · Fresh water in two days",
    )
}

pub(crate) fn refill_hint(en: bool, touch: bool) -> &'static str {
    match (en, touch) {
        (false, false) => "水壶已空 · 持壶靠近淡水，右键水面装水",
        (false, true) => "水壶已空 · 持壶靠近淡水，长按水面装水",
        (true, false) => "Empty canteen · Right-click nearby fresh water to refill",
        (true, true) => "Empty canteen · Long-press nearby fresh water to refill",
    }
}

pub(crate) fn drink_hint(en: bool, touch: bool) -> &'static str {
    match (en, touch) {
        (false, false) => "手持水壶，对准角色按住右键饮水",
        (false, true) => "手持水壶，点「进食」饮水",
        (true, false) => "Select canteen · Hold RMB on your character to drink",
        (true, true) => "Select canteen · Tap Eat to drink",
    }
}

pub fn drink(d: &mut Island, p: Vec2) -> Option<String> {
    if !d.water.fresh(p, d.time) {
        return None;
    }
    let far = p.distance(d.player) > REACH;
    let touch = crate::ui::touch_hints();
    let msg = if let Some(s) = d
        .bag
        .get_mut(56 + d.selected)
        .filter(|s| s.id == crate::items::CANTEEN && s.n > 0)
    {
        if far {
            ["请靠近淡水再装水", "Move closer to refill your canteen"]
        } else {
            s.reforges = 0;
            let filled = if d.en { "Filled 5/5" } else { "水壶已装满 5/5" };
            return Some(format!("{filled} · {}", drink_hint(d.en, touch)));
        }
    } else if far || d.stats.thirst < 30. {
        if crate::items::count(&d.bag, crate::items::CANTEEN) == 0 {
            ["不能直接喝湖水 · 先在工作台用 1 个铜锭制作水壶", "Craft a canteen at the workbench with 1 copper ingot first"]
        } else if touch {
            ["先在快捷栏选中水壶，靠近淡水长按水面装水", "Select a canteen, then long-press nearby fresh water"]
        } else {
            ["先在快捷栏选中水壶，靠近淡水右键水面装水", "Select a canteen, then right-click nearby fresh water"]
        }
    } else {
        return None;
    };
    Some(msg[d.en as usize].to_owned())
}

// 四种静态底图惰性上传；各坑共用纹理。荷花、香蒲与波光在上层独立绘制。
thread_local! {static TILES: [OnceCell<Texture2D>;4] = std::array::from_fn(|_|OnceCell::new());}
fn raster(stage: usize) -> Texture2D {
    let r = if stage == 3 { LAKE } else { PIT };
    let mut img = Image::gen_image_color((r.x + 11.) as u16, (r.y + 11.) as u16, BLANK);
    for y in 0..img.height as u32 {
        for x in 0..img.width as u32 {
            let q = vec2(
                (2 * x + 1) as f32 - img.width as f32,
                (2 * y + 1) as f32 - img.height as f32,
            );
            let h = (x * 1741 + y * 3541 + x * y * 193) % 127;
            let s = shore(q, r);
            let a = s + h as f32 / 92.;
            let band = (q.y * 0.43 + (q.x * 0.23).cos()).sin();
            let c = if a > 5.4 {
                continue;
            } else if a > 3.6 {
                if stage < 3 { 0xbe864f } else { 0x82af49 }
            } else if a > 1.1 {
                if q.y > 0. { 0xe8bb70 } else { 0x80502e }
            } else if s > 0. {
                0x5b4141
            } else if stage < 2 && (stage == 0 || a > -9.) {
                if q.y < -r.y * 0.35 {
                    0x644035
                } else if h < 13 {
                    0xe0a465
                } else if stage == 1 {
                    0x71504a
                } else if band > 0.35 {
                    0x995637
                } else {
                    0xab6a40
                }
            } else if s > -2. {
                if q.y < 0. { 0x278993 } else { 0xccffdf }
            } else if a > -5. {
                0x77eac9
            } else if a > -r.y * 0.34 + band {
                0x3cd3bd
            } else if a > -r.y * 0.59 + band * 2. {
                0x23b6b7
            } else if band > 0.25 {
                0x189fac
            } else {
                0x1596a7
            };
            let mut tint = Color::from_hex(c);
            let k = h as f32 / 3200.;
            tint.r += k;
            tint.g += k;
            tint.b += k;
            img.set_pixel(x, y, tint);
        }
    }
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Nearest);
    tex
}
fn tile(center: Vec2, stage: usize, t: f32, base: bool) {
    let p = center.round();
    if !crate::viewport::expanded(Rect::new(-90., -86., 1460., 886.)).contains(p) {
        return;
    }
    if base {
        TILES.with(|tiles| {
            let tex = tiles[stage].get_or_init(|| raster(stage));
            draw_texture_ex(
                tex,
                p.x - tex.width(),
                p.y - tex.height(),
                WHITE,
                DrawTextureParams {
                    dest_size: Some(tex.size() * 2.),
                    ..Default::default()
                },
            );
        });
    }
    let rect = |q: Vec2, w: f32, h: f32, c: u32| {
        draw_rectangle(p.x + q.x, p.y + q.y, w, h, Color::from_hex(c))
    };
    if stage < 2 {
        // 松土和石粒；第二天中部可见湿润的小片积水。
        for (x, y) in [(-21., 15.), (-15., 19.), (17., 17.), (25., 11.)] {
            rect(vec2(x, y), 8., 4., 0x774932);
            rect(vec2(x + 2., y - 2.), 4., 4., 0xe3a556);
        }
        return;
    }
    for (i, (x, y)) in [
        (6., -4.),
        (-12., 6.),
        (-30., -18.),
        (22., 21.),
        (38., -14.),
        (-49., 10.),
        (-9., -30.),
        (-14., 30.),
    ]
    .into_iter()
    .enumerate()
    .take(if stage == 3 { 8 } else { 2 })
    {
        let w = (t * 2.5 + i as f32 * 1.75).sin();
        let q = vec2(x + 2. * (w * 2.).round(), y);
        rect(
            q,
            8. + 2. * (w * 2.).round(),
            2.,
            if w > 0.7 { 0xe1fff6 } else { 0x84e2d7 },
        );
        if w > 0.91 {
            rect(q + vec2(4., -4.), 2., 10., 0xf8fff1);
        }
    }
    if stage != 3 {
        return;
    }
    for (x, y) in [(-53., -21.), (44., 30.), (58., 18.)] {
        for (dx, h) in [(-4., 14.), (0., 22.), (6., 18.)] {
            let q = vec2(x + dx, y - h);
            rect(q, 4., h, 0x296348);
            rect(q, 2., h - 2., 0xbad552);
            rect(q - vec2(2., 6.), 6., 8., 0x733f2a);
            rect(q - vec2(2., 6.), 2., 6., 0xf8a848);
            rect(q + vec2(2., h - 4.), 4., 4., 0x5ca042);
        }
    }
    for (x, y, bloom) in [
        (-39., 20., true),
        (-24., 25., false),
        (28., -23., true),
        (45., -19., false),
    ] {
        let q = vec2(x, y + 2. * (t * 1.5 + x).sin().round());
        rect(q - vec2(8., 2.), 16., 8., 0x197c71);
        rect(q - vec2(10., 4.), 18., 6., 0x5cbf58);
        rect(q - vec2(6., 6.), 12., 4., 0xb5e255);
        rect(q - vec2(8., -2.), 8., 2., 0x95dd46);
        if bloom {
            rect(q - vec2(6., 8.), 12., 6., 0xda4076);
            rect(q - vec2(8., 10.), 16., 4., 0xff93af);
            rect(q - vec2(4., 14.), 8., 8., 0xffc4cb);
            rect(q - vec2(2., 10.), 4., 4., 0xfff395);
        }
    }
}
pub fn draw(d: &Island, origin: Vec2, _u: &Ui) {
    // 回填已经恢复可建造的原地表，仅覆盖薄土色，不留下水坑的岸沿和碰撞。
    for &(p, due) in &d.water.soil {
        if d.time >= due {
            continue;
        }
        let at = origin + p;
        for y in -9..=9 {
            for x in -14..=14 {
                let q = vec2(x as f32, y as f32) * 2.;
                if shore(q, PIT) < 1. {
                    draw_rectangle(
                        at.x + q.x,
                        at.y + q.y,
                        2.,
                        2.,
                        Color::from_hex(if (x * y + 3 * x + y) % 7 == 0 {
                            0xdbac6c
                        } else {
                            0xc6955c
                        }),
                    );
                }
            }
        }
    }
    for b in &d.water.pits {
        let stage = if d.time >= b.dug + FILL {
            2
        } else if d.time >= b.dug + FILL / 2. {
            1
        } else {
            0
        };
        if stage < 2 {
            tile(origin + b.p, stage, d.time, true);
        }
    }
    confluence::draw(d, origin.round());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn canteen_prompts_follow_inventory_and_do_not_drink_from_the_lake() {
        let mut d = Island::default();
        d.player = SPRING + vec2(90., 0.);
        d.stats.thirst = 30.;
        assert!(drink(&mut d, SPRING).is_none());
        d.stats.thirst = 12.;
        assert!(drink(&mut d, SPRING).unwrap().contains("制作水壶"));
        d.bag[0] = crate::items::Stack {
            id: crate::items::CANTEEN,
            n: 1,
            reforges: 5,
            ..Default::default()
        };
        assert!(drink(&mut d, SPRING).unwrap().contains("快捷栏选中水壶"));
        assert_eq!(d.bag[0].drinks(), 0);
        d.bag.swap(0, 56);
        d.player = SPRING + vec2(REACH + 1., 0.);
        assert!(drink(&mut d, SPRING).unwrap().contains("靠近淡水"));
        assert_eq!(d.bag[56].drinks(), 0);
        d.player = SPRING + vec2(90., 0.);
        assert!(drink(&mut d, SPRING).unwrap().contains(drink_hint(false, crate::ui::touch_hints())));
        assert_eq!((d.bag[56].drinks(), d.stats.thirst), (5, 12.));
    }
    #[test]
    fn water_prompts_match_input_method() {
        assert!(refill_hint(false, true).contains("长按水面"));
        assert!(drink_hint(false, true).contains("「进食」"));
        assert!(refill_hint(false, false).contains("右键水面"));
        assert!(drink_hint(false, false).contains("对准角色按住右键"));
        assert!(refill_hint(true, true).contains("Long-press"));
        assert!(drink_hint(true, true).contains("Tap Eat"));
        assert!(refill_hint(true, false).contains("Right-click"));
        assert!(drink_hint(true, false).contains("Hold RMB"));
    }
    #[test]
    fn freshwater_only_and_within_reach() {
        let mut d = Island::default();
        d.stats.thirst = 12.;
        assert!(drink(&mut d, vec2(580., 0.)).is_none());
        assert!(drink(&mut d, SPRING).is_some());
        assert_eq!(d.stats.thirst, 12.);
        d.bag[56] = crate::items::Stack {
            id: crate::items::CANTEEN,
            n: 1,
            reforges: 2,
            ..Default::default()
        };
        d.player = SPRING + vec2(90., 0.);
        assert!(drink(&mut d, SPRING).is_some());
        assert_eq!(d.bag[56].drinks(), 5);
        assert!(d.water.blocked(SPRING));
    }
    #[test]
    fn dig_on_land_wait_two_days_and_reload() {
        let mut d = Island::default();
        d.world.nodes.clear();
        let p = vec2(40., 10.);
        d.time = 27.;
        dig(&mut d, p);
        assert!(d.water.pits.is_empty());
        d.bag[56] = crate::items::Stack {
            id: 32,
            n: 1,
            ..Default::default()
        };
        d.player = vec2(620., 0.);
        dig(&mut d, vec2(650., 0.));
        assert!(d.water.pits.is_empty());
        d.player = p;
        let original = d.bag.clone();
        d.bag.fill(original[56]);
        dig(&mut d, p);
        assert!(d.water.pits.is_empty());
        assert_eq!(crate::items::count(&d.bag, 367), 0);
        d.bag = original;
        dig(&mut d, p);
        dig(&mut d, p);
        assert_eq!(d.water.pits.len(), 1);
        assert_eq!(crate::items::count(&d.bag, 367), 1);
        assert!(d.water.blocked(p));
        assert!(!d.water.fresh(p, 506.99));
        let w: Water = serde_json::from_str(&serde_json::to_string(&d.water).unwrap()).unwrap();
        assert!(w.valid() && w.fresh(p, 507.));
    }
}
