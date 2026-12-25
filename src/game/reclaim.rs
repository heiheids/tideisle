//! 铲子右键：先回收上层地板，再回收填海块，最后按同一网格开挖天然地表。
//! 预览只读，施工时房主重新校验。旧自由圆形海槽不改变形状。
use super::*;
use crate::{craft, settlement};

/// 现有填海块按实际尺寸整块回收；只有天然地面才根据 Shift 选择挖掘格。
fn center(w: &world::World, cursor: Vec2, large: bool) -> Vec2 {
    match w.fill_at(cursor) {
        Some(i) => w.patches[i],
        None => settlement::snap(if large { 11 } else { 4 }, cursor),
    }
}

// 岸线可能只穿过格子一角。仅小格允许以实际点中的天然干沙代替水中的格心；
// 在填海层叠加前计算，避免把压实外沿、退潮露出的海床或旧坑当成沙源。
fn cut_land(w: &world::World, p: Vec2, cursor: Vec2) -> bool {
    if w.distance(cursor) >= 0. {
        return false;
    }
    if w.distance(p) < 0. {
        return true;
    }
    if p != settlement::snap(4, cursor) || w.natural_distance(p) < 0. {
        return false;
    }
    let shore = w.natural_distance(cursor);
    shore < 0.
        && crate::terrain::sandy_shore(cursor, shore)
        && world::excavate(shore, cursor, &w.inlets) < 0.
        && world::excavate_grid(shore, cursor, &w.digs) < 0.
}

fn yield_at(w: &world::World, p: Vec2) -> (usize, u32) {
    let sand = crate::terrain::sandy_shore(p, w.natural_distance(p));
    let n = if world::grid_half(p) == settlement::CELL {
        4
    } else {
        1
    };
    (if sand { 2 } else { 285 }, n)
}

fn clear_farm(w: &mut world::World, p: Vec2) {
    let half = world::grid_half(p);
    w.farmland.retain(|&q| (q - p).abs().max_element() >= half);
}

