# PyBall

PyBall is a self-hosted football meetup manager with a web UI for tracking matches,
managing players, and recording results, and an optional Telegram bot. This folder runs
it without Docker.

## What is here

| Path | What it is |
|---|---|
| `pyball` (`pyball.exe` on Windows) | The server, with the `/manage` and `/match` pages built in |
| `plugins/` | The bundled plugins: `siesta`, `activity` and `telegram`; each runs only once `config.toml` declares it |
| `config.toml` | A sample configuration, ready to edit |
| `LICENSE` | PyBall's licence |
| `OFL.txt` | The licence of the Noto Sans font built into `pyball` |

PyBall creates `data/`, with your players and meetups, on its first start.

## Quick start

In `config.toml`, set `base_url` (the address people open PyBall with) and two different
access tokens, which PyBall needs to start: `manage_token`, of 32 characters or more, and
`match_token`, of 8 or more. A UUID v4 suits both: `uuidgen` prints one, or
`[guid]::NewGuid()` in Windows PowerShell. Then run `./pyball`, or `.\pyball.exe` in Windows PowerShell.

The binaries are not signed. On macOS, run `xattr -dr com.apple.quarantine <this folder>`
first. On Windows, if SmartScreen stops it, choose **More info**, then **Run anyway**.

Then open `http://localhost:8000/manage?token=<your manage_token>`.

## Documentation

Everything else, such as starting PyBall with the system, upgrading and the plugins, is in
the [GitHub repository](https://github.com/lulivi/pyball):

- [Running without Docker](https://github.com/lulivi/pyball/blob/main/docs/deployment.md#without-docker) / [Ejecutar sin Docker](https://github.com/lulivi/pyball/blob/main/docs/deployment.es.md#sin-docker)
- [Setup Guide](https://github.com/lulivi/pyball/blob/main/docs/setup.md) / [Guía de instalación](https://github.com/lulivi/pyball/blob/main/docs/setup.es.md)
- [Plugins](https://github.com/lulivi/pyball/blob/main/docs/plugins/README.md) / [Plugins (es)](https://github.com/lulivi/pyball/blob/main/docs/plugins/README.es.md)
