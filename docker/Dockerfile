# Copyright (c) 2026 Luis Liñán
#
# Permission is hereby granted, free of charge, to any person obtaining a copy
# of this software and associated documentation files (the "Software"), to deal
# in the Software without restriction, including without limitation the rights
# to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
# copies of the Software, and to permit persons to whom the Software is
# furnished to do so, subject to the following conditions:
#
# The above copyright notice and this permission notice shall be included in all
# copies or substantial portions of the Software.
#
# THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
# IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
# FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
# AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
# LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
# OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
# SOFTWARE.

# --- core: the PyBall core, a static (musl) binary with web/ built in ---
# Same Rust version as core/rust-toolchain.toml.
FROM rust:1.97-alpine AS core

RUN apk add --no-cache musl-dev

WORKDIR /src

# Dependencies first: this layer only changes with the manifest and lockfile.
COPY core/Cargo.toml core/Cargo.lock core/
RUN mkdir core/src && touch core/src/lib.rs && echo "fn main() {}" > core/src/main.rs \
    && cd core && cargo build --release --locked

COPY core/src core/src
COPY core/assets core/assets
COPY core/lang core/lang
COPY web web
COPY core/templates core/templates
COPY plugins/openapi.json plugins/openapi.json

# The version changes on every commit, so it comes last. The touch makes cargo rebuild the
# crate over the empty one built above.
ARG VERSION
ENV PYBALL_VERSION=${VERSION}
RUN touch core/src/lib.rs core/src/main.rs && cd core && cargo build --release --locked


# --- siesta: the bundled siesta plugin, a static (musl) binary ---
# Same Rust version as plugins/siesta/rust-toolchain.toml.
FROM rust:1.97-alpine AS siesta

RUN apk add --no-cache musl-dev

WORKDIR /src
COPY clients/pyball-client-rs/Cargo.toml clients/pyball-client-rs/
COPY clients/pyball-client-rs/src clients/pyball-client-rs/src
COPY plugins/siesta/Cargo.toml plugins/siesta/Cargo.lock plugins/siesta/
COPY plugins/siesta/src plugins/siesta/src
RUN cd plugins/siesta && cargo build --release --locked


# --- activity: the bundled activity feed plugin, a static (musl) binary ---
# Same Rust version as plugins/activity/rust-toolchain.toml.
FROM rust:1.97-alpine AS activity

RUN apk add --no-cache musl-dev

WORKDIR /src
COPY clients/pyball-client-rs/Cargo.toml clients/pyball-client-rs/
COPY clients/pyball-client-rs/src clients/pyball-client-rs/src
COPY plugins/activity/Cargo.toml plugins/activity/Cargo.lock plugins/activity/
COPY plugins/activity/src plugins/activity/src
RUN cd plugins/activity && cargo build --release --locked

# --- telegram: the bundled telegram plugin, a static (musl) binary ---
# Same Rust version as plugins/telegram/rust-toolchain.toml.
FROM rust:1.97-alpine AS telegram

RUN apk add --no-cache musl-dev

WORKDIR /src
COPY clients/pyball-client-rs/Cargo.toml clients/pyball-client-rs/
COPY clients/pyball-client-rs/src clients/pyball-client-rs/src
COPY plugins/telegram/Cargo.toml plugins/telegram/Cargo.lock plugins/telegram/
COPY plugins/telegram/src plugins/telegram/src
RUN cd plugins/telegram && cargo build --release --locked


# --- pyball: the PyBall image, its bundled plugins included ---
# Every binary is static; setpriv drops root in the entrypoint, the emoji font draws the
# stats image's emoji and fontconfig tells the core where fonts are.
FROM alpine:3.24 AS pyball

ENV HOME=/tmp

RUN apk add --no-cache fontconfig font-noto-emoji setpriv \
    && addgroup -S pyballgroup && adduser -S -H -D -G pyballgroup pyballuser

# Bundled plugins go outside /pyball/plugins, which the workspace mounts over.
COPY --from=core /src/core/target/release/pyball /usr/local/bin/pyball
COPY --from=siesta /src/plugins/siesta/target/release/siesta /usr/local/bin/siesta
COPY --from=activity /src/plugins/activity/target/release/activity /usr/local/bin/activity
COPY --from=telegram /src/plugins/telegram/target/release/telegram /usr/local/bin/telegram

COPY docker/entrypoint.sh /usr/local/bin/entrypoint.sh

WORKDIR /pyball
RUN chown -R pyballuser:pyballgroup /pyball

# Starts as root so the entrypoint can fix the volume's owner, then drops to pyballuser.
ENTRYPOINT ["entrypoint.sh"]
