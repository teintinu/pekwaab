# Rule registry

Each rule is a stable row. A rule that exists in more than one runtime must have a fixture and a
binding in every runtime that implements it.

| Field | Meaning |
|---|---|
| `id` | `M<milestone>-<AREA>-<NNN>`, never reused |
| `rule` | one sentence, imperative |
| `scope` | `shared` (all clients + backend), `client` (PWA/Android/iOS), `server` (backend only) |
| `runtimes` | `rust`, `ts`, `kotlin`, `swift` |
| `fixture` | `spec/fixtures/<id>/<case>.json` |
| `decision` | owner decision or requirement ID |
| `status` | `draft`, `approved`, `implemented` |

Rules with `scope: server` still belong here for traceability, but only the Rust runtime binds them;
clients call the API and cache the result.

## Adding a rule

1. Add a row to the milestone file.
2. Add the fixture(s).
3. Add the domain test and the fixture runner binding in each runtime.
4. Run `bun run spec:verify`.
5. Stop for owner approval of the spec + domain packet.

Do not add a rule that only a UI adapter needs. Adapter behavior (a tap, a scroll) is not a business
rule and does not belong here.
