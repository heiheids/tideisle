//! 规则来源、角色权限和海上落点是独立约束；不能只检查当前的模式名称。
use super::Mode;
use crate::{items, save::Island, world::SPAWN};
use macroquad::prelude::vec2;

#[test]
fn ordinary_islands_guests_and_sealed_islands_cannot_switch() {
    let mut d = Island::default();
    for mode in [Mode::Survival, Mode::Relaxed, Mode::Hardcore] {
        d.rules = mode;
        assert!(!d.switch_rules());
        assert_eq!(d.rules, mode);
        assert!(!d.creative_origin);
    }
    d.rules = Mode::Creative;
    d.seat = 1;
    assert!(!d.switch_rules());
    d.seat = 0;
    d.spirit = true;
    assert!(!d.switch_rules());
}

#[test]
fn legacy_creative_island_keeps_permission_after_save_and_character_swap() {
    let mut d = Island {
        id: 123,
        name: "岛主".into(),
        rules: Mode::Creative,
        ..Default::default()
    };
    assert!(d.add_hero("海月".into(), 1));
    let mut legacy = serde_json::to_value(&d).unwrap();
    legacy.as_object_mut().unwrap().remove("creative_origin");
    let mut d: Island = serde_json::from_value(legacy).unwrap();
    assert!(d.switch_rules());
    assert_eq!(d.rules, Mode::Survival);
    let mut d: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
    assert!(d.swap_hero(1));
    assert!(d.switch_rules());
    assert_eq!(d.rules, Mode::Creative);
}

#[test]
fn survival_rescues_every_stranded_hero_but_keeps_rafts_at_sea() {
    let mut d = Island {
        id: 123,
        name: "Host".into(),
        rules: Mode::Creative,
        ..Default::default()
    };
    assert!(d.add_hero("A".into(), 1));
    assert!(d.add_hero("B".into(), 2));
    let sea = (1..100)
        .map(|i| vec2(i as f32 * 500., 0.))
        .find(|&p| d.world.distance(p) > 100.)
        .unwrap();
    d.player = sea;
    d.others[0].player = sea;
    d.others[1].player = sea;
    assert!(items::add(&mut d.others[1].bag, 26, 1));
    assert!(d.switch_rules());
    assert_eq!(d.player, SPAWN);
    assert_eq!(d.others[0].player, SPAWN);
    assert_eq!(d.others[1].player, sea);
    assert!(crate::save::valid(&d));
}
