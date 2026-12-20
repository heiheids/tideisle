//! 原创曲目由 tools/score.py 离线生成。战斗时钟由房主判定，曲目与音量在本机选择。
use crate::save::Island;
use macroquad::audio::{
    PlaySoundParams, Sound, load_sound_from_bytes, play_sound, set_sound_volume, stop_sound,
};
const LENGTH: [f32; 9] = include!("../assets/score/lengths.in");
macro_rules! tracks{($($n:literal),*)=>{[$(include_bytes!(concat!("../assets/score/",$n,".ogg")) as &[u8]),*]}}
const MUSIC: [&[u8]; 9] = tracks!(0, 1, 2, 3, 4, 5, 6, 7, 8);
#[derive(Default)]
struct Conductor {
    current: Option<usize>,
    elapsed: f32,
    quiet: f32,
    last: [Option<usize>; 3],
    leisure: Vec<usize>,
    gain: f32,
}
fn mood(d: &Island) -> usize {
    if d.spirit {
        0
    } else if d.combat_until[1] > d.time {
        2
    } else {
        usize::from(d.combat_until[0] > d.time)
    }
}
impl Conductor {
    /// 休闲音乐使用一个三曲队列。每一轮固定播放 0、1、2 各一次，
    /// 起始位置随机，轮次之间也不会连续从同一首开始。
    fn next_leisure(&mut self) -> usize {
        if self.leisure.is_empty() {
            let start = self.last[0]
                .map(|last| (last + macroquad::rand::gen_range(1, 3)) % 3)
                .unwrap_or_else(|| macroquad::rand::gen_range(0, 3));
            self.leisure = (0..3).map(|offset| (start + offset) % 3).collect();
        }
        self.leisure.remove(0)
    }
    // 战斗立即抢占。脱战淡出 3 秒，再留 11 秒静默。中途再次进入战斗会立即打破静默。
    fn step(&mut self, mode: usize, dt: f32) {
        self.elapsed += dt;
        if mode != 0 {
            self.quiet = 14.;
        } else {
            self.quiet = (self.quiet - dt).max(0.);
        }
        if mode == 0 && self.quiet > 0. {
            self.gain = ((self.quiet - 11.) / 3.).clamp(0., 1.);
            if self.gain == 0. {
                self.current = None;
            }
            return;
        }
        if self
            .current
            .is_none_or(|n| n / 3 != mode || self.elapsed >= LENGTH[n])
        {
            let base = mode * 3;
            let pick = if mode == 0 {
                self.next_leisure()
            } else if let Some(last) = self.last[mode] {
                base + (last % 3 + macroquad::rand::gen_range(1, 3)) % 3
            } else {
                base + macroquad::rand::gen_range(0, 3)
            };
            self.last[mode] = Some(pick);
            self.current = Some(pick);
            self.elapsed = 0.;
        }
        self.gain = if mode == 0 {
            (self.elapsed / 3.).min(1.)
        } else {
            1.
        };
    }
}
pub struct Player {
    bank: Vec<Option<Sound>>,
    fanfare: Option<Sound>,
    remaining: f32,
    state: Conductor,
    volume: f32,
}
impl Player {
    pub async fn new() -> Self {
        let mut bank = vec![];
        if std::env::var_os("TIDEISLE_MUTE").is_none_or(|s| s != "1") {
            for bytes in MUSIC {
                bank.push(load_sound_from_bytes(bytes).await.ok());
            }
        }
        let fanfare = if bank.is_empty() {
            None
        } else {
            load_sound_from_bytes(&crate::sound::coronation())
                .await
                .ok()
        };
        Self {
            fanfare,
            remaining: 0.,
            bank,
            state: Default::default(),
            volume: 0.,
        }
    }
    pub fn celebrate(&mut self, d: &Island) {
        if let Some(track) = &self.fanfare
            && !d.mute
            && d.settings.music != 0
        {
            stop_sound(track);
            play_sound(
                track,
                PlaySoundParams {
                    looped: false,
                    volume: d.settings.music.min(4) as f32 * 0.23,
                },
            );
            self.remaining = 5.2;
        }
    }
    pub fn update(&mut self, d: &Island, dt: f32) {
        if self.bank.is_empty() {
            return;
        }
        let old = self.state.current;
        self.state.step(mood(d), dt);
        let next = self.state.current;
        // 不重启原曲：钓获乐段结束时在一秒内把伴奏渐推回原音量。
        if self.remaining > 0. {
            self.remaining = (self.remaining - dt).max(0.);
            if let Some(track) = &self.fanfare {
                set_sound_volume(
                    track,
                    if d.mute {
                        0.
                    } else {
                        d.settings.music.min(4) as f32 * 0.23
                    },
                );
            }
        }
        let duck = 1. - self.remaining.min(1.) * 0.86;
        let volume = duck * self.state.gain * d.settings.music.min(4) as f32 * 0.105;
        if old != next {
            if let Some(sound) = old.and_then(|i| self.bank.get(i).and_then(Option::as_ref)) {
                stop_sound(sound);
            }
            if let Some(sound) = next.and_then(|i| self.bank.get(i).and_then(Option::as_ref)) {
                play_sound(
                    sound,
                    PlaySoundParams {
                        looped: false,
                        volume,
                    },
                );
            }
        } else if let Some(sound) = next.and_then(|i| self.bank.get(i).and_then(Option::as_ref))
            && volume != self.volume
        {
            set_sound_volume(sound, volume);
        }
        self.volume = volume;
    }
}
#[test]
fn transitions_and_rotation() {
    let mut c = Conductor::default();
    for mode in 0..3 {
        let mut seen = [false; 3];
        for _ in 0..120 {
            let old = c.current;
            c.step(mode, 99.);
            let i = c.current.unwrap();
            assert_ne!(Some(i), old);
            assert_eq!(i / 3, mode);
            seen[i % 3] = true;
        }
        assert!(seen.into_iter().all(|v| v));
    }
    c.step(1, 0.01);
    assert_eq!(c.gain, 1.);
    c.step(0, 1.5);
    assert!((c.gain - 0.5).abs() < 0.01);
    c.step(0, 1.5);
    assert!(c.current.is_none());
    c.step(0, 10.5);
    assert!(c.current.is_none());
    c.step(0, 0.6);
    assert!(c.current.unwrap() < 3 && c.gain < 0.1);
    c.step(0, 1.5);
    assert_eq!(c.gain, 0.5);
    c.step(1, 0.01);
    c.step(0, 5.);
    c.step(2, 0.01);
    assert!(c.current.unwrap() >= 6 && c.gain == 1.);
}

