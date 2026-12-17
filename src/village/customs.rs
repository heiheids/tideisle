//! 祭期和祝福由存档号与岛序决定。个人交往记录随角色切换，商店库存归世界。
use super::*;
#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Bonds {
    villages: Vec<Friendship>,
    /// 存成品编号而非配方行号，后续调整菜单不影响旧角色。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) recipes: Vec<usize>,
    gift: Option<(usize, u8, f32)>,
}
#[derive(Clone, Serialize, Deserialize)]
struct Friendship {
    island: usize,
    village: u8,
    people: [u8; 10],
    greeted: [u32; 10],
    last_rite: u32,
    // 记录下一次能送礼的日序；0 表示旧档或从未送过。
    #[serde(default)]
    next_shell: [u32; 10],
}
impl Bonds {
    fn entry(&mut self, i: usize) -> &mut Friendship {
        let j = self
            .villages
            .iter()
            .position(|v| v.island == i)
            .unwrap_or_else(|| {
                self.villages.push(Friendship {
                    island: i,
                    village: 0,
                    people: [0; 10],
                    greeted: [0; 10],
                    last_rite: 0,
                    next_shell: [0; 10],
                });
                self.villages.len() - 1
            });
        &mut self.villages[j]
    }
    pub(super) fn wait_days(&self, i: usize, n: usize, today: u32) -> u32 {
        self.villages.iter().find(|v| v.island == i).map_or(0, |v| {
            v.next_shell[n]
                .saturating_sub(today)
                .max(u32::from(v.greeted[n] == today + 1))
        })
    }
    pub(super) fn thank(&mut self, i: usize, n: usize, today: u32, points: u8) -> u8 {
        let v = self.entry(i);
        let gained = points.min(100u8.saturating_sub(v.people[n]));
        v.people[n] += gained;
        v.greeted[n] = today + 1;
        v.next_shell[n] = today.saturating_add(3);
        gained
    }
    pub(super) fn favor(&self, i: usize, n: usize) -> (u8, u8) {
        self.villages
            .iter()
            .find(|v| v.island == i)
            .map_or((0, 0), |v| (v.village, v.people[n]))
    }
    pub fn bonus(&self, k: usize, time: f32) -> f32 {
        self.gift
            .filter(|&(a, _, until)| a == k && time < until)
            .map_or(0., |(_, pct, _)| pct as f32 * 0.01)
    }
}
/// 沿用旧档的日戳，记录本角色与该村民当天首次成功的交易或赠礼。
/// 用日期和双方编号决定增量，反复读档不会重抽。
pub fn bond(d: &mut Island, i: usize, n: usize) {
    let today = day(d) + 1;
    let roll = mix(d.id
        ^ mix(i as u64)
        ^ mix(n as u64 + 128)
        ^ mix(today as u64 + 611)
        ^ mix(d.seat as u64 + 512));
    let v = d.bonds.entry(i);
    if v.greeted[n] == today {
        return;
    }
    v.greeted[n] = today;
    v.village = v.village.saturating_add(1).min(100);
    v.people[n] = v.people[n].saturating_add(1 + (roll % 5) as u8).min(100);
}
const GIFTS: [[&str; 2]; 5] = [
    ["幸运", "Fortune"],
    ["力量", "Power"],
    ["坚守", "Guard"],
    ["疾风", "Speed"],
    ["巧钓", "Angling"],
];
pub(super) fn rite(d: &Island, i: usize) -> (u32, usize, u8) {
    let a = mix(d.id ^ mix(i as u64) ^ 0xAD376);
    (
        5 + (a % 6) as u32,
        ((a >> 10) % 5) as usize,
        8 + ((a >> 20) % 28) as u8,
    )
}
pub fn visit(d: &mut Island) -> Option<String> {
    let today = day(d) + 1;
    let i = towns(&d.world).find(|&i| d.player.distance(d.world.isles[i].p) < 220.)?;
    let (period, k, pct) = rite(d, i);
    if !today.is_multiple_of(period) {
        return None;
    }
    let v = d.bonds.entry(i);
    if v.last_rite == today {
        return None;
    }
    v.last_rite = today;
    d.bonds.gift = Some((k, pct, d.time + 240.));
    let name = GIFTS[k][d.en as usize];
    Some(if d.en {
        format!("Village blessing · {name} +{pct}% · 240s")
    } else {
        format!("祭祀祝福 · {name} +{pct}% · 持续一个游戏日")
    })
}
// 行情按半日结算，同一村庄的随机事件影响所有职业。口碑提供保底，个人满好感享受最高价。
fn event(d: &Island, i: usize) -> usize {
    match mix(d.id ^ mix(i as u64) ^ day(d) as u64) % 10 {
        0 => 1,
        1 => 2,
        2 => 3,
        _ => 0,
    }
}
pub(super) fn quote(d: &Island, i: usize, n: usize, j: usize, base: u32) -> u32 {
    let (town, person) = d.bonds.favor(i, n);
    let reputation = person.max(town / 2).min(100) as i64;
    let slot = ((d.time + 80.) / 120.) as u64;
    let seed = mix(d.id ^ mix(i as u64) ^ mix(n as u64 + 45) ^ mix(j as u64 + 811) ^ slot);
    let drift = (seed % 21) as i64 - 10 + [0, 10, -10, 6][event(d, i)];
    let rate = if j < super::shop::split(n) {
        10000 - 30 * reputation
    } else {
        10000 + 10 * reputation
    };
    // 回购保留价差，杜绝同一件商品在不同商人间反复倒卖。
    let market = ((base as i64 * (100 + drift) + 50) / 100).max(1);
    ((market * rate + 5000) / 10000).max(1) as u32
}
pub(super) fn details(d: &Island, i: usize, n: usize, u: &Ui) {
    let (town, person) = d.bonds.favor(i, n);
    let (period, k, pct) = rite(d, i);
    let today = day(d) + 1;
    let next = today.div_ceil(period) * period;
    let event = [
        ["平市", "Steady"],
        ["商船迟到", "Ship delayed"],
        ["丰收", "Harvest"],
        ["远航采购", "Expedition"],
    ][event(d, i)][d.en as usize];
    let gift = GIFTS[k][d.en as usize];
    let text = if d.en {
        format!(
            "Village {town}%   ·   Friend {person}%    |    {event}    |    Rite D{next} (every {period}d)   {gift} +{pct}%"
        )
    } else {
        format!(
            "村庄好感 {town}%   ·   个人好感 {person}%    |    {event}    |    第 {next} 天祭祀（每 {period} 天）  {gift} +{pct}%"
        )
    };
    u.text(&text, vec2(640., 132.), 16, MINT, 818.);
}
pub(super) fn banner(d: &Island, i: usize, q: Vec2, u: &Ui) {
    let (period, k, pct) = rite(d, i);
    let today = day(d) + 1;
    if today.is_multiple_of(period) {
        let gift = GIFTS[k][d.en as usize];
        let p = q - vec2(0., 212.);
        u.boxy(Rect::new(p.x - 129., p.y - 16., 258., 32.), INK);
        u.text(
            &format!("{} · {gift} +{pct}%", u.tr("今日祭祀", "Rite today")),
            p,
            18,
            GOLD,
            240.,
        );
    }
}

