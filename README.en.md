# Tide Isle · 潮生岛

[简体中文](README.md) · English | **v0.18.31** · Windows / Android / [macOS source build](#macos) · [GPL-3.0-only](LICENSE)

![Island landscape in Tide Isle](assets/title.png)

Shake a tree for your first branch, build a workbench, then launch a raft and chart the islands beyond the shore. Tide Isle is a pixel-art survival sandbox built with Rust and Macroquad. Play solo or share an island with friends on a local network.

- **Settle in.** Grow crops, fish, cook, dig freshwater pools and reclaim land. Expand a workshop into a production line.
- **Set sail.** Mark villages and ore deposits on your chart. Watch the seasons, tides and daylight as you prepare for a dungeon expedition.
- **Play together.** Up to eight players including the host. Use the same game version (protocol 25) on a trusted LAN.

## v0.18.31 Tier 3 dungeon rewards

Tier 3 mobs have a 25% chance to drop gear. Of those drops, 10% are Epic or Legendary, compared with 50% for bosses. Each player gets one guaranteed tier III biome rune per vault per run, alongside the existing weapon.

## v0.18.30 Achievements & Challenge

- Opt into Challenge in Survival or Hardcore: ×5 monster damage, ×3 monster HP and ×2 monster drops with no extra rarity rolls. The host can toggle this under **Menu → Achievements & Challenge**. Track 12 shared island milestones there.
- Stack up to 500 common items. Deposit matching items, restock, split stacks and sort gear. Filter craftable recipes, craft in batches and salvage multiple items. After four failed bearing trials the next is guaranteed.
- Light radii are triple the previous version. Get dungeon directions and reset timers, drag to preview touch placement, click to sow or collect, and clear planted berry bushes and rubber trees with an axe.
- Device settings persist across worlds. Remap chat and use XInput on Windows, standard Android gamepads or extended gamepads on macOS. See the [guide](GUIDE.en.md). Back up saves before upgrading: older versions cannot read stacks above 100.

## v0.18.29 Contextual controls

- Hints above the hotbar explain placing and recovering structures, filling a canteen, sowing, replanting and digging. They follow your selected item, target and input device.
- The red border warning identifies hunger or thirst. Furnaces explain fuel and tin recipes, and weapon details point to the village smith for salvage. Updated the handbook and gameplay guides.

## v0.18.28 Gathering, storage and maps

- Prevent lingering touch placement mode from intercepting gathering. Adjust fire selection near overlapping buildings, shoreline digging and floor scaling on maps.
- Sorting chests merges compatible stacks and respects locked slots. Right-click the original slot to put one item back. Reduce graphics overhead when drawing the inventory.

## v0.18.27 Save folders

- Each world has a folder named after its save, such as `Saves/New World/`. Numbered folders migrate automatically. `world.id` keeps characters linked to the correct world. Keep this file when copying a folder.
- The default name follows the creation language. Name collisions add ` (2)`, ` (3)` and so on. Unsupported filename characters are replaced only on disk.
- In **Load game**, choose **Open save folder** to browse the selected world or the entire `Saves` folder if nothing is selected. Windows opens File Explorer. On Android, browse private saves in the game and tap a file to save a copy.

## v0.18.26 Right-click movement and portable saves

- With food or a canteen selected, right-click the ground to walk or drag with the right button held to follow the pointer. Repeated clicks at low hunger or thirst show a hint without stopping movement. Hold right-click over your character to eat or drink.
- Windows creates `Saves` beside the executable. Each `Saves/<save name>/` stores its own `island.json`, rotating `island.bak`, temporary `island.tmp` and `album` folder. Worlds with the same name have separate IDs. The shared character roster is `Saves/characters.json`.
- On first launch, the game copies saves from `%LOCALAPPDATA%\TideIsle\v18` and checks earlier versions. It keeps the original files and skips existing world folders. Put the game in a writable location. Quit before copying the entire `Saves` folder with the executable.

## Automatic LAN address copying in v0.18.25

When you start hosting from the title screen or in game, the game copies your LAN address (`IPv4:port`) and displays “Address copied to clipboard”. Friends can paste the address to join. Share the password separately.

## World names and in-game hosting in v0.18.20

- Choose a save name of up to 24 characters during world setup. The default is **New World**. Save lists, the pause menu and rooms show the world name. Older saves keep their names. Identically named worlds remain separate.
- Choose **Menu → Open to LAN** to use the same LAN screen while playing. Host the current world with the current character and set a password and a limit of 2–8 players. Alternatively, join another room and disconnect to return to your island. Use **Manage room** while connected.

## Characters and LAN play in v0.18.19

- Use **Characters** to create or delete up to eight local characters. Select a character at the bottom of **Load game**. Each island remembers the last selection. On upgrade, the game imports local characters from recent saves first and skips visiting players.
- The roster lives in `characters.json` in the saves directory. Inventory, equipment and progress stay with each character on each island. Deleting a character removes access to their personal items. Islands and shared chests remain.
- Open **LAN game**. On the left, pick a save and character and set a password of 6–32 printable ASCII characters without spaces. On the right, enter the host's LAN IPv4 address (optional `:38645`), password and character. The host can check the local address and approve requests under **LAN** in the upper right. Visitor progress stays on the host island.
- The hotbar shows remaining drinks. Keep the empty canteen selected and right-click nearby fresh water to refill it.
- Right-click a furnace and drag materials and coal into the six input slots and one fuel slot. You can also use `Shift + right-click`. Each item takes 3 seconds and one coal. Smelting continues after closing the panel and pauses when the six output slots have no room.

## Your first workbench

Choose **New game**. Stand by a regular tree and right-click three times, half a second apart, to collect one branch. Gather four branches, press `E` to craft a workbench and select it in the bottom hotbar. Hold `Alt` and right-click nearby ground to place it. Release `Alt` and right-click the bench to use it.

| Action | Windows defaults |
| --- | --- |
| Move and collect | `WASD`, arrow keys or right-click the ground. Hold `F` to collect nearby drops. |
| Inventory, chart, island guide | `E`, `M`, `H` |
| Chat | `Tab` to type, `Enter` to send, `Esc` to cancel |

On Android, play in landscape. Move with the left stick, drag the attack button to aim and hold the pickup button to gather items. Open **More** to save or place objects. Pan the chart with one finger and pinch to zoom.

Windows uses `Saves` next to the executable. Android uses `Saves` in private app storage. Uninstalling removes those saves. Back up before upgrading or changing signing keys.

## Build from source

Use PowerShell 7.2+ on Windows with current stable Rust (2024 edition, MSVC), Visual Studio C++ Build Tools and the Windows SDK. The first build downloads dependencies. Assets are included; Python is not required.

```powershell
git clone https://github.com/heiheids/tideisle.git
cd tideisle
cargo build --release --locked --bin tideisle
.\target\release\tideisle.exe
```

Run tests with `cargo test --release --locked --bin tideisle`.

### macOS

Install stable Rust and the Xcode Command Line Tools, then run these commands from the repository root.

```sh
./macos/build.sh
open "target/macos/潮生岛.app"
```

Saves live in `~/Library/Application Support/TideIsle/Saves`. OpenGL is the default. To try Metal, quit the game and run `open "target/macos/潮生岛.app" --args --metal`. See the [macOS guide (Chinese)](macos/README.md) for universal builds and DMG packaging.

### Android 7.0 and later

Install JDK 17+, Android SDK Platform 35, Build-Tools 35.0.0 and NDK 27.2.12479018. Set `$sdk` to your SDK directory. The packaging script also needs a writable `E:\TideAndroid` directory for a local development key. If you have no E: drive, edit the [signing paths](android/build.ps1#L43-L45) first. Never commit signing material.

```powershell
$sdk = 'E:/TideAndroid/sdk'
rustup target add aarch64-linux-android x86_64-linux-android
./android/native.ps1 -Sdk $sdk
./android/build.ps1 -Sdk $sdk -Arm64 target/aarch64-linux-android/release/libtideisle.so -X86_64 target/x86_64-linux-android/release/libtideisle.so -Out android/build/tideisle.apk
```

## Project layout and contributions

[Game logic](src/) · [Android platform layer](android/) · [Art scripts](art/) · [Asset and music tools](tools/) · [Industry guide (Chinese)](INDUSTRY.md)

Keep the patched engines in `vendor/`. For bug reports, include the platform, version, steps to reproduce and expected behavior. Run the tests before submitting changes. For touch or lifecycle changes, describe which devices you tested.

## License

Original code, documentation and original assets are licensed under the [GNU General Public License, version 3 only](LICENSE). You may use, modify and redistribute them under its terms. If you distribute binaries, provide corresponding source as required by GPLv3. Third-party components retain their own licenses; see [third-party notices](THIRD_PARTY.md).


## v0.18.25 Furnace and background music

- Each furnace item takes 3 seconds. The layout remains six input slots, one coal slot and six output slots.
- Leisure background music now uses a guaranteed three-track rotation. Each round plays tracks 0, 1 and 2 once.


## v0.18.25 Lighting, eating and notice

- Torch and floating lantern ranges are now four times larger.
- Food and water require the cursor to be over the character for right-click use. Hotbar keys can use them directly. Below 30%, misplaced clicks show a guidance message.
- The title screen now has a notice button at the lower left. The author is 哔哩哔哩 黑山大叔. The game is free to distribute and may not be sold.


## v0.18.25 Notice button position

- The title screen notice button is anchored to the lower-left corner with 10 pixels of left and bottom spacing.


## v0.18.25 In-game help and gameplay guides

- The Island Guide now matches the current right-click eating, hotbar use, empty canteen, lighting, LAN hosting and settings behavior.
- Added a complete [Chinese gameplay guide](GUIDE.zh-CN.md) and [English gameplay guide](GUIDE.en.md).
