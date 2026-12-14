# Stage 1: Build the Rust Binary
FROM rust:latest as builder
WORKDIR /usr/src/aura
COPY . .
RUN cargo build --release

# Stage 2: Minimal Runtime Container
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /usr/src/aura/target/release/aura_network /usr/local/bin/aura_network
EXPOSE 3000
CMD ["aura_network"]
