//! 潮间带是临时步行层，不改变永久建筑与填海判定。每轮低潮只生成一批。
use crate::{climate, items, save::Island, ui::Ui, world::World};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
#[derive(Default, Serialize, Deserialize)]
pub struct Strand {
    cycle: u64,
    // 每轮只在玩家驶近时生成一次。单独记录已访问海滩，捡空后折返也不重复刷。
    #[serde(default)]
    visited: Vec<usize>,
    pub(crate) finds: Vec<(Vec2, usize)>,
}
impl Strand {
    // v11 每轮开潮时一次生成所有旧岛，已经拾空的滩涂也应视作访问过。
    pub fn migrate(&mut self, islands: usize) {
        if self.cycle != 0 && self.visited.is_empty() {
            self.visited.extend(0..=islands);
        }
    }
    pub fn valid(&self) -> bool {
        self.finds.len() <= 513 * 16
            && self.visited.len() <= 513
            && self
                .finds
                .iter()
                .all(|(p, i)| p.is_finite() && (268..=273).contains(i))
    }
}
pub fn width(t: f32) -> f32 {
    38. - 42. * climate::tide(t)
}
pub fn land(w: &World, p: Vec2, t: f32) -> bool {
    w.deck(p) || w.distance(p) < width(t)
}
/// 地表角色能否像在陆地上一样站立和战斗。木筏只提供航行能力，
/// 创造则不需要木筏；钓鱼、地图、地貌仍按真实潮线 land 判定。
pub fn footing(rules: crate::rules::Mode, w: &World, p: Vec2, t: f32) -> bool {
    rules.creative() || land(w, p, t)
}
pub(crate) fn visible(w: &World, p: Vec2, t: f32) -> bool {
    let h = w.distance(p);
    h > 2. && h < width(t) - 2. && !w.deck(p)
}
/// 用连续距离场求朝海法线。靠岸只保留切向分量，正对海面则站住，
/// 避免碰壁后交替尝试反向步伐，或在潮线两侧来回切换动作。
fn gradient(w: &World, p: Vec2) -> Vec2 {
    let slope = |v: Vec2| w.distance(p + v) - w.distance(p - v);
    vec2(slope(Vec2::X * 2.), slope(Vec2::Y * 2.)) * 0.25
}
fn normal(w: &World, p: Vec2) -> Vec2 {
    gradient(w, p).normalize_or_zero()
}
/// 在本帧潮线内侧留出和主动移动一样的余量。沿局部梯度做短步校正，
/// 使水位每次抬高几百分之一像素时，角色也只退相应的一小段。
fn retreat(w: &World, mut q: Vec2, inset: f32) -> Vec2 {
    for _ in 0..5 {
        let excess = w.distance(q) - inset;
        if excess <= 0.003 {
            break;
        }
        let g = gradient(w, q);
        q -= g * (excess / g.length_squared().max(0.04));
    }
    q
}
pub(crate) fn slide(w: &World, p: Vec2, v: Vec2, edge: f32) -> Vec2 {
    if v == Vec2::ZERO {
        return v;
    }
    let depth = w.distance(p + v) - edge;
    if depth < -0.65 {
        return v;
    }
    let n = normal(w, p);
    let out = n.dot(v);
    if out <= 0. {
        return v;
    }
    let tangent = v - n * out;
    let glide = if tangent.length_squared() < v.length_squared() * 0.04 {
        Vec2::ZERO
    } else {
        tangent
    };
    // 海岸距离包含正弦扰动、岛屿缩放和填海方块，局部斜率不一定是 1。
    // 在实际距离场内找安全落点，避免用差值直接推算位移造成反复越界。
    let inset = edge - 0.65;
    let mut safe = glide;
    let height = w.distance(p + safe);
    if height > inset {
        return if height < edge { safe } else { Vec2::ZERO };
    }
    let mut far = safe + n * out;
    if w.distance(p + far) <= inset {
        return far;
    }
    for _ in 0..8 {
        let mid = (safe + far) * 0.5;
        if w.distance(p + mid) <= inset {
            safe = mid;
        } else {
            far = mid;
        }
    }
    safe
}

