//! HUD 不复制背包状态；底栏永远映射 56..64。
use crate::{climate, game::Game, items, ui, ui::Ui};
use macroquad::prelude::*;
mod guidance;
pub fn button(i: usize) -> Rect {
    let b = crate::viewport::bounds();
    Rect::new(966. + 100. * i as f32 - b.x, 16. + b.y, 94., 42.)
}
/// 仅创造岛房主可见。绘制与点击共用同一矩形，紧挨背包左侧。
pub fn rule_button(d: &crate::save::Island) -> Option<Rect> {
    let bag = button(0);
    d.can_switch_rules()
        .then(|| Rect::new(bag.x - 176., bag.y, 170., bag.h))
}

pub fn cell(i: usize) -> Rect {
    cell_in(i, crate::viewport::bounds())
}
pub fn cell_in(i: usize, view: Rect) -> Rect {
    Rect::new(384. + 64. * i as f32, 638. - view.y, 62., 62.)
}
// 重击共用角色计时，不随换手重置；切换到短 CD 武器时剩余值也可能更大。
// 向上取整至十分之一秒，避免仍在冷却却显示 0.0 s。
pub(crate) fn heavy_state(d: &crate::save::Island) -> (String, u32) {
    let left = (d.heavy_until - d.time).max(0.);
    if left > 0. {
        let label = if d.en { "Left" } else { "剩余" };
        (
            format!("{label} {:.1} s", (left * 10.).ceil() / 10.),
            ui::GOLD,
        )
    } else {
        ((if d.en { "Ready" } else { "已就绪" }).into(), ui::MINT)
    }
}

fn skill_rect(top: f32) -> Rect {
    Rect::new(916., 628. - top, 348., 82.)
}

fn skill_hint(d: &crate::save::Island, u: &Ui, id: usize, top: f32) {
    use crate::input::Bind::{Heavy, Normal};
    let (state, tint) = heavy_state(d);
    if ui::touch_hints() {
        // 触屏选中武器后，固定显示底部两行，不让详细属性卡遮住场景和操作按钮。
        let bar = skill_rect(top);
        let r = Rect::new(bar.x, bar.y + 16., bar.w, 58.);
        u.boxy(r, ui::INK);
        let label = format!(
            "{} · {} {}",
            items::name(id, d.en),
            u.tr("重击", "Heavy"),
            state
        );
        u.text(&label, r.center() - vec2(0., 12.), 17, tint, r.w - 18.);
        u.text(
            u.tr(
                "点按助瞄 · 滑动手瞄 · 背包收起",
                "Tap: assist · Drag: aim · Stow in bag",
            ),
            r.center() + vec2(0., 12.),
            15,
            ui::PAPER,
            r.w - 18.,
        );
        return;
    }
    let keys = &d.settings.keys;
    let mut skill = crate::skills::attack(id, true);
    if crate::ruins::at(&d.world, d.player).is_some_and(|r| r.plan.theme.is_some()) {
        skill = skill.in_raid();
    }
    let cd = skill.cooldown(&crate::gear::Loadout::current(d));
    let r = skill_rect(top);
    let row = |x, y| vec2(r.x + x, r.y + y);
    u.boxy(r, ui::INK);
    let attack = format!(
        "{} / {} {}",
        u.tr("左键", "LMB"),
        keys.label(Normal),
        u.tr("普攻", "Attack")
    );
    let heavy = keys.label(Heavy);
    u.text(&attack, row(79., 18.), 16, ui::PAPER, 138.);
    u.text(
        &format!("{}  {}", heavy, skill.name(d.en)),
        row(250., 18.),
        18,
        ui::GOLD,
        174.,
    );
    u.text(
        &skill.description(d.en),
        row(174., 42.),
        16,
        ui::MINT,
        r.w - 24.,
    );
    u.text(
        &format!("CD  {cd:.2} s"),
        row(79., 64.),
        16,
        ui::PAPER,
        138.,
    );
    u.text(&state, row(250., 64.), 17, tint, 174.);
}

