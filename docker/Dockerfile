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

ARG VERSION
ENV PYBALL_VERSION=${VERSION}

WORKDIR /src
COPY core/Cargo.toml core/Cargo.lock core/
COPY core/src core/src
COPY core/assets core/assets
COPY core/lang core/lang
COPY web web
COPY core/templates core/templates
COPY plugins/openapi.json plugins/openapi.json
RUN cd core && cargo build --release --locked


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

# --- telegram: the bundled telegram plugin, in its own venv ---
# Same Python as base, so the venv runs there unchanged.
FROM python:3.12.13-slim-trixie AS telegram

RUN pip install uv --no-cache-dir

WORKDIR /src
COPY clients/pyball-client-py clients/pyball-client-py
COPY plugins/telegram plugins/telegram
RUN cd plugins/telegram \
    && UV_PROJECT_ENVIRONMENT=/opt/telegram uv sync --locked --no-dev --no-editable


# --- pyball: the PyBall image, its bundled plugins included ---
# Python only for the telegram plugin's venv; its locales let the plugin sort and format
# dates in the club's language, and the emoji font draws the stats image's emoji.
FROM python:3.12.13-slim-trixie AS pyball

ENV HOME=/tmp

ARG DEBIAN_FRONTEND=noninteractive

RUN apt-get update && apt-get install --no-install-recommends -y \
    locales \
    fonts-noto-color-emoji \
    && rm -rf /var/lib/apt/lists/* \
    && localedef -i en_US -c -f UTF-8 -A /usr/share/locale/locale.alias en_US.UTF-8 \
    && localedef -i es_ES -c -f UTF-8 -A /usr/share/locale/locale.alias es_ES.UTF-8 \
    && groupadd -r pyballgroup && useradd -r -g pyballgroup pyballuser

# Bundled plugins go outside /pyball/plugins, which the workspace mounts over.
COPY --from=core /src/core/target/release/pyball /usr/local/bin/pyball
COPY --from=siesta /src/plugins/siesta/target/release/siesta /usr/local/bin/siesta
COPY --from=activity /src/plugins/activity/target/release/activity /usr/local/bin/activity
COPY --from=telegram /opt/telegram /opt/telegram
RUN ln -s /opt/telegram/bin/telegram /usr/local/bin/telegram

COPY docker/entrypoint.sh /usr/local/bin/entrypoint.sh

WORKDIR /pyball
RUN chown -R pyballuser:pyballgroup /pyball

# Starts as root so the entrypoint can fix the volume's owner, then drops to pyballuser.
ENTRYPOINT ["entrypoint.sh"]
