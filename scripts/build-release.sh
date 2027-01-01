#!/bin/bash
# Builds Doom Redux for distribution: Developer ID signed, notarized and stapled, inside a
# notarized and stapled DMG, so it opens on any Mac without Gatekeeper warnings.
#
#   scripts/build-release.sh [VERSION]
#
# Notarization credentials come from NOTARY_APPLE_ID / NOTARY_PASSWORD (an app-specific password)
# / NOTARY_TEAM_ID, or from a notarytool keychain profile named in NOTARY_PROFILE.
# Output: dist/Doom-Redux.dmg and its .sha256. The name has no version in it so that the README can link
# to the latest release's file.
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="${1:-$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -1)}"
if [[ -n "${NOTARY_APPLE_ID:-}" ]]; then
  NOTARY_AUTH=(--apple-id "$NOTARY_APPLE_ID" --password "$NOTARY_PASSWORD" --team-id "$NOTARY_TEAM_ID")
elif [[ -n "${NOTARY_PROFILE:-}" ]]; then
  NOTARY_AUTH=(--keychain-profile "$NOTARY_PROFILE")
else
  echo "Set NOTARY_APPLE_ID/NOTARY_PASSWORD/NOTARY_TEAM_ID or NOTARY_PROFILE" >&2
  exit 2
fi
IDENTITY="$(security find-identity -v -p codesigning | awk -F'"' '/Developer ID Application/ {print $2; exit}')"
[[ -n "$IDENTITY" ]] || { echo "No Developer ID Application certificate in the keychain" >&2; exit 2; }

WORK="$(mktemp -d)"
trap 'rm -rf "${WORK:?}"' EXIT
APP="dist/Doom Redux.app"
DMG="dist/Doom-Redux.dmg"

scripts/bundle.sh "$VERSION"
codesign --force --options runtime --timestamp --sign "$IDENTITY" "$APP"
codesign --verify --deep --strict --verbose=2 "$APP"

# Submits to Apple's notary service and waits; on anything but Accepted, prints Apple's log and fails.
notarize() {
  local result id status
  result="$(xcrun notarytool submit "$1" "${NOTARY_AUTH[@]}" --wait --output-format json)"
  echo "$result"
  id="$(plutil -extract id raw - <<<"$result")"
  status="$(plutil -extract status raw - <<<"$result")"
  if [[ "$status" != "Accepted" ]]; then
    echo "Notarization of $1 came back $status. Apple's log:" >&2
    xcrun notarytool log "$id" "${NOTARY_AUTH[@]}" >&2 || true
    exit 1
  fi
}

echo "Notarizing the app…"
ditto -c -k --keepParent "$APP" "$WORK/app.zip"
notarize "$WORK/app.zip"
xcrun stapler staple "$APP"
xcrun stapler validate "$APP"

echo "Building the DMG…"
mkdir -p "$WORK/dmg"
ditto "$APP" "$WORK/dmg/Doom Redux.app"
ln -s /Applications "$WORK/dmg/Applications"
hdiutil create -volname "Doom Redux $VERSION" -srcfolder "$WORK/dmg" -fs HFS+ -format UDZO -ov "$DMG"
codesign --force --sign "$IDENTITY" --timestamp "$DMG"

echo "Notarizing the DMG…"
notarize "$DMG"
xcrun stapler staple "$DMG"
xcrun stapler validate "$DMG"
spctl --assess --type open --context context:primary-signature --verbose=2 "$DMG"
spctl --assess --type execute --verbose=2 "$APP"

(cd dist && shasum -a 256 "$(basename "$DMG")" > "$(basename "$DMG").sha256")
echo "$DMG"
