# 潮生岛 macOS V1.3 通用本机版

游戏版本 v0.18.35，联机协议 26。原创内容按仓库的 [CC BY-NC-SA 4.0](../LICENSE) 许可提供，引擎、字体等保留[各自许可](../THIRD_PARTY.md)。窗口标题和应用 Info.plist 中的 TideIsleMacVersion 标明 Mac 适配版本。

本机验证平台为 Apple Silicon，使用 Rust stable、Xcode Command Line Tools 和仓库中固定的 Macroquad、Miniquad。保留引擎本地补丁。通用版包含 arm64 和 x86_64。本机通过 Rosetta 验证了 Intel 代码，仍需实体 Intel Mac 验证。

## 旧版本存档迁移

**更新之前先退出游戏，备份完整的旧 `Saves` 目录，再替换应用。** 旧的命令行程序可能使用 `target/release/Saves`，旧的应用包可能使用 `潮生岛.app/Contents/MacOS/Saves`，可在 Finder 中右键选择「显示包内容」。替换整个应用包可能同时删除包内存档。

- 新版统一使用 `~/Library/Application Support/TideIsle/Saves`。如果原本就用这个位置，无需搬动。
- 首次启动时，若新目录为空，游戏会检查**当前可执行文件旁**的 `Saves`。找到后复制角色册、设置、世界、恢复快照、封存和删除标记、访客进度及相册。复制失败会中止初始化，修复权限或移除符号链接后可重试。原存档保持不变。
- 如果新程序和旧程序不在同一位置，请在首次启动前，在 Finder 中按 ⇧⌘G 前往 `~/Library/Application Support`，创建 `TideIsle` 文件夹，将备份的整个 `Saves` 文件夹复制进去。不要把它嵌套成 `Saves/Saves`。
- 已有新存档时不会自动合并。需要恢复整份备份时，先退出游戏并将现有 `Saves` 重命名留存，再复制旧目录。分别核对角色、世界和相册后再清理备份。

## 启动与画面

双击「潮生岛.app」使用 OpenGL。要试用 Metal，先保存并退出游戏，然后双击本目录中的「使用Metal启动.command」。也可以在终端运行下面的命令。下次双击应用会恢复默认渲染器。

```sh
open "$HOME/Applications/潮生岛.app" --args --metal
```

两个后端都支持 Retina、窗口缩放和钓鱼纪念照。直接运行可执行文件时也可用 `TIDEISLE_RENDERER=metal`。启动时找不到 Metal 设备会回退到 OpenGL。两者在本机短测中的平均帧率接近，OpenGL 的慢帧耗时较低，因此仍为默认选项。

高刷屏上的单机主菜单和暂停菜单通常约 60 帧。窗口被完全遮挡时，这些菜单按约 10 帧刷新。前台正常游玩与联机保持原刷新节奏，完全遮挡时按约 60 帧刷新。具体帧率随屏幕刷新率与负载变化。

## 构建和测试

在仓库根目录执行以下命令。首次构建需要下载 Cargo.lock 指定的依赖。联机测试会在本机回环地址建立 TCP 连接。

```sh
./macos/build.sh
cargo test --locked --release --bin tideisle
cargo test --locked --release --bin tideisle soak -- --ignored --nocapture
cargo test --manifest-path vendor/miniquad/Cargo.toml --lib native::macos
open "target/macos/潮生岛.app"
```

构建脚本生成本机签名的 `target/macos/潮生岛.app`，不会自动替换已经安装的应用。更新时先退出游戏，用 Finder 将新应用复制到 `~/Applications`。不要同时运行两个使用同一份存档的实例。本机签名未做 Developer ID 签名与公证。

## 通用安装包

