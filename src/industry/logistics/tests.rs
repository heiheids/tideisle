//! 只依赖世界设施，不需要图形、时钟或联网环境。
use super::*;
use macroquad::prelude::vec2;

fn unit(id: usize, x: i32, y: i32, direction: u8) -> Unit {
    let mut u = Unit::new(id, vec2(x as f32, y as f32));
    u.direction = direction;
    u
}
fn cargo(id: usize, n: u32) -> Stack {
    Stack {
        id,
        n,
        ..Default::default()
    }
}
fn storage(x: i32, y: i32, direction: u8, transfer: Transfer) -> Unit {
    let mut u = unit(STORAGE, x, y, direction);
    u.powered = true;
    u.amount = 100;
    u.interval = 1;
    u.transfer = transfer;
    u
}

#[test]
fn packed_line_only_advances_one_cell_even_in_reverse_order() {
    for reverse in [false, true] {
        let mut line: Vec<_> = (-3..=2).map(|i| unit(BELT, 40 * i, 0, 0)).collect();
        for (i, u) in line.iter_mut().take(4).enumerate() {
            u.output[0] = cargo(i, 10);
        }
        if reverse {
            line.reverse();
        }
        tick(&mut line);
        if reverse {
            line.reverse();
        }
        assert_eq!(line[0].output[0].n, 0);
        for (i, unit) in line.iter().enumerate().take(5).skip(1) {
            assert_eq!(unit.output[0], cargo(i - 1, 10));
        }
        assert_eq!(line[5].output[0].n, 0);
    }
}

#[test]
fn belt_loop_moves_once_and_a_full_loop_stops() {
    let mut ring = [
        unit(BELT, 0, 0, 0),
        unit(BELT, 40, 0, 1),
        unit(BELT, 40, 40, 2),
        unit(BELT, 0, 40, 3),
    ];
    ring[0].output[0] = cargo(4, 9);
    for i in 1..=20 {
        tick(&mut ring);
        assert_eq!(ring[i % 4].output[0], cargo(4, 9));
        assert_eq!(ring.iter().map(|u| u.output[0].n).sum::<u32>(), 9);
    }
    for (i, u) in ring.iter_mut().enumerate() {
        u.output[0] = cargo(i, 1);
    }
    tick(&mut ring);
    for (i, u) in ring.iter().enumerate() {
        assert_eq!(u.output[0], cargo(i, 1));
    }
}

#[test]
fn side_and_rear_inputs_alternate_without_head_on_backflow() {
    let mut line = [
        unit(BELT, -40, 0, 0),
        unit(BELT, 0, -40, 1),
        unit(BELT, 0, 0, 0),
        unit(BELT, 40, 0, 2),
    ];
    let mut seen = [0; 2];
    for _ in 0..12 {
        for (i, u) in line.iter_mut().take(2).enumerate() {
            u.output[0] = cargo(i, 1);
        }
        tick(&mut line);
        assert_eq!(line[3].output[0].n, 0);
        let s = std::mem::take(&mut line[2].output[0]);
        assert_eq!(s.n, 1);
        seen[s.id] += 1;
    }
    assert_eq!(seen, [6, 6]);
}

#[test]
fn pipe_skips_solid_output_and_only_moves_drums_fuel_and_lube() {
    let mut line = [
        unit(STILL, -60, -20, 0),
        unit(PIPE, 0, 0, 0),
        unit(PIPE, 40, 0, 0),
    ];
    line[0].output[0] = cargo(BARREL, 3);
    for id in [OIL, FUEL, LUBE] {
        line[0].output[1] = cargo(id, 1);
        tick(&mut line);
        assert_eq!(line[1].output[0], cargo(id, 1));
        assert_eq!(line[2].output[0].n, 0);
        tick(&mut line);
        assert_eq!(std::mem::take(&mut line[2].output[0]), cargo(id, 1));
    }
    assert_eq!(line[0].output[0], cargo(BARREL, 3));
    assert_eq!(line[1].output[0].n, 0);
}

