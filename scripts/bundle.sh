#!/bin/bash
# Builds "dist/Doom Redux.app" for Apple silicon, unsigned.
#
#   scripts/bundle.sh [VERSION]
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="${1:-$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)}"
TARGET=aarch64-apple-darwin
APP="dist/Doom Redux.app"

cargo build --release --locked --target "$TARGET"

rm -rf "dist/Doom Redux.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources/wads"
cp "target/$TARGET/release/doom-redux" "$APP/Contents/MacOS/"
cp assets/icon.icns LICENSE "$APP/Contents/Resources/"
cp wads/doom1.wad "$APP/Contents/Resources/wads/"
cp scripts/Info.plist "$APP/Contents/Info.plist"
plutil -replace CFBundleShortVersionString -string "$VERSION" "$APP/Contents/Info.plist"
plutil -replace CFBundleVersion -string "${BUILD_NUMBER:-1}" "$APP/Contents/Info.plist"
plutil -lint -s "$APP/Contents/Info.plist"

# Everything it loads must come with macOS.
if otool -L "$APP/Contents/MacOS/doom-redux" | tail -n +2 | grep -vE '^[[:space:]]+(/usr/lib/|/System/Library/)'; then
  echo "The program needs a library that other Macs do not have" >&2
  exit 1
fi
echo "$APP"
