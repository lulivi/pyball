#!/usr/bin/env bash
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

# Builds the release archives: cross-compiles the core and the bundled plugins with
# cargo-zigbuild in Docker for the given Linux, Windows and macOS targets (this machine's
# Linux one by default), then writes dist/pyball-<version>-<os>-<arch> as a .zip for
# Windows and a .tar.gz otherwise, with its .sha256. The target `android` is the APK of
# scripts/apk.sh instead. The version is PYBALL_VERSION, or get_app_version.sh's. The
# release targets are the `dist` matrix in .github/workflows/ci.yml.
set -euo pipefail
cd "$(dirname "$0")/.."

IMAGE=ghcr.io/rust-cross/cargo-zigbuild:0.24.1
PLUGINS=(siesta activity telegram)

[[ $# -gt 0 ]] || set -- "$(uname -m)-unknown-linux-musl"
export PYBALL_VERSION="${PYBALL_VERSION:-$(./scripts/get_app_version.sh)}"

# Android needs its NDK and Gradle, not cargo-zigbuild.
cross=()
for target in "$@"; do
  if [[ $target = android ]]; then ./scripts/apk.sh; else cross+=("$target"); fi
done
[[ ${#cross[@]} -gt 0 ]] || exit 0
set -- "${cross[@]}"

# The toolchain rust-toolchain.toml pins starts without the target; it and cargo's downloads
# live in target/, so the container does not fetch them again on every run.
docker run --rm -u "$(id -u):$(id -g)" -e HOME=/tmp \
  -e CARGO_HOME=/io/target/cargo-home -e RUSTUP_HOME=/io/target/rustup-home \
  -e PYBALL_VERSION -e PLUGINS="${PLUGINS[*]}" -v "$PWD":/io -w /io "$IMAGE" bash -euc '
    for crate in core $(printf "plugins/%s " $PLUGINS); do
      (cd "$crate" && rustup target add "$@" &&
        cargo zigbuild --release --locked "${@/#/--target=}")
    done' _ "$@"

for target in "$@"; do
  os=linux exe=''
  case $target in
    *-windows-*) os=windows exe=.exe ;;
    *-apple-darwin) os=macos ;;
  esac
  name=pyball-$PYBALL_VERSION-$os-${target%%-*}
  mkdir -p "dist/$name/plugins"
  cp "core/target/$target/release/pyball$exe" templates/config.toml LICENSE \
    core/assets/fonts/OFL.txt "dist/$name/"
  chmod 600 "dist/$name/config.toml" # it will hold the tokens
  cp templates/archive_README.md "dist/$name/README.md"
  for plugin in "${PLUGINS[@]}"; do
    cp "plugins/$plugin/target/$target/release/$plugin$exe" "dist/$name/plugins/"
  done
  if [[ $os = windows ]]; then
    archive=$name.zip
    rm -f "dist/$archive" # zip would add to an existing one
    (cd dist && zip -qr "$archive" "$name")
  else
    archive=$name.tar.gz
    tar -czf "dist/$archive" --owner=0 --group=0 -C dist "$name"
  fi
  (cd dist && sha256sum "$archive" > "$archive.sha256")
done
ls -l dist
