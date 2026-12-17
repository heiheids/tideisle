//! 联机与存档只写非空槽，并保留物品所在位置。空集装箱不重复发送 200 份默认栈。
use super::*;
use serde::de::Error;
pub fn serialize<S: serde::Serializer>(bag: &[Stack], s: S) -> Result<S::Ok, S::Error> {
    let filled: Vec<_> = bag
        .iter()
        .enumerate()
        .filter(|(_, slot)| slot.n != 0)
        .collect();
    (bag.len(), filled).serialize(s)
}
pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Stack>, D::Error> {
    let (n, filled) = <(usize, Vec<(usize, Stack)>)>::deserialize(d)?;
    if n > 200 || filled.len() > n {
        return Err(D::Error::custom("invalid industrial capacity"));
    }
    let mut bag = vec![Stack::default(); n];
    for (i, s) in filled {
        if i >= n || s.n == 0 || bag[i].n != 0 {
            return Err(D::Error::custom("invalid industrial slot"));
        }
        bag[i] = s;
    }
    Ok(bag)
}
