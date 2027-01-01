#!/bin/bash
# Isolated, muted rendering checks. Requires a macOS GUI session.
set -euo pipefail
cd "$(dirname "$0")/.."
if pgrep -x tideisle >/dev/null; then
    echo '请在游戏退出后测试。' >&2
    exit 1
fi
app="$PWD/target/macos/潮生岛.app"
exe="$app/Contents/MacOS/tideisle"
codesign --verify --strict --all-architectures "$app"
archs=$(lipo -archs "$exe")
root=$(mktemp -d "$PWD/target/mac13-smoke.XXXXXX")
echo "$root"
ulimit -c 0
unset TIDEISLE_RENDERER
run_preview() (
    local arch=$1 backend=$2 mode=$3 expected=$4
    local name="$arch-$backend-$mode"
    local args=()
    if [[ $backend == Metal ]]; then args+=(--metal); fi
    mkdir "$root/$name"
    cd "$root/$name"
    export HOME="$PWD" TIDEISLE_MUTE=1
    echo "$name"
    /usr/bin/time -l arch "-$arch" "$exe" "--$mode" ${args[@]+"${args[@]}"} >run.log 2>&1 || {
        head -15 run.log
        exit 1
    }
    grep -Fx "GPU backend = $backend" run.log
    if [[ $expected -gt 0 ]]; then
        [[ $(find . -maxdepth 1 -name '*.png' -size +0 -type f | wc -l) -eq $expected ]]
        if [[ $mode == festival-preview ]]; then [[ -s legendary.png ]]; fi
    else
        grep '^frames=200 ' run.log
    fi
)
host=$(uname -m)
for renderer in OpenGl Metal; do
    run_preview "$host" "$renderer" preview 71
    run_preview "$host" "$renderer" view-preview 6
    run_preview "$host" "$renderer" festival-preview 5
    run_preview "$host" "$renderer" mac-benchmark 0
    run_preview "$host" "$renderer" mac-menu-benchmark 0
done
if [[ $host == arm64 && " $archs " == *" x86_64 "* ]] && arch -x86_64 /usr/bin/true; then
    run_preview x86_64 OpenGl festival-preview 5
    run_preview x86_64 Metal festival-preview 5
    run_preview x86_64 OpenGl preview 71
fi
echo 'OK'
