//! 地表生物分两层：席位附近的小动物和昼行猛兽；房主统一维护的夜间群岛。
//! 夜间距离必须大于 15 格（1200），因此不能沿用动物的 1050 卸载半径。
use super::*;
use crate::{
    biome::Biome,
    village,
    world::{BLOCK, Isle, World},
};

#[cfg(test)]
mod tests;

const MIN: f32 = 15. * BLOCK;
const LOADED: f32 = 25. * BLOCK;
const LOCAL: f32 = 1050.;
pub(super) const SURFACE_CAP: usize = 128;
const NIGHT_CAP: usize = 32;

pub(super) fn monster(kind: usize) -> bool {
    matches!(kind, 8 | 10..=12)
}

pub(super) fn protected(w: &World, p: Vec2) -> bool {
    safe(p)
        || village::towns_near(w, p).any(|i| {
            let s = &w.isles[i];
            // 兼容旧村镇庇护圈，额外覆盖伸出庇护圈的海岬、滩头和紧邻的填海缝隙。
            let dd = s.p.distance_squared(p);
            dd < 320. * 320. || dd < (s.r * 1.16 + 60.).powi(2) && s.distance(p) < 60.
        })
}

pub(super) fn create(d: &Island, kind: usize, p: Vec2) -> Beast {
    let habitat = d.world.region(p).map(|v| v.biome).unwrap_or_default();
    let (rank, level) = if hostile(kind) {
        let base = zone(&d.world, p);
        let rank = match rand::gen_range(0, 100) {
            0..=8 if kind >= 10 && base >= 4 => 2,
            0..=25 => 1,
            _ => 0,
        };
        (rank, base + rank * 2 + rand::gen_range(0, 2))
    } else {
        (0, 0)
    };
    let mut a = Beast {
        lead: None,
        challenge: d.challenge && hostile(kind),
        chief: chief::Chief::spawn(rank, d.time),
        strain: None,
        venom: None,
        chill: 0.,
        stun: 0.,
        combo: 0,
        stride: None,
        routine: None,
        habitat,
        owner: d.seat,
        windup: None,
        recoil: None,
        follow: None,
        kind,
        p,
        level,
        rank,
        hp: 1.,
        next: d.time + 1.,
        left: false,
    };
    a.hp = a.max_hp();
    a
}

pub(super) fn dry(d: &Island, p: Vec2) -> bool {
    d.world.distance(p) < -8. && !d.water.fresh(p, d.time) && !settlement::blocked(&d.world, p)
}

pub(super) fn lit(w: &World, p: Vec2) -> bool {
    settlement::lit(w, p)
        || w.isles
            .iter()
            .any(|s| s.p.distance_squared(p) < 96. * 96. && crate::dungeon::site(&w.isles, s))
}

pub(super) fn surface(d: &Island) -> usize {
    d.wild
        .animals
        .iter()
        .filter(|a| region(a.p).is_none())
        .count()
}

/// 与原有生物群落共用等级、频率和同种数量限制。夜间不增补猛兽。
pub(super) fn local(d: &mut Island, dark: bool) {
    if d.time < d.wild.spawn || region(d.player).is_some() {
        return;
    }
    d.wild.spawn = d.time + 18.;
    super::chief::populate(d);
    let habitat = d.world.region(d.player).map_or(0, |s| s.special());
    if habitat == 1 {
        return;
    }
    let forest = habitat == 2;
    let mut count = surface(d);
    let nearby = |a: &&Beast| a.p.distance_squared(d.player) < LOCAL * LOCAL;
    for (i, kind) in [0, 1, 2, 3, 4, 9, 0, 2, 5, 6, 7, 5, 6, 5, 6]
        .into_iter()
        .take(if forest { 15 } else { 11 })
        .enumerate()
    {
        if count >= SURFACE_CAP {
            break;
        }
        let animals = || d.wild.animals.iter().filter(nearby);
        if hostile(kind)
            && (dark
                || protected(&d.world, d.player)
                || animals().filter(|a| hostile(a.kind)).count() >= if forest { 7 } else { 3 })
            || animals().filter(|a| a.kind == kind).count()
                >= if forest && hostile(kind) {
                    3
                } else if matches!(i, 6 | 7) {
                    2
                } else {
                    1
                }
        {
            continue;
        }
        for _ in 0..32 {
            let p = d.player
                + Vec2::from_angle(rand::gen_range(0., std::f32::consts::TAU))
                    * rand::gen_range(if kind >= 5 { 125. } else { 60. }, 475.);
            if !dry(d, p)
                || !hostile(kind) && super::ranch::on_fence(&d.world, p)
                || d.world.region(p).is_some_and(|s| s.special() == 1)
                || village::reserved(&d.world, p)
                || hostile(kind) && (protected(&d.world, p) || lit(&d.world, p))
            {
                continue;
            }
            if matches!(kind, 1 | 3 | 4 | 7 | 9)
                && d.world.region(p).is_some_and(|s| s.biome != Biome::Meadow)
            {
                break;
            }
            d.wild.animals.push(create(d, kind, p));
            count += 1;
            break;
        }
    }
}

