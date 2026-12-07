# PyBall

PyBall is a self-hosted football meetup manager with a web UI for tracking matches,
managing players, and recording results, and an optional Telegram bot, the bundled
`telegram` plugin.

## Quick Start

```bash
docker compose up -d
```

Edit `config.toml` first — see the full setup guide for configuration, access tokens
and how to use `/manage` and `/match`:

- [Setup Guide](https://github.com/lulivi/pyball/blob/main/docs/setup.md) / [Guía de instalación](https://github.com/lulivi/pyball/blob/main/docs/setup.es.md)
- [Application Workflow](https://github.com/lulivi/pyball/blob/main/docs/workflow.md) / [Flujo de la aplicación](https://github.com/lulivi/pyball/blob/main/docs/workflow.es.md)
- [Data Directory](https://github.com/lulivi/pyball/blob/main/docs/data-directory.md) / [Directorio de datos](https://github.com/lulivi/pyball/blob/main/docs/data-directory.es.md)

## Updating

```bash
docker compose pull
docker compose up -d
```

Pin a specific version in `.env`: `TAG=4.13.0`
