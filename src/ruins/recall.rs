//! 已开的宝匣可借用本轮未消耗的泉水回到石门。独立按钮避免连续开匣误触。
use super::{Interior, slot};
use crate::{save::Island, ui::Ui};
use macroquad::prelude::*;

fn button(v: Vec2) -> Rect {
    Rect::new(v.x - 163., v.y - 151., 326., 36.)
}
impl Interior {
    // 绘制与房主结算共用判定；附近个人掉落不论背包能否装下均先保护。
    fn recall_state(&self, d: &Island) -> Option<Result<(), [&'static str; 2]>> {
        let v = self.vault();
        if v.distance(d.player) > 106. || !self.clear(d.player, v) {
            return None;
        }
        self.recall_site(d)
    }
    // 地图允许远程查看条件，不允许远程触发；实际交互仍先验证距离与通路。
    pub(super) fn recall_site(&self, d: &Island) -> Option<Result<(), [&'static str; 2]>> {
        if !self.opened(d) || self.spent(d) {
            return None;
        }
        let v = self.vault();
        if d.wild.guarding(self, v) {
            return Some(Err([
                "守卫靠近 · 暂不能回程",
                "Guard nearby · return blocked",
            ]));
        }
        if d.loot
            .iter()
            .any(|l| l.expires > d.time && l.p.distance(v) <= 110.)
        {
            return Some(Err([
                "先拾取匣旁掉落 · 再用泉水回程",
                "Collect nearby loot before returning",
            ]));
        }
        Some(Ok(()))
    }
    pub fn recall(&self, d: &mut Island, cursor: Vec2) -> Option<&'static str> {
        if !button(self.vault()).contains(cursor) {
            return None;
        }
        match self.recall_state(d)? {
            Err(msg) => Some(msg[d.en as usize]),
            Ok(()) => {
                d.springs |= 1 << slot(&self.isle);
                d.player = self.gate();
                Some(
                    [
                        "泉水已用 · 已回到地牢石门",
                        "Spring spent · back at the dungeon gate",
                    ][d.en as usize],
                )
            }
        }
    }
    pub(super) fn draw_recall(&self, d: &Island, p: Vec2, u: &Ui) {
        let Some(state) = self.recall_state(d) else {
            return;
        };
        let r = button(p);
        let ready = state.is_ok();
        let msg = match state {
            Ok(()) => u.gesture("右键回到石门 · 消耗本轮泉水", "RMB to gate · costs your spring", "长按回到石门 · 消耗本轮泉水", "Hold to return · costs your spring"),
            Err(msg) => msg[u.en as usize],
        };
        u.boxy(
            r,
            if ready && r.contains(u.cursor) {
                0x255967
            } else {
                0x132334
            },
        );
        u.text(
            msg,
            r.center(),
            16,
            if ready { 0x87ffdc } else { 0xffce93 },
            312.,
        );
    }
}

#[test]
fn return_requires_clear_vault_and_unused_personal_spring() {
    use crate::{loot, ruins, save::Hero};
    let mut d = Island::default();
    let gate = d
        .world
        .isles
        .iter()
        .find_map(|i| ruins::enter(&d.world, i.p, i.p))
        .unwrap();
    let r = ruins::at(&d.world, gate).unwrap();
    let v = r.vault();
    let click = button(v).center();
    d.player = v;
    assert!(r.recall(&mut d, click).is_none());
    d.others.push(Hero {
        player: v,
        ..Default::default()
    });
    r.unlock(&mut d, v).unwrap();
    r.recall(&mut d, click).unwrap();
    assert_eq!(d.player, v);
    assert!(!r.spent(&d));
    assert!(matches!(r.recall_site(&d), Some(Err(_))));
    while loot::pickup(&mut d).is_some() {}
    assert!(r.recall(&mut d, v).is_none());
    d.player = gate;
    assert_eq!(r.recall_site(&d), Some(Ok(())));
    assert!(r.recall(&mut d, click).is_none());
    d.player = v;
    r.recall(&mut d, click).unwrap();
    assert_eq!(d.player, gate);
    assert!(r.spent(&d));
    assert!(r.recall_site(&d).is_none());
    d.player = v;
    assert!(r.recall(&mut d, click).is_none());
    d.swap_hero(1);
    assert_eq!(d.player, v);
    assert!(!r.spent(&d));
    d.player = r.spring();
    d.stats.hp = 40.;
    r.drink(&mut d, r.spring()).unwrap();
    d.player = v;
    r.unlock(&mut d, v).unwrap();
    d.loot.clear();
    assert!(r.recall(&mut d, click).is_none());
}
