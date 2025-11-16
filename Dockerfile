# Build stage
FROM rust:slim AS builder

WORKDIR /app

# Copy manifests
# COPY Cargo.toml Cargo.lock ./

# Create a dummy main.rs to build dependencies
# RUN mkdir src && \
#   echo "fn main() {}" > src/main.rs && \
#   cargo build --release && \
#   rm -rf src

# Copy source code
# COPY src ./src

COPY . .

# Build the actual application
RUN cargo build --release

# Runtime stage
FROM debian:latest

# RUN apt-get update && \
#   apt-get install -y ca-certificates && \
#   rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the binary from builder
COPY --from=builder /app/target/release/pdf-worker ./pdf-worker

CMD ["./pdf-worker"]
