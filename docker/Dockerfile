# ── STAGE 1: Build the Rust App ──────────────────────────────────────────────
# Using the latest tag ensures sqlx v0.9.0 compiles seamlessly
FROM rust:latest AS builder

WORKDIR /usr/src/app

# Install system dependencies needed for compiling OpenSSL and SQLx drivers
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

# Copy configuration, manifest, and actual source files
COPY Cargo.toml Cargo.lock ./
COPY src ./src

# Build the release binary 
RUN cargo build --release

# ── STAGE 2: Run the App in a Lightweight Container ─────────────────────────
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime SSL packages for database connections
RUN apt-get update && apt-get install -y ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*

# Copy the compiled binary from the builder layer into our runtime layer
COPY --from=builder /usr/src/app/target/release/backend_v1 ./backend_v1

# Expose your application network port
EXPOSE 3000

# Fire up the Neza Property Manager engine
CMD ["./backend_v1"]
