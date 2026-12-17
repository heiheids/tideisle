//! 通电种植盘。一大格四块独立耕地，地面格心、点击和植物贴图共用同一坐标。
//! 收成留一份作种，另外的成品停在对应植株上，传送带取完才开始下一茬。
use super::*;
use crate::{farm, items, settlement};

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Plot {
    pub crop: usize,
    pub ticks: u32,
    /// 同一出料位先送果实，再送预留一粒之后的种子。堵带时不进入下一轮。
    #[serde(default)]
    pub surplus: u32,
}

pub fn center(p: Vec2, i: usize) -> Vec2 {
    p + vec2((i % 2) as f32 - 0.5, (i / 2) as f32 - 0.5) * settlement::CELL
}
fn at(w: &World, p: Vec2) -> Option<(usize, usize)> {
    let i = pick(w, p)?;
    let m = &w.factory.units[i];
    let q = p - m.p;
    (m.id == FARM).then_some((i, usize::from(q.x >= 0.) + 2 * usize::from(q.y >= 0.)))
}
pub fn location(w: &World, p: Vec2) -> bool {
    at(w, p).is_some()
}
pub fn vacant(w: &World, p: Vec2) -> Option<bool> {
    let (i, k) = at(w, p)?;
    Some(w.factory.units[i].plants[k].crop == 0)
}
pub fn plant(w: &mut World, p: Vec2, crop: usize) -> bool {
    let Some((i, k)) = at(w, p) else {
        return false;
    };
    let bed = &mut w.factory.units[i].plants[k];
    if bed.crop != 0 || !settlement::crop(crop) {
        return false;
    }
    bed.crop = crop;
    true
}
fn seed(crop: usize) -> usize {
    match crop {
        4 => 4,
        settlement::BERRIES => 75,
        19..=21 => crop + 403,
        _ => crop + 54,
    }
}
pub fn sample(w: &World, p: Vec2) -> Option<usize> {
    let (i, k) = at(w, p)?;
    let crop = w.factory.units[i].plants[k].crop;
    (crop != 0).then(|| seed(crop))
}
fn duration(crop: usize) -> u32 {
    let s = crate::craft::Site {
        id: crop,
        p: Vec2::ZERO,
        since: 0.,
        vertical: false,
        chest: vec![],
    };
    (s.remaining(0.).unwrap_or_default() * 5. / 1.2).ceil() as u32
}
pub(super) fn valid(u: &Unit) -> bool {
    if u.id != FARM {
        return u.plants.is_empty();
    }
    u.plants.len() == 4
        && u.plants.iter().zip(&u.output).all(|(bed, s)| {
            if bed.crop == 0 {
                return bed.ticks == 0 && s.n == 0 && bed.surplus == 0;
            }
            settlement::crop(bed.crop)
                && bed.ticks <= duration(bed.crop)
                && (bed.surplus == 0 || (19..=21).contains(&bed.crop) && bed.surplus <= 3)
                && (s.n == 0
                    || s.id == seed(bed.crop) && s.n <= 3
                    || (19..=21).contains(&bed.crop) && s.id == bed.crop + 406 && s.n <= 4)
        })
}
pub(super) fn grow(u: &mut Unit, t: f32) {
    for (k, (bed, s)) in u.plants.iter_mut().zip(&mut u.output).enumerate() {
        if bed.crop == 0 || s.n > 0 {
            continue;
        }
        if bed.surplus > 0 {
            *s = Stack {
                id: seed(bed.crop),
                n: std::mem::take(&mut bed.surplus),
                ..Default::default()
            };
            continue;
        }
        bed.ticks += 1;
        if bed.ticks >= duration(bed.crop) {
            let pos = center(u.p, k);
            let since = u.cursor as f32;
            let (id, n) =
                if let Some([fruit, (_, seeds)]) = farm::produce::harvest(bed.crop, pos, since) {
                    bed.surplus = seeds - 1;
                    fruit
                } else {
                    let (id, count) = farm::harvest(bed.crop, pos, t, since);
                    (id, count - 1)
                };
            *s = Stack {
                id,
                n,
                ..Default::default()
            };
            u.cursor = u.cursor.wrapping_add(1);
            bed.ticks = 0;
        }
    }
}
/// 旧版多余原料、机油与收成留给玩家拆盘时原样取回。
pub fn migrate(w: &mut World) {
    for u in w
        .factory
        .units
        .iter_mut()
        .filter(|u| u.id == FARM && u.plants.is_empty())
    {
        u.plants = vec![Plot::default(); 4];
        let inputs = u.input.len();
        for (i, mut s) in u
            .input
            .drain(..)
            .chain(u.output.drain(..))
            .chain([std::mem::take(&mut u.lube)])
            .enumerate()
        {
            if s.n == 0 {
                continue;
            }
            if i < inputs
                && let Some(crop) = farm::seed(s.id)
                && u.plants[0].crop == 0
            {
                u.plants[0] = Plot {
                    crop,
                    surplus: 0,
                    ticks: ((u.progress * 5.) as u32).min(duration(crop)),
                };
                s.n -= 1;
            }
            if s.n != 0 {
                u.returns.push(s);
            }
        }
        u.output = vec![Stack::default(); 4];
        u.recipe = 0;
        u.progress = 0.;
        u.oil = 0.;
    }
}
pub(super) fn recover(d: &mut Island, i: usize) -> bool {
    let u = &d.world.factory.units[i];
    let mut bag = d.bag.clone();
    if !d.rules.creative()
        && (!items::add(&mut bag, FARM, 1)
            || u.plants
                .iter()
                .any(|b| b.crop != 0 && !items::add(&mut bag, seed(b.crop), 1 + b.surplus))
            || u.output
                .iter()
                .any(|s| s.n > 0 && !items::put(&mut bag, *s)))
    {
        return false;
    }
    if u.returns.iter().any(|s| !items::put(&mut bag, *s)) {
        return false;
    }
    d.bag = bag;
    d.world.factory.units.swap_remove(i);
    true
}
pub(super) fn draw(u: &Unit, p: Vec2, ui: &Ui, tex: Option<&Texture2D>) {
    let slab = |x: f32, y: f32, w, h, color| {
        draw_rectangle(p.x + x, p.y + y, w, h, Color::from_hex(color))
    };
    slab(-40., -40., 80., 80., 0x182634);
    slab(-39., -39., 78., 77., 0x708593);
    slab(-39., -39., 77., 2., 0xe8f7ff);
    slab(-38., -37., 2., 73., 0xbdd6d9);
    slab(-36., -36., 72., 72., 0x4f2f27);
    for k in 0..4 {
        let q = center(Vec2::ZERO, k) * 0.88;
        slab(q.x - 17., q.y - 17., 34., 34., 0x895339);
        for j in 0..4 {
            let y = q.y - 15. + 8. * j as f32;
            slab(q.x - 15., y, 31., 2., 0xca8651);
            slab(q.x - 16., y + 4., 30., 2., 0x633d2f);
        }
        let bed = &u.plants[k];
        if bed.crop == 0 {
            continue;
        }
        let stage = if u.output[k].n > 0 {
            2
        } else {
            usize::from(bed.ticks * 2 >= duration(bed.crop))
        };
        if bed.crop == settlement::BERRIES {
            ui.icon(
                if stage == 2 { 75 } else { 8 },
                p + q,
                20. + stage as f32 * 6.,
            );
        } else if let Some(tex) = tex {
            let row = farm::produce::row(bed.crop);
            let corner = p + q - Vec2::splat(17.);
            draw_texture_ex(
                tex,
                corner.x,
                corner.y,
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new((row * 3 + stage) as f32 * 96., 0., 96., 96.)),
                    dest_size: Some(Vec2::splat(34.)),
                    ..Default::default()
                },
            );
        }
    }
    slab(
        -4.,
        36.,
        8.,
        2.,
        if u.powered { 0xa8ff90 } else { 0x414b56 },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::Game, input::Controls};
    const HOME: Vec2 = vec2(20., 20.);
    #[test]
    fn four_independent_plantings_by_pointer_without_panel() {
        let mut g = Game::default();
        g.data.player = vec2(100., 100.);
        g.data.world.nodes.clear();
        g.data.world.factory.units = vec![Unit::new(FARM, HOME)];
        for (k, item) in [4, 67, 68, 69].into_iter().enumerate() {
            let q = center(HOME, k);
            g.data.bag[56] = Stack {
                id: item,
                n: 2,
                ..Default::default()
            };
            for alt in [true, true, false] {
                let c = Controls {
                    right: true,
                    alt,
                    pointer: q + g.origin(),
                    ..Default::default()
                };
                g.update(&c, 0.016);
                assert!(g.mode.is_none());
                assert_eq!(sample(&g.data.world, q), Some(item));
                assert_eq!(g.data.bag[56].n, 1);
            }
        }
        assert!(super::super::valid(&g.data.world));
    }
    #[test]
    fn electricity_only_jams_and_recovery() {
        let mut d = Island {
            player: vec2(100., 100.),
            ..Default::default()
        };
        let mut tray = Unit::new(FARM, HOME);
        for (b, c) in tray.plants.iter_mut().zip([4, 13, 16, settlement::BERRIES]) {
            b.crop = c;
            b.ticks = duration(c) - 1;
        }
        d.world.factory.units = vec![tray];
        production::step(&mut d);
        assert!(d.world.factory.units[0].output.iter().all(|s| s.n == 0));
        let mut generator = Unit::new(GENERATOR, vec2(-140., 20.));
        generator.fuel = 100.;
        generator.oil = 100.;
        d.world.factory.units.extend([
            generator,
            Unit::new(CABLE, vec2(-80., 0.)),
            Unit::new(CABLE, vec2(-40., 0.)),
        ]);
        production::step(&mut d);
        let tray = &d.world.factory.units[0];
        assert!(tray.powered && tray.oil == 0. && tray.lube.n == 0);
        let pending = tray.output.clone();
        assert!(pending.iter().all(|s| (1..=3).contains(&s.n)));
        assert!(super::super::valid(&d.world));
        let mut belt = Unit::new(BELT, vec2(80., 0.));
        belt.output[0] = Stack {
            id: 0,
            n: 10,
            ..Default::default()
        };
        d.world.factory.units.push(belt);
        for _ in 0..25 {
            production::step(&mut d);
        }
        assert_eq!(d.world.factory.units[0].output, pending);
        d.world.factory.units[4].output[0] = Stack::default();
        d.world.factory.units[1].fuel = 0.;
        production::step(&mut d);
        assert_eq!(d.world.factory.units[0].output, pending);
        d.world.factory.units[1].fuel = 100.;
        for _ in 0..pending[0].n {
            production::step(&mut d);
            let received = std::mem::take(&mut d.world.factory.units[4].output[0]);
            assert_eq!((received.id, received.n), (pending[0].id, 1));
        }
        let tray = &d.world.factory.units[0];
        assert_eq!(tray.output[0].n, 0);
        assert!(tray.plants[0].ticks > 0);

        let before = items::count(&d.bag, 67);
        assert!(recover(&mut d, 0));
        assert_eq!(items::count(&d.bag, 67), before + 1 + pending[1].n);
    }
}

#[test]
fn split_harvest_survives_wait_and_saves_one_seed() {
    for id in 19..=21 {
        let mut u = Unit::new(FARM, vec2(20., 20.));
        u.plants[0].crop = id;
        let [fruit, seeds] = farm::produce::harvest(id, center(u.p, 0), 0.).unwrap();
        for _ in 0..duration(id) {
            grow(&mut u, 10.);
        }
        assert!(valid(&u));
        assert_eq!((u.output[0].id, u.output[0].n), fruit);
        let mut u: Unit = serde_json::from_slice(&serde_json::to_vec(&u).unwrap()).unwrap();
        grow(&mut u, 25.);
        assert_eq!(u.output[0].n, fruit.1);
        u.output[0] = Stack::default();
        grow(&mut u, 26.);
        assert_eq!((u.output[0].id, u.output[0].n + 1), seeds);
        u.output[0] = Stack::default();
        grow(&mut u, 27.);
        assert_eq!((u.plants[0].crop, u.plants[0].ticks), (id, 1));
        assert!(valid(&u));
    }
}
