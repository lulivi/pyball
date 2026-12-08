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

# dist.sh's `android` target. Builds dist/pyball-<version>-android.apk, with its .sha256,
# in Docker: the core for arm64-v8a and x86_64 as libpyball.so, then the app of
# apps/android around it. The version is PYBALL_VERSION, or get_app_version.sh's. It is signed with the keystore of
# ANDROID_KEYSTORE (a path inside the repository), ANDROID_KEYSTORE_PASSWORD and
# ANDROID_KEY_ALIAS, or else with a debug key kept in target/android.
set -euo pipefail
cd "$(dirname "$0")/.."

export PYBALL_VERSION="${PYBALL_VERSION:-$(./scripts/get_app_version.sh)}"

docker build -f docker/Dockerfile.android -t pyball-android .
# ANDROID_USER_HOME keeps the debug key: Gradle takes no account of HOME.
docker run --rm -u "$(id -u):$(id -g)" -e HOME=/io/target/android/home \
  -e ANDROID_USER_HOME=/io/target/android/home/.android \
  -e CARGO_HOME=/io/target/android/cargo -e GRADLE_USER_HOME=/io/target/android/gradle \
  -e PYBALL_VERSION -e ANDROID_KEYSTORE -e ANDROID_KEYSTORE_PASSWORD -e ANDROID_KEY_ALIAS \
  -v "$PWD":/io -w /io pyball-android bash -euc '
    mkdir -p "$ANDROID_USER_HOME"
    for abi in aarch64:arm64-v8a x86_64:x86_64; do
      target=${abi%:*}-linux-android lib=apps/android/app/src/main/jniLibs/${abi#*:}
      (cd core && cargo build --release --locked --target "$target" \
        --target-dir /io/target/android/core)
      install -D "target/android/core/$target/release/pyball" "$lib/libpyball.so"
    done
    [ -z "${ANDROID_KEYSTORE:-}" ] || ANDROID_KEYSTORE=$(realpath "$ANDROID_KEYSTORE")
    cd apps/android
    gradle --no-daemon -q :app:assembleRelease'

mkdir -p dist
apk=pyball-$PYBALL_VERSION-android.apk
cp apps/android/app/build/outputs/apk/release/app-release.apk "dist/$apk"
(cd dist && sha256sum "$apk" > "$apk.sha256")
ls -l "dist/$apk"
