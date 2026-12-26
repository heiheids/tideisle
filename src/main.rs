#[cfg(target_os = "android")]
mod mobile;
#[cfg(any(test, target_os = "android"))]
#[cfg_attr(all(test, not(target_os = "android")), allow(dead_code))]
// 桌面测试不初始化 GPU，只跑手势逻辑。
mod touch;
// Android 由原生库入口启动，所有相对路径限定到本应用的私有文件目录。
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn quad_main() {
    std::env::set_current_dir(std::env::var_os("HOME").expect("filesDir")).expect("Android cwd");
    main();
}
mod achievements;
mod biome;
mod catalog;
mod chat;
mod climate;
mod combat;
mod craft;
mod dungeon;
mod farm;
mod feed;
mod fishing;
mod food;
mod game;
mod gamepad;
mod gear;
mod handbook;
mod horizon;
mod hud;
mod industry;
mod industry_preview;
mod input;
mod inventory;
mod items;
mod kitchen;
mod kitchen_preview;
mod lan;
mod life;
mod lighting;
mod lobby;
mod loot;
mod maps;
mod menus;
mod moves;
mod music;
mod ocean_preview;
mod ocean_zone;
mod orchard;
mod panels;
mod pause;
mod profiles;
mod progress;
mod render;
mod rest;
mod review_preview;
mod room;
mod ruins;
mod rules;
mod save;
mod season_preview;
mod settlement;
mod sheet;
mod shore;
mod skills;
mod sound;
mod stone;
mod terrain;
#[cfg(test)]
mod tests;
mod title;
mod travel;
mod treasure;
mod trophy;
mod ui;
mod viewport;
mod village;
mod water;
mod wild;
mod wire;
mod world;
use game::Game;
use inventory::{Inventory, Mode};
use lobby::ResultAction;
use macroquad::prelude::*;
use panels::{Event, Page};
use sound::Cue;
#[cfg(target_os = "macos")]
fn mac_renderer() -> miniquad::conf::AppleGfxApi {
    use miniquad::conf::AppleGfxApi;
    let metal = std::env::args().any(|a| a == "--metal")
        || std::env::var("TIDEISLE_RENDERER").as_deref() == Ok("metal");
    if metal && miniquad::native::macos::metal_available() {
        AppleGfxApi::Metal
    } else {
        AppleGfxApi::OpenGl
    }
}

