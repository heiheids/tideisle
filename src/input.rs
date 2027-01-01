//! 输入快照：只在这里访问系统键盘。改键、帮助与 HUD 共用同一份动作映射。
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

pub(crate) fn shortcut_pressed(key: KeyCode) -> bool {
    command_pressed(key)
        || ((is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl))
            && is_key_pressed(key))
}

pub(crate) fn copy_selection(value: &str) -> bool {
    if !value.is_empty() && (command_pressed(KeyCode::C) || command_pressed(KeyCode::X)) {
        macroquad::miniquad::window::clipboard_set(value);
        return true;
    }
    false
}

pub(crate) fn command_pressed(key: KeyCode) -> bool {
    #[cfg(target_os = "macos")]
    return is_command_pressed(key);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = key;
        false
    }
}

// 保留旧存档的前三个索引。不同宽高比通过 viewport 扩大可见范围。
pub const SIZES: &[(u32, u32)] = &[
    (1024, 576),
    (1280, 720),
    (1600, 900),
    (960, 540),
    (1366, 768),
    (1440, 900),
    (1920, 1080),
    (2560, 1440),
    (800, 600),
    (1024, 768),
    (1280, 800),
    (1280, 960),
    (1280, 1024),
    (1360, 768),
    (1600, 1000),
    (1680, 1050),
    (1920, 1200),
    (2048, 1152),
    (2560, 1080),
    (2560, 1600),
    (3440, 1440),
    (3840, 2160),
    (3840, 1600),
    (5120, 1440),
];

// 只保存稳定的键名，不把后端的扫描码写进存档，也不接受方向键、Esc 和系统键。
macro_rules! keyboard {
    ($($name:ident $(=> $label:literal)?),+ $(,)?) => {
        #[derive(Clone,Copy,Debug,Eq,PartialEq,Serialize,Deserialize)]
        pub enum Key {$($name),+}
        impl Key {
            pub fn from_code(code: KeyCode) -> Option<Self> {
                match code {$(KeyCode::$name => Some(Self::$name),)+ _ => None}
            }
            fn code(self) -> KeyCode {
                match self {$(Self::$name => KeyCode::$name),+}
            }
            pub fn label(self) -> &'static str {
                match self {$(Self::$name => keyboard!(@name $name $($label)?)),+}
            }
        }
    };
    (@name $name:ident $label:literal) => {$label};
    (@name $name:ident) => {stringify!($name)};
}
keyboard!(A,B,C,D,E,F,G,H,I,J,K,L,M,N,O,P,Q,R,S,T,U,V,W,X,Y,Z,
    Key0=>"0",Key1=>"1",Key2=>"2",Key3=>"3",Key4=>"4",Key5=>"5",Key6=>"6",Key7=>"7",Key8=>"8",Key9=>"9",
    Kp0=>"Num 0",Kp1=>"Num 1",Kp2=>"Num 2",Kp3=>"Num 3",Kp4=>"Num 4",Kp5=>"Num 5",Kp6=>"Num 6",Kp7=>"Num 7",Kp8=>"Num 8",Kp9=>"Num 9",
    F1,F2,F3,F4,F5,F6,F7,F8,F9,F10,F11,F12, Space,Tab,Enter,Backspace,Insert,Delete,Home,End, PageUp,PageDown,
    LeftShift=>"L Shift",RightShift=>"R Shift",LeftControl=>"L Ctrl",RightControl=>"R Ctrl",
    Comma=>",",Period=>".",Slash=>"/",Semicolon=>";",Minus=>"-",Equal=>"=",LeftBracket=>"[",RightBracket=>"]",Backslash=>"\\",Apostrophe=>"'",GraveAccent=>"`");

