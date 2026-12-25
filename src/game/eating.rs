//! 场景交互优先，指向角色才开始进食。点地和拖动交回行走系统。
use super::{Controls, Cue, Game, food};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(crate) struct Bite {
    slot: usize,
    id: usize,
    elapsed: f32,
    duration: f32,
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
            self.warn("请选中食物或装有水的水壶", "Select food or a filled canteen");
        }
    }

    pub(super) fn hold_to_eat(&mut self, c: &Controls, dt: f32) -> bool {
        // 提示不能占用右键，否则手持食物时连普通行走和拖动跟随都会失效。
        let offset = c.pointer - (self.origin() + self.data.player);
        let on_player = offset.x.abs() <= 24. && (-60.0..=6.0).contains(&offset.y);
        if c.right && !self.right_used && !on_player {
            if self.hand().and_then(food::eat_seconds).is_some()
                && (self.data.stats.hunger < 30. || self.data.stats.thirst < 30.)
            {
                if self.meal_miss.is_some_and(|t| self.data.time - t <= 1.5) {
                    let touch = crate::ui::touch_hints();
                    if self.hand() == Some(crate::items::CANTEEN) {
                        let hint = if self.data.bag[56 + self.data.selected].drinks() == 0 {
                            crate::water::refill_hint(self.data.en, touch)
                        } else {
                            crate::water::drink_hint(self.data.en, touch)
                        };
                        self.say(hint, Cue::Fail);
                    } else if touch {
                        self.warn("选中食物，点「进食」食用", "Select food and tap Eat");
                    } else {
                        self.warn("对准角色按住右键进食", "Hold RMB on your character to eat");
                    }
                    self.meal_miss = None;
                } else {
                    self.meal_miss = Some(self.data.time);
                }
            } else {
                self.meal_miss = None;
            }
            return false;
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
            && on_player
            && let Some(duration) = food::eat_seconds(id)
        {
            self.stop();
            self.right_used = true;
            self.meal_miss = None;
            if id == crate::items::CANTEEN && self.data.bag[56 + slot].drinks() == 0 {
                self.say(crate::water::refill_hint(self.data.en, crate::ui::touch_hints()), Cue::Fail);
                return true;
            }
            if self.data.time < self.data.stats.meal_until {
                self.warn("进食冷却中", "Wait before eating again");
                return true;
            }
            self.eating = Some(Bite {
                slot,
                id,
                elapsed: 0.,
                duration,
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
        for _ in 0..8 {
            g.update(&Controls::default(), 0.05);
        }
        assert!(g.data.player.x > start.x + 10.);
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

#[test]
fn hungry_click_and_drag_move_with_food_or_canteen_without_consuming() {
    use macroquad::prelude::*;
    for (id, uses) in [
        (75, 0),
        (crate::items::CANTEEN, 0),
        (crate::items::CANTEEN, 5),
    ] {
        let mut g = Game::default();
        g.data.world.nodes.clear();
        g.data.world.orchard.clear();
        g.data.wild = crate::wild::Wild::quiet();
        g.data.stats.hunger = 20.;
        g.data.stats.thirst = 20.;
        g.data.bag[56] = crate::items::Stack {
            id,
            n: 1,
            reforges: uses,
            ..Default::default()
        };
        let item = g.data.bag[56];
        let start = g.data.player;
        let mut c = Controls {
            right: true,
            right_held: true,
            pointer: vec2(795., 375.),
            ..Default::default()
        };
        g.update(&c, 0.05);
        g.update(&Controls::default(), 0.05);
        let x = g.data.player.x;
        assert!(x > start.x);
        g.update(&c, 0.05);
        assert!(g.data.player.x > x);
        let touch = crate::ui::touch_hints();
        let expected = match (id, uses) {
            (crate::items::CANTEEN, 5) => crate::water::refill_hint(false, touch),
            (crate::items::CANTEEN, _) => crate::water::drink_hint(false, touch),
            _ if touch => "「进食」",
            _ => "对准角色按住右键",
        };
        assert!(g.message.contains(expected));
        c.right = false;
        c.pointer = vec2(640., 502.);
        for _ in 0..7 {
            g.update(&c, 0.05);
        }
        assert!(g.data.player.y > start.y + 10.);
        assert_eq!(g.data.bag[56], item);
        assert!(g.meal_progress().is_none());
        if uses == 5 {
            c.right = true;
            c.pointer = vec2(640., 350.);
            g.update(&c, 0.05);
            assert!(g.meal_progress().is_none() && g.message.contains("淡水"));
        }
    }
}
