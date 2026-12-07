#!/bin/sh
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

set -eu

# Build the image from source and run it on a local workspace, .local/ by default,
# bootstrapped by the image itself on the first run.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT_DIR="$(dirname "$SCRIPT_DIR")"
WORKSPACE="${PYBALL_LOCAL_WORKSPACE:-${ROOT_DIR}/.local}"

"${SCRIPT_DIR}/docker_build.sh"

VERSION="$("${SCRIPT_DIR}/get_app_version.sh")"
IMAGE="${PYBALL_DOCKER_IMAGE:-lulivi/pyball}:${VERSION}"

if [ ! -f "${WORKSPACE}/config.toml" ]; then
    mkdir -p "${WORKSPACE}"
    docker run --rm --user "$(id -u):$(id -g)" -v "${WORKSPACE}:/pyball" "${IMAGE}" --bootstrap
fi

echo "-- Running pyball ${VERSION} locally, workspace ${WORKSPACE}..."
TAG="${VERSION}" docker compose --project-directory "${WORKSPACE}" \
    -f "${WORKSPACE}/compose.yaml" up --remove-orphans
