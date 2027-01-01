//! 建造、播种、填海和放生共用玩家视角。主机按访客提交的视野与网格偏好重算落点。
use super::*;
use crate::{craft, settlement};

pub(crate) const REACH: f32 = world::BLOCK * 3.;
/// 木筏是随身载具，放置表示登筏，不写入建筑列表。
pub(crate) const RAFT: usize = 26;

// 原料直接恢复天然地表，不生成可额外回收的填海块。首次回填大坑时拆成剩余三格。
fn raw_pit(w: &world::World, p: Vec2) -> Option<usize> {
    if w.fill_at(p).is_some() {
        return None;
    }
    let parent = settlement::snap(11, p);
    w.digs.iter().position(|&q| q == p || q == parent)
}

fn restore_pit(w: &mut world::World, p: Vec2) -> bool {
    let Some(i) = raw_pit(w, p) else {
        return false;
    };
    let q = w.digs.swap_remove(i);
    if q != p {
        let h = settlement::CELL * 0.5;
        for x in [-h, h] {
            for y in [-h, h] {
                let cell = q + vec2(x, y);
                if cell != p {
                    w.digs.push(cell);
                }
            }
        }
    }
    true
}

fn launchable(d: &Island, p: Vec2) -> bool {
    crate::ruins::region(d.player).is_none()
        && crate::horizon::allows(d.player, p)
        && !crate::shore::land(&d.world, p, d.time)
        && !d.treasure.land(p)
        && !d.water.fresh(p, d.time)
        && settlement::clear_path(&d.world, d.player, p)
}

#[cfg(test)]
mod tests;

enum Blocked {
    Range,
    Occupied,
    Terrain,
}

impl Game {
    // 直接播种仍走房主原有的占地、距离和消耗检查。非耕地上的普通点击不消耗食物。
    pub(crate) fn direct_seed(&self, p: Vec2) -> Option<usize> {
        let id = self.placing().filter(|&id| settlement::crop(id))?;
        let cell = settlement::snap(id, p);
        let w = &self.data.world;
        (w.farmland.contains(&cell) || crate::industry::tray::location(w, cell)).then_some(id)
    }

    /// Alt+左键切换预览；点中已建围挡时就地旋转，并像传送带一样记住新方向。
    pub(super) fn rotate_barrier(&mut self, c: &Controls, p: Vec2) -> bool {
        if !c.alt || !c.pressed || c.right || !c.visible().contains(c.pointer) {
            return false;
        }
        let d = &mut self.data;
        if let Some(i) = settlement::pick(&d.world, p)
            && let site = &mut d.world.built[i]
            && settlement::barrier(site.id)
            && (d.rules.creative() || site.p.distance(d.player) <= REACH)
        {
            site.vertical = !site.vertical;
            d.barrier_vertical = site.vertical;
        } else if self.placing().is_some_and(settlement::barrier) {
            self.data.barrier_vertical = !self.data.barrier_vertical;
        } else {
            return false;
        }
        self.stop();
        self.cue = Some(Cue::Tap);
        true
    }

    // 不回退到普通敲击；拆除命中后即使背包满、箱子非空，也只反馈原因。
    pub(super) fn shift_recover(&mut self, p: Vec2) -> bool {
        if !self.hand().is_some_and(|id| items::tier(id) > 0) {
            return false;
        }
        if !p.is_finite() || p.distance(self.data.player) > REACH {
            self.warn("回收范围为身边 3 个填海格", "Recover within 3 land tiles");
            return true;
        }
        let msg = settlement::dismantle(&mut self.data, p, true)
            .or_else(|| crate::industry::recover(&mut self.data, p));
        if let Some(msg) = msg {
            self.stop();
            self.say(msg, Cue::Build);
            return true;
        }
        false
    }

    fn plan(&self, id: usize, pointer: Vec2, view: Rect, snap: bool) -> (Vec2, Option<Blocked>) {
        let d = &self.data;
        let raw = pointer - self.origin();
        // 航行目的地取实际水面，不吸附到岸边网格。预览与主机使用同一潮位判定。
        if id == RAFT {
            let fail =
                if !raw.is_finite() || !view.contains(pointer) || raw.distance(d.player) > REACH {
                    Some(Blocked::Range)
                } else if !launchable(d, raw) {
                    Some(Blocked::Terrain)
                } else {
                    None
                };
            return (raw, fail);
        }
        let pit = if id == 367 { d.water.pit(raw) } else { None };
        let p = if let Some(q) = pit {
            q
        } else if settlement::barrier(id) && id != items::RANCH_FENCE {
            // 牧栏必须对齐统一小格，不能被未对齐的旧墙拉离格心。
            settlement::join(&d.world, raw, snap)
        } else if settlement::aligned(id, snap) {
            settlement::snap(id, raw)
        } else {
            raw
        };
        // 看得见的点才可点击；吸附后再检查中心，避免在视野外或半径外落地。
        let free = d.rules.creative();
        let fail = if !p.is_finite()
            || !view.contains(pointer)
            || (free && !view.contains(p + self.origin()))
            || (!free && id != crate::lighting::FLOAT && p.distance(d.player) > REACH)
        {
            Some(Blocked::Range)
        } else if settlement::barrier(id)
            && id != items::RANCH_FENCE
            && d.heroes()
                .any(|h| (h.player - p).abs().max_element() < settlement::WALL_RADIUS)
        {
            Some(Blocked::Occupied)
        } else if pit.is_some() || id == crate::lighting::FLOAT {
            None
        } else if !free && (d.water.overlaps(p, craft::radius(id)) || d.treasure.land(p)) {
            Some(Blocked::Terrain)
        } else {
            None
        };
        (p, fail)
    }

