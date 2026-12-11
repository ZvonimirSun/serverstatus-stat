# Pure backend Docker image (for unified Nginx/Caddy proxy + static frontend deployment)
FROM rust:1-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock* ./
RUN mkdir -p src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src
COPY src ./src
RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/serverstatus-stat /app/serverstatus-stat

ENV STAT_UPSTREAM_URL="http://127.0.0.1:8081/json/stats.json" \
    STAT_POLL_INTERVAL="15" \
    STAT_RAW_WRITE_INTERVAL="15" \
    STAT_DB_PATH="/data/stat.db" \
    STAT_RETENTION_RAW_HOURS="48" \
    STAT_RETENTION_ROLLUP_DAYS="30" \
    STAT_BIND_ADDR="0.0.0.0:8080" \
    STAT_CORS_ORIGIN="*"

VOLUME ["/data"]
EXPOSE 8080

ENTRYPOINT ["/app/serverstatus-stat"]
