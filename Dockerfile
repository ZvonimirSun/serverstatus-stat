# Stage 1: Build Nuxt SSG static frontend (arch-independent, run natively on BUILDPLATFORM)
FROM --platform=$BUILDPLATFORM node:24-alpine AS frontend-builder
WORKDIR /app/frontend
RUN corepack enable
COPY frontend/package.json frontend/pnpm-workspace.yaml frontend/pnpm-lock.yaml* ./
RUN pnpm install --frozen-lockfile || pnpm install
COPY frontend/ ./
RUN pnpm generate

# Stage 2: Build Rust backend (bundled SQLite + rustls)
FROM rust:1-bookworm AS backend-builder
WORKDIR /app/backend
COPY backend/Cargo.toml backend/Cargo.lock* ./
RUN mkdir -p src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src
COPY backend/src ./src
RUN touch src/main.rs && cargo build --release

# Stage 3: Minimal runtime image (Single-container mode)
FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app

COPY --from=backend-builder /app/backend/target/release/serverstatus-stat /app/serverstatus-stat
COPY --from=frontend-builder /app/frontend/.output/public /app/public

ENV STAT_UPSTREAM_URL="http://127.0.0.1:8081/json/stats.json" \
    STAT_POLL_INTERVAL="15" \
    STAT_RAW_WRITE_INTERVAL="15" \
    STAT_RETENTION_RAW_HOURS="48" \
    STAT_RETENTION_ROLLUP_DAYS="30" \
    STAT_BIND_ADDR="0.0.0.0:8080" \
    STAT_CORS_ORIGIN="*"

VOLUME ["/app/data"]
EXPOSE 8080

ENTRYPOINT ["/app/serverstatus-stat"]
