//! 单件详情直接读取格子的 Stack，不从物品编号重掷。仅配方用 n=0 表示尚未生成。
use super::{DEEP, GOLD, INK, Island, MINT, PAPER, Stack, Ui, gear_label, items, tr};
use crate::{combat, gear};
use macroquad::prelude::*;

const WIDTH: f32 = 316.;
const GAP: f32 = 9.;
const MUTED: u32 = 0xa1c1ca;

// 绑定格子而非指针，避免鼠标在同一格内移动时窗口抖动。
// 背包优先留出右侧试穿表，仓储和配方在右侧时反向展开。
fn bounds(cell: Rect, height: f32) -> Rect {
    let right = cell.x + cell.w + GAP;
    let left = cell.x - WIDTH - GAP;
    let (x, y) = if cell.y >= 628. {
        (cell.center().x - WIDTH / 2., cell.y - height - 33.)
    } else {
        let x = if right + WIDTH <= 706. || left < GAP {
            right
        } else {
            left
        };
        (x, (cell.y - 8.).min(626. - height))
    };
    let frame = crate::viewport::bounds();
    Rect::new(
        x.clamp(frame.x + GAP, frame.right() - WIDTH - GAP),
        y.clamp(frame.y + GAP, frame.bottom() - height - GAP),
        WIDTH,
        height,
    )
}

struct Details {
    subtitle: String,
    intro: &'static str,
    stats: Vec<String>,
    skill: Vec<(String, u32)>,
    sockets: Vec<(String, u32)>,
}

impl Details {
    fn height(&self) -> f32 {
        118. + (self.stats.len() + self.skill.len() + self.sockets.len()) as f32 * 24.
    }
}

// 预览未生成的武器时只列基准 CD；实物按试穿后的整套装备计算。
fn skill_lines(d: &Island, id: usize, trial: &gear::Loadout, preview: bool) -> Vec<(String, u32)> {
    let en = d.en;
    let skill = crate::skills::attack(id, true);
    let key = if crate::ui::touch_hints() { tr(en, "重击", "Heavy") } else { d.settings.keys.label(crate::input::Bind::Heavy) };
    let mut lines = vec![
        (
            format!("{key}  {}  ·  ×{:.2}", skill.name(en), skill.mult),
            GOLD,
        ),
        (skill.description(en), MINT),
    ];
    let effects = skill.effects(en);
    if !effects.is_empty() {
        lines.push((effects, PAPER));
    }
    if preview {
        lines.push((
            format!("{} {:.2} s", tr(en, "基础冷却", "Base CD"), skill.cd),
            MUTED,
        ));
    } else {
        let (state, tint) = crate::hud::heavy_state(d);
        lines.push((
            format!(
                "{} {:.2} s   ·   {state}",
                tr(en, "实际冷却", "Actual CD"),
                skill.cooldown(trial)
            ),
            tint,
        ));
    }
    lines
}

fn affix(v: u8, en: bool) -> (String, u32) {
    if v == 0 {
        return (
            tr(en, "空槽 · 可在熔炉镶嵌", "Empty · socket at a furnace").into(),
            MUTED,
        );
    }
    let label = gear::label(v, en);
    let rank = (v - 1) % 5 + 1;
    match v {
        11..=15 => (
            format!(
                "{label}  ·  {} -{}%",
                tr(en, "出手间隔与冷却", "Delay & CD"),
                f32::from(rank) * 2.5
            ),
            MINT,
        ),
        31..=35 => (
            format!(
                "{label}  ·  {} {}",
                combat::jumps(rank),
                tr(en, "跳", "jumps")
            ),
            0xffed65,
        ),
        36..=40 => (
            format!("{label}  ·  {:.2} s", combat::chill(rank)),
            0x75f4ff,
        ),
        41..=45 => (
            format!(
                "{label}  ·  {} {:.0} px",
                tr(en, "半径", "Radius"),
                combat::blast(rank)
            ),
            0xff9865,
        ),
        46..=75 => (format!("{label}  ·  {}", gear::proc_desc(v, en)), 0xe3b8ff),
        _ => (label, MINT),
    }
}

