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
    summary(d, u);
}

fn hand_power(hand: Stack) -> f32 {
    if hand.n == 0 || !gear::weapon(hand.id) {
        return 0.;
    }
    let (hit, _, interval) = gear::profile(hand);
    let only = Loadout::weapon_only(hand);
    hit * (1. + only.bonus(0)) / only.delay(interval)
}

fn summary(d: &Island, u: &Ui) {
    let hand = d.bag[56 + d.selected];
    let guard = gear::defense(d);
    u.boxy(Rect::new(711., 548., 511., 71.), INK);
    u.text(
        &format!(
            "{} {:.1}    ·    {} ×{:.2}    ·    {} {:.1}%",
            u.tr("手持战斗力", "Weapon power"),
            hand_power(hand),
            u.tr("防御", "Guard"),
            guard,
            u.tr("减伤", "Reduction"),
            100. - 100. / guard
        ),
        vec2(966., 568.),
        17,
        GOLD,
        487.,
    );
    u.text(
        u.tr(
            "战斗力只计算手持武器及其词条",
            "Power uses only the held weapon and its modifiers",
        ),
        vec2(966., 597.),
        15,
        MINT,
        484.,
    );
}

pub(crate) fn slot_bonus(slot: Option<usize>, en: bool) -> &'static str {
    match slot {
        Some(4) => if en { "Speed +18%" } else { "移速 +18%" },
        Some(5) => if en { "Satiety +12%" } else { "饱食效率 +12%" },
        Some(6) => if en { "Fishing luck +25%" } else { "渔运 +25%" },
        _ => "",
    }
}

fn affix_name(v: u8, en: bool) -> String {
    if v == 0 { return String::new(); }
    if v < 31 { return gear::label(v, en); }
    let r = (v - 31) / 5;
    let (effect, value) = match r {
        0 => (if en { "extra jumps" } else { "追击跳数" }.to_owned(), format!("{}", crate::combat::jumps((v - 30) / 5))),
        1 => (if en { "Chill duration" } else { "减速时长" }.to_owned(), format!("{:.2}s", crate::combat::chill((v - 30) / 5))),
        2 => (if en { "Blast radius" } else { "爆炎半径" }.to_owned(), format!("{:.0}px", crate::combat::blast((v - 30) / 5))),
        3 => (if en { "Stun duration" } else { "定身时长" }.to_owned(), format!("{:.2}s", gear::stun((v - 45) / 5))),
        4 => (if en { "Damage to HP" } else { "伤害转生命" }.to_owned(), format!("{}%", gear::leech((v - 45) / 5))),
        5 => (if en { "Push distance" } else { "推开距离" }.to_owned(), format!("{:.0}px", gear::push((v - 45) / 5))),
        6 => (if en { "Detonation" } else { "引爆伤害" }.to_owned(), format!("{}% + {:.0}px", gear::detonate((v - 45) / 5), gear::DETONATE_RADIUS)),
        7 => (if en { "Crit chance" } else { "暴击概率" }.to_owned(), format!("{}% / ×{:.1}", gear::crit((v - 45) / 5), gear::CRIT_MULTIPLIER)),
        _ => (if en { "Armor ignored" } else { "无视护甲" }.to_owned(), format!("{}%", gear::pierce((v - 45) / 5))),
    };
    let zh = ["连锁雷电", "冰缚", "爆炎", "眩晕", "吸血", "击退", "引爆", "暴击", "破甲"];
    let ename = ["Chain lightning", "Chill", "Nova", "Stun", "Leech", "Knockback", "Detonate", "Crit", "Pierce"];
    let name = if en { ename[r as usize] } else { zh[r as usize] };
    format!("{name} Lv.{} · {effect} {value}", (v - 1) % 5 + 1)
}

