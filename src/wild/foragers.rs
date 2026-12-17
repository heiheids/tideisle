//! 温和动物每种只用一行动画；与捕食者共用按实际位移累计的 stride。
use super::Beast;
use crate::biome::Biome;
use macroquad::prelude::*;
const SHEET: &[u8] = include_bytes!("../../assets/foragers.png");
// 行、每帧距离、体型倍率。旧群系继续使用原图标。
pub(super) fn species(b: Biome, k: usize) -> Option<(usize, f32, f32)> {
    match (b, k) {
        (Biome::Snow, 0) => Some((0, 2., 0.94)),
        (Biome::Snow, 2) => Some((1, 4., 1.35)),
        (Biome::Grove, 0) => Some((2, 1.5, 0.9)),
        (Biome::Grove, 2) => Some((3, 2.5, 1.12)),
        _ => None,
    }
}
// 温和动物没有攻击冷却，复用 next 表示下一次决策时间。只在换目标时查找浆果。
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) enum Routine {
    Rest,
    Watch,
    Flee(Vec2),
    Seek(Vec2),
    Feed,
}
use Routine::*;
pub(super) fn steer(
    a: &mut Beast,
    delta: Vec2,
    now: f32,
    nodes: &[crate::world::Node],
) -> Option<Vec2> {
    let (row, _, _) = species(a.habitat, a.kind)?;
    let danger = [78., 104., 88., 64.][row];
    let speed = [91., 112., 108., 78.][row];
    let dist = delta.length();
    if dist < danger || a.recoil.and_then(|r| r.age(now)).is_some() {
        let away = if dist > 0.01 { -delta / dist } else { Vec2::X };
        a.routine = Some(Flee(away));
        a.next = now + 0.52;
    } else if !matches!(a.routine, Some(Flee(_))) || now >= a.next {
        if dist < danger + 54. {
            a.routine = Some(Watch);
            a.next = now + 0.4;
        } else if now >= a.next || a.routine.is_none() {
            if matches!(a.routine, Some(Rest | Watch)) {
                // 只观察成熟浆果，不修改资源 cooldown，也不消耗世界随机数。
                let target = nodes
                    .iter()
                    .filter(|n| {
                        n.kind == 2 && n.cooldown <= 0. && n.p.distance_squared(a.p) < 165. * 165.
                    })
                    .min_by(|n, m| {
                        n.p.distance_squared(a.p)
                            .total_cmp(&m.p.distance_squared(a.p))
                    })
                    .map_or_else(
                        || a.p + Vec2::from_angle(now * 1.7 + a.p.x * 0.03 + a.p.y * 0.05) * 55.,
                        |n| n.p,
                    );
                a.routine = Some(Seek(target));
                a.next = now + 5.;
            } else {
                a.routine = Some(Rest);
                a.next = now + 1.1 + (a.p.x * 0.13).sin().abs();
            }
        }
    }
    let v = match a.routine? {
        Flee(dir) => dir * speed,
        Seek(p) if a.p.distance(p) > 19. => {
            (p - a.p).normalize_or_zero() * [19., 22., 17., 18.][row]
        }
        Seek(p) => {
            a.routine = Some(
                if nodes
                    .iter()
                    .any(|n| n.kind == 2 && n.p == p && n.cooldown <= 0.)
                {
                    Feed
                } else {
                    Rest
                },
            );
            a.next = now + 1.6;
            Vec2::ZERO
        }
        Watch => {
            if delta.x.abs() > 1. {
                a.left = delta.x < 0.;
            }
            Vec2::ZERO
        }
        Rest | Feed => Vec2::ZERO,
    };
    Some(v)
}
pub(super) fn draw(a: &Beast, p: Vec2, foot: Vec2, now: f32) -> bool {
    let Some((row, _, scale)) = species(a.habitat, a.kind) else {
        return false;
    };
    thread_local! {static TEX:Texture2D={let t=Texture2D::from_file_with_format(SHEET,None);t.set_filter(FilterMode::Nearest);t};}
    let size = a.size() * scale;
    // 收脚后固定落地帧，避免休息时悬空。只缩放高度，足底不漂移。
    let f = if matches!(a.routine, Some(Rest | Watch | Feed)) {
        0
    } else {
        a.stride.unwrap_or_default() as usize % 6
    };
    let phase = now - a.next;
    let height = size
        * match a.routine {
            Some(Rest) => 0.91 + 0.025 * (phase * 4.).sin(),
            Some(Watch) => 1.06,
            Some(Feed) => 0.9 + 0.08 * (phase * 10.).sin(),
            _ => 1.,
        };
    // 兔、鸟离地时保留脚下阴影，但缩小投影。
    let lift = if matches!(row, 0 | 2) {
        [0., 0.08, 0.22, 0.3, 0.2, 0.04][f]
    } else {
        0.
    };
    draw_ellipse(
        foot.x,
        foot.y,
        size * 0.30 * (1. - lift),
        4.,
        0.,
        Color::new(0., 0., 0., 0.26 - lift * 0.35),
    );
    let flash = a
        .recoil
        .and_then(|r| r.age(now))
        .is_some_and(|dt| dt < 0.08);
    TEX.with(|tex| {
        draw_texture_ex(
            tex,
            p.x - size * 0.5,
            p.y - height * 0.88,
            if flash { PINK } else { WHITE },
            DrawTextureParams {
                source: Some(Rect::new(f as f32 * 64., row as f32 * 64., 64., 64.)),
                flip_x: a.left,
                dest_size: Some(vec2(size, height)),
                ..Default::default()
            },
        )
    });
    true
}
#[test]
fn fleeing_animal_cannot_skip_closed_gate_in_one_tick() {
    let mut d = super::Island {
        world: crate::world::World::seeded(73),
        ..Default::default()
    };
    d.wild.spawn = 999.;
    let start = d.world.isles.iter().find(|s| s.biome == Biome::Snow).unwrap().p;
    d.player = start - Vec2::X * 32.;
    d.world.built.push(crate::craft::Site {
        id: 261,
        p: start + Vec2::X * 40.,
        since: 0.,
        vertical: false,
        chest: vec![],
    });
    for mode in [crate::rules::Mode::Survival, crate::rules::Mode::Creative] {
        d.rules = mode;
        for open in [false, true] {
            d.world.built.last_mut().unwrap().since = if open { -1. } else { 0. };
            let mut a: Beast =
                serde_json::from_str(r#"{"kind":0,"p":[0,0],"hp":10,"next":20,"left":false}"#).unwrap();
            a.p = start;
            a.habitat = Biome::Snow;
            a.routine = Some(Flee(Vec2::X));
            d.wild.animals = vec![a];
            super::tick(&mut d, 0.8);
            let dx = d.wild.animals[0].p.x - start.x;
            assert!(if open { dx > 63. } else { dx <= 17. }, "{mode:?} open={open} dx={dx}");
        }
    }
}
#[test]
fn flee_stays_on_generated_land() {
    let mut d = super::Island {
        world: crate::world::World::seeded(73),
        ..Default::default()
    };
    d.wild.spawn = 999.;
    for biome in [Biome::Snow, Biome::Grove] {
        let center = d.world.isles.iter().find(|i| i.biome == biome).unwrap().p;
        let mut a: Beast =
            serde_json::from_str(r#"{"kind":0,"p":[0,0],"hp":10,"next":0,"left":false}"#).unwrap();
        a.p = center;
        a.habitat = biome;
        d.wild.animals = vec![a];
        for _ in 0..360 {
            let prev = d.wild.animals[0].p;
            d.player = prev - Vec2::X * 32.;
            d.time += 0.02;
            super::tick(&mut d, 0.02);
            let p = d.wild.animals[0].p;
            assert!(d.world.distance(p) < -8. && !d.water.fresh(p, d.time));
            assert!(p.distance(prev) <= 2.3);
        }
        assert!(
            d.wild.animals[0].p.distance(center) > 100.,
            "{biome:?} {:?} {:?}",
            d.world.region(center),
            d.wild.animals[0].p - center
        );
    }
}
#[test]
fn feed_watch_escape_and_recover() {
    use crate::world::Node;
    let far = Vec2::X * 250.;
    let patch = Vec2::X * 45.;
    let mut nodes = [
        Node {
            p: Vec2::X * 22.,
            kind: 2,
            cooldown: 8.,
        },
        Node {
            p: patch,
            kind: 2,
            cooldown: 0.,
        },
    ];
    for (b, k) in [
        (Biome::Snow, 0),
        (Biome::Snow, 2),
        (Biome::Grove, 0),
        (Biome::Grove, 2),
    ] {
        let mut a: Beast =
            serde_json::from_str(r#"{"kind":0,"p":[0,0],"hp":10,"next":0,"left":false}"#).unwrap();
        a.kind = k;
        a.habitat = b;
        assert_eq!(steer(&mut a, far, 0., &nodes), Some(Vec2::ZERO));
        assert_eq!(a.routine, Some(Rest));
        assert!(steer(&mut a, far, 3., &nodes).unwrap().x > 0.);
        assert_eq!(a.routine, Some(Seek(patch)));
        a.p = patch - Vec2::X * 17.;
        steer(&mut a, far, 4., &nodes);
        assert_eq!(a.routine, Some(Feed));
        steer(&mut a, -Vec2::X * 110., 4.2, &nodes);
        assert!(a.left);
        assert_eq!(a.routine, Some(Watch));
        assert!(steer(&mut a, Vec2::X * 45., 4.3, &nodes).unwrap().x < -70.);
        let mut copy: Beast = serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
        assert!(steer(&mut copy, far, 4.7, &nodes).unwrap().x < 0.);
        steer(&mut copy, far, 5., &nodes);
        assert_eq!(copy.routine, Some(Rest));
        nodes[1].cooldown = 6.;
        a.routine = Some(Seek(patch));
        steer(&mut a, far, 4.5, &nodes);
        assert_eq!(a.routine, Some(Rest));
        nodes[1].cooldown = 0.;
    }
}
#[test]
fn seasonal_walk_cycles() {
    let sheet = image::load_from_memory(SHEET).unwrap().to_rgba8();
    assert_eq!(sheet.dimensions(), (384, 256));
    for (row, (b, k)) in [
        (Biome::Snow, 0),
        (Biome::Snow, 2),
        (Biome::Grove, 0),
        (Biome::Grove, 2),
    ]
    .into_iter()
    .enumerate()
    {
        let (index, step, _) = species(b, k).unwrap();
        assert_eq!(index, row);
        assert_eq!(species(Biome::Meadow, k), None);
        let mut a: Beast =
            serde_json::from_str(r#"{"kind":0,"p":[0,0],"hp":10,"next":0,"left":false}"#).unwrap();
        a.kind = k;
        a.habitat = b;
        let mut unique = std::collections::HashSet::new();
        for f in 0..6 {
            let tile =
                image::imageops::crop_imm(&sheet, f * 64, row as u32 * 64, 64, 64).to_image();
            assert!(tile.pixels().filter(|p| p[3] > 0).count() > 450);
            assert!(
                tile.enumerate_pixels()
                    .all(|(x, y, p)| p[3] == 0 || ((1..63).contains(&x) && (1..63).contains(&y)))
            );
            assert!(unique.insert(tile.into_raw()));
            a.walk(step);
            assert_eq!(a.stride, Some(((f + 1) % 6) as f32));
        }
    }
}