fn element(b: Biome) -> usize {
    use Biome::*;
    match b {
        Dune | Cedar | Snow => 10,
        Mangrove | Grove => 11,
        Caldera => 12,
        Meadow => rand::gen_range(10, 13),
    }
}

fn budget(s: &Isle) -> usize {
    if s.r >= 450. { 3 } else { 2 }
}

fn nearest(players: &[Vec2], p: Vec2) -> f32 {
    players
        .iter()
        .map(|q| q.distance_squared(p))
        .fold(f32::INFINITY, f32::min)
}

fn point(d: &Island, s: &Isle, players: &[Vec2]) -> Option<Vec2> {
    // 整岛太远，或整个岛都在某人的安全距离里，不做随机地形采样。
    let radius = s.r * 1.16;
    let distance = nearest(players, s.p).sqrt();
    if distance > LOADED + radius || distance + radius <= MIN {
        return None;
    }
    let mut fallback = None;
    for _ in 0..32 {
        let p = s.p
            + Vec2::from_angle(rand::gen_range(0., std::f32::consts::TAU))
                * radius
                * rand::gen_range(0_f32, 1.).sqrt();
        let dd = nearest(players, p);
        if dd <= MIN * MIN
            || dd > LOADED * LOADED
            || s.distance(p) >= -8.
            || !dry(d, p)
            || lit(&d.world, p)
            || protected(&d.world, p)
            || d.wild
                .animals
                .iter()
                .any(|a| a.p.distance_squared(p) < 56. * 56.)
        {
            continue;
        }
        // 优先避开超宽屏的横向视野；若仅狭小海岬符合规则，仍允许在那里生成。
        if players
            .iter()
            .all(|q| (p.x - q.x).abs() > 1980. || (p.y - q.y).abs() > 600.)
        {
            return Some(p);
        }
        if fallback.is_none_or(|(_, best)| dd > best) {
            fallback = Some((p, dd));
        }
    }
    fallback.map(|(p, _)| p)
}

/// 只在房主执行。时钟随世界而非席位保存，换人、重连或反复进出不会多刷一批。
pub(super) fn replenish(d: &mut Island) {
    if !night(d.time) || d.time < d.wild.next_night {
        return;
    }
    d.wild.next_night = d.time + rand::gen_range(27., 33.);
    let players: Vec<_> = std::iter::once(d.player)
        .chain(d.online.iter().copied().skip(1))
        .filter(|p| region(*p).is_none())
        .collect();
    if players.is_empty() {
        return;
    }
    let mut slots = SURFACE_CAP.saturating_sub(surface(d)).min(
        NIGHT_CAP.saturating_sub(
            d.wild
                .animals
                .iter()
                .filter(|a| {
                    monster(a.kind)
                        && region(a.p).is_none()
                        && a.strain.is_none()
                        && (a.rank != 2 || nearest(&players, a.p) <= LOADED * LOADED)
                })
                .count(),
        ),
    );
    // 每岛每轮至多一只。随机起点防止接近全局上限时始终优先补内圈。
    let n = d.world.isles.len();
    if n == 0 || slots == 0 {
        return;
    }
    let start = rand::gen_range(0, n);
    let villages: Vec<_> = village::towns(&d.world).collect();
    for offset in 0..n {
        let i = (start + offset) % n;
        if villages.contains(&i) {
            continue;
        }
        let s = &d.world.isles[i];
        if s.special() == 1 || nearest(&players, s.p) > (LOADED + s.r * 1.16 + 60.).powi(2) {
            continue;
        }
        let mut count = 0;
        let mut elemental = false;
        for a in &d.wild.animals {
            if monster(a.kind)
                && a.p.distance_squared(s.p) < (s.r * 1.16 + 60.).powi(2)
                && s.distance(a.p) < 60.
            {
                count += 1;
                elemental |= a.kind >= 10;
            }
        }
        if count >= budget(s) {
            continue;
        }
        if let Some(p) = point(d, s, &players) {
            // 变体岛的夜兽群由元素怪领头，第二只为异种元素，不复用本岛常规夜兽。
            let kind = if s.variant() == 1 {
                let native = element(s.biome);
                if count == 0 {
                    native
                } else if count == 1 {
                    10 + (native - 9) % 3
                } else {
                    8
                }
            } else if elemental || count == 0 && rand::gen_range(0, 2) == 0 {
                8
            } else {
                element(s.biome)
            };
            d.wild.animals.push(create(d, kind, p));
            slots -= 1;
            if slots == 0 {
                break;
            }
        }
    }
}

pub(super) fn range(kind: usize) -> f32 {
    if monster(kind) { LOADED } else { LOCAL }
}

#[cfg(test)]
pub(super) fn test_coast(d: &Island) -> Vec2 {
    d.world
        .isles
        .iter()
        .map(|s| s.p)
        .find(|&p| !protected(&d.world, p) && dry(d, p) && dry(d, p + Vec2::X * 80.))
        .unwrap()
}

pub(super) fn asleep(kind: usize, dist: f32) -> bool {
    monster(kind) && dist > LOCAL
}