#[test]
fn music_follows_the_current_character_and_prioritizes_boss() {
    let mut d = Island {
        name: "A".into(),
        time: 4.,
        ..Default::default()
    };
    d.combat_until = [5., 0.];
    assert_eq!(mood(&d), 1);
    assert!(d.add_hero("B".into(), 0));
    assert_eq!(mood(&d), 0);
    d.combat_until = [6., 7.];
    assert_eq!(mood(&d), 2);
    assert!(d.swap_hero(1));
    assert_eq!(mood(&d), 1);
    d.time = 5.;
    assert_eq!(mood(&d), 0);
    assert!(d.swap_hero(1));
    assert_eq!(mood(&d), 2);
    d.spirit = true;
    assert_eq!(mood(&d), 0);
}

#[test]
fn every_leisure_round_plays_all_three_even_with_interruptions() {
    let mut c = Conductor::default();
    let mut previous = None;
    for _ in 0..96 {
        let mut ids = [0; 3];
        for (j, id) in ids.iter_mut().enumerate() {
            if j == 1 {
                c.step(1, 0.2);
                c.step(0, 14.1);
            } else {
                c.step(0, 99.);
            }
            *id = c.current.unwrap();
            assert_ne!(Some(*id), previous);
            previous = Some(*id);
        }
        ids.sort_unstable();
        assert_eq!(ids, [0, 1, 2]);
    }
}
