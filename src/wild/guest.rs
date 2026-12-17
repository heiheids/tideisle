//! 大地牢可同时保留三轮近三千只怪。只复制访客所在房间，保留整间的首领和预警。
use super::*;

impl Wild {
    // 只交换实体数组；没有异地怪潮时不分配，不改变房主的索引和顺序。
    pub(crate) fn limit_raids(&mut self, player: Vec2) -> impl FnOnce(&mut Self) + use<> {
        let room = region(player);
        let visible = |a: &Beast| a.kind < 13 || region(a.p) == room;
        let original = if self.animals.iter().all(visible) {
            None
        } else {
            let local = self
                .animals
                .iter()
                .filter(|a| visible(a))
                .cloned()
                .collect();
            Some(std::mem::replace(&mut self.animals, local))
        };
        move |wild| {
            if let Some(full) = original {
                wild.animals = full;
            }
        }
    }
}