制作通用包需要同时安装两个 Rust 目标。测试会弹出窗口，运行时请保持游戏已退出。预览使用独立 HOME，文件写入 target 下本次新建的目录。

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
./macos/build.sh --universal
./macos/smoke.sh
./macos/dmg.sh
```

输出为 `target/macos/TideIsle-v0.18.35-macOS-1.3-universal-local.dmg`。脚本会挂载并核验签名、架构、可执行文件和 Applications 快捷方式，再卸载。安装时打开磁盘映像，将应用拖入 Applications。个人目录已安装的用户可直接使用原位置，避免两处重复安装。本机版没有 Apple 公证。

性能测试参数 `--mac-benchmark` 和 `--mac-menu-benchmark` 分别测量预览场景与标题菜单，跳过热身帧后各统计 200 帧，不导出 PNG。用 `--metal` 切换后端。帧耗时不代表整机功耗。

## 正式签名和公证准备

日常构建不需要 Apple 身份。下面的流程尚未执行。仅在拥有有效的 Developer ID Application 身份并获得正式签名和上传授权后使用。IDENTITY 为完整证书名称，PROFILE 为本机已配置的 notarytool 钥匙串配置名称。不要在脚本、日志或聊天中填写私钥或密码。

```sh
./macos/build.sh --universal --developer-id "$IDENTITY"
./macos/dmg.sh --developer-id "$IDENTITY"
./macos/notarize.sh --submit target/macos/TideIsle-v0.18.35-macOS-1.3-universal-DeveloperID.dmg "$PROFILE"
```

正式构建启用 Hardened Runtime 和时间戳。最后一条命令会向 Apple 上传签名后的 DMG，等待通过后装订和校验公证票据，再运行 Gatekeeper 检查。若任何步骤失败，请停止分发。此流程只处理磁盘映像，不会自动发布。

## 手柄和时间

- macOS 通过 Apple GameController 接入系统识别的扩展手柄。在系统设置中配对或用 USB 连接，松开按键并让摇杆回中。已连接时优先保持使用原手柄。未接手柄时每秒检查一次。
- 左摇杆移动，右摇杆瞄准，按下左摇杆开海图，按下右摇杆让光标回中。菜单中两个摇杆都能移动光标。A 确认或拖动，X 交互，B 或 Menu 返回，Y 打开背包，Options 打开帮助。部分手柄没有这些附加键。
- RT 普攻，LT 重击，LB 和 RB 切换快捷栏或翻页。方向键上进食、下拾取、左强化、右放置。取名和聊天继续使用键盘。切回窗口、结束聊天或重新连接时，先松开按键并让摇杆回中。
- 新钓鱼纪念照使用上钩时 Mac 的本地日期和时间，格式为 `年.月.日   时:分:秒`。已有照片保持原样。

## 玩法

- 选择「新的旅程」新建世界，或选择「继续游戏」进入最近的存档。
- 用 WASD 或方向键移动。鼠标右键、触控板辅助点按或 Control 加单击可走向目标或交互。按住 Option 再右键放置物品。创造模式中可用 Command 加点按模拟中键取样。
- 在海图内拖动平移，双指捏合或滚动缩放。双指滚动也可切换快捷栏和翻页，松手后的惯性滚动不会继续切换。
- E 打开背包，M 打开海图，H 打开手册，Esc 打开菜单。默认每约 15 秒游戏时间自动保存。正常游玩时可用 ⌘S 手动保存，⌘Q 保存并退出。
- 单人自由活动时切走窗口会打开暂停菜单，联机房间继续运行。⌘H 隐藏，⌘M 最小化，⌃⌘F 切换全屏。
- 在角色名、世界名、搜索框、聊天、地图标记和传送石命名中可用系统拼音输入法，选词后再按回车确认。Tab 默认打开聊天。⌘V 粘贴，角色名和世界名支持 ⌘A 全选后用 ⌘C 或 ⌘X 复制、剪切。
- 世界种子只接受数字，房间地址和密码按原游戏规则使用 ASCII。
- 角色、世界、设置和相册位于 `~/Library/Application Support/TideIsle/Saves`。可在 Finder 中按 ⇧⌘G 前往。完整备份请先退出游戏，再复制整个 Saves 目录。单岛 ZIP 备份不包含整份本机角色册。
- 局域网联机需要相同协议和系统本地网络访问权限。v0.18.35 与 v0.18.34 在本机以协议 26 互换房主通过，覆盖入房审批、快照同步和双向中文聊天。跨设备兼容性还需另行验证。
