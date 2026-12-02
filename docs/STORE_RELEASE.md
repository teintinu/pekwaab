# Store release and beta channel

## Channels

| Channel | URL / artifact | Update policy |
| --- | --- | --- |
| Alpha | <https://alpha.app.pekwaab.com> | automatic after every backend image build (`deploy-alpha.yml`, needs the `ALPHA_*` secrets) |
| Beta | <https://beta.app.pekwaab.com> | manual promotion (`deploy/k8s-app/beta.yaml`, image `pekwaab-backend:beta`) |
| Production | <https://app.pekwaab.com> | manual |

Beta hosts: `beta.pekwaab.com` (site) and `beta.app.pekwaab.com` (web/API), TLS secret
`pekwaab-beta-tls`, separate namespace `pekwaab-beta` with its own SQLite PVCs.

## Versioning

- `versionCode`/`CURRENT_PROJECT_VERSION` increase on every upload (`2` for the first beta).
- `versionName`/`MARKETING_VERSION`: `0.0.1-beta.1` for beta, `0.0.1` for the validated release.
- The workspace stays at `0.0.1`; only the mobile builds carry the suffix.

## Android

```bash
export PEKWAAB_KEYSTORE="$PWD/.local/release.keystore"
export PEKWAAB_KEYSTORE_PASSWORD=...
export PEKWAAB_KEY_ALIAS=pekwaab
export PEKWAAB_KEY_PASSWORD=...
PEKWAAB_VERSION_NAME=0.0.1-beta.1 \
PEKWAAB_VERSION_CODE=2 \
PEKWAAB_API_BASE_URL=https://beta.app.pekwaab.com \
scripts/build-android-release.sh
```

Upload `app-release.aab` to Play Console → Testing → Internal testing. Play requires:

- an app icon (512×512) and feature graphic (1024×500);
- a privacy policy URL: <https://pekwaab.com/privacy.html>;
- Data safety: location (precise, app functionality, not shared for advertising), device or other IDs
  (random owner id for personal KV), health/fitness not collected, no ads;
- content rating and target audience;
- the signed AAB and the upload key.

Before publishing replace the local test keystore with the Play App Signing upload key.

## iOS

Requires an Apple Developer account, signing certificates and CarPlay entitlement approval
(`com.apple.developer.carplay-maps`).

```bash
export PEKWAAB_DEVELOPMENT_TEAM=ABCDE12345
scripts/archive-ios.sh
```

Then Xcode Organizer → Distribute App → App Store Connect → TestFlight. Set the marketing version to
`0.0.1` and the build number to `2` for the first beta; iOS has no offline map in 0.0.1 (MapKit only).

## Beta promotion checklist

- [ ] Beta certificate `pekwaab-beta-tls` is `True`.
- [ ] `https://beta.app.pekwaab.com/health` reports every service `ok`.
- [ ] Backend image `pekwaab-backend:beta` imported on both nodes.
- [ ] `beta.yaml` applied and all pods ready.
- [ ] Android beta APK/AAB built with the beta API URL and tested.
- [ ] Privacy policy reachable at <https://pekwaab.com/privacy.html>.
- [ ] Store listings, screenshots and data-safety answers ready.
