# rustup installs the version rust-toolchain.toml pins.
FROM rust:alpine AS build
RUN apk add --no-cache musl-dev
WORKDIR /src
COPY rust-toolchain.toml .
COPY deploy/funnelbot/Cargo.toml deploy/funnelbot/Cargo.lock ./
COPY deploy/funnelbot/src src
RUN cargo build --release --locked

# docker compose, to reload Caddy and read the clubs' logs; tini forwards the stop signal.
FROM docker:28-cli
RUN apk add --no-cache tini
COPY --from=build /src/target/release/funnelbot /usr/local/bin/funnelbot
ENTRYPOINT ["tini", "--", "funnelbot"]
