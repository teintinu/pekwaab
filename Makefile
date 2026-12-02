.PHONY: help fmt lint test run wasm wasm-install web-install web-dev web-build check

help:
	@echo "make run          start the backend on :8080"
	@echo "make test         cargo test --workspace"
	@echo "make fmt lint     formatting and clippy (CI gates)"
	@echo "make web-dev      Vite dev server on :5173"
	@echo "make check        fmt + lint + test + web build"

fmt:
	cargo fmt --all --check

lint:
	cargo clippy --workspace --all-targets -- -D warnings

test:
	cargo test --workspace

run:
	cargo run -p pekwaab-app

wasm-install:
	cargo install wasm-bindgen-cli --version 0.2.130 --root .tools

wasm:
	wasm-pack build crates/domain-wasm --target web --out-dir pkg --out-name pekwaab_domain --mode no-install
	rm -rf web/src/wasm && cp -R crates/domain-wasm/pkg web/src/wasm

web-install:
	cd web && pnpm install

web-dev:
	cd web && pnpm dev

web-build:
	cd web && pnpm build

check: fmt lint test web-build
