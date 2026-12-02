#!/usr/bin/env bash
# Builds a release APK/AAB. Signing is opt-in through PEKWAAB_KEYSTORE* variables.
#
#   export PEKWAAB_KEYSTORE="$HOME/.config/pekwaab/release.keystore"
#   export PEKWAAB_KEYSTORE_PASSWORD=...
#   export PEKWAAB_KEY_ALIAS=pekwaab
#   export PEKWAAB_KEY_PASSWORD=...
#   scripts/build-android-release.sh
set -euo pipefail
cd "$(dirname "$0")/.."

export JAVA_HOME="${JAVA_HOME:-/Users/teintinu/dsv/organicmaps/plans/ev/.toolchain/jdk/Contents/Home}"
export ANDROID_HOME="${ANDROID_HOME:-/Users/teintinu/dsv/organicmaps/plans/ev/.toolchain/sdk}"
export ANDROID_USER_HOME="${ANDROID_USER_HOME:-/tmp/pekwaab-android-home}"
export GRADLE_USER_HOME="${GRADLE_USER_HOME:-/Users/teintinu/dsv/organicmaps/plans/ev/.toolchain/gradle-home}"

if [[ -z "${PEKWAAB_KEYSTORE:-}" ]]; then
  echo "warning: PEKWAAB_KEYSTORE is not set; the APK/AAB will be unsigned." >&2
fi

cd android
VERSION_NAME=${PEKWAAB_VERSION_NAME:-0.0.1}
VERSION_CODE=${PEKWAAB_VERSION_CODE:-1}
API_BASE_URL=${PEKWAAB_API_BASE_URL:-https://app.pekwaab.com}
./gradlew :app:assembleRelease :app:bundleRelease \
  -Ppekwaab.versionName="$VERSION_NAME" \
  -Ppekwaab.versionCode="$VERSION_CODE" \
  -Ppekwaab.apiBaseUrl="$API_BASE_URL"
echo
echo "APK: app/build/outputs/apk/release/"
echo "AAB: app/build/outputs/bundle/release/"
