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

# `--bootstrap`: write a Docker Compose workspace into the current directory, from the
# templates beside this image's binaries. Refuses to overwrite a workspace.
set -eu

templates=/usr/local/share/pyball
place="$(pwd)"

if [ $# -gt 0 ]; then
    echo "bootstrap-pyball: --bootstrap takes no other arguments, got: $*" >&2
    exit 2
fi

taken=false
for file in config.toml compose.yaml .env; do
    if [ -e "$file" ]; then
        echo "Error: $file already exists in $place" >&2
        taken=true
    fi
done
if $taken; then
    exit 1
fi

echo "Bootstrapping pyball workspace in $place ..."
for dir in data data/meetups plugins; do
    mkdir -p "$dir"
    echo "  Created  $dir/"
done
cat "$templates/config.toml" > config.toml
echo "  Written  config.toml"
cat "$templates/compose.yaml" > compose.yaml
echo "  Written  compose.yaml"
printf 'UID=%s\nGID=%s\nPORT=8000\nTAG=latest\n' "$(id -u)" "$(id -g)" > .env
echo "  Written  .env"
if [ -e README.md ]; then
    echo "  Skipped  README.md (already exists)"
else
    cat "$templates/docker_README.md" > README.md
    echo "  Written  README.md"
fi
printf '%s\n' "" "Next steps:" "  1. Edit config.toml with your settings; PyBall does not start until you set" \
    "     match_token (8 characters or more) and manage_token (32 or more)," \
    "     each with its own uuidgen" \
    "  2. Edit .env -- set PORT to the local port you want to expose" \
    "  3. docker compose up -d"
