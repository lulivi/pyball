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

# Smoke tests a release archive on this machine: extracts it, starts pyball from another
# folder with the shipped config.toml plus both page tokens and the siesta plugin, and fails
# unless /manage answers, the version is the archive's and the plugin stays up.
set -eu

ARCHIVE="${1:?usage: smoke_archive.sh ARCHIVE}"
PORT="${PORT:-8000}"
URL="http://127.0.0.1:$PORT"
TOKEN=00000000-0000-4000-8000-000000000001
WORK="$(mktemp -d)"
pid=""
trap '[ -z "$pid" ] || kill "$pid" 2> /dev/null || true' EXIT

case "$ARCHIVE" in
    *.zip)
        # Git Bash has no unzip and its GNU tar reads no zip: Windows' own bsdtar does.
        /c/Windows/System32/tar.exe -xf "$ARCHIVE" -C "$WORK"
        name="$(basename "$ARCHIVE" .zip)"
        exe=.exe
        ;;
    *)
        tar -xzf "$ARCHIVE" -C "$WORK"
        name="$(basename "$ARCHIVE" .tar.gz)"
        exe=""
        ;;
esac
dir="$WORK/$name"
version="${name#pyball-}"
version="${version%-*-*}" # drops -<os>-<arch>
for plugin in siesta activity telegram; do
    test -x "$dir/plugins/$plugin$exe"
done

# No sed -i: macOS's takes other arguments.
sed -e "s/^\(# \)*manage_token = \"\"/manage_token = \"$TOKEN\"/" \
    -e 's/^\(# \)*match_token = ""/match_token = "smoke-match"/' "$dir/config.toml" > "$WORK/config.toml"
cp "$WORK/config.toml" "$dir/config.toml"
cat >> "$dir/config.toml" <<'TOML'

[pyball.plugins.siesta]
command = ["./plugins/siesta", "run"]
scopes = ["players:read", "meetups:read", "meetups:write"]
TOML

fail() {
    echo "smoke: $1" >&2
    cat "$WORK/log" >&2
    exit 1
}

cd /
PYBALL_CORE_API_PORT="$PORT" "$dir/pyball" --config "$dir/config.toml" > "$WORK/log" 2>&1 &
pid=$!
for _ in $(seq 30); do
    curl -fs -o /dev/null "$URL/sw.js" && break
    sleep 1
done
curl -fsL -o /dev/null -c "$WORK/cookies" "$URL/manage?token=$TOKEN" || fail "/manage did not answer"
curl -fs "$URL/sw.js" | grep -qF "$version" || fail "not built as version $version"
sleep 5
grep -q "Plugin siesta started" "$WORK/log" || fail "siesta did not start"
if grep -q "Plugin siesta .*restarting" "$WORK/log"; then fail "siesta did not stay up"; fi
test -d "$dir/data" || fail "data/ is not next to config.toml"
echo "smoke: $name serves /manage"