fn details(s: Stack, d: &Island) -> Details {
    let en = d.en;
    let text = |zh, english| tr(en, zh, english);
    let preview = s.n == 0;
    // profile/armor 将空堆视为徒手；配方只看普通品质基准，不虚构词条或穿戴结果。
    let item = Stack { n: 1, ..s };
    let mut stats = Vec::new();
    let mut skill = Vec::new();
    let mut level = if preview {
        text("基础预览", "Base preview")
    } else {
        gear::GRADES[s.roll.grade as usize][en as usize]
    }
    .to_owned();
    let intro = if gear::weapon(s.id) {
        let style = combat::style(s.id);
        let (base, range, period) = gear::profile(item);
        level.push_str(&format!("  ·  Lv.{}", gear::level(s.id)));
        if !preview {
            level.push_str(&format!(
                "  ·  {} {}/{}",
                text("重铸", "Reforged"),
                s.reforges,
                gear::REFORGE_LIMIT
            ));
        }
        let reach = if style == 3 {
            text("不限", "Unlimited").into()
        } else {
            format!("{range:.0} px")
        };
        let mut attack = format!("{} {base:.1}", text("基础攻击", "Base hit"));
        let trial = gear::Loadout::current(d).trial(item);
        skill = skill_lines(d, s.id, &trial, preview);
        let mut delay = format!("{period:.2} s");
        if !preview {
            let (hit, _, actual) = trial.strike(d);
            attack.push_str(&format!(
                "   ·   {} {hit:.1}",
                text("手持面板", "Equipped hit")
            ));
            if actual < period {
                delay = format!("{period:.2} → {actual:.2} s");
            }
        }
        stats.push(attack);
        stats.push(format!(
            "{} {reach}   ·   {} {delay}",
            text("距离", "Reach"),
            text("间隔", "Delay")
        ));
        if d.rules.creative() {
            stats.push(text("创造模式 · 命中即击杀", "Creative · one-hit kills").into());
        }
        if !preview {
            stats.push(text("村庄铁匠 → 装备拆解", "Village smith → Salvage").into());
        }
        match s.id {
            360 => text(
                "大刀横斩，半圆内最多击中五名敌人。",
                "Wide sweep · up to five foes.",
            ),
            361 => text(
                "三叉戟直刺，最多贯穿四名敌人。",
                "Triple thrust · up to four foes.",
            ),
            362 => text(
                "镰刃回扫，覆盖身侧与前方。",
                "A broad sweep covering your flanks.",
            ),
            363 => text("弩矢可贯穿两名敌人。", "Bolts pierce up to two foes."),
            364 => text(
                "命中附毒，3 秒内每秒追加 10% 伤害。",
                "Venom · +10% damage each second for 3 s.",
            ),
            365 => text(
                "自带冰缚 IV，重击升至 V。",
                "Innate Chill IV · heavy attacks use V.",
            ),
            _ => [
                text(
                    "挥剑横扫，同时击中前方多名敌人。",
                    "Sweep through enemies in a forward arc.",
                ),
                text(
                    "向前突刺，适合对付排成一线的敌人。",
                    "Thrust through enemies in a line.",
                ),
                text(
                    "向前挥锤，击中扇形区域内的敌人。",
                    "Swing in an arc in front of you.",
                ),
                text(
                    "朝瞄准方向射箭，适合远距离作战。",
                    "Shoot along your aim from a distance.",
                ),
            ][style],
        }
    } else if let Some(slot) = items::slot(s.id) {
        level.push_str(&format!("  ·  {}", gear_label(slot, en)));
        if slot < 4 {
            level.push_str(&format!("  ·  Lv.{}", gear::level(s.id)));
            let mut armor = format!("{} +{:.0}", text("护甲", "Armor"), gear::armor(item));
            if !preview {
                let guard = gear::Loadout::current(d).trial(item).guard(d);
                armor.push_str(&format!(
                    "   ·   {} {:.1}%",
                    text("穿戴后总减伤", "Total hit reduction"),
                    100. - 100. / guard
                ));
            }
            stats.push(armor);
            text(
                "穿戴后抵挡敌人的直接伤害。",
                "Wear to reduce direct damage taken.",
            )
        } else {
            stats.push(
                [
                    text("移动速度 +18%", "Movement speed +18%"),
                    text(
                        "采集产量 +1   ·   饥饿消耗约 -11%",
                        "Gather +1   ·   Hunger drain ~11% less",
                    ),
                    text("渔运加成 +25%", "Fishing luck +25%"),
                ][slot - 4]
                    .into(),
            );
            [
                text(
                    "加快脚步，适合赶路与追击。",
                    "Move faster on long treks and chases.",
                ),
                text(
                    "延缓饥饿，采集时还能多带一份。",
                    "Gather more and stay fed longer.",
                ),
                text(
                    "垂钓时更有机会遇到稀有鱼。",
                    "Improve the odds of a rare catch.",
                ),
            ][slot - 4]
        }
    } else {
        text(
            "在熔炉镶嵌到空槽，同类不可重复。",
            "Socket at a furnace. No duplicates.",
        )
    };
    let sockets = if preview && s.id == 274 {
        vec![(
            text(
                "保留原词条的类型与等级",
                "Keeps the original trait and tier",
            )
            .into(),
            GOLD,
        )]
    } else if preview {
        vec![(
            text(
                "获取时随机生成品质与词条",
                "Quality and traits roll on creation",
            )
            .into(),
            GOLD,
        )]
    } else {
        let count = if s.id == 274 { 1 } else { gear::cap(s) };
        s.roll.mods[..count].iter().map(|&v| affix(v, en)).collect()
    };
    Details {
        subtitle: level,
        intro,
        stats,
        skill,
        sockets,
    }
}

