//! 右键长按进食。按下时先让场景交互命中；只有空白处的手势才会走到这里。
use super::{Controls, Cue, Game, food};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(crate) struct Bite {
    slot: usize,
    id: usize,
    elapsed: f32,
    duration: f32,
    #[serde(skip)]
    point: macroquad::prelude::Vec2,
}
impl Game {
    pub(crate) fn meal_progress(&self) -> Option<f32> {
        self.eating
            .as_ref()
            .map(|b| (b.elapsed / b.duration).clamp(0., 1.))
    }

    pub(super) fn eat_slot(&mut self, slot: usize) {
        let before = self.data.bag[slot];
        if let Some(msg) = food::eat(&mut self.data, slot) {
            let consumed = self.data.bag[slot] != before;
            self.say(msg, if consumed { Cue::Eat } else { Cue::Fail });
        } else {
            self.warn("请选中可以食用的食物", "Select edible food");
        }
    }

    pub(super) fn hold_to_eat(&mut self, c: &Controls, dt: f32) -> bool {
        // 食物和水只能在鼠标指向角色时右键使用，避免误点地面后自动走过去。
        let character_point = self.origin() + self.data.player;
        let hand_food = self
            .hand()
            .is_some_and(|id| food::eat_seconds(id).is_some());
        if c.right && !self.right_used && hand_food && c.pointer.distance(character_point) > 48. {
            self.right_used = true;
            if self.data.stats.hunger < 30. || self.data.stats.thirst < 30. {
                self.warn(
                    "请把鼠标放到角色身上，再右键使用食物或饮水",
                    "Place the cursor on the character, then right-click to eat or drink",
                );
            }
            return true;
        }
        // 短按表示走过去；跨过长按阈值后，提前松手只取消进食。
        if !c.right_held
            && let Some(bite) = self.eating.take()
            && bite.elapsed <= 0.24
            && c.axis == macroquad::prelude::Vec2::ZERO
            && !c.back
            && !c.pressed
            && self.data.selected == bite.slot
            && self.hand() == Some(bite.id)
        {
            self.walk_to(bite.point);
        }
        if !c.right_held
            || c.pressed
            || c.held
            || c.normal
            || c.heavy
            || c.back
            || c.tide
            || c.pulse
            || c.axis != macroquad::prelude::Vec2::ZERO
            || c.action
            || c.sweep
            || self.mode.is_some()
        {
            self.eating = None;
            return false;
        }
        let slot = self.data.selected;
        let hand = self.hand();
        if c.right
            && !self.right_used
            && let Some(id) = hand
            && let Some(duration) = food::eat_seconds(id)
        {
            self.stop();
            self.right_used = true;
            if self.data.time < self.data.stats.meal_until {
                self.walk_to(c.pointer - self.origin());
                return true;
            }
            self.eating = Some(Bite {
                slot,
                id,
                elapsed: 0.,
                duration,
                point: c.pointer - self.origin(),
            });
        }
        let Some(bite) = &mut self.eating else {
            return false;
        };
        // 中途换槽（即使两格是同一种食物）也不可沿用之前的进度。
        if slot != bite.slot || hand != Some(bite.id) {
            self.eating = None;
            return false;
        }
        bite.elapsed += dt;
        if bite.elapsed + 0.00001 >= bite.duration {
            self.eating = None;
            self.eat_slot(56 + slot);
            // right_used 保留到松手，避免吃完后连吃下一份或突然往光标移动。
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Stack;
    use macroquad::prelude::*;
    #[test]
    fn right_click_food_requires_cursor_on_character() {
        let mut g = Game::default();
        g.data.world.nodes.clear();
        g.data.world.orchard.clear();
        g.data.wild = crate::wild::Wild::quiet();
        g.data.bag[56] = Stack {
            id: 75,
            n: 2,
            ..Default::default()
        };
        let start = g.data.player;
        g.update(
            &Controls {
                right: true,
                right_held: true,
                pointer: g.origin() + start + Vec2::X * 155.,
                ..Default::default()
            },
            0.05,
        );
        assert!(g.meal_progress().is_none());
        assert_eq!(g.data.player, start);
        assert_eq!(g.data.bag[56].n, 2);
    }

    #[test]
    fn last_serving_keeps_animation_and_blocks_other_slot() {
        let mut g = Game::default();
        g.data.stats.hunger = 0.;
        g.data.bag[56..58].fill(Stack {
            id: 75,
            n: 1,
            ..Default::default()
        });
        g.eat_slot(56);
        assert!(matches!(g.cue, Some(Cue::Eat)));
        assert_eq!(g.data.bag[56].n, 0);
        assert_eq!(g.data.stats.last_meal, 75);
        g.eat_slot(57);
        assert!(!matches!(g.cue, Some(Cue::Eat)));
        assert_eq!(g.data.bag[57].n, 1);
    }

    #[test]
    fn one_serving_per_press_cancel_and_no_follow() {
        for follow in [true, false] {
            let mut g = Game::default();
            g.data.world.nodes.clear();
            g.data.wild = crate::wild::Wild::quiet();
            g.data.settings.follow = follow;
            g.data.stats.hunger = 30.;
            g.data.selected = 0;
            g.data.bag[56..58].fill(Stack {
                id: 75,
                n: 3,
                ..Default::default()
            });
            let start = g.data.player;
            let down = Controls {
                right: true,
                right_held: true,
                no_follow: !follow,
                pointer: vec2(640., 375.),
                ..Default::default()
            };
            let held = Controls {
                right: false,
                pointer: vec2(820., 375.),
                ..down
            };
            g.update(&down, 0.05);
            assert!(g.meal_progress().is_some());
            g.update(&Controls::default(), 0.05);
            assert!(g.meal_progress().is_none());
            g.update(&down, 0.05);
            g.update(
                &Controls {
                    hot: Some(1),
                    ..held
                },
                0.05,
            );
            for _ in 0..40 {
                g.update(&held, 0.05);
            }
            assert_eq!(g.data.bag[56].n, 3);
            assert_eq!(g.data.bag[57].n, 3);
            g.update(&down, 0.05);
            for _ in 0..80 {
                g.update(&held, 0.05);
            }
            assert_eq!(g.data.bag[57].n, 2);
            assert!(g.data.stats.hunger > 30.);
            assert_eq!(g.data.player, start);
            assert!(g.meal_progress().is_none());
        }
    }
}
