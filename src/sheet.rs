//! 行囊中的战斗履历。只读试穿，悬停不会变更装备、触发随机数或消耗物品。
use crate::{
    gear::{self, Loadout},
    items::{self, Stack},
    save::Island,
    ui::{GOLD, INK, MINT, PAPER, Ui},
};
use macroquad::prelude::*;

mod appraisal;
pub(crate) use appraisal::appraise;

fn values(d: &Island, s: &Loadout) -> [f32; 8] {
    let (hit, reach, delay) = s.strike(d);
    [
        hit,
        hit / delay,
        reach,
        100. - 100. / s.guard(d),
        100. * (s.movement(d) - 1.),
        100. - 100. / (1. + s.satiety()),
        100. - 100. / (1. + s.bonus(4)),
        100. * (s.luck(d) - 1.),
    ]
}
pub fn draw(d: &Island, u: &Ui, hover: Option<Stack>) {
    let r = d.record;
    let (xp, goal) = r.bar();
    let meter = if goal == 0 {
        "MAX".to_owned()
    } else {
        format!("{xp} / {goal} XP")
    };
    u.text(
        &format!("{}  Lv.{}", u.tr("战斗", "Combat"), r.level()),
        vec2(794., 115.),
        23,
        GOLD,
        160.,
    );
    u.text(&meter, vec2(1114., 115.), 18, PAPER, 185.);
    u.boxy(Rect::new(716., 139., 500., 15.), INK);
    draw_rectangle(
        719.,
        142.,
        494. * if goal == 0 {
            1.
        } else {
            xp as f32 / goal as f32
        },
        9.,
        Color::from_hex(GOLD),
    );
    u.text(
        &format!(
            "{} {}    ·    {} {}    ·    {} {} / {} / {}",
            u.tr("讨伐", "Kills"),
            r.kills,
            u.tr("精英", "Elite"),
            r.elites,
            u.tr("岩 泥 火", "Rock Mud Fire"),
            r.bosses[0],
            r.bosses[1],
            r.bosses[2]
        ),
        vec2(966., 177.),
        17,
        MINT,
        493.,
    );
    let current = Loadout::current(d);
    let base = values(d, &current);
    let test = hover.filter(|s| s.n > 0 && gear::equipment(s.id));
    let trial = test.map(|s| values(d, &current.trial(s))).unwrap_or(base);
    u.boxy(Rect::new(711., 200., 511., 42.), INK);
    u.text(u.tr("当前", "Current"), vec2(977., 221.), 16, MINT, 100.);
    u.text(u.tr("试穿后", "Preview"), vec2(1136., 221.), 16, GOLD, 120.);
    if let Some(s) = test {
        u.icon(s.id, vec2(737., 221.), 34.);
        u.text(
            items::name(s.id, d.en),
            vec2(830., 221.),
            17,
            gear::COLORS[s.roll.grade as usize],
            143.,
        );
    } else {
        u.text(
            u.tr("面板属性", "Attributes"),
            vec2(802., 221.),
            18,
            PAPER,
            169.,
        );
    }
    for (i, (zh, en)) in [
        ("单次攻击", "Hit"),
        ("持续攻击 / 秒", "Damage / sec"),
        ("攻击距离", "Reach"),
        ("直接伤害减免", "Hit reduction"),
        ("移动加成", "Speed bonus"),
        ("饥饿消耗降低", "Food saved"),
        ("水分消耗降低", "Water saved"),
        ("渔运加成", "Fishing luck"),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 264. + 36. * i as f32;
        if i % 2 == 0 {
            u.boxy(Rect::new(711., y - 17., 511., 34.), 0x205563);
        }
        u.text(u.tr(zh, en), vec2(805., y), 17, PAPER, 164.);
        let format = |x: f32| {
            if x.is_infinite() {
                u.tr("不限", "Unlimited").to_owned()
            } else {
                format!("{x:.1}{}", if i >= 3 { "%" } else { "" })
            }
        };
        u.text(&format(base[i]), vec2(977., y), 17, PAPER, 110.);
        // 两把弓的射程同为不限，先判相等，避免 ∞ - ∞。
        let delta = if trial[i] == base[i] {
            0.
        } else {
            trial[i] - base[i]
        };
        u.text(
            &if test.is_none() {
                "—".into()
            } else {
                format(trial[i])
            },
            vec2(1136., y),
            18,
            if delta > 0.01 {
                0x91f49a
            } else if delta < -0.01 {
                0xff9988
            } else {
                MINT
            },
            139.,
        );
    }
    u.text(
        u.tr(
            "悬停装备对比效果 · 武器按当前手持位计算",
            "Hover gear to compare with the active loadout",
        ),
        vec2(966., 564.),
        17,
        GOLD,
        490.,
    );
    u.text(
        u.tr(
            "附近队友共享战斗经验 · 每级攻击 +2% 防御倍率 +1%",
            "Nearby allies share XP · +2% power and +1% guard per level",
        ),
        vec2(966., 597.),
        16,
        MINT,
        490.,
    );
}
#[test]
fn preview_matches_actual_equip() {
    let mut d = Island::default();
    let s = Stack {
        id: 238,
        n: 1,
        reforges: 0,
        roll: gear::Roll {
            grade: 4,
            mods: [5, 10, 15],
        },
    };
    let now = Loadout::current(&d);
    let after = values(&d, &now.trial(s));
    assert!(after[0] > values(&d, &now)[0]);
    assert_eq!(d.bag[56].n, 0);
    d.bag[56] = s;
    assert_eq!(after, values(&d, &Loadout::current(&d)));
    assert_eq!(after[3], 100. - 100. / gear::defense(&d));
}
