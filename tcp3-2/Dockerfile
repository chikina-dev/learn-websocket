FROM rust:1.94-bookworm AS build
WORKDIR /app
COPY tcp5/ tcp5/
COPY tcp3-2/ tcp3-2/
WORKDIR /app/tcp3-2
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends net-tools dnsmasq-base
COPY tcp3-2/dnsmasq.conf /etc/tcp3-2-dns.conf
COPY --from=build /app/tcp3-2/target/release/server /app/tcp3-2/target/release/client /app/tcp3-2/target/release/proxy /usr/local/bin/
