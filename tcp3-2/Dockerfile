FROM rust:1.94-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends net-tools
COPY --from=build /app/target/release/server /app/target/release/client /app/target/release/proxy /usr/local/bin/
