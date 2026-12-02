# pekwaab-obd2

`pekwaab-obd2` is the Pekwaab adapter for OBD-II over Bluetooth. It speaks the
ELM327 command set, cleans the adapter's response framing, parses the standard
emission-related PIDs and exposes typed telemetry to the services layer.

The crate is deliberately **business-rule free**: it knows bytes, frames and
unit conversions; it knows nothing about trips, energy estimates or vehicle
profiles. The services layer maps [`TelemetrySample`] into domain entities.

- Crate name: `pekwaab-obd2`
- Version: `0.0.1`
- Edition: 2021
- Dependencies: `async-trait`, `thiserror` (dev: `tokio` for tests)
- No platform BLE library is linked. The `Transport` seam is implemented by the
  Android/iOS/desktop layers and injected into the client.

## API surface

| Item | Purpose |
|---|---|
| `Transport` | Async byte link: `write(&[u8])`, `read(&mut [u8])`, plus a provided `send(&str) -> Result<String>` that writes the command, waits for the `>` prompt and returns the raw text. |
| `MockTransport` | Canned responses keyed by command, consumed FIFO; supports exact raw bytes to simulate a missing prompt (`Error::Timeout`) or an unexpected command. |
| `Elm327Client<T: Transport>` | `initialize`, `query`, `query_pid`, typed PID accessors, `stored_dtcs`, `vin`, `query_manufacturer_pid(s)`, `sample`. |
| `Pid` / `ManufacturerPid` | `{ mode, code, name, formula }` description of a vehicle-specific PID. |
| `ManufacturerPids` | Ordered list of `Pid` values; unanswered PIDs are skipped when polled. |
| `Formula` | `U8 { scale, offset }` and `U16 { scale, offset }` linear decoders. |
| `MonitorStatus` | `mil_on` and `dtc_count` from `0101`. |
| `TelemetrySample` | `speed_kmh`, `rpm`, `coolant_c`, `fuel_percent`, `soc_percent: Option<f64>`, `voltage`, `vin: Option<String>`, `dtcs: Vec<String>`. |
| `Error` | `Transport(String)`, `Timeout`, `NoData`, `Malformed(String)`, `UnsupportedPid(String)`. |

`Elm327Client::initialize` sends `ATZ`, `ATE0`, `ATL0`, `ATSP0` and is idempotent.
`ATZ` completes before the next command because the transport waits for the
prompt, so the client does not need a sleep. Other methods can be used without
initialization (the parser strips the echo), but initializing is recommended.

`sample()` is strict about the five core gauges (`010D`, `010C`, `0105`, `012F`,
`0142`): a vehicle that answers `NO DATA` for one of them makes it return
`Error::NoData`. VIN and DTCs are best effort, and `soc_percent` stays `None`
unless a manufacturer PID is registered with `set_soc_pid`. Callers that need
partial telemetry from a vehicle without all five PIDs can query the individual
accessors.

## Standard PIDs and formulas

`A` is the first data byte after the positive-response echo, `B` the second.

| Request | Quantity | Formula | Rust accessor |
|---|---|---|---|
| `010C` | Engine speed | `(A * 256 + B) / 4` RPM | `engine_rpm()` |
| `010D` | Vehicle speed | `A` km/h | `vehicle_speed_kmh()` |
| `0105` | Engine coolant temperature | `A - 40` °C | `coolant_c()` |
| `012F` | Fuel level | `A * 100 / 255` % | `fuel_level_percent()` |
| `010F` | Intake air temperature | `A - 40` °C | `intake_air_c()` |
| `0142` | Control module voltage | `(A * 256 + B) / 1000` V | `control_module_voltage()` |
| `0101` | Monitor status | bit 7 of `A` = MIL on; bits 6..0 = stored DTC count | `monitor_status()` |
| `03` | Stored DTCs | 2 bytes per DTC: letter from bits 7-6 of `A`, digit 1 from bits 5-4, digit 2 from bits 3-0, then `B` as two hex digits (e.g. `01 33` → `P0133`) | `stored_dtcs()` |
| `0902` | VIN | 17 ASCII characters reassembled from the mode `09` multi-frame response | `vin()` |

### Response handling details