impl Bonds {
    pub fn draw(&self, d: &Island, u: &Ui) {
        if let Some((kind, pct, end)) = self.gift
            && end > d.time
            && let Some(label) = GIFTS.get(kind)
        {
            let s = format!(
                "{} · {} +{pct}%   {}s",
                u.tr("祝福", "Rite"),
                label[d.en as usize],
                (end - d.time).ceil() as u32
            );
            u.boxy(Rect::new(16., 268., 216., 32.), INK);
            u.text(&s, vec2(124., 284.), 15, GOLD, 207.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeatable_ritual_and_private_favors() {
        let mut d = Island {
            id: 1,
            name: "A".into(),
            ..Default::default()
        };
        let i = towns(&d.world).next().unwrap();
        let mut kinds = [false; 5];
        let mut periods = [false; 6];
        for id in 1..300 {
            d.id = id;
            let (period, k, pct) = rite(&d, i);
            assert!((8..=35).contains(&pct));
            kinds[k] = true;
            periods[period as usize - 5] = true;
        }
        assert!(kinds.iter().all(|v| *v) && periods.iter().all(|v| *v));
        let (period, k, pct) = rite(&d, i);
        d.player = d.world.isles[i].p;
        assert!(visit(&mut d).is_none());
        d.time = (period - 1) as f32 * 240.;
        assert!(visit(&mut d).is_some());
        assert!(visit(&mut d).is_none());
        assert!((d.bonds.bonus(k, d.time) - pct as f32 / 100.).abs() < 0.001);
        let t = d.time;
        for _ in 0..20 {
            bond(&mut d, i, 3);
        }
        assert!(matches!(d.bonds.favor(i, 3), (1, 1..=5)));
        for _ in 0..100 {
            d.time += 240.;
            bond(&mut d, i, 3);
        }
        d.time = t;
        assert_eq!(d.bonds.favor(i, 3), (100, 100));
        assert_eq!(d.bonds.favor(i, 2), (100, 0));
        assert_eq!(d.bonds.favor(i + 1, 3), (0, 0));
        assert!(d.add_hero("B".into(), 2));
        assert_eq!(d.bonds.favor(i, 3), (0, 0));
        assert_eq!(d.bonds.bonus(k, d.time), 0.);
        let mut d: Island = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
        assert!(d.swap_hero(1));
        assert_eq!(rite(&d, i), (period, k, pct));
        assert_eq!(d.bonds.favor(i, 3), (100, 100));
        assert!(visit(&mut d).is_none());
        d.time += 240.;
        assert_eq!(d.bonds.bonus(k, d.time), 0.);
        d.time = (period * 2 - 1) as f32 * 240.;
        assert!(visit(&mut d).is_some());
    }
    #[test]
    fn changing_prices_and_max_discount() {
        let mut d = Island::default();
        let i = towns(&d.world).next().unwrap();
        let mut prices = std::collections::HashSet::new();
        for slot in 0..120 {
            d.time = slot as f32 * 120.;
            d.bonds = Bonds::default();
            let b = quote(&d, i, 3, 3, 480);
            let s = quote(&d, i, 3, 4, 100);
            prices.insert((b, s));
            d.bonds.entry(i).people[3] = 100;
            assert_eq!(quote(&d, i, 3, 3, 480), (b * 7 + 5) / 10);
            assert_eq!(quote(&d, i, 3, 4, 100), (s * 11 + 5) / 10);
        }
        assert!(prices.len() > 40);
    }
}
