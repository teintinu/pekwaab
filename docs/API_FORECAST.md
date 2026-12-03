# Trip forecast API (v0.0.1)

The forecast is independent from live energy telemetry: it answers "how far, how long, how much energy
and roughly how much money" before the driver starts.

## Request

`POST /v1/trips/forecast`

```json
{
  "points": [{ "lat": -23.65, "lon": -53.32, "timestamp_ms": 0 }],
  "route_distance_m": 1113000,
  "route_duration_s": 54000
}
```

`points` is the planned route geometry (for altitude/region lookup). `route_distance_m` and
`route_duration_s` come from the routing service. The active vehicle is read from `/v1/vehicle`.

## Response

```json
{
  "distance_m": 1113000,
  "duration_s": 54000,
  "energy": [
    {
      "source": "electric",
      "quantity": 178.1,
      "unit": "kwh",
      "unit_price": 1.39,
      "currency": "BRL",
      "cost_cents": 24756,
      "price_source": "station"
    }
  ],
  "total_cost_cents": 24756,
  "currency": "BRL",
  "unknown": []
}
```

Rules:

- One row per energy source selected in the vehicle profile.
- Electric quantity is kWh; gasoline/ethanol/diesel are liters; CNG is kg.
- Consumption is the vehicle's average per source (per 100 km); if absent, fall back to the legacy
  electric/fuel fields.
- Price resolution: specific station/charger along the route first, then regional average for the
  source and currency.
- `price_source` is `station`, `region` or `unknown`.
- Missing price leaves `cost_cents` null and adds the source to `unknown`; never return zero for an
  unknown price and never sum different currencies.
- No schema migrations before 1.0.0; extend `CREATE TABLE IF NOT EXISTS` and recreate alpha data.

## PostGIS

- `amenities.price_per_unit` (kWh/liter/kg), nullable.
- `region_energy_prices(region_code, source, price_per_unit, unit, currency, updated_ms)`.
- Keep both tables owned by the backend importer; clients only read the API.
