SHELL := bash

.PHONY: ci fmt lint test build spec

# Every gate the pipeline runs, in the same order.
ci: fmt lint test build spec

fmt:
	cd backend && cargo fmt --all --check

lint:
	cd backend && cargo clippy --workspace --all-targets -- -D warnings
	bun run lint

test:
	cd backend && cargo test --workspace
	bun test

build:
	cd backend && cargo build --workspace
	bun run build

spec:
	bun run spec:lint
	bun run spec:verify
