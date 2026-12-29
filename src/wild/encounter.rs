//! 同一遗迹的队员共享守卫。离场后保留十分钟，避免出门立即刷新或丢失拾取机会。
use super::{Beast, Wild};
use crate::ruins::{Interior, region};
use macroquad::prelude::*;

const RESET_AFTER: f32 = 600.;

impl Wild {
    /// 地图与石门只读访问记录；必须在重新进门时才实际重置。
    pub(crate) fn reset_remaining(&self, id: usize, now: f32) -> Option<u32> {
        self.visits.iter().find(|v| v.0 == id).map(|&(_, last)| {
            (RESET_AFTER - (now - last)).clamp(0., RESET_AFTER).ceil() as u32
        })
    }
}

/// 进门当帧就决定轮次，避免客户端先收到旧地图一帧。后续队员只更新同一条访问记录。
pub(crate) fn visit(d: &mut crate::save::Island) {
    let Some(id) = region(d.player) else { return };
    if let Some((_, last)) = d.wild.visits.iter_mut().find(|v| v.0 == id) {
        let reset = d.time - *last >= RESET_AFTER;
        *last = d.time;
        if !reset {
            return;
        }
        if !d
            .world
            .isles
            .get(id)
            .is_some_and(|i| crate::dungeon::site(&d.world.isles, i))
        {
            return;
        }
        crate::ruins::renew(d, id);
        d.wild.animals.retain(|a| region(a.p) != Some(id));
    } else {
        if crate::ruins::at(&d.world, d.player).is_none() {
            return;
        }
        d.wild.visits.push((id, d.time));
    }
    if let Some(room) = crate::ruins::at(&d.world, d.player) {
        d.wild.populate(&room, d.time, d.seat, d.challenge);
    }
}
impl Wild {
    /// 仅供 --season-preview：保留首领厅地形，替换为同族普通守卫，跳至第四招前。
    pub(crate) fn preview_guard(&mut self) {
        self.animals.retain(|a| a.rank == 2);
        let a = &mut self.animals[0];
        a.rank = 0;
        a.chief = None;
        a.level = 6;
        a.hp = a.max_hp();
        a.combo = 3;
    }
    /// 双侧夹击，故意背向玩家出生，检验起手转向与同落点预警。
    pub(crate) fn preview_pair(&mut self, center: Vec2, now: f32) {
        let base = self.animals[0].clone();
        self.animals = [5, 6]
            .map(|kind| {
                let mut a = base.clone();
                a.kind = kind;
                a.rank = 1;
                a.hp = a.max_hp();
                a.left = kind == 5;
                a.p = center + vec2(if kind == 5 { -105. } else { 105. }, -16.);
                a.next = now;
                a
            })
            .to_vec();
    }
    #[cfg(test)]
    pub(crate) fn pair_ready(&self) -> bool {
        self.animals.len() == 2
            && self
                .animals
                .iter()
                .all(|a| a.windup.is_some() && a.left == (a.kind == 6))
    }
    #[cfg(test)]
    pub(crate) fn guard_burst(&self, now: f32) -> bool {
        self.animals
            .iter()
            .any(|a| a.rank == 0 && a.follow.and_then(|f| f.burst(now)).is_some())
    }
    pub(super) fn populate(&mut self, room: &Interior, now: f32, seat: usize, challenge: bool) {
        let start = self.animals.len();
        for g in &room.plan.guards {
            let mut a = Beast {
                lead: None,
                challenge,
                chief: super::chief::Chief::in_room(g.rank, now, room.tier()),
                strain: None,
                kind: g.kind,
                p: room.offset + g.p,
                level: g.level,
                rank: g.rank,
                habitat: room.isle.biome,
                owner: seat,
                windup: None,
                recoil: None,
                follow: None,
                hp: 0.,
                next: now + 0.75,
                left: false,
                venom: None,
                chill: 0.,
                stun: 0.,
                combo: 0,
                stride: None,
                routine: None,
            };
            a.hp = a.max_hp();
            self.animals.push(a);
        }
        if room.plan.theme.is_some() {
            super::swarm::populate(&mut self.animals, room, start);
        } else {
            // 仅普通遗迹：每个非首领守卫附近再安排两名普通怪，不动原首领和宝匣。
            use crate::dungeon::{SIDE, TILE};
            let end = self.animals.len();
            let boss = self.animals[start..end]
                .iter()
                .find(|a| a.rank == 2)
                .unwrap()
                .p;
            let mut cells: Vec<_> = room
                .plan
                .floor
                .iter()
                .enumerate()
                .filter(|(_, floor)| **floor)
                .map(|(i, _)| {
                    room.offset + vec2((i % SIDE) as f32 + 0.5, (i / SIDE) as f32 + 0.5) * TILE
                })
                .filter(|&p| {
                    p.distance(room.gate()) > 200.
                        && p.distance(boss) > 220.
                        && self.animals[start..end]
                            .iter()
                            .all(|a| a.p.distance(p) >= 48.)
                })
                .collect();
            for i in start..end {
                if self.animals[i].rank == 2 {
                    continue;
                }
                for j in 0..2 {
                    let mut a = self.animals[i].clone();
                    let Some((k, _)) = cells
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, p)| p.distance_squared(a.p).to_bits())
                    else {
                        break;
                    };
                    a.p = cells.swap_remove(k);
                    a.rank = 0;
                    a.chief = None;
                    a.next += 0.12 * (j + 1) as f32;
                    a.hp = a.max_hp();
                    self.animals.push(a);
                }
            }
        }
    }
}