- `SEARCHING...` is removed even when the adapter glues it to the data line.
- The command echo is removed (case- and space-insensitive).
- The `>` prompt is consumed by `Transport::send`; the parser tolerates a stray prompt.
- `NO DATA` → `Error::NoData`; `?` → `Error::UnsupportedPid`.
- `UNABLE TO CONNECT`, `CAN ERROR`, `BUS ERROR`, `BUS INIT: ...ERROR`,
  `DATA ERROR`, `FB ERROR`, `RX ERROR`, `BUFFER FULL` and `STOPPED` →
  `Error::Transport`.
- Header output must be off (`ATH0`, the default). The parser accepts plain hex
  lines, lowercase hex, spaces, and ELM327 numbered multi-frame lines such as
  `0: 49 02 01 ...` with an optional `014`-style length line.

### Mode 03 ambiguity

The CAN (ISO 15765-4) form of a mode `03` response starts with a DTC-count byte;
the older ISO 9141/KWP form starts directly with the first DTC. The client
queries `0101` first and uses its DTC count to choose the layout, and reads the
current protocol with `ATDPN` once per link to prefer the right interpretation.
For example, `43 01 33 00 00 00 00` with count 1 is the legacy `P0133`, while
`43 01 01 33 00 00 00` is the CAN form of the same code. If `ATDPN` is not
answered, an odd-length block also indicates the count-prefixed CAN layout.
A vehicle reporting zero stored DTCs returns an empty list without a `03`
request.

### VIN

Mode `09` PID `02` is a multi-frame ISO-TP response. The adapter normally prints
the concatenated payload, sometimes as numbered frames. The client picks the
first answering ECU, drops the message-count byte and zero padding, and requires
exactly 17 VIN characters. VIN parsing is best effort: a nonconforming adapter
format yields `Error::Malformed` and `sample()` leaves `vin` as `None`.

## EV state of charge is not a standard PID

**OBD-II does not provide a portably supported standard PID for EV state of
charge (SOC).** Mode `01` battery-related PIDs vary by manufacturer and model
year, many EVs expose SOC only through mode `0x22` identifiers or raw CAN frames,
and some report a "battery remaining" value with a different meaning. A client
that hard-coded one SOC PID would be wrong on most vehicles, so this crate does
not pretend SOC is standard.

Vehicle-specific data is expressed with the extension point:

```rust
use pekwaab_obd2::{Elm327Client, Formula, ManufacturerPids, Pid};

let mut pids = ManufacturerPids::new();
pids.push(Pid::new(
    0x22,
    0xE002,
    "HV battery state of charge",
    Formula::U16 { scale: 0.1, offset: 0.0 },
));
// client.query_manufacturer_pids(&pids).await?;
```

`Pid { mode, code, name, formula }` is aliased as `ManufacturerPid`. Modes
`0x21`/`0x22` transmit a 16-bit PID; other modes use the low byte. The built-in
formulas are linear, which covers the common SOC shapes:

- one byte scaled to 0-100 %, e.g. `Formula::U8 { scale: 100.0 / 255.0, offset: 0.0 }`;
- a big-endian 16-bit word scaled, e.g. `Formula::U16 { scale: 0.1, offset: 0.0 }`.

