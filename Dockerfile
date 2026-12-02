# Build stage
FROM rust:1.100.1 AS builder

WORKDIR /app

# Copy manifests
COPY Cargo.toml Cargo.lock ./

# Create dummy source for dependency caching
RUN mkdir src && echo "fn main() {}" > src/main.rs

# Build dependencies only
RUN cargo build --release && rm -rf src

# Copy actual source code
COPY src ./src
COPY migrations ./migrations

# Build the application
RUN touch src/main.rs && cargo build --release

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    curl \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the binary and migrations from builder
COPY --from=builder /app/target/release/axum-api .
COPY --from=builder /app/migrations ./migrations

# Run as non-root user
RUN useradd -r -s /bin/false appuser
USER appuser

EXPOSE 3000

CMD ["./axum-api"]
