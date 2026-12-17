//! 区分原料、成品与润滑。旧设备缩容时保留额外栈，玩家可通过面板取回。
use super::*;
use crate::items;

pub(super) fn layout(id: usize) -> (usize, usize) {
    match id {
        CONTAINER => (200, 0),
        BELT | PIPE => (0, 1),
        GENERATOR => (1, 0),
        MINER => (0, 12),
        PUMP | LOGGER => (1, 12), // 空桶或树苗
        FARM => (0, 4),           // 对应四棵植株的待运收成
        STILL => (1, 8),          // 四种产物各能留有周转量
        KILN => (1, 4),
        SMELTER => (4, 4),
        PROCESSOR | ASSEMBLER => (12, 4), // 同时接收多路原料（含不同鱼种）
        _ => (0, 0),
    }
}

pub(super) fn empty(s: &Stack) -> bool {
    s.n == 0
}
fn stack_valid(s: &Stack) -> bool {
    s.id < items::LIMIT && s.n <= items::stack_limit(s.id) && crate::gear::valid(*s)
}
pub(super) fn valid(u: &Unit) -> bool {
    (u.lube == Stack::default()
        || production::mechanical(u.id)
            && u.lube.id == LUBE
            && u.lube.n > 0
            && stack_valid(&u.lube))
        && u.returns.len() <= if u.id == FARM { 34 } else { 20 }
        && u.returns.iter().all(|s| s.n > 0)
        && u.input
            .iter()
            .chain(&u.output)
            .chain(&u.returns)
            .all(stack_valid)
        && (!production::mechanical(u.id) || !u.input.iter().any(|s| s.id == LUBE && s.n > 0))
}
impl Unit {
    /// 手工和物流必须选择同一目标，避免机油挤占原料或被当作成品运走。
    pub(super) fn intake(&mut self, id: usize) -> &mut [Stack] {
        if id == LUBE && production::mechanical(self.id) {
            std::slice::from_mut(&mut self.lube)
        } else {
            &mut self.input
        }
    }
}

/// 仅转换 v14 的 12+8 通用设备，不移动集装箱货位，不改进度和正在使用的油。
/// 满栈整体装不下时原样退回，保留旧物品的词条及数量。
pub fn migrate14(w: &mut World) {
    for u in &mut w.factory.units {
        if (u.input.len(), u.output.len()) != (12, 8)
            || !matches!(u.id,LATHE|STILL|KILN|MINER..=SMELTER|ASSEMBLER..=PROCESSOR)
        {
            continue;
        }
        let (inputs, outputs) = layout(u.id);
        let old_in = std::mem::replace(&mut u.input, vec![Stack::default(); inputs]);
        let old_out = std::mem::replace(&mut u.output, vec![Stack::default(); outputs]);
        for s in old_in.into_iter().filter(|s| s.n > 0) {
            if !stack_valid(&s) || !items::put(u.intake(s.id), s) {
                u.returns.push(s);
            }
        }
        for s in old_out.into_iter().filter(|s| s.n > 0) {
            if !stack_valid(&s) || !items::put(&mut u.output, s) {
                u.returns.push(s);
            }
        }
    }
}
