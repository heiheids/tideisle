# 潮生岛双指测试（独立 APK）

测试进程只对前台 `org.tideisle.game` 发送一条双指 MotionEvent 序列。Instrumentation 的 target 是测试包本身，避免在测试前重启游戏。使用 UiAutomation 注入，测试的是系统输入分发链路，不模拟物理触摸屏硬件。使用单窗口、无其他悬浮窗的模拟器。

从项目根目录运行，构建复用已有的本机开发签名；脚本本身不会安装或操作设备。

```powershell
pwsh -File android/test/build.ps1
$adb = 'E:/TideAndroid/sdk/platform-tools/adb.exe'
& $adb install -t -r android/test/TwoFingers.apk
```

先把游戏切到前台并进入待测画面。示例以 1280×720 横屏为例，按实际截图调整：

```powershell
& $adb shell am instrument -w -r `
  -e ax 160 -e ay 530 -e ax2 260 -e ay2 530 -e ams 1700 `
  -e bx 1080 -e by 550 -e bx2 1050 -e by2 460 -e bms 800 `
  org.tideisle.gesture/.TwoFingers
```

- `ax ay`、`bx by`：必填，两根手指的起始点，使用屏幕绝对像素整数。
- `ax2 ay2`、`bx2 by2`：各自终点，可省略，缺省与起点相同表示按住不动。
- `ams bms`：各自持续时间，默认 1000 毫秒，允许 16 至 60000 毫秒。两指先后立即落下，各自匀速移动，到时独立抬起。同步注入和系统调度可能使实际耗时略长。
- 成功会出现 `OK events=... durationMs=...` 及 `INSTRUMENTATION_CODE: -1`。`ERROR` / `0` 表示参数、窗口或注入失败。注入成功并不说明游戏内响应正确，需配合截图或录像检查。
- 测试后可单独卸载测试包：`& $adb uninstall org.tideisle.gesture`。
