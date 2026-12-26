//! 本地合成的短音效。只在启动时计算 PCM，游戏事件只需调用 `play`。
//! quad-snd 的 Windows 线程在进入游戏前即初始化，设备失败时依赖默认的
//! panic=unwind 隔离该线程。TIDEISLE_MUTE=1 跳过本模块的加载与播放。
use macroquad::audio::{Sound, load_sound_from_bytes, play_sound_once};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug)]
pub enum Cue {
    Tap,
    Step,
    Paddle,
    Wood,
    Rock,
    Sand,
    Pickup,
    Eat,
    Build,
    Fire,
    Fish,
    Fail,
    Save,
    Start,
    Slash,
    Smash,
    Bow,
    Break,
    Warn,
}

const CUES: [Cue; 19] = [
    Cue::Tap,
    Cue::Step,
    Cue::Paddle,
    Cue::Wood,
    Cue::Rock,
    Cue::Sand,
    Cue::Pickup,
    Cue::Eat,
    Cue::Build,
    Cue::Fire,
    Cue::Fish,
    Cue::Fail,
    Cue::Save,
    Cue::Start,
    Cue::Slash,
    Cue::Smash,
    Cue::Bow,
    Cue::Break,
    Cue::Warn,
];

/// 生命、饱食或饮水低于该值时开始提醒。
pub const ALERT_LOW: f32 = 20.;
/// 刚好触发提醒时两次「滴滴」的最长间隔（秒）。
pub const ALERT_SLOW: f32 = 2.3;
/// 数值降到零时的最短间隔（秒），仍长于单次提示音时长。
pub const ALERT_FAST: f32 = 0.45;

/// 数值越接近零，提醒间隔越短；零与负数使用最短间隔。
pub fn alert_interval(lowest: f32) -> f32 {
    let ratio = (lowest.max(0.) / ALERT_LOW).clamp(0., 1.);
    ALERT_FAST + (ALERT_SLOW - ALERT_FAST) * ratio
}

/// 低生命、饥饿与缺水的提示节拍。打开游戏菜单时冻结，不吞掉已走过的间隔。
#[derive(Default)]
pub struct Alert {
    wait: f32,
}

impl Alert {
    /// 返回本帧是否应播放一次提示音。`paused` 为真时计时暂停。
    pub fn tick(&mut self, vitals: [f32; 3], dt: f32, paused: bool) -> bool {
        if paused || dt <= 0. || !dt.is_finite() {
            return false;
        }
        let lowest = vitals.into_iter().fold(f32::INFINITY, f32::min);
        if !(lowest <= ALERT_LOW) {
            self.wait = 0.;
            return false;
        }
        self.wait -= dt;
        if self.wait > 0. {
            return false;
        }
        self.wait = alert_interval(lowest);
        true
    }
}

// 试听原声按每桨 680 ms 切分，停船后不再触发下一桨。
const PADDLES: [&[u8]; 4] = [
    include_bytes!("../assets/paddle0.wav"),
    include_bytes!("../assets/paddle1.wav"),
    include_bytes!("../assets/paddle2.wav"),
    include_bytes!("../assets/paddle3.wav"),
];

#[derive(Default)]
pub struct Audio {
    extra_paddles: [Option<Sound>; PADDLES.len() - 1],
    stroke: std::cell::Cell<usize>,
    sounds: [Option<Sound>; CUES.len()],
}

impl Audio {
    pub async fn new() -> Self {
        let mut bank = Self::default();
        if std::env::var_os("TIDEISLE_MUTE").is_some_and(|s| s == "1") {
            return bank;
        }
        for cue in CUES {
            bank.sounds[cue as usize] = load_sound_from_bytes(&synthesize(cue)).await.ok();
        }
        for (slot, wav) in bank.extra_paddles.iter_mut().zip(&PADDLES[1..]) {
            *slot = load_sound_from_bytes(wav).await.ok();
        }
        bank
    }

    pub fn play(&self, cue: Cue) {
        let mut slot = &self.sounds[cue as usize];
        if matches!(cue, Cue::Paddle) {
            let i = self.stroke.get();
            self.stroke.set((i + 1) % PADDLES.len());
            if i > 0 {
                slot = &self.extra_paddles[i - 1];
            }
        }
        if let Some(sound) = slot {
            play_sound_once(sound);
        }
    }
}

// 直接匹配 quad-snd 混音采样率，避免再次重采样。后端会复制单声道到左右声道。
const RATE: u32 = 44_100;

#[derive(Default)]
struct Clip(Vec<f32>);

impl Clip {
    /// 统一的毫秒时间轴和平滑起落包络，允许不同声部互相重叠。
    fn layer(&mut self, at: usize, ms: usize, gain: f32, mut wave: impl FnMut(f32) -> f32) {
        let offset = at * RATE as usize / 1000;
        let len = ms * RATE as usize / 1000;
        self.0.resize(self.0.len().max(offset + len), 0.0);
        for (i, sample) in self.0[offset..offset + len].iter_mut().enumerate() {
            let t = i as f32 / RATE as f32;
            let decay = 1.0 - i as f32 / (len - 1) as f32;
            *sample += wave(t) * gain * (t * 400.0).min(1.0) * decay * decay;
        }
    }

