//! 宝匣位置固定在本轮的高威胁房间，奖励落在个人脚边，沿用普通掉落的过期与背包规则。
use super::{Interior, slot};
use crate::{loot, save::Island, ui::Ui};
use macroquad::prelude::*;
#[test]
fn vault_is_private_guarded_and_persistent() {
    use crate::{ruins, save::Hero, wild};
    let mut d = Island::default();
    for i in &d.world.isles {
        if let Some(p) = ruins::enter(&d.world, i.p, i.p) {
            let r = ruins::at(&d.world, p).unwrap();
            assert!(r.fits(r.vault()));
            assert!(r.spring().distance(r.vault()) > 300.);
        }
    }
    let gate = d
        .world
        .isles
        .iter()
        .find_map(|i| ruins::enter(&d.world, i.p, i.p))
        .unwrap();
    let r = ruins::at(&d.world, gate).unwrap();
    // 这里验证普通匣；矿脉轮次单独覆盖三件掉落。
    while r.vein(&d.world) {
        d.world.runs[slot(&r.isle)] += 1;
    }
    let r = ruins::at(&d.world, gate).unwrap();
    let p = r.vault();
    d.player = gate;
    assert!(r.unlock(&mut d, p).is_none());
    d.player = p;
    wild::visit(&mut d);
    r.unlock(&mut d, p).unwrap();
    assert!(!r.opened(&d));
    d.wild = Default::default();
    d.others.push(Hero {
        player: p,
        ..Default::default()
    });
    r.unlock(&mut d, p).unwrap();
    assert_eq!(d.loot.len(), 2);
    assert_eq!(
        Some(d.loot[1].item),
        loot::vault_rune(r.isle.biome, r.tier() >= 2)
    );
    assert!(crate::gear::valid(d.loot[0].item));
    d.swap_hero(1);
    assert!(d.loot.is_empty());
    r.unlock(&mut d, p).unwrap();
    assert_eq!(d.loot.len(), 2);
    assert_eq!(
        Some(d.loot[1].item),
        loot::vault_rune(r.isle.biome, r.tier() >= 2)
    );
    d.swap_hero(1);
    let mut copy: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
    r.unlock(&mut copy, p).unwrap();
    assert_eq!(copy.loot.len(), 2);
    assert_eq!(copy.others[0].loot.len(), 2);
    let mut picked = d;
    let rune = picked.loot[1].item;
    loot::pickup(&mut picked).unwrap();
    assert_eq!(loot::pickup(&mut picked), Some(rune));
    assert!(picked.loot.is_empty());
    assert_eq!(picked.others[0].loot.len(), 2);
    copy.time += 600.;
    loot::expire(&mut copy);
    assert!(copy.loot.is_empty() && copy.others[0].loot.is_empty());
    ruins::renew(&mut copy, ruins::region(p).unwrap());
    assert_eq!(copy.vaults | copy.others[0].vaults, 0);
}
impl Interior {
    pub fn vault(&self) -> Vec2 {
        let spring = self.spring();
        let g = self
            .plan
            .guards
            .iter()
            .filter(|g| g.rank < 2 && (self.offset + g.p).distance(spring) > 300.)
            .max_by_key(|g| {
                (
                    g.rank,
                    g.level,
                    g.p.distance_squared(self.plan.start) as u32,
                )
            })
            .unwrap();
        self.offset + g.p - vec2(74., 0.)
    }
    pub(super) fn opened(&self, d: &Island) -> bool {
        d.vaults & (1 << slot(&self.isle)) != 0
    }
    pub fn unlock(&self, d: &mut Island, cursor: Vec2) -> Option<&'static str> {
        let p = self.vault();
        if cursor.distance(p - vec2(0., 20.)) > 44.
            || d.player.distance(p) > 106.
            || !self.clear(d.player, p)
        {
            return None;
        }
        let msg = if self.opened(d) {
            ["本轮已开匣", "Already opened this run"]
        } else if d.wild.guarding(self, p) {
            [
                "守卫靠得太近 · 击败或引开它",
                "Defeat or lure the guard away",
            ]
        } else {
            let reward = loot::vault(self.isle.biome, self.tier());
            d.loot.push(loot::Drop::new(d.player, reward, d.time));
            if let Some(rune) = loot::vault_rune(self.isle.biome, self.tier() >= 2) {
                d.loot.push(loot::Drop::new(d.player, rune, d.time));
            }
            d.vaults |= 1 << slot(&self.isle);
            if self.vein(&d.world) {
                d.loot
                    .push(loot::Drop::new(d.player, self.mineral(), d.time));
                return Some(
                    [
                        "矿脉宝匣 · 个人装备、符文和矿物 · 10 分钟后消失",
                        "Vein vault · personal gear, rune and mineral · 10 min",
                    ][d.en as usize],
                );
            }
            [
                "个人装备和符文落在脚边 · 10 分钟后消失",
                "Personal gear and rune · expire in 10 min",
            ]
        };
        Some(msg[d.en as usize])
    }
    pub fn draw_vault(&self, d: &Island, o: Vec2, u: &Ui, t: f32) {
        let v = self.vault();
        let p = v + o;
        if !crate::viewport::expanded(Rect::new(-180., -20., 1640., 870.)).contains(p) {
            return;
        }
        let open = self.opened(d);
        let locked = !open && d.wild.guarding(self, v);
        let c = Color::from_hex;
        let gem = if locked {
            0xff725c
        } else {
            self.isle.biome.palette()[0]
        };
        let rect = |x: f32, y: f32, w: f32, h: f32, k| draw_rectangle(p.x + x, p.y + y, w, h, c(k));
        draw_ellipse(p.x, p.y, 44., 12., 0., Color::new(0., 0., 0., 0.42));
        rect(-36., -35., 72., 38., 0x121729);
        rect(-33., -29., 66., 29., 0x713843);
        for y in [-25., -17., -9.] {
            rect(-32., y, 64., 6., 0x9b5144);
            rect(-32., y, 64., 1., 0xd48255);
        }
        let top = if open { -58. } else { -42. };
        rect(-34., top, 68., 19., 0x201e31);
        rect(-30., top + 2., 60., 14., 0xb35847);
        rect(-28., top + 3., 56., 4., 0xe09456);
        if open {
            rect(-34., -39., 68., 16., 0xac7343);
            rect(-30., -37., 60., 11., 0x261c29);
        }
        for x in [-30., 20.] {
            rect(x, top, 10., -top, 0x683a32);
            rect(x + 2., top, 6., -top, 0xd49347);
            rect(x + 3., top, 2., -top, 0xffdc7f);
            for y in [top + 5., -6.] {
                rect(x + 3., y, 4., 3., 0x452c35);
            }
        }
        rect(-35., -25., 70., 4., 0xffce72);
        rect(-35., -3., 70., 3., 0xd99449);
        if !open {
            for (r, k) in [(14., 0x292139), (11., 0xffde8f), (8., 0x402339), (6., gem)] {
                draw_poly(p.x, p.y - 22., 4, r, 0., c(k));
            }
            for j in 0..7 {
                let a = j as f32 * 3.7;
                let f = (t * 0.45 + a).fract();
                draw_poly(
                    p.x + 35. * a.cos(),
                    p.y - 42. - 40. * f,
                    4,
                    3. * (1. - f),
                    0.,
                    c(gem),
                );
            }
        }
        let vein = !open && self.vein(&d.world);
        if vein {
            super::vein::crystals(p, t);
        }
        if d.player.distance(v) <= 106. {
            if open {
                self.draw_recall(d, p, u);
            }
            let bonus;
            let msg = if open {
                u.tr("宝匣 · 本轮已开启", "Vault · already opened")
            } else if locked {
                u.tr(
                    "封印中 · 击败或引开守卫",
                    "Sealed · defeat or lure the guard away",
                )
            } else if vein {
                bonus = format!("{} · {}", u.gesture("右键", "RMB", "长按", "Hold"), self.vein_hint(u.en));
                &bonus
            } else {
                u.gesture("右键开匣 · 个人装备与符文", "Right-click · personal gear + rune", "长按开匣 · 个人装备与符文", "Hold · personal gear + rune")
            };
            u.boxy(Rect::new(p.x - 150., p.y - 108., 300., 26.), 0x132334);
            u.text(msg, p - vec2(0., 95.), 16, 0xffda89, 290.);
        }
    }
}
