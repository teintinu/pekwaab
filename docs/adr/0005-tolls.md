# ADR 0005 — Tolls and prices along the route

Status: proposed.

## Context

Routes need toll plazas and prices, editable by the community without a paid API, while still allowing
paid providers for fresh/authoritative prices.

## Decision

1. Domain: `TollPlaza` (id, name, location, operator, currency, price table per vehicle category and
   axle count, last verified at) and `EstimateTolls` (plazas within the route corridor, ordered, total
   in the vehicle's category/currency).
2. Storage: a `toll_plazas` table in the same PostGIS database, with `osm_id`/operator keys and a price
   table; imports from OSM (`barrier=toll_booth`) plus community edits.
3. Sync: toll records are versioned and gossiped through the libp2p seed/GossipSub topic
   `pekwaab/v1/tolls`; clients merge by `updated_at` and keep the newest verified price per category.
   Offline edits are queued and reconciled like hazard reports.
4. Providers: a `TollProvider` port with the self-hosted database as the default and adapters for paid
   APIs (e.g. a routing provider's toll endpoint). The port returns the same `TollPlaza` records so
   pricing rules stay in the domain.
5. Pricing is informational in v1: no payment integration, no automatic charge. Show currency,
   category, last update and “estimated”.

## Consequences

- Community prices can be stale; show timestamps and let users confirm/flag.
- Currency conversion is out of scope; totals stay in the route's currency.
- Paid API credentials stay in the provider adapter, never in the domain.