    /// 线性滑音叠加弱二次泛音；相位取频率积分以免滑音末端越调。
    fn tone(&mut self, at: usize, ms: usize, from: f32, to: f32, gain: f32) {
        let slope = (to - from) * 500.0 / ms as f32;
        self.layer(at, ms, gain, |t| {
            let phase = TAU * t * (from + t * slope);
            phase.sin() + (phase * 2.01).sin() * 0.13
        });
    }

    /// 固定种子的带限沙沙声，不占用地图或钓鱼的随机数序列。
    fn rustle(&mut self, at: usize, ms: usize, brightness: f32, gain: f32) {
        let mut state = 0x51ea_f01du32 ^ at as u32;
        let (mut low, mut high) = (0.0, 0.0);
        self.layer(at, ms, gain, |_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = state as f32 / u32::MAX as f32 * 2.0 - 1.0;
            high += brightness * (noise - high);
            low += 0.02 * (high - low);
            high - low
        });
    }

    fn chime(&mut self, notes: &[f32], interval: usize) {
        for (i, &hz) in notes.iter().enumerate() {
            let at = i * interval;
            self.tone(at, 310, hz, hz, 0.14);
            self.tone(at, 94, hz * 3.0, hz * 3.0, 0.025);
        }
    }

    /// 内存中的 RIFF/WAVE，16-bit 小端有符号 PCM；无需音频素材文件。
    fn wav(self) -> Vec<u8> {
        let bytes = self.0.len() as u32 * 2;
        let mut out = Vec::with_capacity(44 + bytes as usize);
        out.extend(b"RIFF");
        out.extend((36 + bytes).to_le_bytes());
        out.extend(b"WAVEfmt ");
        out.extend(16u32.to_le_bytes());
        out.extend(1u16.to_le_bytes()); // PCM
        out.extend(1u16.to_le_bytes()); // 单声道
        out.extend(RATE.to_le_bytes());
        out.extend((RATE * 2).to_le_bytes());
        out.extend(2u16.to_le_bytes());
        out.extend(16u16.to_le_bytes());
        out.extend(b"data");
        out.extend(bytes.to_le_bytes());
        for sample in self.0 {
            out.extend(((sample * i16::MAX as f32) as i16).to_le_bytes());
        }
        out
    }
}

/// 「潮冠」：四个和弦下行，八分音符拨弦向上回应，最后一个高音延长。
pub fn coronation() -> Vec<u8> {
    let mut s = Clip::default();
    let hz = |key: i32| 440. * 2.0_f32.powf((key - 69) as f32 / 12.);
    for (bar, (bass, notes)) in [
        (50, [66, 69, 74, 78]),
        (47, [66, 71, 74, 81]),
        (43, [67, 71, 76, 83]),
        (45, [69, 73, 76, 81]),
        (38, [69, 74, 78, 86]),
    ]
    .into_iter()
    .enumerate()
    {
        let at = bar * 720;
        let sustain = if bar == 4 { 1800 } else { 1050 };
        s.tone(at, sustain, hz(bass), hz(bass), 0.21);
        for (i, key) in notes.into_iter().enumerate() {
            let start = at + i * 135;
            let f = hz(key);
            s.tone(start, sustain, f, f, 0.15);
            s.tone(start, 480, f * 2., f * 2., 0.041);
            s.tone(start + 210, 730, f, f, 0.036);
        }
    }
    s.wav()
}

