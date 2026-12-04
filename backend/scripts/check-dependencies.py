#!/usr/bin/env python3
"""Dependency rule for the Rust workspace.

AGENTS.md (clean-architecture addendum) requires a dependency-rule check per
stack. Each crate may depend only on the crates listed for its layer; extending
a list is a deliberate architecture change and must happen in the PR that needs
it, never silently.

Run from the repository root or the backend directory:

    python3 backend/scripts/check-dependencies.py
"""

from __future__ import annotations

import sys
import tomllib
from pathlib import Path

CRATES_DIR = Path(__file__).resolve().parent.parent / "crates"

# Layer -> allowed direct dependencies. `dev-dependencies` are not restricted:
# tests may use extra crates without leaking them into the layer.
ALLOWED: dict[str, set[str]] = {
    # Entities and use cases: standard library only.
    "pekwaab-domain": set(),
    # Application services: the domain plus the delivery primitives it needs.
    "pekwaab-services": {
        "pekwaab-domain",
        "axum",
        "futures-util",
        "serde",
        "serde_json",
        "tokio",
        "tower",
    },
    # Adapters: the domain plus the I/O libraries that implement the ports.
    "pekwaab-adapters": {
        "pekwaab-domain",
        "base64",
        "ed25519-dalek",
        "hex",
        "jsonwebtoken",
        "openidconnect",
        "rand",
        "reqwest",
        "rust-s3",
        "serde",
        "serde_json",
        "sha2",
    },
    # Composition root: wires every layer together.
    "pekwaab-app": {
        "pekwaab-adapters",
        "pekwaab-domain",
        "pekwaab-services",
        "axum",
        "serde_json",
        "tokio",
    },
}


def crate_dependencies(manifest: Path) -> tuple[str, set[str]]:
    data = tomllib.loads(manifest.read_text())
    name = data["package"]["name"]
    return name, set(data.get("dependencies", {}))


def main() -> int:
    failures: list[str] = []
    seen: set[str] = set()

    for manifest in sorted(CRATES_DIR.glob("*/Cargo.toml")):
        name, dependencies = crate_dependencies(manifest)
        seen.add(name)
        if name not in ALLOWED:
            failures.append(f"{name}: no layer rule; add it to ALLOWED")
            continue
        extra = dependencies - ALLOWED[name]
        if extra:
            failures.append(
                f"{name}: depends on {sorted(extra)}, outside the layer allowlist"
            )

    for name in sorted(set(ALLOWED) - seen):
        failures.append(f"{name}: listed in ALLOWED but no crate/mCargo.toml found")

    if failures:
        print("DEPENDENCY RULE FAILED", file=sys.stderr)
        for failure in failures:
            print(f"  - {failure}", file=sys.stderr)
        return 1

    print(f"dependency rule ok: {len(seen)} crates")
    return 0


if __name__ == "__main__":
    sys.exit(main())
