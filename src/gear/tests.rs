use super::*;

fn item(id: usize, mods: [u8; 3]) -> Stack {
    Stack {
        id,
        n: 1,
        reforges: 0,
        roll: Roll { grade: 4, mods },
    }
}

#[test]
fn weapon_timing_and_damage_follow_the_same_order_at_every_grade() {
    let d = Island::default();
    for tier in 0..5 {
        for grade in 0..5 {
            let mut last = (0., 0.);
            // 剑、弓、长矛、重锤。装备相同的轻盈词条时也不改变排序。
            for style in [0, 3, 1, 2] {
                let mut s = item(222 + tier * 4 + style, [0; 3]);
                s.roll.grade = grade;
                let (damage, reach, period) = profile(s);
                assert!(damage > last.0 && period > last.1);
                last = (damage, period);
                let plain = Loadout::current(&d).trial(s).strike(&d);
                s.roll.mods[0] = 15;
                assert_eq!(profile(s), (damage, reach, period));
                let fast = Loadout::current(&d).trial(s).strike(&d);
                assert_eq!(fast, (plain.0, reach, period * 0.875));
            }
        }
    }
}

#[test]
fn every_proc_survives_extraction_save_and_resocket() {
    for v in 46..=75 {
        let original = Stack {
            reforges: 29,
            ..item(241, [35, 5, v])
        };
        let mut bag = [original, item(44, [0; 3]), Stack::default()];
        assert!(valid(original));
        assert!(forge(&mut bag, 0, 2, None));
        assert_eq!(bag[2].roll.grade, rank(v) - 1);
        assert_eq!(bag[2].roll.mods, [v, 0, 0]);
        assert!(bag.into_iter().all(valid));
        let saved = serde_json::to_string(&bag).unwrap();
        bag = serde_json::from_str(&saved).unwrap();
        assert!(forge(&mut bag, 1, 1, Some(2)));
        assert_eq!(bag[1].roll.mods, [0, v, 0]);
        assert_eq!(bag[2], Stack::default());
        assert!(forge(&mut bag, 1, 1, None));
        assert!(forge(&mut bag, 0, 2, Some(2)));
        assert_eq!(bag[0], original);
    }
}

#[test]
fn reject_bad_runes_and_duplicate_families_before_mutation() {
    for v in 46..=75 {
        let same_group = (v - 1) / 5 * 5 + v % 5 + 1;
        assert!(!valid(item(241, [v, same_group, 0])));
        let mut rune = item(274, [v, 0, 0]);
        rune.roll.grade = rank(v) - 1;
        let mut bag = [item(241, [same_group, 0, 0]), rune];
        let before = bag;
        assert!(!forge(&mut bag, 0, 1, Some(1)));
        assert_eq!(bag, before);
        rune.roll.grade = rank(v) % 5;
        assert!(!valid(rune));
    }
    for v in 76..=u8::MAX {
        assert!(!valid(item(274, [v, 0, 0])));
        let mut bag = [item(241, [v, 0, 0]), Stack::default()];
        assert!(!valid(bag[0]));
        assert!(!forge(&mut bag, 0, 0, None));
        assert_eq!(bag[1], Stack::default());
    }
}

#[test]
fn highest_proc_per_family_uses_equipped_items_and_selected_weapon_only() {
    let mut d = Island::default();
    d.gear[0] = item(40, [46, 55, 59]);
    d.gear[1] = item(41, [62, 68, 71]);
    d.gear[2] = item(42, [35, 40, 45]);
    d.bag[56] = item(241, [49, 51, 74]);
    d.bag[57] = item(240, [50, 60, 75]);
    d.bag[0] = item(238, [70, 65, 55]);
    d.selected = 0;
    let set = Loadout::current(&d);
    assert_eq!(set.procs(), [4, 5, 4, 2, 3, 4]);
    assert_eq!(set.elements(), [5, 5, 5]);
    assert_eq!(set.bonus(0), 0.);
    let trial = set.trial(d.bag[57]);
    assert_eq!(trial.procs(), [5, 5, 5, 2, 3, 5]);
    d.selected = 1;
    assert_eq!(trial.procs(), Loadout::current(&d).procs());
    d.gear[0].n = 0;
    d.selected = 2;
    assert_eq!(Loadout::current(&d).procs(), [0, 0, 0, 2, 3, 1]);
}

#[test]
fn combat_scaling_and_bilingual_descriptions() {
    for r in 0..=5 {
        assert!((stun(r) - 0.12 * f32::from(r)).abs() < 0.001);
        assert_eq!(leech(r), 2 * r);
        assert_eq!(push(r), f32::from(12 * r));
        assert_eq!(detonate(r), 8 * r);
        assert_eq!(crit(r), 5 * r);
        assert_eq!(pierce(r), 20 * r);
    }
    for en in [true, false] {
        for v in 0..=u8::MAX {
            let active = (46..=75).contains(&v);
            assert_eq!(!proc_desc(v, en).is_empty(), active);
            if active {
                assert!(label(v, en).ends_with(&format!("Lv.{}", rank(v))));
                assert_ne!(affix_name(v, en), affix_name(v, !en));
            }
        }
    }
}

#[test]
fn rolls_respect_grade_rank_and_socket_rules() {
    for rare in [false, true] {
        for id in [222, 241, 44, 27] {
            for _ in 0..256 {
                let s = Stack {
                    id,
                    n: 1,
                    reforges: 0,
                    roll: roll(id, rare),
                };
                assert!(valid(s));
                let n = if rare { 2 } else { 1 };
                assert_eq!(s.roll.grade >= 3, rare);
                for (i, v) in s.roll.mods.into_iter().enumerate() {
                    assert_eq!(i < n, v > 0);
                    if v > 0 {
                        assert_eq!(rank(v) >= 3, rare);
                    }
                }
            }
        }
    }
}
