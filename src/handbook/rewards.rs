//! 战利品图解：复用背包角标和实际槽位上限，避免手册与游戏规则分离。
use super::*;
use crate::{gear, items::Stack};
pub(super) const TAB: usize = 10;
pub(super) const IDS: [usize; 4] = [275, 238, 274, 230];

fn example(id: usize, grade: u8) -> Stack {
    Stack {
        id,
        n: 1,
        reforges: 0,
        roll: gear::Roll {
            grade,
            mods: if id == 238 { [35, 40, 45] } else { [0; 3] },
        },
    }
}

pub(super) fn draw(d: &Island, u: &Ui) {
    let key = if crate::ui::touch_hints() {
        u.tr("「拾取」", "Gather")
    } else {
        d.settings.keys.label(crate::input::Bind::Action)
    };
    let space = d.bag.iter().filter(|s| s.n == 0).count();
    let count = d.loot.iter().filter(|v| v.expires > d.time).count();
    let cards=[
        (u.tr("品质与槽位","Quality & slots"),
         u.tr("右上角刻度表示品质，不是空槽数。下方数字是该品质装备能容纳的词条数。","Top-right marks show quality, not free slots. Numbers below show total affix slots.")),
        (u.tr("看懂元素角标","Element symbols"),
         u.tr("右下角从左到右：闪电连锁、雪花减速、火焰爆破。图标只代表这件装备，不代表全身。","Bottom right: bolt chains, snowflake slows, flame blasts. Icons describe this item only.")),
        (u.tr("换装前保留好词条","Save an affix"),
         u.tr("熔炉 → 词条转移。留一个背包空格，选背包里的旧装备，点已有词条提取符石。","At the forge, leave one bag space. Select old gear in your bag and click an affix to extract it.")),
        (u.tr("先捡哪一件？","Which drop is next?"),
         u.tr("光柱表示整堆最高品质，名称才是下一件。优先捡能装下的最近物品，距离相同先捡快过期的。","Beams show the best quality in a pile. The label shows the nearest item that fits. Ties favor earlier expiry."))
    ];
    let notes=[String::new(),
        u.tr("多种元素可以共存，同种只取最高阶。换好装备后，打开「配装」查看实际生效的元素。","Different elements combine. Only the highest tier of each counts. Check Builds after swapping gear.").into(),
        u.tr("选新装备，再选符石和空槽。镶嵌会消耗符石，保留词条阶数；同件装备不能重复镶嵌同类。","Pick new gear, the rune, then a free slot. This uses the rune but keeps its tier. No duplicates per item.").into(),
        if d.en{format!("On death, one worn item or weapon and 1–3 single bag items drop randomly. Hold {key} nearby. Death drops last 20 min; respawn beside the nearest sleep hut or on the spawn island.")}else{format!("死亡随机掉落一件穿戴装备或武器，再掉背包 1–3 件单件物品。靠近按住 {key} 拾取；死亡掉落保留 20 分钟，重生在最近睡眠屋旁或出生岛。")}
    ];
    for (i, (title, line)) in cards.into_iter().enumerate() {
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
        let s = example(IDS[i], 4);
        let rect = Rect::new(p.x - 33., p.y - 33., 66., 66.);
        if i < 2 {
            u.boxy(rect, 0x183949);
            gear::border(s, rect);
        }
        u.icon(s.id, p, 56.);
        if i < 2 {
            gear::badges(s, rect);
        }
        u.text(title, vec2(411., r.y + 25.), 21, GOLD, 270.);
        u.text(
            u.tr("查看物品  >", "Item  >"),
            vec2(1026., r.y + 25.),
            15,
            MINT,
            128.,
        );
        u.text(line, vec2(679., r.y + 54.), 18, PAPER, 793.);
        if i == 0 {
            for (j, name) in gear::GRADES.iter().enumerate() {
                let slots = gear::cap(example(IDS[0], j as u8));
                u.text(
                    &format!("{} · {slots}", name[d.en as usize]),
                    vec2(363. + 158. * j as f32, r.y + 81.),
                    17,
                    gear::COLORS[j],
                    150.,
                );
            }
        } else {
            u.text(&notes[i], vec2(679., r.y + 81.), 17, MINT, 793.);
        }
        let state = match (i, d.en) {
            (1, true) => "Example · 3 elements".into(),
            (1, false) => "示例 · 三元素共存".into(),
            (2, true) => format!("Free bag slots: {space}"),
            (2, false) => format!("当前背包空格：{space}"),
            (3, true) => format!("Your unclaimed drops: {count}"),
            (3, false) => format!("个人未拾取掉落：{count}"),
            _ => String::new(),
        };
        if !state.is_empty() {
            u.text(
                &state,
                vec2(760., r.y + 25.),
                17,
                if i == 2 && space == 0 { 0xff996b } else { MINT },
                370.,
            );
        }
    }
}
