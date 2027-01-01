use super::*;
use crate::input::Bind::{Heavy, Normal, Pulse, Tide};
const RETURN: Rect = Rect::new(172., 601., 200., 48.);
const LEFT: Rect = Rect::new(741., 601., 175., 48.);
const RIGHT: Rect = Rect::new(933., 601., 175., 48.);
// 每页七行独立排版，不把整篇文章传给单行缩放控件。
type PageText = [(&'static str, &'static str); 8];
const PAGES: [PageText; 10] = [
    [
        ("普通攻击 · 先瞄准再出手", "Light attacks · Aim first"),
        (
            "在底栏选中武器，再把光标移到敌人身上。",
            "Select a hotbar weapon and aim at the enemy.",
        ),
        (
            "按住左键或普攻键，角色会按武器间隔连续攻击。",
            "Hold left click or Light to repeat at weapon speed.",
        ),
        (
            "移动光标可以转向，不必等松开按键才出手。",
            "Move the cursor to turn. Attacks fire before release.",
        ),
        ("边走边打", "Fighting on the move"),
        (
            "移动和瞄准互不冲突。后退时也能向前挥剑或射箭。",
            "Back away while aiming your sword or bow forward.",
        ),
        (
            "近战打空时，先靠近，再把敌人放在攻击方向正中。",
            "If you miss, step closer and center the target.",
        ),
        (
            "敌人躲到墙后时，绕到能直视它的位置再攻击。",
            "Move around walls to regain a clear line of attack.",
        ),
    ],
    [
        ("重击 · 看准空当插入技能", "Heavy attacks · Timing"),
        (
            "选中武器后，重击就绪时按键立即释放，无需蓄力。",
            "With a weapon ready, press Heavy. No charge needed.",
        ),
        (
            "按住重击可在冷却结束后再次释放，换武器不会重置冷却。",
            "Hold to repeat. Swapping weapons does not reset it.",
        ),
        (
            "每把武器有专属招式。轻盈能缩短冷却，最终为 1 至 5 秒。",
            "Each weapon has a skill. Haste lowers its 1–5 s cooldown.",
        ),
        ("实用连招", "Alternating attacks"),
        (
            "按住普攻，再按重击，不必等上一次普攻间隔结束。",
            "Hold Light and tap Heavy even between light swings.",
        ),
        (
            "同时按住两键时，重击就绪会优先释放，冷却时用普攻。",
            "Hold both to favor Heavy and use Light while it cools.",
        ),
        (
            "重击后下一次普攻要多等约 16%，留出后退的空间。",
            "After Heavy, the next swing takes 16% longer. Leave room.",
        ),
    ],
    [
        ("剑与矛 · 横扫还是直刺", "Sword and spear"),
        (
            "常规剑：前方 130° 扇形，普攻最多命中 3 个目标。",
            "Standard sword: 130° arc, up to three targets.",
        ),
        (
            "剑出手快。面对并排的敌人，瞄准中间那只。",
            "Aim between side-by-side enemies for a fast sweep.",
        ),
        (
            "铜剑重击「潮牙斩」扩大到 176°，还能击退敌人。",
            "Copper sword: Tide Fang covers 176° and pushes back.",
        ),
        ("长矛的站位", "Lining up a spear thrust"),
        (
            "常规矛普攻沿直线命中最多 3 个目标，适合守窄路。",
            "Standard spear: thrust through up to three in a line.",
        ),
        (
            "退到通道一端，把追来的敌人引成一列再刺。",
            "Back down a corridor to line up pursuing enemies.",
        ),
        (
            "铜矛「破浪刺」可打 4 个目标；被包围时先拉开。",
            "Wave Split hits up to four. Make room if surrounded.",
        ),
    ],
    [
        ("锤与弓 · 把握距离", "Hammer and bow"),
        (
            "常规锤普攻是前方 100° 扇形，最多打 4 个目标。",
            "Standard hammer: 100° frontal arc, up to four foes.",
        ),
        (
            "锤出手较慢，等敌人靠拢再打，不要背对目标。",
            "Wait for a cluster before committing to a slow swing.",
        ),
        (
            "铜锤重击「岸震」才是环击，可震晕身边的敌人。",
            "Copper hammer: Shore Quake stuns in a circle.",
        ),
        ("弓箭的落点", "Bow trajectories"),
        (
            "常规弓普攻沿瞄准线射击，光标不是箭的终点。",
            "Arrows travel along your aim and past the cursor.",
        ),
        (
            "铜弓「燕尾阵」分三束射出，束与束之间有空隙。",
            "Swallowtail fires three rays with gaps between them.",
        ),
        (
            "用中间一束对准主目标。每束分别判断墙体遮挡。",
            "Center one ray on your target. Walls block each ray.",
        ),
    ],
    [
        ("潮步 · 加速脱险", "Tide Step · Reposition"),
        (
            "按下潮步后，移动速度提高 35%，防御系数提高 50%。",
            "Tide Step raises speed by 35% and defense by 50%.",
        ),
        (
            "强化持续 1.2 秒，从发动时起冷却 8 秒。",
            "The boost lasts 1.2 s. Cooldown: 8 s from activation.",
        ),
        (
            "潮步不会自动冲向鼠标，也不会让你无敌。",
            "It does not dash to the cursor or prevent all damage.",
        ),
        ("什么时候用", "When to use it"),
        (
            "看见敌人准备冲锋，先选一侧空地，再开潮步横移。",
            "Before a charge, find space and move sideways with Tide.",
        ),
        (
            "被围时沿缺口跑出去，别把加速时间花在顶墙上。",
            "Escape through a gap instead of running into a wall.",
        ),
        (
            "脱离包围后转身输出。潮步不重置普攻或重击冷却。",
            "Turn and strike. Tide does not reset attack timers.",
        ),
    ],
    [
        ("震潮 · 近身群攻", "Pulse · Close range"),
        (
            "以施放瞬间的位置为圆心，攻击半径 108 内的敌人。",
            "Pulse hits enemies within 108 units of the cast point.",
        ),
        (
            "波纹不会跟着你移动。墙后敌人不受直接伤害。",
            "The wave stays put. Walls block direct hits.",
        ),
        (
            "冷却 5 秒，空放也会消耗。先等敌人靠近再用。",
            "Even a miss costs 5 s of cooldown. Let foes approach.",
        ),
        ("元素怎样改变震潮", "Element effects"),
        (
            "雷电从圈内最远的命中目标向外传导。空放不会连锁。",
            "Lightning chains from the farthest hit, never on a miss.",
        ),
        (
            "冰霜减速，适合接潮步拉开距离，再回头射击。",
            "Frost slows foes. Use Tide to retreat and shoot back.",
        ),
        (
            "爆裂每级增加 5 点半径，三级时可覆盖半径 123。",
            "Blast adds 5 radius per rank, reaching 123 at rank 3.",
        ),
    ],
    [
        ("实战 · 防御与首领", "Tactics · Defense and bosses"),
        (
            "穿戴护甲可以减伤。防御自动生效，不用按键格挡。",
            "Armor reduces damage automatically. No block key needed.",
        ),
        (
            "先看敌人的起手动作。直线冲刺往侧面躲，范围攻击往外退。",
            "Sidestep charges and leave the area of wide attacks.",
        ),
        (
            "对付围攻，边退边把敌人引到正面，再用震潮或横扫。",
            "Draw a crowd in front of you, then Pulse or sweep.",
        ),
        ("进入地牢", "In the ruins"),
        (
            "石门周围 120 范围内有保护，自己也不能攻击或震潮。",
            "Within 120 of the gate, attacks and Pulse are disabled.",
        ),
        (
            "离开保护区前选好武器，确认潮步就绪，留一条退路。",
            "Equip a weapon and plan a way back before stepping out.",
        ),
        (
            "先引开守卫。等首领出招后再靠近重击，随后撤开。",
            "Draw guards away. Punish a boss after it strikes, then exit.",
        ),
    ],
    [
        ("战利品 · 回收与配装", "Loot and upgrades"),
        (
            "精英、首领和 7 级以上强敌为每人独立掉落战利品。",
            "Elites, bosses and Lv7+ foes give personal loot.",
        ),
        (
            "普通掉落保留 10 分钟。靠近拾取，背包要有空间。",
            "Leave bag space. Collect regular loot within 10 min.",
        ),
        (
            "生存死亡掉落一件穿戴装备或武器，另掉 1 至 3 件物资。",
            "Survival death drops one worn item or weapon plus supplies.",
        ),
        ("找回装备", "Recovering equipment"),
        (
            "死亡掉落保留 20 分钟。重生后带上备用武器再返回。",
            "Death drops last 20 min. Bring a spare weapon back.",
        ),
        (
            "想保留旧装备的好词条，在熔炉选词条转移。",
            "Use the forge to transfer a good affix from old gear.",
        ),
        (
            "选背包装备和词条提取符石，再选新装备、符石和空槽。",
            "Extract a rune, then select new gear, the rune and a slot.",
        ),
    ],
    [
        ("触屏助瞄 · 点按与拖拽", "Touch aim · Tap or drag"),
        (
            "点按或按住普攻、重击不拖出，自动瞄准附近可见且射程内的敌人。",
            "Tap/Hold attack, no drag: auto-aim at a visible foe in range.",
        ),
        (
            "拖出约12像素改为手瞄；伤害、冷却、范围不变，无目标时随摇杆。",
            "Drag 12 px to aim yourself; stats unchanged; no foe uses stick.",
        ),
        (
            "房主检查范围与视线；拖出取消助瞄，松开再点重新索敌。",
            "Host checks sight/range. Drag cancels assist; tap to re-aim.",
        ),
        ("武器回收 · 先收再拆", "Recovery · Stow, then salvage"),
        (
            "触屏武器只显底部紧凑栏，不挡操作；背包点快捷栏武器可无损收起。",
            "Compact bar blocks nothing. Stow hotbar weapons intact in bag.",
        ),
        (
            "背包普通武器才显示拆解；再确认返0%–30%材料、不返符石，取消不扣。",
            "Bag arms only: Salvage. Confirm returns 0–30%, no runes.",
        ),
        (
            "取消或点框外不执行；装备、饰品与批量拆解仍去铁匠，手柄见「手柄」页。",
            "Cancel keeps it. Armor, charms, bulk salvage: use the smith.",
        ),
    ],
    [
        ("战斗成长 · 等级与装备", "Combat growth · Level & gear"),
        (
            "击败敌人给幸存角色经验，附近队友也各自获得；记录随角色保存。",
            "Kills grant XP to survivors and nearby allies. Saved per hero.",
        ),
        (
            "战斗等级至多12级，每级加2%攻击、1%防御；升级保留，死亡仍会掉物品。",
            "Max Lv12: +2% power, +1% defense per level. Levels never drop.",
        ),
        (
            "附近队友各自取得经验，不抢份额；挑战模式不额外增加经验。",
            "Nearby allies earn their own XP. Challenge adds no bonus XP.",
        ),
        ("配装成长 · 词缀与护甲", "Gear · Affixes and armor"),
        (
            "品质决定随机词缀槽数；物品元素角标只代表该件，配装页显示实际生效阶数。",
            "Grade sets slots; badges are per item. Builds shows active tiers.",
        ),
        (
            "穿戴盔、甲、护腿、靴子提供护甲自动减伤，无需格挡；评价见物品或配装页。",
            "Worn armor auto-reduces damage; there is no block button.",
        ),
        (
            "符石在熔炉提取或镶嵌；镶嵌消耗符石，同件装备不能重复镶嵌同类元素。",
            "Furnace: extract or socket runes; no duplicate elements per item.",
        ),
    ],
];
impl Book {
    pub(super) fn battle_input(&mut self, c: &Controls) {
        let hit = |r: Rect| c.pressed && r.contains(c.pointer);
        self.combat_detail = match self.combat_detail {
            None => (0..4).find(|&i| hit(tip(i))).map(|i| i * 2),
            Some(_) if hit(RETURN) => None,
            Some(i) if hit(LEFT) || c.wheel > 0. => Some((i + PAGES.len() - 1) % PAGES.len()),
            Some(i) if hit(RIGHT) || c.wheel < 0. => Some((i + 1) % PAGES.len()),
            page => page,
        };
    }
    pub(super) fn battle_draw(&self, d: &Island, u: &Ui) {
        let line = |s: &str, x: f32, y: f32, size: u16, color: u32| {
            let w = measure_text(s, Some(u.font), size, 1.).width;
            u.text(s, vec2(x + w * 0.5, y), size, color, w + 1.);
        };
        let Some(i) = self.combat_detail else {
            for (k, &(id, z, e, zh, en)) in TIPS[4].iter().enumerate() {
                let r = tip(k);
                u.boxy(
                    r,
                    if r.contains(u.cursor) {
                        0x317785
                    } else {
                        0x205563
                    },
                );
                u.icon(id, vec2(225., r.y + 51.), 64.);
                line(u.tr(z, e), 284., r.y + 29., 27, GOLD);
                line(u.tr(zh, en), 284., r.y + 70., 23, PAPER);
                u.text(
                    u.tr("阅读详情  >", "Read  >"),
                    vec2(1008., r.y + 49.),
                    21,
                    MINT,
                    175.,
                );
            }
            return;
        };
        u.boxy(Rect::new(172., 192., 936., 396.), 0x205563);
        let keys = &d.settings.keys;
        if i < 6 && !crate::ui::touch_hints() {
            let action = [Normal, Heavy, Normal, Normal, Tide, Pulse][i];
            u.text(
                &format!("[ {} ]", keys.label(action)),
                vec2(1010., 226.),
                25,
                MINT,
                154.,
            );
        }
        for (j, &(zh, en)) in PAGES[i].iter().enumerate() {
            let s = if crate::ui::touch_hints() && i == 0 && j == 2 {
                u.tr(
                    "使用普攻按钮，按武器的出手间隔连续攻击。",
                    "Use Light to attack at weapon speed.",
                )
            } else if crate::ui::touch_hints() && i == 0 && j == 1 {
                u.tr(
                    "底栏选中武器，瞄准敌人。",
                    "Select a weapon and aim at the enemy.",
                )
            } else if crate::ui::touch_hints() && i == 0 && j == 3 {
                u.tr(
                    "目标移动时，跟着调整攻击方向。",
                    "Adjust your aim as the target moves.",
                )
            } else {
                u.tr(zh, en)
            };
            let (size, color) = match j {
                0 => (28, GOLD),
                4 => (25, MINT),
                _ => (23, PAPER),
            };
            line(
                s,
                201.,
                [227., 279., 322., 365., 422., 469., 512., 555.][j],
                size,
                color,
            );
        }
        u.button(RETURN, u.tr("返回战斗目录", "Contents"), false);
        u.button(LEFT, u.tr("上一页", "Previous"), false);
        u.button(RIGHT, u.tr("下一页", "Next"), false);
        let chapter = if i < PAGES.len() - 2 {
            u.tr(TIPS[4][i / 2].1, TIPS[4][i / 2].2)
        } else if i == PAGES.len() - 2 {
            u.tr("触屏战斗与回收", "Touch combat and recovery")
        } else {
            u.tr("成长与配装", "Growth and builds")
        };
        u.text(
            &format!(
                "{}   ·   {} / {}",
                chapter,
                // 目录的四章各两页；两张补充页接在末尾，仍显示连续的页码。
                i + 1,
                PAGES.len()
            ),
            vec2(555., 625.),
            22,
            PAPER,
            350.,
        );
    }
}
#[test]
fn combat_directory_and_navigation() {
    let mut b = Book::default();
    let click = |r: Rect| Controls {
        pressed: true,
        pointer: r.center(),
        ..Default::default()
    };
    b.update(&click(tab(5)));
    for i in 0..4 {
        b.update(&click(tip(i)));
        assert_eq!((b.tab, b.combat_detail), (5, Some(i * 2)));
        b.update(&click(RIGHT));
        assert_eq!(b.combat_detail, Some(i * 2 + 1));
        b.update(&click(LEFT));
        assert_eq!(b.combat_detail, Some(i * 2));
        b.update(&click(RETURN));
        assert_eq!(b.combat_detail, None);
    }
    b.update(&click(tip(0)));
    b.update(&click(tab(7)));
    b.update(&click(tab(5)));
    assert_eq!(b.combat_detail, None);
    for page in PAGES {
        for (zh, en) in page {
            assert!(zh.chars().count() <= 38 && en.len() <= 65, "{zh} {en}");
        }
    }
}
#[test]
fn touch_recovery_and_growth_pages_are_reachable() {
    assert_eq!(PAGES.len(), 10);
    let touch = PAGES[8].iter().map(|p| p.0).collect::<String>();
    let growth = PAGES[9].iter().map(|p| p.0).collect::<String>();
    for word in ["助瞄", "手瞄", "紧凑", "收起", "拆解", "符石", "手柄"] {
        assert!(touch.contains(word), "missing touch/recovery help: {word}");
    }
    for word in ["12级", "附近队友", "品质", "护甲", "熔炉", "符石"] {
        assert!(growth.contains(word), "missing growth help: {word}");
    }
    let click = |r: Rect| Controls {
        pressed: true,
        pointer: r.center(),
        ..Default::default()
    };
    let mut b = Book::default();
    b.update(&click(tab(5)));
    b.update(&click(tip(0)));
    for _ in 0..8 {
        b.update(&click(RIGHT));
    }
    assert_eq!(b.combat_detail, Some(8));
    b.update(&click(RIGHT));
    assert_eq!(b.combat_detail, Some(9));
    b.update(&click(RIGHT));
    assert_eq!(b.combat_detail, Some(0));
}
