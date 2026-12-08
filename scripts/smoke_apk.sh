#!/usr/bin/env sh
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

# Smoke tests an APK on the device or emulator adb reaches: installs it over any installed
# one signed with the same key, opens it, and fails unless the core answers with the APK's
# version, listens on 127.0.0.1 only, refuses /manage without the token and the app shows
# /manage.
set -eu

APK="${1:?usage: smoke_apk.sh APK}"
APP=io.github.lulivi.pyball
PORT="${PORT:-18765}"
URL="http://127.0.0.1:$PORT"
version="$(basename "$APK" -android.apk)"
version="${version#pyball-}"

adb install -r "$APK"
adb shell am force-stop "$APP"
adb shell pm grant "$APP" android.permission.POST_NOTIFICATIONS 2> /dev/null || true # Android 13+
adb shell am start -W -n "$APP/.MainActivity"
adb forward "tcp:$PORT" tcp:8765
trap 'adb forward --remove "tcp:$PORT"' EXIT

fail() {
    echo "smoke_apk: $1" >&2
    adb logcat -d -t 200 >&2
    exit 1
}

# retry COMMAND: run it every second for up to a minute.
retry() {
    for _ in $(seq 60); do
        if "$@"; then return 0; fi
        sleep 1
    done
    return 1
}

serves_version() { curl -sf "$URL/sw.js" | grep -qF "pyball-$version'"; }
shows_manage() {
    adb shell uiautomator dump /sdcard/pyball-smoke.xml > /dev/null 2>&1 &&
        adb shell cat /sdcard/pyball-smoke.xml | grep -qE 'PyBall (Management|Gestión)'
}

retry serves_version || fail "the core does not answer with version $version"

# Port 8765 is 223D; state 0A is listening.
listening="$(adb shell cat /proc/net/tcp /proc/net/tcp6 |
    awk '$2 ~ /:223D$/ && $4 == "0A" { print $2 }')"
[ "$listening" = "0100007F:223D" ] || fail "not listening on 127.0.0.1 only: $listening"

status="$(curl -s -o /dev/null -w '%{http_code}' "$URL/manage")"
[ "$status" = 401 ] || fail "/manage without the token answered $status"

retry shows_manage || fail "the app does not show /manage"
echo "smoke_apk: $APK is fine"