pub fn draw(g: &Game, u: &Ui, world_cursor: Vec2) {
    draw_session(g, u, world_cursor, false, false);
}
pub fn draw_session(g: &Game, u: &Ui, world_cursor: Vec2, online: bool, placing: bool) {
    let d = &g.data;
    let view = crate::viewport::bounds();
    let top = view.y;
    crate::viewport::at_corner(|| crate::food::draw(d, u));
    let low = d.stats.hunger <= 20. || d.stats.thirst <= 20.;
    if low {
        let pulse = (get_time() as f32 * 2.2).sin().abs() * 0.16 + 0.06;
        let edge = Color::new(0.9, 0.03, 0.03, pulse);
        // 红边与状态栏共用界面坐标；原因显示在饱食和水分条下方。
        draw_rectangle(view.x, top, view.w, 12., edge);
        draw_rectangle(view.x, view.bottom() - 12., view.w, 12., edge);
        draw_rectangle(view.x, top, 12., view.h, edge);
        draw_rectangle(view.right() - 12., top, 12., view.h, edge);
    }
    d.bonds.draw(d, u);
    crate::wild::bar(d, u);
    g.line.draw(d, world_cursor - g.origin(), u);
    u.boxy(Rect::new(220., 16. + top, 316., 42.), ui::INK);
    u.text(
        &climate::status(d.time, d.en),
        vec2(378., 37. + top),
        18,
        ui::MINT,
        290.,
    );
    u.boxy(crate::lan::tab(), ui::INK);
    u.text(
        &format!(
            "{} · {}",
            d.name,
            if d.challenge {
                u.tr("挑战", "Challenge")
            } else {
                d.rules.name(d.en)
            }
        ),
        vec2(645., 37. + top),
        18,
        ui::GOLD,
        188.,
    );
    if let Some(r) = rule_button(d) {
        let label = if d.rules.creative() {
            u.tr("切换到生存", "Switch to Survival")
        } else {
            u.tr("切换到创造", "Switch to Creative")
        };
        u.button(r, label, false);
    }
    let bag = format!(
        "{} {}",
        u.tr("背包", "Bag"),
        d.settings.keys.label(crate::input::Bind::Bag)
    );
    let bag = if ui::touch_hints() {
        u.tr("背包", "Bag")
    } else {
        bag.as_str()
    };
    let party = if online {
        u.tr("联机", "LAN")
    } else {
        u.tr("选角", "Cast")
    };
    for (i, label) in [bag, party, u.tr("菜单", "Menu")].iter().enumerate() {
        u.button(button(i), label, i == 2)
    }
    u.boxy(Rect::new(374., 628. - top, 530., 82.), ui::INK);
    if let Some(id) = g.hand().filter(|&id| crate::gear::weapon(id)) {
        skill_hint(d, u, id, top);
    }
    if let Some(fraction) = g.meal_progress() {
        u.boxy(Rect::new(542., 420., 196., 40.), ui::INK);
        u.text(
            u.tr("进食中 · 松开取消", "Eating · Release to stop"),
            vec2(640., 434.),
            15,
            ui::PAPER,
            184.,
        );
        u.boxy(Rect::new(550., 448., 180. * fraction, 5.), ui::MINT);
    }
    let mut tip = None;
    for i in 0..8 {
        let r = cell(i);
        if !ui::touch_hints() {
            u.boxy(Rect::new(r.x + 4., r.y - 24., 54., 23.), ui::INK);
            u.text(
                d.settings.keys.hot_label(i),
                r.center() - vec2(0., 42.),
                15,
                ui::PAPER,
                60.,
            );
        }
        let s = d.bag[56 + i];
        let active = i == d.selected;
        u.boxy(
            r,
            if active {
                ui::GOLD
            } else if r.contains(u.cursor) {
                ui::MINT
            } else {
                0x497477
            },
        );
        if active {
            u.boxy(Rect::new(r.x + 4., r.y + 4., 54., 54.), 0x875b3c)
        }
        crate::gear::border(s, r);
        if s.n > 0 {
            u.bag_icon(d, s.id, r.center(), 46.);
            crate::gear::badges(s, r);
            if s.id == crate::items::CANTEEN {
                let b = Rect::new(r.right() - 37., r.bottom() - 22., 34., 18.);
                u.boxy(b, ui::INK);
                u.text(
                    &format!("{}/5", s.drinks()),
                    b.center(),
                    15,
                    if s.drinks() > 0 { ui::MINT } else { ui::GOLD },
                    31.,
                );
            } else if s.n > 1 {
                u.text(
                    &s.n.to_string(),
                    r.center() + vec2(16., 20.),
                    15,
                    ui::PAPER,
                    26.,
                )
            }
            if r.contains(u.cursor) && !(ui::touch_hints() && crate::gear::weapon(s.id)) {
                tip = Some((s, r))
            }
        }
    }
    // 触屏松手后光标仍停在快捷栏；有操作提示时别让物品名一直挡住它。
    if (tip.is_none() || ui::touch_hints())
        && let Some(text) = guidance::text(g, world_cursor - g.origin(), ui::touch_hints(), placing)
    {
        let text = ui::desktop_hint(text);
        let w = (measure_text(&text, Some(u.font), 17, 1.).width + 32.).min(528.);
        let r = Rect::new(640. - w * 0.5, 574. - top, w, 32.);
        u.boxy(r, ui::INK);
        u.text(&text, r.center(), 17, ui::MINT, w - 20.);
        tip = None;
    }
    let s = if let Some((s, r)) = tip {
        if crate::gear::unique(s.id) {
            crate::inventory::tooltip::draw(d, u, s, r);
            return;
        }
        items::name(s.id, d.en)
    } else if g.ttl > 0. {
        &g.message
    } else {
        ""
    };
    if !s.is_empty() {
        if tip.is_some() {
            let w = (measure_text(s, Some(u.font), 14, 1.).width + 20.).clamp(64., 182.);
            u.boxy(Rect::new(u.cursor.x - w / 2., 574. - top, w, 26.), ui::INK);
            u.text(s, vec2(u.cursor.x, 587. - top), 14, ui::PAPER, w - 12.);
            return;
        }
        let width = (measure_text(s, Some(u.font), 19, 1.).width + 42.).clamp(120., 630.);
        // 地牢顶部留给首领血条与下一招，打断提示移到快捷栏上方。
        let y = if crate::ruins::region(d.player).is_some() {
            584.
        } else {
            100.
        };
        u.boxy(Rect::new(640. - width / 2., y - 20., width, 40.), ui::INK);
        u.text(s, vec2(640., y), 19, ui::PAPER, width - 20.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heavy_hint_fits_and_never_reports_ready_early() {
        let mut d = crate::save::Island {
            time: 99.99,
            heavy_until: 100.,
            ..Default::default()
        };
        assert_eq!(heavy_state(&d), ("剩余 0.1 s".into(), ui::GOLD));
        d.time = 100.;
        d.en = true;
        assert_eq!(heavy_state(&d), ("Ready".into(), ui::MINT));
        for size in [vec2(1280., 720.), vec2(1280., 960.), vec2(1920., 1080.)] {
            let frame = crate::viewport::centered(size);
            let hint = skill_rect(frame.y);
            assert!(hint.left() > 904. && hint.right() < frame.right());
            assert_eq!(hint.bottom(), frame.bottom() - 10.);
        }
    }
}
