//! 左侧买入、右侧卖出；屏幕行号、报价和主机扣款共用同一分界。
use super::*;
mod machining;
mod smith;

// 一组交易结果为 100 + 数量，低 8 位已放不下；不得把数量误当作铁匠副页。
pub(super) const PAGE_BITS: u32 = 16;
pub(super) const RESULT_MASK: usize = (1 << PAGE_BITS) - 1;
const MAX_TRADE: usize = 100 + items::STACK_LIMIT as usize;
type Batch = Option<Vec<(usize, items::Stack)>>;

#[test]
fn creative_trades_waive_payment_but_respect_capacity_and_gift_cooldown() {
    let mut d = Island {
        rules: crate::rules::Mode::Creative,
        coins: 0,
        ..Default::default()
    };
    let i = towns(&d.world).next().unwrap();
    d.bag.fill(Default::default());
    d.player = resident(&d, i, 0);
    let mut status = 0;
    let c = Controls {
        pressed: true,
        pointer: row(0, 0).center(),
        ..Default::default()
    };
    assert!(!update(&mut d, &c, i, 0, &mut status, &mut None));
    assert_eq!((status, d.coins, items::count(&d.bag, 67)), (1, 0, 1));
    let bag = d.bag.clone();
    for n in 0..=CHEF {
        let j = split(n);
        let (id, price) = offer(&d, i, n, j).unwrap();
        let before = d.coins;
        assert!(trade(&mut d, i, n, j, true) >= 100);
        assert_eq!(d.coins, before + items::stack_limit(id) * price);
        assert_eq!(d.bag, bag);
    }
    let gift = vec2(500., 590.);
    assert_eq!(shells::click(&mut d, i, 0, gift), Some(9));
    d.time += 240.;
    assert!(shells::click(&mut d, i, 0, gift).unwrap() > 20);
    assert_eq!(shells::click(&mut d, i, 0, gift), Some(9));
    d.bag.fill(items::Stack {
        id: 0,
        n: items::STACK_LIMIT,
        ..Default::default()
    });
    assert_eq!(trade(&mut d, i, 0, 0, false), 3);
}

const BUTCHER_GOODS: [Price; 6] = [
    (289, 45),
    (290, 52),
    (291, 75),
    (288, 21),
    (76, 15),
    (79, 24),
];
const BUTCHER_BUYS: [Price; 3] = [(288, 7), (76, 5), (79, 8)];
pub(super) fn split(n: usize) -> usize {
    match job(n) {
        CHEF => chef::split(),
        4 => BUTCHER_GOODS.len(),
        _ => 4,
    }
}
fn rows(n: usize) -> usize {
    match job(n) {
        CHEF => chef::rows(),
        4 => split(n) + BUTCHER_BUYS.len(),
        3 => 10,
        _ => 8,
    }
}
fn limited(n: usize, j: usize) -> bool {
    job(n) < 4 && j == 3
}

