//! 动物笼是一次性物品；放生后与同种的野生动物共用行为、存档和离场规则。
use super::*;
use crate::biome::Biome;

pub(crate) fn can_release(d: &Island, id: usize, p: Vec2) -> bool {
    (289..=291).contains(&id)
        && p.is_finite()
        && region(p).is_none()
        && d.world.region(p).is_none_or(|s| s.special() != 1)
        && d.world.distance(p) < -8.
        && !d.water.blocked(p)
        && !settlement::blocked(&d.world, p)
        && !super::ranch::on_fence(&d.world, p)
        && !crate::village::reserved(&d.world, p)
        && d.wild
            .animals
            .iter()
            .all(|a| a.p.distance_squared(p) > 24. * 24.)
        && d.wild
            .animals
            .iter()
            .filter(|a| region(a.p).is_none())
            .count()
            < 128
}

// 预览和提交复用检查；距离与成功后的扣物由 Game::place 统一处理。
pub(crate) fn release(d: &mut Island, id: usize, p: Vec2) -> bool {
    if !can_release(d, id, p) {
        return false;
    }
    let (biome, kind) = [(Biome::Snow, 0), (Biome::Grove, 0), (Biome::Snow, 2)][id - 289];
    let mut a = spawn::create(d, kind, p);
    a.habitat = biome;
    d.wild.animals.push(a);
    true
}

#[test]
fn cages_release_only_the_purchased_species_on_land() {
    let mut d = Island::default();
    let p = crate::world::SPAWN;
    assert!(!release(&mut d, 288, p));
    assert!(!release(&mut d, 289, vec2(7100., 7000.)));
    for id in 289..=291 {
        d.wild.animals.clear();
        assert!(release(&mut d, id, p));
        assert!(!release(&mut d, id, p));
        let a = &d.wild.animals[0];
        assert_eq!(
            foragers::species(a.habitat, a.kind).unwrap().0,
            [0, 2, 1][id - 289]
        );
        assert!(!hostile(a.kind) && d.wild.valid());
    }
}