pub(crate) fn draw(d: &Island, u: &Ui, s: Stack, cell: Rect) {
    paint(d, u, s, cell, false);
}

// 地面图标可能位于宽屏额外的可视区，不能按菜单或快捷栏坐标定位。
fn drop_bounds(cell: Rect, height: f32, frame: Rect) -> Rect {
    let x = if cell.right() + GAP + WIDTH <= frame.right() - GAP {
        cell.right() + GAP
    } else {
        cell.x - WIDTH - GAP
    };
    let y = (cell.y - 8.).clamp(frame.y + 68., frame.bottom() - height - 100.);
    Rect::new(x, y, WIDTH, height)
}

pub(crate) fn draw_drop(d: &Island, u: &Ui, s: Stack, cell: Rect) {
    if (0..8).any(|i| crate::hud::cell(i).contains(u.cursor))
        || (0..3).any(|i| crate::hud::button(i).contains(u.cursor))
        || crate::lan::tab().contains(u.cursor)
        || d.settings.show_map && crate::maps::MINI.contains(u.cursor - crate::viewport::corner())
    {
        return;
    }
    paint(d, u, s, cell, true);
}

fn paint(d: &Island, u: &Ui, s: Stack, cell: Rect, ground: bool) {
    let card = details(s, d);
    let tint = if s.n == 0 {
        MINT
    } else {
        gear::COLORS[s.roll.grade as usize]
    };
    let height = card.height();
    let r = if ground {
        drop_bounds(cell, height, crate::viewport::bounds())
    } else {
        bounds(cell, height)
    };
    let x = r.center().x;
    let y = r.y;
    u.boxy(r, tint);
    u.boxy(Rect::new(r.x + 3., y + 3., WIDTH - 6., height - 6.), DEEP);
    let icon = Rect::new(r.x + 12., y + 11., 52., 52.);
    u.boxy(icon, INK);
    u.icon(s.id, icon.center(), 46.);
    gear::badges(s, icon);
    u.text(
        items::name(s.id, d.en),
        vec2(x + 26., y + 26.),
        22,
        tint,
        WIDTH - 92.,
    );
    u.text(
        &card.subtitle,
        vec2(x + 26., y + 50.),
        16,
        MINT,
        WIDTH - 92.,
    );
    u.text(card.intro, vec2(x, y + 81.), 16, PAPER, WIDTH - 28.);
    let mut cy = y + 105.;
    for line in card.stats {
        u.text(&line, vec2(x, cy), 16, GOLD, WIDTH - 28.);
        cy += 24.;
    }
    if !card.skill.is_empty() {
        u.boxy(
            Rect::new(
                r.x + 12.,
                cy - 11.,
                WIDTH - 24.,
                card.skill.len() as f32 * 24.,
            ),
            0x1a4859,
        );
        for (line, color) in card.skill {
            u.text(&line, vec2(x, cy + 1.), 16, color, WIDTH - 36.);
            cy += 24.;
        }
    }
    for (line, color) in card.sockets {
        u.boxy(Rect::new(r.x + 12., cy - 9., WIDTH - 24., 25.), INK);
        u.text(&line, vec2(x, cy + 3.), 16, color, WIDTH - 36.);
        cy += 24.;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        craft::Site,
        inventory::{Cell, Inventory, Mode, ROWS, row},
    };

    fn legendary(id: usize) -> Stack {
        Stack {
            id,
            n: 1,
            reforges: 0,
            roll: gear::Roll {
                grade: 4,
                mods: [5, 35, 40],
            },
        }
    }

    #[test]
    fn bounds_never_cover_the_source_or_the_screen_edge() {
        let slots = (0..64)
            .map(Cell::Bag)
            .chain((0..7).map(Cell::Gear))
            .chain((0..100).map(|i| Cell::Chest(0, i)))
            .map(Cell::rect);
        for cell in slots
            .chain((0..ROWS).map(row))
            .chain((0..8).map(crate::hud::cell))
        {
            for height in [142., 166., 190., 214., 238., 262., 334., 358., 382.] {
                let tip = bounds(cell, height);
                assert!(
                    tip.x >= GAP
                        && tip.y >= GAP
                        && tip.right() <= 1280. - GAP
                        && tip.bottom() <= 720. - GAP
                );
                assert!(!tip.overlaps(&cell));
                if cell.x < 700. && cell.y < 628. {
                    assert!(tip.right() <= 706.)
                }
            }
        }
    }

    #[test]
    fn ground_card_fits_even_when_part_of_drop_is_offscreen() {
        for size in [vec2(1280., 720.), vec2(2560., 1080.), vec2(3840., 2160.)] {
            let frame = crate::viewport::centered(size);
            for x in [frame.x - 40., frame.x, frame.center().x, frame.right() - 1.] {
                for y in [frame.y - 40., frame.center().y, frame.bottom() - 1.] {
                    let cell = Rect::new(x, y, 42., 42.);
                    let tip = drop_bounds(cell, 382., frame);
                    assert!(tip.left() >= frame.left() + GAP && tip.right() <= frame.right() - GAP);
                    assert!(tip.top() >= frame.top() + GAP && tip.bottom() <= frame.bottom() - GAP);
                    assert!(!tip.overlaps(&cell));
                }
            }
        }
    }

    #[test]
    fn hovered_returns_the_exact_instance_and_never_rerolls() {
        let inv = Inventory::default();
        let mut d = Island::default();
        d.world.built.push(Site {
            id: 60,
            p: Vec2::ZERO,
            since: 0.,
            vertical: false,
            chest: vec![Stack::default(); 100],
        });
        for (cell, id) in [
            (Cell::Gear(0), 275),
            (Cell::Bag(56), 241),
            (Cell::Chest(0, 99), 238),
        ] {
            let r = cell.rect();
            assert!(inv.hovered(&d, Mode::Chest(0), r.center()).is_none());
            let s = legendary(id);
            cell.set(&mut d, s);
            let (seen, anchor) = inv.hovered(&d, Mode::Chest(0), r.center()).unwrap();
            assert_eq!(seen, s);
            assert_eq!(anchor, r);
            for en in [false, true] {
                d.en = en;
                let card = details(seen, &d);
                assert!(card.subtitle.contains(gear::GRADES[4][en as usize]));
                assert_eq!(card.sockets.len(), 3);
                assert!(card.sockets[0].0.contains("+20%"));
                assert!(card.sockets[1].0.contains("3 "));
                assert!(card.sockets[2].0.contains("1.27 s"));
                if id == 241 {
                    assert!(card.stats[1].contains(tr(en, "不限", "Unlimited")));
                }
                if id == 275 {
                    assert!(card.stats[0].contains("+16"));
                }
                assert_eq!(cell.get(&d), s);
            }
        }
    }

    #[test]
    fn forge_reuses_selected_gear_and_rune_but_not_recipe_rows() {
        let mut d = Island::default();
        d.bag[2] = legendary(238);
        d.bag[3] = Stack {
            id: 274,
            n: 1,
            reforges: 0,
            roll: gear::Roll {
                grade: 4,
                mods: [45, 0, 0],
            },
        };
        let inv = Inventory {
            forge: true,
            target: Some(2),
            rune: Some(3),
            ..Default::default()
        };
        for (i, y) in [(2, 179.), (3, 552.)] {
            let (item, label) = inv.hovered(&d, Mode::Furnace(0), vec2(966., y)).unwrap();
            assert_eq!(item, d.bag[i]);
            assert!(!bounds(label, 238.).overlaps(&label));
        }
        assert!(inv.hovered(&d, Mode::Furnace(0), row(1).center()).is_none());
    }

    #[test]
    fn recipe_has_real_base_stats_and_no_fictional_affixes() {
        let d = Island::default();
        let inv = Inventory {
            category: 2,
            ..Default::default()
        };
        let (s, _) = inv.hovered(&d, Mode::Bench, row(0).center()).unwrap();
        assert!(gear::weapon(s.id));
        assert_eq!(s.n, 0);
        let card = details(s, &d);
        let base = gear::profile(Stack { n: 1, ..s }).0;
        assert!(card.stats[0].contains(&format!("{base:.1}")));
        assert!(
            crate::catalog::describe(s, &d)
                .1
                .contains(&format!("{base:.1}"))
        );
        assert!(card.sockets[0].0.contains("随机"));
    }

    #[test]
    fn skills_follow_trial_loadout_and_shared_timer_in_both_languages() {
        let mut d = Island {
            time: 10.,
            heavy_until: 12.25,
            ..Default::default()
        };
        for en in [false, true] {
            d.en = en;
            for id in (0..items::LIMIT).filter(|&id| gear::weapon(id)) {
                let mut item = legendary(id);
                item.roll.mods = [15, 60, 75];
                let skill = crate::skills::attack(id, true);
                let card = details(item, &d);
                let cd = skill.cooldown(&gear::Loadout::current(&d).trial(item));
                let base = gear::profile(item).2;
                let actual = gear::Loadout::current(&d).trial(item).strike(&d).2;
                assert!(card.stats[1].contains(&format!("{base:.2} → {actual:.2} s")));
                assert!(card.skill[0].0.contains(skill.name(en)));
                assert_eq!(card.skill[1].0, skill.description(en));
                assert_eq!(card.skill[2].0, skill.effects(en));
                assert!(card.skill[3].0.contains(&format!("{cd:.2} s")));
                assert!(card.skill[3].0.contains("2.3 s"));
                assert!(card.stats.last().unwrap().contains(tr(en, "村庄铁匠 → 装备拆解", "Village smith → Salvage")));
                assert!(card.height() <= 358.);
                let preview = details(
                    Stack {
                        id,
                        ..Default::default()
                    },
                    &d,
                );
                assert_eq!(
                    preview.skill[3].0,
                    format!("{} {:.2} s", tr(en, "基础冷却", "Base CD"), skill.cd)
                );
            }
        }
    }

    #[test]
    fn all_equipment_and_runes_have_bilingual_descriptions() {
        let mut d = Island::default();
        for en in [false, true] {
            d.en = en;
            for id in (0..items::LIMIT).filter(|&id| gear::equipment(id)) {
                let s = legendary(id);
                let card = details(s, &d);
                assert!(!card.intro.is_empty() && !card.stats.is_empty());
                assert_eq!(card.sockets.len(), gear::cap(s));
                if gear::weapon(id) {
                    let expected = gear::Loadout::current(&d).trial(s).strike(&d).0;
                    assert!(card.stats[0].contains(&format!("{expected:.1}")));
                }
            }
            for v in 1..=75 {
                let s = Stack {
                    id: 274,
                    n: 1,
                    reforges: 0,
                    roll: gear::Roll {
                        grade: (v - 1) % 5,
                        mods: [v, 0, 0],
                    },
                };
                let card = details(s, &d);
                assert_eq!(card.sockets.len(), 1);
                assert!(card.sockets[0].0.starts_with(&gear::label(v, en)));
                if v >= 46 {
                    let effect = gear::proc_desc(v, en);
                    assert!(!effect.is_empty() && card.sockets[0].0.ends_with(&effect));
                }
            }
            assert_eq!(
                details(
                    Stack {
                        id: 40,
                        n: 1,
                        ..Default::default()
                    },
                    &d
                )
                .sockets[0]
                    .1,
                MUTED
            );
        }
    }
}
