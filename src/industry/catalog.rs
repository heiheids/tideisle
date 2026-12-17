//! 工业品的存档编号、双语名称和配方。新增编号只能追加，旧存档不能按配方顺序重排。
use crate::items::Recipe;

pub const BEARING: usize = 388;
pub const SHAFT: usize = 389;
pub const GEAR: usize = 390;
pub const DRILL: usize = 391;
pub const BLADE: usize = 392;
pub const BARREL: usize = 393;
pub const OIL: usize = 394;
pub const FUEL: usize = 395;
pub const LUBE: usize = 396;
pub const ASPHALT: usize = 397;
pub const TAP: usize = 398;
pub const LATEX: usize = 399;
pub const CHARCOAL: usize = 400;
pub const RUBBER: usize = 401;
pub const RUBBER_TREE: usize = 402;
pub const ROAD: usize = 403;
pub const LATHE: usize = 404;
pub const STILL: usize = 405;
pub const KILN: usize = 406;
pub const BELT: usize = 407;
pub const MINER: usize = 408;
pub const PUMP: usize = 409;
pub const LOGGER: usize = 410;
pub const GENERATOR: usize = 411;
pub const SMELTER: usize = 412;
pub const PIPE: usize = 413;
pub const CABLE: usize = 414;
pub const CONTAINER: usize = 415;
pub const STORAGE: usize = 416;
pub const ASSEMBLER: usize = 417;
pub const PROCESSOR: usize = 418;
pub const FARM: usize = 419;
pub const END: usize = 420;

pub fn name(id: usize, en: bool) -> &'static str {
    let pair = match id {
        BEARING => ["轴承", "Bearing"],
        SHAFT => ["主轴", "Spindle"],
        GEAR => ["齿轮", "Gear"],
        DRILL => ["钻头", "Drill bit"],
        BLADE => ["刀片", "Blade"],
        BARREL => ["空油桶", "Empty oil drum"],
        OIL => ["满油桶", "Full oil drum"],
        FUEL => ["燃油桶 50L", "Fuel drum 50L"],
        LUBE => ["机油桶 5L", "Machine oil 5L"],
        ASPHALT => ["沥青", "Asphalt"],
        TAP => ["割胶刀", "Tapping knife"],
        LATEX => ["橡胶乳", "Latex"],
        CHARCOAL => ["木炭", "Charcoal"],
        RUBBER => ["橡胶", "Rubber"],
        RUBBER_TREE => ["橡胶树苗", "Rubber sapling"],
        ROAD => ["沥青路", "Asphalt road"],
        LATHE => ["机床", "Lathe"],
        STILL => ["石油蒸馏器", "Oil still"],
        KILN => ["炭窑", "Charcoal kiln"],
        BELT => ["传送带", "Conveyor belt"],
        MINER => ["采矿采石机", "Quarry drill"],
        PUMP => ["液体泵", "Liquid pump"],
        LOGGER => ["机械臂伐木机", "Logging arm"],
        GENERATOR => ["燃油发电机", "Fuel generator"],
        SMELTER => ["电熔炉", "Electric furnace"],
        PIPE => ["管道", "Pipe"],
        CABLE => ["电缆", "Cable"],
        CONTAINER => ["集装箱", "Cargo container"],
        STORAGE => ["储存机", "Storage unit"],
        ASSEMBLER => ["自动合成机", "Auto assembler"],
        PROCESSOR => ["食品加工机", "Food processor"],
        FARM => ["自动化农田", "Automated farm"],
        _ => ["未知物品", "Unknown"],
    };
    pair[en as usize]
}

// 已发布资源：与 items 中铜锭、铁锭、合金锭编号共用；木炭不是煤。
const COPPER: usize = 18;
const IRON: usize = 19;
pub const ALLOY: usize = 24;

/// 机床是手动启动的第一站，首次装机不要求电力、燃油和任何机床自产零件。
/// 主轴只由铁匠试制；普通轴承在有机床之后才能稳定量产。
pub fn recipes(station: usize) -> Vec<Recipe> {
    let mut list = Vec::new();
    let mut make = |out, n, cost: &[(usize, u32)]| {
        list.push(Recipe {
            out,
            n,
            cost: cost.to_vec(),
        });
    };
    match station {
        1 => {
            make(
                LATHE,
                1,
                &[(BEARING, 2), (SHAFT, 1), (ALLOY, 4), (IRON, 4), (COPPER, 2)],
            );
            make(BARREL, 1, &[(IRON, 2)]);
            make(STILL, 1, &[(BARREL, 2)]);
            make(TAP, 1, &[(IRON, 1), (0, 1)]);
            make(KILN, 1, &[(1, 6), (285, 2)]);
            make(RUBBER, 2, &[(LATEX, 2), (CHARCOAL, 1)]);
            make(ROAD, 4, &[(ASPHALT, 1), (286, 1)]);
        }
        4 => {
            make(GEAR, 2, &[(IRON, 1)]);
            make(BEARING, 2, &[(ALLOY, 1)]);
            make(DRILL, 1, &[(ALLOY, 2), (IRON, 1)]);
            make(BLADE, 2, &[(ALLOY, 1), (IRON, 1)]);
            // 基础设施按段批量制作。首台发电机、管线和泵都不依赖自动化产物。
            make(
                BELT,
                10,
                &[(RUBBER, 2), (BEARING, 2), (IRON, 2), (COPPER, 1)],
            );
            make(PIPE, 10, &[(IRON, 2)]);
            make(CABLE, 10, &[(COPPER, 2), (RUBBER, 1)]);
            make(
                GENERATOR,
                1,
                &[(GEAR, 2), (BEARING, 2), (COPPER, 4), (IRON, 4)],
            );
            make(PUMP, 1, &[(GEAR, 2), (BEARING, 1), (PIPE, 2), (RUBBER, 1)]);
            make(MINER, 1, &[(DRILL, 1), (GEAR, 2), (BEARING, 2), (IRON, 4)]);
            make(LOGGER, 1, &[(BLADE, 2), (GEAR, 2), (BEARING, 2), (IRON, 3)]);
            make(SMELTER, 1, &[(59, 1), (CABLE, 2), (ALLOY, 2), (COPPER, 3)]);
            make(CONTAINER, 1, &[(60, 2), (IRON, 4)]);
            make(
                STORAGE,
                1,
                &[(CONTAINER, 1), (GEAR, 2), (CABLE, 2), (17, 1)],
            );
            make(
                ASSEMBLER,
                1,
                &[(52, 1), (GEAR, 4), (BEARING, 2), (CABLE, 4)],
            );
            make(PROCESSOR, 1, &[(292, 1), (BLADE, 1), (GEAR, 2), (CABLE, 2)]);
            make(FARM, 1, &[(PIPE, 4), (GEAR, 2), (BLADE, 1), (285, 4)]);
        }
        _ => {}
    }
    list
}

#[cfg(test)]
mod tests;
