#!/bin/bash
# Package an already-built universal app. Default mode is local and offline.
set -euo pipefail
cd "$(dirname "$0")/.."
out="$PWD/target/macos"
app="$out/潮生岛.app"
identity=-
if [[ $# -eq 2 && $1 == --developer-id && $2 == "Developer ID Application: "* ]]; then
    identity=$2
elif [[ $# -ne 0 ]]; then
    echo 'Usage: dmg.sh [--developer-id "Developer ID Application: ..."]' >&2
    exit 2
fi
check_app() {
    codesign --verify --strict --all-architectures "$1"
    archs=$(lipo -archs "$1/Contents/MacOS/tideisle")
    [[ " $archs " == *" arm64 "* && " $archs " == *" x86_64 "* ]]
}
check_app "$app"
port=$(plutil -extract TideIsleMacVersion raw "$app/Contents/Info.plist")
version=$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")
kind=local
if [[ $identity != - ]]; then
    codesign -dv --verbose=4 "$app" 2>&1 | grep -Fx "Authority=$identity"
    kind=DeveloperID
fi
stage=$(mktemp -d "$out/.image.XXXXXX")
root="$stage/content"
mount="$stage/check"
mkdir "$root" "$mount"
mounted=false
cleanup() {
    if "$mounted"; then
        hdiutil detach "$mount" || return 1
    fi
    # Only remove the private staging folder created above, after detach.
    if [[ $stage == "$out"/.image.?????? ]]; then
        rm -rf "$stage"
    fi
}
trap cleanup EXIT
ditto "$app" "$root/潮生岛.app"
ln -s /Applications "$root/Applications"
image="$stage/TideIsle.dmg"
hdiutil create -quiet -format UDZO -fs HFS+ -volname "潮生岛 $port" -srcfolder "$root" "$image"
if [[ $identity != - ]]; then
    codesign --timestamp --sign "$identity" "$image"
    codesign --verify --strict "$image"
fi
hdiutil verify -quiet "$image"
hdiutil attach -quiet -readonly -nobrowse -mountpoint "$mount" "$image"
mounted=true
check_app "$mount/潮生岛.app"
cmp "$app/Contents/MacOS/tideisle" "$mount/潮生岛.app/Contents/MacOS/tideisle"
[[ $(readlink "$mount/Applications") == /Applications ]]
hdiutil detach -quiet "$mount"
mounted=false
dest="$out/TideIsle-v$version-macOS-$port-universal-$kind.dmg"
mv "$image" "$dest"
shasum -a 256 "$dest"
