# syntax=docker/dockerfile:1.4

# Build stage
FROM rust:1.92-slim AS builder

WORKDIR /app

# Install build dependencies
RUN apt-get update && \
  apt-get install -y --no-install-recommends \
  pkg-config \
  libssl-dev \
  && rm -rf /var/lib/apt/lists/*

# Copy source
COPY Cargo.toml Cargo.lock ./
COPY src ./src

# Build the application with BuildKit caches
RUN --mount=type=cache,target=/usr/local/cargo/registry \
  --mount=type=cache,target=/usr/local/cargo/git \
  --mount=type=cache,target=/app/target \
  cargo build --release --bin mc-item-server && \
  cp target/release/mc-item-server /app/mc-item-server

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies including Mesa for software rendering
RUN apt-get update && \
  apt-get install -y --no-install-recommends \
  ca-certificates \
  libvulkan1 \
  mesa-vulkan-drivers \
  libegl1 \
  libgl1-mesa-dri \
  && rm -rf /var/lib/apt/lists/*

# Create non-root user
RUN useradd -m -u 1000 appuser

WORKDIR /app

# Copy the binary from builder
COPY --from=builder /app/mc-item-server .

# Copy assets
COPY assets ./assets

# Set ownership
RUN chown -R appuser:appuser /app

USER appuser

# Environment variables
ENV ASSETS_PATH=/app/assets
ENV BIND_ADDR=0.0.0.0:3000
ENV RUST_LOG=info

EXPOSE 3000

CMD ["./mc-item-server"]
