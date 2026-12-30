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

# Sends requests to a Caddy running deploy/caddy/Caddyfile and checks what it logs: no
# token, and lines from which the filter in deploy/fail2ban/ takes the refused requests
# alone, each with its real IP.
set -eu
cd "$(dirname "$0")/.."

tmp=$(mktemp -d)
caddy=
trap 'rm -rf "$tmp"; [ -z "$caddy" ] || docker rm -f "$caddy" >/dev/null' EXIT

fail() {
    echo "$1" >&2
    cat "$tmp/access.log" "$tmp/caddy.log" >&2
    exit 1
}

# A request to a club, with wget's options in "$@"; a refusal is not a failure.
request() {
    docker exec "$caddy" wget -q -O /dev/null --header 'Host: club.pyball.duckdns.org' "$@" 2>/dev/null || true
}

# The Caddyfile over plain HTTP, as there is no certificate here, with a club that answers
# each path with its status, or is down.
sed -e 's|^\*\.pyball|http://&|' -e '/^\ttls {/,/^\t}/d' deploy/caddy/Caddyfile > "$tmp/Caddyfile"
mkdir "$tmp/enabled"
cat > "$tmp/enabled/club" <<'EOF'
respond /ok 200
respond /denied 401
respond /forbidden 403
reverse_proxy /down localhost:1
EOF
chmod -R a+rX "$tmp"
caddy=$(docker run -d -v "$tmp:/etc/caddy:ro" lulivi/pyball-caddy:latest)
timeout 20 sh -c "until docker exec $caddy wget -q -O /dev/null http://127.0.0.1:2019/config/ 2>/dev/null; do sleep 0.2; done"

forged='x","remote_ip":"6.6.6.6"},"bytes_read":0,"status":401,"resp_headers":'
request 'http://127.0.0.1/denied?token=secret'
request --header 'Referer: https://club.pyball.duckdns.org/manage?token=secret' http://127.0.0.1/denied
request --header 'Cookie: pyball_manage_token=secret' --header 'Authorization: Bearer secret' http://127.0.0.1/denied
request -U "$forged" http://127.0.0.1/denied
request -U "$forged" http://127.0.0.1/ok
request http://127.0.0.1/forbidden
request 'http://127.0.0.1/down?token=secret'

docker logs "$caddy" > "$tmp/caddy.log" 2>&1
docker exec "$caddy" cat /var/log/caddy/access.log > "$tmp/access.log"
[ "$(wc -l < "$tmp/access.log")" -eq 7 ] || fail 'the access log lacks requests'
grep -q '"uri":"/down?token=REDACTED"' "$tmp/caddy.log" || fail "Caddy's own log lacks the failed request"
! grep -h secret "$tmp/access.log" "$tmp/caddy.log" || fail 'a token reached the logs'

image=$(printf '%s\n' 'FROM debian:stable-slim' \
    'RUN apt-get update && apt-get install --no-install-recommends -y fail2ban' | docker build -q -)
ips=$(docker run --rm -v "$PWD/deploy/fail2ban:/f2b:ro" -v "$tmp/access.log:/access.log:ro" "$image" sh -euc '
    cp -r /f2b/. /etc/fail2ban/
    mkdir -p /var/log/caddy
    cp /access.log /var/log/caddy/
    fail2ban-client -t >&2
    fail2ban-regex -o "<ip>" /access.log pyball')
# The four /denied requests, all from the container itself.
[ "$ips" = "$(printf '127.0.0.1\n127.0.0.1\n127.0.0.1\n127.0.0.1')" ] || fail "fail2ban took these IPs from the log: $ips"