pub fn tick(d: &mut Island) {
    let w = &d.world;
    let inset = width(d.time) - 0.65;
    // 涨潮时无筏者跟随岸线回退。休眠角色切回时同样检查。
    // 独立地图没有潮线。只跳过角色回退，不中断地表队友共享的低潮刷新。
    if crate::ruins::region(d.player).is_none()
        && !d.rules.creative()
        && !w.deck(d.player)
        && w.distance(d.player) > inset + 0.005
        && items::count(&d.bag, 26) == 0
    {
        let p = d.player;
        let safe = |q| {
            w.distance(q) <= inset + 0.005
                && crate::settlement::can_move(w, p, q)
                && !d.water.fresh(q, d.time)
        };
        let q = retreat(w, p, inset);
        if safe(q) {
            d.player = q;
        } else if !land(w, p, d.time) {
            // 凹角和旧档深水位置才需要径向搜寻，不再固定优先向东移动。
            for r in 1..=48 {
                if let Some(q) = (0..16)
                    .map(|a| {
                        p + Vec2::from_angle(a as f32 * std::f32::consts::TAU / 16.)
                            * (r * 2) as f32
                    })
                    .filter(|&q| safe(q) || w.deck(q) && crate::settlement::can_move(w, p, q))
                    .min_by(|a, b| w.distance(*a).total_cmp(&w.distance(*b)))
                {
                    d.player = q;
                    break;
                }
            }
        }
    }
    let cycle = ((d.time + 60.) / 120.) as u64 + 1;
    if width(d.time) < 12. {
        return;
    }
    if d.strand.cycle != cycle {
        d.strand.cycle = cycle;
        d.strand.finds.clear();
        d.strand.visited.clear();
    }
    for (index, (c, r)) in std::iter::once((Vec2::ZERO, 460.))
        .chain(w.isles.iter().map(|s| (s.p, s.r * 1.16 + 42.)))
        .enumerate()
    {
        if index != 0
            && c.distance_squared(d.player) > (r + 2350.).powi(2)
            && !d
                .online
                .iter()
                .any(|p| c.distance_squared(*p) <= (r + 2350.).powi(2))
        {
            continue;
        }
        if d.strand.visited.contains(&index) {
            continue;
        }
        d.strand.visited.push(index);
        for i in 0..16 {
            let dir = Vec2::from_angle(
                (i as f32 + rand::gen_range(0., 0.65)) * std::f32::consts::TAU / 16.,
            );
            let want = rand::gen_range(7., 31.);
            for j in 0..(r / 5.).ceil() as usize {
                let p = c + dir * (r - j as f32 * 5.);
                if w.distance(p) <= want {
                    let id = match rand::gen_range(0, 1000) {
                        0..=2 => 273,
                        3..=31 => 272,
                        32..=209 => 271,
                        210..=439 => 270,
                        440..=679 => 269,
                        _ => 268,
                    };
                    d.strand.finds.push((p, id));
                    break;
                }
            }
        }
    }
}
#[test]
fn indoor_host_still_refreshes_shared_beach() {
    let mut d = Island::default();
    let gate = d
        .world
        .isles
        .iter()
        .find_map(|i| crate::ruins::enter(&d.world, i.p, i.p))
        .unwrap();
    d.player = gate;
    d.bag.clear();
    d.time = (0..240)
        .map(|v| v as f32)
        .find(|&t| width(t) > 15.)
        .unwrap();
    tick(&mut d);
    assert_eq!(d.player, gate);
    assert!(!d.strand.finds.is_empty());
    let beach = d.strand.finds.clone();
    tick(&mut d);
    assert_eq!(d.strand.finds, beach);
}
#[test]
fn remote_low_tide_survives_rejoin_and_pickup() {
    let mut d = Island {
        time: (0..240)
            .map(|i| i as f32)
            .find(|&t| width(t) > 20.)
            .unwrap(),
        ..Default::default()
    };
    tick(&mut d);
    let last = d.world.isles.len();
    assert!(!d.strand.visited.contains(&last));
    d.online.push(d.world.isles[last - 1].p);
    tick(&mut d);
    assert!(d.strand.visited.contains(&last) && d.strand.valid());
    d.strand.finds.clear();
    d.strand = serde_json::from_slice(&serde_json::to_vec(&d.strand).unwrap()).unwrap();
    tick(&mut d);
    assert!(d.strand.finds.is_empty());
}
pub fn pickup(d: &mut Island) -> Option<String> {
    let i = d
        .strand
        .finds
        .iter()
        .position(|&(p, _)| p.distance(d.player) < 70. && visible(&d.world, p, d.time))?;
    take(d, i)
}
/// 走到时可能已涨潮或被同伴拾取，校验后仅结算指定物品。
pub(crate) fn take(d: &mut Island, i: usize) -> Option<String> {
    let &(p, id) = d.strand.finds.get(i)?;
    if p.distance(d.player) >= 70. || !visible(&d.world, p, d.time) {
        return None;
    }
    if !items::add(&mut d.bag, id, 1) {
        return Some(if d.en { "Bag full" } else { "背包已满" }.into());
    }
    d.strand.finds.swap_remove(i);
    Some(format!("+1 {}", items::name(id, d.en)))
}
pub fn draw(d: &Island, o: Vec2, u: &Ui) {
    for &(p, id) in &d.strand.finds {
        let q = p + o;
        if crate::viewport::expanded(Rect::new(-25., -25., 1330., 770.)).contains(q)
            && visible(&d.world, p, d.time)
        {
            u.icon(id, q, 27.);
            if id >= 272 {
                draw_circle_lines(q.x, q.y, 15., 1.5, GOLD);
            }
        }
    }
}

