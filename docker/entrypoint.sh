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

# Seed /pyball/config.toml from PYBALL_CONFIG, fix volume ownership, run pyball, or
# bootstrap-pyball for --bootstrap, unprivileged.
set -eu

if [ -n "${PYBALL_CONFIG:-}" ] && [ ! -e /pyball/config.toml ]; then
    (umask 077 && printf '%s\n' "$PYBALL_CONFIG" > /pyball/config.toml)
fi

command=pyball
if [ "${1:-}" = --bootstrap ]; then
    command=bootstrap-pyball
    shift
fi

if [ "$(id -u)" = 0 ]; then
    # ponytail: recursive chown on every start, slow on huge volumes; chown only when
    # the top-level owner differs.
    # A read-only bind mount cannot be chowned, and need not be.
    chown -R pyballuser:pyballgroup /pyball || true
    exec setpriv --reuid=pyballuser --regid=pyballgroup --init-groups "$command" "$@"
fi
exec "$command" "$@"
