//! 木屋休息：房主在全黑时一次结算世界时间，不模拟整夜的敌人、移动和生存消耗。
use crate::{
    input::Controls,
    save::Island,
    ui::{GOLD, INK, MINT, PAPER, Ui},
    viewport,
};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

const TOTAL: f32 = 2.;
const MID: f32 = TOTAL * 0.5;
const PANEL: Rect = Rect::new(374., 204., 532., 312.);
const YES: Rect = Rect::new(650., 440., 216., 48.);
const NO: Rect = Rect::new(414., 440., 216., 48.);

/// 只存剩余过渡时间。读档时 <= MID 表示已经跳时，不能再次结算。
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Rest {
    remaining: f32,
}

pub fn active(d: &Island) -> bool {
    d.rest.remaining > 0.
}
pub fn valid(d: &Island) -> bool {
    (0.0..=TOTAL).contains(&d.rest.remaining)
}

/// 最近确认睡眠的木屋旁安全位置；木屋被拆后回到出生岛。
pub fn respawn(d: &Island) -> Vec2 {
    let Some(house) = d.last_sleep.filter(|p| d.world.built.iter().any(|s| s.id == 1 && s.p == *p)) else {
        return crate::world::SPAWN;
    };
    [vec2(0., 82.), vec2(82., 0.), vec2(-82., 0.), vec2(0., -82.), vec2(0., 120.)]
        .into_iter()
        .map(|q| house + q)
        .find(|p| crate::shore::land(&d.world, *p, d.time) && !crate::settlement::blocked(&d.world, *p))
        .unwrap_or(crate::world::SPAWN)
}

// 08:00 开局，240 秒一天，首次 06:00 为 t=220。过午夜仍只跳到最近的清晨。
fn morning(t: f32) -> f32 {
    let day = ((f64::from(t) + 20.) / 240.).floor();
    (day * 240. + 220.) as f32
}

fn nearby(d: &Island, i: usize) -> bool {
    d.world
        .built
        .get(i)
        .is_some_and(|s| s.id == 1 && s.p.distance(d.player) <= 148.)
}

pub fn input(d: &mut Island, i: usize, c: &Controls) -> bool {
    // 确认时重查设施，防止联机期间其他玩家拆除或替换木屋。
    if active(d)
        || d.spirit
        || d.stats.hp <= 0.
        || !nearby(d, i)
        || c.back
        || c.right
        || c.pack
        || c.bag
    {
        return true;
    }
    if c.pressed && YES.contains(c.pointer) {
        d.rest.remaining = TOTAL;
        d.last_sleep = d.world.built.get(i).map(|site| site.p);
        return true;
    }
    c.pressed && (NO.contains(c.pointer) || !PANEL.contains(c.pointer))
}

pub fn tick(d: &mut Island, dt: f32) {
    if !active(d) || d.seat != 0 || !dt.is_finite() || dt <= 0. {
        return;
    }
    let before = d.rest.remaining;
    d.rest.remaining = (before - dt).max(0.);
    if before <= MID || d.rest.remaining > MID {
        return;
    }
    let wake = morning(d.time);
    let span = (f64::from(wake) - f64::from(d.time) - d.residual).max(0.) as f32;
    // 睡眠跳过的世界时间不占用死亡掉落的找回时间。
    for v in d.loot.iter_mut().chain(d.others.iter_mut().flat_map(|h| &mut h.loot)) {
        if v.death && v.expires > d.time { v.expires += wake - d.time; }
    }
    d.time = wake;
    d.residual = 0.;
    // 农作物按 time - since 生长；只有倒计时驱动的生产、再生要手动推进。
    d.world.grow(span);
    d.world.settle(wake);
    crate::kitchen::tick(d, span);
    crate::loot::expire(d);
}

