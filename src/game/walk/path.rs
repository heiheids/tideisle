//! 优先直达。遇阻才按 16 像素格做有界 A*，沿途按行走规则探测，不改动世界。
use super::*;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

const STEP: f32 = 16.;
const BUDGET: usize = 1400;

struct Map<'a> {
    data: &'a Island,
    room: Option<ruins::Interior>,
    raft: bool,
}
impl Map<'_> {
    fn clear(&self, a: Vec2, b: Vec2) -> bool {
        if let Some(r) = &self.room {
            return r.clear(a, b) && settlement::can_move(&self.data.world, a, b);
        }
        if !crate::horizon::allows(a, b) {
            return false;
        }
        let d = self.data;
        if !settlement::can_move(&d.world, a, b) {
            return false;
        }
        if d.rules.creative() {
            return true;
        }
        let n = (b.distance(a) / 9.).ceil().max(1.) as usize;
        let mut prev = a;
        for i in 1..=n {
            let p = a.lerp(b, i as f32 / n as f32);
            if (!self.raft && !shore::land(&d.world, p, d.time))
                || (d.water.fresh(p, d.time) && !d.water.fresh(prev, d.time))
            {
                return false;
            }
            prev = p;
        }
        true
    }
}

pub(super) fn plan(d: &Island, goal: Vec2) -> Vec<Vec2> {
    let map = Map {
        data: d,
        room: ruins::at(&d.world, d.player),
        raft: items::count(&d.bag, 26) > 0,
    };
    let start = d.player;
    if map.clear(start, goal) {
        return vec![goal];
    }
    let point = |(x, y): (i32, i32)| start + vec2(x as f32, y as f32) * STEP;
    let distance = |k| (point(k).distance(goal) * 10.) as i32;
    let mut best = (0, 0);
    let mut open = BinaryHeap::from([Reverse((distance(best), 0, best))]);
    let mut paths = HashMap::from([(best, (0, best))]);
    let mut route = Vec::new();
    // 只扩展一次每个已定节点，地图边缘、海面与封闭房间都可停到最近的可达点。
    for _ in 0..BUDGET {
        let Some(Reverse((_, cost, k))) = open.pop() else {
            break;
        };
        if paths[&k].0 != cost {
            continue;
        }
        if distance(k) < distance(best) {
            best = k;
        }
        let here = point(k);
        if here.distance(goal) <= STEP * 1.5 && map.clear(here, goal) {
            best = k;
            route.push(goal);
            break;
        }
        for (dx, dy) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let next = (k.0 + dx, k.1 + dy);
            let diagonal = dx != 0 && dy != 0;
            let score = cost + if diagonal { 226 } else { 160 };
            if paths.get(&next).is_some_and(|v| v.0 <= score) {
                continue;
            }
            let to = point(next);
            if !map.clear(here, to) {
                continue;
            }
            // 分轴碰撞先走水平再垂直。禁止沿对角跨过墙角。
            if diagonal
                && (!map.clear(here, vec2(to.x, here.y)) || !map.clear(here, vec2(here.x, to.y)))
            {
                continue;
            }
            open.push(Reverse((score + distance(next), score, next)));
            paths.insert(next, (score, k));
        }
    }
    // 合并同方向路段，减少在格点停顿的帧数。
    let mut heading = None;
    while best != (0, 0) {
        let prev = paths[&best].1;
        let dir = (best.0 - prev.0, best.1 - prev.1);
        if heading != Some(dir) {
            route.push(point(best));
        }
        heading = Some(dir);
        best = prev;
    }
    route
}
