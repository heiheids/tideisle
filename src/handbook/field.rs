//! 配装页直接读取当前穿戴和快捷栏，不读取背包里未装备的词条。
use super::*;
use crate::{combat, gear};
pub(super) fn ids(tab: usize) -> [usize; 4] {
    if tab >= 15
        && let Some(pages) = super::chapter(tab)
    {
        return pages[0].map(|t| t.0);
    }
    if tab >= 13 {
        return almanac::PAGES[tab - 13].map(|t| t.0);
    }
    if tab == 12 {
        return [281, 282, 283, 284];
    }
    if tab == routes::TAB {
        routes::IDS
    } else if tab == rewards::TAB {
        rewards::IDS
    } else if tab == 8 {
        [274, 223, 225, 224]
    } else {
        [26, 273, 222, 230]
    }
}

// 未激活时按一阶展示效果，和真实配装用不同的标签区分。
fn effect(i: usize, level: u8, en: bool) -> String {
    let r = level.max(1);
    let n = match i {
        0 => format!("{}", combat::jumps(r)),
        1 => format!("{:.2}", combat::chill(r)),
        _ => format!("{:.0}", combat::blast(r)),
    };
    let unit = if en {
        ["hops", "s", "px"]
    } else {
        ["次跳跃", "秒", "像素半径"]
    };
    let tag = match (en, level) {
        (true, 0) => "Inactive · Tier 1 example".into(),
        (false, 0) => "未激活 · 一阶示例".into(),
        (true, _) => format!("Active · Tier {r}"),
        _ => format!("已激活 · {r} 阶"),
    };
    if i == 0 {
        let first = combat::arc_percent(r, 0);
        let noun = if combat::jumps(r) == 1 { "hop" } else { "hops" };
        return if en {
            format!("{tag} / {n} {noun} · first {first}%")
        } else {
            format!("{tag} / {n} 次跳跃 · 首跳 {first}%")
        };
    }
    format!("{tag}   /   {n} {}", unit[i])
}
pub(super) fn draw(tab: usize, d: &Island, u: &Ui) {
    if tab >= 13 {
        return almanac::draw(tab - 13, u);
    }
    if tab == 12 {
        for (j,(zh,en,desc,eng)) in [
 ("找到村庄","Find a village","发现村庄后可自行在海图标记。靠近村民，右键交谈。祭祀日到访可获祝福，每村的祭期和祝福固定。","Pin villages on your chart as you find them. Right-click a villager nearby. Visit on ritual days for a blessing."),
 ("买入与卖出","Trading","左键一件，Shift＋左键一组。屠夫卖动物笼，收售皮毛和肉。满好感买七折、卖 110%。","Click for one, Shift-click for a stack. Butchers sell animals and trade pelts and meat. Max favor: −30% / +10%."),
 ("赶集日","Market days","从第 3 天起，每隔四天农民、矿工、铁匠可能带来限量补给。每日零点换货，全岛共享。","From day 3, every fourth day may bring rare provisions. Stock is shared and resets at midnight."),
 ("渔夫的星潮钓竿","Starlure rod","只有渔夫偶尔出售。行情半日一变，常来看看。它能提升渔运和控线能力，仍需看准季节和时段。","Fishers alone sometimes sell this rod. Prices shift twice daily. Better luck and control still require the right season.")
 ].into_iter().enumerate(){let r=tip(j);u.boxy(r,if r.contains(u.cursor){0x317785}else{0x205563});u.icon(281+j,vec2(224.,r.y+51.),65.);u.text(u.tr(zh,en),vec2(428.,r.y+28.),21,GOLD,308.);u.text(&crate::ui::guide_text(u.tr(desc,eng)),vec2(679.,r.y+69.),18,PAPER,793.);u.text(u.tr("查看特供 >","Special >"),vec2(1024.,r.y+28.),15,MINT,126.);}
        return;
    }
    if tab == routes::TAB {
        return routes::draw(d, u);
    }
    if tab == rewards::TAB {
        return rewards::draw(d, u);
    }
    let levels = gear::Loadout::current(d).elements();
    let key = if crate::ui::touch_hints() {
        u.tr("「拾取」", "Gather")
    } else {
        d.settings.keys.label(crate::input::Bind::Action)
    };
    let pickup = if d.en {
        format!("Hold {key} near your personal drop. It disappears after 10 minutes.")
    } else {
        format!("装备落在脚边，只有你能看到。靠近按住 {key} 拾取，10 分钟后消失。")
    };
    let used = if tab == 9 {
        crate::ruins::at(&d.world, d.player).map(|r| r.used_facilities(d))
    } else {
        None
    };
    let cards = if tab == 8 {
        [
            (
                "组合词条",
                "Mix elements",
                "同种元素只取最高阶，不同元素可同时触发。换下手持武器后，记得检查哪些效果还在。",
                "Only the highest tier per element counts. Different elements work together. Check again after swapping weapons.",
            ),
            (
                "连锁雷电 · 分散敌群",
                "Lightning · scattered foes",
                "电弧跳向附近未命中的敌人，每跳伤害倍率降低 10 个百分点。隔墙或相距过远会中断。",
                "Bolts seek unhit foes, losing 10 percentage points per hop. Walls and gaps break the chain.",
            ),
            (
                "冰缚 · 保持距离",
                "Chill · keep your distance",
                "敌人移速降至原来的 42%，仍能出招。多人命中保留最晚结束时间，不累加时长。",
                "Foes move at 42% speed but can attack. Only the latest expiry counts, even in co-op.",
            ),
            (
                "爆炎 · 密集敌群",
                "Nova · tight groups",
                "爆炎只在主目标处触发。与普通溅射重叠时取较高伤害，雷电不会再命中同一目标。",
                "Only the main hit explodes. Nova and splash use the higher damage. Bolts skip foes already hit.",
            ),
        ]
    } else {
        [
            (
                "进出遗迹",
                "Gates & routes",
                "海图悬停查看首领等级：中圈 9 级，外圈 12 级。靠近青色石门，右键进入。",
                "Hover on the chart for boss levels: mid 9, outer 12. Right-click a teal gate up close.",
            ),
            (
                "绿十字 · 疗愈泉",
                "Green cross · Spring",
                "每人每轮一次。右键十字加35生命或水滴补满水，已满不消耗。也可留到开匣拾完后，在匣旁右键回石门。",
                "Once per hero: right-click +35 HP or refill water. Or save it: loot the vault, then RMB there to return to gate.",
            ),
            (
                "观察首领节奏",
                "Read the boss",
                "首领起手就是大招。红圈亮起时命中可打断。12 级首领只蓄力 0.1 秒，提前移动比等红圈更稳妥。",
                "Bosses open with an ultimate. Hit during the warning to interrupt. Lv12 gives just 0.1 s, so move early.",
            ),
            (
                "橙菱形 · 宝匣",
                "Orange diamond · Vault",
                "引开守卫后右键。每人得装备和一枚与地牢同级的群系符石，三级必得Ⅲ级。晶簇匣每四轮另赠矿物。",
                "Lure guards, right-click for gear and one rune matching dungeon tier (I–III). Extra ore once per 4 runs.",
            ),
        ]
    };
    for (i, (zh, en, z, e)) in cards.into_iter().enumerate() {
        let r = tip(i);
        u.boxy(
            r,
            if r.contains(u.cursor) {
                0x317785
            } else {
                0x205563
            },
        );
        let p = vec2(224., r.y + 51.);
        match (tab, i) {
            (9, 1) => {
                draw_rectangle(p.x - 24., p.y - 7., 48., 14., Color::from_hex(MINT));
                draw_rectangle(p.x - 7., p.y - 24., 14., 48., Color::from_hex(MINT));
            }
            (9, 3) => draw_poly(p.x, p.y, 4, 26., 0., Color::from_hex(0xff9b61)),
            _ => u.icon(ids(tab)[i], p, 65.),
        }
        u.text(u.tr(zh, en), vec2(411., r.y + 29.), 21, GOLD, 270.);
        if tab == 8 && i > 0 {
            let rank = levels[i - 1];
            u.text(
                &effect(i - 1, rank, d.en),
                vec2(760., r.y + 29.),
                17,
                if rank > 0 { MINT } else { PAPER },
                385.,
            );
        }
        u.text(
            u.tr("查看物品  >", "Item  >"),
            vec2(1026., r.y + 28.),
            15,
            MINT,
            128.,
        );
        if tab == 9 {
            // 规则和建议分行，避免英文在单行内过度缩小。
            let hint = match i {
                0=>u.tr("白点是你，金点是出口。右键金色石门返回；离开门边保护区才能攻击。","White marks you. Right-click the gold gate to exit. Leave its safe zone to attack."),
                1=>u.tr("青菱形为回程匣，地图可比较路程。全队离开满 10 分钟后再进，地牢重置。","Cyan diamond: compare return routes. Re-enter after 10 min with all out to reset."),
                2=>u.tr("大地图悬停首领厅可看前摇与连招。外圈首领前摇仅 0.1 秒，提前留出退路。", "Hover Boss hall for moves. Outer bosses wind up in 0.1s; leave room to dodge."),
                _=>pickup.as_str(),
            };
            if let Some((spring, vault)) = used {
                let state = match i {
                    1 if spring => u.tr("本轮 · 已使用", "This run · Used"),
                    1 => u.tr("本轮 · 尚未使用", "This run · Unused"),
                    3 if vault && !spring => u.tr("本轮 · 查看青色回程匣", "See cyan return vault"),
                    3 if vault => u.tr("本轮 · 已开匣", "This run · Opened"),
                    3 => u.tr("本轮 · 尚未开匣", "This run · Unopened"),
                    _ => "",
                };
                if !state.is_empty() {
                    u.text(state, vec2(760., r.y + 29.), 17, MINT, 385.);
                }
            }
            u.text(
                &crate::ui::guide_text(u.tr(z, e)),
                vec2(679., r.y + 56.),
                18,
                PAPER,
                793.,
            );
            u.text(
                &crate::ui::guide_text(hint),
                vec2(679., r.y + 81.),
                17,
                MINT,
                793.,
            );
        } else {
            u.text(
                &crate::ui::guide_text(u.tr(z, e)),
                vec2(679., r.y + 69.),
                18,
                PAPER,
                793.,
            );
        }
    }
}
#[test]
fn active_and_example_are_distinct() {
    assert!(effect(0, 0, false).contains("未激活"));
    assert!(effect(0, 5, false).contains("3 次跳跃 · 首跳 64%"));
    assert!(effect(0, 2, true).contains("1 hop · first 52%"));
    assert!(effect(1, 5, true).contains("1.27 s"));
    assert!(effect(2, 5, true).contains("112 px"));
}
#[test]
fn cards_link_to_items() {
    for page in [8, 9, rewards::TAB, routes::TAB] {
        for (i, id) in ids(page).into_iter().enumerate() {
            let mut b = Book::default();
            for r in [tab(page), tip(i)] {
                b.update(&Controls {
                    pointer: r.center(),
                    pressed: true,
                    ..Default::default()
                });
            }
            assert_eq!((b.tab, b.id), (ITEMS, id));
            assert!(id < items::LIMIT);
        }
    }
}
