//! 机床直接从背包扣料，不向自动线投料。配方序号沿用存档中的工作站 4 顺序，
//! 不随材料是否充足重排，以便连续制作，也保证联机房主与访客点中同一张卡。
use super::*;
use std::sync::LazyLock;

static PARTS: LazyLock<Vec<Recipe>> = LazyLock::new(|| items::recipes(4));
const PAGE: usize = 18;
const SELECT: Rect = Rect::new(450., 108., 781., 505.);
const MAKE: Rect = Rect::new(805., 480., 418., 51.);

fn cell(slot: usize) -> Rect {
    Rect::new(
        457. + (slot % 2) as f32 * 168.,
        148. + (slot / 2) as f32 * 48.,
        164.,
        44.,
    )
}

fn page(index: usize) -> std::ops::Range<usize> {
    let start = index / PAGE * PAGE;
    start..start.saturating_add(PAGE).min(PARTS.len())
}

fn ready(r: &Recipe, bag: &[Stack], free: bool) -> bool {
    if free {
        items::fits(bag, r.out, r.n)
    } else {
        r.can(bag)
    }
}

pub(super) fn update(m: &mut Unit, bag: &mut [Stack], c: &Controls, free: bool) {
    let Some(r) = PARTS.get(m.recipe) else { return };
    // 点击帧不叠加滚轮事件，避免连滚时制作了别的配方。
    if c.pressed {
        if MAKE.contains(c.pointer) {
            let made = if free {
                items::add(bag, r.out, r.n)
            } else {
                r.make(bag)
            };
            if made {
                m.work_ticks = 3;
            }
        } else if let Some(i) = page(m.recipe).find(|i| cell(i % PAGE).contains(c.pointer)) {
            m.recipe = i;
        }
    } else if c.wheel != 0. && SELECT.contains(c.pointer) {
        let step = if c.wheel > 0. { PARTS.len() - 1 } else { 1 };
        m.recipe = (m.recipe + step) % PARTS.len();
    }
}

