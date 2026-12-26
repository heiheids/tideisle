#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if pgrep -x tideisle >/dev/null; then
    echo '请先保存进度并退出正在运行的潮生岛，再切换渲染器。'
    exit 1
fi
for app in "$HOME/Applications/潮生岛.app" "/Applications/潮生岛.app" "$PWD/target/macos/潮生岛.app"; do
    if [[ -x "$app/Contents/MacOS/tideisle" ]] &&
        [[ $(plutil -extract TideIsleMacVersion raw "$app/Contents/Info.plist" 2>/dev/null) == 1.3 ]]; then
        exec open "$app" --args --metal
    fi
done
echo '找不到潮生岛 macOS V1.3，请先构建或安装应用。'
exit 1
