//! 用岛屿自己的随机流布置住宅。布局既不消耗资源生成的随机数，也不依赖可改造的地貌。
use super::*;
use crate::world::{Isle, OceanSeed};
use std::cell::Cell;

type Addresses = [Vec2; 10];
// 只缓存各岛最后一次结果；换世界、改岛形时比较完整的原始岛屿参数。
type Entry = Cell<Option<(Isle, Addresses)>>;
thread_local! { static CACHE: [Entry; 24] = const { [const { Cell::new(None) }; 24] }; }

fn scale(s: &Isle) -> f32 {
    (s.r / 420.).clamp(0.54, 1.)
}
fn plan(s: &Isle, count: usize) -> Addresses {
    let mut random = OceanSeed(mix((s.p.x.to_bits() as u64) << 32 | s.p.y.to_bits() as u64));
    let mut points = [s.p; 10];
    let size = scale(s);
    for n in 0..count {
        // 随机选址，优先留足房距和门前活动空间；旧版狭窄小岛退让到可用最大间距。
        let mut best = -1.;
        for _ in 0..256 {
            let delta = Vec2::from_angle(random.unit() * std::f32::consts::TAU)
                * random.unit().sqrt()
                * (s.r * 0.76).min(274.);
            let p = s.p + delta;
            if s.distance(p) > -38. * size || s.distance(p + vec2(0., 34.) * size) > -16. {
                continue;
            }
            let gap = points[..n]
                .iter()
                .map(|q| q.distance(p))
                .fold(delta.length() * 1.65, f32::min);
            if gap > best {
                best = gap;
                points[n] = p;
                if best > 132. * size {
                    break;
                }
            }
        }
    }
    points
}
fn addresses(w: &World, i: usize) -> Addresses {
    let s = w.isles[i];
    CACHE.with(|cache| {
        let slot = &cache[i % cache.len()];
        if let Some((key, points)) = slot.get()
            && key == s
        {
            return points;
        }
        let points = plan(&s, population(w, i));
        slot.set(Some((s, points)));
        points
    })
}
pub(super) fn resident(d: &Island, i: usize, n: usize) -> Vec2 {
    let s = &d.world.isles[i];
    let house = addresses(&d.world, i)[n];
    // 每 12～19 秒才走两小步，固定相位使访客看到相同的位置。
    let phase = mix(i as u64 * 11 + n as u64);
    let period = 12. + (phase % 8) as f32;
    let clock = d.time + (phase % 790) as f32 * 0.17;
    let segment = (clock / period).floor() as u64;
    let offset = |j| {
        let h = mix(phase ^ j);
        vec2((h % 35) as f32 - 17., 32. + ((h >> 8) % 9) as f32)
    };
    let t = ((clock % period) / 0.92).min(1.);
    let mut p = house + offset(segment).lerp(offset(segment + 1), t * t * (3. - 2. * t)) * scale(s);
    for _ in 0..8 {
        if s.distance(p) < -12. {
            break;
        }
        p = p.lerp(house, 0.25);
    }
    // 村民的位置由时钟直接推导，不经过野兽 AI。狭小村落的保护圈外仍可能有墙角
    // 伸进门前，按住宅这个固定锚点截断散步路线，确保不同客户端得到同一站位。
    if !crate::settlement::clear_path(&d.world, house, p) {
        let mut near = house;
        for _ in 0..8 {
            let mid = near.lerp(p, 0.5);
            if crate::settlement::clear_path(&d.world, house, mid) {
                near = mid;
            } else {
                p = mid;
            }
        }
        return near;
    }
    p
}
pub(crate) fn reserved_on(w: &World, i: usize, p: Vec2) -> bool {
    let s = &w.isles[i];
    p.distance_squared(s.p) < 340. * 340.
        && addresses(w, i)[..population(w, i)]
            .iter()
            .any(|q| p.distance_squared(*q) < (65. * scale(s)).powi(2))
}

pub(super) fn portrait(u: &Ui, job: usize, p: Vec2, size: f32) {
    u.icon(1400 + [0, 1, 2, 3, 2, 1][job], p, size);
    if matches!(job, 4 | CHEF) {
        // 白围裙；厨师戴高帽、青领巾，与屠夫的红腰带区分。
        let z = size / 32.;
        let rect = |x: f32, y: f32, w: f32, h: f32, rgb| {
            draw_rectangle(p.x + x * z, p.y + y * z, w * z, h * z, Color::from_hex(rgb))
        };
        rect(-4., 1., 9., 10., 0x91453c);
        rect(-3., 1., 7., 9., 0xffefce);
        if job == CHEF {
            rect(-4., 0., 9., 2., 0x237775);
            rect(-1., 2., 3., 3., 0x31938e);
            rect(-6., -17., 13., 6., 0xc9e8dc);
            rect(-8., -18., 17., 5., 0xfff9e4);
            rect(-6., -20., 4., 4., 0xfff9e4);
            rect(-1., -21., 4., 4., 0xfff9e4);
            rect(4., -20., 4., 4., 0xfff9e4);
            return;
        }
        rect(-5., 4., 11., 2., 0xc54338);
        rect(-1., 7., 4., 2., 0xe2b191);
        rect(-7., -15., 15., 3., 0xf3e1c6);
        rect(-5., -16., 10., 3., 0xfff4df);
        rect(-6., -13., 13., 2., 0xb93732);
    }
}

