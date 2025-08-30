# Stage 1: Build
FROM rust:latest as builder
WORKDIR /usr/src/app
COPY . .
RUN cargo build --release

# Stage 2: Runtime
FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /usr/src/app/target/release/publisher /app/
CMD ["./publisher"]
