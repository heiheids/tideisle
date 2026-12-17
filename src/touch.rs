//! 有序触摸事件 → 与键鼠、联机共用的 Controls。按下时捕获触点，滑过其他键不串键。
//! 左键需要等到轻点/拖动判定之后才发出；否则长按会先砍树、吃药或选中背包物品。
use crate::{
    input::{Controls, View},
    inventory::Mode,
    ui::Ui,
};
use macroquad::prelude::*;
use std::collections::VecDeque;
mod gesture;
mod layout;
use gesture::{Gesture, Output};
use layout::Key;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Play { fishing: bool },
    Bag(Mode),
    Map,
    Menu,
}

#[derive(Clone, Copy)]
struct Finger {
    id: u64,
    start: Vec2,
    pos: Vec2,
    key: Key,
}

#[derive(Default)]
pub struct Pad {
    screen: Option<Screen>,
    size: Vec2,
    keys: Vec<Finger>,
    gesture: Option<Gesture>,
    // Controls 每帧只有一个指针。低帧率下拖拽可能在一帧内完成，需依次交付起点和落点。
    pending: VecDeque<Output>,
    cursor: Option<Vec2>,
    aim: Vec2,
    more: bool,
    place: bool,
    boost: bool,
    sample: bool,
    now: f64,
}

impl Pad {
    pub fn update(
        &mut self,
        c: &mut Controls,
        screen: Screen,
        view: &View,
        events: &[Touch],
        now: f64,
    ) {
        c.viewport = view.size;
        self.frame(
            c,
            screen,
            events.iter().map(|t| Touch {
                position: view.project(t.position),
                ..*t
            }),
            now,
        );
    }

    fn frame(
        &mut self,
        c: &mut Controls,
        screen: Screen,
        events: impl Iterator<Item = Touch>,
        now: f64,
    ) {
        if self.screen != Some(screen) || self.size != c.viewport {
            *self = Self {
                screen: Some(screen),
                size: c.viewport,
                ..Self::default()
            };
        }
        self.now = now;
        let b = c.visible();
        let mut attack = None;
        for t in events {
            let p = t.position;
            let id = t.id;
            let bad = !p.is_finite() || t.phase == TouchPhase::Cancelled;
            if let Some(i) = self.keys.iter().position(|f| f.id == id) {
                if !bad {
                    self.keys[i].pos = p;
                    let f = self.keys[i];
                    if ((f.key == Key::Attack && c.normal) || (f.key == Key::Heavy && c.heavy))
                        && t.phase == TouchPhase::Ended
                    {
                        attack = Some(f);
                    }
                }
                if bad || t.phase == TouchPhase::Ended {
                    self.keys.remove(i);
                }
                continue;
            }
            if t.phase == TouchPhase::Started && !bad && b.contains(p) {
                if self.gesture.as_ref().is_some_and(|g| g.owns(id)) {
                    continue;
                }
                if let Some(key) = self.hit(screen, b, p) {
                    if !self.down(key) {
                        self.keys.push(Finger {
                            id,
                            start: p,
                            pos: p,
                            key,
                        });
                        self.press(key, c);
                    }
                } else if let Some(g) = &mut self.gesture {
                    g.join(screen, id, p, &mut self.pending);
                } else {
                    self.gesture = Some(Gesture::new(screen, id, p, now, self.place, self.sample));
                }
            } else if let Some(g) = &mut self.gesture
                && g.event(&t, bad, now, &mut self.pending)
            {
                self.gesture = None;
            }
        }
        if let Some(g) = &mut self.gesture {
            g.tick(now, &mut self.pending);
        }
        // 摇杆与攻击/拾取独立，手指抬起后的下一帧即停止，不依赖 Stationary 事件。
        for &f in &self.keys {
            match f.key {
                Key::Stick => {
                    let delta = f.pos - layout::stick(b);
                    c.axis = if delta.length() > 12. {
                        delta.normalize_or_zero()
                    } else {
                        Vec2::ZERO
                    };
                }
                Key::Gather => c.sweep = true,
                Key::Reel => c.held = true,
                Key::Attack | Key::Heavy => {
                    c.normal |= f.key == Key::Attack;
                    c.heavy |= f.key == Key::Heavy;
                    attack = Some(f);
                }
                _ => (),
            }
        }
        if let Some(out) = self.pending.pop_front() {
            out.apply(c);
            self.cursor = Some(c.pointer);
            if c.middle_pressed && screen != Screen::Map {
                self.sample = false;
            }
        } else if let Some(g) = &self.gesture {
            g.current().apply(c);
            self.cursor = Some(c.pointer);
        } else if let Some(p) = self.cursor {
            c.pointer = p;
        }
        if let Some(f) = attack
            && !c.pressed
            && !c.right
            && !c.middle_pressed
        {
            let delta = f.pos - f.start;
            if delta.length() > 12. {
                self.aim = delta.normalize_or_zero();
            } else if c.axis != Vec2::ZERO {
                self.aim = c.axis.normalize_or_zero();
            } else if self.aim == Vec2::ZERO {
                self.aim = Vec2::X;
            }
            c.pointer = vec2(640., 375.) + self.aim * 180.;
            self.cursor = Some(c.pointer);
        }
        c.shift |= self.boost;
        c.alt |= self.place;
    }

    fn down(&self, key: Key) -> bool {
        self.keys.iter().any(|f| f.key == key)
    }

    fn press(&mut self, key: Key, c: &mut Controls) {
        match key {
            Key::Stick => (),
            Key::Gather => c.action = true,
            Key::Eat => c.eat = true,
            Key::Attack => c.normal = true,
            Key::Heavy => c.heavy = true,
            Key::Tide => c.tide = true,
            Key::Pulse => c.pulse = true,
            Key::Guide => c.journal = true,
            Key::Map => c.map = true,
            Key::Help => c.help = true,
            Key::Save => c.save = true,
            Key::More => self.more = !self.more,
            Key::Place => {
                self.place = !self.place;
                self.sample = false;
            }
            Key::Boost => self.boost = !self.boost,
            Key::Sample => {
                self.sample = !self.sample;
                self.place = false;
            }
            Key::Reel => c.held = true,
            Key::Back => c.back = true,
        }
    }
}