Community PID lists show the vehicle-specific nature of these values: Hyundai
Kona/Kia e-Niro owners use BMS mode `0x22` identifiers such as `220105` and
vehicle-specific scaling ([example discussion](https://community.home-assistant.io/t/wican-esp32-based-open-source-obd2-obd-ii-vehicle-can-bus-diagnostics-to-wifi-ble-usb-adapter-for-home-assistant-integration/456098/59)),
while Nissan Leaf battery data comes from manufacturer EV-CAN frames rather than
a single standard ELM327 PID. PID numbers, scaling and offsets differ by model
and model year and must be supplied by a vehicle profile, not guessed here.

`Elm327Client::set_soc_pid(pid)` registers the SOC PID used by `sample()`;
`query_manufacturer_pid(&pid)` is the direct read. Non-linear or multi-frame
manufacturer decoders are out of scope for 0.0.1 and should be added as a new
`Formula` variant or a dedicated method.

## Bluetooth transport design note

This crate intentionally has no `BleTransport` implementation and links no
platform BLE library. The `Transport` trait is the seam: keep it portable and
put the native code in the Android (`android/`) and iOS (`ios/`) layers, or in a
JNI/FFI bridge crate that implements `Transport` and passes it to
`Elm327Client::new`.

Both platforms expose an asynchronous, callback-driven pipe; the transport is
responsible for turning that into the trait's async `write`/`read` operations,
serializing commands, enforcing deadlines and surfacing `Error::Timeout`.

### Android

- **Classic Bluetooth (SPP).** Most older ELM327 dongles are Bluetooth 3.0 SPP
  devices. Use `BluetoothAdapter.getRemoteDevice(mac)` and
  `createRfcommSocketToServiceRecord(SPP_UUID)` with the standard SPP UUID
  `00001101-0000-1000-8000-00805F9B34FB`, then treat the socket as a byte stream.
  Requests are `\r`-terminated ASCII; replies end with `>`.
- **BLE.** BLE-only dongles expose a vendor UART GATT service. Scan with
  `BluetoothLeScanner`, connect with `connectGatt`, discover services and find
  the write/notify characteristic pair (common vendor UUIDs include
  `0000FFE0/0000FFE1`, `0000FFF0/0000FFF1`, and the Nordic UART service
  `6E400001-...` / `6E400002-...` (write) / `6E400003-...` (notify)). Enable
  notifications, write the CCCD descriptor `00002902-...`, then collect
  `onCharacteristicChanged` bytes.
- `BluetoothGatt.writeCharacteristic` is asynchronous and only one GATT
  operation may be outstanding. The transport must wait for
  `onCharacteristicWrite` before writing the next MTU-sized chunk (the ELM327
  writes commands in small chunks; default ATT payload is 20 bytes), and it must
  queue reads until `read` is awaited.
- Run callbacks through a channel or `StateFlow` consumed by the async
  transport; do not block the GATT callback thread.
- Reconnection must reset the ELM327 state (it resets on power loss) and call
  `initialize()` again.

### iOS

- **CoreBluetooth has no SPP/RFCOMM API.** A classic Bluetooth ELM327 adapter
  cannot be opened from CoreBluetooth. Classic SPP access requires an MFi-certified
  accessory using the `ExternalAccessory` framework and the accessory's protocol
  string (declared by the vendor, e.g. an `com.otctools.obd2` style string), with
  the corresponding MFi entitlement and App Store review. Many inexpensive
  ELM327 clones are SPP-only and therefore unusable on iPhone; check MFi status
  before promising support.
- **BLE** OBD-II adapters work through CoreBluetooth exactly like the Android
  GATT case: `CBCentralManager` scan/connect, `discoverServices`,
  `discoverCharacteristics`, `setNotifyValue(true)`, then `writeValue` with
  `.withResponse` (chunked to the negotiated MTU) and `didUpdateValueFor`
  callbacks for reads. The same vendor UART characteristics are used.
- Wrap `CBCentralManagerDelegate`/`CBPeripheralDelegate` callbacks in an
  `AsyncStream` or continuation consumed by the transport. Time out scans,
  connections and notification waits explicitly and return `Error::Timeout`.
- Background execution and state restoration need the appropriate
  `UIBackgroundModes` / CoreBluetooth restoration identifiers; that is app-level
  policy, not part of this crate.

### Shared rules for both transports

- Requests are ASCII, `\r`-terminated, and one at a time. The client never
  overlaps commands, but the transport must still reject or queue concurrent
  use.
- Responses are collected until the `>` prompt. The default
  `Transport::send` does that framing on top of `read`/`write`, so a platform
  transport only needs to deliver bytes.
- MTU chunking and GATT write completions belong in the transport; `write`
  receives the whole `AT...\r` or `01XX\r` command.
- A read deadline is mandatory: on expiry return `Error::Timeout`. Reconnect
  after a dropped link and re-run `initialize()`.
- ELM327 clones reset their protocol state on power cycle; do not cache a
  transport across reconnects without reinitializing.

## Tests

```bash
# from the workspace root, once this crate is a member
cargo test -p pekwaab-obd2

# or with the crate's own manifest
cargo test --manifest-path crates/adapters/obd2/Cargo.toml
```

Parsing is unit tested with realistic ELM327 payloads (`src/parse.rs`):
`SEARCHING...`, lowercase hex, spaces, echo, `NO DATA`, `?`, link errors,
multi-ECU answers, multi-frame VIN with and without zero padding, legacy and CAN
DTC layouts, and numbered frames. The public client surface is tested end to end
through `MockTransport` in `tests/elm327_client.rs`, including initialization,
every standard PID, manufacturer PIDs, errors, timeouts, boxed dynamic
transports, and a full `TelemetrySample`.

The crate has self-contained package metadata, so it can also be built
standalone with its own manifest while the workspace root is not listing it yet.
