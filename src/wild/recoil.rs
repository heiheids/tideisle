//! 受击姿态绑定到怪物实例，不按距离猜测目标；多人同时命中只保留一次反馈。
use crate::combat::Hit;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
const LIFE: f32 = 0.24;
#[derive(Clone, Copy, Serialize, Deserialize)]
pub(super) struct Recoil {
    at: f32,
    push: Vec2,
    broken: bool,
}
impl Recoil {
    pub(super) fn valid(self) -> bool {
        self.at.is_finite() && self.push.length_squared() <= 121.
    }
    pub(super) fn age(self, now: f32) -> Option<f32> {
        let dt = now - self.at;
        (0.0..LIFE).contains(&dt).then_some(dt)
    }
    pub(super) fn pose(self, now: f32) -> Vec2 {
        let Some(dt) = self.age(now) else {
            return Vec2::ZERO;
        };
        let t = dt / LIFE;
        // 前四分之一快速后仰，随后轻微过冲并归位。帧率不改变位移上限。
        let k = if t < 0.25 {
            1. - (1. - t * 4.).powi(2)
        } else {
            let x = (t - 0.25) / 0.75;
            (1. - x) * (x * 3.8).cos()
        };
        self.push * k
    }
    pub(super) fn record(slot: &mut Option<Self>, h: &Hit) {
        let dir = (h.at - h.from).try_normalize().unwrap_or(Vec2::X);
        let (power, lift) = if h.interrupt {
            (8., 2.5)
        } else if h.arc {
            (2., 2.)
        } else {
            match h.style {
                0 => (5., 1.),
                1 => (7., 0.),
                2 => (4., 4.),
                3 => (4., 0.),
                _ => (3., 0.),
            }
        };
        let push = dir * power - Vec2::Y * lift;
        // 打断反馈不被同帧溅射或紧随的弱命中截掉。
        if slot.is_some_and(|old| {
            old.age(h.t).is_some_and(|dt| {
                (old.broken && !h.interrupt && dt < 0.12)
                    || (dt == 0.
                        && old.broken == h.interrupt
                        && old.push.length_squared() >= push.length_squared())
            })
        }) {
            return;
        }
        *slot = Some(Self {
            at: h.t,
            push,
            broken: h.interrupt,
        });
    }
}
#[test]
fn overlapping_hits_do_not_stack_or_hide_break() {
    let mut slot = None;
    let mut hit = Hit {
        at: Vec2::X,
        from: Vec2::ZERO,
        t: 0.,
        style: 1,
        damage: 10.,
        elements: [0; 3],
        arc: false,
        interrupt: false,
    };
    Recoil::record(&mut slot, &hit);
    assert_eq!(slot.unwrap().pose(0.06), Vec2::X * 7.);
    hit.interrupt = true;
    Recoil::record(&mut slot, &hit);
    hit.interrupt = false;
    hit.t = 0.05;
    for _ in 0..8 {
        Recoil::record(&mut slot, &hit);
    }
    let r: Recoil = serde_json::from_slice(&serde_json::to_vec(&slot).unwrap()).unwrap();
    assert!(r.valid() && r.broken);
    assert_eq!(r.pose(0.06), vec2(8., -2.5));
    for step in -1..=250 {
        assert!(r.pose(step as f32 * 0.001).length() <= 10.5);
    }
    assert_eq!(r.pose(LIFE), Vec2::ZERO);
}
