# 潮生岛 · Tide Isle

简体中文 · [English](README.en.md) | **v0.18.8** · Windows / Android · [GPL-3.0-only](LICENSE)

![潮生岛海岛风景](assets/title.png)

从摇树收集第一根树枝，到造出木筏驶向远海。潮生岛是一款用 Rust 和 Macroquad 开发的像素风生存沙盒。你可以独自经营一座岛，也可以和朋友在同一局域网里分工建造、出海和探索地牢。

- **安家**：种地、钓鱼、做饭，挖淡水池、填海扩建，再把工作台发展成生产线。
- **远航**：在海图上标注矿岛和村庄，观察昼夜、季节与潮汐，准备好装备再进地牢。
- **合作**：房主在内最多 8 人。请使用相同版本（联机协议 21），并在可信局域网内游玩。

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
