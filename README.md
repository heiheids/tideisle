# 潮生岛 · Tide Isle

简体中文 · [English](README.en.md) | **v0.18.21** · Windows / Android · [GPL-3.0-only](LICENSE)

![潮生岛海岛风景](assets/title.png)

从摇树收集第一根树枝，到造出木筏驶向远海。潮生岛是一款用 Rust 和 Macroquad 开发的像素风生存沙盒。你可以独自经营一座岛，也可以和朋友在同一局域网里分工建造、出海和探索地牢。

- **安家**：种地、钓鱼、做饭，挖淡水池、填海扩建，再把工作台发展成生产线。
- **远航**：在海图上标注矿岛和村庄，观察昼夜、季节与潮汐，准备好装备再进地牢。
- **合作**：房主在内最多 8 人。请使用相同版本（联机协议 24），并在可信局域网内游玩。

## v0.18.21 自动复制房间地址

从首页或游戏内点击「开始」成功创建局域网房间后，游戏会自动复制房主的 `IPv4:端口`，并提示「地址已复制到剪贴板」。好友可直接粘贴地址加入，密码需单独告知。

## v0.18.20 存档命名与局内开房

- 创建时填写存档名称，默认「新的世界」，最多 24 个字符。点按名称即可替换。列表、暂停菜单和房间以此名称标识世界。旧档保留原名称，同名新档也各自独立。
- 选择「菜单 → 开放局域网游戏」，在游戏内使用主菜单的联机页。左侧直接开放当前世界和角色，可设置密码及 2–8 人上限。右侧可加入其他房间，结束联机时恢复本岛。开房后菜单中的入口变为「管理联机房间」。

## v0.18.19 角色与联机

- 主菜单的「角色管理」可创建和删除角色，每台设备最多保留 8 位。加载存档时在底部切换角色，每座岛记住上次选择。首次升级会按存档最近游玩顺序导入本地角色，跳过联机访客。
- 角色册保存在存档目录的 `characters.json`。背包、装备和进度按角色与岛屿分别保存，岛内储物箱共享。删除角色会失去对该角色随身物品的访问权限，岛屿和储物箱保留。
- 进入「联机游戏」，左侧选存档、角色并设置 6–32 位可见 ASCII 字符密码。右侧填房主局域网 IPv4（可带端口 `:38645`）、密码并选角色。房主可在右上角「联机」查看局域网地址并批准申请。访客进度保存在房主的岛上。
- 工具栏显示水壶余量，空壶保留。选中水壶，靠近淡水湖或已蓄水的水坑，右键点击水面装满。
- 右键打开熔炉，手动放入原料和煤。6 格原料、1 格燃料、6 格成品，每炉耗煤 1 份、用时 8 秒。可拖动或用 `Shift + 右键` 快速投料，离开界面后继续工作，成品格满时暂停。

## 第一次登岛

选择「新的旅程」。走近普通树，每隔半秒右键摇一次，三次可得一根树枝。攒四根后按 `E` 制作工作台，放入底行快捷栏并选中。按住 `Alt` 右键点击空地放置，松开 `Alt` 再右键使用。

| 操作 | Windows 默认键位 |
| --- | --- |
| 移动和拾取 | `WASD` / 方向键，或右键点地面；按住 `F` 连续拾取 |
| 背包、海图、岛民手册 | `E`、`M`、`H` |
| 聊天 | `Tab` 输入，`Enter` 发送，`Esc` 取消 |

Android 横屏操作：左手摇杆移动，右手拖动攻击键瞄准，按住拾取连续收集。「更多」里可以保存或放置物品。海图支持单指拖动、双指缩放。

Windows 存档默认位于 `%LOCALAPPDATA%\TideIsle\v18`。Android 存档在应用私有目录，卸载会清除。升级或更换签名前请备份。

## 从源码构建

以下命令在 Windows PowerShell 7.2+ 中运行。安装最新稳定版 Rust（2024 edition，MSVC 工具链）、Visual Studio C++ 构建工具和 Windows SDK。首次构建需下载依赖；素材已随源码提供，不需要 Python。

```powershell
git clone https://github.com/heiheids/tideisle.git
cd tideisle
cargo build --release --locked --bin tideisle
.\target\release\tideisle.exe
```

运行测试：`cargo test --release --locked --bin tideisle`。

### Android 7.0 及以上

另需 JDK 17+、Android SDK Platform 35、Build-Tools 35.0.0 与 NDK 27.2.12479018。将 `$sdk` 改成本机 SDK 路径。打包脚本另需可写的 `E:\TideAndroid` 目录以保存本机开发签名；没有 E 盘请先调整[签名路径](android/build.ps1#L43-L45)。不要提交签名文件。

```powershell
$sdk = 'E:/TideAndroid/sdk'
rustup target add aarch64-linux-android x86_64-linux-android
./android/native.ps1 -Sdk $sdk
./android/build.ps1 -Sdk $sdk -Arm64 target/aarch64-linux-android/release/libtideisle.so -X86_64 target/x86_64-linux-android/release/libtideisle.so -Out android/build/tideisle.apk
```

## 工程与贡献

[游戏逻辑](src/) · [Android 平台接口](android/README.md) · [美术脚本](art/) · [素材与配乐工具](tools/) · [工业指南](INDUSTRY.md) · [历史中文手册（0.18.3）](GUIDE.zh-CN.md)

请保留 `vendor/` 中的本地引擎补丁。提交问题时请注明平台、版本、复现步骤和预期结果；提交改动前请运行测试，涉及触控或退出流程时请注明实际测试设备。

## 许可

本项目的原创代码、文档与原创素材采用 [GNU 通用公共许可证第 3 版（仅限第 3 版）](LICENSE)。你可依许可使用、修改和再分发；分发二进制文件时须依 GPLv3 提供相应源码。第三方内容保留原许可，详见[第三方声明](THIRD_PARTY.md)。
