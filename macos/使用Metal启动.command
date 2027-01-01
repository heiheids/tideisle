#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if pgrep -x tideisle >/dev/null; then
    echo '请先保存进度并退出正在运行的潮生岛，再切换渲染器。'
    exit 1
fi
version=$(awk -F'"' '/^version = / {print $2; exit}' Cargo.toml)
for app in "$PWD/target/macos/潮生岛.app" "$HOME/Applications/潮生岛.app" "/Applications/潮生岛.app"; do
    if [[ -x "$app/Contents/MacOS/tideisle" ]] &&
        [[ $(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist" 2>/dev/null) == "$version" ]]; then
        exec open "$app" --args --metal
    fi
done
echo "找不到潮生岛 v$version，请先构建或安装应用。"
exit 1
