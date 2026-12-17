//! 回收前预览整套装备，不把元素叠加、控制或范围伤害折算成虚假的单一评分。
use super::*;

fn stats(d: &Island, set: &Loadout) -> [f32; 11] {
    let mut result = [0.; 11];
    result[..8].copy_from_slice(&values(d, set));
    result[8..].copy_from_slice(&set.elements().map(f32::from));
    result
}

pub(crate) fn appraise(d: &Island, u: &Ui, s: Stack) {
    let current = Loadout::current(d);
    let before = stats(d, &current);
    let after = stats(d, &current.trial(s));
    let color = gear::COLORS[s.roll.grade as usize];
    u.boxy(Rect::new(938., 69., 308., 570.), 0x122534);
    u.text(items::name(s.id, u.en), vec2(1092., 96.), 22, color, 278.);
    for (i, v) in s.roll.mods.into_iter().enumerate() {
        let y = 129. + i as f32 * 26.;
        u.text(
            &gear::label(v, u.en),
            vec2(1092., y),
            17,
            if v >= 31 { GOLD } else { MINT },
            275.,
        );
    }
    u.boxy(Rect::new(946., 200., 292., 34.), 0x254958);
    for (x, label) in [
        (1003., u.tr("整套属性", "Loadout")),
        (1111., u.tr("当前", "Now")),
        (1192., u.tr("换装后", "Trial")),
    ] {
        u.text(label, vec2(x, 217.), 16, GOLD, 78.);
    }
    let names = [
        ("单次攻击", "Hit"),
        ("直伤 / 秒", "Direct DPS"),
        ("攻击距离", "Reach"),
        ("直伤减免", "Reduction"),
        ("移动加成", "Speed"),
        ("节食", "Food saved"),
        ("节水", "Water saved"),
        ("渔运加成", "Fishing luck"),
        ("连锁雷电", "Lightning"),
        ("冰缚", "Chill"),
        ("爆炎", "Nova"),
    ];
    for (i, (zh, en)) in names.into_iter().enumerate() {
        let y = 250. + i as f32 * 28.;
        if i % 2 == 0 {
            u.boxy(Rect::new(946., y - 14., 292., 28.), 0x193345);
        }
        let show = |v: f32| match i {
            2 if v.is_infinite() => u.tr("不限", "Unlimited").to_owned(),
            0..=2 => format!("{v:.1}"),
            3..=7 => format!("{v:.1}%"),
            _ if v > 0. => format!("Lv.{v}"),
            _ => "—".into(),
        };
        let a = show(before[i]);
        let b = show(after[i]);
        let c = if a == b {
            PAPER
        } else if after[i] > before[i] {
            0x91f49a
        } else {
            0xff9988
        };
        u.text(
            u.tr(zh, en),
            vec2(1003., y),
            16,
            if i >= 8 { GOLD } else { MINT },
            106.,
        );
        u.text(&a, vec2(1111., y), 16, PAPER, 75.);
        u.text(&b, vec2(1192., y), 17, c, 76.);
    }
    u.text(
        u.tr(
            "同种元素仅取全身最高等级",
            "Same element: highest rank only",
        ),
        vec2(1092., 576.),
        16,
        GOLD,
        280.,
    );
    u.text(
        u.tr(
            "直伤未计元素效果 · 仅预览",
            "Direct DPS excludes elemental effects",
        ),
        vec2(1092., 605.),
        15,
        0xaec9cf,
        280.,
    );
}

#[test]
fn mixed_elements_match_real_swap_without_mutation() {
    let mut d = Island::default();
    let item = |id, mods| Stack {
        id,
        n: 1,
        reforges: 0,
        roll: gear::Roll { grade: 4, mods },
    };
    d.bag[56] = item(238, [35, 39, 0]);
    let armor = item(275, [33, 0, 0]);
    d.gear[items::slot(armor.id).unwrap()] = armor;
    let new = item(239, [32, 45, 0]);
    let set = Loadout::current(&d);
    let trial = stats(&d, &set.trial(new));
    assert_eq!(trial[8..], [3., 0., 5.]);
    assert_eq!(Loadout::current(&d).elements(), [5, 4, 0]);
    d.bag[56] = new;
    assert_eq!(trial, stats(&d, &Loadout::current(&d)));
}