fn config() -> Conf {
    Conf {
        window_title: if cfg!(target_os = "macos") {
            concat!("潮生岛  |  Tide Isle ", env!("CARGO_PKG_VERSION"), "  ·  macOS V1.3")
        } else {
            concat!("潮生岛  |  Tide Isle ", env!("CARGO_PKG_VERSION"))
        }.into(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        #[cfg(target_os = "macos")]
        high_dpi: true,
        #[cfg(target_os = "macos")]
        platform: miniquad::conf::Platform {
            apple_gfx_api: mac_renderer(),
            ..Default::default()
        },
        #[cfg(target_os = "macos")]
        icon: None,
        #[cfg(not(target_os = "macos"))]
        icon: Some(miniquad::conf::Icon {
            small: *include_bytes!(concat!(env!("OUT_DIR"), "/icon-16.rgba")),
            medium: *include_bytes!(concat!(env!("OUT_DIR"), "/icon-32.rgba")),
            big: *include_bytes!(concat!(env!("OUT_DIR"), "/icon-64.rgba")),
        }),
        fullscreen: cfg!(target_os = "android"),
        ..Default::default()
    }
}
fn display(s: save::Settings, old: save::Settings) {
    if cfg!(target_os = "android") {
        return;
    }
    if old.fullscreen != s.fullscreen {
        set_fullscreen(s.fullscreen)
    }
    if !s.fullscreen && (s.size != old.size || old.fullscreen) {
        let (w, h) = input::SIZES[s.size];
        request_new_screen_size(w as f32, h as f32)
    }
}
fn persist(g: &mut Game, dir: &std::path::Path, notify: bool) -> bool {
    if g.data.id == 0 {
        return true;
    }
    let ok = save::store(dir, &g.data).is_ok();
    if !ok {
        g.say(
            if g.data.en {
                "Save failed; please check storage"
            } else {
                "保存失败，请检查存档目录"
            },
            Cue::Fail,
        )
    } else if notify {
        g.say(if g.data.en { "Saved" } else { "已保存" }, Cue::Save)
    }
    ok
}
// 预览快照只写到工作目录；演示材料不进入任何真实存档。
fn demo(frame: u32, g: &mut Game, page: &mut Option<Page>, big: &mut bool) {
    match frame {
        14 => {
            for id in (0..30).chain([
                30, 31, 32, 33, 35, 37, 38, 52, 60, 59, 53, 56, 40, 45, 50, 51,
            ]) {
                items::add(
                    &mut g.data.bag,
                    id,
                    if items::tier(id) > 0 || gear::unique(id) {
                        1
                    } else {
                        12
                    },
                );
            }
            for (i, id) in [44, 45, 46, 47, 27, 28, 29].into_iter().enumerate() {
                g.data.gear[i] = items::Stack {
                    id,
                    n: 1,
                    ..Default::default()
                }
            }
            g.mode = Some(Mode::Bag)
        }
        17 => {
            g.data.world.built.push(craft::Site {
                p: vec2(0., -30.),
                id: 8,
                since: 0.,
                vertical: false,
                chest: vec![items::Stack::default(); 100],
            });
            items::add(&mut g.data.world.built[0].chest, 0, 214);
            g.mode = Some(Mode::Chest(0))
        }
        20 => {
            g.mode = None;
            *big = true
        }
        23 => {
            *big = false;
            *page = Some(Page::Settings)
        }
        26 => {
            *page = None;
            g.mode = Some(Mode::Bench)
        }
        29 => {
            g.mode = None;
            g.data.time = 187.;
            g.data.world.fires.push(vec2(50., 11.))
        }
        32 => {
            g.data.player = g.data.world.isles.last().unwrap().p;
            g.data.time = 42.
        }
        _ => (),
    }
}
#[macroquad::main(config)]
async fn main() {
    if std::env::args().any(|a| a == "--review-preview") {
        review_preview::run().await;
        return;
    }
    if std::env::args().any(|a| a == "--industry-preview") {
        industry_preview::run().await;
        return;
    }
    let seasons = std::env::args().any(|a| a == "--season-preview");
    let trade = std::env::args().any(|a| a == "--market-preview");
    let rules_demo = std::env::args().any(|a| a == "--rules-preview");
    let menu_benchmark = cfg!(target_os = "macos")
        && std::env::args().any(|a| a == "--mac-menu-benchmark");
    let title_demo = menu_benchmark || std::env::args().any(|a| a == "--title-preview");
    let gear_demo = std::env::args().any(|a| a == "--gear-preview");
    let pose_demo = std::env::args().any(|a| a == "--pose-preview");
    let view_demo = std::env::args().any(|a| a == "--view-preview");
    let battle_demo = std::env::args().any(|a| a == "--battle-preview");
    let cooking_demo = std::env::args().any(|a| a == "--cooking-preview");
    let ocean_demo = std::env::args().any(|a| a == "--ocean-preview");
    let festival = std::env::args().any(|a| a == "--festival-preview");
    // 使用同一组预览场景对照两个渲染器，跳过 PNG 编码，不接触玩家存档。
    let benchmark = cfg!(target_os = "macos") && std::env::args().any(|a| a == "--mac-benchmark");
    let preview = benchmark || festival
        || ocean_demo
        || cooking_demo
        || battle_demo
        || gear_demo
        || pose_demo
        || view_demo
        || title_demo
        || rules_demo
        || trade
        || seasons
        || std::env::args().any(|a| a == "--preview");
    #[cfg(target_os = "macos")]
    if preview {
        eprintln!("GPU backend = {:?}", miniquad::window::apple_gfx_api());
    }
    let dir = save::folder();
    // 预览不能触碰玩家数据。迁移失败时不创建空角色册，以免覆盖旧身份。
    let storage_error = !preview && save::prepare(&dir).is_err();
    use profiles::{After, Page as FrontPage};
    let mut entries = if preview { vec![] } else { save::list(&dir) };
    let mut front = if storage_error {
        let mut f = profiles::Front::default();
        f.failed = true;
        f
    } else if preview {
        profiles::Front::demo()
    } else {
        profiles::Front::open(&dir, &entries)
    };
    let mut g = Game::default();
    let mut menu = true;
    let mut home = !preview || title_demo;
    let mut title = title::Title::default();
    let mut preferences = if preview || storage_error {
        title::Preferences::default()
    } else {
        title::Preferences::open(&dir, &entries)
    };
    preferences.apply(&mut g.data);
    display(g.data.settings, Default::default());
    let mut l = lobby::Lobby::new();
    let mut elapsed = 0.;
    let mut heard_break = None;
    let art = render::Art::new();
    let audio = sound::Audio::new().await;
    let mut score = music::Player::new().await;
    let mut sea = terrain::Sea::bake(&g.data.world);
    // 原生分辨率直接绘制；窗口变化时同步更新相机与点击映射。
    prevent_quit();
    let mut celebration = trophy::Celebration::default();
    let mut frame = if festival {
        420
    } else if ocean_demo {
        390
    } else if cooking_demo {
        360
    } else if battle_demo {
        339
    } else if gear_demo {
        300
    } else if pose_demo {
        306
    } else if view_demo {
        309
    } else if title_demo {
        288
    } else if rules_demo {
        258
    } else if trade {
        231
    } else if seasons {
        213u32
    } else {
        0
    };
    let mut inv = Inventory::default();
    let mut atlas = maps::Maps::default();
    let mut panels = panels::Panels::default();
    let mut big = false;
    let mut page = None;
    let mut overlay: Option<menus::Overlay> = None;
    let mut adding = false;
    let mut hub = pause::Pause::default();
    let mut sealed = false;
    let mut network = lan::Lan::default();
    let mut chat = chat::Chat::default();
    let mut pad = gamepad::Pad::default();
    #[cfg(target_os = "android")]
    let mut phone = mobile::Input::new();
    let mut seen = 0;
    let mut timings = Vec::new();
    let mut menu_frames = 0;
    rand::srand(macroquad::miniquad::date::now().to_bits());
    loop {
        if menu_benchmark {
            if menu_frames >= 12 {
                timings.push(get_frame_time() * 1000.);
            }
            menu_frames += 1;
        } else if benchmark && frame > 12 {
            timings.push(get_frame_time() * 1000.);
        }
        let dt = get_frame_time().min(0.05);
        let world_view = input::View::new().world(g.data.settings.view_range);
        let view = if preview {
            input::View::new()
        } else {
            world_view.interface(g.data.settings.ui_scale)
        };
        let playing = !preview
            && front.page == FrontPage::Closed
            && !home
            && !menu
            && !network.open
            && !big
            && !g.data.spirit
            && hub.screen == pause::Screen::Closed
            && page.is_none()
            && overlay.is_none()
            && g.mode.is_none()
            && !rest::active(&g.data);
        // 单人游戏切到后台时暂停，避免角色在无人操作时持续消耗饱食和水分。
        #[cfg(target_os = "macos")]
        if playing && !network.active() && window_lost_focus() {
            g.stop();
            hub.screen = pause::Screen::Menu;
            hub.copied = false;
        }
        #[cfg(target_os = "macos")]
        miniquad::native::macos::set_idle(
            menu_benchmark || (!preview && !network.active()
                && (home || menu || hub.screen == pause::Screen::Menu)),
        );
        // 每帧消费手势，避免打开海图时重放先前在菜单里的捏合。
        #[cfg(target_os = "macos")]
        let pinch = macroquad::miniquad::native::macos::take_magnification();
        let typing = chat.open();
        if !preview && let Some(text) = chat.input(playing, &g.data.settings.keys) {
            network.say(&mut g, text);
        }
        let mut c = if preview || typing || chat.open() {
            input::Controls::default()
        } else {
            view.read(&g.data.settings.keys)
        };
        #[cfg(target_os = "android")]
        macro_rules! current_screen {
            () => {{
                use touch::Screen::*;
                if home
                    || menu
                    || network.open
                    || front.page != FrontPage::Closed
                    || overlay.is_some()
                    || page.is_some()
                    || hub.screen != pause::Screen::Closed
                    || g.data.spirit
                    || rest::active(&g.data)
                    || chat.open()
                {
                    Menu
                } else if big {
                    Map
                } else if let Some(m) = g.mode {
                    Bag(m)
                } else {
                    Play {
                        fishing: g.line.active(),
                    }
                }
            }};
        }
        #[cfg(target_os = "android")]
        {
            phone.pad.prepare_hand(g.hand());
            phone.read(&mut c, current_screen!(), &view);
            // 虚拟攻击键给出的是世界方向，先映射回 UI，避免中心与脚底的高度差造成偏转。
            if (c.normal || c.heavy) && !c.pressed && !c.right && !c.middle_pressed {
                c.pointer = world_view.convert(c.pointer, &view);
            }
            if playing && let Some(text) = chat.touch(&mut c, typing) {
                network.say(&mut g, text);
            }
        }
        pad.update(&mut c, playing, !preview && !typing && !chat.open(), dt);
        c.snap = g.data.settings.snap;
        // 访客使用自己的跟随偏好，不用房主的设置覆盖。
        c.no_follow = !g.data.settings.follow;
        let mut quit = is_quit_requested();
        let mut event = Event::None;
        let mut create = None;
        let mut setup = false;
        let old = g.data.settings;
        let old_id = g.data.id;
        let badges_before = g.data.achievements;
        let visiting = network.visiting();
        let mut reset_session = false;
        let mut host_started = None;
        let mut outgoing = None;
        let mut host_played = false;
        network.begin(&mut g);
        let guests_before = network.guests();

        if preview {
            match frame {
                420..=431 => {
                    menu = false;
                    if frame == 420 {
                        g.data.name = "云帆".into();
                        let island = g
                            .data
                            .world
                            .isles
                            .iter()
                            .find(|s| ocean_zone::zone(s.biome) == 3)
                            .unwrap();
                        g.data.player = island.p + vec2(0., island.r * 0.82);
                        g.data.time = 2495.;
                        g.trophy = Some((
                            2495.,
                            fishing::Trophy {
                                id: 162,
                                mm: 2076,
                                best: true,
                                p: g.data.player + Vec2::Y * 180.,
                            },
                        ));
                    }
                    if matches!(frame, 423 | 426 | 429) {
                        use dungeon::Theme::*;
                        g.trophy = None;
                        wild::raid_preview(
                            &mut g.data,
                            [Hive, Necropolis, Palace][((frame - 423) / 3) as usize],
                        );
                    }
                }
                390..=419 => {
                    menu = false;
                    ocean_preview::scene(&mut g, &mut inv, frame);
                    big = (405..408).contains(&frame) || matches!(frame, 418 | 419);
                    if matches!(frame, 418 | 419) {
                        ocean_preview::chart(&mut atlas, &mut g.data, frame);
                    }
                    if frame == 392 {
                        g.data.bag[56] = items::Stack {
                            id: 52,
                            n: 1,
                            ..Default::default()
                        };
                        chat.system("浆果已收获，可在空地重新种植。");
                        chat.player("云帆", "去东岸看看？");
                        chat.player("海月", "好，我带上木筏。Let's go!");
                        chat.preview("在码头等你");
                    }
                    if frame == 393 {
                        chat = Default::default();
                    }
                    if frame == 405 {
                        g.data.explored.reveal(g.data.player);
                        atlas.open(&g.data);
                        g.data.marks.push(vec2(100., -80.));
                    }
                    if frame == 407 {
                        atlas.update(
                            &mut g.data,
                            &input::Controls {
                                middle_pressed: true,
                                middle_down: true,
                                pointer: vec2(620., 350.),
                                ..Default::default()
                            },
                            true,
                        );
                        atlas.update(
                            &mut g.data,
                            &input::Controls {
                                middle_down: true,
                                pointer: vec2(486., 417.),
                                ..Default::default()
                            },
                            true,
                        );
                    }
                    page = match frame {
                        408..=413 => {
                            panels.book.tab = if frame < 411 { 13 } else { 14 };
                            Some(Page::Help)
                        }
                        417 => Some(Page::Saves),
                        _ => None,
                    };
                    if frame == 417 {
                        entries.push(save::Entry {
                            rules: Default::default(),
                            seed: 73,
                            spirit: false,
                            id: 1,
                            name: "云帆".into(),
                            character: 0,
                            time: 1500.,
                        });
                    }
                }
                360..=382 => {
                    menu = false;
                    kitchen_preview::scene(&mut g, frame);
                }
                339 | 342 | 345 | 348 => {
                    menu = false;
                    let d = &mut g.data;
                    d.name = "青禾".into();
                    d.time = 42.;
                    d.wild = Default::default();
                    d.heavy_until = 0.;
                    d.selected = 0;
                    let (id, mods, age) = match frame {
                        339 => (234, [45, 55, 0], 0.105),
                        342 => (236, [40, 50, 0], 0.145),
                        345 => (239, [40, 75, 0], 0.10),
                        _ => (241, [35, 45, 0], 0.07),
                    };
                    d.bag[56] = items::Stack {
                        id,
                        n: 1,
                        reforges: 0,
                        roll: gear::Roll { grade: 4, mods },
                    };
                    wild::preview(d);
                    let aim = d.player + vec2(300., -128.);
                    wild::strike(d, aim, Some(true));
                    d.time += age;
                }
                351 => {
                    g.mode = Some(Mode::Bag);
                    g.data.rules = rules::Mode::Creative;
                    inv.preview_search("弓");
                }
                354 => {
                    g.mode = None;
                    page = Some(Page::Help);
                    panels.book.preview_search("填海");
                }
                300 => {
                    menu = false;
                    g.data.name = "青禾".into();
                    g.mode = Some(Mode::Bag);
                    let item = items::Stack {
                        id: 241,
                        n: 1,
                        reforges: 0,
                        roll: gear::Roll {
                            grade: 4,
                            mods: [5, 35, 40],
                        },
                    };
                    g.data.bag[2] = item;
                    g.data.bag[56] = item;
                }
                303 => g.mode = None,
                309 => {
                    menu = false;
                    g.data.name = "青禾".into();
                    request_new_screen_size(1024., 768.);
                }
                315 => request_new_screen_size(1280., 800.),
                321 => request_new_screen_size(1680., 720.),
                327 => request_new_screen_size(1920., 1080.),
                333 => {
                    page = Some(Page::Settings);
                    g.data.settings.snap = true;
                }
                336 => {
                    page = None;
                    let d = &mut g.data;
                    d.rules = rules::Mode::Creative;
                    d.player = vec2(460., 20.);
                    d.time = 240.;
                    for (i, id) in [11, 286, 287].into_iter().enumerate() {
                        for y in -1..=1 {
                            d.world.construct(
                                id,
                                vec2(500. + 80. * i as f32, 20. + 80. * y as f32),
                                0.,
                                true,
                            );
                        }
                    }
                    for (i, id) in [4, 13, 14, 15].into_iter().enumerate() {
                        d.world.construct(
                            id,
                            vec2(480. + 40. * (i % 2) as f32, -80. + 40. * (i / 2) as f32),
                            0.,
                            true,
                        );
                    }
                    for (i, id) in [74, 56, 71, 72, 73, 63, 286, 287].into_iter().enumerate() {
                        d.bag[56 + i] = items::Stack {
                            id,
                            n: 1,
                            ..Default::default()
                        };
                    }
                    g.dirty = true;
                }
                291 => entries.push(save::Entry {
                    rules: Default::default(),
                    seed: 73,
                    spirit: false,
                    id: 1,
                    name: "青禾".into(),
                    character: 2,
                    time: 0.,
                }),
                294 => g.data.en = true,
                297 => {
                    // 与鼠标点击走同一条新建流程；预览使用内存条目，不读写玩家目录。
                    g.data.en = false;
                    c.pointer = vec2(208., 319.);
                    c.pressed = true;
                    assert_eq!(title.update(&c, true), Some(title::Choice::New));
                    event = Event::New;
                }
                0 => l.character = 2,
                5 => {
                    l.name = "青禾".into();
                    l.naming()
                }
                9 => {
                    menu = false;
                    g.data.character = 2;
                    g.data.name = l.name.clone()
                }
                35 => {
                    page = Some(Page::Saves);
                    g.data.id = 1;
                    entries = ["青禾", "阿澈", "小满"]
                        .into_iter()
                        .enumerate()
                        .map(|(i, s)| save::Entry {
                            rules: rules::ALL[i],
                            seed: 12345 + i as u64,
                            spirit: i == 2,
                            id: i as u64 + 1,
                            character: [2, 1, 3][i],
                            name: s.into(),
                            time: [42., 340., 890.][i],
                        })
                        .collect();
                }
                38 => {
                    page = None;
                    overlay = Some(menus::Overlay::Keys(None));
                }
                41 => {
                    overlay = Some(menus::Overlay::Guide(Default::default()));
                }
                44 => {
                    g.data.add_hero("云帆".into(), 1);
                    overlay = None;
                    front.show(FrontPage::Switch);
                }
                47 => {
                    front.show(FrontPage::Closed);
                    overlay = None;
                    g.data.world.fires = vec![g.data.player + vec2(80., 0.)];
                    g.mode = Some(Mode::Kitchen(0));
                }
                50 => {
                    g.mode = None;
                    g.data.player = world::SPAWN;
                    g.data.time = 0.;
                    g.data.world.built.clear();
                    wild::tick(&mut g.data, 0.);
                    for i in 0..4 {
                        g.data.world.built.push(craft::Site {
                            p: vec2(i as f32 * 122. - 180., 166.),
                            id: 13 + i,
                            since: -130.,
                            vertical: false,
                            chest: vec![],
                        });
                    }
                }
                53 => {
                    g.data.player = vec2(-65., -50.);
                    g.data.bag[56] = items::Stack {
                        id: 33,
                        n: 1,
                        ..Default::default()
                    };
                    let _ = g.line.cast(&g.data, vec2(-166., -62.), 33, true);
                    g.line.update(&mut g.data, &c, 5.);
                }
                56 => {
                    g.stop();
                    g.data.bag.fill(Default::default());
                    for id in (222..=267).chain(268..=273) {
                        items::add(&mut g.data.bag, id, 1);
                    }
                    g.mode = Some(Mode::Furnace(0));
                    inv.preview_forge(&g.data);
                }
                59 => {
                    g.mode = None;
                    g.data.world.built.clear();
                    g.data.player = world::SPAWN;
                    g.data.time = 160.;
                    g.data.world.fires.clear();
                    for x in -3..=3 {
                        for y in -1..=2 {
                            g.data
                                .world
                                .place(250, vec2(x as f32 * 40., y as f32 * 40.), 0.);
                        }
                    }
                    for (x, y, id) in [
                        (-3, 0, 265),
                        (3, 0, 272),
                        (-2, 2, 259),
                        (-1, 2, 259),
                        (0, 2, 262),
                        (1, 2, 259),
                        (2, 2, 259),
                        (-1, -1, 267),
                    ] {
                        g.data
                            .world
                            .place(id, vec2(x as f32 * 40., y as f32 * 40.), 0.);
                    }
                }
                62 => {
                    g.data.player = g.data.world.isles[16].p;
                    g.data.time = 55.;
                    wild::preview(&mut g.data);
                }
                65 => {
                    g.data.player = world::SPAWN;
                    g.data.time = 120.;
                    g.data.world.built.clear();
                    shore::tick(&mut g.data);
                }
                68 => {
                    page = Some(Page::Help);
                    panels.book.tab = 1;
                }
                71 => {
                    panels.book.tab = 7;
                }
                74 => {
                    page = None;
                    front.online_here(&g.data);
                }
                77 => {
                    front.show(FrontPage::Closed);
                    inv = Inventory::default();
                    inv.sheet = true;
                    g.mode = Some(Mode::Bag);
                    g.data.bag[56] = g.data.bag[0];
                    g.data.selected = 0;
                    g.data.record = progress::Record {
                        xp: 680,
                        kills: 23,
                        elites: 4,
                        bosses: [1, 0, 1],
                    };
                    c.pointer = vec2(350., 164.);
                }
                78 | 79 => c.pointer = vec2(350., 164.),
                80 | 83 | 86 | 89 => {
                    g.mode = None;
                    g.data.time = 18.;
                    g.data.wild = Default::default();
                    let b = biome::TYPES[((frame - 80) / 3) as usize];
                    g.data.player = g
                        .data
                        .world
                        .isles
                        .iter()
                        .filter(|i| i.biome == b)
                        .max_by_key(|i| i.r as i32)
                        .unwrap()
                        .p;
                    wild::tick(&mut g.data, 0.01);
                }
                92 => {
                    g.data.player = world::SPAWN;
                    big = true;
                }
                258..=287 => {
                    menu = false;
                    page = None;
                    hub.screen = pause::Screen::Closed;
                    g.data.name = "小满".into();
                    g.data.seed = Some(2380007);
                    g.data.spirit = false;
                    g.mode = None;
                    front.show(FrontPage::Closed);
                    match frame {
                        258..=260 => hub.screen = pause::Screen::Menu,
                        261..=263 => hub.screen = pause::Screen::Leave,
                        264..=266 => {
                            hub.setup(false);
                            hub.seed = "2380007".into();
                            hub.mode = rules::Mode::Hardcore;
                        }
                        267..=272 => {
                            entries = rules::ALL
                                .iter()
                                .enumerate()
                                .map(|(i, &rules)| save::Entry {
                                    id: i as u64 + 1,
                                    rules,
                                    seed: 2380007 + i as u64,
                                    name: ["潮声", "松林", "雪线", "新港"][i].into(),
                                    character: i,
                                    time: 1050. + i as f32 * 104.,
                                    spirit: i == 2,
                                })
                                .collect();
                            page = Some(Page::Saves);
                            panels.selected = Some(2);
                            if frame == 270 {
                                panels.update(
                                    Page::Saves,
                                    &mut g.data,
                                    &entries,
                                    &input::Controls {
                                        pointer: vec2(706., 623.),
                                        pressed: true,
                                        ..Default::default()
                                    },
                                );
                            }
                        }
                        273..=275 => {
                            g.data.rules = rules::Mode::Hardcore;
                            g.data.spirit = true;
                        }
                        276..=278 => {
                            g.data.rules = rules::Mode::Creative;
                            g.mode = Some(Mode::Bag);
                        }
                        279..=281 => {
                            page = Some(Page::Settings);
                        }
                        282..=284 => front.online_here(&g.data),
                        _ => {
                            big = true;
                        }
                    }
                }
                243..=257 => {
                    menu = false;
                    page = None;
                    g.mode = None;
                    if frame >= 255 {
                        front.online_here(&g.data);
                    }
                    let d = &mut g.data;
                    d.player = world::SPAWN;
                    d.time = if (246..249).contains(&frame) {
                        165.
                    } else {
                        35.
                    };
                    wild::preview_fauna(d);
                    if (249..252).contains(&frame) {
                        d.player = vec2(354., 47.);
                        d.bag[56 + d.selected] = items::Stack {
                            id: 284,
                            n: 1,
                            ..Default::default()
                        };
                        g.line
                            .cast(d, d.player + vec2(343., 80.), 284, false)
                            .unwrap();
                        g.line.update(d, &c, 0.26);
                    } else {
                        g.line = Default::default();
                    }
                    if (252..255).contains(&frame) {
                        d.bag[56 + d.selected] = Default::default();
                        village::preview(&mut g, 252);
                    }
                }
                231..=242 => {
                    menu = false;
                    big = false;
                    page = None;
                    village::preview(&mut g, frame);
                    if frame >= 240 {
                        page = Some(Page::Help);
                        panels.book.tab = 12;
                    }
                }
                213..=230 => {
                    menu = false;
                    big = false;
                    page = None;
                    season_preview::scene(&mut g, frame);
                }
                212 => {
                    big = false;
                    page = None;
                    let d = &mut g.data;
                    for (i, action) in [
                        moves::Action::Quake,
                        moves::Action::Venom,
                        moves::Action::Rend,
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let at = d.player + vec2((i as f32 - 1.) * 170., 100.);
                        d.wild.hits.push(combat::Hit {
                            from: at - Vec2::X * 65.,
                            at,
                            t: d.time - 0.09,
                            style: action.hit_style(),
                            damage: -15.,
                            elements: [0; 3],
                            arc: false,
                            interrupt: false,
                        });
                    }
                }
                95 | 98 | 101 | 104 => {
                    big = false;
                    let d = &mut g.data;
                    d.world = world::World::seeded(73);
                    d.wild = Default::default();
                    d.time = 22.;
                    let b = biome::TYPES[((frame - 95) / 3) as usize];
                    let w = &d.world;
                    let gate = w
                        .isles
                        .iter()
                        .filter(|v| v.biome == b)
                        .find_map(|v| ruins::enter(w, v.p, v.p))
                        .unwrap();
                    let r = ruins::at(w, gate).unwrap();
                    d.player = r.offset
                        + r.plan.guards.iter().find(|g| g.rank == 2).unwrap().p
                        + vec2(103., 38.);
                    wild::tick(d, 0.01);
                    d.time += 1.;
                    wild::tick(d, 0.01);
                    d.time += 0.28;
                }
                107 => {
                    // 走真实装备与命中流程，避免预览特效与实战脱节。
                    let d = &mut g.data;
                    d.selected = 0;
                    d.bag[56] = items::Stack {
                        id: 222,
                        n: 1,
                        reforges: 0,
                        roll: gear::Roll {
                            grade: 4,
                            mods: [35, 40, 45],
                        },
                    };
                    let aim = d.player - vec2(103., 38. + 40.);
                    wild::attack(d, aim);
                    assert!(
                        d.wild
                            .hits
                            .iter()
                            .any(|h| h.interrupt && h.elements == [5; 3])
                    );
                    d.time += 0.11;
                }
                110 => {
                    page = Some(Page::Help);
                    panels.book.tab = 8;
                }
                113 => {
                    panels.book.tab = 9;
                }
                116 => {
                    page = None;
                    let d = &mut g.data;
                    let r = ruins::at(&d.world, d.player).unwrap();
                    d.player = r.spring() + vec2(90., 0.);
                    d.stats.hp = 52.;
                    d.stats.thirst = 24.;
                    d.wild = Default::default();
                }
                119 => {
                    big = true;
                }
                122 => {
                    big = false;
                    let d = &mut g.data;
                    let r = ruins::at(&d.world, d.player).unwrap();
                    let id = ruins::region(d.player).unwrap();
                    while !r.vein(&d.world) {
                        ruins::renew(d, id);
                    }
                    let r = ruins::at(&d.world, d.player).unwrap();
                    d.player = r.vault() + vec2(90., 0.);
                }
                125 => {
                    let d = &mut g.data;
                    let r = ruins::at(&d.world, d.player).unwrap();
                    r.unlock(d, r.vault()).unwrap();
                    let bag = d.bag.clone();
                    d.bag.fill(Default::default());
                    while loot::pickup(d).is_some() {}
                    d.bag = bag;
                    big = true;
                    d.player = r.spring();
                }
                126 => {
                    big = false;
                    let d = &mut g.data;
                    let r = ruins::at(&d.world, d.player).unwrap();
                    d.player = r.vault() + vec2(90., 0.);
                }
                127 => {
                    for i in 0..3 {
                        g.data.bag[61 + i] = items::Stack {
                            id: 27 + i,
                            n: 1,
                            ..Default::default()
                        };
                    }
                }
                128 | 131 | 134 | 137 | 140 => {
                    let ids = match frame {
                        128 => [102, 103, 112, 115, 118, 119, 124, 125],
                        131 => [126, 132, 137, 138, 140, 144, 145, 149],
                        134 => [150, 152, 155, 158, 168, 170, 171, 173],
                        137 => [180, 181, 186, 190, 194, 195, 196, 197],
                        _ => [198, 200, 206, 213, 214, 216, 218, 221],
                    };
                    for (i, id) in ids.into_iter().enumerate() {
                        g.data.bag[56 + i] = items::Stack {
                            id,
                            n: 1,
                            ..Default::default()
                        };
                    }
                }
                143 => {
                    let d = &mut g.data;
                    let r = ruins::at(&d.world, d.player).unwrap();
                    r.unlock(d, r.vault()).unwrap();
                    d.player = r.spring() + vec2(90., 0.);
                    r.drink(d, r.spring()).unwrap();
                    assert_eq!(r.used_facilities(d), (true, true));
                    d.en = true;
                    page = Some(Page::Help);
                    panels.book.tab = 9;
                }
                146 => {
                    page = None;
                    g.data.en = false;
                    g.data.bag.fill(Default::default());
                    for (row, first) in render::ARMOR_ROWS.into_iter().enumerate() {
                        for slot in 0..4 {
                            let item = items::Stack {
                                id: first + slot,
                                n: 1,
                                ..Default::default()
                            };
                            g.data.bag[row * 8 + slot] = item;
                            if row == 5 {
                                g.data.gear[slot] = item;
                            }
                            if row >= 4 {
                                g.data.bag[56 + (row - 4) * 4 + slot] = item;
                            }
                        }
                    }
                    g.mode = Some(Mode::Bag);
                }
                149 => {
                    for (row, first) in render::RELIC_ROWS.into_iter().enumerate() {
                        for slot in 0..4 {
                            let item = items::Stack {
                                id: first + slot,
                                n: 1,
                                ..Default::default()
                            };
                            g.data.bag[row * 8 + 4 + slot] = item;
                            if row >= 3 {
                                g.data.bag[56 + (row - 3) * 4 + slot] = item;
                            }
                        }
                    }
                }
                152 => {
                    for (i, s) in g.data.bag.iter_mut().enumerate().filter(|(_, s)| s.n > 0) {
                        let (grade, mods) = [
                            (0, [0; 3]),
                            (1, [35, 0, 0]),
                            (1, [38, 0, 0]),
                            (2, [42, 0, 0]),
                            (2, [32, 38, 0]),
                            (3, [40, 41, 0]),
                            (3, [44, 35, 0]),
                            (4, [45, 40, 35]),
                        ][(i + i / 8) % 8];
                        s.roll = gear::Roll { grade, mods };
                    }
                }
                155 => {
                    g.mode = None;
                    let d = &mut g.data;
                    d.loot.clear();
                    for (i, x, y) in [
                        (7, 58., 0.),
                        (6, 80., 0.),
                        (5, -98., 45.),
                        (4, -174., 65.),
                        (1, 170., 65.),
                    ] {
                        d.loot
                            .push(loot::Drop::new(d.player + vec2(x, y), d.bag[i], d.time));
                    }
                    d.loot[0].expires = d.time + 24.;
                }
                158 => {
                    page = Some(Page::Help);
                    panels.book.tab = 10;
                }
                161 => {
                    g.data.en = true;
                    g.data.bag.fill(g.data.gear[0]);
                }
                164 => {
                    panels.book.tab = 11;
                    // 航向和词条寻宝只列已探索的岛。演示角色需要先有目的地。
                    for isle in &g.data.world.isles {
                        if dungeon::site(&g.data.world.isles, isle) {
                            g.data.explored.reveal(isle.p);
                        }
                    }
                    g.data.bag.fill(Default::default());
                }
                167 => {
                    let d = &mut g.data;
                    d.en = false;
                    d.player = vec2(12., 36.);
                    for (i, id) in [26, 35, 19, travel::GEM].into_iter().enumerate() {
                        d.bag[i] = items::Stack {
                            id,
                            n: 1,
                            ..Default::default()
                        };
                    }
                }
                170 => {
                    event = panels.update(
                        Page::Help,
                        &mut g.data,
                        &entries,
                        &input::Controls {
                            pressed: true,
                            pointer: vec2(910., 437.),
                            ..Default::default()
                        },
                    );
                    assert_eq!(event, Event::Route(true));
                }
                173 => {
                    big = false;
                    g.data.settings.show_map = true;
                }
                176 | 179 => {
                    big = true;
                    g.data.en = frame == 179;
                    for pointer in [
                        vec2(1100., 138.),
                        if g.data.en {
                            vec2(1100., 323.)
                        } else {
                            vec2(966., 521.)
                        },
                    ] {
                        atlas.update(
                            &mut g.data,
                            &input::Controls {
                                pressed: true,
                                pointer,
                                ..Default::default()
                            },
                            true,
                        );
                    }
                }
                182 => {
                    big = false;
                    g.mode = Some(Mode::Bag);
                    g.data.en = false;
                    for (i, id) in (10..=24).enumerate() {
                        g.data.bag[i] = items::Stack {
                            id,
                            n: 3,
                            ..Default::default()
                        };
                    }
                }
                185 => {
                    g.data.bag.fill(Default::default());
                    for (row, ids) in [
                        [30, 31, 32, 33],
                        [34, 35, 36, 64],
                        [37, 38, 39, 65],
                        [0, 0, 0, 66],
                    ]
                    .iter()
                    .enumerate()
                    {
                        for (col, &id) in ids.iter().enumerate() {
                            if id != 0 {
                                g.data.bag[row * 8 + col] = items::Stack {
                                    id,
                                    n: 1,
                                    ..Default::default()
                                };
                            }
                        }
                    }
                }
                188 => {
                    // 仅供开发预览：在同一光照下比较八种矿床，不写入正常世界生成。
                    g.mode = None;
                    let d = &mut g.data;
                    d.world.nodes.retain(|n| n.p.distance(d.player) > 300.);
                    for i in 0..8 {
                        let p = d.player
                            + vec2(
                                (i % 4) as f32 * 103. - if i < 4 { 86. } else { 154. },
                                if i < 4 { -90. } else { 99. },
                            );
                        d.world.nodes.push(world::Node {
                            p,
                            kind: 10 + i,
                            cooldown: 0.,
                        });
                    }
                }
                191 => {
                    g.data.selected = 0;
                    g.data.bag[58] = items::Stack {
                        id: 35,
                        n: 1,
                        ..Default::default()
                    };
                }
                194 => {
                    g.data.selected = 2;
                    let at = g.data.player + vec2(-51., 99.);
                    g.work = Some(game::Work {
                        index: g.data.world.nodes.len() - 3,
                        at,
                        tool: 35,
                        progress: 2.15,
                    });
                    g.chip = Some(game::Chip {
                        at,
                        kind: 15,
                        hit: 2,
                        age: 0.12,
                    });
                    g.facing = 1;
                }
                197 => {
                    g.stop();
                    g.chip = None;
                    g.data.selected = 0;
                    let d = &mut g.data;
                    d.world.nodes.retain(|n| n.p.distance(d.player) > 260.);
                    for (dx, cooldown) in [(60., 0.), (137., 9.), (214., 38.)] {
                        d.world.nodes.push(world::Node {
                            p: d.player + vec2(dx, 0.),
                            kind: 2,
                            cooldown,
                        });
                    }
                }
                200 => {
                    let d = &mut g.data;
                    d.world.nodes.retain(|n| n.p.distance(d.player) > 300.);
                    for (dx, cooldown) in [(-134., 183.), (-45., 116.), (49., 42.), (151., 0.)] {
                        d.world.nodes.push(world::Node {
                            p: d.player + vec2(dx, 97.),
                            kind: 1,
                            cooldown,
                        });
                    }
                }
                203..=205 => {
                    big = true;
                    let d = &mut g.data;
                    let w = &d.world;
                    d.player = w
                        .isles
                        .iter()
                        .find_map(|v| ruins::enter(w, v.p, v.p))
                        .unwrap();
                }
                206 => {
                    let d = &mut g.data;
                    let r = ruins::at(&d.world, d.player).unwrap();
                    d.loot.clear();
                    for (i, id) in [280, 238, 246, 275, 27, 233].into_iter().enumerate() {
                        let s = items::Stack {
                            id,
                            n: 1,
                            ..Default::default()
                        };
                        d.loot.push(loot::Drop::new(
                            r.offset + r.plan.guards[i].p,
                            s,
                            d.time - 581. + i as f32 * 100.,
                        ));
                    }
                }
                209 => {
                    let d = &mut g.data;
                    d.bag[56 + d.selected] = items::Stack {
                        id: 233,
                        n: 1,
                        reforges: 0,
                        roll: gear::Roll {
                            grade: 3,
                            mods: [39, 32, 0],
                        },
                    };
                    d.loot[1].item.roll = gear::Roll {
                        grade: 4,
                        mods: [35, 44, 5],
                    };
                }
                _ => demo(frame, &mut g, &mut page, &mut big),
            }
        } else if network.open {
            network.menu(&mut g, &mut inv, &c);
        } else if hub.screen != pause::Screen::Closed && page.is_none() && overlay.is_none() {
            use pause::{Action, Screen};
            match hub.update(&c, g.data.spirit) {
                Action::Stay => (),
                Action::Start(seed) => {
                    let id = save::new_id(&dir);
                    let mut fresh = Game {
                        data: save::Island {
                            id,
                            seed: Some(seed),
                            title: hub.title().to_owned(),
                            rules: hub.mode,
                            challenge: hub.challenge && !hub.mode.peaceful(),
                            creative_origin: hub.mode.creative(),
                            profile: front.current().map_or(0, |h| h.id),
                            character: l.character,
                            name: l.name.clone(),
                            en: l.en,
                            mute: g.data.mute,
                            settings: old,
                            world: world::World::seeded(seed),
                            ..Default::default()
                        },
                        dirty: true,
                        ..Default::default()
                    };
                    if persist(&mut fresh, &dir, false) {
                        g = fresh;
                        home = false;
                        if !preview {
                            front.remember(id);
                        }
                        menu = false;
                        hub = Default::default();
                        g.cue = Some(Cue::Start);
                    } else {
                        hub.error = true;
                    }
                }
                Action::Challenge => {
                    if !network.visiting() && g.data.toggle_challenge() {
                        hub.error = !persist(&mut g, &dir, false);
                        g.cue = Some(if hub.error { Cue::Fail } else { Cue::Tap });
                    }
                }
                Action::CopySeed => {
                    macroquad::miniquad::window::clipboard_set(
                        &g.data.seed.unwrap_or(g.data.id).to_string(),
                    );
                    hub.copied = true;
                }
                Action::Settings => page = Some(Page::Settings),
                Action::Help => page = Some(Page::Help),
                Action::Network => {
                    if !g.data.spirit {
                        if network.active() {
                            network.open = true;
                        } else {
                            front.online_here(&g.data);
                        }
                        hub.error = false;
                        hub.screen = Screen::Closed;
                        while get_char_pressed().is_some() {}
                    }
                }
                Action::Quit => quit = true,
                Action::Return(save_first) => {
                    if network.visiting() {
                        network.leave(&mut g, &mut inv);
                    }
                    if (!save_first && !g.data.spirit) || persist(&mut g, &dir, false) {
                        network.leave(&mut g, &mut inv);
                        entries = save::list(&dir);
                        let en = g.data.en;
                        let mute = g.data.mute;
                        g = Game {
                            data: save::Island {
                                en,
                                mute,
                                settings: old,
                                ..Default::default()
                            },
                            dirty: true,
                            ..Default::default()
                        };
                        inv = Default::default();
                        hub = Default::default();
                        menu = true;
                        home = true;
                        panels = Default::default();
                        page = Some(Page::Saves);
                    } else {
                        hub.error = true;
                    }
                }
            }
        } else if g.data.spirit {
            if c.back || c.pressed && hud::button(2).contains(c.pointer) {
                hub.copied = false;
                hub.screen = pause::Screen::Menu;
            }
        } else if !menu
            && network.pending()
            && page.is_none()
            && overlay.is_none()
            && !big
            && g.mode.is_none()
            && c.pressed
            && lan::tab().contains(c.pointer)
        {
            g.stop();
            network.open = true;
            while get_char_pressed().is_some() {}
        } else if front.page == FrontPage::Network {
            use profiles::Connect;
            match front.network(&entries, &c) {
                Connect::None => (),
                Connect::Back => front.show(FrontPage::Closed),
                // 局内开房直接绑定运行中的 Game，不能从磁盘重载或切换角色。
                Connect::OpenCurrent(pw) => {
                    if let Err(msg) = network.host(&pw, front.net.limit()) {
                        front.net.error = msg;
                    } else if !persist(&mut g, &dir, false) {
                        network.leave(&mut g, &mut inv);
                        front.net.error = "无法保存当前世界 / Could not save this world".into();
                    } else {
                        front.net = Default::default();
                        front.show(FrontPage::Closed);
                        host_started = Some(Cue::Tap);
                    }
                }
                Connect::Host(id, pw) => {
                    if let Some(mut data) = save::load(&dir, id).filter(|d| !d.spirit)
                        && front.current().is_some_and(|h| h.enter(&mut data))
                    {
                        match network.host(&pw, front.net.limit()) {
                            Err(msg) => front.net.error = msg,
                            Ok(()) => {
                                preferences.apply(&mut data);
                                g = Game {
                                    data,
                                    dirty: true,
                                    ..Default::default()
                                };
                                host_started = Some(Cue::Start);
                                home = false;
                                menu = false;
                                reset_session = true;
                                inv = Default::default();
                                front.remember(id);
                                front.net = Default::default();
                                front.show(FrontPage::Closed);
                            }
                        }
                    } else {
                        front.net.error = "无法读取存档 / Cannot load island".into();
                    }
                }
                Connect::Join(addr, pw) => {
                    if let Some(p) = front.current() {
                        // 访客身份只传给握手。即使选了别的角色，也不会改动当前岛的玩家资料。
                        if !home && !persist(&mut g, &dir, false) {
                            front.net.error = "无法保存当前世界 / Could not save this world".into();
                        } else {
                            match network.join(&mut g, &addr, pw, p) {
                                Err(msg) => front.net.error = msg,
                                Ok(()) => {
                                    preferences.apply(&mut g.data);
                                    front.from_title = home;
                                    home = false;
                                    menu = false;
                                    front.remember(0);
                                    front.show(FrontPage::Closed);
                                    front.net = Default::default();
                                }
                            }
                        }
                    }
                }
            }
        } else if front.page != FrontPage::Closed {
            match front.update(&c) {
                profiles::Action::None => (),
                profiles::Action::Close => front.show(FrontPage::Closed),
                profiles::Action::Create => create = Some(After::Profiles(front.page)),
                profiles::Action::Play => {
                    match front.page {
                        FrontPage::Switch => {
                            if front.current().is_some_and(|h| h.enter(&mut g.data)) {
                                reset_session = true;
                                g.stop();
                                g.ttl = 0.;
                                g.drops.clear();
                                inv = Default::default();
                                front.remember(g.data.id);
                                persist(&mut g, &dir, false);
                            }
                        }
                        FrontPage::New => setup = true,
                        _ => front.remember(0),
                    }
                    front.show(FrontPage::Closed);
                }
            }
        } else if let Some(m) = &mut overlay {
            use menus::{Action, Overlay};
            let keys = matches!(m, Overlay::Keys(_) | Overlay::Sizes);
            match m.update(&mut g.data, &c) {
                Action::Stay => (),
                Action::Close => {
                    overlay = None;
                    if keys {
                        page = Some(Page::Settings);
                    }
                }
            }
        } else if let Some(p) = page.filter(|_| !adding) {
            if p == Page::Help {
                panels.book.search_input(&mut c);
            }
            if p == Page::Saves
                && panels.pending.is_none()
                && !preview
                && front.empty()
                && !front.failed
            {
                create = Some(After::Saves);
            } else if p != Page::Saves || panels.pending.is_some() || !front.strip_click(&c) {
                let old_selection = panels.selected;
                event = panels.update(p, &mut g.data, &entries, &c);
                if p == Page::Saves
                    && panels.selected != old_selection
                    && let Some(id) = panels.selected
                {
                    front.select_last(id);
                }
            }
        } else if home {
            use title::Choice::*;
            if let Some(choice) = title.update(&c, !entries.is_empty()) {
                g.cue = Some(Cue::Tap);
                match choice {
                    Resume => {
                        front.select_last(entries[0].id);
                        event = Event::Load(entries[0].id);
                    }
                    Characters => front.show(FrontPage::Manage),
                    Online => {
                        if front.empty() {
                            create = Some(After::Profiles(FrontPage::Network))
                        } else {
                            front.online(&entries)
                        }
                    }
                    New => event = Event::New,
                    Saves => {
                        front.select_last(0);
                        panels = Default::default();
                        page = Some(Page::Saves);
                    }
                    Settings => page = Some(Page::Settings),
                    Guide => page = Some(Page::Help),
                    Quit => quit = true,
                    Statement => overlay = Some(menus::Overlay::Statement),
                }
            }
        } else if menu {
            match l.update(c.pointer, c.pressed) {
                ResultAction::None => (),
                ResultAction::Tap => g.cue = Some(Cue::Tap),
                ResultAction::Continue => {
                    home = g.data.id == 0;
                    menu = home;
                    g.data.en = l.en;
                    if adding
                        && let After::Profiles(p) = front.after
                        && p != FrontPage::Network
                    {
                        front.show(p);
                    }
                    adding = false;
                }
                ResultAction::Start => {
                    if adding {
                        if front.create(&l.name, l.character) {
                            adding = false;
                            home = g.data.id == 0;
                            menu = home;
                            g.data.en = l.en;
                            match front.after {
                                After::Title => (),
                                After::Setup => setup = true,
                                After::Saves => page = Some(Page::Saves),
                                After::Load(id) => event = Event::Load(id),
                                After::Profiles(FrontPage::Network) => front.online(&entries),
                                After::Profiles(p) => front.show(p),
                            }
                        } else {
                            l.rejected(front.failed);
                        }
                    } else {
                        g.data.en = l.en;
                        hub.setup(l.en);
                        while get_char_pressed().is_some() {}
                    }
                }
            }
        } else if big {
            atlas.typing(&mut c);
            #[cfg(target_os = "macos")]
            if !typing && !chat.open() && pinch != 0. {
                atlas.pinch(&g.data, c.pointer, pinch);
            }
            if let Some(p) = atlas.destination(&g.data, &c) {
                let command = input::Controls {
                    teleport: Some(p),
                    ..Default::default()
                };
                if network.visiting() {
                    outgoing = Some(command);
                } else {
                    g.update(&command, dt);
                }
                big = false;
            } else {
                if atlas.update(&mut g.data, &c, true) {
                    big = false;
                }
                if let Some(pin) = atlas.take_pin()
                    && network.visiting()
                {
                    network.pin(pin);
                }
            }
        } else if rest::active(&g.data) {
            // 夜幕期间不让暂停、地图等界面截走时钟。
            if !network.visiting() {
                host_played = true;
                g.update(&input::Controls::default(), dt);
                elapsed += dt;
            }
            inv = Inventory::default();
        } else if let Some(m) = g.mode {
            // 炉火不能因为打开面板而停下；联机时统一由 Room 所在的主机推进。
            if !network.active() && matches!(m, Mode::Kitchen(_) | Mode::Oven(_) | Mode::Furnace(_))
            {
                g.update(&input::Controls::default(), dt);
                elapsed += dt;
                if elapsed >= 15. && g.data.settings.autosave {
                    persist(&mut g, &dir, false);
                    elapsed = 0.;
                }
            } else if !network.active() && g.data.stats.meal_until > g.data.time {
                // 普通背包暂停世界，但不能让食物冷却永远停在三秒。
                g.data.stats.meal_until = (g.data.stats.meal_until - dt).max(g.data.time);
            }
            let meal_before = g.data.stats.meal_until;
            if !network.visiting() {
                inv.bench_at = g.station_at.filter(|_| m == Mode::Bench);
            }
            inv.search_input(&g.data, m, &mut c, network.visiting());
            if network.visiting() {
                outgoing = Some(c);
            } else if !g.station_matches() || g.mode.is_none() || inv.update(&mut g.data, m, &c) {
                g.mode = None;
                inv = Inventory::default();
                g.cue = Some(Cue::Tap)
            } else if g.data.stats.meal_until > meal_before {
                g.cue = Some(Cue::Eat);
            }
        } else {
            let mini =
                g.data.settings.show_map && maps::MINI.contains(c.pointer - viewport::corner());
            if mini {
                atlas.update(&mut g.data, &c, false);
                c.wheel = 0.
            }
            let switch = !network.visiting()
                && hud::rule_button(&g.data).is_some_and(|r| r.contains(c.pointer));
            let btn = (0..3).find(|&i| c.pressed && hud::button(i).contains(c.pointer));
            let cell = (0..8).find(|&i| c.pressed && hud::cell(i).contains(c.pointer));
            if c.journal {
                g.stop();
                overlay = Some(menus::Overlay::Guide(Default::default()));
            } else if c.map || (mini && c.pressed) {
                atlas.open(&g.data);
                big = true;
                g.stop()
            } else if c.help {
                page = Some(Page::Help)
            } else if switch && c.pressed && g.data.switch_rules() {
                g.stop();
                inv = Inventory::default();
                g.say(g.data.rules.switch_notice(g.data.en), Cue::Tap);
                if persist(&mut g, &dir, false) {
                    elapsed = 0.;
                }
            } else if btn == Some(1) {
                g.stop();
                if network.active() {
                    network.open = true
                } else {
                    front.select_last(g.data.id);
                    front.show(FrontPage::Switch)
                }
            } else if btn == Some(2) || (c.back && g.work.is_none() && !g.line.active()) {
                g.stop();
                hub.copied = false;
                hub.screen = pause::Screen::Menu;
            } else {
                if btn == Some(0) {
                    c.pack = true;
                    c.pressed = false
                }
                if cell.is_some() {
                    c.hot = cell;
                    c.pressed = false
                }
                if mini
                    || switch
                    || (0..3).any(|i| hud::button(i).contains(c.pointer))
                    || (0..8).any(|i| hud::cell(i).contains(c.pointer))
                {
                    c.middle_pressed &= (0..8).any(|i| hud::cell(i).contains(c.pointer));
                    c.right = false;
                    c.right_held = false;
                }
                // 菜单、触控层与工具栏使用 UI 坐标。仅把实际世界操作换回原视距。
                let mut play = c;
                play.sample_slot = (0..8).find(|&i| hud::cell(i).contains(c.pointer));
                play.pointer = view.convert(c.pointer, &world_view);
                play.viewport = world_view.size;
                if network.visiting() {
                    outgoing = Some(play);
                } else {
                    host_played = true;
                    g.update(&play, dt);
                    elapsed += dt;
                    if c.save || (elapsed >= 15. && g.data.settings.autosave) {
                        persist(&mut g, &dir, c.save);
                        elapsed = 0.
                    }
                }
            }
            if page.is_some() {
                g.stop();
                g.cue = Some(Cue::Tap)
            }
        }
        if reset_session {
            g.feed = Default::default();
        }
        if let Some(cue) = host_started {
            network.copy_address(&mut g, cue);
        }
        network.step(&mut g, &mut inv, outgoing, dt, host_played);
        // 访客资料由房主保管。断线后立即提交包括离线角色的整个岛，避免丢失两次自动保存之间的交易。
        if !preview
            && guests_before > network.guests()
            && !network.visiting()
            && g.data.id == old_id
            && !g.data.spirit
        {
            persist(&mut g, &dir, false);
            elapsed = 0.;
        }
        if g.data.spirit && !preview {
            event = Event::None;
            g.stop();
            g.mode = None;
            overlay = None;
            page = None;
            big = false;
            network.open = false;
            if !sealed && !network.visiting() {
                sealed = persist(&mut g, &dir, false);
            }
        } else {
            sealed = false;
        }
        if visiting && !network.visiting() {
            if front.from_title {
                front.from_title = false;
                home = true;
                menu = true;
                front.online(&entries);
                front.net.error =
                    "已离开房间，若未加入请检查密码及房主确认 / Disconnected or refused".into();
            }
            hub = Default::default();
            overlay = None;
            page = None;
            big = false;
        }
        if network.visiting() && matches!(event, Event::Save) {
            event = Event::Close;
        }
        if network.active() && !network.visiting() && !host_played {
            elapsed += dt;
            if elapsed >= 15. && g.data.settings.autosave {
                persist(&mut g, &dir, false);
                elapsed = 0.;
            }
        }
        match event {
            Event::OpenFolder(selected) => {
                panels.error = save::open_location(&dir, selected, g.data.en).is_err();
            }
            Event::Import | Event::Export(_) => {
                let export = match event {
                    Event::Export(id) => Some(id),
                    _ => None,
                };
                let result = save::backup::choose(&dir, export, g.data.en);
                if let Some(id) = result.imported() {
                    front.import(id);
                    entries = save::list(&dir);
                }
                panels.transfer(result, &entries);
            }
            Event::Delete(id) => {
                panels.error = save::delete(&dir, id).is_err();
                panels.selected = None;
                entries = save::list(&dir);
            }
            Event::None => (),
            Event::Sizes => {
                page = None;
                overlay = Some(menus::Overlay::Sizes);
            }
            Event::Keys => {
                page = None;
                overlay = Some(menus::Overlay::Keys(None));
            }
            Event::Close => {
                page = None;
                g.cue = Some(Cue::Tap)
            }
            Event::Route(outer) => {
                if !menu && atlas.navigate(&g.data, outer) {
                    hub.screen = pause::Screen::Closed;
                    page = None;
                    big = true;
                    g.cue = Some(Cue::Tap);
                }
            }
            Event::Help => page = Some(Page::Help),
            Event::Apply => g.cue = Some(Cue::Tap),
            Event::Save => {
                persist(&mut g, &dir, true);
                page = None;
                elapsed = 0.
            }
            Event::Load(_) | Event::New => {
                page = None;
                if !preview && front.empty() {
                    create = Some(if let Event::Load(id) = event {
                        After::Load(id)
                    } else {
                        After::Setup
                    });
                } else if !preview && event == Event::New {
                    front.show(FrontPage::New);
                } else if persist(&mut g, &dir, false) {
                    if let Event::Load(id) = event {
                        if let Some(mut data) = save::load(&dir, id)
                            && (preview || front.current().is_some_and(|h| h.enter(&mut data)))
                        {
                            if !preview {
                                front.remember(id);
                            }
                            preferences.apply(&mut data);
                            reset_session = true;
                            home = false;
                            g = Game {
                                data,
                                dirty: true,
                                cue: Some(Cue::Start),
                                ..Default::default()
                            };
                            menu = false;
                            overlay = None;
                            inv = Default::default();
                        } else {
                            page = Some(Page::Saves);
                            panels.error = true;
                            g.say(
                                if g.data.en {
                                    "Cannot load island"
                                } else {
                                    "存档不可用"
                                },
                                Cue::Fail,
                            )
                        }
                    } else {
                        home = false;
                        l = lobby::Lobby::new();
                        l.en = g.data.en;
                        // 首页和存档列表都只有临时世界。直到确认种子才创建并烘焙新岛。
                        l.character = g.data.character;
                        menu = true
                    }
                }
            }
        }
        if let Some(after) = create {
            if front.failed {
                front.show(FrontPage::Manage);
            } else {
                front.after = after;
                front.show(FrontPage::Closed);
                if !matches!(after, After::Profiles(FrontPage::Manage)) {
                    page = None;
                }
                home = false;
                menu = true;
                adding = true;
                l = lobby::Lobby::new();
                l.en = g.data.en;
                while get_char_pressed().is_some() {}
            }
        }
        if setup && let Some(h) = front.current() {
            l.name.clone_from(&h.name);
            l.character = h.character;
            l.en = g.data.en;
            home = true;
            menu = true;
            page = None;
            hub.setup(l.en);
            while get_char_pressed().is_some() {}
        }
        // 加载、切换同岛角色和加入房间都可能替换当前身份，在所有入口之后重置私人界面。
        if reset_session || old_id != g.data.id || visiting != network.visiting() {
            chat = Default::default();
            if reset_session {
                g.trophy = None;
            }
            celebration = Default::default();
            seen = 0;
            atlas = Default::default();
            elapsed = 0.;
        }
        if !menu && !home && !g.data.spirit && !network.visiting() {
            g.data.explored.reveal(g.data.player);
            if !preview {
                achievements::check(&mut g.data);
            }
        }
        if !preview && !home && !menu && old_id == g.data.id && !reset_session {
            achievements::notify(g.data.achievements & !badges_before, g.data.en, &mut chat);
        }
        g.feed.show(&mut seen, &mut chat);
        if g.dirty {
            sea = terrain::Sea::bake(&g.data.world);
            g.dirty = false;
        }
        if !preview && !storage_error && preferences.record(&dir, &g.data).is_err() {
            chat.system(if g.data.en { "Could not save device settings" } else { "设备设置未保存，检查存档目录权限" });
        }
        display(g.data.settings, old);
        if quit {
            if network.visiting() {
                network.leave(&mut g, &mut inv);
            }
            if preview || persist(&mut g, &dir, false) {
                break;
            }
            hub.screen = pause::Screen::Menu;
            hub.error = true;
            overlay = None;
            page = None;
            big = false;
            network.open = false;
        }
        if celebration.start(&g) && !preview {
            score.celebrate(&g.data);
        }
        // 同一条打断事件会连续出现在多份快照里，声音只触发一次。
        if let Some(h) = g.data.wild.hits.iter().rev().find(|h| {
            h.interrupt && h.at.distance(g.data.player) < 620. && g.data.time - h.t < 0.16
        }) {
            let stamp = (g.data.id, h.t.to_bits());
            if heard_break != Some(stamp) {
                heard_break = Some(stamp);
                g.cue = Some(Cue::Break);
            }
        }
        if let Some(cue) = g.cue.take()
            && !g.data.mute
        {
            audio.play(cue)
        }
        if !preview {
            score.update(&g.data, get_frame_time().clamp(0., 1.));
        }
        set_camera(&viewport::camera(viewport::bounds()));
        let t = get_time() as f32;
        let u = ui::Ui {
            font: &art.font,
            icons: &art.icons,

            cursor: if preview && matches!(frame, 418 | 419) {
                atlas.preview_cursor(&g.data, frame)
            } else if view_demo && frame >= 336 {
                g.origin() + vec2(560., 80.)
            } else if gear_demo {
                if frame < 303 {
                    vec2(350., 164.)
                } else {
                    hud::cell(0).center()
                }
            } else if trade {
                vec2(351., 472.)
            } else if preview && frame == 120 {
                vec2(1092., 434.)
            } else if preview && frame >= 209 {
                vec2(163., 220.)
            } else if preview && frame >= 206 {
                vec2(163., 146.)
            } else if preview && (203..=205).contains(&frame) {
                vec2(1080., 435.)
            } else if preview && (200..=202).contains(&frame) {
                vec2(506., 460.)
            } else if preview && (197..=199).contains(&frame) {
                vec2(700., 351.)
            } else if preview && (191..=193).contains(&frame) {
                vec2(589., 457.)
            } else {
                c.pointer
            },
            en: g.data.en,
        };
        let loot_tip = if home {
            title.paint(
                &u,
                t,
                !entries.is_empty(),
                page.is_some()
                    || overlay.is_some()
                    || front.page != FrontPage::Closed
                    || hub.screen != pause::Screen::Closed,
            );
            if storage_error
                && page.is_none()
                && front.page == FrontPage::Closed
                && overlay.is_none()
            {
                u.boxy(Rect::new(396., 605., 839., 66.), ui::INK);
                u.text(u.tr("存档目录不可写或迁移失败，请检查权限和空间后重启。旧档已保留。","Save setup failed. Check permissions and free space, then restart. Old files are intact."),vec2(815.,638.),18,ui::GOLD,805.);
            }
            None
        } else {
            world_view.activate();
            let world_ui = ui::Ui {
                cursor: view.convert(u.cursor, &world_view),
                ..u
            };
            let preview_placement = playing && !typing && c.alt;
            #[cfg(target_os = "android")]
            let preview_placement = preview_placement && (phone.pad.previewing() || pad.aiming());
            let tip = art.paint_with_placement(&g, &sea, menu, t, &world_ui, preview_placement);
            // 右键点击或按住时，在鼠标世界落点显示短促脉冲光环，帮助确认行走/跟随位置。
            if !menu {
                art.pointer_ring(world_ui.cursor, t, c.right, c.right_held);
            }
            network.party(&g, &world_ui, &art.walk);
            horizon::draw(g.data.player, g.origin(), t, &world_ui);
            if !menu {
                atlas.draw_pin_arrow(&g.data, g.origin());
            }
            view.activate();
            // 房客的相册与本地存档分目录，远端岛号相同也不会混入本地导出。
            if trophy::raising(&g) && !menu {
                let photos = if network.visiting() {
                    dir.join("visits")
                } else {
                    dir.clone()
                };
                if celebration.draw(&g, &u, &photos, preview) {
                    chat.system(u.tr(
                        "纪念照保存失败，请检查相册容量及磁盘空间。",
                        "Photo not saved. Check album and disk space.",
                    ));
                }
            }
            tip.map(|(s, r)| {
                let p = world_view.convert(vec2(r.x, r.y), &view);
                let wh = vec2(r.w, r.h) * view.size / world_view.size;
                (s, Rect::new(p.x, p.y, wh.x, wh.y))
            })
        };
        if network.open {
            network.draw(&u, g.data.slot_title());
        } else if front.page == FrontPage::Network {
            front.draw_network(&entries, &u, &art.people)
        } else if front.page != FrontPage::Closed {
            front.draw(&u, &art.people, &g.data)
        } else if let Some(m) = &overlay {
            m.draw(&g.data, &u)
        } else if let Some(p) = page.filter(|_| !adding) {
            panels.draw(p, &g.data, &entries, &u);
            if p == Page::Saves && panels.pending.is_none() {
                front.strip(&u, &art.people);
            }
        } else if hub.screen != pause::Screen::Closed {
            hub.draw(&g.data, &u, network.active());
        } else if g.data.spirit {
            crate::viewport::veil(Color::new(0.14, 0.37, 0.48, 0.28));
            u.boxy(Rect::new(366., 35., 548., 55.), ui::INK);
            u.text(
                u.tr(
                    "灵魂观战 · 这座岛的旅程已结束",
                    "Spirit · This island is now read-only",
                ),
                vec2(640., 62.),
                23,
                ui::MINT,
                508.,
            );
            u.button(hud::button(2), u.tr("菜单", "Menu"), true);
        } else if home {
            // 首页已经绘制，不在上面叠加角色卡片。
        } else if menu {
            l.draw(&art.font, &art.people, c.pointer, t, adding)
        } else if big {
            atlas.draw(&g.data, &u, &art)
        } else if rest::active(&g.data) {
            // 转场时隐藏 HUD。
        } else if let Some(m) = g.mode {
            inv.draw(&g.data, m, &u)
        } else {
            hud::draw_session(
                &g,
                &u,
                view.convert(u.cursor, &world_view),
                network.active(),
                c.alt,
            );
            chat.draw(&u, c.alt && g.placing().is_some(), &g.data.settings.keys);
            network.badge(&u);
            if g.data.settings.show_map {
                viewport::at_corner(|| atlas.mini(&g.data, &u, &art));
            }
            if let Some((s, r)) = loot_tip {
                inventory::tooltip::draw_drop(&g.data, &u, s, r);
            }
        }
        if !home && !menu {
            rest::overlay(&g.data, &u);
        }
        #[cfg(target_os = "android")]
        phone.pad.draw(&u, current_screen!());
        pad.draw();
        if pose_demo {
            render::pose::preview(&art, &u);
        }
        set_default_camera();

        if preview {
            if let Some(path) = match frame {
                4 => Some("menu.png"),
                8 => Some("name.png"),
                13 => Some("island.png"),
                16 => Some("pack.png"),
                19 => Some("chest.png"),
                22 => Some("map.png"),
                25 => Some("settings.png"),
                28 => Some("bench.png"),
                31 => Some("night.png"),
                34 => Some("ore.png"),
                37 => Some("saves.png"),
                40 => Some("keys.png"),
                43 => Some("guide.png"),
                46 => Some("roster.png"),
                49 => Some("kitchen.png"),
                52 => Some("farm.png"),
                55 => Some("fish.png"),
                58 => Some("forge.png"),
                61 => Some("base.png"),
                64 => Some("beasts.png"),
                67 => Some("beach.png"),
                70 => Some("help.png"),
                73 => Some("index.png"),
                76 => Some("lan.png"),
                79 => Some("sheet.png"),
                82 => Some("desert.png"),
                85 => Some("mangrove.png"),
                88 => Some("volcano.png"),
                91 => Some("cedar.png"),
                94 => Some("atlas.png"),
                97 => Some("ruins1.png"),
                100 => Some("ruins2.png"),
                103 => Some("ruins3.png"),
                106 => Some("ruins4.png"),
                109 => Some("impact.png"),
                112 => Some("builds.png"),
                115 => Some("guide.png"),
                118 => Some("spring.png"),
                120 => Some("boss-intel.png"),
                121 => Some("spring-map.png"),
                124 => Some("vault.png"),
                125 => Some("return-map.png"),
                126 => Some("recall.png"),
                127 => Some("jewels.png"),
                130 => Some("freshwater.png"),
                133 => Some("coast.png"),
                136 => Some("reef.png"),
                139 => Some("offshore.png"),
                142 => Some("abyss.png"),
                145 => Some("guide-en.png"),
                148 => Some("armor.png"),
                151 => Some("relics.png"),
                154 => Some("marks.png"),
                157 => Some("piles.png"),
                160 => Some("loot-guide.png"),
                163 => Some("loot-guide-en.png"),
                166 => Some("routes-en.png"),
                169 => Some("routes.png"),
                172 => Some("course.png"),
                175 => Some("compass.png"),
                178 => Some("hunt.png"),
                181 => Some("hunt-en.png"),
                184 => Some("minerals.png"),
                187 => Some("gathering.png"),
                190 => Some("outcrops.png"),
                193 => Some("hint.png"),
                196 => Some("chip.png"),
                199 => Some("berries.png"),
                202 => Some("regrowth.png"),
                205 => Some("guide.png"),
                208 => Some("recovery.png"),
                211 => Some("appraisal.png"),
                212 => Some("strikes.png"),
                213 => Some("snow-charge.png"),
                214 => Some("snow-pulse.png"),
                215 => Some("snow-release.png"),
                216 => Some("grove-charge.png"),
                217 => Some("grove-pulse.png"),
                218 => Some("grove-release.png"),
                219 => Some("sentinel-charge.png"),
                220 => Some("sentinel-pulse.png"),
                221 => Some("sentinel-release.png"),
                222 => Some("petal-charge.png"),
                223 => Some("petal-pulse.png"),
                224 => Some("petal-release.png"),
                225 => Some("pack-charge.png"),
                226 => Some("pack-pulse.png"),
                227 => Some("pack-release.png"),
                228 => Some("pair-charge.png"),
                229 => Some("pair-pulse.png"),
                230 => Some("pair-release.png"),
                233 => Some("village.png"),
                236 => Some("trading.png"),
                239 => Some("night-town.png"),
                242 => Some("town-help.png"),
                245 => Some("day-fauna.png"),
                248 => Some("night-fauna.png"),
                251 => Some("cast.png"),
                254 => Some("rite.png"),
                257 => Some("password.png"),
                260 => Some("menu8.png"),
                263 => Some("leave8.png"),
                266 => Some("setup8.png"),
                269 => Some("list8.png"),
                272 => Some("delete8.png"),
                275 => Some("spirit8.png"),
                278 => Some("creative8.png"),
                281 => Some("settings8.png"),
                284 => Some("room8.png"),
                287 => Some("map8.png"),
                290 => Some("title.png"),
                293 => Some("continue.png"),
                296 => Some("english.png"),
                299 => Some("characters.png"),
                302 => Some("bag-tip.png"),
                305 => Some("slot-tip.png"),
                308 => Some("pose.png"),
                314 => Some("classic.png"),
                320 => Some("tall.png"),
                326 => Some("wide.png"),
                332 => Some("hd.png"),
                335 => Some("snap.png"),
                338 => Some("farm.png"),
                341 => Some("fire.png"),
                344 => Some("frost.png"),
                347 => Some("ice.png"),
                350 => Some("rain.png"),
                353 => Some("search.png"),
                356 => Some("guide-search.png"),
                360..=382 => kitchen_preview::shot(frame),
                390..=419 => ocean_preview::shot(frame),
                422 => Some("angler.png"),
                425 => Some("hive.png"),
                428 => Some("necropolis.png"),
                431 => Some("palace.png"),
                _ => None,
            } {
                if !benchmark {
                    get_screen_data().export_png(path)
                }
            }
            if menu_frames == 212 || matches!(
                frame,
                212 | 230 | 257 | 287 | 299 | 305 | 308 | 338 | 356 | 382 | 419 | 431
            ) {
                if !timings.is_empty() {
                    timings.sort_by(f32::total_cmp);
                    let n = timings.len();
                    let avg = timings.iter().sum::<f32>() / n as f32;
                    eprintln!("frames={n} mean_ms={avg:.2} p95_ms={:.2} fps={:.1}",
                        timings[n * 95 / 100], 1000. / avg);
                }
                break;
            }
        }
        panels::keyboard::finish_frame();
        next_frame().await;
        if !menu_benchmark {
            frame = frame.wrapping_add(1)
        }
    }
}
