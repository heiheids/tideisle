//! 全岛共用的里程碑。只记录首次达成，不因拆除、消费或换人而撤销。
use crate::{
    chat::Chat,
    items,
    save::Island,
    ui::{GOLD, INK, MINT, PAPER, Ui},
};
use macroquad::prelude::*;

pub const BACK: Rect = Rect::new(198., 587., 185., 48.);
pub const TOGGLE: Rect = Rect::new(795., 587., 287., 48.);
const BOSS: u16 = 1 << 10;
const CHALLENGER: u16 = 1 << 11;
const GOALS: [[&str; 2]; 12] = [
    ["安营扎寨 · 放置工作台", "Set up a workbench"],
    [
        "点亮海岛 · 放置火把或悬浮灯",
        "Place a torch or hovering lamp",
    ],
    ["开垦 · 翻耕一块农田", "Till your first plot"],
    ["炉火初燃 · 放置熔炉", "Build a furnace"],
    ["远航 · 携木筏进入海面", "Sail out on a raft"],
    ["鱼上钩了 · 钓到第一条鱼", "Catch your first fish"],
    ["博物家 · 钓到十种鱼", "Catch ten species of fish"],
    ["工业起步 · 启动发电机", "Start a generator"],
    ["初露锋芒 · 首次击败生物", "Win your first battle"],
    ["精英猎手 · 击败精英", "Defeat an elite"],
    ["首领克星 · 击败首领", "Defeat a boss"],
    [
        "迎难而上 · 挑战模式击败首领",
        "Defeat a boss in Challenge mode",
    ],
];

pub fn boss(d: &mut Island) {
    d.achievements |= BOSS;
    if d.challenge {
        d.achievements |= CHALLENGER;
    }
}

pub fn check(d: &mut Island) {
    // 已完成的项目不再扫描世界。旧存档可从仍在的建筑和历史战绩补记。
    let mut flags = d.achievements;
    let mut mark = |i: u32, test: bool| {
        if test {
            flags |= 1u16 << i;
        }
    };
    const STATIONS: u16 = (1 << 0) | (1 << 3);
    if d.achievements & STATIONS != STATIONS {
        for site in &d.world.built {
            if site.id == 0 {
                mark(0, true)
            } else if site.id == 7 {
                mark(3, true)
            }
        }
    }
    mark(1, !d.world.lights.is_empty());
    mark(2, !d.world.farmland.is_empty());
    if d.achievements & (1 << 7) == 0 {
        mark(
            7,
            d.world
                .factory
                .units
                .iter()
                .any(|s| s.id == crate::industry::catalog::GENERATOR && s.powered),
        );
    }
    if d.achievements & (1 << 4) == 0 {
        mark(
            4,
            d.heroes().any(|h| {
                items::count(h.bag, 26) > 0
                    && crate::ruins::region(h.player).is_none()
                    && !crate::shore::land(&d.world, h.player, d.time)
                    && !d.treasure.land(h.player)
            }),
        );
    }
    let records = std::iter::once((&d.angler, d.record))
        .chain(d.others.iter().map(|h| (&h.angler, h.record)));
    for (angler, record) in records {
        if d.achievements & (1 << 6) == 0 {
            let species = angler.species();
            mark(5, species > 0);
            mark(6, species >= 10);
        }
        mark(8, record.kills > 0);
        mark(9, record.elites > 0);
        mark(10, record.bosses.iter().any(|&n| n > 0));
    }
    d.achievements = flags;
}

pub fn notify(bits: u16, en: bool, chat: &mut Chat) {
    if bits == 0 {
        return;
    }
    for (i, goal) in GOALS.iter().enumerate() {
        if bits & (1 << i) != 0 {
            chat.system(&format!(
                "{} · {}",
                if en { "Unlocked" } else { "达成成就" },
                goal[en as usize]
            ));
        }
    }
}

pub fn rules(u: &Ui) -> &'static str {
    u.tr(
        "挑战模式：怪物伤害 ×5　生命 ×3　击杀战利品 ×2",
        "Challenge: monster damage ×5   HP ×3   monster drops ×2",
    )
}

