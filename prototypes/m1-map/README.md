# M1 map prototype (disposable)

Prototype for the M1 slice of Story #10: a fullscreen map with a simulated
vehicle, follow mode, speed/heading readout, drive/walk modes and a night style.

Fakes only: the vehicle follows a fixture route and the map uses an inline style
(no tiles, no server, no network).

## Run

```bash
bun install
bun run dev        # http://localhost:5173
bun run build
bunx playwright install chromium
bun run test       # Playwright
```

## Covered scenarios

- The map and the vehicle render with a live speed/heading readout.
- Switching drive/walk updates the simulation speed and the readout.
- Pause freezes the vehicle; resume continues.
- Follow and night toggles flip state and the night class.

This prototype never enters `apps/web` (D9); the implementation Tasks are
created only after the PO approves it.
