//! 震潮：即时范围判定。波纹留在施法点，移动时不携带伤害区，也不重置普攻。
use super::*;
mod crest;
pub fn floor(d: &Island, o: Vec2) {
    for wave in &d.wild.pulses {
        let p = wave.at + o;
        if crate::viewport::expanded(Rect::new(-180., -180., 1640., 1080.)).contains(p)
            && region(wave.at) == region(d.player)
        {
            wave.draw(o, d.time);
        }
    }
}
pub const CD: f32 = 5.;
const LIFE: f32 = 0.36;
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Wave {
    at: Vec2,
    start: f32,
    e: [u8; 3],
}
impl Wave {
    fn radius(&self) -> f32 {
        108. + 5. * self.e[2] as f32
    }
    pub(super) fn alive(&self, now: f32) -> bool {
        (0.0..LIFE).contains(&(now - self.start))
    }
    pub(super) fn draw(&self, o: Vec2, now: f32) {
        if !self.alive(now) {
            return;
        }
        let p = self.at + o;
        let t = (now - self.start) / LIFE;
        let fade = 1. - t;
        let r = self.radius() * (1. - 0.85 * fade.powi(4));
        crest::paint(p, r, t, self.e);
    }
}
pub fn cast(d: &mut Island) -> Option<String> {
    if d.stats.pulse > 0. || d.stats.hp <= 0. {
        return None;
    }
    let at = d.player;
    let room = ruins::at(&d.world, at);
    if room.as_ref().map_or_else(
        || !crate::shore::footing(d.rules, &d.world, at, d.time),
        |r| r.gate().distance(at) <= 120.,
    ) {
        return None;
    }
    let load = gear::Loadout::current(d);
    let (damage, _, period) = load.strike(d);
    let e = load.elements();
    let wave = Wave {
        at,
        start: d.time,
        e,
    };
    let clear = |a, b| {
        room.as_ref()
            .map_or_else(|| settlement::clear_path(&d.world, a, b), |r| r.clear(a, b))
    };
    let mut targets: Targets = d
        .wild
        .animals
        .iter()
        .enumerate()
        .filter(|(_, a)| hostile(a.kind) && a.p.distance(at) <= wave.radius() && clear(at, a.p))
        .map(|(j, _)| (j, 1., at, false))
        .collect();
    // 从最外侧的直击目标向圈外传导；空放不索敌，群怪也不会按命中数倍增跳数。
    if e[0] > 0
        && let Some(origin) = targets
            .iter()
            .map(|t| d.wild.animals[t.0].p)
            .max_by(|a, b| a.distance_squared(at).total_cmp(&b.distance_squared(at)))
    {
        chain(&d.wild, &mut targets, origin, e[0], clear);
    }
    d.stats.pulse = CD;
    d.wild.pulses.push(wave);
    // 按约半秒输出折算，避免慢速武器独占瞬发优势。无目标也消耗冷却。
    let style = crate::combat::style(d.bag[56 + d.selected].id);
    resolve(
        d,
        targets,
        None,
        style,
        damage * (0.5 / period).clamp(0.65, 1.6),
        e,
        [0; 6],
    )
}
