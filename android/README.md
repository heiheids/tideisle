# 潮生岛 Android 壳

包名 `org.tideisle.game`，入口 `.MainActivity`，最低 Android 7.0（API 24），目标 Android 15（API 35）。只使用标准 Android UI 和系统 OpenSL ES，不需要 Gradle、第三方 Java 包或存储权限。网络权限供局域网联机使用。

## 构建

在 Windows 的项目根目录使用 PowerShell 7.2+；要求 PATH 中有 JDK 17+ 的 `java`、`javac`、`jar` 和 `keytool`。SDK 默认位于 `E:/TideAndroid/sdk`，可用 `-Sdk` 修改；需 Android 35 平台、Build-Tools 35.0.0、NDK 27.2.12479018。脚本不安装工具、不接受许可、不编译 Rust。

```powershell
# 仅检查 Java、DEX、清单和图标，不签名
pwsh -File android/build.ps1 -CheckShell

# 两个 Rust 目标只需安装一次。native.ps1 使用项目固定的 miniquad（后台无窗口时等待事件）。
rustup target add aarch64-linux-android x86_64-linux-android
pwsh -File android/native.ps1

# 打包时单一架构可以省略另一项
pwsh -File android/build.ps1 `
  -Arm64 target/aarch64-linux-android/release/libtideisle.so `
  -X86_64 target/x86_64-linux-android/release/libtideisle.so `
  -Out android/build/tideisle.apk
```

默认版本从 `Cargo.toml` 读取；也可以传入 `-Version 0.18.0 -VersionCode 18000`。脚本检查 ELF 架构和 JNI 导出，以不压缩方式写入原生库并做 16 KiB ZIP 对齐。Rust 链接阶段也需要 ELF LOAD 段 16 KiB 对齐，NDK r27 可传 `-C link-arg=-Wl,-z,max-page-size=16384`。构建中间产物在 `android/build/<随机标识>/`，最终产物在验证签名、对齐和架构后才复制到输出位置。

首次完整打包会在 `E:/TideAndroid` 创建本机开发证书 `tideisle-local.p12` 和 Windows 当前用户 DPAPI 加密的 `tideisle-local.dpapi`。不要分发这两份文件；开发签名不用于商店发布。更换签名不能直接覆盖安装，卸载前应备份存档。

## Rust 接口

- Java 在后台线程完成旧 `getFilesDir()` 到 `getExternalFilesDir(null)` 的存档迁移并校验后，才将 `HOME`、`LOCALAPPDATA` 设为迁移成功的目录（失败则继续使用内部目录），`TMPDIR` 设为缓存目录；迁移期间显示进度界面，不启动游戏。Rust 的 `quad_main` 须在运行宏生成的 `main()` 前执行 `std::env::set_current_dir(std::env::var_os("HOME").unwrap())` 并检查结果；Java 的系统属性不能替代进程工作目录。`Android/data/<包名>/files` 在 Android 11+ 上受 scoped storage 限制，普通文件管理器不可见，用户备份依靠游戏内整岛 ZIP 导入导出（SAF）。
- `miniquad 0.4.11` 导出 `JNI_OnLoad` 和 `Java_quad_1native_QuadNative_*`，应用导出 `quad_main`。JNI 消息发送器绑定 UI 线程。不要从后台线程主动调用这些 Java native 方法。
- `macroquad::miniquad::window::show_keyboard(bool)` 控制系统输入法；用循环读完 `get_char_pressed()`，再处理 Enter、Backspace、Escape。输入法只转发确认文本，硬件键盘保留按下/抬起。系统返回在输入法未拦截时映射 Escape。
- 多点触控使用原始 pointer ID，失焦、系统取消或 Surface 销毁均会发送 Cancelled。游戏端应禁用触摸模拟鼠标并释放取消的手指。Surface 按刘海和输入法边距调整，坐标与缓冲区同属像素空间。
- 暂停和恢复经 `activityOnPause/Resume` 进入 macroquad 的音频暂停/恢复回调。后台存档和模拟时间策略需由游戏逻辑处理，不能依赖系统始终调用 `onDestroy`。

## 装机回归

在相应架构的测试设备执行 `adb install -r android/build/tideisle.apk`，再用 `adb shell am start -n org.tideisle.game/.MainActivity` 启动。检查横屏旋转、双指操作中切后台再恢复、系统返回、拼音候选词提交和删除、音频恢复、杀进程重开后读档、局域网加入。签名和 ABI 通过并不代表上述运行时行为已验证。
