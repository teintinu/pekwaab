#!/usr/bin/env bash
# Archives the iPhone app for TestFlight. Requires an Apple Developer team and signing identities.
#
#   export PEKWAAB_DEVELOPMENT_TEAM=ABCDE12345
#   scripts/archive-ios.sh
set -euo pipefail
cd "$(dirname "$0")/.."

if [[ -z "${PEKWAAB_DEVELOPMENT_TEAM:-}" ]]; then
  echo "PEKWAAB_DEVELOPMENT_TEAM is required (Apple Developer team id)." >&2
  exit 1
fi

cd ios
xcodebuild -project Pekwaab.xcodeproj -scheme Pekwaab \
  -configuration Release -destination 'generic/platform=iOS' \
  -archivePath build/Pekwaab.xcarchive \
  DEVELOPMENT_TEAM="$PEKWAAB_DEVELOPMENT_TEAM" \
  archive

echo "Archive: ios/build/Pekwaab.xcarchive"
echo "Open it in Xcode Organizer to validate and upload to TestFlight."
echo "CarPlay requires Apple's approval of com.apple.developer.carplay-maps for the App ID."