pub fn draw(d: &Island, i: usize, u: &Ui) {
    if !nearby(d, i) {
        return;
    }
    viewport::veil(Color::new(0.02, 0.07, 0.13, 0.65));
    u.boxy(PANEL, INK);
    // 设施编号 1 对应背包和图集中的木屋物品 53。
    u.icon(53, vec2(452., 274.), 95.);
    u.text(
        u.tr("木屋 · 睡到早晨？", "Cottage · Sleep until dawn?"),
        vec2(676., 252.),
        26,
        GOLD,
        370.,
    );
    let target = morning(d.time);
    let day = if target - d.time <= 60. {
        u.tr("今天", "Today")
    } else {
        u.tr("明天", "Tomorrow")
    };
    let wake = format!("{day} · {}", crate::climate::status(target, u.en));
    u.text(&wake, vec2(676., 292.), 20, MINT, 370.);
    draw_rectangle(413., 332., 454., 2., Color::from_hex(0x41606b));
    u.text(
        u.tr(
            "全岛时间将前进到 06:00，作物生长，炉火继续烤制。",
            "Everyone skips to 06:00. Crops grow and cooking continues.",
        ),
        vec2(640., 365.),
        18,
        PAPER,
        464.,
    );
    u.text(
        u.tr(
            "地上的战利品可能消失，请先拾取。",
            "Collect loose loot first. It may disappear overnight.",
        ),
        vec2(640., 399.),
        17,
        MINT,
        464.,
    );
    u.button(NO, u.tr("取消", "Cancel"), false);
    u.button(YES, u.tr("睡觉", "Sleep"), true);
}

fn shade(rgb: u32, a: f32) -> Color {
    Color {
        a,
        ..Color::from_hex(rgb)
    }
}

