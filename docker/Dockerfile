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

# The PyBall image, its bundled plugins included, from the binaries of scripts/dist.sh.
# Every binary is static; setpriv drops root in the entrypoint, the emoji font draws the
# stats image's emoji and fontconfig tells the core where fonts are.
FROM alpine:3.24

# The folder scripts/dist.sh wrote.
ARG DIST

ENV HOME=/tmp

RUN apk add --no-cache fontconfig font-noto-emoji setpriv \
    && addgroup -S pyballgroup && adduser -S -H -D -G pyballgroup pyballuser

# Bundled plugins go outside /pyball/plugins, which the workspace mounts over.
COPY ${DIST}/pyball /usr/local/bin/pyball
COPY ${DIST}/plugins/ /usr/local/bin/

COPY docker/entrypoint.sh /usr/local/bin/entrypoint.sh

# What --bootstrap runs, and the files it writes.
COPY docker/bootstrap-pyball.sh /usr/local/bin/bootstrap-pyball
COPY templates/config.toml templates/compose.yaml templates/docker_README.md /usr/local/share/pyball/

WORKDIR /pyball
RUN chown -R pyballuser:pyballgroup /pyball

# Starts as root so the entrypoint can fix the volume's owner, then drops to pyballuser.
ENTRYPOINT ["entrypoint.sh"]
