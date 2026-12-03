# TODO

Tracked follow-ups that are intentionally not part of the current alpha screen.

## Live tracker and telemetry details

The live tracker panel and the "Ocultar detalhes" telemetry card were removed from the PWA while the
navigation screen is simplified. Reintroduce them after the driving flow is validated, preferably in a
dedicated "Trip" tab that shows speed, altitude, accuracy, distance, time, energy and the GPS state.
Android/iOS must expose the same tab.

## Vehicle icons and colours

The PWA now lets the driver choose a colour and icon in the vehicle form; each garage vehicle keeps its own style. Android and iPhone must expose the same controls.

Future: allow the driver to upload a vehicle photo (or paste an image URL) and use an LLM/vision model
to generate a matching icon. Keep the original photo local by default and document privacy/retention.

## Unpaved-road avoidance

Route options must offer "Evitar estradas não pavimentadas". It is disabled with the tooltip
"Em desenvolvimento" until a surface dataset is imported into PostGIS and the routing adapter can
honour it. The same disabled state and tooltip must appear on Android and iPhone.

## Route planner UX

- Origin must behave like the destination: search by place name, saved place or coordinates.
- "Usar localização atual" must never be disabled; it requests permission and explains failures.
- With the simulator on, the driver must explicitly pick an origin.
- Stops must be addable, reorderable and removable in all three clients.
- Route options: avoid highways, tolls, ferries, unpaved (disabled for now).
- Portuguese copy uses "Planejar percurso".

## Data and infrastructure

- Replace the pinned GitHub mirror with a versioned S3 object and cache-busting.
- Import real toll plazas (`toll_booth`/`toll_gate`) in the alpha mirror.
- PMTiles/route packs, progressive download and CDN in front of `pekwaab-maps`.
- P2P toll-price exchange with signatures.
- Native libp2p on Android/iOS and js-libp2p in the web client.
- Validate the production image tag/rollout and store artifacts.