fn item_stats(s: Stack, en: bool) -> String {
    let tr = |zh, eng| if en { eng } else { zh };
    let mut vals: Vec<String> = Vec::new();
    if gear::weapon(s.id) {
        let (hit, reach, cd) = gear::profile(s);
        let range = if reach.is_finite() { format!("{:.0}", reach) } else { tr("不限", "Unlimited").into() };
        vals.extend([format!("{} {hit:.1}", tr("攻击", "Hit")), format!("{} {range}", tr("距离", "Range")), format!("{cd:.2}s")]);
    } else {
        let slot = items::slot(s.id);
        let role = slot_bonus(slot, en);
        if !role.is_empty() { vals.push(role.into()); }
        if matches!(slot, Some(0..=3)) { vals.push(format!("{} {:.0}", tr("护甲", "Armor"), gear::armor(s))); }
    }
    if s.id == 365 { vals.push(format!("{} · {}", tr("固有冰缚 Lv.4", "Innate Chill Lv.4"), affix_name(36, en))); }
    vals.extend(s.roll.mods.into_iter().filter(|&v| v != 0).map(|v| affix_name(v,en)).filter(|v| !v.is_empty()));
    vals.join(" · ")
}

fn skill_lines(skill: crate::skills::Skill, load: &Loadout, en: bool) -> Vec<String> {
    let tr = |zh, english| if en { english } else { zh };
    let cd = skill.cooldown(load);
    let mut lines = if skill.cd > 0. {
        vec![format!("{} ×{:.2} · {} {cd:.2}s / {}", tr("倍率", "Power"), skill.mult, tr("冷却", "Cooldown"), skill.description(en))]
    } else {
        vec![format!("{} ×{:.2} · {} {cd:.2}s/{} / {}", tr("重击倍率", "Heavy power"), skill.mult, tr("间隔", "Delay"), tr("击", "hit"), skill.description(en))]
    };
    for effect in skill.effects(en).split(" · ").filter(|v| !v.is_empty()) {
        let (name, rank) = effect.rsplit_once(' ').map_or((effect, 0), |(a,b)| (a,b.parse().unwrap_or(0)));
        let code = ["连锁雷电","冰缚","爆炎","眩晕","吸血","击退","引爆","暴击","破甲"].iter().position(|&z| z == name)
            .or_else(|| ["Chain","Chill","Nova","Stun","Leech","Knockback","Detonate","Crit","Pierce"].iter().position(|&z| z == name));
        lines.push(match code {
            Some(z) if rank > 0 => format!("{} {}", tr("技能附带","Innate"), affix_name(31 + 5 * z as u8 + rank - 1, en)),
            _ => format!("{} {effect}", tr("技能附带","Innate")),
        });
    }
    lines
}

pub fn details(d: &Island, u: &Ui) {
    let hand = d.bag[56+d.selected];
    let armed = hand.n > 0 && gear::weapon(hand.id);
    summary(d,u);
    let raw = crate::skills::attack(hand.id, true);
    let raid = crate::ruins::at(&d.world, d.player).is_some_and(|r| r.plan.theme.is_some());
    let skill = if raid { raw.in_raid() } else { raw };
    let lines = skill_lines(skill, &Loadout::current(d), d.en);
    let gap = 20.;
    let height = if armed { gap * lines.len() as f32 } else { gap };
    let start = 200. - height / 2.;
    u.text(u.tr("装备明细", "Equipment attributes"), vec2(966., start - 34.), 15, GOLD, 490.);
    u.boxy(Rect::new(716., start - 18., 501., height + 30.), INK);
    if armed {
        u.text(&format!("{} · {}",u.tr("特殊技能","Special"),skill.name(d.en)),vec2(966.,start - 9.),16,GOLD,490.);
        for (i,line) in lines.iter().enumerate() {
            u.text(line,vec2(966.,start + gap * i as f32),15, if i==0 { MINT } else { PAPER },490.);
        }
    } else {
        u.text(u.tr("未手持武器 · 选择快捷栏武器查看技能", "Select a hotbar weapon to see its special skill"),vec2(966.,start),16,MINT,487.);
    }
    for (i,s) in std::iter::once(&hand).chain(&d.gear).enumerate() {
        let y = 211. + i as f32 * 44.;
        if i%2==0 {u.boxy(Rect::new(711.,y-21.,511.,43.),0x205563);}
        if s.n==0 || (i==0 && !armed) {
            let slot = if i==0 {u.tr("手持武器","Weapon")} else {crate::inventory::gear_label(i-1,d.en)};
            u.text(slot, vec2(832., y - 10.), 13, MINT, 110.);
            u.text("—",vec2(966.,y),16,MINT,487.);
            continue;
        }
        let slot = if i == 0 { u.tr("武器", "Weapon") } else { crate::inventory::gear_label(i - 1, d.en) };
        u.text(slot, vec2(832., y - 10.), 13, MINT, 110.);
        u.icon(s.id,vec2(735.,y),37.);
        u.text(&format!("{}  Lv.{}", items::name(s.id,d.en),gear::level(s.id)),vec2(900.,y-9.),15,gear::COLORS[s.roll.grade as usize],145.);
        u.text(&item_stats(*s,d.en),vec2(1044.,y+8.),14,PAPER,340.);
    }
}