impl Game {
    // 预览和实际施工均先用 cut_land 校验点击点，再按完整格子检查保护范围。
    fn check_cut(&self, p: Vec2) -> Result<(), (&'static str, &'static str)> {
        let d = &self.data;
        let w = &d.world;
        if !p.is_finite()
            || p.distance(d.player) > REACH
            || p.abs().max_element() > crate::horizon::PASSAGE - world::PATCH_RADIUS
            || (p != settlement::snap(11, p) && p != settlement::snap(4, p))
        {
            return Err(("靠近地块再挖", "Move closer to the tile"));
        }
        if w.digs.iter().any(|&q| world::grid_overlap(p, q)) {
            return Err(("这里没有可挖的土地", "No soil here"));
        }
        let half = world::grid_half(p);
        let near = |v: Vec2, r: f32| world::patch_distance(v - p, half + 10., true) < r;
        if d.heroes().any(|h| near(h.player, 16.)) || d.online.iter().any(|&v| near(v, 16.)) {
            return Err(("请先离开开挖范围", "Move everyone away from the cut"));
        }
        if near(world::SPAWN, 65.) || w.isles.iter().any(|i| near(i.p, 72.)) {
            return Err(("岛心保护区", "Protected island center"));
        }
        // 同时检查四角和边心，防止格中心在村外、格边却挖进房屋和道路。
        if [-half, 0., half].into_iter().any(|x| {
            [-half, 0., half]
                .into_iter()
                .any(|y| crate::village::reserved(w, p + vec2(x, y)))
        }) {
            return Err(("村庄保护区", "Protected village"));
        }
        if d.water.overlaps(p, half + 28.) {
            return Err(("离淡水或集水坑太近", "Too close to a freshwater basin"));
        }
        if w.nodes.iter().any(|n| near(n.p, 16.)) {
            return Err(("请先采集岸边资源", "Gather nearby resources first"));
        }
        if w.fires.iter().any(|&v| near(v, 24.))
            || crate::industry::overlap(w, p, half)
            || w.built.iter().any(|s| {
                if settlement::floor(s.id) || settlement::crop(s.id) {
                    return (s.p - p).abs().max_element() < half + settlement::half(s.id);
                }
                s.id != settlement::VACANT && near(s.p, craft::radius(s.id) + 12.)
            })
            || w.patches.iter().enumerate().any(|(i, &q)| {
                if w.block(i) {
                    world::grid_overlap(p, q)
                } else {
                    world::patch_distance(p - q, w.patch_radius(i), false) < 8.
                }
            })
        {
            return Err(("避开设施与填海块", "Avoid structures and fill blocks"));
        }
        Ok(())
    }
    /// 超出工具范围则交还给右键寻路。地板由 settlement::recover 先行回收。
    pub(super) fn coast_hint(&self, cursor: Vec2) -> Option<(bool, &'static str, &'static str)> {
        self.cut_hint(cursor, self.dig_large)
    }
    fn cut_hint(&self, cursor: Vec2, large: bool) -> Option<(bool, &'static str, &'static str)> {
        let d = &self.data;
        let w = &d.world;
        if !matches!(self.hand(), Some(32 | 36 | 39))
            || self.mode.is_some()
            || !cursor.is_finite()
            || cursor.distance(d.player) > REACH
            || d.water.fresh(cursor, d.time)
            || d.treasure.land(cursor)
            || settlement::hit(w, cursor).is_some()
        {
            return None;
        }
        if settlement::recoverable_floor(w, cursor, d.player).is_some() {
            return Some((true, "右键 · 回收地板", "RMB · Recover floor"));
        }
        let p = center(w, cursor, large);
        if p.distance(d.player) > REACH {
            return None;
        }
        if w.fill_at(cursor).is_some() {
            return Some(match self.check_fill(p) {
                Ok(()) => (true, "右键 · 回收填海块", "RMB · Recover fill"),
                Err((zh, en)) => (false, zh, en),
            });
        }
        if !cut_land(w, p, cursor) {
            return None;
        }
        Some(match self.check_cut(p) {
            Ok(()) => match yield_at(w, p) {
                (2, 4) => (true, "Shift + 右键 · 沙子 +4", "Shift + RMB · Sand +4"),
                (2, _) => (
                    true,
                    "右键 · 沙子 +1  Shift 挖大坑",
                    "RMB · Sand +1   Shift: large",
                ),
                (_, 4) => (true, "Shift + 右键 · 泥土 +4", "Shift + RMB · Soil +4"),
                _ => (
                    true,
                    "右键 · 泥土 +1  Shift 挖大坑",
                    "RMB · Soil +1   Shift: large",
                ),
            },
            Err((zh, en)) => (false, zh, en),
        })
    }
    pub(crate) fn draw_cut(&self, o: Vec2, u: &crate::ui::Ui) {
        let cursor = u.cursor - o;
        // 访客的预览读取本地按键；实际开挖只用房主收到的该帧输入。
        let large = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        let Some((ok, zh, en)) = self.cut_hint(cursor, large) else {
            return;
        };
        let d = &self.data;
        let (q, r) = match settlement::recoverable_floor(&d.world, cursor, d.player) {
            Some(i) => (
                o + d.world.built[i].p,
                settlement::half(d.world.built[i].id),
            ),
            None => {
                let p = center(&d.world, cursor, large);
                (o + p, world::grid_half(p))
            }
        };
        let rgb = if ok { 0x66ffdb } else { 0xff8967 };
        let c = Color::from_hex(rgb);
        draw_rectangle(q.x - r, q.y - r, r * 2., r * 2., Color { a: 0.18, ..c });
        draw_rectangle_lines(q.x - r, q.y - r, r * 2., r * 2., 2., c);
        for v in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
            let a = q + v * (r - 6.);
            let b = q + v * (r + 4.);
            draw_line(a.x, a.y, b.x, b.y, 2., c);
        }
        let mid = vec2(
            q.x.clamp(149., 1131.),
            q.y + if q.y < 115. { 57. } else { -57. },
        );
        u.boxy(Rect::new(mid.x - 142., mid.y - 14., 284., 28.), 0x163343);
        u.text(&crate::ui::guide_text(u.tr(zh, en)), mid, 16, rgb, 268.);
    }
    fn cut_coast(&mut self, p: Vec2, cursor: Vec2) {
        if !cut_land(&self.data.world, p, cursor) {
            return self.warn("这里没有可挖的土地", "No soil here");
        }
        if let Err((zh, en)) = self.check_cut(p) {
            return self.warn(zh, en);
        }
        let (item, n) = yield_at(&self.data.world, p);
        if !items::add(&mut self.data.bag, item, n) {
            return self.warn("背包装不下挖出的材料", "Not enough bag space");
        }
        clear_farm(&mut self.data.world, p);
        self.data.world.digs.push(p);
        self.dirty = true;
        self.stop();
        self.say(
            format!("{} +{n}", items::name(item, self.data.en)),
            Cue::Sand,
        );
    }
    fn check_fill(&self, q: Vec2) -> Result<(), (&'static str, &'static str)> {
        let d = &self.data;
        let half = world::grid_half(q);
        let near = |v: Vec2, r: f32| world::patch_distance(v - q, half + 10., true) < r;
        if d.heroes().any(|h| near(h.player, 8.)) || d.online.iter().any(|&v| near(v, 8.)) {
            return Err(("有人在填海块上，请先离开", "Move everyone off the block"));
        }
        let w = &d.world;
        if w.built.iter().any(|s| {
            if settlement::floor(s.id) || settlement::crop(s.id) {
                // 相邻格的地板边界刚好相接，不算覆盖本块；非吸附地板仍按实物判定。
                return (s.p - q).abs().max_element() < half + settlement::half(s.id);
            }
            s.id != settlement::VACANT && !craft::water(s.id) && near(s.p, craft::radius(s.id))
        }) || w.fires.iter().any(|&v| near(v, 24.))
            || w.nodes.iter().any(|n| near(n.p, 4.))
            || d.water.overlaps(q, half + 28.)
            || crate::industry::overlap(w, q, half)
        {
            return Err((
                "地块承载设施、资源或水坑，不能回收",
                "Structures, resources or basins need this ground",
            ));
        }
        Ok(())
    }
    pub(super) fn remove_fill(&mut self, p: Vec2) {
        if !p.is_finite() || self.data.player.distance(p) > REACH {
            return self.warn("请走近地块", "Move closer to the tile");
        }
        let w = &self.data.world;
        let Some(i) = w.fill_at(p) else {
            return self.cut_coast(center(w, p, self.dig_large), p);
        };
        let q = w.patches[i];
        if self.data.player.distance(q) > REACH {
            return self.warn("靠近填海块再回收", "Move closer to the fill block");
        }
        if let Err((zh, en)) = self.check_fill(q) {
            return self.warn(zh, en);
        }
        let d = &mut self.data;
        let w = &d.world;
        // 先尝试入包；失败不能丢地块，也不能改变旁边地块的沉积时间。
        if !items::add(&mut d.bag, w.fill_item(i), 1) {
            return self.warn("背包已满", "Bag full");
        }
        let w = &mut d.world;
        clear_farm(w, q);
        w.patches.remove(i);
        // 顺序删除后，同步校正沉积时刻和材质表的下标。
        let shift = |index: &mut usize| {
            if *index == i {
                return false;
            }
            if *index > i {
                *index -= 1;
            }
            true
        };
        w.settling.retain_mut(|v| shift(&mut v.0));
        w.fill_materials.retain_mut(|v| shift(&mut v.0));
        if w.blocks_from == Some(w.patches.len()) {
            w.blocks_from = None;
        }
        self.dirty = true;
        self.stop();
        self.say(
            if self.data.en {
                "Fill block recovered +1"
            } else {
                "回收填海块 +1"
            },
            Cue::Build,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shoreline_sliver_can_be_cut_once_without_mining_the_sea() {
        let (mut g, _) = island();
        g.data.world.nodes.clear();
        g.data.world.built.clear();
        g.data.world.fires.clear();
        let p = vec2(400., 80.);
        let sand = p - Vec2::X * 16.;
        g.data.player = p - Vec2::X * 90.;
        assert_eq!(settlement::snap(4, sand), p);
        assert!(g.data.world.distance(p) > 0. && g.data.world.distance(sand) < 0.);
        assert!(g.coast_hint(p).is_none());
        g.remove_fill(p);
        assert!(g.data.world.digs.is_empty());
        g.data.online.push(p);
        assert!(!g.coast_hint(sand).unwrap().0);
        g.interact(sand);
        assert!(g.data.world.digs.is_empty());
        g.data.online.clear();
        assert!(g.coast_hint(sand).unwrap().0);
        let before = items::count(&g.data.bag, 2);
        g.interact(sand);
        assert!(g.coast_hint(sand).is_none());
        g.remove_fill(sand);
        assert_eq!(g.data.world.digs, vec![p]);
        assert!(g.data.world.valid_digs());
        assert_eq!(items::count(&g.data.bag, 2), before + 1);
    }

    #[test]
    fn sandy_cuts_give_one_or_four_sand() {
        for large in [false, true] {
            let (mut g, _) = island();
            g.data.world.nodes.clear();
            g.data.world.built.clear();
            g.data.world.fires.clear();
            g.dig_large = large;
            let grid = if large { 11 } else { 4 };
            let mut found = false;
            'search: for x in -12..=12 {
                for y in -12..=12 {
                    let p = settlement::snap(grid, vec2(x as f32, y as f32) * 40.);
                    g.data.player = p - p.normalize_or_zero() * 90.;
                    if yield_at(&g.data.world, p).0 != 2 || !g.coast_hint(p).is_some_and(|h| h.0) {
                        continue;
                    }
                    let before = items::count(&g.data.bag, 2);
                    g.interact(p);
                    assert_eq!(g.data.world.digs, vec![p]);
                    assert_eq!(
                        items::count(&g.data.bag, 2) - before,
                        if large { 4 } else { 1 }
                    );
                    found = true;
                    break 'search;
                }
            }
            assert!(found);
        }
    }
    #[test]
    fn cut_channel() {
        let (mut g, _) = island();
        g.dig_large = true;
        g.data.world.nodes.clear();
        g.data.world.built.clear();
        g.data.world.fires.clear();
        let p = vec2(340., 20.);
        g.data.player = p - Vec2::X * 90.;
        assert!(g.coast_hint(p).unwrap().0);
        g.data.player = p - Vec2::X * 140.;
        assert!(g.coast_hint(p).is_none());
        g.data.player = p - Vec2::X * 90.;
        g.data.world.fires.push(p + vec2(0., 19.));
        assert!(g.coast_hint(p).is_none());
        g.data.world.fires.clear();
        g.data.online.push(p);
        assert!(!g.coast_hint(p).unwrap().0);
        g.interact(p);
        assert!(g.data.world.digs.is_empty());
        assert_eq!(items::count(&g.data.bag, 285), 0);
        g.data.online.clear();
        for i in 0..3 {
            let q = p - Vec2::X * (world::BLOCK * i as f32);
            g.data.player = q - Vec2::X * 90.;
            assert!(g.coast_hint(q).unwrap().0);
            g.interact(q + vec2(12., -13.));
            assert_eq!(g.data.world.digs.len(), i + 1);
            assert_eq!(g.data.world.digs[i], q);
            assert_eq!(items::count(&g.data.bag, 285), (i as u32 + 1) * 4);
            assert!(!g.coast_hint(q).is_some_and(|hint| hint.0));
        }
        let w: world::World =
            serde_json::from_slice(&serde_json::to_vec(&g.data.world).unwrap()).unwrap();
        for t in 0..240 {
            for i in 0..=160 {
                assert!(!crate::shore::land(&w, p - Vec2::X * i as f32, t as f32));
            }
        }
    }
    #[test]
    fn quarter_cut_refill_and_recovery_are_atomic() {
        let (mut g, _) = island();
        let p = vec2(240., -40.);
        let parent = settlement::snap(11, p);
        let neighbor = p + Vec2::X * 40.;
        g.data.world.nodes.clear();
        g.data.world.farmland.extend([p, neighbor]);
        g.data.player = p - Vec2::X * 80.;
        assert!(g.coast_hint(p).is_some_and(|hint| hint.0));
        g.interact(p + vec2(13., -11.));
        assert_eq!(g.data.world.digs, vec![p]);
        assert_eq!(g.data.world.farmland, vec![neighbor]);
        assert_eq!(items::count(&g.data.bag, 367), 0);
        assert_eq!(items::count(&g.data.bag, 285), 1);
        assert!(g.data.world.walkable(neighbor));
        assert!(g.check_cut(parent).is_err());
        assert!(!g.data.world.fill_fits(parent));
        assert!(!g.data.world.construct(368, parent, 0., true));
        assert!(g.data.world.place(369, p, 0.));
        assert!(g.data.world.walkable(p));
        assert_eq!(g.data.world.fill_at(neighbor), None);
        assert!(!g.data.world.settle(239.99));
        assert!(g.data.world.settle(240.));
        g.dig_large = true;
        g.interact(p);
        assert_eq!(items::count(&g.data.bag, 367), 1);
        assert_eq!(items::count(&g.data.bag, 369), 0);
        assert!(!g.data.world.walkable(p));
        assert!(g.data.world.valid_digs());
        g.data.world.digs.push(parent);
        assert!(!g.data.world.valid_digs());
    }
    #[test]
    fn no_duplicate_soil_or_loss_on_full_bag() {
        let (mut g, _) = island();
        g.dig_large = true;
        let p = vec2(260., -60.);
        g.data.world.nodes.clear();
        g.data.player = p - Vec2::X * 80.;
        let bag = g.data.bag.clone();
        g.data.bag.fill(Stack {
            id: 1,
            n: 999,
            ..Default::default()
        });
        g.data.bag[56] = bag[56];
        g.interact(p);
        assert!(g.data.world.digs.is_empty());
        g.data.bag = bag;
        g.interact(p - Vec2::splat(20.));
        assert_eq!(g.data.world.digs, vec![p]);
        assert!(g.data.world.valid_digs());
        assert!(g.data.world.place(286, p, 0.));
        assert!(!g.data.world.place(286, p, 0.));
        g.interact(p);
        assert_eq!(items::count(&g.data.bag, 286), 1);
        assert!(!g.data.world.walkable(p));
        g.remove_fill(p);
        assert_eq!(items::count(&g.data.bag, 285), 4);
        g.data.world.digs.push(p);
        assert!(!g.data.world.valid_digs());
        g.data.world.digs[1].x += 1.;
        assert!(!g.data.world.valid_digs());
    }
    #[test]
    fn floor_recovery_preserves_material_and_lower_layer() {
        let (mut g, p) = island();
        let tile = p - Vec2::splat(20.);
        for id in (250..=255).chain(353..=359) {
            assert!(g.data.world.place(id, tile, 0.));
            assert!(g.coast_hint(tile).unwrap().0);
            g.interact(tile);
            assert_eq!(items::count(&g.data.bag, id), 1);
            assert_eq!(g.data.world.patches.len(), 2);
        }
        assert_eq!(items::count(&g.data.bag, 285), 0);
    }
    fn island() -> (Game, Vec2) {
        let mut g = Game::default();
        let p = vec2(660., 20.);
        g.data.player = p - Vec2::X * 80.;
        g.data.world.patches.push(g.data.player);
        g.data.selected = 0;
        g.data.bag[56] = Stack {
            id: 32,
            n: 1,
            ..Default::default()
        };
        assert!(g.data.world.place(11, p, 0.));
        (g, p)
    }
    #[test]
    fn shovel_lifts_floor_then_settled_block() {
        let (mut g, p) = island();
        let tile = p - Vec2::splat(20.);
        assert!(g.data.world.place(250, tile, 0.));
        g.data.time = 300.;
        let before = items::count(&g.data.bag, 63);
        g.remove_fill(p);
        assert_eq!(g.data.world.patches.len(), 2);
        for cursor in [tile, p] {
            g.update(
                &Controls {
                    pointer: g.origin() + cursor,
                    right: true,
                    ..Default::default()
                },
                0.01,
            );
        }
        assert_eq!(items::count(&g.data.bag, 63), before + 1);
        assert!(g.dirty && g.data.world.blocks_from.is_none());
        assert_eq!(g.data.world.patches.len(), 1);
        assert!(!crate::shore::land(&g.data.world, p, g.data.time));
    }
    #[test]
    fn fill_material_round_trip_and_recovery() {
        let (mut g, p) = island();
        assert_eq!(g.data.world.fill_item(1), 63);
        assert!(
            serde_json::to_value(&g.data.world)
                .unwrap()
                .get("fill_materials")
                .is_none()
        );
        for (id, q) in [(286, p + Vec2::X * 80.), (287, p + Vec2::Y * 80.)] {
            assert!(g.data.world.place(id, q, 0.));
            assert!(!g.data.world.place(11, q, 0.));
        }
        g.data.world = serde_json::from_slice(&serde_json::to_vec(&g.data.world).unwrap()).unwrap();
        g.data.world.settle(300.);
        g.remove_fill(p);
        assert_eq!(g.data.world.fill_materials, vec![(1, 286), (2, 287)]);
        g.data.player = p;
        g.remove_fill(p + Vec2::X * 80.);
        assert_eq!(g.data.world.fill_materials, vec![(1, 287)]);
        g.remove_fill(p + Vec2::Y * 80.);
        for id in [63, 286, 287] {
            assert_eq!(items::count(&g.data.bag, id), 1);
        }
        assert!(g.data.world.fill_materials.is_empty());
        assert_eq!(items::count(&g.data.bag, 285), 0);
    }
    #[test]
    fn every_rock_fill_reclaims_the_original_block() {
        let (mut g, p) = island();
        let q = p + Vec2::X * 80.;
        g.data.player = p;
        for id in 346..=352 {
            assert!(g.data.world.place(id, q, 0.));
            g.data.world.settle(300.);
            g.remove_fill(q);
            assert_eq!(items::count(&g.data.bag, id), 1);
            assert!(g.data.world.fill_materials.is_empty());
        }
    }
    #[test]
    fn protected_removal_and_reindex() {
        let (mut g, p) = island();
        assert!(g.data.world.place(11, p + Vec2::X * 80., 150.));
        g.data.online.push(p);
        g.interact(p);
        assert_eq!(g.data.world.patches.len(), 3);
        g.data.online.clear();
        let bag = g.data.bag.clone();
        g.data.bag.fill(Stack {
            id: 1,
            n: 999,
            ..Default::default()
        });
        g.data.bag[56] = bag[56];
        g.interact(p);
        assert_eq!(g.data.world.patches.len(), 3);
        assert!(matches!(g.message.as_str(), "背包已满" | "Bag full"));
        g.data.bag = bag;
        g.interact(p);
        let mut w: world::World =
            serde_json::from_slice(&serde_json::to_vec(&g.data.world).unwrap()).unwrap();
        assert_eq!(w.settling, vec![(1, 390.)]);
        assert!(!w.settle(389.));
        assert!(w.settle(390.));
    }
}
