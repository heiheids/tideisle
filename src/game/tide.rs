//! 潮步只使用角色的剩余冷却，离线存档和联机换座均不依赖本地时钟。
use crate::food::Stats;
use macroquad::prelude::*;
pub const CD: f32 = 8.;
const ACTIVE: f32 = 1.2;
impl Stats {
    pub fn riding(&self) -> bool {
        self.tide > CD - ACTIVE
    }
    /// 只公开施法进度，非激活期不向队友发送私人冷却。
    pub fn tide_phase(&self) -> Option<f32> {
        self.riding().then_some((CD - self.tide) / ACTIVE)
    }
    // 在本帧怪物结算前开启，独立于普攻间隔，不重置瞄准或移动。
    pub(super) fn step_tide(&mut self, dt: f32, cast: bool) -> bool {
        self.tide = (self.tide - dt).max(0.);
        if cast && self.tide == 0. && self.hp > 0. {
            self.tide = CD;
            true
        } else {
            false
        }
    }
}
pub fn draw(phase: Option<f32>, p: Vec2) {
    let Some(t) = phase else { return };
    let c = Color::new(0.21, 0.94, 1., (1. - t) * 0.7 + 0.3);
    draw_ellipse_lines(p.x, p.y, 31., 11., 0., 3., c);
    for i in 0..14 {
        let a = t * 9. + i as f32 * std::f32::consts::TAU / 14.;
        let q = p + Vec2::from_angle(a) * vec2(35., 12.)
            - Vec2::Y * (((t * 2. + i as f32 / 14.) % 1.).powi(2) * 40.);
        draw_poly(q.x, q.y, 4, if i % 2 == 0 { 3. } else { 2. }, 0., c);
    }
}
#[test]
fn independent_tide_clocks() {
    let mut a = Stats::default();
    let mut b = a;
    assert!(a.step_tide(0., true));
    assert_eq!(a.speed(), 1.35);
    assert_eq!(a.defense(), 1.5);
    assert!(!a.step_tide(ACTIVE, true));
    assert!(!a.riding());
    assert_eq!(a.defense(), 1.);
    assert!(b.step_tide(0., true));
    assert!(a.step_tide(CD - ACTIVE, true));
    assert_eq!(b.tide, CD);
    let old: Stats = serde_json::from_str("{}").unwrap();
    assert_eq!(old.tide, 0.);
}