// 顺序即数据格式：后续版本若增添动作，应在尾部追加并迁移旧档。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Bind {
    Up,
    Left,
    Down,
    Right,
    Bag,
    Pack,
    Action,
    Eat,
    Normal,
    Journal,
    Map,
    Help,
    Save,
    Slot1,
    Slot2,
    Slot3,
    Slot4,
    Slot5,
    Slot6,
    Slot7,
    Slot8,
    Tide,
    Pulse,
    Heavy,
    Chat,
}
use Bind::*;
pub const ACTIONS: [Bind; 25] = [
    Up, Left, Down, Right, Bag, Pack, Action, Eat, Normal, Journal, Map, Help, Save, Slot1, Slot2,
    Slot3, Slot4, Slot5, Slot6, Slot7, Slot8, Tide, Pulse, Heavy, Chat,
];
// 保存和联机快照保留原来的 24 项数组。聊天单独存储，旧客户端会忽略这一字段。
#[derive(Serialize, Deserialize)]
struct SavedBindings {
    keys: Option<Vec<Key>>,
    chat: Option<Key>,
}
impl From<Bindings> for SavedBindings {
    fn from(value: Bindings) -> Self {
        Self {
            keys: Some(value.keys[..Chat as usize].to_vec()),
            chat: Some(value.keys[Chat as usize]),
        }
    }
}
impl TryFrom<SavedBindings> for Bindings {
    type Error = &'static str;
    fn try_from(saved: SavedBindings) -> Result<Self, Self::Error> {
        let defaults = Self::default().keys;
        let mut keys = saved
            .keys
            .unwrap_or_else(|| defaults[..Chat as usize].to_vec());
        if !(21..=Chat as usize).contains(&keys.len()) {
            return Err("invalid bindings");
        }
        // 旧档若占用了新增动作的默认键，保留原操作，给新动作补一个空闲键。
        while keys.len() < ACTIONS.len() {
            if keys.len() == Chat as usize
                && let Some(key) = saved.chat
            {
                keys.push(key);
                break;
            }
            let preferred = defaults[keys.len()];
            let k = [preferred, Key::Q, Key::Space, Key::T, Key::V]
                .into_iter()
                .chain(defaults)
                .find(|k| !keys.contains(k))
                .ok_or("no free key")?;
            keys.push(k);
        }
        Ok(Self {
            keys: keys.try_into().map_err(|_| "invalid bindings")?,
        })
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "SavedBindings", into = "SavedBindings")]
pub struct Bindings {
    keys: [Key; ACTIONS.len()],
}
impl Default for Bindings {
    fn default() -> Self {
        use Key::*;
        Self {
            keys: [
                W, A, S, D, E, I, F, G, R, J, M, H, F5, Key1, Key2, Key3, Key4, Key5, Key6, Key7,
                Key8, Q, V, T, Tab,
            ],
        }
    }
}
impl Bindings {
    pub fn valid(&self) -> bool {
        self.keys
            .iter()
            .enumerate()
            .all(|(i, key)| !self.keys[..i].contains(key))
    }
    pub fn label(&self, action: Bind) -> &'static str {
        self.keys[action as usize].label()
    }
    pub fn hot_label(&self, i: usize) -> &'static str {
        self.keys[Slot1 as usize + i].label()
    }
    pub fn owner(&self, key: Key) -> Option<Bind> {
        self.keys.iter().position(|&k| k == key).map(|i| ACTIONS[i])
    }
    /// 有占用时，调用方先提示玩家确认，再交换两个键，避免产生无键可用的动作。
    pub fn assign(&mut self, action: Bind, key: Key) {
        if let Some(other) = self.owner(key) {
            self.keys.swap(other as usize, action as usize)
        } else {
            self.keys[action as usize] = key;
        }
    }
    pub(crate) fn code(&self, action: Bind) -> KeyCode {
        self.keys[action as usize].code()
    }
}

pub use crate::viewport::View;
impl View {
    pub fn read(&self, keys: &Bindings) -> Controls {
        let down = |action| is_key_down(keys.code(action));
        let press = |action| is_key_pressed(keys.code(action));
        let direction = |a, b| if down(a) || is_key_down(b) { 1. } else { 0. };
        let axis = vec2(
            direction(Right, KeyCode::Right) - direction(Left, KeyCode::Left),
            direction(Down, KeyCode::Down) - direction(Up, KeyCode::Up),
        );
        let pointer = self.project(Vec2::from(mouse_position()));
        let inside = crate::viewport::centered(self.size).contains(pointer);
        let held = inside && is_mouse_button_down(MouseButton::Left);
        let hot = ACTIONS[Slot1 as usize..=Slot8 as usize]
            .iter()
            .position(|&s| press(s));
        let hot_held = ACTIONS[Slot1 as usize..=Slot8 as usize]
            .iter()
            .position(|&s| down(s));
        Controls {
            teleport: None,
            creative_item: None,
            bench_recipe: None,
            waystone_name: None,
            snap: false,
            viewport: self.size,
            axis: axis.normalize_or_zero(),
            pointer,
            pressed: inside && is_mouse_button_pressed(MouseButton::Left),
            held,
            right: inside && is_mouse_button_pressed(MouseButton::Right),
            alt: is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt),
            sample_slot: None,
            middle_pressed: inside && is_mouse_button_pressed(MouseButton::Middle),
            middle_down: inside && is_mouse_button_down(MouseButton::Middle),
            no_follow: false,
            right_held: inside && is_mouse_button_down(MouseButton::Right),
            wheel: if inside { mouse_wheel().1 } else { 0. },
            hot,
            hot_held,
            back: is_key_pressed(KeyCode::Escape),
            raw: get_last_key_pressed(),
            bag: press(Bag),
            pack: press(Pack),
            action: press(Action),
            sweep: down(Action),
            map: press(Map),
            help: press(Help),
            save: press(Save) || command_pressed(KeyCode::S),
            normal: inside && (press(Normal) || down(Normal)),
            auto_aim: false,
            heavy: inside && (press(Heavy) || down(Heavy)),
            shift: is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift),
            journal: press(Journal),
            eat: press(Eat),
            tide: press(Tide),
            pulse: press(Pulse),
        }
    }
}
#[derive(Default, Clone, Copy, Serialize, Deserialize)]
pub struct Controls {
    #[serde(default)]
    pub viewport: Vec2,
    #[serde(default)]
    pub snap: bool,
    #[serde(default)]
    pub teleport: Option<Vec2>,
    pub pointer: Vec2,
    pub pressed: bool,
    pub held: bool,
    pub right: bool,
    #[serde(default)]
    pub alt: bool,
    #[serde(default)]
    pub middle_pressed: bool,
    #[serde(default)]
    pub sample_slot: Option<usize>,
    #[serde(skip)]
    pub middle_down: bool,
    // 右键按下沿只交互一次；持续状态用于跟随和进食，不能重放交互。
    #[serde(default)]
    pub right_held: bool,
    /// 只禁用移动，不能吞掉手持食物的右键长按。
    #[serde(default)]
    pub no_follow: bool,
    #[serde(default)]
    pub creative_item: Option<usize>,
    /// 工作台原始配方序号，不使用可能因共享库存变化而移动的行号。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bench_recipe: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waystone_name: Option<[char; crate::travel::NAME_LEN]>,
    pub wheel: f32,
    pub axis: Vec2,
    pub back: bool,
    pub hot: Option<usize>,
    #[serde(default)]
    pub hot_held: Option<usize>,
    pub bag: bool,
    pub sweep: bool,
    pub pack: bool,
    pub map: bool,
    pub help: bool,
    pub action: bool,
    pub save: bool,