pub(crate) fn offer(d: &Island, i: usize, n: usize, j: usize) -> Option<Price> {
    let k = job(n);
    let (id, price) = if k == CHEF {
        chef::price(j, day(d))?
    } else if k == 4 {
        if j < split(n) {
            BUTCHER_GOODS[j]
        } else {
            *BUTCHER_BUYS.get(j - split(n))?
        }
    } else {
        match j {
            0..=2 => GOODS[k][j],
            3 if special(d, i, n)
                && (d.world.market.day != day(d) || !d.world.market.sold.contains(&(i, n))) =>
            {
                (281 + k, [65, 95, 110, 480][k])
            }
            4..=7 => BUYS[k][j - 4],
            8..=9 if k == 3 => shells::wanted(d, i, n, j - 8),
            _ => return None,
        }
    };
    // 报价与结算共用房主模式。创造买入免金币，卖出仍按原价获得金币。
    let fee = if d.rules.creative() && j < split(n) {
        0
    } else {
        customs::quote(d, i, n, j, price)
    };
    Some((id, fee))
}
pub(super) fn quantity(d: &Island, n: usize, j: usize, id: usize) -> u32 {
    if limited(n, j) || job(n) == CHEF && j < split(n) {
        1
    } else if j < split(n) || d.rules.creative() {
        items::stack_limit(id)
    } else {
        items::stack_limit(id).min(items::count(&d.bag, id))
    }
}
// 购买按一整组结算；卖出时不足一组则卖出现有数量。特供永远限一件。
// 成交后才检查每日好感，失败时不修改角色或共享库存。
pub(crate) fn trade(d: &mut Island, i: usize, n: usize, j: usize, shift: bool) -> usize {
    let Some((id, price)) = offer(d, i, n, j) else {
        return 4;
    };
    let amount = if shift { quantity(d, n, j, id) } else { 1 };
    if amount == 0 {
        return 5;
    }
    let Some(cost) = price.checked_mul(amount) else {
        return 6;
    };
    if j < split(n) {
        let recipe = job(n) == CHEF;
        if recipe && learned(d, id) {
            return 8;
        }
        if d.coins < cost {
            return 2;
        }
        if recipe {
            d.bonds.recipes.push(id);
        } else if !items::add(&mut d.bag, id, amount) {
            return 3;
        }
        d.coins -= cost;
        if limited(n, j) {
            let today = day(d);
            let m = &mut d.world.market;
            if m.day != today {
                m.sold.clear();
                m.day = today;
            }
            m.sold.push((i, n));
        }
    } else {
        let Some(total) = d.coins.checked_add(cost) else {
            return 6;
        };
        if !d.rules.creative() && !items::take(&mut d.bag, id, amount) {
            return 5;
        }
        d.coins = total;
    }
    bond(d, i, n);
    if job(n) == CHEF && j < split(n) {
        7
    } else if amount == 1 {
        1
    } else {
        100 + amount as usize
    }
}
const CLOSE: Rect = Rect::new(994., 65., 107., 43.);
pub(crate) fn row(n: usize, j: usize) -> Rect {
    if job(n) == CHEF {
        return chef::row(j);
    }
    let sale = j >= split(n);
    let count = if sale { rows(n) - split(n) } else { split(n) };
    let index = if sale { j - split(n) } else { j };
    let step = 342. / count as f32;
    Rect::new(
        if sale { 668. } else { 184. },
        217. + step * index as f32,
        428.,
        step - 5.,
    )
}
pub fn update(
    d: &mut Island,
    c: &Controls,
    i: usize,
    n: usize,
    status: &mut usize,
    batch: &mut Batch,
) -> bool {
    if c.back
        || c.bag
        || c.pack
        || c.pressed && CLOSE.contains(c.pointer)
        || !towns(&d.world).any(|v| v == i)
        || n >= population(&d.world, i)
        || d.player.distance(resident(d, i, n)) > 205.
    {
        *batch = None;
        return true;
    }
    // 铁匠高位 1..=65 用于重铸，66 用于零件加工；副页内点击不能穿透。
    if job(n) == 2 && (machining::update(d, c, status) || smith::update(d, c, status, batch)) {
        return false;
    }
    let page = *status >> PAGE_BITS;
    if job(n) == CHEF
        && let Some(next) = chef::navigate(c, page)
    {
        *status = next << PAGE_BITS;
        return false;
    }
    if c.pressed {
        let result = shells::click(d, i, n, c.pointer).or_else(|| {
            let j = if job(n) == CHEF {
                chef::hit(page, c.pointer)
            } else {
                (0..rows(n)).find(|&j| row(n, j).contains(c.pointer))
            }?;
            Some(trade(d, i, n, j, c.shift))
        });
        if let Some(code) = result {
            *status = (page << PAGE_BITS) | code;
        }
    }
    false
}