fn synthesize(cue: Cue) -> Vec<u8> {
    let mut s = Clip::default();
    match cue {
        Cue::Break => {
            s.rustle(0, 100, 0.45, 0.26);
            s.tone(0, 151, 210., 65., 0.27);
            s.tone(19, 195, 1050., 833., 0.18);
            s.tone(67, 232, 1580., 1420., 0.11);
        }
        Cue::Slash => {
            s.rustle(0, 125, 0.55, 0.37);
            s.tone(25, 121, 620., 145., 0.2);
            s.tone(32, 170, 1165., 1013., 0.09);
        }
        Cue::Smash => {
            s.tone(0, 276, 168., 39., 0.36);
            s.rustle(0, 220, 0.33, 0.4);
            s.rustle(62, 163, 0.51, 0.26);
        }
        Cue::Bow => {
            s.tone(0, 112, 534., 208., 0.17);
            s.rustle(10, 142, 0.23, 0.25);
            s.tone(70, 121, 145., 75., 0.2);
        }
        Cue::Tap => s.tone(0, 76, 610., 880., 0.12),
        Cue::Step => {
            s.tone(0, 90, 126., 68., 0.078);
            s.rustle(7, 104, 0.16, 0.14);
        }
        Cue::Paddle => return PADDLES[0].to_vec(),
        Cue::Wood => {
            s.rustle(0, 56, 0.45, 0.22);
            s.tone(2, 160, 264., 162., 0.28);
            s.tone(12, 90, 554., 530., 0.12);
        }
        Cue::Rock => {
            s.rustle(0, 52, 0.58, 0.16);
            s.tone(0, 208, 808., 786., 0.16);
            s.tone(3, 143, 1513., 1508., 0.08);
            s.tone(70, 92, 1098., 978., 0.08);
        }
        Cue::Sand => {
            s.rustle(0, 213, 0.17, 0.4);
            s.rustle(88, 178, 0.38, 0.16);
        }
        Cue::Pickup => s.chime(&[784., 1046.5], 63),
        Cue::Eat => {
            for at in [0, 138] {
                s.rustle(at, 65, 0.58, 0.22);
                s.rustle(at + 28, 84, 0.21, 0.18);
                s.tone(at + 8, 95, 245., 108., 0.15);
            }
        }
        Cue::Build => {
            s.tone(0, 161, 175., 74., 0.28);
            s.rustle(13, 230, 0.21, 0.26);
            s.chime(&[392., 493.88, 587.33], 88);
        }
        Cue::Fire => {
            s.rustle(0, 526, 0.11, 0.37);
            for at in [29, 108, 135, 229, 366] {
                s.rustle(at, 31, 0.69, 0.18);
                s.tone(at, 44, 507., 164., 0.084);
            }
        }
        Cue::Fish => {
            s.rustle(0, 280, 0.27, 0.23);
            s.tone(16, 108, 363., 1110., 0.16);
            s.tone(129, 130, 549., 1427., 0.13);
        }
        Cue::Fail => s.tone(0, 190, 294., 147., 0.14),
        Cue::Save => s.chime(&[659.26, 587.33, 784.], 83),
        Cue::Start => s.chime(&[392., 493.88, 587.33, 880., 784.], 114),
        // 轻微急促的两声短鸣，给生存数值留出提醒但不盖住音乐。
        Cue::Warn => {
            s.tone(0, 54, 932., 932., 0.12);
            s.tone(104, 54, 932., 932., 0.12);
        }
    }
    s.wav()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_cue_has_valid_pcm_with_headroom() {
        for (index, cue) in CUES.into_iter().enumerate() {
            assert_eq!(cue as usize, index);
            let wav = synthesize(cue);
            let field = |start| u32::from_le_bytes(wav[start..start + 4].try_into().unwrap());
            assert_eq!(&wav[..4], b"RIFF");
            assert_eq!(field(4) + 8, wav.len() as u32);
            assert_eq!(&wav[8..16], b"WAVEfmt ");
            assert_eq!(field(24), RATE);
            assert_eq!(&wav[36..40], b"data");
            assert_eq!(field(40) + 44, wav.len() as u32);
            assert_eq!(&wav[44..46], &[0, 0]);
            assert_eq!(&wav[wav.len() - 2..], &[0, 0]);
            let peak = wav[44..]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|s| i16::from_le_bytes([s[0], s[1]]).unsigned_abs())
                .max()
                .unwrap();
            assert!((1000..24000).contains(&peak), "{cue:?}: {peak}");
        }
    }

    #[test]
    fn legendary_fanfare_fits_ducking_window() {
        let wav = coronation();
        assert_eq!(&wav[..4], b"RIFF");
        let seconds = (wav.len() - 44) as f32 / (2 * RATE) as f32;
        assert!((4.9..=5.2).contains(&seconds));
        assert!(
            wav[44..]
                .as_chunks::<2>()
                .0
                .iter()
                .any(|v| i16::from_le_bytes([v[0], v[1]]) > 2000)
        );
    }

    #[test]
    fn silent_bank_needs_no_device_or_window() {
        let bank = Audio::default();
        for cue in CUES {
            bank.play(cue);
        }
    }

    #[test]
    fn warn_interval_shortens_as_vitals_approach_zero() {
        let values = [0., 5., 10., 15., ALERT_LOW];
        for pair in values.windows(2) {
            assert!(alert_interval(pair[0]) < alert_interval(pair[1]));
        }
        assert_eq!(alert_interval(0.), ALERT_FAST);
        assert_eq!(alert_interval(-4.), ALERT_FAST);
        assert_eq!(alert_interval(ALERT_LOW), ALERT_SLOW);
    }

    #[test]
    fn alert_beeps_immediately_and_freezes_only_while_paused() {
        let mut a = Alert::default();
        assert!(!a.tick([100., 100., 100.], 5., false));
        assert!(a.tick([10., 100., 100.], 0.1, false));
        assert_eq!(a.wait, alert_interval(10.));
        // 打开菜单时不计时，也不播放；菜单关闭后继续剩余间隔。
        assert!(!a.tick([10., 100., 100.], 100., true));
        assert_eq!(a.wait, alert_interval(10.));
        let wait = alert_interval(10.);
        assert!(!a.tick([10., 100., 100.], wait - 0.01, false));
        assert!(a.tick([10., 100., 100.], 0.02, false));
        // 更接近零时下一次间隔更短。
        assert!(a.tick([2., 100., 100.], 100., false));
        assert_eq!(a.wait, alert_interval(2.));
        // 数值恢复后清除等待，下次跌破阈值立刻提醒。
        assert!(!a.tick([21., 100., 100.], 0.01, false));
        assert!(a.tick([21., 100., 20.], 0.01, false));
    }
}