/// 过渡完全由共享倒计时驱动，暂停、读档、联机快照都可恢复到同一帧。
pub fn overlay(d: &Island, u: &Ui) {
    if !active(d) {
        return;
    }
    let left = d.rest.remaining;
    let dawn = left <= MID;
    let t = (left.min(TOTAL - left) / 0.65).clamp(0., 1.);
    let alpha = t * t * (3. - 2. * t);
    let sky = if dawn { 0x193b52 } else { 0x0a1e39 };
    viewport::veil(shade(sky, alpha));
    // 在完全遮住世界的阶段换景，避免晨光下透出夜晚的怪物。
    if t < 1. {
        return;
    }
    let c = vec2(640., 335.);
    let light = Color::from_hex(if dawn { GOLD } else { PAPER });
    draw_circle(c.x, c.y, 28., light);
    if dawn {
        for i in 0..9 {
            let v = Vec2::from_angle(std::f32::consts::PI * i as f32 / 8.);
            let p = c - v * 36.;
            draw_line(p.x, p.y, p.x - v.x * 8., p.y - v.y * 8., 3., light);
        }
    } else {
        draw_circle(c.x + 12., c.y - 9., 25., Color::from_hex(sky));
        for (x, y) in [(-62., -18.), (38., -24.), (76., -4.), (-113., 3.)] {
            draw_rectangle(c.x + x - 5., c.y + y - 1., 10., 2., light);
            draw_rectangle(c.x + x - 1., c.y + y - 5., 2., 10., light);
        }
    }
    draw_rectangle(606., 345., 68., 25., Color::from_hex(sky));
    for (i, w) in [206., 134., 76.].into_iter().enumerate() {
        draw_rectangle(
            c.x - w / 2.,
            345. + i as f32 * 9.,
            w,
            3.,
            Color::from_hex(MINT),
        );
    }
    let label = if dawn {
        u.tr("早安 · 06:00", "Good morning · 06:00")
    } else {
        u.tr("晚安", "Good night")
    };
    u.text(label, vec2(640., 406.), 25, PAPER, 420.);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{kitchen, world::Node};

    fn click(button: Rect) -> Controls {
        Controls {
            pressed: true,
            pointer: button.center(),
            ..Default::default()
        }
    }
    fn cottage() -> Island {
        let mut d = Island::default();
        d.world.built.clear();
        d.world.nodes.clear();
        assert!(d.world.construct(1, d.player, 0., true));
        d
    }
    #[test]
    fn requires_confirmation_at_a_real_cottage() {
        let mut d = cottage();
        assert!(!input(&mut d, 0, &Controls::default()));
        assert!(input(&mut d, 0, &click(NO)));
        assert!(input(&mut d, usize::MAX, &click(YES)));
        d.world.built[0].id = 8;
        assert!(input(&mut d, 0, &click(YES)));
        d.world.built[0].id = 1;
        d.player.x += 149.;
        assert!(input(&mut d, 0, &click(YES)));
        assert!(!active(&d));
        d.player.x -= 1.;
        assert!(input(&mut d, 0, &click(YES)));
        assert!(active(&d));
    }
    #[test]
    fn host_skips_once_including_crops_and_cooking() {
        let mut d = cottage();
        let p = crate::settlement::snap(4, d.player + vec2(120., 0.));
        d.world.farmland.push(p);
        assert!(d.world.construct(4, p, 0., true));
        let fire = p + vec2(0., 100.);
        let dish = kitchen::fixture(&mut d, fire);
        d.world.nodes.push(Node {
            kind: 2,
            cooldown: 300.,
            p,
        });
        d.world.settling.push((0, 220.));
        d.seat = 1;
        assert!(input(&mut d, 0, &click(YES)));
        tick(&mut d, TOTAL);
        assert_eq!(d.rest.remaining, TOTAL);
        d.seat = 0;
        tick(&mut d, 0.75);
        assert_eq!(d.time, 0.);
        assert!(!d.world.built[1].ripe(d.time));
        assert_eq!(kitchen::display(&d, fire), (true, None));
        tick(&mut d, 0.25);
        assert_eq!(d.time, 220.);
        assert!(d.world.built[1].ripe(d.time));
        assert!(d.world.settling.is_empty());
        assert_eq!(kitchen::display(&d, fire), (false, Some(dish)));
        d.rest = serde_json::from_str(&serde_json::to_string(&d.rest).unwrap()).unwrap();
        tick(&mut d, TOTAL);
        assert_eq!(d.world.nodes[0].cooldown, 80.);
        assert_eq!(d.time, 220.);
        assert!(!active(&d));
    }
    #[test]
    fn right_click_opens_the_dialog_and_freezes_gameplay() {
        use crate::{
            game::Game,
            inventory::{Inventory, Mode},
        };
        let mut g = Game {
            data: cottage(),
            ..Default::default()
        };
        g.data.world.fires.clear();
        g.data.world.built[0].p.x += 90.;
        let pointer = g.origin() + g.data.world.built[0].p - vec2(0., 36.);
        g.update(
            &Controls {
                right: true,
                pointer,
                ..Default::default()
            },
            0.02,
        );
        assert_eq!(g.mode, Some(Mode::Sleep(0)));
        assert!(Inventory::default().update(&mut g.data, g.mode.unwrap(), &click(YES)));
        let stats = g.data.stats;
        let player = g.data.player;
        for _ in 0..8 {
            g.update(
                &Controls {
                    axis: Vec2::X,
                    ..Default::default()
                },
                0.25,
            );
        }
        assert!(!active(&g.data));
        assert_eq!(g.data.time, 220.);
        assert_eq!(g.data.stats, stats);
        assert_eq!(g.data.player, player);
    }
    #[test]
    fn midnight_long_frame_and_bad_timers() {
        let mut d = cottage();
        for (start, end) in [
            (120., 220.),
            (160., 220.),
            (219.99, 220.),
            (220., 460.),
            (451., 460.),
        ] {
            d.time = start;
            d.residual = 1e-6;
            assert!(input(&mut d, 0, &click(YES)));
            assert!(valid(&d));
            tick(&mut d, 10.);
            assert_eq!(d.time, end);
            assert_eq!(d.residual, 0.);
            assert!(!active(&d));
            assert!(crate::climate::status(d.time, true).contains("06:00"));
        }
        for bad in [f32::NAN, -0.01, TOTAL + 1.] {
            d.rest.remaining = bad;
            assert!(!valid(&d));
        }
    }
}
