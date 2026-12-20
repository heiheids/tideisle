//! 航向页只提供可选目标，不写入海图标记。地牢坐标独立，必须先映射回入口岛。
use super::*;
use crate::{
    dungeon, ruins, travel,
    world::{self, Isle, World},
};
pub(super) const TAB: usize = 11;
pub(super) const IDS: [usize; 4] = [26, 35, 38, travel::STONE];

fn nearest<'w>(
    w: &'w World,
    explored: &crate::maps::Exploration,
    origin: Vec2,
    outer: bool,
) -> Option<&'w Isle> {
    w.isles
        .iter()
        .filter(|i| {
            i.special() == 0
                && (i.ore >= 16) == outer
                && explored.contains(i.p)
                && dungeon::site(&w.isles, i)
        })
        .min_by(|a, b| {
            origin
                .distance_squared(a.p)
                .total_cmp(&origin.distance_squared(b.p))
        })
}

// 海图以屏幕上方为北，角度从东顺时针增长。
fn bearing(delta: Vec2, en: bool) -> &'static str {
    if delta.length() < 108. {
        return if en { "At gate" } else { "门边" };
    }
    let sector = ((delta.y.atan2(delta.x) / std::f32::consts::FRAC_PI_4).round() as i32)
        .rem_euclid(8) as usize;
    if en {
        ["E", "SE", "S", "SW", "W", "NW", "N", "NE"][sector]
    } else {
        ["东", "东南", "南", "西南", "西", "西北", "北", "东北"][sector]
    }
}

fn network_hint(n: usize, carried: u32, en: bool) -> &'static str {
    let pair = match (n, carried) {
        (0, 0) => (
            "可从首领处取得宝石。点这里查配方，在营地和目的岛各放一座传送石。",
            "Bosses drop gems. Click for the recipe. Place a stone at camp and another on an island.",
        ),
        (0, _) => (
            "先在常用营地放一座，再带一座去远岛。只放一座时列表里还没有目的地。",
            "Place one at camp and another on a distant island. One stone alone has no destinations.",
        ),
        (1, _) => (
            "已有起点。把第二座放到常去的岛上，靠近任意一座右键打开目的地列表。",
            "Place a second stone on a favorite island. Right-click either stone up close to pick a destination.",
        ),
        _ => (
            "靠近传送石右键选目的地。若落点被堵住或积水，先清理落点再试。",
            "Right-click a nearby stone to travel. Check for obstacles or water if arrival is blocked.",
        ),
    };
    if en { pair.1 } else { pair.0 }
}

pub(crate) fn destination(d: &Island, outer: bool) -> Option<Vec2> {
    if ruins::at(&d.world, d.player).is_some() {
        return None;
    }
    nearest(&d.world, &d.explored, d.player, outer).map(|isle| isle.p)
}
fn locate(i: usize) -> Rect {
    Rect::new(858., tip(i).y + 6., 108., 35.)
}
impl Book {
    // 只有独立按钮触发导航；卡片其余区域保留原本的配方跳转。
    pub fn route_click(&self, d: &Island, c: &Controls) -> Option<bool> {
        if self.tab != TAB || !c.pressed {
            return None;
        }
        (1..=2)
            .find(|&i| locate(i).contains(c.pointer) && destination(d, i == 2).is_some())
            .map(|i| i == 2)
    }
}

