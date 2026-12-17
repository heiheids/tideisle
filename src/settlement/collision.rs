//! 地表移动和视线共用实体边界。只看脚点线段，不受帧率、速度和贴图尺寸影响。
use super::{WALL_RADIUS, World, solid};
use macroquad::prelude::*;

/// 线段与轴对齐正方形的分离轴是 x、y 和线段法线。边界与 blocked 一样允许贴着走。
fn clear(w: &World, a: Vec2, b: Vec2, escape: bool) -> bool {
    let step = b - a;
    let extent = WALL_RADIUS * (step.x.abs() + step.y.abs());
    !w.built.iter().any(|s| {
        if !solid(s) {
            return false;
        }
        // 先转到建筑局部空间，和 blocked 使用相同的减法，避免非整格落点
        // 在边缘因世界坐标加减舍入差异被放行一帧，继而误触发脱困逻辑。
        let start = a - s.p;
        let end = b - s.p;
        if start.min(end).max_element() >= WALL_RADIUS
            || start.max(end).min_element() <= -WALL_RADIUS
        {
            return false;
        }
        let depth = start.abs().max_element();
        if depth < WALL_RADIUS {
            // 建墙、关门或旧存档可能与脚点重叠。只允许向最近边脱离，不能借此穿到另一侧。
            return !escape
                || !(start.x.abs() == depth && start.x.signum() * step.x > 0.
                    || start.y.abs() == depth && start.y.signum() * step.y > 0.
                    || depth == 0. && step != Vec2::ZERO);
        }
        start.perp_dot(step).abs() < extent
    })
}

pub fn can_move(w: &World, a: Vec2, b: Vec2) -> bool {
    clear(w, a, b, true)
}

pub fn clear_path(w: &World, a: Vec2, b: Vec2) -> bool {
    clear(w, a, b, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{craft::Site, game::Game, input::Controls, rules::Mode};

    fn wall(id: usize, p: Vec2) -> Site {
        Site {
            id,
            p,
            since: 0.,
            vertical: false,
            chest: vec![],
        }
    }

    #[test]
    fn swept_wall_stops_fast_steps_and_corner_cuts() {
        let mut w = World::seeded(73);
        for id in [5, 256, 257, 258, 259, 260, 261, 262, 263] {
            w.built = vec![wall(id, Vec2::ZERO)];
            for (a, b) in [
                (vec2(-200., 0.), vec2(150., 0.)),
                (vec2(0., 180.), vec2(0., -160.)),
                (vec2(22., 24.), vec2(24., 21.)),
            ] {
                assert!(!can_move(&w, a, b), "{id}");
                assert!(!clear_path(&w, b, a));
                w.built[0].since = -1.;
                assert_eq!(can_move(&w, a, b), id >= 261);
                w.built[0].since = 0.;
            }
            assert!(can_move(&w, vec2(23., 35.), vec2(23., -35.)));
            assert!(can_move(&w, vec2(21., 0.), vec2(24., 0.)));
            assert!(!can_move(&w, vec2(21., 0.), vec2(-35., 0.)));
        }
    }

    #[test]
    fn creative_gate_inside_ruins_still_blocks_movement() {
        let mut g = Game::default();
        g.data.rules = Mode::Creative;
        let w = &g.data.world;
        let start = w
            .isles
            .iter()
            .find_map(|i| crate::ruins::enter(w, i.p, i.p))
            .unwrap();
        g.data.player = start;
        g.data.world.built.push(wall(261, start + Vec2::X * 24.));
        let step = Controls {
            axis: Vec2::X,
            ..Default::default()
        };
        g.update(&step, 0.012);
        assert_eq!(g.data.player, start);
        g.data.world.built.last_mut().unwrap().since = -1.;
        g.update(&step, 0.012);
        assert!(g.data.player.x > start.x);
    }

    #[test]
    fn manual_walk_obeys_closed_and_open_gates() {
        let mut g = Game::default();
        let start = g.data.player;
        let gate = start + Vec2::X * 40.;
        let walk = Controls {
            axis: Vec2::X,
            ..Default::default()
        };
        g.data.world.built = vec![
            wall(262, gate),
            wall(5, gate + Vec2::Y * 40.),
            wall(260, gate - Vec2::Y * 40.),
        ];
        for mode in [Mode::Survival, Mode::Creative] {
            g.data.rules = mode;
            g.data.player = start;
            g.data.world.built[0].since = 0.;
            g.update(&walk, 0.45);
            assert_eq!(g.data.player, start);
            g.data.world.built[0].since = -1.;
            g.update(&walk, 0.45);
            assert!(g.data.player.x > gate.x + WALL_RADIUS);
        }
    }
}