#[test]
fn storage_waits_for_power_and_the_exact_interval_but_not_oil() {
    let mut line = [
        unit(CONTAINER, -60, 20, 0),
        storage(0, 0, 0, Transfer::Import),
        unit(MINER, 60, 20, 0),
    ];
    assert_eq!(line[0].input.len(), 200);
    line[2].output[0] = cargo(7, 94);
    line[1].interval = 7500;
    line[1].amount = 37;
    for i in 0..2 {
        line[1].powered = i != 0;
        line[1].transfer = if i == 1 {
            Transfer::Off
        } else {
            Transfer::Import
        };
        tick(&mut line);
        assert_eq!(line[1].progress, 0.);
    }
    line[1].transfer = Transfer::Import;
    for _ in 0..7499 {
        tick(&mut line);
    }
    assert_eq!(line[2].output[0].n, 94);
    tick(&mut line);
    assert_eq!(line[2].output[0].n, 57);
    assert_eq!(line[0].input[0], cargo(7, 37));
    assert_eq!(line[1].progress, 0.);
}

#[test]
fn storage_filters_both_directions_and_coexists_with_a_wire() {
    let mut line = [
        unit(CONTAINER, -60, 20, 0),
        storage(0, 0, 0, Transfer::Import),
        unit(BELT, 40, 0, 2),
        unit(CABLE, 40, 0, 0),
    ];
    line[1].filter = Some(0);
    line[2].output[0] = cargo(1, 5);
    tick(&mut line);
    assert_eq!(line[2].output[0], cargo(1, 5));
    line[1].filter = None;
    tick(&mut line);
    assert_eq!(line[0].input[0], cargo(1, 5));
    line[1].transfer = Transfer::Export;
    line[1].filter = Some(0);
    line[2].direction = 0;
    line[0].input[1] = cargo(0, 4);
    tick(&mut line);
    assert_eq!(line[2].output[0], cargo(0, 4));
    assert_eq!(line[0].input[0], cargo(1, 5));
    assert_eq!(line[0].input[1], Stack::default());
}

#[test]
fn full_box_rolls_back_and_export_preserves_equipment() {
    let mut line = [
        unit(CONTAINER, -60, 20, 0),
        storage(0, 0, 0, Transfer::Import),
        unit(BELT, 40, 0, 2),
    ];
    let item = Stack {
        id: 222,
        n: 1,
        reforges: 2,
        roll: crate::gear::Roll {
            grade: 4,
            mods: [5, 10, 15],
        },
    };
    line[2].output[0] = item;
    line[0].input.fill(cargo(0, 100));
    tick(&mut line);
    assert_eq!(line[2].output[0], item);
    assert_eq!((line[1].work_ticks, line[2].work_ticks), (0, 0));
    line[0].input[199] = Stack::default();
    tick(&mut line);
    assert_eq!((line[1].work_ticks, line[2].work_ticks), (1, 1));
    assert_eq!(line[0].input[199], item);
    assert_eq!(line[2].output[0].n, 0);
    line[1].transfer = Transfer::Export;
    line[1].cursor = 199;
    line[2].direction = 0;
    tick(&mut line);
    assert_eq!(line[2].output[0], item);
    assert_eq!(line[0].input[199].n, 0);
}

#[test]
fn container_loop_cannot_reexport_this_ticks_delivery() {
    // 上排 A → B，下排 B → A。A、B 都有一进一出，四台储存机同拍工作。
    let mut ring = [
        unit(CONTAINER, -60, 20, 0),
        storage(0, 0, 0, Transfer::Export),
        unit(BELT, 40, 0, 0),
        storage(80, 0, 2, Transfer::Import),
        unit(CONTAINER, 140, 20, 0),
        storage(80, 40, 2, Transfer::Export),
        unit(BELT, 40, 40, 2),
        storage(0, 40, 0, Transfer::Import),
    ];
    ring[0].input[0] = cargo(1, 88);
    for i in 1..=16 {
        tick(&mut ring);
        let index = (i % 4) * 2;
        let u = &ring[index];
        assert_eq!(
            if u.id == CONTAINER {
                u.input[0]
            } else {
                u.output[0]
            },
            cargo(1, 88)
        );
        assert_eq!(
            ring.iter()
                .flat_map(|u| u.input.iter().chain(&u.output))
                .map(|s| s.n)
                .sum::<u32>(),
            88
        );
    }
}

#[test]
fn storage_exports_only_machine_ingredients() {
    let mut line = [
        unit(CONTAINER, 0, 0, 0),
        storage(60, 20, 0, Transfer::Export),
        unit(STILL, 120, 0, 0),
    ];
    line[0].input[0] = cargo(ASPHALT, 5);
    line[0].input[1] = cargo(OIL, 70);
    line[2].input[0] = cargo(OIL, 1);
    tick(&mut line);
    assert_eq!(line[0].input[0], cargo(ASPHALT, 5));
    assert_eq!(items::count(&line[2].input, OIL), 8);
    assert_eq!(line[0].input[1].n, 63);
}