pub fn draw(d: &Island, u: &Ui, error: bool) {
    u.boxy(Rect::new(163., 47., 954., 627.), INK);
    u.text(
        &format!(
            "{}    {} / {}",
            u.tr("全岛成就", "Island achievements"),
            d.achievements.count_ones(),
            GOALS.len()
        ),
        vec2(640., 92.),
        30,
        GOLD,
        720.,
    );
    for (i, goal) in GOALS.iter().enumerate() {
        let r = Rect::new(
            198. + 450. * (i % 2) as f32,
            134. + 55. * (i / 2) as f32,
            434.,
            46.,
        );
        let done = d.achievements & (1 << i) != 0;
        u.boxy(r, if done { 0x215752 } else { 0x1d3c49 });
        u.text(
            if done {
                u.tr("已达成", "Done")
            } else {
                u.tr("未达成", "Locked")
            },
            vec2(r.x + 49., r.center().y),
            16,
            if done { GOLD } else { 0x92acb9 },
            78.,
        );
        u.text(
            goal[d.en as usize],
            vec2(r.x + 260., r.center().y),
            18,
            if done { PAPER } else { 0xadbfca },
            322.,
        );
    }
    u.text(rules(u), vec2(640., 503.), 21, GOLD, 830.);
    u.text(
        if error {
            u.tr("保存失败，请检查存储空间", "Save failed. Check storage.")
        } else if d.rules.peaceful() {
            u.tr(
                "生存或极限世界可开启挑战",
                "Available in Survival and Hardcore worlds",
            )
        } else {
            u.tr(
                "由房主切换，全岛生效。切换时保留怪物剩余生命比例。",
                "Host controls the island. Monsters keep their remaining HP percentage.",
            )
        },
        vec2(640., 548.),
        17,
        MINT,
        830.,
    );
    u.button(BACK, u.tr("返回", "Back"), false);
    if !d.rules.peaceful() && d.seat == 0 {
        u.button(
            TOGGLE,
            if d.challenge {
                u.tr("关闭挑战模式", "Disable Challenge")
            } else {
                u.tr("开启挑战模式", "Enable Challenge")
            },
            d.challenge,
        );
    } else if d.seat != 0 {
        u.text(
            if d.challenge {
                u.tr("挑战已开启", "Challenge ON")
            } else {
                u.tr("挑战未开启", "Challenge OFF")
            },
            TOGGLE.center(),
            19,
            PAPER,
            250.,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn challenge_is_host_only_and_milestones_survive_reloading_and_hero_swaps() {
        let mut d = Island {
            id: 63,
            name: "Host".into(),
            ..Default::default()
        };
        d.seat = 1;
        assert!(!d.toggle_challenge());
        d.seat = 0;
        assert!(d.toggle_challenge());
        let p = d.player;
        crate::progress::victory(&mut d, 22, 4, 2, p);
        check(&mut d);
        assert_eq!(d.achievements & (BOSS | CHALLENGER), BOSS | CHALLENGER);
        d.bearing_failures = 4;
        assert!(d.add_hero("Other".into(), 1));
        assert_eq!(d.name, "Other");
        assert_eq!(d.bearing_failures, 0);
        assert!(d.challenge);
        let mut loaded: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
        assert!(loaded.toggle_challenge());
        assert!(loaded.swap_hero(1));
        assert_eq!(loaded.bearing_failures, 4);
        assert_eq!(loaded.achievements, d.achievements);
        loaded.rules = crate::rules::Mode::Relaxed;
        assert!(!loaded.toggle_challenge());
    }
    #[test]
    fn old_world_defaults_and_stack_bounds() {
        let d = Island {
            id: 72,
            name: "Test".into(),
            ..Default::default()
        };
        let mut v = serde_json::to_value(d).unwrap();
        for k in ["challenge", "achievements", "bearing_failures"] {
            v.as_object_mut().unwrap().remove(k);
        }
        let mut d: Island = serde_json::from_value(v).unwrap();
        assert_eq!(
            (d.challenge, d.achievements, d.bearing_failures),
            (false, 0, 0)
        );
        d.bag[0] = items::Stack {
            id: 5,
            n: 500,
            ..Default::default()
        };
        assert!(crate::save::valid(&d));
        let root = std::env::temp_dir().join(format!("tide-v30-{}", getrandom::u64().unwrap()));
        d.bearing_failures = 4;
        assert!(d.toggle_challenge());
        boss(&mut d);
        crate::save::store(&root, &d).unwrap();
        let loaded = crate::save::load(&root, d.id).unwrap();
        assert!(loaded.challenge && loaded.achievements & CHALLENGER != 0);
        assert_eq!((loaded.bag[0].n, loaded.bearing_failures), (500, 4));
        std::fs::remove_dir_all(root).unwrap();
        d.bag[0].n = 501;
        assert!(!crate::save::valid(&d));
    }
}
