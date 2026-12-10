FROM rust:1.82-slim AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/signaling-server /usr/local/bin/
EXPOSE 8080
CMD ["signaling-server"]
