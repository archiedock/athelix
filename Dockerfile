# ============================================
# Multi-stage build for Athelix
# ============================================

# Stage 1: Build
FROM rust:1.75-bookworm AS builder

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Create app directory
WORKDIR /app

# Copy workspace files
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates

# Build dependencies first (cache layer)
RUN mkdir -p ~/.cargo && \
    echo '[profile.release]' > ~/.cargo/config.toml && \
    echo 'opt-level = 3' >> ~/.cargo/config.toml && \
    echo 'lto = true' >> ~/.cargo/config.toml && \
    cargo fetch

# Build the application
RUN cargo build --release --bin athelix-api

# ============================================
# Stage 2: Runtime
# ============================================
FROM debian:bookworm-slim AS runtime

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user
RUN groupadd -r athelix && useradd -r -g athelix athelix

# Copy binary from builder
COPY --from=builder /app/target/release/athelix-api /usr/local/bin/

# Copy static assets (if any)
# COPY --from=builder /app/static /static

# Create data directory
RUN mkdir -p /data /var/log/athelix && chown -R athelix:athelix /data /var/log/athelix

# Switch to non-root user
USER athelix

# Set environment variables
ENV RUST_LOG=info \
    RUST_BACKTRACE=1 \
    PORT=3000

# Expose port
EXPOSE 3000

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:3000/health || exit 1

# Run the application
CMD ["athelix-api"]
