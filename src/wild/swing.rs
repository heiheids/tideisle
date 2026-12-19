//! 一次出手只同步一次。房主即时结算，客户端插值拖尾；空击不伪造伤害或击退。
use super::*;

const LIFT: Vec2 = Vec2::new(0., 22.);
mod fx;
#[cfg(test)]
mod tests;
#[derive(Clone, Serialize, Deserialize)]
pub struct Swing {
    pub t: f32,
    pub seat: usize,
    pub from: Vec2,
    pub dir: Vec2,
    pub style: usize,
    pub heavy: bool,
    #[serde(default)]
    pub impact: Option<Vec2>,
    pub length: f32,
    #[serde(default)]
    pub lengths: Vec<f32>,
    #[serde(default)]
    pub weapon: usize,
    #[serde(default)]
    pub elements: [u8; 3],
    #[serde(default)]
    pub procs: [u8; 6],
}

// 仅地表用矩形求交；和人物碰撞共享门状态。无需沿整张地图逐点遍历所有建筑。
fn interval(center: Vec2, radius: f32, dir: Vec2) -> Option<(f32, f32)> {
    let (mut near, mut far) = (0f32, f32::INFINITY);
    for (c, v) in [(center.x, dir.x), (center.y, dir.y)] {
        if v.abs() < 1e-7 {
            if c.abs() >= radius {
                return None;
            }
        } else {
            let (a, b) = ((c - radius) / v, (c + radius) / v);
            near = near.max(a.min(b));
            far = far.min(a.max(b));
        }
    }
    (near <= far).then_some((near, far))
}
fn boundary(d: &Island, room: Option<&ruins::Interior>, dir: Vec2) -> f32 {
    if let Some(r) = room {
        // 地牢布局有界；沿用遗迹的通行采样间距，不跨越隔壁房间。
        let mut travel = 0.;
        while r.fits(d.player + dir * (travel + 8.)) {
            travel += 8.;
        }
        return travel;
    }
    let edge = interval(-d.player, crate::horizon::PASSAGE, dir).map_or(0., |(_, far)| far);
    d.world
        .built
        .iter()
        .filter(|s| settlement::solid(s))
        .filter_map(|s| interval(s.p - d.player, settlement::WALL_RADIUS, dir))
        .fold(edge, |end, (near, _)| end.min(near))
}

impl Swing {
    pub(super) fn draw(&self, o: Vec2, now: f32) {
        fx::draw(self, o, now)
    }

    /// 预先截断扇射的每条轨迹；广播实际长度，客户端不再依赖下一帧的目标位置。
    pub(super) fn aim(
        d: &Island,
        p: Vec2,
        weapon: usize,
        heavy: bool,
        room: Option<&ruins::Interior>,
        load: &gear::Loadout,
    ) -> (Self, Vec<usize>) {
        let mut skill = crate::skills::attack(weapon, heavy);
        // 大地牢的密集敌群允许贯穿；仍逐个检查原招式范围、射线与墙体。
        if gear::weapon(weapon) && room.is_some_and(|r| r.plan.theme.is_some()) {
            skill = skill.in_raid();
        }
        let from = d.player;
        let dir = (p - from + LIFT).try_normalize().unwrap_or(Vec2::X);
        let style = crate::combat::style(weapon);
        let mut elements = load.elements();
        let mut procs = load.procs();
        skill.imbue(&mut elements, &mut procs);
        if gear::axe(weapon) {
            elements = Default::default();
            procs = Default::default();
        }
        let mut s = Self {
            impact: None,
            t: d.time,
            seat: d.seat,
            from,
            dir,
            style,
            heavy,
            length: skill.reach,
            lengths: vec![],
            weapon,
            elements,
            procs,
        };
        let mut indices = vec![];
        let local = || {
            d.wild
                .animals
                .iter()
                .enumerate()
                .filter(|(_, a)| region(a.p) == region(from))
        };
        if style != 3 {
            // 脚下为逻辑圆心。优先选中鼠标点到的实体，其次按距离；范围外不会自动追击。
            let mut candidates: Vec<_> = local()
                .filter_map(|(i, a)| {
                    let delta = a.p - from;
                    let pointed = (a.p - p - Vec2::Y * a.size() * 0.34).length() < a.size() * 0.55;
                    let valid = if style == 4 {
                        pointed && delta.length() <= 105.
                    } else {
                        skill.hit(dir, delta)
                    };
                    (valid
                        && room.map_or_else(
                            || settlement::clear_path(&d.world, from, a.p),
                            |r| r.clear(from, a.p),
                        ))
                    .then_some((i, !pointed, delta.length_squared()))
                })
                .collect();
            candidates.sort_by(|a, b| a.1.cmp(&b.1).then(a.2.total_cmp(&b.2)));
            for (i, _, _) in candidates {
                if !indices.is_empty() && !hostile(d.wild.animals[i].kind) {
                    continue;
                }
                indices.push(i);
                if indices.len() >= skill.targets || style == 4 {
                    break;
                }
            }
        } else {
            for n in 0..skill.rays {
                let ray = skill.ray(dir, n);
                let mut end = boundary(d, room, ray);
                let mut contacts: Vec<_> = local()
                    .filter_map(|(i, a)| {
                        let v = a.p - Vec2::Y * (a.size() * 0.34) - from + LIFT;
                        let radius = a.size() * 0.55 + skill.width;
                        let along = v.dot(ray);
                        let chord = radius * radius - v.perp_dot(ray).powi(2);
                        (along >= 0. && along <= end && chord >= 0.)
                            .then(|| (i, (along - chord.sqrt()).max(0.), along))
                    })
                    .collect();
                contacts.sort_by(|a, b| a.1.total_cmp(&b.1));
                for (k, (i, _, along)) in contacts.into_iter().take(skill.targets).enumerate() {
                    if !indices.contains(&i) {
                        indices.push(i);
                    }
                    if k + 1 == skill.targets {
                        end = along;
                    }
                }
                s.lengths.push(end);
            }
            s.length = s.lengths[skill.rays / 2];
            indices.sort_by(|&a, &b| {
                let dist = |i: usize| d.wild.animals[i].p.distance_squared(from);
                dist(a).total_cmp(&dist(b))
            });
        }
        (s, indices)
    }
}