pub(super) fn draw(d: &Island, u: &Ui) {
    let room = ruins::at(&d.world, d.player);
    let origin = room.as_ref().map_or(d.player, |r| r.isle.p);
    let bag = |id| items::count(&d.bag, id);
    let pick = [31, 35, 38].into_iter().rev().find(|&id| bag(id) > 0);
    let raft = bag(26) > 0;
    let key = d.settings.keys.label(crate::input::Bind::Map);
    let placed = d
        .world
        .built
        .iter()
        .filter(|s| s.id == travel::STONE)
        .count();
    let carried = bag(travel::STONE);
    for (i, id) in IDS.into_iter().enumerate() {
        let r = tip(i);
        u.boxy(
            r,
            if r.contains(u.cursor) {
                0x317785
            } else {
                0x205563
            },
        );
        u.icon(id, vec2(224., r.y + 51.), 62.);
        let title = [
            u.tr("出航准备", "Before sailing"),
            u.tr("中圈 · 9 级首领", "Mid · Lv9 boss"),
            u.tr("外圈 · 12 级首领", "Outer · Lv12 boss"),
            u.tr("传送网络", "Waystones"),
        ][i];
        let (state, line, note) = match i {
            0 if d.rules.creative() => (
                u.tr("创造 · 无需木筏", "Creative · No raft needed").into(),
                u.tr(
                    "直接走上海面，涨潮也能通行。下方航线仅供探索参考。",
                    "Walk on water at any tide. The routes below are optional.",
                )
                .into(),
                if crate::ui::touch_hints() {
                    u.tr(
                        "海图上方为北。未选图形时，长按目的地传送。",
                        "North is up. With no icon selected, hold the chart to teleport.",
                    )
                    .into()
                } else if d.en {
                    format!("Open chart [{key}] and right-click to teleport. North is up.")
                } else {
                    format!("按 {key} 打开海图，上方为北，右键传送。")
                },
            ),
            0 => {
                let state = if raft {
                    u.tr("木筏已携带", "Raft packed")
                } else {
                    u.tr("背包里没有木筏", "No raft in bag")
                };
                let line = if raft {
                    u.tr("1 级初期、2 级中期可直接进入。3 级大型地牢需战斗 8 级、携带 4 阶武器、穿戴护甲值 32。","Tiers 1–2 are open. Tier 3 requires combat Lv.8, a tier 4 weapon in bag and 32 armor worn.")
                } else {
                    u.tr("出海需要把木筏放在背包里。点这张卡查看材料，先备好食物和水再远航。","Keep a raft in your bag to sail. Click for materials and pack food and water before leaving.")
                };
                let note=match (room.is_some(),d.en){
                    (true,true)=>"Bearings start at this ruin's island gate. Return through the gold gate to sail.".into(),
                    (true,false)=>"地牢内以入口岛的石门为起点。由金色石门返回海面后再出航。".into(),
                    (false,_) if crate::ui::touch_hints()=>u.tr("海图上方为北。选图形后长按目标岛标记。", "North is up. Pick an icon and hold the island to pin it.").into(),
                    (false,true)=>format!("From your position · Open chart [{key}]. North is up. Right-click to pin an island."),
                    _=>format!("方位从你所在位置算起。按 {key} 打开海图，上方为北，右键标记目标岛。"),
                };
                (state.to_owned(), line.to_owned(), note)
            }
            1 | 2 => {
                if let Some(isle) = nearest(&d.world, &d.explored, origin, i == 2) {
                    let delta = isle.p - origin;
                    let dir = bearing(delta, d.en);
                    let ore = items::name(isle.ore, d.en);
                    let biome = isle.biome.name(d.en);
                    let line = if room.is_some() && delta == Vec2::ZERO {
                        format!(
                            "{} · {biome} · {ore}",
                            u.tr("当前地牢的入口岛", "This ruin's island")
                        )
                    } else if d.en {
                        format!(
                            "Nearest gate: {dir} · {biome} · {ore} · {:.0} px straight line",
                            delta.length()
                        )
                    } else {
                        format!(
                            "最近的入口岛：{dir} · {biome} · {ore} · 直线距离 {:.0} 像素",
                            delta.length()
                        )
                    };
                    let ready = pick.is_some_and(|p| items::tier(p) >= world::required(isle.ore));
                    let state = if ready {
                        u.tr("背包有合适的镐", "Pickaxe packed")
                    } else {
                        u.tr("缺少合适的镐", "Better pick needed")
                    };
                    let note = if !ready {
                        u.tr("想采矿可点这张卡查看镐的配方。只想挑战首领，可以直接寻找青色石门。","Click for the pickaxe recipe, or skip mining and look for the teal gate.")
                    } else if i == 1 {
                        u.tr("带上镐采矿，或右键青色石门挑战守卫。绿十字标记可恢复生命的泉水。","Mine the ore or right-click the teal gate. Green crosses mark healing springs.")
                    } else {
                        u.tr("2 级宝匣必出 4 阶武器，守卫可掉 4 阶护甲。首领前摇短，提前留好退路。","Tier 2 vaults give T4 weapons; guards can drop T4 armor. Dodge bosses early.")
                    };
                    (state.into(), line, note.into())
                } else {
                    (
                        String::new(),
                        u.tr(
                            "还没有探索到这类入口。",
                            "No gate of this type discovered yet.",
                        )
                        .into(),
                        String::new(),
                    )
                }
            }
            _ => {
                let state = if d.en {
                    format!("Placed: {placed} · Packed: {carried}")
                } else {
                    format!("已放置 {placed} 座 · 随身 {carried} 座")
                };
                let cost = ingredients(id)
                    .into_iter()
                    .map(|(mat, n)| format!("{} {}/{}", items::name(mat, d.en), bag(mat), n))
                    .collect::<Vec<_>>()
                    .join("   ");
                (
                    state,
                    network_hint(placed, carried, d.en).into(),
                    format!(
                        "{}  {cost}",
                        u.tr("制作一座 · 随身 / 所需：", "One stone · Bag / cost:")
                    ),
                )
            }
        };
        u.text(title, vec2(411., r.y + 25.), 21, GOLD, 270.);
        if (1..=2).contains(&i) && destination(d, i == 2).is_some() {
            if d.id == 0 {
                let button = locate(i);
                u.text(
                    u.tr("入岛后定位", "Join to locate"),
                    vec2(button.center().x, r.y + 25.),
                    15,
                    PAPER,
                    button.w,
                );
            } else {
                u.button(locate(i), u.tr("看海图", "Chart"), false);
            }
            u.text(&state, vec2(701., r.y + 25.), 17, MINT, 277.);
        } else {
            u.text(&state, vec2(760., r.y + 25.), 17, MINT, 370.);
        }
        u.text(
            u.tr("查配方  >", "Recipe  >"),
            vec2(1026., r.y + 25.),
            15,
            MINT,
            128.,
        );
        u.text(
            &crate::ui::guide_text(&line),
            vec2(679., r.y + 54.),
            18,
            PAPER,
            793.,
        );
        u.text(
            &crate::ui::guide_text(&note),
            vec2(679., r.y + 81.),
            17,
            MINT,
            793.,
        );
    }
}

#[test]
fn directions_and_gate_tools_match_world() {
    for (k, name) in ["E", "SE", "S", "SW", "W", "NW", "N", "NE"]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            bearing(
                Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4) * 200.,
                true
            ),
            name
        );
    }
    assert_eq!(bearing(Vec2::ZERO, false), "门边");
    for seed in 0..32 {
        let w = World::seeded(seed);
        let mut explored = crate::maps::Exploration::default();
        assert!(nearest(&w, &explored, Vec2::ZERO, false).is_none());
        for i in &w.isles {
            explored.reveal(i.p);
        }
        for outer in [false, true] {
            for origin in [Vec2::ZERO, vec2(-3800., 1550.)] {
                let isle = nearest(&w, &explored, origin, outer).unwrap();
                assert_eq!(
                    world::required(isle.ore),
                    items::tier(IDS[1 + outer as usize])
                );
                assert!(
                    w.isles
                        .iter()
                        .filter(|i| i.special() == 0
                            && (i.ore >= 16) == outer
                            && dungeon::site(&w.isles, i))
                        .all(|i| origin.distance(i.p) >= origin.distance(isle.p))
                );
            }
        }
    }
    for id in IDS {
        assert!(!ingredients(id).is_empty());
    }
}