pub fn panel(
    d: &Island,
    u: &Ui,
    i: usize,
    n: usize,
    status: usize,
    batch: Option<&[(usize, items::Stack)]>,
) {
    let page = status >> PAGE_BITS;
    let status = status & RESULT_MASK;
    crate::viewport::veil(Color::new(0., 0.05, 0.1, 0.7));
    u.boxy(Rect::new(148., 36., 984., 648.), 0x102f3c);
    layout::portrait(u, job(n), vec2(222., 90.), 83.);
    u.text(
        &format!(
            "{}  ·  {} {}",
            u.tr("海岛集市", "Island market"),
            JOBS[job(n)][d.en as usize],
            n + 1
        ),
        vec2(441., 88.),
        27,
        GOLD,
        340.,
    );
    u.icon(1412, vec2(770., 88.), 42.);
    u.text(&d.coins.to_string(), vec2(873., 88.), 25, GOLD, 152.);
    customs::details(d, i, n, u);
    if job(n) == 2 && page != 0 {
        u.button(CLOSE, u.tr("离开", "Leave"), false);
        if page == machining::PAGE {
            return machining::draw(d, u, status);
        }
        return smith::draw(d, u, page, status, batch);
    }
    for (x, label, color, edge) in [
        (172., u.tr("买入", "BUY"), GOLD, 0x875729),
        (656., u.tr("卖出", "SELL"), MINT, 0x286f66),
    ] {
        u.boxy(Rect::new(x, 154., 452., 412.), edge);
        u.boxy(Rect::new(x + 9., 160., 434., 52.), color);
        if job(n) != CHEF {
            u.text(label, vec2(x + 226., 186.), 34, INK, 360.);
        }
    }
    u.button(CLOSE, u.tr("离开", "Leave"), false);
    let mut info = if job(n) == CHEF {
        chef::panel(d, u, i, n, page)
    } else {
        let mut info = None;
        for j in 0..rows(n) {
            let r = row(n, j);
            let p = r.center();
            let hover = r.contains(u.cursor);
            let buy = j < split(n);
            let Some((id, cost)) = offer(d, i, n, j) else {
                u.boxy(r, 0x243841);
                u.text(
                    u.tr("今日特供已空", "No specials left today"),
                    p,
                    17,
                    PAPER,
                    350.,
                );
                continue;
            };
            let count = items::count(&d.bag, id);
            if hover {
                let amount = quantity(d, n, j, id);
                let desc = crate::catalog::describe(
                    items::Stack {
                        id,
                        n: 1,
                        ..Default::default()
                    },
                    d,
                )
                .1;
                info = Some(format!(
                    "{} × {amount}  ·  {}{}     |     {desc}",
                    u.gesture("Shift", "Shift", "双指", "Two fingers"),
                    if buy { "−" } else { "+" },
                    cost * amount
                ));
            }
            let color = match (buy, hover) {
                (true, true) => 0x80513b,
                (true, false) if limited(n, j) => 0x653d72,
                (true, false) => 0x49362e,
                (false, true) => 0x297769,
                (false, false) => 0x143f45,
            };
            u.boxy(r, color);
            u.icon(id, p - vec2(172., 0.), (r.h - 5.).min(61.));
            u.text(
                items::name(id, d.en),
                p - vec2(39., 11.),
                20,
                if limited(n, j) { GOLD } else { PAPER },
                185.,
            );
            u.text(
                &format!("{} × {count}", u.tr("持有", "Owned")),
                p + vec2(-39., 13.),
                15,
                if buy { 0xffd69e } else { MINT },
                180.,
            );
            u.icon(1412, p + vec2(100., 0.), 30.);
            let ok = d.rules.creative() || if buy { cost <= d.coins } else { count > 0 };
            let label = if buy && d.rules.creative() {
                u.tr("免费", "Free").to_owned()
            } else {
                format!("{}{cost}", if buy { "−" } else { "+" })
            };
            u.text(
                &label,
                p + vec2(157., 0.),
                22,
                if !ok {
                    0xff9384
                } else if buy {
                    GOLD
                } else {
                    MINT
                },
                82.,
            );
        }
        info
    };
    if job(n) != 3 {
        info = shells::draw(d, i, n, u).or(info);
    }
    let mut note = match status {
        1 => u.tr("交易成功", "Trade complete"),
        2 => u.tr("金币不足", "Not enough gold"),
        3 => u.tr("背包空间不足", "Not enough room"),
        4 => u.tr("已售罄", "Sold out"),
        5 => u.tr("没有这种物品", "None to sell"),
        6 => u.tr("金币已达上限", "Gold limit reached"),
        7 => u.tr(
            "已学会食谱 · 可在烤箱制作",
            "Recipe learned · ready to bake",
        ),
        8 => u.tr("已学会，不重复扣款", "Already learned · no charge"),
        9 => u.tr(
            "每位村民每三天可收一枚贝壳",
            "One shell per villager every three days",
        ),
        10 => u.tr("好感已满，贝壳已保留", "Friendship maxed · shell kept"),
        11 => u.tr("缺少这种贝壳", "No such shell"),
        21..=25 => u.tr("赠礼成功 · 个人好感", "Gift accepted · friendship"),
        0 if d.rules.creative() => u.gesture(
            "创造：买入免金币，卖出、赠贝不耗物品 · Shift + 左键交易一组",
            "Creative: free purchases, no items spent · Shift + click for a stack",
            "创造：买入免金币，卖出、赠贝不耗物品 · 双指整组交易",
            "Creative: free purchases, no items spent · Two fingers for a stack",
        ),
        0 if job(n) == CHEF => u.gesture(
            "点击学会食谱 · 滚轮翻页 · Shift + 点击卖一组原料",
            "Click to learn · scroll for more · Shift + click to sell a stack",
            "点按学会食谱 · 滑动翻页 · 双指卖一组原料",
            "Tap to learn · Swipe for more · Two fingers to sell a stack",
        ),
        0 if job(n) != 3 => u.gesture(
            "每人每天首次交易或赠礼增加 1～5 好感 · Shift＋左键整组交易",
            "First trade or gift per villager each day: +1–5 friendship · Shift+click: stack",
            "每人每天首次交易或赠礼增加 1～5 好感 · 双指整组交易",
            "First trade or gift per villager each day: +1–5 friendship · Two fingers: stack",
        ),
        102..=MAX_TRADE => u.tr("交易成功", "Trade complete"),
        _ => u.tr(
            "每日零点换货 · 限量特供全岛共享",
            "Stock resets at midnight · specials are shared",
        ),
    }
    .to_owned();
    if (21..=25).contains(&status) {
        note.push_str(&format!(" +{}", status - 20));
    }
    if (102..=MAX_TRADE).contains(&status) {
        note.push_str(&format!(" × {}", status - 100));
    }
    if job(n) == 3 {
        u.text(
            u.gesture("左键：交易一件     |     Shift + 左键：交易一组", "Click: one item     |     Shift + click: one stack", "点按交易一件     |     按住商品，再加另一指，松开商品交易一组", "Tap for one     |     Touch an item, add a second finger, release the item for a stack"),
            vec2(640., 590.),
            20,
            PAPER,
            910.,
        );
    }
    u.text(&note, vec2(640., 625.), 18, GOLD, 912.);
    let greeting = [
        u.tr(
            "小麦、土豆、玉米和浆果，我都收。",
            "I buy wheat, potatoes, corn and berries.",
        ),
        u.tr(
            "往远海走之前，留些煤。你若有多的矿石，我愿意收。",
            "Keep some coal for your voyage. I'll buy your spare ore.",
        ),
        u.tr(
            "铜铁好用，金银难得。正午和零点再来看看我的收购价。",
            "Check my prices at noon and midnight.",
        ),
        u.tr(
            "每天换收两种贝壳。偶尔还能带回一支星潮钓竿。",
            "I buy two kinds of shells each day. Sometimes I bring back a Starlure rod.",
        ),
        u.gesture("皮毛、生肉、烤肉串我都收。手持动物笼，Alt＋右键点击陆地就能放生。", "I buy pelts, raw meat and skewers. Equip a cage and Alt+RMB on land to release.", "皮毛、生肉、烤肉串我都收。手持动物笼，开启「放置」后点按陆地就能放生。", "I buy pelts, raw meat and skewers. Equip a cage, enable Place and tap land to release."),
        u.gesture("食谱只需学一次，不占背包。将鼠标移到菜品上查看用料和时间。", "Learn once, no bag space needed. Hover to see ingredients and baking time.", "食谱只需学一次，不占背包。按住菜品查看用料和时间。", "Learn once, no bag space needed. Hold a dish to see ingredients and baking time."),
    ][job(n)];
    let greeting = crate::ui::desktop_hint(greeting);
    u.text(
        info.as_deref().unwrap_or(&greeting),
        vec2(if job(n) == 2 { 422. } else { 640. }, 651.),
        17,
        MINT,
        if job(n) == 2 { 480. } else { 915. },
    );
    if job(n) == 2 {
        u.button(machining::OPEN, u.tr("零件加工", "Machine parts"), true);
        u.button(
            smith::OPEN,
            u.tr("重铸 / 装备拆解", "Reforge / Salvage"),
            true,
        );
    }
}

#[test]
fn successful_purchases_share_one_daily_roll_per_resident() {
    let mut d = Island {
        coins: 0,
        id: 147,
        ..Default::default()
    };
    let i = towns(&d.world).next().unwrap();
    assert_eq!(trade(&mut d, i, 0, 0, false), 2);
    assert_eq!(d.bonds.favor(i, 0), (0, 0));
    d.coins = 100000;
    let mut seen = std::collections::HashSet::new();
    for _ in 0..12 {
        let old = d.bonds.favor(i, 0).1;
        assert_eq!(trade(&mut d, i, 0, 0, false), 1);
        let now = d.bonds.favor(i, 0);
        assert!((1..=5).contains(&(now.1 - old)));
        seen.insert(now.1 - old);
        assert_eq!(trade(&mut d, i, 0, 0, false), 1);
        assert_eq!(d.bonds.favor(i, 0), now);
        d.time += 240.;
    }
    assert!(seen.len() > 1);
}
