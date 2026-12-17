//! 会话消息随快照重复传输，客户端按序号只显示一次。私人系统提示不参与广播。
use crate::{
    chat::{Chat, clean},
    save::Island,
};
use macroquad::prelude::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Feed {
    serial: u64,
    lines: VecDeque<(u64, Option<String>, String)>,
}
impl Feed {
    #[cfg(test)]
    pub fn players(&self) -> Vec<(&str, &str)> {
        self.lines
            .iter()
            .filter_map(|(_, n, t)| Some((n.as_deref()?, t.as_str())))
            .collect()
    }
    pub fn push(&mut self, name: Option<&str>, text: &str) {
        if text.trim().is_empty() {
            return;
        }
        self.serial += 1;
        self.lines
            .push_back((self.serial, name.map(clean), text.to_owned()));
        if self.lines.len() > 48 {
            self.lines.pop_front();
        }
    }
    pub fn show(&self, seen: &mut u64, chat: &mut Chat) {
        if self.serial < *seen {
            *seen = 0;
        }
        for (n, author, text) in &self.lines {
            if *n <= *seen {
                continue;
            }
            if let Some(name) = author {
                chat.player(name, text)
            } else {
                chat.system(text)
            }
            *seen = *n;
        }
    }
}

/// 访客按世界坐标发送一次增删改，不以可能滞后的列表下标覆盖房主存档。
#[derive(Serialize, Deserialize, Clone)]
pub(crate) enum Pin {
    Add(Vec2),
    Remove(Vec2),
    Place(Vec2, crate::maps::Label),
    Rename(Vec2, String),
}
impl Pin {
    pub fn apply(self, d: &mut Island) {
        use crate::maps::Label;
        match self {
            Self::Add(p) => Self::Place(p, Label::default()).apply(d),
            Self::Place(p, label)
                if p.is_finite()
                    && p.abs().max_element() <= crate::world::LIMIT
                    && d.marks.len() < crate::maps::MAX_PINS
                    && !d.marks.contains(&p)
                    && label.valid() =>
            {
                d.pin_labels.resize(d.marks.len(), Label::default());
                d.marks.push(p);
                d.pin_labels.push(label);
            }
            Self::Remove(p) => {
                if let Some(i) = d.marks.iter().position(|&q| q == p) {
                    d.marks.remove(i);
                    if i < d.pin_labels.len() {
                        d.pin_labels.remove(i);
                    }
                }
            }
            Self::Rename(p, name) => {
                if let Some(i) = d.marks.iter().position(|&q| q == p) {
                    d.pin_labels.resize(d.marks.len(), Label::default());
                    d.pin_labels[i].rename(&name);
                }
            }
            _ => (),
        }
    }
}