pub(super) fn draw(d: &Island, m: &Unit, u: &Ui) {
    let Some(r) = PARTS.get(m.recipe) else { return };
    let free = d.rules.creative();
    u.text(
        &format!(
            "{}   {} / {}",
            u.tr("机床配方", "Recipes"),
            m.recipe + 1,
            PARTS.len()
        ),
        vec2(623., 126.),
        19,
        GOLD,
        320.,
    );
    for i in page(m.recipe) {
        let item = &PARTS[i];
        let tile = cell(i % PAGE);
        let active = m.recipe == i;
        let hot = tile.contains(u.cursor);
        let color = if active {
            GOLD
        } else if hot {
            PAPER
        } else {
            WELL
        };
        u.boxy(tile, color);
        let y = tile.center().y;
        u.icon(item.out, vec2(tile.x + 23., y), 36.);
        let tint = if active || hot {
            INK
        } else if ready(item, &d.bag, free) {
            MINT
        } else {
            PAPER
        };
        u.text(
            items::name(item.out, u.en),
            vec2(tile.x + 101., y),
            16,
            tint,
            111.,
        );
    }
    u.text(
        u.gesture("点击选择  ·  滚轮切换", "Click to select  ·  Scroll to browse", "点按选择  ·  滑动切换", "Tap to select  ·  Swipe to browse"),
        vec2(623., 598.),
        16,
        MINT,
        325.,
    );
    u.icon(r.out, vec2(838., 142.), 56.);
    u.text(
        &format!("{}  ×{}", items::name(r.out, u.en), r.n),
        vec2(1042., 142.),
        23,
        GOLD,
        332.,
    );
    u.text(
        u.tr("所需材料", "Materials"),
        vec2(949., 190.),
        17,
        MINT,
        185.,
    );
    u.text(
        u.tr("持有 / 需要", "Have / Need"),
        vec2(1142., 190.),
        17,
        MINT,
        142.,
    );
    let mut missing = false;
    for (i, &(id, n)) in r.cost.iter().enumerate() {
        let y = 227. + i as f32 * 45.;
        let have = items::count(&d.bag, id);
        let enough = free || have >= n;
        missing |= !enough;
        u.boxy(Rect::new(805., y - 21., 418., 42.), WELL);
        u.icon(id, vec2(832., y), 35.);
        u.text(items::name(id, u.en), vec2(949., y), 17, PAPER, 188.);
        u.text(
            &format!("{have} / {n}"),
            vec2(1142., y),
            18,
            if enough { MINT } else { WARN },
            142.,
        );
    }
    let can = ready(r, &d.bag, free);
    let status = if missing {
        u.tr("缺少标红的材料", "Missing materials shown in red")
    } else if !can {
        u.tr("背包空间不足", "Not enough inventory space")
    } else if free {
        u.tr("创造模式不消耗材料", "Creative: no materials consumed")
    } else {
        u.tr("材料齐全", "Materials ready")
    };
    u.text(
        status,
        vec2(1014., 452.),
        18,
        if can { MINT } else { WARN },
        410.,
    );
    u.button(MAKE, u.tr("制作一批", "Craft batch"), can);
    u.text(
        u.tr(
            "手动加工，无需供电或机油。",
            "Manual crafting: no power or oil required.",
        ),
        vec2(1014., 563.),
        16,
        MINT,
        410.,
    );
    u.text(
        u.tr(
            "直接消耗背包材料，成品放回背包。",
            "Materials and products use your inventory.",
        ),
        vec2(1014., 598.),
        16,
        PAPER,
        410.,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    fn click(p: Vec2) -> Controls {
        Controls {
            pointer: p,
            pressed: true,
            ..Default::default()
        }
    }

    #[test]
    fn all_cards_select_without_crafting_and_gaps_are_inert() {
        let mut m = Unit::new(LATHE, Vec2::ZERO);
        let mut bag = [Stack::default(); 8];
        for (i, r) in PARTS.iter().enumerate() {
            assert!(r.cost.len() <= 5);
            m.recipe = i / PAGE * PAGE;
            let tile = cell(i % PAGE);
            update(&mut m, &mut bag, &click(tile.center()), true);
            assert_eq!(m.recipe, i);
            update(
                &mut m,
                &mut bag,
                &click(vec2(tile.x + tile.w + 2., tile.center().y)),
                true,
            );
            assert_eq!(m.recipe, i);
        }
        assert!(bag.iter().all(|s| s.n == 0));
    }

    #[test]
    fn full_bag_only_allows_an_output_if_the_last_ingredient_frees_space() {
        let mut m = Unit::new(LATHE, Vec2::ZERO);
        let r = &PARTS[0];
        let (id, n) = r.cost[0];
        let mut bag = [Stack {
            id,
            n: n + 1,
            ..Default::default()
        }];
        let before = bag;
        for free in [false, true] {
            assert!(!ready(r, &bag, free));
            update(&mut m, &mut bag, &click(MAKE.center()), free);
            assert_eq!(bag, before);
            assert_eq!(m.work_ticks, 0);
        }
        bag[0].n = n;
        assert!(ready(r, &bag, false));
        update(&mut m, &mut bag, &click(MAKE.center()), false);
        assert_eq!((bag[0].id, bag[0].n), (r.out, r.n));
        assert_eq!(m.work_ticks, 3);
    }

    #[test]
    fn wraps_and_commits_only_the_displayed_batch() {
        let mut m = Unit::new(LATHE, Vec2::ZERO);
        let mut bag = [Stack::default(); 8];
        let mut c = Controls {
            wheel: 1.,
            pointer: cell(0).center(),
            ..Default::default()
        };
        update(&mut m, &mut bag, &c, false);
        assert_eq!(m.recipe, PARTS.len() - 1);
        c.wheel = -1.;
        update(&mut m, &mut bag, &c, false);
        assert_eq!(m.recipe, 0);
        let r = &PARTS[0];
        let make = Controls {
            wheel: 1.,
            ..click(MAKE.center())
        };
        update(&mut m, &mut bag, &make, false);
        assert!(bag.iter().all(|s| s.n == 0));
        for &(id, n) in &r.cost {
            assert!(items::add(&mut bag, id, n));
        }
        update(&mut m, &mut bag, &make, false);
        assert_eq!(items::count(&bag, r.out), r.n);
        update(&mut m, &mut bag, &make, true);
        assert_eq!(items::count(&bag, r.out), 2 * r.n);
        assert_eq!(m.recipe, 0);
    }
}
