//! 选择记在 Inventory.page（全表选中索引），不写进世界；绘制和点击共用几何与配方顺序。
use super::*;
use crate::ui::{GOLD, INK, MINT, PAPER, Ui};
const CARD: u32 = 0x194656;
const DARK: u32 = 0x0d2938;
const MUTED: u32 = 0x94b9bb;
const CORAL: u32 = 0xffac91;
const ROWS: usize = 10;
const PREV: Rect = Rect::new(58., 589., 92., 40.);
const NEXT: Rect = Rect::new(282., 589., 92., 40.);
const ONE: Rect = Rect::new(412., 578., 168., 48.);
const MAX: Rect = Rect::new(590., 578., 196., 48.);
const LOG: Rect = Rect::new(1068., 116., 148., 50.);
const TAKE: Rect = Rect::new(834., 578., 382., 48.);
pub fn close() -> Rect {
    Rect::new(1112., 38., 120., 42.)
}
fn row(i: usize) -> Rect {
    Rect::new(58., 140. + 44. * i as f32, 316., 41.)
}
fn cell(i: usize) -> Rect {
    Rect::new(
        834. + 195. * (i % 2) as f32,
        222. + 116. * (i / 2) as f32,
        187.,
        108.,
    )
}
fn menu(mode: Mode) -> Vec<Recipe> {
    stove_recipes()
        .into_iter()
        .filter(|r| food::oven(r.out) == matches!(mode, Mode::Oven(_)))
        .collect()
}
fn time(seconds: f64) -> String {
    let t = seconds.ceil() as u64;
    format!("{}:{:02}", t / 60, t % 60)
}
fn tr<'a>(en: bool, zh: &'a str, eng: &'a str) -> &'a str {
    if en { eng } else { zh }
}
pub fn input(d: &mut Island, mode: Mode, page: &mut usize, c: &Controls) -> Option<String> {
    let p = station(d, mode)?;
    let recipes = menu(mode);
    let end = recipes.len().checked_sub(1)?;
    *page = (*page).min(end);
    let start = *page / ROWS * ROWS;
    let click = |r: Rect| c.pressed && r.contains(c.pointer);
    if click(PREV) || c.wheel > 0. {
        if start >= ROWS {
            *page = start - ROWS;
        }
        return None;
    }
    if click(NEXT) || c.wheel < 0. {
        if start + ROWS <= end {
            *page = start + ROWS;
        }
        return None;
    }
    if !c.pressed {
        return None;
    }
    let en = d.en;
    if let Some(i) = (0..ROWS).find(|&i| click(row(i)) && start + i <= end) {
        *page = start + i;
        return None;
    }
    if click(LOG) {
        return Some(
            if fuel(d, p) {
                tr(en, "已添木材 · 火力 +5:00", "Added wood · +5:00")
            } else {
                tr(en, "需要木材 × 1", "Need 1 wood")
            }
            .into(),
        );
    }
    if click(ONE) || click(MAX) {
        let r = &recipes[*page];
        if !unlocked(d, r.out) {
            return Some(
                tr(
                    en,
                    "先向村庄厨师学习这道菜",
                    "Learn this recipe from a village chef",
                )
                .into(),
            );
        }
        if find(d, p).is_some_and(|s| s.total() == CAP || s.slot(r.out).is_none()) {
            return Some(
                tr(
                    en,
                    "烤位或容量已满，请先领取成品",
                    "Full · collect finished items first",
                )
                .into(),
            );
        }
        let n = if click(ONE) { 1 } else { available(d, p, r) };
        if !queue(d, p, r, n) {
            return Some(tr(en, "原料不足", "Missing ingredients").into());
        }
        let note = if display(d, p).0 {
            if r.out == CHARCOAL {
                tr(en, "开始烧炭", "Making charcoal")
            } else {
                tr(en, "开始烹饪", "Cooking")
            }
        } else {
            tr(en, "已放入 · 请添木材", "Loaded · add wood")
        };
        return Some(format!("{note} · {} × {n}", items::name(r.out, en)));
    }
    let slot = (0..SLOTS).find(|&i| click(cell(i)));
    if click(TAKE) || slot.is_some() {
        let ready = find(d, p).is_some_and(|s| {
            s.slots.iter().enumerate().any(|(i, b)| {
                slot.is_none_or(|j| j == i) && b.as_ref().is_some_and(|v| v.ready > 0)
            })
        });
        if !ready {
            return Some(tr(en, "还没有成品", "Nothing cooked yet").into());
        }
        let n = collect(d, p, slot);
        return Some(if n > 0 {
            format!("{} × {n}", tr(en, "已领取", "Collected"))
        } else {
            tr(
                en,
                "背包已满，成品保留在炉内",
                "Bag full · finished items kept",
            )
            .into()
        });
    }
    None
}
fn action(u: &Ui, r: Rect, s: &str, enabled: bool) {
    if enabled {
        u.button(r, s, true);
    } else {
        u.boxy(r, DARK);
        u.text(s, r.center(), 18, MUTED, r.w - 12.);
    }
}
fn list(d: &Island, recipes: &[Recipe], selected: usize, u: &Ui) {
    let page = selected / ROWS;
    let pages = recipes.len().div_ceil(ROWS);
    let known = recipes.iter().filter(|r| unlocked(d, r.out)).count();
    u.text(
        &format!(
            "{}   {known} / {}",
            u.tr("可用配方", "Recipes known"),
            recipes.len()
        ),
        vec2(216., 117.),
        20,
        GOLD,
        308.,
    );
    for (i, r) in recipes.iter().skip(page * ROWS).take(ROWS).enumerate() {
        let a = row(i);
        let sel = i == selected % ROWS;
        let open = unlocked(d, r.out);
        u.boxy(
            a,
            if sel {
                PAPER
            } else if a.contains(u.cursor) {
                0x296677
            } else {
                INK
            },
        );
        let color = if sel {
            INK
        } else if !open {
            MUTED
        } else {
            PAPER
        };
        let y = a.center().y;
        u.icon(r.out, vec2(82., y), 34.);
        u.text(items::name(r.out, u.en), vec2(190., y), 18, color, 173.);
        let status = if open {
            time(seconds(r.out))
        } else {
            u.tr("未学", "Locked").into()
        };
        u.text(
            &status,
            vec2(326., y),
            16,
            if sel {
                INK
            } else if open {
                MINT
            } else {
                MUTED
            },
            73.,
        );
    }
    action(u, PREV, u.tr("上一页", "Prev"), page > 0);
    action(u, NEXT, u.tr("下一页", "Next"), page + 1 < pages);
    u.text(
        &format!("{} / {pages}", page + 1),
        vec2(216., 609.),
        18,
        PAPER,
        116.,
    );
}
fn detail(d: &Island, p: Vec2, r: &Recipe, u: &Ui) {
    let open = unlocked(d, r.out);
    u.boxy(Rect::new(412., 108., 374., 102.), DARK);
    u.icon(r.out, vec2(462., 159.), 82.);
    u.text(items::name(r.out, u.en), vec2(644., 142.), 26, GOLD, 254.);
    u.text(
        &format!(
            "{}   {}",
            u.tr("每份用时", "Per serving"),
            time(seconds(r.out))
        ),
        vec2(644., 180.),
        18,
        PAPER,
        250.,
    );
    let hint = if r.out == CHARCOAL {
        u.tr(
            "工业材料，不可食用 · 木材作原料，另需添柴供火",
            "Industrial material, not edible · Add fuel separately from the wood you load",
        )
        .to_owned()
    } else {
        food::hint(r.out, d.id, u.en)
    };
    // 回复、制作时间、果冰/炖梨特效各占一行，避免双语长提示被压得太小。
    let lines = hint.split(" · ");
    let top = if lines.clone().count() > 2 {
        222.
    } else {
        233.
    };
    for (i, line) in lines.enumerate() {
        let color = [MINT, PAPER, 0x99e9ff][i.min(2)];
        u.text(line, vec2(599., top + i as f32 * 23.), 16, color, 378.);
    }
    u.text(
        u.tr(
            "原料                 持有 / 所需",
            "Ingredients                 Have / Need",
        ),
        vec2(599., 296.),
        18,
        GOLD,
        366.,
    );
    for (i, &(id, n)) in r.cost.iter().enumerate() {
        let a = Rect::new(412., 315. + 42. * i as f32, 374., 40.);
        let y = a.center().y;
        u.boxy(a, INK);
        u.icon(id, vec2(438., y), 33.);
        u.text(items::name(id, u.en), vec2(542., y), 17, PAPER, 164.);
        let have = items::count(&d.bag, id);
        u.text(
            &format!("{have} / {n}"),
            vec2(705., y),
            18,
            if have >= n || d.rules.creative() {
                MINT
            } else {
                CORAL
            },
            142.,
        );
    }
    let n = available(d, p, r);
    let note = if !open {
        u.tr(
            "向村庄厨师学习后可制作",
            "Learn this dish from a village chef",
        )
    } else if d.rules.creative() {
        u.tr("创造模式 · 不消耗材料", "Creative · no materials spent")
    } else if find(d, p).is_some_and(|s| s.total() == CAP || s.slot(r.out).is_none()) {
        u.tr("炉内已满，先领取成品", "Full · collect finished items")
    } else if n == 0 {
        u.tr("背包原料不足", "Missing ingredients")
    } else {
        u.tr("可先放原料，稍后添木材", "Load now or add wood first")
    };
    u.text(
        note,
        vec2(599., 550.),
        17,
        if n > 0 { MINT } else { CORAL },
        370.,
    );
    action(u, ONE, u.tr("放入 1 份", "Load one"), n > 0);
    action(u, MAX, &format!("{} × {n}", u.tr("最多", "Max")), n > 0);
}
fn tray(s: &Stove, i: usize, u: &Ui) {
    let a = cell(i);
    let x = a.x;
    let y = a.y;
    let Some(b) = &s.slots[i] else {
        u.boxy(a, DARK);
        u.text(
            &format!("{} 0{}", u.tr("空位", "Empty"), i + 1),
            a.center(),
            17,
            MUTED,
            152.,
        );
        return;
    };
    let hover = b.ready > 0 && a.contains(u.cursor);
    u.boxy(a, if hover { 0x287369 } else { INK });
    u.icon(b.id, vec2(x + 26., y + 25.), 40.);
    u.text(
        items::name(b.id, u.en),
        vec2(x + 115., y + 24.),
        17,
        PAPER,
        126.,
    );
    let line = if b.queued == 0 {
        u.tr("已完成", "Finished").into()
    } else {
        format!(
            "{} ×{}   {}",
            if s.lit() {
                if b.id == CHARCOAL {
                    u.tr("烧炭", "Charring")
                } else {
                    u.tr("烹饪", "Cooking")
                }
            } else {
                u.tr("缺木材", "Paused")
            },
            b.queued,
            time(b.duration() - b.elapsed)
        )
    };
    u.text(
        &line,
        vec2(x + 94., y + 55.),
        16,
        if b.queued > 0 && !s.lit() {
            CORAL
        } else {
            MINT
        },
        166.,
    );
    let v = if b.queued == 0 {
        1.
    } else {
        (b.elapsed / b.duration()) as f32
    };
    draw_rectangle(x + 12., y + 69., 163., 6., Color::from_hex(DARK));
    draw_rectangle(
        x + 12.,
        y + 69.,
        163. * v,
        6.,
        Color::from_hex(if b.queued == 0 { MINT } else { GOLD }),
    );
    u.text(
        &format!("{} × {}", u.tr("领取", "Collect"), b.ready),
        vec2(x + 94., y + 91.),
        16,
        if b.ready > 0 { GOLD } else { MUTED },
        165.,
    );
}
fn fire(d: &Island, s: &Stove, u: &Ui) {
    u.icon(WOOD, vec2(861., 141.), 49.);
    let n = items::count(&d.bag, WOOD);
    u.text(
        &format!("{} × {n}", u.tr("木材", "Wood")),
        vec2(968., 123.),
        18,
        PAPER,
        151.,
    );
    u.text(
        &format!("{}  {}", u.tr("剩余", "Fuel"), time(s.fuel)),
        vec2(968., 156.),
        18,
        GOLD,
        158.,
    );
    action(
        u,
        LOG,
        u.tr("添木材 +5:00", "Add +5:00"),
        n > 0 || d.rules.creative(),
    );
    let status = if s.lit() {
        u.tr("烹饪中", "Cooking")
    } else if s.batches().any(|b| b.queued > 0) {
        u.tr("缺木材 · 暂停", "Paused · add wood")
    } else {
        u.tr("空闲 · 不耗火力", "Idle · fuel saved")
    };
    u.text(
        status,
        vec2(950., 196.),
        18,
        if s.lit() { GOLD } else { MINT },
        220.,
    );
    u.text(
        &format!("{}   {} / {CAP}", u.tr("容量", "Used"), s.total()),
        vec2(1140., 196.),
        18,
        PAPER,
        150.,
    );
    for i in 0..SLOTS {
        tray(s, i, u);
    }
    let ready: u32 = s.batches().map(|b| b.ready).sum();
    action(
        u,
        TAKE,
        &format!("{} × {ready}", u.tr("领取全部成品", "Collect all")),
        ready > 0,
    );
}
pub fn draw(d: &Island, mode: Mode, page: usize, u: &Ui) {
    let Some(p) = station(d, mode) else {
        return;
    };
    let recipes = menu(mode);
    let selected = page.min(recipes.len().saturating_sub(1));
    let Some(recipe) = recipes.get(selected) else {
        return;
    };
    crate::viewport::veil(Color::new(0.01, 0.08, 0.12, 0.72));
    u.boxy(Rect::new(26., 20., 1228., 680.), INK);
    let oven = matches!(mode, Mode::Oven(_));
    u.icon(if oven { OVEN } else { 62 }, vec2(77., 58.), 58.);
    u.text(
        if oven {
            u.tr("烤箱料理", "Oven kitchen")
        } else {
            u.tr("篝火料理", "Camp kitchen")
        },
        vec2(210., 58.),
        27,
        GOLD,
        209.,
    );
    u.text(
        if oven {
            u.tr(
                "多种原料搭配 · 向厨师学习新菜谱",
                "Combine ingredients · learn recipes from the chef",
            )
        } else {
            u.tr(
                "单种原料 · 无需学习 · 第 2 页可烧木炭",
                "One ingredient · no unlock needed · Charcoal on page 2",
            )
        },
        vec2(682., 58.),
        19,
        MINT,
        680.,
    );
    u.button(close(), u.gesture("关闭 Esc", "Close Esc", "关闭", "Close"), false);
    for (x, w) in [(44., 344.), (396., 406.), (810., 426.)] {
        u.boxy(Rect::new(x, 94., w, 550.), CARD);
    }
    list(d, &recipes, selected, u);
    detail(d, p, recipe, u);
    fire(d, find(d, p).unwrap_or(&Stove::new(p)), u);
    u.text(u.gesture("滚轮翻页 · 六格同时烹饪，同格逐份完成 · 点击烤位领取成品 · 缺木材时保留进度", "Scroll pages · Six parallel slots, one serving at a time per slot · Click a slot to collect · Add wood to resume", "滑动翻页 · 六格同时烹饪，同格逐份完成 · 点按烤位领取成品 · 缺木材时保留进度", "Swipe for pages · Six parallel slots, one serving at a time per slot · Tap a slot to collect · Add wood to resume"),vec2(640.,672.),17,MINT,1160.);
}