    #[serde(default)]
    pub normal: bool,
    /// 触屏攻击键未拖动时由房主选取附近敌人，客户端不传目标序号。
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub auto_aim: bool,
    #[serde(default)]
    pub heavy: bool,
    #[serde(default)]
    pub shift: bool,
    pub journal: bool,
    pub eat: bool,
    #[serde(default)]
    pub tide: bool,
    #[serde(default)]
    pub pulse: bool,
    #[serde(skip)]
    pub raw: Option<KeyCode>,
}
impl Controls {
    pub fn visible(&self) -> Rect {
        crate::viewport::centered(self.viewport)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chat_swaps_with_bag_and_preserves_old_keyboard_layouts() {
        let mut keys = Bindings::default();
        assert_eq!(keys.code(Chat), KeyCode::Tab);
        keys.assign(Bag, Key::from_code(KeyCode::Tab).unwrap());
        assert_eq!(
            (keys.code(Bag), keys.code(Chat)),
            (KeyCode::Tab, KeyCode::E)
        );
        let mut json = serde_json::to_value(keys).unwrap();
        assert_eq!(json["keys"].as_array().unwrap().len(), 24);
        assert_eq!(
            serde_json::from_value::<Bindings>(json.clone()).unwrap(),
            keys
        );
        json.as_object_mut().unwrap().remove("chat");
        let legacy = serde_json::from_value::<Bindings>(json).unwrap();
        assert!(legacy.valid());
        assert_eq!(legacy.code(Bag), KeyCode::Tab);
        assert_ne!(legacy.code(Chat), KeyCode::Tab);
    }
    #[test]
    fn default_keys_and_swap_roundtrip() {
        let mut k = Bindings::default();
        assert!(k.valid());
        assert_eq!(k.code(Bag), KeyCode::E);
        assert_eq!(k.code(Action), KeyCode::F);
        assert_eq!(k.hot_label(7), "8");
        for action in ACTIONS {
            assert_eq!(
                Key::from_code(k.code(action)),
                Some(k.keys[action as usize])
            );
        }
        k.assign(Bag, Key::F);
        assert_eq!(k.label(Action), "E");
        k.assign(Slot8, Key::Space);
        assert_eq!(k.hot_label(7), "Space");
        assert!(k.valid());
        let json = serde_json::to_string(&k).unwrap();
        assert_eq!(serde_json::from_str::<Bindings>(&json).unwrap(), k);
        let mut old = serde_json::to_value(k).unwrap();
        old["keys"].as_array_mut().unwrap().pop();
        assert_eq!(serde_json::from_value::<Bindings>(old.clone()).unwrap(), k);
        old["keys"].as_array_mut().unwrap().pop();
        assert_eq!(serde_json::from_value::<Bindings>(old.clone()).unwrap(), k);
        old["keys"].as_array_mut().unwrap().pop();
        old["keys"][0] = "Q".into();
        let restored: Bindings = serde_json::from_value(old).unwrap();
        assert!(restored.valid());
        assert_eq!(restored.label(Up), "Q");
        assert_eq!(restored.label(Tide), "T");
        assert_ne!(restored.label(Heavy), "T");
        assert_eq!(k.label(Normal), "R");
        assert_eq!(k.label(Heavy), "T");
        k.keys[0] = k.keys[1];
        assert!(!k.valid());
        assert_eq!(Key::from_code(KeyCode::Escape), None);
        assert_eq!(Key::from_code(KeyCode::Up), None);
        assert_eq!(SIZES[1], (1280, 720));
    }
}
