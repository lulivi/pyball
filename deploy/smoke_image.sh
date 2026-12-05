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

# Smoke-test the PyBall image: run it, and fail unless /manage answers 200.
# Usage: smoke_image.sh IMAGE
set -eu

IMAGE="${1:?usage: smoke_image.sh IMAGE}"
ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
# The OS clears its temporary directory; the container may own what it wrote there.
WORK="$(mktemp -d)"
trap 'docker rm -f smoke > /dev/null 2>&1' EXIT

# Start the container with the given docker run arguments, wait for /manage.
wait_manage() {
    docker rm -f smoke > /dev/null 2>&1 || true
    docker run -d --name smoke -p 8000:8000 "$@" "$IMAGE" > /dev/null
    for _ in $(seq 30); do
        curl -fs -o /dev/null http://localhost:8000/manage && return 0
        sleep 1
    done
    docker logs smoke
    return 1
}

# The template's [pyball.core] table: the only one a club must have.
sed '/^\[pyball\.[a-z]*\./,$d' "$ROOT_DIR/core/templates/config.toml" > "$WORK/config.toml"

# A bind-mounted config and data directory, as a non-root user, as compose runs it.
mkdir -m 777 "$WORK/data"
wait_manage --user "$(id -u):$(id -g)" \
    -v "$WORK/config.toml:/pyball/config.toml:ro" -v "$WORK/data:/pyball/data"

# Started as root on an empty volume, PYBALL_CONFIG seeds config.toml and PyBall runs as
# pyballuser; a restart with another PYBALL_CONFIG leaves the file as it was.
config="$(cat "$WORK/config.toml")"
docker volume rm -f smoke-vol > /dev/null
docker volume create smoke-vol > /dev/null
wait_manage -v smoke-vol:/pyball -e PYBALL_CONFIG="$config"
test "$(docker exec smoke stat -c %U /proc/1)" = pyballuser
docker exec smoke cat /pyball/config.toml > "$WORK/first.toml"
wait_manage -v smoke-vol:/pyball -e PYBALL_CONFIG="$config # changed"
docker exec smoke cat /pyball/config.toml | cmp - "$WORK/first.toml"
docker rm -f smoke > /dev/null
docker volume rm smoke-vol > /dev/null
