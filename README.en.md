# Tide Isle · 潮生岛

[简体中文](README.md) · English | **v0.18.8** · Windows / Android · [GPL-3.0-only](LICENSE)

![Island landscape in Tide Isle](assets/title.png)

Shake a tree for your first branch, build a workbench, then launch a raft and chart the islands beyond the shore. Tide Isle is a pixel-art survival sandbox built with Rust and Macroquad. Play solo or share an island with friends on a local network.

- **Settle in.** Grow crops, fish, cook, dig freshwater pools and reclaim land. Expand a workshop into a production line.
- **Set sail.** Mark villages and ore deposits on your chart. Watch the seasons, tides and daylight as you prepare for a dungeon expedition.
- **Play together.** Up to eight players including the host. Use the same game version (protocol 21) on a trusted LAN.

## Your first workbench

Choose **New game**. Stand by a regular tree and right-click three times, half a second apart, to collect one branch. Gather four branches, press `E` to craft a workbench and select it in the bottom hotbar. Hold `Alt` and right-click nearby ground to place it. Release `Alt` and right-click the bench to use it.

| Action | Windows defaults |
| --- | --- |
| Move and collect | `WASD`, arrow keys or right-click the ground. Hold `F` to collect nearby drops. |
| Inventory, chart, island guide | `E`, `M`, `H` |
| Chat | `Tab` to type, `Enter` to send, `Esc` to cancel |

On Android, play in landscape. Move with the left stick, drag the attack button to aim and hold the pickup button to gather items. Open **More** to save or place objects. Pan the chart with one finger and pinch to zoom.

Windows saves default to `%LOCALAPPDATA%\TideIsle\v18`. Android uses private app storage. Uninstalling removes those saves. Back up before upgrading or changing signing keys.

## Build from source

Use PowerShell 7.2+ on Windows with current stable Rust (2024 edition, MSVC), Visual Studio C++ Build Tools and the Windows SDK. The first build downloads dependencies. Assets are included; Python is not required.

```powershell
git clone https://github.com/heiheids/tideisle.git
cd tideisle
cargo build --release --locked --bin tideisle
.\target\release\tideisle.exe
```

Run tests with `cargo test --release --locked --bin tideisle`.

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