    pub(crate) fn preview_site(&self, id: usize, pointer: Vec2) -> (Vec2, bool) {
        let d = &self.data;
        let (p, fail) = self.plan(id, pointer, crate::viewport::bounds(), d.settings.snap);
        if id == RAFT {
            return (p, fail.is_none());
        }
        let ok = fail.is_none()
            && if crate::lighting::lamp(id) {
                crate::lighting::fits(d, id, p)
            } else if id == 367 && d.water.pit(p).is_some() {
                true
            } else if id == 367 && matches!(self.hand(), Some(2 | 285)) {
                raw_pit(&d.world, p).is_some()
            } else if matches!(id, 289..=291) {
                wild::can_release(d, id, p)
            } else if crate::industry::placeable(id) {
                crate::industry::can_place(d, id, p)
            } else if settlement::crop(id)
                && let Some(ok) = crate::industry::tray::vacant(&d.world, p)
            {
                ok
            } else if d.rules.creative() {
                d.world.free_site(id, p)
            } else {
                d.world.valid(id, p)
            };
        (p, ok)
    }

    pub(super) fn place(&mut self, id: usize, c: &Controls) {
        let free = self.data.rules.creative();
        let snap = if self.data.seat == 0 {
            self.data.settings.snap
        } else {
            c.snap
        };
        let (p, fail) = self.plan(id, c.pointer, c.visible(), snap);
        if id == RAFT {
            match fail {
                Some(Blocked::Range) => self.warn("请在身边 3 格内下水", "Launch within 3 tiles"),
                Some(_) => self.warn("请选无遮挡的海面", "Choose unobstructed sea"),
                None => self.board_raft(p),
            }
            return;
        }
        match fail {
            Some(Blocked::Range) if free => {
                return self.warn("请选择视野内的落点", "Choose a point in view");
            }
            Some(Blocked::Range) => {
                return self.warn("放置范围为身边 3 个填海格", "Build within 3 land tiles");
            }
            Some(Blocked::Occupied) => return self.warn("请离开施工格", "Move off the tile"),
            _ => (),
        }
        let placed = fail.is_none()
            && if crate::lighting::lamp(id) {
                if !crate::lighting::fits(&self.data, id, p) {
                    false
                } else {
                    self.data
                        .world
                        .lights
                        .push(crate::lighting::Light { p, id });
                    true
                }
            } else if id == 367 && self.data.water.backfill(p, self.data.time) {
                true
            } else if id == 367 && matches!(self.hand(), Some(2 | 285)) {
                restore_pit(&mut self.data.world, p)
            } else if matches!(id, 289..=291) {
                wild::release(&mut self.data, id, p)
            } else if crate::industry::placeable(id) {
                crate::industry::place(&mut self.data, id, p)
            } else if settlement::crop(id) && crate::industry::tray::location(&self.data.world, p) {
                crate::industry::tray::plant(&mut self.data.world, p, id)
            } else if settlement::barrier(id) {
                self.data.world.construct_oriented(
                    id,
                    p,
                    self.data.time,
                    free,
                    self.data.barrier_vertical,
                )
            } else if free {
                self.data.world.construct(id, p, self.data.time, true)
            } else {
                self.data.world.place(id, p, self.data.time)
            };
        if !placed {
            if settlement::crop(id) && crate::industry::tray::location(&self.data.world, p) {
                return self.warn("这格已经种过了", "Plot occupied");
            }
            if matches!(id, 4 | 13..=16 | 19..=21) && !self.data.world.farmland.contains(&p) {
                return self.warn("先在工作台做石锄，用锄头翻耕泥土", "Craft a stone hoe at a bench and till soil first");
            }
            self.warn("位置无效，请选择空地", "Choose a clear spot");
            return;
        }
        if !free {
            let s = &mut self.data.bag[56 + self.data.selected];
            s.n -= 1;
            if s.n == 0 {
                *s = Stack::default();
            }
        }
        self.dirty |= craft::fill(id);
        self.cue = Some(if id == 10 { Cue::Fire } else { Cue::Build });
        self.stop();
    }
}
