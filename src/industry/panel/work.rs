//!自动线换方清进度但不清库存。
use super::*;

const SELECT: Rect = Rect::new(471., 150., 742., 125.);
const STEPS: [i32; 4] = [-10, -1, 1, 10];
fn arrow(i: usize) -> Rect {
    Rect::new([475., 550., 1064., 1139.][i], 163., 69., 43.)
}

pub(super) fn update(m: &mut Unit, c: &Controls) {
    let all = production::recipes(m.id);
    let p = c.pointer;
    if all.len() <= 1 {
        return;
    }
    let delta = if SELECT.contains(p) && c.wheel != 0. {
        if c.wheel > 0. { -1 } else { 1 }
    } else if c.pressed {
        (0..4)
            .find(|&i| arrow(i).contains(p))
            .map_or(0, |i| STEPS[i])
    } else {
        0
    };
    if delta == 0 {
        return;
    }
    let next = (m.recipe as i32 + delta).rem_euclid(all.len() as i32) as usize;
    if next != m.recipe {
        m.recipe = next;
        m.progress = 0.;
    }
}

pub(super) fn bar(x: f32, y: f32, width: f32, fraction: f32, tint: u32) {
    draw_rectangle(x, y, width, 11., Color::from_hex(WELL));
    draw_rectangle(
        x + 2.,
        y + 2.,
        (width - 4.) * fraction.clamp(0., 1.),
        7.,
        Color::from_hex(tint),
    );
}

fn status(d: &Island, m: &Unit, u: &Ui) -> (&'static str, u32) {
    if production::mechanical(m.id) && m.oil <= 0. && m.lube.n == 0 {
        return (u.tr("等待机油", "Needs oil"), WARN);
    }
    if m.id == GENERATOR && m.fuel <= 0. {
        return (u.tr("等待燃油", "Needs fuel"), WARN);
    }
    if (production::mechanical(m.id) || m.id == CABLE) && !m.powered {
        return (u.tr("未通电", "No power"), WARN);
    }
    if m.id == MINER && !production::vein(&d.world, m) {
        return (
            u.tr(
                "四大格内没有所选矿脉",
                "No matching deposit within four tiles",
            ),
            WARN,
        );
    }
    if m.id == LOGGER && !crate::industry::logistics::output_link(m, &d.world.factory.units) {
        return (
            u.tr(
                "缺少出料口：让相邻传送带朝外",
                "Point an adjacent belt away",
            ),
            WARN,
        );
    }
    if let Some(r) = production::recipes(m.id).get(m.recipe)
        && !r
            .cost
            .iter()
            .all(|&(id, n)| items::count(&m.input, id) >= n)
    {
        return (u.tr("等待原料", "Needs input"), WARN);
    }
    if m.progress >= production::duration(m) {
        return (
            u.tr("等待资源或出料空间", "Resource or output blocked"),
            WARN,
        );
    }
    (u.tr("运行中", "Running"), MINT)
}

fn recipe(m: &Unit, u: &Ui, r: &Recipe) {
    let all = production::recipes(m.id);
    u.boxy(SELECT, WELL);
    if all.len() > 1 {
        for (i, s) in ["-10", "<", ">", "+10"].into_iter().enumerate() {
            u.button(arrow(i), s, false);
        }
    }
    u.icon(r.out, vec2(666., 185.), 50.);
    let quantity = if m.id == MINER && r.out == 10 { "5–10".into() } else { r.n.to_string() };
    u.text(
        &format!(
            "{}  x {}    ·    {} / {}",
            items::name(r.out, u.en),
            quantity,
            m.recipe + 1,
            all.len()
        ),
        vec2(869., 184.),
        20,
        GOLD,
        340.,
    );
    let stock = &m.input;
    if r.cost.is_empty() {
        line(
            u,
            240.,
            u.tr(
                "从周围四大格内开采选定的资源。",
                "Extracts the selected resource within four large tiles.",
            ),
            MINT,
        );
    } else {
        let width = 714. / r.cost.len() as f32;
        for (i, &(id, n)) in r.cost.iter().enumerate() {
            let have = items::count(stock, id);
            let color = if have >= n { MINT } else { WARN };
            let x = MID + (i as f32 + 0.5) * width - 357.;
            u.icon(id, vec2(x - width * 0.5 + 18., 241.), 33.);
            u.text(
                &format!("{}  {have}/{n}", items::name(id, u.en)),
                vec2(x + 17., 241.),
                16,
                color,
                width - 40.,
            );
        }
    }
}