#[test]
fn power_excludes_unselected_weapons_and_worn_bonuses() {
    let mut d = Island::default();
    let mut weapon = Stack {
        id: 225,
        n: 1,
        ..Default::default()
    };
    d.bag[57] = weapon;
    assert_eq!(hand_power(d.bag[56 + d.selected]), 0.);
    assert!(!item_stats(weapon, true).contains("inf"));
    let base = hand_power(weapon);
    weapon.roll.mods[0] = 5;
    assert!(hand_power(weapon) > base);
    d.gear[0] = Stack {
        id: 40,
        n: 1,
        roll: weapon.roll,
        ..Default::default()
    };
    d.selected = 1;
    assert_eq!(hand_power(d.bag[56 + d.selected]), base);
    assert_eq!(
        hand_power(Stack {
            id: 30,
            n: 1,
            ..Default::default()
        }),
        0.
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

#[test]
fn detail_descriptions_cover_every_affix_in_both_languages() {
    for en in [false, true] {
        let s = Stack { id: 238, n: 1, roll: gear::Roll { grade: 4, mods: [10, 66, 70] }, ..Default::default() };
        let text = item_stats(s, en);
        assert!(text.contains("49.4") && text.contains("25%") && text.contains("20%"), "{text}");
        let fast = Stack { id: 238, roll: gear::Roll { grade: 4, mods: [15, 10, 15] }, ..s };
        assert!(item_stats(fast, en).contains("12.5%"));
        for v in 1..=75 {
            assert!(!affix_name(v, en).is_empty());
            if (v - 1) % 5 != 0 { assert!(affix_name(v, en).contains("Lv.")); }
        }
        for id in (222..=241).chain(360..=365) {
            let skill = crate::skills::attack(id, true);
            let d = Island { en, ..Default::default() };
            let lines = skill_lines(skill, &Loadout::current(&d), en);
            assert!((2..=3).contains(&lines.len()), "{id}");
            assert!(lines[0].contains(&format!("×{:.2}",skill.mult)), "{id}");
            for effect in skill.effects(en).split(" · ") {
                let name = effect.trim_end_matches(|c: char| c.is_ascii_digit()).trim();
                assert!(lines.iter().any(|l| l.contains(name)), "{id} {effect} {lines:?}");
            }
        }
        for id in [40,44,27,28,29] {
            let s = Stack {id,n:1,..Default::default()};
            let text = item_stats(s,en);
            assert!(!text.is_empty());
            if id == 40 { assert!(text.contains(&format!("{} {:.0}", if en { "Armor" } else { "护甲" }, gear::armor(s))), "{text} {id}"); }
            if id == 44 {
                let label = format!("{} {:.0}", if en { "Armor" } else { "护甲" }, gear::armor(s));
                assert!(text.contains(&label), "item=44 en={en} n={} armor={} text={text}", s.n, gear::armor(s));
            }
            if id == 27 { assert!(text.contains("18%"), "id={id} text={text}"); }
            if id == 28 { assert!(text.contains("12%"), "id={id} text={text}"); }
            if id == 29 { assert!(text.contains("25%"), "id={id} text={text}"); }
        }
    }
}
