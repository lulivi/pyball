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

# Fails when a source file, tracked or about to be, lacks the license header.
set -eu
cd "$(dirname "$0")/.."

missing=$(git ls-files --cached --others --exclude-standard -- \
    '*.py' '*.rs' '*.sh' '*.bash' '*.mk' '*.kt' '*.kts' Makefile '*/Makefile' |
    while IFS= read -r file; do
        [ ! -f "$file" ] ||
            head -n 3 "$file" | grep -qE 'Copyright \(c\) [0-9]{4} Luis Liñán' ||
            echo "$file"
    done)

if [ -n "$missing" ]; then
    printf 'add the license header to:\n%s\n' "$missing" >&2
    exit 1
fi
