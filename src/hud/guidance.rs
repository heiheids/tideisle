//! 快捷栏上方只显示一条当前可用的操作，不写聊天或存档。
use crate::{game::Game, industry, items, lighting, settlement};
use macroquad::prelude::Vec2;

pub(super) fn text(g: &Game, p: Vec2, touch: bool, placing: bool) -> Option<&'static str> {
    let d = &g.data;
    if g.work.is_some()
        || g.line.active()
        || g.meal_progress().is_some()
        || crate::ruins::region(d.player).is_some()
    {
        return None;
    }
    let tr = |zh: &'static str, en: &'static str| if d.en { en } else { zh };
    let hand = g.hand();
    let site = g.placing();
    if touch && placing && site.is_none() {
        return Some(tr(
            "更多 → 关闭「放置」，恢复点按和长按",
            "More → turn off Place to tap or hold normally",
        ));
    }
    if hand == Some(items::LEASH) {
        return Some(match (crate::wild::leading(d), touch) {
            (true, true) => tr("牵引中 · 长按牵着的动物松绳", "Leading · Hold the animal to release"),
            (true, false) => tr("牵引中 · 右键牵着的动物松绳", "Leading · Right-click the animal to release"),
            (false, true) => tr("轻点温和动物牵住 · 长按动物松绳", "Tap a gentle animal to lead · Hold to release"),
            (false, false) => tr("左键点温和动物牵住 · 右键松绳", "Left-click a gentle animal to lead · RMB to release"),
        });
    }
    if hand == Some(items::RAKE) {
        return Some(if touch { tr("长按空耕地恢复原貌 · 有作物时先收获", "Hold an empty plot to restore it · Harvest first") }
            else { tr("右键空耕地恢复原貌 · 有作物时先收获", "Right-click an empty plot to restore it · Harvest first") });
    }
    if hand == Some(items::RANCH_FENCE) {
        return Some(if touch { tr("更多 → 放置 · 围成一圈，玩家可自由穿过", "More → Place · Close the pen; players can walk through") }
            else { tr("Alt＋右键围成一圈 · 玩家可穿过，动物需牵引", "Alt+RMB to enclose · Players and led animals pass") });
    }
    if !placing && p.distance(d.player) <= crate::game::REACH {
        if hand.is_none() && industry::cable_at(&d.world, p).is_some() {
            return Some(if touch { tr("空手开启「强化」轻点，只回收底层电缆", "Empty hand + Boost: tap to recover only the cable") }
                else { tr("空手 Shift＋左键只回收底层电缆", "Empty hand + Shift+LMB: recover only the cable") });
        }
        // 水分尚高时点击水面仍可寻路，提示本身不拦截移动。
        if hand.is_none() && d.water.fresh(p, d.time) {
            return Some(if items::count(&d.bag, items::CANTEEN) == 0 {
                tr(
                    "先在工作台用 1 个铜锭做水壶 · 浆果也能补水",
                    "Craft a canteen with 1 copper bar · Berries hydrate too",
                )
            } else if touch {
                tr(
                    "选中水壶，长按淡水装水",
                    "Select a canteen and hold fresh water to fill",
                )
            } else {
                tr(
                    "选中水壶，右键淡水装水",
                    "Select a canteen and right-click fresh water to fill",
                )
            });
        }
        if lighting::hit(d, p).is_some() {
            return Some(if touch {
                tr(
                    "更多 → 强化，再点灯具回收",
                    "More → Boost, then tap the light to recover it",
                )
            } else {
                tr("Shift＋左键回收灯具", "Shift+LMB to recover this light")
            });
        }
        if settlement::hit(&d.world, p).is_some_and(|h| !settlement::crop(h.id))
            || industry::pick(&d.world, p).is_some()
        {
            return Some(if touch {
                tr(
                    "搬迁：清空后持镐，更多 → 强化，点建筑回收",
                    "Empty it, equip a pickaxe, then More → Boost and tap",
                )
            } else {
                tr(
                    "搬迁：清空后持镐，Shift＋左键回收再放置",
                    "Empty it, then Shift+LMB with a pickaxe to move it",
                )
            });
        }
    }
    let id = hand?;
    let tip = match id {
        items::CANTEEN if d.bag[56 + d.selected].drinks() == 0 => {
            crate::water::refill_hint(d.en, touch)
        }
        items::CANTEEN => {
            if touch {
                tr(
                    "点「进食」喝水 · 长按淡水装满",
                    "Tap Eat to drink · Hold fresh water to fill",
                )
            } else {
                tr(
                    "对准角色按住右键喝水 · 右键淡水装满",
                    "Hold RMB on yourself to drink · RMB on water to fill",
                )
            }
        }
        32 | 36 | 39 => {
            if touch {
                tr(
                    "点内陆空地挖集水坑，两天蓄满 · 长按挖土沙",
                    "Tap inland for water in 2 days · Hold to dig terrain",
                )
            } else {
                tr(
                    "左键内陆空地挖集水坑，两天蓄满 · 右键挖土沙",
                    "LMB inland for water in 2 days · RMB to dig terrain",
                )
            }
        }
        384..=387 => {
            if touch {
                tr(
                    "长按泥土翻耕 · 换种子后轻点耕地播种",
                    "Hold soil to till · Select seeds and tap tilled soil",
                )
            } else {
                tr(
                    "右键泥土翻耕 · 换种子后左键播种",
                    "RMB on soil to till · LMB with seeds to sow",
                )
            }
        }
        8 | 325..=330 | industry::catalog::RUBBER_TREE => {
            if touch {
                tr(
                    "砍树后记得补种 · 更多 → 放置，点空地种树",
                    "Replant after cutting · More → Place, tap clear land",
                )
            } else {
                tr(
                    "砍树后记得补种 · Alt＋右键空地种树",
                    "Replant after cutting · Alt+RMB on clear land",
                )
            }
        }
        75 => {
            if touch {
                tr(
                    "点「进食」补给 · 更多 → 放置，点空地种浆果",
                    "Tap Eat to consume · More → Place to plant berries",
                )
            } else {
                tr(
                    "对准角色按住右键吃浆果 · Alt＋右键空地种植",
                    "Hold RMB on yourself to eat · Alt+RMB to plant berries",
                )
            }
        }
        _ if site.is_some_and(settlement::crop) => {
            if touch {
                tr(
                    "工作台做石锄，长按泥土翻耕 · 轻点耕地播种",
                    "Hoe at bench · Hold soil to till · Tap tilled soil to sow",
                )
            } else {
                tr(
                    "工作台做石锄，右键翻耕 · 左键耕地播种",
                    "Craft a hoe at a bench · RMB to till · LMB to sow",
                )
            }
        }
        31 | 35 | 38 => {
            if touch {
                tr(
                    "点矿石采集 · 更多 → 强化，点建筑回收",
                    "Tap ore to mine · More → Boost, tap to recover buildings",
                )
            } else {
                tr(
                    "左键采矿 · Shift＋左键回收建筑",
                    "LMB to mine · Shift+LMB to recover buildings",
                )
            }
        }
        30 | 34 | 37 => {
            if touch {
                tr(
                    "点树砍伐 · 成树不再生，记得种回树苗",
                    "Tap to chop · Trees need replanting",
                )
            } else {
                tr(
                    "左键砍树 · 成树不再生，记得种回树苗",
                    "LMB to chop · Replant saplings to grow new trees",
                )
            }
        }
        2 | 285 => {
            if touch {
                tr(
                    "更多 → 放置，点挖过的小格回填",
                    "More → Place, tap a dug cell to backfill",
                )
            } else {
                tr(
                    "Alt＋右键回填挖过的小格",
                    "Alt+RMB on a dug cell to backfill",
                )
            }
        }
        26 | 289..=291 => return None,
        _ if site.is_some() => {
            if touch && placing {
                tr(
                    "按住拖动预览，松开放置 · 移到快捷栏松开取消",
                    "Drag to preview · Release to place or cancel on hotbar",
                )
            } else if touch {
                tr(
                    "更多 → 放置，点目标位置 · 持镐开「强化」可回收建筑",
                    "More → Place, then tap · Pickaxe + Boost to recover",
                )
            } else {
                tr(
                    "Alt＋右键放置 · 持镐 Shift＋左键回收建筑",
                    "Alt+RMB to place · Shift+LMB with pickaxe to recover",
                )
            }
        }
        _ if crate::food::eat_seconds(id).is_some() => {
            if touch {
                tr("点「进食」使用手中食物", "Tap Eat to use the selected food")
            } else {
                tr(
                    "对准角色按住右键进食，松开取消",
                    "Hold RMB on yourself to eat · Release to cancel",
                )
            }
        }
        _ => return None,
    };
    Some(tip)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Stack;
    #[test]
    fn instructions_follow_tool_language_and_input() {
        let mut g = Game::default();
        let p = Vec2::splat(600.);
        for (id, pc, phone) in [
            (52, "Alt", "更多"),
            (31, "Shift", "强化"),
            (8, "种树", "种树"),
            (30, "树苗", "树苗"),
            (384, "右键", "长按"),
            (422, "耕地", "耕地"),
            (32, "左键", "集水坑"),
            (75, "吃浆果", "进食"),
            (items::CANTEEN, "角色", "进食"),
        ] {
            g.data.bag[56 + g.data.selected] = Stack {
                id,
                n: 1,
                ..Default::default()
            };
            for touch in [false, true] {
                g.data.en = false;
                let zh = text(&g, p, touch, false).unwrap();
                assert!(zh.contains(if touch { phone } else { pc }), "{id}: {zh}");
                g.data.en = true;
                let en = text(&g, p, touch, false).unwrap();
                assert_ne!(zh, en);
                if touch {
                    assert!(!zh.contains('键') && !en.contains("MB"));
                }
            }
        }
        g.data.bag[56 + g.data.selected].reforges = 5;
        assert!(text(&g, p, true, false).unwrap().starts_with("Empty"));
        assert!(text(&g, p, true, true).unwrap().contains("turn off Place"));
    }
    #[test]
    fn empty_hand_can_discover_building_recovery() {
        let mut g = Game::default();
        g.data.en = false;
        g.data.world.fires.push(g.data.player);
        assert!(
            text(&g, g.data.player, false, false)
                .unwrap()
                .contains("Shift")
        );
        assert!(
            text(&g, g.data.player, true, false)
                .unwrap()
                .contains("强化")
        );
        assert!(text(&g, Vec2::splat(600.), false, false).is_none());
    }
}
