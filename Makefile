.PHONY: help fmt lint test run smoke demo wasm wasm-install web-install web-dev web-build check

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

smoke:
	BASE=$${BASE:-http://127.0.0.1:8080} ./scripts/smoke.sh

demo:
	docker compose up --build -d
	@echo "waiting for the gateway…"
	@for i in $$(seq 1 30); do curl -fsS http://127.0.0.1:8080/health >/dev/null 2>&1 && break; sleep 2; done
	BASE=http://127.0.0.1:8080 ./scripts/smoke.sh
	@echo "web: http://localhost:3000  api: http://localhost:8080"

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
