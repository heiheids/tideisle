#!/bin/bash
# Build the local Mac app with the installed Rust toolchain and Apple command-line tools.
set -euo pipefail
cd "$(dirname "$0")/.."
universal=false
if [[ ${1:-} == --universal ]]; then
    universal=true
    shift
fi
identity=-
if [[ $# -eq 2 && $1 == --developer-id && $2 == "Developer ID Application: "* ]]; then
    identity=$2
elif [[ $# -ne 0 ]]; then
    echo 'Usage: build.sh [--universal] [--developer-id "Developer ID Application: ..."]' >&2
    exit 2
fi
if "$universal"; then
    for arch in aarch64 x86_64; do
        cargo build --locked --release --bin tideisle --target "$arch-apple-darwin"
    done
else
    cargo build --locked --release --bin tideisle
fi
version=$(awk -F'"' '/^version = / {print $2; exit}' Cargo.toml)
license=$(awk -F'"' '/^license = / {print $2; exit}' Cargo.toml)
[[ -n "$version" && -n "$license" ]]
out="$PWD/target/macos"
app="$out/潮生岛.app"
contents="$app/Contents"
res="$contents/Resources"
icons="$out/AppIcon.iconset"
mkdir -p "$contents/MacOS" "$res" "$icons"
exe="$contents/MacOS/tideisle"
if "$universal"; then
    lipo -create target/{aarch64,x86_64}-apple-darwin/release/tideisle -output "$exe"
    chmod 755 "$exe"
    archs=$(lipo -archs "$exe")
    [[ " $archs " == *" arm64 "* && " $archs " == *" x86_64 "* ]]
else
    install -m 755 target/release/tideisle "$exe"
fi
cp macos/Info.plist "$contents/Info.plist"
plutil -replace CFBundleShortVersionString -string "$version" "$contents/Info.plist"
# Preserve the game's release number and distinguish local port revisions.
port=$(plutil -extract TideIsleMacVersion raw "$contents/Info.plist")
plutil -replace CFBundleVersion -string "${version#0.}.${port//./}" "$contents/Info.plist"
plutil -replace NSHumanReadableCopyright -string "黑山大叔 · Tide Isle · $license" "$contents/Info.plist"
plutil -lint "$contents/Info.plist"
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" assets/icon/island.png --out "$icons/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z "$double" "$double" assets/icon/island.png --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$res/AppIcon.icns"
cp LICENSE THIRD_PARTY.md assets/OFL.txt "$res/"
for engine in macroquad miniquad; do
    mkdir -p "$res/vendor/$engine"
    cp "vendor/$engine/LICENSE-MIT" "vendor/$engine/LICENSE-APACHE" "$res/vendor/$engine/"
done
if [[ $identity == - ]]; then
    codesign --force --sign - --timestamp=none "$app"
else
    codesign --force --options runtime --timestamp --sign "$identity" "$app"
fi
lipo -archs "$exe"
codesign --verify --strict "$app"
echo "$app"
