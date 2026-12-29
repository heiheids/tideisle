//! 快捷栏只提供无损收起。普通背包才能拆解，第二步确认与第一步不在同一位置。
use super::*;
use crate::gear;

const CONFIRM: Rect = Rect::new(686., 406., 190., 48.);
const BACK: Rect = Rect::new(404., 406., 190., 48.);

impl Inventory {
    pub(super) fn weapon_action(&self, d: &Island, mode: Mode) -> Option<(usize, Stack)> {
        let (Cell::Bag(slot), 1) = self.source? else {
            return None;
        };
        let stack = *d.bag.get(slot)?;
        (mode == Mode::Bag
            && !self.sheet
            && !self.forge
            && slot < 64
            && (!d.rules.creative() || slot >= 56)
            && stack.n == 1
            && gear::weapon(stack.id)
            && gear::valid(stack))
        .then_some((slot, stack))
    }

    pub(super) fn weapon_input(&mut self, d: &mut Island, mode: Mode, c: &Controls) -> bool {
        if let Some((slot, old)) = self.confirm_salvage {
            let valid = self.weapon_action(d, mode) == Some((slot, old)) && slot < 56;
            if valid && !(c.pressed || c.right || c.middle_pressed || c.wheel != 0.) {
                return true;
            }
            self.clear();
            if valid && c.pressed && CONFIRM.contains(c.pointer) {
                self.finish_salvage(d, slot);
            }
            return true;
        }
        if !c.pressed || !half().contains(c.pointer) {
            return false;
        }
        let Some((slot, stack)) = self.weapon_action(d, mode) else {
            return false;
        };
        if slot >= 56 {
            self.clear();
            if let Some(free) = d.bag[..56].iter().position(|s| s.n == 0) {
                d.bag.swap(slot, free);
                self.note(
                    tr(
                        d.en,
                        "已收起到背包，选中后可拆解",
                        "Stowed in bag. Select it there to salvage.",
                    ),
                    true,
                );
            } else {
                self.note(
                    tr(
                        d.en,
                        "背包没有空格，武器仍在快捷栏",
                        "Bag full. Weapon remains in hotbar.",
                    ),
                    false,
                );
            }
        } else {
            self.confirm_salvage = Some((slot, stack));
            self.dragging = false;
        }
        true
    }

    fn finish_salvage(&mut self, d: &mut Island, slot: usize) {
        if let Some(n) = gear::salvage(&mut d.bag, slot) {
            self.note(
                &if d.en {
                    format!("Salvaged · {n} materials returned")
                } else {
                    format!("已拆解 · 回收 {n} 份材料")
                },
                true,
            );
        } else {
            self.note(
                tr(d.en, "背包空间不足，未拆解", "No room. Weapon kept."),
                false,
            );
        }
    }

    pub(super) fn draw_salvage_confirmation(&self, d: &Island, u: &Ui) {
        let Some((_, weapon)) = self.confirm_salvage else {
            return;
        };
        crate::viewport::veil(Color::new(0.01, 0.08, 0.12, 0.72));
        u.boxy(rect(352., 224., 576., 268.), INK);
        u.text(
            u.tr("确认永久拆解武器？", "Permanently salvage this weapon?"),
            vec2(640., 262.),
            25,
            GOLD,
            522.,
        );
        let title = format!(
            "{} · {}",
            gear::GRADES[weapon.roll.grade as usize][d.en as usize],
            items::name(weapon.id, d.en)
        );
        u.icon(weapon.id, vec2(447., 319.), 52.);
        u.text(&title, vec2(676., 319.), 21, PAPER, 380.);
        u.text(
            u.tr(
                "随机返还 0%–30% 材料，镶嵌的符石不会返还。",
                "Returns 0–30% of materials. Socketed runes are lost.",
            ),
            vec2(640., 369.),
            18,
            ERROR,
            525.,
        );
        u.button(BACK, u.tr("取消", "Cancel"), false);
        u.button(CONFIRM, u.tr("确认拆解", "Confirm salvage"), true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn press(inv: &mut Inventory, d: &mut Island, r: Rect) {
        let c = Controls {
            pressed: true,
            pointer: r.center(),
            ..Default::default()
        };
        assert!(!inv.update(d, Mode::Bag, &c));
    }
    #[test]
    fn ranch_items_have_inventory_and_bench_categories() {
        for (id, group, bench) in [
            (items::LEASH, 2, 1),
            (items::RAKE, 2, 1),
            (items::RANCH_FENCE, 1, 4),
        ] {
            assert_eq!(creative_group(id), group);
            assert_eq!(category(id), bench);
        }
        assert_eq!(creative_group(items::CLAY_ORE), 7);
    }
    #[test]
    fn hotbar_stow_preserves_the_entire_weapon_and_refuses_a_full_bag() {
        let mut inv = Inventory::default();
        let mut d = Island::default();
        d.bag.fill(Stack {
            id: 1,
            n: 1,
            ..Default::default()
        });
        let weapon = Stack {
            id: 222,
            n: 1,
            reforges: 3,
            ..Default::default()
        };
        d.bag[58] = weapon;
        let src = Cell::Bag(58).rect();
        press(&mut inv, &mut d, src);
        press(&mut inv, &mut d, half());
        assert_eq!(d.bag[58], weapon);
        d.bag[12] = Stack::default();
        press(&mut inv, &mut d, src);
        press(&mut inv, &mut d, half());
        assert_eq!(d.bag[12], weapon);
        assert_eq!(d.bag[58], Stack::default());
    }
    #[test]
    fn weapon_salvage_requires_a_separate_confirm_and_revalidates_slot() {
        let mut inv = Inventory::default();
        let mut d = Island::default();
        d.bag.fill(Stack::default());
        let weapon = Stack {
            id: 222,
            n: 1,
            ..Default::default()
        };
        d.bag[3] = weapon;
        let src = Cell::Bag(3).rect();
        assert!(!half().overlaps(&CONFIRM));
        for other in [half(), BACK, Cell::Bag(20).rect()] {
            press(&mut inv, &mut d, src);
            press(&mut inv, &mut d, half());
            assert_eq!(inv.confirm_salvage, Some((3, weapon)));
            let guest: Inventory =
                serde_json::from_slice(&serde_json::to_vec(&inv).unwrap()).unwrap();
            assert_eq!(guest.confirm_salvage, inv.confirm_salvage);
            press(&mut inv, &mut d, other);
            assert_eq!(d.bag[3], weapon);
            assert!(inv.confirm_salvage.is_none());
        }
        press(&mut inv, &mut d, src);
        press(&mut inv, &mut d, half());
        d.bag[3].reforges = 1;
        press(&mut inv, &mut d, CONFIRM);
        assert_eq!(d.bag[3].reforges, 1);
        press(&mut inv, &mut d, src);
        press(&mut inv, &mut d, half());
        press(&mut inv, &mut d, CONFIRM);
        assert_eq!(items::count(&d.bag, 222), 0);
        assert!(inv.confirm_salvage.is_none() && inv.source.is_none());
    }
}