pub fn draw(d: &Island, o: Vec2, u: &Ui, lights: &mut Vec<(Vec2, f32)>) {
    for i in towns(&d.world) {
        let isle = &d.world.isles[i];
        let center = isle.p;
        if !crate::viewport::expanded(Rect::new(-390., -390., 2060., 1500.)).contains(center + o) {
            continue;
        }
        let size = scale(isle);
        let points = addresses(&d.world, i);
        let houses = &points[..population(&d.world, i)];
        for (n, &house) in houses.iter().enumerate() {
            let door = vec2(0., 24.) * size;
            let start = houses[..n].iter().map(|p| *p + door).fold(center, |a, b| {
                if a.distance_squared(house) < b.distance_squared(house) {
                    a
                } else {
                    b
                }
            });
            let end = house + door;
            let steps = (start.distance(end) / 19.).ceil() as usize;
            for j in 0..steps {
                let p = start.lerp(end, j as f32 / steps as f32);
                if isle.distance(p) > -16. {
                    continue;
                }
                let q = o + p;
                draw_ellipse(q.x, q.y, 17., 12., 0., Color::from_hex(0x946648));
                draw_ellipse(
                    q.x,
                    q.y,
                    15.,
                    10.,
                    0.,
                    Color::from_hex(if j % 2 == 0 { 0xc69768 } else { 0xcfa170 }),
                );
            }
        }
        for (n, &p) in houses.iter().enumerate() {
            let job = job(n);
            lights.push((p, 105. * crate::lighting::RANGE_GAIN));
            draw_ellipse(
                p.x + o.x,
                p.y + o.y,
                51. * size,
                10.,
                0.,
                Color::new(0., 0., 0., 0.23),
            );
            u.icon(
                1404 + [0, 1, 2, 3, 0, 2][job],
                o + p - vec2(0., 46. * size),
                112. * size,
            );
            u.icon(
                [56, 11, 59, 1414, 79, 292][job],
                o + p + vec2(-35., 6.) * size,
                33. * size,
            );
        }
        for n in 0..houses.len() {
            let q = o + resident(d, i, n);
            draw_ellipse(q.x, q.y, 17., 4., 0., Color::new(0., 0., 0., 0.27));
            portrait(u, job(n), q - vec2(0., 26.), 58.);
            if (q - u.cursor - vec2(0., 27.)).length() < 31. {
                u.boxy(Rect::new(q.x - 36., q.y - 75., 72., 22.), INK);
                u.text(
                    JOBS[job(n)][d.en as usize],
                    q - vec2(0., 64.),
                    14,
                    GOLD,
                    67.,
                );
            }
        }
        customs::banner(d, i, o + center, u);
    }
}

#[test]
fn one_dry_address_per_person() {
    let mut populations = [false; 5];
    let mut d = Island::default();
    for seed in 0..64 {
        d.world = World::seeded(seed);
        for i in towns(&d.world) {
            let count = population(&d.world, i);
            populations[count - 6] = true;
            let s = &d.world.isles[i];
            let houses = addresses(&d.world, i);
            assert_eq!(houses, plan(s, count));
            for n in 0..count {
                assert!(
                    houses[..n]
                        .iter()
                        .all(|p| p.distance(houses[n]) > 72. * scale(s)),
                    "seed {seed} island {i} house {n}"
                );
                assert!(reserved_on(&d.world, i, houses[n]));
                for t in [0., 8., 17., 42., 125.] {
                    d.time = t;
                    let p = resident(&d, i, n);
                    assert!(s.distance(p) < -10. && p.distance(houses[n]) < 55.);
                }
            }
        }
    }
    assert!(populations.into_iter().all(|p| p));
}

#[test]
fn residents_stop_at_closed_gate_and_resume_when_open() {
    let mut d = Island::default();
    let i = towns(&d.world).next().unwrap();
    let goal = resident(&d, i, 0);
    d.world.built.push(crate::craft::Site {
        p: goal + Vec2::Y * 18.,
        id: 263,
        since: 0.,
        vertical: false,
        chest: vec![],
    });
    assert!(!crate::settlement::blocked(&d.world, resident(&d, i, 0)));
    d.world.built.last_mut().unwrap().since = -1.;
    assert_eq!(resident(&d, i, 0), goal);
}

#[test]
fn residents_rest_between_short_walks() {
    let mut d = Island::default();
    let i = towns(&d.world).next().unwrap();
    for n in 0..population(&d.world, i) {
        d.time = 0.;
        let mut last = resident(&d, i, n);
        let mut moving = 0;
        for frame in 1..=1200 {
            d.time = frame as f32 * 0.1;
            let q = resident(&d, i, n);
            moving += usize::from(last != q);
            last = q;
        }
        assert!((1..125).contains(&moving));
    }
}
