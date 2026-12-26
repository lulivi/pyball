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

# Smoke-test the PyBall image: bootstrap a workspace, run it, and fail unless /manage
# answers 200.
# Usage: smoke_docker.sh IMAGE
set -eu

IMAGE="${1:?usage: smoke_docker.sh IMAGE}"
TOKEN=00000000-0000-4000-8000-000000000001
ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
# The OS clears its temporary directory; the container may own what it wrote there.
WORK="$(mktemp -d)"
trap 'docker rm -f smoke > /dev/null 2>&1' EXIT

# Start the container with the given docker run arguments, wait for /manage.
wait_manage() {
    docker rm -f smoke > /dev/null 2>&1 || true
    docker run -d --name smoke -p 8000:8000 "$@" "$IMAGE" > /dev/null
    for _ in $(seq 30); do
        curl -fsL -o /dev/null -c "$WORK/cookies" "http://localhost:8000/manage?token=$TOKEN" && return 0
        sleep 1
    done
    docker logs smoke
    return 1
}

# --bootstrap, as documented: the templates' files, owned by the caller.
bootstrap() {
    docker run --rm --user "$(id -u):$(id -g)" -v "$WORK/club:/pyball" "$IMAGE" --bootstrap
}
mkdir "$WORK/club"
bootstrap
cmp "$WORK/club/config.toml" "$ROOT_DIR/templates/config.toml"
cmp "$WORK/club/compose.yaml" "$ROOT_DIR/templates/compose.yaml"
cmp "$WORK/club/README.md" "$ROOT_DIR/templates/docker_README.md"
printf 'UID=%s\nGID=%s\nPORT=8000\nTAG=latest\n' "$(id -u)" "$(id -g)" | cmp - "$WORK/club/.env"
for path in config.toml compose.yaml .env README.md data data/meetups plugins; do
    test "$(stat -c %u "$WORK/club/$path")" = "$(id -u)"
done

# A second run refuses; a README.md that was already there is kept.
if bootstrap; then
    echo "--bootstrap overwrote a workspace" >&2
    exit 1
fi
rm "$WORK/club/config.toml" "$WORK/club/compose.yaml" "$WORK/club/.env"
echo mine > "$WORK/club/README.md"
bootstrap
test "$(cat "$WORK/club/README.md")" = mine

# Started as root, --bootstrap writes as pyballuser.
docker volume rm -f smoke-vol > /dev/null
docker run --rm -v smoke-vol:/pyball "$IMAGE" --bootstrap
docker run --rm -v smoke-vol:/pyball --entrypoint sh "$IMAGE" -ec '
    test "$(stat -c %U .env)" = pyballuser
    grep -qx "UID=$(id -u pyballuser)" .env'
docker volume rm smoke-vol > /dev/null

# The template's [pyball.core] table: the only one a club must have.
sed -e '/^\[pyball\.[a-z]*\./,$d' \
    -e "s/^\(# \)*manage_token = \"\"/manage_token = \"$TOKEN\"/" \
    -e 's/^\(# \)*match_token = ""/match_token = "smoke-match"/' "$ROOT_DIR/templates/config.toml" > "$WORK/config.toml"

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
