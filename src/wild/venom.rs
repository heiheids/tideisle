//! 毒牙镰：持续伤害按实际命中结算，不再次触发暴击、吸血或连锁。
use super::*;

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Venom {
    seat: usize,
    next: f32,
    left: u8,
    damage: f32,
}

/// 重复命中刷新三跳但保留下一跳时刻，避免连击反而永远不跳伤害。
pub(super) fn apply(b: &mut Beast, seat: usize, now: f32, hit: f32) {
    let next = b.venom.as_ref().map_or(now + 1., |v| v.next);
    b.venom = Some(Venom {
        seat,
        next,
        left: 3,
        damage: hit * 0.1,
    });
}

/// 由施毒者席位结算。逆序删除可安全复用普通击杀的 swap_remove 和个人掉落。
pub(super) fn tick(d: &mut Island) -> Option<String> {
    let mut msg = None;
    for j in (0..d.wild.animals.len()).rev() {
        let b = &mut d.wild.animals[j];
        let Some(v) = &mut b.venom else { continue };
        if v.seat != d.seat {
            // 施毒者已离线，过期后清除，不把击杀奖励转给别的玩家。
            if d.time > v.next + 3. {
                b.venom = None;
            }
            continue;
        }
        while v.left > 0 && d.time >= v.next && b.hp > 0. {
            b.hp -= v.damage;
            v.next += 1.;
            v.left -= 1;
        }
        if v.left == 0 {
            b.venom = None;
        }
        if b.hp <= 0. {
            msg = Some(defeated(d, j));
        }
    }
    msg
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refresh_preserves_tick_time_and_credit() {
        let mut d = Island::default();
        preview(&mut d);
        let b = &mut d.wild.animals[0];
        b.hp = 100.;
        apply(b, 1, 0., 40.);
        apply(b, 1, 0.6, 50.);
        d.time = 1.;
        d.seat = 0;
        tick(&mut d);
        assert_eq!(d.wild.animals[0].hp, 100.);
        d.seat = 1;
        tick(&mut d);
        assert_eq!(d.wild.animals[0].hp, 95.);
        d.time = 3.1;
        tick(&mut d);
        assert_eq!(d.wild.animals[0].hp, 85.);
        assert!(d.wild.animals[0].venom.is_none());
    }
}
