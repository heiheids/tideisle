# Tide Isle · 潮生岛

[简体中文](README.md) · English | **v0.18.35** · Windows / Android / [macOS source build](#macos) · [CC BY-NC-SA 4.0](LICENSE)

![Island landscape in Tide Isle](assets/title.png)

Shake a tree for your first branch, build a workbench, then launch a raft and chart the islands beyond the shore. Tide Isle is a pixel-art survival sandbox built with Rust and Macroquad. Play solo or share an island with friends on a local network.

- **Settle in.** Grow crops, fish, cook, dig freshwater pools and reclaim land. Expand a workshop into a production line.
- **Set sail.** Mark villages and ore deposits on your chart. Watch the seasons, tides and daylight as you prepare for a dungeon expedition.
- **Play together.** Up to eight players including the host. Use the same game version (protocol 26) on a trusted LAN.

## v0.18.35 macOS support

- Build a native Mac app for Apple Silicon or a universal app for Apple Silicon and Intel. OpenGL is the default. Start with `--metal` to try Metal.
- Supports Chinese text input, trackpad gestures, extended gamepads and system backup dialogs. See the [macOS guide](macos/README.md) for controls and save migration. Back up any `Saves` directory beside an older executable before replacing it.
- LAN protocol remains at 26.

## v0.18.34 License changed to CC BY-NC-SA 4.0

- Starting with this release, original code, documentation, art and music that the rights holder can license are offered under **Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International (CC BY-NC-SA 4.0)** instead of GPL-3.0-only. The root [LICENSE](LICENSE) is the official English legal text, Cargo's SPDX identifier is `CC-BY-NC-SA-4.0`, and the title-screen Notice now displays the license.
- Reuse requires attribution, an indication of changes, noncommercial use only, and ShareAlike terms for adaptations. Copies of earlier releases remain under the licenses shipped with those copies. Third-party engines, fonts and other dependencies retain their own licenses and are not relicensed with Tide Isle's original content; see [third-party notices](THIRD_PARTY.md).
- This release changes only licensing, related metadata and notices. LAN protocol stays at 26 and gameplay is unchanged; Windows and Android are rebuilt as v0.18.34.

## v0.18.33 Island guide overhaul

- The Island guide adds **Ranch** and **Pad** tabs and extra pages under Camp, Survival, Voyage, Building, Combat and Industry: **48 new rule cards and 2 combat detail pages**, preserving the old first pages and card order. Use the bottom Previous/Next buttons to turn pages; longer notes wrap inside their card.
- **Now documented in-game:** leads, ranch fences, clay ore and rakes; all four modes and Hardcore sealing; sleep and respawn; bag gestures, sorting, locked chest slots, restock, trash recovery and batch crafting; Creative copying; the eight crops, dishes and cooling; rafts, tides, Treasure Island and lighting; the real gamepad mapping and its limits; drills, pumps, logging arms, processing machines, background cables, storage filters, oil yields and a troubleshooting order.
- **Corrections and sync:** Controls now lists Tide Step, Pulse, barrier rotation, the pad mapping and touch auto-aim/empty-hand recovery. Fixed stale lines about right-clicking Trash on touch, storage/farms requiring oil, weather affecting fish, only pickaxes recovering structures, and the nearest cottage being the respawn. Combat adds touch controls, weapon recovery, growth and rune notes. Both gameplay guides and the in-engine handbook texts were expanded.
- LAN protocol stays at 26 and remains compatible with v0.18.32; only help content and the version number changed.

## v0.18.32 Ranching, clay and cleaner industry

- **Lead and ranch fence.** Craft a reusable lead at the bench with 2 ropes. Select it and left-click or tap a gentle small animal to lead it. Right-click the same animal, or hold it on Android, to release. Two wood and one rope make 2 ranch fence sections. **Players can walk straight through ranch fences**, and led animals follow through them. Once released inside a closed pen, an animal cannot wander out on its own. One animal per player. It follows only over land and decks; the lead releases automatically beyond 480 units, if the lead is lost, if the owner dies, or if a visiting owner leaves.
- **Clay ore and rake.** Mine clay outcrops by hand with a stone pick or better, or continuously with a quarry drill. Select clay ore within 4 large tiles; it produces 3 every 10 seconds. One clay ore makes one soil at a bench or in the auto assembler. Existing saves receive the new deposits once on first load. A rake costs 2 wood and 2 stone. Right-click or hold an empty tilled plot to restore the previous ground. No material is refunded, the underlying terrain is unchanged, and standing crops are protected.
- **Storage units and machine oil.** Storage now needs power only, not oil. With its panel open, click any item in your bag to filter both import and export to that one item; **Clear filter** restores unrestricted transfer. Oil left inside a legacy unit can be taken back from its old oil slot. Each full drum now gives 8 fuel, **12 machine oil**, 3 asphalt and one empty drum. Other outputs are unchanged.
- **Cables under everything.** Cables reserve no build cell and never block movement, building or interaction. They can share a cell with machines, belts, pipes, roads, buildings and resources, whichever is placed first. To reclaim only the cable, use an empty hand with `Shift + LMB` (on Android, turn Place off, enable **Boost**, then tap).
- **Touch combat and weapon recovery.** A touch attack button tap or hold without a direction drag assists by aiming at a nearby hostile target in line of sight. Dragging away still selects manual aim. Tapping a hotbar weapon now shows a compact bottom bar instead of a large stats card over the action buttons. In the bag, a hotbar weapon offers lossless **Stow** into the bag; a normal bag weapon offers **Salvage**, confirmed at a different position. It follows the existing smith returns of 0–30% materials and never returns socketed runes. Cancel keeps the weapon. Convenience salvage is disabled in Creative.
- This release uses LAN protocol 26. Update every player to v0.18.32; older clients cannot join. Existing saves are retained and receive new content on load.

## v0.18.31 Tier 3 dungeon rewards

Tier 3 mobs have a 25% chance to drop gear. Of those drops, 10% are Epic or Legendary, compared with 50% for bosses. Each player gets one guaranteed tier III biome rune per vault per run, alongside the existing weapon.

## v0.18.30 Achievements & Challenge

- Opt into Challenge in Survival or Hardcore: ×5 monster damage, ×3 monster HP and ×2 monster drops with no extra rarity rolls. The host can toggle this under **Menu → Achievements & Challenge**. Track 12 shared island milestones there.
- Stack up to 500 common items. Deposit matching items, restock, split stacks and sort gear. Filter craftable recipes, craft in batches and salvage multiple items. After four failed bearing trials the next is guaranteed.
- Light radii are triple the previous version. Get dungeon directions and reset timers, drag to preview touch placement, click to sow or collect, and clear planted berry bushes and rubber trees with an axe.
- Device settings persist across worlds. Remap chat and use XInput on Windows or standard Android gamepads. See the [guide](GUIDE.en.md). Back up saves before upgrading: older versions cannot read stacks above 100.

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

On Android, play in landscape. Move with the left stick. Tap or hold Attack or Heavy to auto-aim at a nearby foe; drag to aim manually instead. Hold Gather to collect items. **More** opens Copy, Boost, Place, Save and full help, including the new Ranch and Pad pages. Pan the chart with one finger and pinch to zoom. Weapons can be stowed and salvaged with confirmation from the bag.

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

From v0.18.34, original code, documentation, artwork and music that the rights holder is able to license are licensed under the [Creative Commons Attribution-NonCommercial-ShareAlike 4.0 International license (CC BY-NC-SA 4.0)](LICENSE). The full legal text is in [LICENSE](LICENSE); see the [official Creative Commons page](https://creativecommons.org/licenses/by-nc-sa/4.0/) for a human-readable summary:

- **Attribution (BY):** Give appropriate credit to Tide Isle / 黑山大叔 and contributors, link to the license, and indicate if changes were made. Retain copyright and license notices.
- **NonCommercial (NC):** You may not use the original material for commercial advantage or monetary compensation. The game is distributed as free to publish and not for sale.
- **ShareAlike (SA):** If you adapt or build upon the original material, you must license your contributions under the same or a compatible CC BY-NC-SA 4.0 terms and may not apply additional restrictions.

This license applies only to original project content that the rights holder can license. Copies of releases published earlier remain under the license shipped with those copies. Macroquad, Miniquad, the Noto Sans SC subset, other dependencies and third-party assets explicitly identified as such remain under their own licenses; see [third-party notices](THIRD_PARTY.md). This summary is for convenience and does not replace the full terms in [LICENSE](LICENSE).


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
