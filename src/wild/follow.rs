//! 出手后的收招，不预演命中。方向取突进之前的目标向量；快照里只保留短暂的动作状态。
use super::Beast;
use crate::moves::Action::{self, *};
use macroquad::prelude::*;
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(super) struct Follow(
    f32,
    Action,
    Vec2,
    #[serde(default, skip_serializing_if = "Option::is_none")] Option<Vec2>,
);
impl Follow {
    pub(super) fn new(now: f32, action: Action, delta: Vec2) -> Self {
        Self(now, action, delta.try_normalize().unwrap_or(Vec2::X), None)
    }
    /// 锁定结算点而非当前目标；闪避后仍在原地播放落空动画。
    pub(super) fn released(now: f32, action: Action, delta: Vec2, point: Vec2) -> Self {
        let mut f = Self::new(now, action, delta);
        f.3 = Some(point);
        f
    }
    pub(super) fn burst(self, now: f32) -> Option<(Vec2, f32)> {
        Some((self.3?, self.age(now)? / 0.24))
    }
    pub(super) fn valid(self) -> bool {
        self.0.is_finite() && self.2.length_squared() <= 1.001 && self.3.is_none_or(Vec2::is_finite)
    }
    pub(super) fn age(self, now: f32) -> Option<f32> {
        let dt = now - self.0;
        (0.0..0.24).contains(&dt).then_some(dt)
    }
    fn offset(self, dt: f32) -> Vec2 {
        let t = dt / 0.24;
        let push = (1. - t).powi(2);
        let arc = (std::f32::consts::PI * t).sin();
        let d = self.2;
        match self.1 {
            Bite => d * (8. * push - 2. * arc),
            Rush => d * 10. * push,
            Rend => d * 6. * push + d.perp() * 5. * arc,
            Leap => Vec2::Y * (5. * push - 3. * arc) + d * 4. * push,
            Quake => vec2((t * 22.).sin() * 2., 7.) * push,
            Drain => -d * 4. * arc - Vec2::Y * 3. * arc,
            Frost => -Vec2::Y * 6. * push,
            Scorch => d * 4. * push - Vec2::Y * 4. * arc,
            Venom => -d * 5. * push + Vec2::Y * 3. * arc,
            Spit => -d * 8. * push,
        }
    }
}
impl Beast {
    /// 蓄力优先，受创与出手不能在同一帧叠加位移。
    pub(super) fn motion(&self, now: f32) -> Vec2 {
        if self.windup.is_some() {
            return Vec2::ZERO;
        }
        if let Some(r) = self.recoil.filter(|r| r.age(now).is_some()) {
            return r.pose(now);
        }
        self.follow
            .and_then(|f| f.age(now).map(|dt| f.offset(dt)))
            .unwrap_or_default()
    }
}
#[test]
fn follow_returns_and_roundtrips() {
    for a in [
        Bite, Rush, Rend, Leap, Quake, Drain, Frost, Scorch, Venom, Spit,
    ] {
        for dir in [Vec2::ZERO, Vec2::X, -Vec2::Y, Vec2::ONE] {
            let f = Follow::new(0., a, dir);
            let g: Follow = serde_json::from_slice(&serde_json::to_vec(&f).unwrap()).unwrap();
            assert!(g.valid() && g.age(0.24).is_none());
            for i in 0..240 {
                let dt = i as f32 / 1000.;
                assert!(g.offset(dt).length() <= 10.01);
                assert_eq!(g.offset(dt), f.offset(dt));
            }
            assert!(g.offset(0.24).length() < 0.001);
        }
    }
}
