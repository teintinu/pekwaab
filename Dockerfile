# Build the single Pekwaab binary, then run it with a role per container.
FROM rust:1.99-slim-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --release --locked -p pekwaab-app

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --create-home --uid 10001 pekwaab
COPY --from=builder /app/target/release/pekwaab /usr/local/bin/pekwaab
USER pekwaab
EXPOSE 8080 8081 8082 8083 8084
ENTRYPOINT ["pekwaab"]