#[test]
fn pressing_into_the_tide_or_wildlife_boundary_settles_without_reversal() {
    let w = Island::default().world;
    for edge in [-8., width(0.), width(60.)] {
        for bearing in 0..24 {
            let dir = Vec2::from_angle(bearing as f32 * std::f32::consts::TAU / 24.);
            let (mut lo, mut hi) = (Vec2::ZERO, dir * 580.);
            for _ in 0..20 {
                let mid = lo.lerp(hi, 0.5);
                if w.distance(mid) < edge - 1. {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let n = normal(&w, lo);
            let mut p = lo;
            for _ in 0..100 {
                let v = slide(&w, p, n * 3., edge);
                assert!(v.dot(n) >= -0.001);
                p += v;
                assert!(w.distance(p) < edge);
            }
            assert!(
                p.distance(lo) < 3.1,
                "bearing {bearing} edge {edge} drift {}",
                p.distance(lo)
            );
            assert!(w.distance(p) <= edge - 0.60);
            assert!(slide(&w, p, n * 3., edge).length() < 0.01);
            assert!(slide(&w, p, -n * 2., edge).dot(n) < -1.);
        }
    }
}

#[test]
fn incoming_water_moves_a_stationary_player_in_small_steps() {
    let mut d = Island::default();
    d.bag.fill(Default::default());
    d.world.nodes.clear();
    d.time = 24.;
    let (mut lo, mut hi) = (400., 550.);
    for _ in 0..20 {
        let x = (lo + hi) * 0.5;
        if d.world.distance(vec2(x, 0.)) < width(d.time) - 0.65 {
            lo = x;
        } else {
            hi = x;
        }
    }
    d.player = vec2(lo, 0.);
    let start = d.player;
    for k in 1..=600 {
        let old = d.player;
        d.time = 24. + k as f32 / 60.;
        tick(&mut d);
        assert!(land(&d.world, d.player, d.time));
        assert!(
            d.player.distance(old) < 0.25,
            "frame {k}, moved {}",
            d.player.distance(old)
        );
    }
    assert!(d.player.distance(start) > 3.);
}
