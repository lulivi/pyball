#!/bin/sh
# Seed /pyball/config.toml from PYBALL_CONFIG, fix volume ownership, run pyball unprivileged.
set -eu

if [ -n "${PYBALL_CONFIG:-}" ] && [ ! -e /pyball/config.toml ]; then
    (umask 077 && printf '%s\n' "$PYBALL_CONFIG" > /pyball/config.toml)
fi

if [ "$(id -u)" = 0 ]; then
    # ponytail: recursive chown on every start, slow on huge volumes; chown only when
    # the top-level owner differs.
    # A read-only bind mount cannot be chowned, and need not be.
    chown -R pyballuser:pyballgroup /pyball || true
    exec setpriv --reuid=pyballuser --regid=pyballgroup --init-groups pyball "$@"
fi
exec pyball "$@"
