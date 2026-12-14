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

# The compile half of scripts/apk.sh: libpyball.so for both ABIs, then the app. It runs in
# the image of docker/Dockerfile.android, or straight on a machine that has JDK 21, Gradle,
# the Rust targets and, under ANDROID_HOME, the SDK with the NDK that Dockerfile names.
set -euo pipefail
cd "$(dirname "$0")/.."

ndk=$(sed -n 's/^ARG .* NDK=\([^ ]*\).*/\1/p' docker/Dockerfile.android)
ndk_bin=$ANDROID_HOME/ndk/$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin
# The NDK's compilers, for API 26, the oldest the app supports.
export CC_aarch64_linux_android=$ndk_bin/aarch64-linux-android26-clang \
  AR_aarch64_linux_android=$ndk_bin/llvm-ar \
  CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$ndk_bin/aarch64-linux-android26-clang \
  CC_x86_64_linux_android=$ndk_bin/x86_64-linux-android26-clang \
  AR_x86_64_linux_android=$ndk_bin/llvm-ar \
  CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER=$ndk_bin/x86_64-linux-android26-clang

# Everything Gradle and Cargo keep stays in target/android, for the next run and CI's cache.
# ANDROID_USER_HOME keeps the debug key: Gradle takes no account of HOME.
export ANDROID_USER_HOME="$PWD/target/android/home/.android" \
  CARGO_HOME="$PWD/target/android/cargo" GRADLE_USER_HOME="$PWD/target/android/gradle"
mkdir -p "$ANDROID_USER_HOME"

for abi in aarch64:arm64-v8a x86_64:x86_64; do
  target=${abi%:*}-linux-android lib=apps/android/app/src/main/jniLibs/${abi#*:}
  (cd core && cargo build --release --locked --target "$target" \
    --target-dir ../target/android/core)
  install -D "target/android/core/$target/release/pyball" "$lib/libpyball.so"
done
[ -z "${ANDROID_KEYSTORE:-}" ] || ANDROID_KEYSTORE=$(realpath "$ANDROID_KEYSTORE")
cd apps/android
gradle --no-daemon -q :app:assembleRelease
