//! 大地牢在首次进入时一次展开，死亡/重载不补刷；小怪共用已有联机实体、击退与拾取。
use super::*;
use crate::dungeon::Theme;

/// 含蓝图上的七名守卫和一位首领。总量不随地图可行走格数波动。
pub(super) const POPULATION: usize = 960;
pub(super) fn small(kind: usize) -> bool {
    (13..=21).contains(&kind)
}

pub(super) struct Species {
    pub name: [&'static str; 2],
    pub size: f32,
    pub hp: f32,
    pub speed: f32,
    pub power: f32,
}

pub(super) fn species(kind: usize) -> Species {
    let (name, size, hp, speed, power) = match kind {
        13 => (["巨蠕虫", "Giant worm"], 64., 38., 34., 7.),
        14 => (["彩毒毛虫", "Prism grub"], 56., 24., 41., 4.),
        15 => (["琥珀甲虫", "Amber bug"], 52., 28., 47., 5.),
        16 => (["骷髅", "Skeleton"], 56., 25., 43., 5.),
        17 => (["僵尸", "Zombie"], 56., 39., 29., 8.),
        18 => (["引魂灯", "Soul wisp"], 52., 22., 48., 4.),
        19 => (["水母", "Moon jelly"], 56., 24., 38., 5.),
        20 => (["巨蟹", "Giant crab"], 64., 40., 31., 7.),
        21 => (["潮星", "Reef star"], 52., 22., 45., 4.),
        22 => (["千节巢后", "Brood Matron"], 152., 1120., 86., 38.),
        23 => (["骸灯君王", "Lantern King"], 144., 1210., 74., 41.),
        24 => (["流光海皇", "Tide Emperor"], 159., 1080., 92., 36.),
        _ => unreachable!(),
    };
    Species {
        name,
        size,
        hp,
        speed,
        power,
    }
}

/// 只在开新轮时调用。每个地板格至多一只；桥与偏厅也有怪，入口留出整圈安全区。
/// 单独的种子不扰动战斗掉落。小幅抖动消除排队感，身体碰撞盒仍完全落在格内。
pub(super) fn populate(out: &mut Vec<Beast>, room: &ruins::Interior, start: usize) {
    use crate::dungeon::{SIDE, TILE};
    let guards = &out[start..];
    let boss = guards.iter().find(|a| a.rank == 2).expect("raid boss").p;
    let template = guards
        .iter()
        .find(|a| a.rank == 0)
        .expect("raid guard")
        .clone();
    let count = POPULATION - guards.len();
    let mut candidates = Vec::with_capacity(SIDE * SIDE);
    for (i, &floor) in room.plan.floor.iter().enumerate() {
        if !floor {
            continue;
        }
        let grid = vec2((i % SIDE) as f32, (i / SIDE) as f32);
        let p = room.offset + (grid + Vec2::splat(0.5)) * TILE;
        if p.distance_squared(room.gate()) >= 420. * 420.
            && p.distance_squared(boss) >= 112. * 112.
            && guards.iter().all(|a| a.p != p)
        {
            candidates.push(p);
        }
    }
    let mut rng = crate::world::OceanSeed(
        (room.isle.p.x.to_bits() as u64) << 32 | room.isle.p.y.to_bits() as u64,
    );
    out.reserve(count);
    for i in 0..count {
        let index = (rng.unit() * candidates.len() as f32) as usize;
        let mut a = template.clone();
        a.p = candidates.swap_remove(index) + (vec2(rng.unit(), rng.unit()) - 0.5) * 16.;
        a.kind += i % 3;
        a.next += rng.unit() * 0.85;
        a.left = rng.unit() > 0.5;
        out.push(a);
    }
    // 水母宫的首领在中央，其余两座在边缘。按实际距离分位，三种布局都能见到三档。
    // 只排序距离，不重排战斗队列。沿用小怪的 level 存出生强度，追击和读档不改档位。
    let mut distances: Vec<_> = out[start..]
        .iter()
        .filter(|a| small(a.kind))
        .map(|a| a.p.distance_squared(boss))
        .collect();
    distances.sort_unstable_by(f32::total_cmp);
    let inner = distances[distances.len() / 3];
    let outer = distances[distances.len() * 2 / 3];
    for a in &mut out[start..] {
        if small(a.kind) {
            let d = a.p.distance_squared(boss);
            a.level = if d < inner {
                10
            } else if d < outer {
                9
            } else {
                8
            };
            a.hp = a.max_hp();
        }
    }
}

/// 外围弱、内圈强，首领及 0.17.0 已开轮次的小怪（11/12 级）维持原始属性。
pub(super) fn stats(a: &Beast) -> Species {
    let mut s = species(a.kind);
    if small(a.kind) {
        let (life, power, pace) = match a.level {
            8 => (0.70, 0.65, 0.80),
            10 => (1.40, 1.30, 1.13),
            _ => return s,
        };
        s.hp = (s.hp * life).round();
        s.power = (s.power * power).round();
        s.speed = (s.speed * pace).round();
    }
    s
}

/// 调用前已检查入口保护、通路和硬直。不同种群侧移相位错开，不做两两避碰。
pub(super) fn pursue(
    a: &mut Beast,
    room: &ruins::Interior,
    player: Vec2,
    now: f32,
    dt: f32,
    defense: f32,
) -> Option<crate::combat::Hit> {
    let props = stats(a);
    let v = player - a.p;
    let dist = v.length();
    if v.x.abs() > 2. {
        a.left = v.x < 0.;
    }
    let reach = props.size * 0.42 + 17.;
    if dist <= reach && now >= a.next {
        a.next = now + 2.35 + (a.kind % 3) as f32 * 0.18;
        a.follow = Some(follow::Follow::new(now, crate::moves::Action::Bite, v));
        return Some(crate::combat::Hit {
            from: a.p,
            at: player,
            t: now,
            damage: -props.power / defense,
            style: 0,
            arc: false,
            interrupt: false,
            elements: [0; 3],
        });
    }
    if dist > reach - 6. {
        let dir = v / dist;
        let sway = match a.kind {
            13 | 14 => (now * 4. + a.p.y * 0.02).sin() * 0.26,
            18..=20 => (now * 2. + a.p.y * 0.01).sin() * 0.55,
            _ => 0.,
        };
        let step = props.speed * dt * if a.chill > now { 0.42 } else { 1. };
        let next = a.p + (dir + dir.perp() * sway) * step;
        if room.fits(next) {
            a.p = next;
        }
    }
    None
}

pub(super) fn draw(a: &Beast, p: Vec2, now: f32, player: Vec2) {
    thread_local! {
        static SHEET: Texture2D = {
            let t = Texture2D::from_file_with_format(include_bytes!("../../assets/swarm.png"), None);
            t.set_filter(FilterMode::Nearest);
            t
        };
    }
    let size = a.size();
    let frame = ((now * 7. + a.p.y * 0.012) as usize % 6) as f32;
    // 只淡化遮住本机玩家的随从，首领保持实色，预警仍单独绘制。
    let mut tint = WHITE;
    if small(a.kind) {
        // 复用贴图着色，不为每只怪追加几何或文字。外围偏冷，中圈原色，近卫偏暖。
        tint = match a.level {
            8 => Color::from_hex(0xbadfff),
            10 => Color::from_hex(0xffc38c),
            _ => WHITE,
        };
        let delta = p - Vec2::Y * (size * 0.43) - (player - Vec2::Y * 31.);
        let edge = (delta.x.abs() - 14.).max(delta.y.abs() - 22.);
        tint.a = 0.36 + 0.64 * (edge / (size * 0.45)).clamp(0., 1.);
    }
    SHEET.with(|tex| {
        draw_texture_ex(
            tex,
            (p.x - size * 0.5).round(),
            (p.y - size * 0.86).round(),
            tint,
            DrawTextureParams {
                source: Some(Rect::new(frame * 64., (a.kind - 13) as f32 * 64., 64., 64.)),
                dest_size: Some(Vec2::splat(size)),
                flip_x: a.left,
                ..Default::default()
            },
        )
    });
}

pub(crate) fn raid_preview(d: &mut Island, theme: Theme) {
    let w = &d.world;
    d.player = w
        .isles
        .iter()
        .filter(|i| Theme::of(i) == Some(theme))
        .find_map(|i| ruins::enter(w, i.p, i.p))
        .expect("raid gate");
    d.wild = Wild::default();
    visit(d);
    let a = d.wild.animals.iter_mut().find(|a| a.rank == 2).unwrap();
    d.player = a.p + vec2(-143., 45.);
    a.left = true;
    d.selected = 0;
    d.bag[56] = items::Stack {
        id: 238,
        n: 1,
        reforges: 0,
        roll: gear::Roll {
            grade: 4,
            mods: [35, 40, 45],
        },
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use Theme::*;
    #[test]
    fn raid_population_save_and_sleep() {
        let mut d = Island {
            id: 1,
            name: "Expedition".into(),
            wild: Wild::quiet(),
            ..Default::default()
        };
        for theme in [Hive, Necropolis, Palace] {
            d.player = d
                .world
                .isles
                .iter()
                .filter(|i| Theme::of(i) == Some(theme))
                .find_map(|i| ruins::enter(&d.world, i.p, i.p))
                .unwrap();
            visit(&mut d);
            let r = ruins::at(&d.world, d.player).unwrap();
            let mobs: Vec<_> = d
                .wild
                .animals
                .iter()
                .filter(|a| region(a.p) == region(d.player))
                .collect();
            assert_eq!(mobs.len(), 960);
            assert!(mobs.iter().all(|a| r.fits(a.p)));
            for k in 0..3 {
                assert!(
                    mobs.iter()
                        .filter(|a| a.kind == 13 + 3 * theme as usize + k)
                        .count()
                        >= 48
                );
            }
            assert_eq!(
                mobs.iter()
                    .filter(|a| a.rank == 2 && a.kind == 22 + theme as usize)
                    .count(),
                1
            );
        }
        let before: Vec<_> = d.wild.animals.iter().map(|a| a.p).collect();
        let bytes = serde_json::to_vec(&d).unwrap();
        let mut copy: Island = serde_json::from_slice(&bytes).unwrap();
        assert!(crate::save::valid(&copy));
        copy.time += 10.;
        tick(&mut copy, 0.05);
        assert_eq!(
            copy.wild.animals.iter().map(|a| a.p).collect::<Vec<_>>(),
            before
        );
    }
    #[test]
    fn spawn_bands_follow_distance_across_layouts() {
        use crate::dungeon::{Plan, TILE};
        let mut d = Island::default();
        for theme in [Hive, Necropolis, Palace] {
            raid_preview(&mut d, theme);
            let mut r = ruins::at(&d.world, d.player).unwrap();
            for run in 0..16 {
                r.plan = std::rc::Rc::new(Plan::generate(&r.isle, run));
                let mut w = Wild::quiet();
                w.populate(&r, 0., 0, false);
                assert_eq!(w.animals.len(), 960);
                let boss = w.animals.iter().find(|a| a.rank == 2).unwrap().p;
                let mut cells = std::collections::HashSet::new();
                let mut mobs: Vec<_> = w.animals.iter().filter(|a| small(a.kind)).collect();
                assert_eq!(mobs.len(), 959);
                mobs.sort_unstable_by_key(|a| a.p.distance_squared(boss).to_bits());
                assert!(mobs.windows(2).all(|pair| pair[0].level >= pair[1].level));
                for level in 8..=10 {
                    assert!(
                        (315..=325).contains(&mobs.iter().filter(|a| a.level == level).count())
                    );
                }
                for a in mobs {
                    assert!(
                        r.fits(a.p) && a.p.distance(r.gate()) > 390. && a.p.distance(boss) >= 100.
                    );
                    assert!(cells.insert(((a.p - r.offset) / TILE).as_ivec2()));
                    assert_eq!(a.hp, a.max_hp());
                }
            }
        }
    }

    #[test]
    fn stats_persist_after_pursuit_and_legacy_runs_do_not_refill() {
        let mut d = Island::default();
        raid_preview(&mut d, Hive);
        let mut a = d
            .wild
            .animals
            .iter()
            .find(|a| a.level == 8)
            .unwrap()
            .clone();
        let room = ruins::at(&d.world, d.player).unwrap();
        a.p = d.player + Vec2::X * 5.;
        let mut last = (0., 0., 0.);
        for level in 8..=10 {
            a.level = level;
            a.next = 0.;
            let hit = pursue(&mut a, &room, d.player, 1., 0.05, 1.).unwrap();
            let current = (a.max_hp(), -hit.damage, stats(&a).speed);
            assert!(current.0 > last.0 && current.1 > last.1 && current.2 > last.2);
            last = current;
        }
        let saved: Beast = serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
        assert_eq!(saved.level, 10);
        assert_eq!(saved.max_hp(), last.0);
        // 模拟旧轮已经击败首领、只剩两只受伤随从，读档不能补满或改变生命上限。
        d.wild.animals.truncate(2);
        for (b, level) in d.wild.animals.iter_mut().zip([11, 12]) {
            b.level = level;
            b.hp = 7.;
        }
        d.wild = serde_json::from_slice(&serde_json::to_vec(&d.wild).unwrap()).unwrap();
        visit(&mut d);
        assert_eq!(d.wild.animals.len(), 2);
        assert!(
            d.wild
                .animals
                .iter()
                .all(|b| b.hp == 7. && b.max_hp() == species(b.kind).hp)
        );
        d.time += 601.;
        visit(&mut d);
        assert_eq!(d.wild.animals.len(), 960);
    }
    #[test]
    fn sweep_and_boss_cast() {
        for theme in [Hive, Necropolis, Palace] {
            let mut d = Island::default();
            raid_preview(&mut d, theme);
            let boss = d.wild.animals.iter().find(|a| a.rank == 2).unwrap().p;
            let start = d.wild.animals.len();
            d.time += 2.;
            tick(&mut d, 0.05);
            let b = d.wild.animals.iter().find(|a| a.rank == 2).unwrap();
            let (p, t) = b.windup.unwrap();
            assert!(t - d.time > 0.75);
            assert_eq!(p, if theme == Necropolis { boss } else { d.player });
            d.time = t + 0.05;
            let hp = d.stats.hp;
            tick(&mut d, 0.05);
            assert!(d.stats.hp < hp);
            let at = d.wild.animals[0].p;
            for (i, a) in d
                .wild
                .animals
                .iter_mut()
                .filter(|a| small(a.kind))
                .take(18)
                .enumerate()
            {
                a.p = at + vec2((i % 6) as f32 * 7., (i / 6) as f32 * 8.);
            }
            d.player = at - Vec2::X * 43.;
            strike(&mut d, at - Vec2::Y * 22., Some(true));
            assert!(
                start - d.wild.animals.len() >= 16,
                "{:?}:{}",
                theme,
                start - d.wild.animals.len()
            );
            assert!(d.wild.valid());
        }
    }
}
