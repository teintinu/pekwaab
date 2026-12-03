# Fixtures

One folder per rule ID, one JSON file per case. The fixture is the executable form of a rule in
`spec/behavior/`.

## Schema

```json
{
  "rule": "M1-UNITS-001",
  "case": "km-to-mi",
  "scope": "client",
  "input": {
    "value": 12.4,
    "from": "km",
    "to": "mi"
  },
  "expected": {
    "value": 7.705,
    "tolerance": 0.001
  },
  "notes": "Optional human note; ignored by runners."
}
```

## Rules

- `rule` and `case` are required and stable. Renaming a case breaks traceability.
- `input` contains only explicit values; no `now`, no `random`, no locale default. Pass a timestamp or
  a seed when the rule needs one.
- `expected` is compared as a value. Floating-point values use an explicit absolute or relative
  `tolerance`; integers and strings are exact.
- A rule that returns an error uses `"expected": {"error": "Validation"}` with the domain error name.
- Use canonical units in input and expected; display conversion is a separate rule.
- No secret, credential, personal data or precise private location.
- Keep fixtures small: one behavior per file, 2-8 cases per rule.

## Running

The runner in each runtime reads the same files. `bun run spec:verify` runs all bound runtimes and
writes `artifacts/spec/verify.json`. A runtime with no binding for a rule it claims to implement fails.
