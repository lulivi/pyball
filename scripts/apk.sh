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

# dist.sh's `android` target. Builds dist/pyball-<version>-android.apk, with its .sha256:
# apk_build.sh compiles it, in Docker, or on this machine with APK_DOCKER=0 (as CI does).
# The version is PYBALL_VERSION, or get_app_version.sh's. It is signed with the keystore of
# ANDROID_KEYSTORE (a path inside the repository), ANDROID_KEYSTORE_PASSWORD and
# ANDROID_KEY_ALIAS, or else with a debug key kept in target/android.
set -euo pipefail
cd "$(dirname "$0")/.."

export PYBALL_VERSION="${PYBALL_VERSION:-$(./scripts/get_app_version.sh)}"

if [[ ${APK_DOCKER:-1} = 0 ]]; then
  ./scripts/apk_build.sh
else
  docker build -f docker/Dockerfile.android -t pyball-android .
  docker run --rm -u "$(id -u):$(id -g)" -e HOME=/io/target/android/home \
    -e PYBALL_VERSION -e ANDROID_KEYSTORE -e ANDROID_KEYSTORE_PASSWORD -e ANDROID_KEY_ALIAS \
    -v "$PWD":/io -w /io pyball-android ./scripts/apk_build.sh
fi

mkdir -p dist
apk=pyball-$PYBALL_VERSION-android.apk
cp apps/android/app/build/outputs/apk/release/app-release.apk "dist/$apk"
(cd dist && sha256sum "$apk" > "$apk.sha256")
ls -l "dist/$apk"
