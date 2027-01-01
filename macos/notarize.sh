#!/bin/bash
# External submission is a separate, explicit step. Never accepts a password.
set -euo pipefail
if [[ $# -ne 3 || $1 != --submit || -z $3 || $2 != *-DeveloperID.dmg ]]; then
    echo 'Usage: notarize.sh --submit /path/to/*-DeveloperID.dmg KEYCHAIN_PROFILE_NAME' >&2
    exit 2
fi
image=$2
hdiutil verify -quiet "$image"
codesign --verify --strict "$image"
codesign -dv --verbose=4 "$image" 2>&1 | grep '^Authority=Developer ID Application: '
xcrun notarytool submit "$image" --keychain-profile "$3" --wait --output-format json |
    plutil -extract status raw -o - - | grep -x Accepted
xcrun stapler staple "$image"
xcrun stapler validate "$image"
spctl --assess --type open --context context:primary-signature --verbose=2 "$image"
shasum -a 256 "$image"