fn hint(m: &Unit, u: &Ui) -> &'static str {
    match m.id {
        STILL => u.tr(
            "每桶产燃油 8、机油 4、沥青 3，返还空桶。",
            "Each drum yields 8 fuel, 4 oil, 3 asphalt and an empty drum.",
        ),
        KILN => u.tr(
            "投入木材即可烧炭，无需供电。",
            "Feed wood to make charcoal. No power required.",
        ),
        SMELTER => u.tr(
            "电热冶炼不耗煤。多条传送带可以分送不同原料。",
            "Electric heat replaces coal. Connect different inputs on separate belts.",
        ),
        PUMP => u.tr(
            "放在油井附近，投入空桶；每个油井每天限取三桶。",
            "Place near an oil well and supply drums. Three drums per well per day.",
        ),
        GENERATOR => u.tr(
            "每桶燃油发电 600 秒，自动续用。紧邻电缆接入电网。",
            "Each fuel drum lasts 600 s. Connect a cable directly.",
        ),
        LOGGER => u.tr(
            "投入树苗扩种，紧邻传送带或储存机出料；覆盖四大格。",
            "Supply saplings to expand. Attach a belt or storage unit. Radius: 4 large tiles.",
        ),
        BELT => u.tr(
            "箭头朝向下游；可从后方或两侧接收机器产物。",
            "Point the arrow downstream. Collects machine output from the back and sides.",
        ),
        PIPE => u.tr(
            "沿箭头输送满油桶、燃油或机油。",
            "Carries full drums, fuel or machine oil in the arrow direction.",
        ),
        CABLE => u.tr(
            "电缆四面相连。发电机和用电设备都要紧贴电缆。",
            "Cables connect on all four sides. Both generators and machines must touch a cable.",
        ),
        ROAD => u.tr("沿道路跑动可加速。", "Run along the road to move faster."),
        _ => u.gesture("配方区滚轮切换；换方会重置进度，原料保留。", "Scroll over recipe to switch. Changing recipe resets progress but keeps materials.", "配方区滑动切换；换方会重置进度，原料保留。", "Swipe on the recipe to change it. Progress resets but materials stay."),
    }
}

pub(super) fn draw(d: &Island, m: &Unit, u: &Ui) {
    let (state, tint) = status(d, m, u);
    let mut detail = state.to_owned();
    if production::mechanical(m.id) {
        detail.push_str(&format!(
            "    /    {}  {:.0} s",
            u.tr("机油", "Oil"),
            m.oil.ceil()
        ));
        if m.id == GENERATOR {
            detail.push_str(&format!(
                "    /    {}  {:.0} s",
                u.tr("燃油", "Fuel"),
                m.fuel.ceil()
            ));
        }
    }
    line(u, 126., &detail, tint);
    let current = production::recipes(m.id).get(m.recipe);
    if let Some(r) = current {
        recipe(m, u, r);
    } else {
        u.icon(m.id, vec2(MID, 212.), 112.);
    }
    line(u, 308., hint(m, u), PAPER);
    if current.is_some() || m.id == LOGGER {
        let total = production::duration(m);
        line(
            u,
            351.,
            &format!(
                "{}   {:.1} / {:.1} s",
                u.tr("进度", "Cycle"),
                m.progress,
                total
            ),
            GOLD,
        );
        bar(482., 378., 720., m.progress / total, MINT);
    }
    if !m.input.is_empty() {
        let label = match m.id {
            GENERATOR => u.tr("燃油 · 50L", "Fuel · 50L"),

            LOGGER => u.tr("树苗", "Sapling"),
            PUMP => u.tr("空油桶", "Empty drum"),
            _ => u.tr("原料输入", "Input"),
        };
        let x = if m.id == GENERATOR {
            690.
        } else if m.id == SMELTER {
            587.
        } else {
            637.
        };
        u.text(label, vec2(x, 436.), 18, MINT, 174.);
    }
    if !m.output.is_empty() {
        let (label, x) = match m.id {
            BELT | PIPE => (u.tr("在途", "Cargo"), 976.),
            MINER | PUMP | LOGGER => (u.tr("内部储存 · 12 格", "Internal storage · 12"), 1065.),
            _ => (u.tr("产物输出", "Output"), 1051.),
        };
        u.text(label, vec2(x, 436.), 18, GOLD, 245.);
    }
    if production::mechanical(m.id) {
        u.text(
            u.tr("机油 · 5L", "Oil · 5L"),
            vec2(849., 436.),
            18,
            MINT,
            120.,
        );
        line(
            u,
            594.,
            u.tr(
                "机油专格可存 100 桶，自动续用，每桶润滑 600 秒。",
                "Stores 100 machine oil drums. Auto-refills every 600 s of operation.",
            ),
            MINT,
        );
    }
}
