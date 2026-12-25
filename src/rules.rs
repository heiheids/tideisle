//! 模式和地图种子属于整份存档，角色切换不交换这些字段。
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Mode {
    Relaxed,
    #[default]
    Survival,
    Hardcore,
    Creative,
}
pub const ALL: [Mode; 4] = [
    Mode::Relaxed,
    Mode::Survival,
    Mode::Hardcore,
    Mode::Creative,
];
impl Mode {
    pub fn peaceful(self) -> bool {
        matches!(self, Self::Relaxed | Self::Creative)
    }
    pub fn creative(self) -> bool {
        self == Self::Creative
    }
    pub fn switch_notice(self, en: bool) -> String {
        let prefix = if en {
            "Island mode: "
        } else {
            "全岛模式已切换为"
        };
        format!("{prefix}{}", self.name(en))
    }
    pub fn name(self, en: bool) -> &'static str {
        [
            ["休闲", "Relaxed"],
            ["生存", "Survival"],
            ["极限", "Hardcore"],
            ["创造", "Creative"],
        ][self as usize][en as usize]
    }
}

impl crate::save::Island {
    pub fn toggle_challenge(&mut self) -> bool {
        if self.spirit || self.seat != 0 || self.rules.peaceful() {
            return false;
        }
        self.challenge = !self.challenge;
        self.wild.set_challenge(self.challenge);
        true
    }
    pub fn can_switch_rules(&self) -> bool {
        self.seat == 0
            && !self.spirit
            && (self.rules.creative() || (self.creative_origin && self.rules == Mode::Survival))
    }

    /// 权限属于岛，不属于角色。旧档没有来源字段，只有原本就在创造模式时才能补记。
    pub fn switch_rules(&mut self) -> bool {
        if !self.can_switch_rules() {
            return false;
        }
        self.creative_origin = true;
        if !self.rules.creative() {
            if self.challenge {
                self.toggle_challenge();
            }
            self.rules = Mode::Creative;
            return true;
        }
        // 创造允许在海上步行。不能把无筏角色留在深海，否则存档和访客快照都会失效。
        // 离线角色也要同步检查；遗迹内部不应用地表潮线。
        let rescue = |p: &mut macroquad::prelude::Vec2, bag: &[crate::items::Stack]| {
            if crate::ruins::region(*p).is_none()
                && !crate::shore::land(&self.world, *p, self.time)
                && crate::items::count(bag, 26) == 0
            {
                *p = crate::world::SPAWN;
            }
        };
        rescue(&mut self.player, &self.bag);
        for hero in &mut self.others {
            rescue(&mut hero.player, &hero.bag);
        }
        self.rules = Mode::Survival;
        true
    }
}

#[cfg(test)]
mod switching;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::Game, input::Controls, inventory::Inventory, items::Stack, maps::Maps, save,
        world::World,
    };
    use macroquad::prelude::*;
    #[test]
    fn deterministic_seed_and_free_build() {
        for seed in [0, 2380007, u64::MAX] {
            let a = World::seeded(seed);
            let b = World::seeded(seed);
            assert_eq!(
                serde_json::to_vec(&a).unwrap(),
                serde_json::to_vec(&b).unwrap()
            );
        }
        let mut g = Game::default();
        g.data.id = 150;
        g.data.name = "X".into();
        g.data.rules = Mode::Creative;
        let aim = Controls {
            right: true,
            pointer: vec2(583., 460.),
            ..Default::default()
        };
        let dest = Maps::default().destination(&g.data, &aim).unwrap();
        let warp = Controls {
            teleport: Some(dest),
            ..Default::default()
        };
        g.update(&warp, 0.05);
        assert_eq!(g.data.player, dest);
        assert!(g.data.world.distance(dest) > 0.);
        g.update(
            &Controls {
                axis: Vec2::X,
                ..Default::default()
            },
            0.05,
        );
        assert!(g.data.player.x > dest.x + 20.);
        g.data.bag[56] = Stack {
            id: 52,
            n: 1,
            ..Default::default()
        };
        for x in [1100., 1210.] {
            g.update(
                &Controls {
                    right: true,
                    alt: true,
                    pointer: vec2(x, 400.),
                    ..Default::default()
                },
                0.05,
            );
        }
        assert_eq!(g.data.world.built.len(), 2);
        assert_eq!(g.data.bag[56].n, 1);
        assert!(save::valid(&g.data));
        let gate = g
            .data
            .world
            .isles
            .iter()
            .find_map(|s| crate::ruins::enter(&g.data.world, s.p, s.p))
            .unwrap();
        g.data.player = gate;
        assert_eq!(g.placing(), Some(0));
        assert!(g.data.world.free_site(0, gate));
        assert!(!g.data.world.free_site(11, gate));
        assert_eq!(Maps::default().destination(&g.data, &aim), Some(dest));
        g.update(&warp, 0.05);
        assert_eq!(g.data.player, dest);
        let mut standard = Game::default();
        let old = standard.data.player;
        standard.update(&warp, 0.05);
        assert_eq!(standard.data.player, old);
        assert!(Maps::default().destination(&standard.data, &aim).is_none());
    }
    #[test]
    fn death_seals_all_characters_and_prevents_inputs() {
        let mut g = Game::default();
        g.data.rules = Mode::Hardcore;
        g.data.name = "A".into();
        g.data.id = 34;
        assert!(g.data.add_hero("B".into(), 0));
        g.data.stats.hp = 0.01;
        g.data.stats.thirst = 0.;
        g.data.stats.hunger = 0.;
        g.update(&Controls::default(), 0.05);
        assert!(g.data.spirit);
        let before = serde_json::to_vec(&g.data).unwrap();
        let c = Controls {
            pressed: true,
            axis: Vec2::Y,
            bag: true,
            action: true,
            teleport: Some(Vec2::ZERO),
            ..Default::default()
        };
        g.update(&c, 1.);
        assert!(Inventory::default().update(&mut g.data, crate::inventory::Mode::Bag, &c));
        assert_eq!(before, serde_json::to_vec(&g.data).unwrap());
        assert!(g.mode.is_none());
        assert!(g.data.swap_hero(1));
        assert!(g.data.spirit);
        let mut g = Game::default();
        g.data.stats.hp = 0.01;
        g.data.stats.hunger = 0.;
        g.data.stats.thirst = 0.;
        g.update(&Controls::default(), 0.05);
        assert_eq!(g.data.stats.hp, 100.);
        assert!(!g.data.spirit);
    }
}