/// 不让已脱战的守卫走出房间；入口与远处房间在无人接近时保持休眠。
pub(super) fn awake(room: &Interior, a: Vec2, player: Vec2) -> bool {
    a.distance_squared(player) < 390. * 390.
        && player.distance_squared(room.gate()) > 120. * 120.
        && room.clear(a, player)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ruins,
        save::{Hero, Island},
        wild::{attack, tick},
    };
    fn expedition() -> (Island, Interior) {
        let mut d = Island::default();
        let w = &d.world;
        let gate = w
            .isles
            .iter()
            .find_map(|v| ruins::enter(w, v.p, v.p))
            .unwrap();
        d.player = gate;
        let r = ruins::at(w, gate).unwrap();
        tick(&mut d, 0.02);
        (d, r)
    }
    #[test]
    fn strafe_and_hold_keeps_moving_even_on_attack_frames() {
        let (mut d, _) = expedition();
        let a = d.wild.animals.iter_mut().find(|a| a.rank == 2).unwrap();
        let target = a.p - Vec2::Y * a.size() * 0.34;
        a.next = 20.;
        a.hp = 10000.;
        d.player = a.p + Vec2::X * 28.;
        d.selected = 0;
        d.bag[56] = crate::items::Stack {
            id: 222,
            n: 1,
            reforges: 0,
            roll: crate::gear::Roll {
                grade: 4,
                mods: [35, 40, 45],
            },
        };
        let mut g = crate::game::Game {
            data: d,
            ..Default::default()
        };
        let mut count = 0;
        for i in 0..150 {
            let old = g.data.player;
            let c = crate::input::Controls {
                pointer: target + g.origin(),
                axis: if i % 2 == 0 { Vec2::X } else { -Vec2::X },
                pressed: i == 0,
                held: i < 140,
                tide: i == 0 || i == 70,
                pulse: i == 0 || i == 70,
                ..Default::default()
            };
            g.update(&c, 0.01);
            assert!(g.moving && g.data.player.distance(old) > 1.);
            if i != 120 {
                assert_eq!(g.data.stats.riding(), i < 120);
            }
            if i < 140 {
                // 首领较高，瞄准胸口时朝左上；不能改成向右的移动朝向。
                assert!(matches!(g.facing, 1 | 3));
            } else {
                assert!(g.firing.is_none());
            }
            if g.data
                .wild
                .hits
                .iter()
                .any(|h| h.t == g.data.time && h.elements == [5; 3])
            {
                count += 1;
            }
            if i == 0 {
                assert_eq!(count, 1);
                assert_eq!(g.data.wild.pulses.len(), 1);
                assert!(
                    g.data
                        .wild
                        .hits
                        .iter()
                        .filter(|h| h.elements == [5; 3])
                        .count()
                        >= 2
                );
                assert!(g.data.wild.swing > g.data.time);
            } else if i == 70 {
                assert!(g.data.wild.pulses.is_empty());
                assert!(g.data.stats.pulse < 4.4);
            }
        }
        assert!((2..10).contains(&count));
    }
    #[test]
    fn pulse_lightning_branches_once_and_respects_rank() {
        let (base, _) = expedition();
        let a = base.wild.animals.iter().find(|a| a.rank == 2).unwrap();
        for rank in 0..=5 {
            let mut d = Island::default();
            d.world.nodes.clear();
            d.world.built.clear();
            d.selected = 0;
            d.bag[56] = crate::items::Stack {
                id: 222,
                n: 1,
                reforges: 0,
                roll: crate::gear::Roll {
                    grade: 4,
                    mods: [if rank == 0 { 0 } else { 30 + rank }, 0, 0],
                },
            };
            let positions = [40., 96., 142., 210., 320., 400.];
            d.wild.animals = positions
                .map(|x| {
                    let mut b = a.clone();
                    b.p = d.player + Vec2::X * x;
                    b.hp = 10000.;
                    b
                })
                .to_vec();
            crate::wild::pulse::cast(&mut d).unwrap();
            let hits = &d.wild.hits;
            assert_eq!(hits.len(), 2 + crate::combat::jumps(rank) as usize);
            for (i, h) in hits.iter().enumerate() {
                assert_eq!(h.at, d.player + Vec2::X * positions[i]);
                assert_eq!(h.arc, i >= 2);
                if i >= 2 {
                    assert_eq!(h.from, hits[i - 1].at);
                    let percent = crate::combat::arc_percent(rank, (i - 2) as u8);
                    assert!((h.damage / hits[0].damage - percent as f32 / 100.).abs() < 0.001);
                }
            }
            d.wild.animals.drain(0..2);
            d.wild.hits.clear();
            d.stats.pulse = 0.;
            crate::wild::pulse::cast(&mut d).unwrap();
            assert!(d.wild.hits.is_empty());
        }
    }
    #[test]
    fn pulse_interrupts_only_live_windups_and_spares_wildlife() {
        let (mut d, r) = expedition();
        let mut a = d.wild.animals.iter().find(|a| a.rank == 2).unwrap().clone();
        d.time = 1.;
        d.player = r.gate();
        assert!(crate::wild::pulse::cast(&mut d).is_none());
        assert_eq!(d.stats.pulse, 0.);
        d.player = a.p + Vec2::X * 20.;
        a.windup = Some((d.player, 1.001));
        let mut expired = a.clone();
        expired.windup = Some((d.player, 1.));
        let mut animal = a.clone();
        animal.kind = 0;
        let mut far = a.clone();
        far.p += Vec2::X * 180.;
        d.wild.animals = vec![a, expired, animal, far];
        assert!(crate::wild::pulse::cast(&mut d).is_some());
        assert_eq!(d.wild.hits.len(), 2);
        assert_eq!(d.wild.hits.iter().filter(|h| h.interrupt).count(), 1);
        assert!(d.wild.animals[0].windup.is_none());
        assert!(d.wild.animals[1..].iter().all(|b| b.windup.is_some()));
        assert!(crate::wild::pulse::cast(&mut d).is_none());
        assert_eq!(d.wild.swing, 0.);
    }
    #[test]
    fn nearby_idle_guard_does_not_copy_attack() {
        let (mut d, _) = expedition();
        let mut a = d.wild.animals.iter().find(|a| a.rank == 2).unwrap().clone();
        d.player = a.p + Vec2::X * 20.;
        d.online = vec![d.player, d.player + Vec2::X];
        a.combo = 1;
        a.next = 0.;
        let mut idle = a.clone();
        idle.next = 4.;
        d.wild.animals = vec![a, idle];
        d.time = 1.;
        tick(&mut d, 0.01);
        let copied: crate::wild::Wild =
            serde_json::from_slice(&serde_json::to_vec(&d.wild).unwrap()).unwrap();
        assert!(copied.animals[0].motion(1.05).length() > 0.);
        assert_eq!(copied.animals[1].motion(1.05), Vec2::ZERO);
        d.time = 1.25;
        tick(&mut d, 0.01);
        assert!(d.wild.animals[0].follow.is_none());
    }
    #[test]
    fn seasonal_release_is_anchored_and_interruptible() {
        use crate::biome::Biome::*;
        for (kind, b) in [(10, Snow), (11, Grove)] {
            for mode in 0..3 {
                let (mut d, _) = expedition();
                let boss = d.wild.animals.iter_mut().find(|a| a.rank == 2).unwrap();
                boss.kind = kind;
                boss.habitat = b;
                boss.level = 12;
                let cursor = boss.p - Vec2::Y * boss.size() * 0.34;
                d.player = boss.p + Vec2::X * 20.;
                d.time = 1.;
                tick(&mut d, 0.01);
                let boss = d.wild.animals.iter().find(|a| a.rank == 2).unwrap();
                let (point, end) = boss.windup.unwrap();
                let radius = boss.skill().0;
                if mode == 0 {
                    d.time = end - 0.001;
                    attack(&mut d, cursor).unwrap();
                }
                if mode == 1 {
                    d.player = point + Vec2::X * (radius + 5.);
                }
                d.time = end + 0.01;
                tick(&mut d, 0.01);
                let a = d.wild.animals.iter().find(|a| a.rank == 2).unwrap();
                assert_eq!(d.wild.hits.iter().any(|h| h.damage < 0.), mode == 2);
                if mode == 0 {
                    assert!(a.follow.is_none());
                    continue;
                }
                let f: super::super::follow::Follow =
                    serde_json::from_slice(&serde_json::to_vec(&a.follow.unwrap()).unwrap())
                        .unwrap();
                assert_eq!(f.burst(d.time), Some((point, 0.)));
                assert!(f.burst(d.time + 0.25).is_none());
            }
        }
    }
    #[test]
    fn interrupt_deadline_is_exclusive() {
        for delta in [-0.001, 0., 0.001] {
            let (mut d, _) = expedition();
            let boss = d.wild.animals.iter_mut().find(|a| a.rank == 2).unwrap();
            let cursor = boss.p - Vec2::Y * boss.size() * 0.34;
            d.player = boss.p + Vec2::X * 20.;
            boss.level = 12;
            d.time = 1.;
            tick(&mut d, 0.01);
            let end = d
                .wild
                .animals
                .iter()
                .find(|a| a.rank == 2)
                .unwrap()
                .windup
                .unwrap()
                .1;
            assert!((end - 1.1).abs() < 0.0001);
            d.time = end + delta;
            attack(&mut d, cursor).unwrap();
            assert_eq!(d.wild.hits.last().unwrap().interrupt, delta < 0.);
            d.time = end + 0.01;
            tick(&mut d, 0.01);
            assert_eq!(
                d.wild.hits.iter().filter(|h| h.damage < 0.).count(),
                usize::from(delta >= 0.)
            );
        }
    }
    #[test]
    fn intent_follows_interrupt_and_next_combo() {
        use crate::{moves, wild::omen::intent};
        let (mut d, _) = expedition();
        let a = d.wild.animals.iter().find(|a| a.rank == 2).unwrap();
        let p = a.p;
        let cursor = p - Vec2::Y * a.size() * 0.34;
        let m = moves::pattern(a.kind, a.habitat);
        assert!(intent(a, d.time, false).0.contains(m.ultimate[0]));
        d.player = p + Vec2::X * 20.;
        d.time = 1.;
        tick(&mut d, 0.01);
        let a = d.wild.animals.iter().find(|a| a.rank == 2).unwrap();
        assert!(intent(a, d.time, false).0.contains("打断"));
        assert!(!intent(a, a.windup.unwrap().1, true).0.contains("Interrupt"));
        attack(&mut d, cursor).unwrap();
        let a = d.wild.animals.iter_mut().find(|a| a.rank == 2).unwrap();
        assert!(a.windup.is_none());
        for (i, &action) in m.actions.iter().take(3).enumerate() {
            assert_eq!(a.phase(), i);
            for en in [false, true] {
                assert!(intent(a, d.time, en).0.contains(moves::label(action, en)));
            }
            a.advance();
        }
        assert!(intent(a, d.time, true).0.contains(m.ultimate[1]));
    }
    #[test]
    fn shared_room_survives_save_and_resets_only_after_absence() {
        let (mut d, r) = expedition();
        assert_eq!(d.wild.animals.len(), 22);
        let boss = d.wild.animals.iter_mut().find(|a| a.rank == 2).unwrap();
        let p = boss.p;
        boss.hp = 0.1;
        let cursor = p - Vec2::Y * boss.size() * 0.34;
        d.player = p + Vec2::X * 20.;
        d.others.push(Hero {
            present: true,
            player: r.gate(),
            ..Default::default()
        });
        d.time = 1.;
        tick(&mut d, 0.01);
        assert!(d.wild.animals.iter().any(|a| a.windup.is_some()));
        attack(&mut d, cursor).unwrap();
        assert!(d.wild.hits.last().unwrap().interrupt);
        assert_eq!(d.loot.len(), 2);
        assert_eq!(d.others[0].loot.len(), 2);
        crate::loot::pickup(&mut d).unwrap();
        assert_eq!(d.others[0].loot.len(), 2);
        d.wild = serde_json::from_slice(&serde_json::to_vec(&d.wild).unwrap()).unwrap();
        d.player = r.gate();
        d.time += 599.;
        tick(&mut d, 0.02);
        assert_eq!(d.wild.animals.len(), 21);
        d.time += 600.;
        tick(&mut d, 0.02);
        assert_eq!(d.wild.animals.len(), 22);
        assert_eq!(d.wild.animals.iter().filter(|a| a.rank == 2).count(), 1);
    }
    #[test]
    fn guest_keeps_map_alive_then_new_run_survives_reload() {
        let (mut d, r) = expedition();
        let mut old = serde_json::to_value(&d.world).unwrap();
        old.as_object_mut().unwrap().remove("runs");
        d.world = serde_json::from_value(old).unwrap();
        assert_eq!(d.world.runs, [0; 15]);
        d.others.push(Hero {
            player: r.offset + r.plan.guards[0].p,
            ..Default::default()
        });
        d.others.push(Hero {
            player: r.isle.p,
            ..Default::default()
        });
        d.seat = 1;
        for _ in 0..3 {
            d.time += 400.;
            visit(&mut d);
        }
        assert_eq!(d.world.runs, [0; 15]);
        d.time += 600.;
        visit(&mut d);
        let next = ruins::at(&d.world, d.player).unwrap();
        assert_ne!(next.plan.floor, r.plan.floor);
        assert_ne!(next.plan.guards, r.plan.guards);
        assert_eq!(d.player, next.gate());
        assert_eq!(d.others[0].player, next.gate());
        assert_eq!(d.others[1].player, r.isle.p);
        assert_eq!(d.wild.animals.len(), 22);
        assert!(d.wild.animals.iter().all(|a| next.fits(a.p)));
        d.seat = 0;
        visit(&mut d);
        assert_eq!(d.world.runs.iter().sum::<u32>(), 1);
        let copy: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
        assert_eq!(
            ruins::enter(&copy.world, r.isle.p, r.isle.p),
            Some(next.gate())
        );
        assert_eq!(ruins::at(&copy.world, copy.player).unwrap().plan, next.plan);
    }
    #[test]
    fn only_guest_inside_can_advance_guard() {
        let (mut d, r) = expedition();
        let boss = d.wild.animals.iter().find(|a| a.rank == 2).unwrap().p;
        let guest = boss + Vec2::X * 30.;
        d.time = 2.;
        d.player = r.isle.p;
        d.online = vec![d.player, guest];
        tick(&mut d, 0.02);
        assert!(d.wild.animals.iter().all(|a| a.windup.is_none()));
        d.seat = 1;
        d.player = guest;
        tick(&mut d, 0.02);
        assert_eq!(
            d.wild.animals.iter().filter(|a| a.windup.is_some()).count(),
            1
        );
        assert_eq!(
            d.wild
                .animals
                .iter()
                .filter(|a| region(a.p).is_some())
                .count(),
            22
        );
    }
}
