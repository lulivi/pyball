# AGENTS.md

Guidance for AI coding agents working in this repository. `CLAUDE.md` and `GEMINI.md` are
symlinks to this file.

PyBall is a self-hosted football (soccer) meetup manager: recurring meetups, balanced team
generation, live match tracking and season stats, through a web UI (`/manage`, `/match`)
and an optional Telegram bot. [docs/development.md](docs/development.md) describes the
architecture; the rest of `docs/` and `README.md` are the user documentation.

## Commands

```bash
uv sync                                          # install, dev tools included
make license                                     # license headers
make test                                        # tests, with coverage
make lint                                        # lint (black, isort, pydocstyle, mypy, ...)
make fmt                                         # format
make plugins-check                               # format, lint and tests of plugins/*, clients/*
make core                                        # format check, lint and tests of the Rust core
make contract                                    # contract suite against the Rust core
make web                                         # tests of web/, Vitest over jsdom (Node >= 22.12)
make check                                       # everything CI runs
uvx nox -e test -- tests/unit/<path>.py -k <name> -v # one test file or test
```

Lint must pass with lines of at most 99 characters and a pylint score of 10.00/10.

## Git

Before creating a branch, committing or opening a pull request, read
[CONTRIBUTING.md](CONTRIBUTING.md) and follow its branch, commit and pull request
conventions: the release automation tags `main` from the commit types.

Run `make check` and fix every failure before pushing a branch for a pull request: it runs
what CI runs.

## Architecture rules

- The core is `core/`, a Rust crate. Integrations are plugins on `/api/v1`.
- Every feature is reachable from `/manage` and `/match` alone. Telegram is a convenience
  layer over the same use cases, so a feature works with no Telegram bot configured.

## Code organization

Order every Python module in two zones, callers above callees within each:

1. **Public** (top): entry points, the main class, public functions, `setup_*` registrars
   and factories above whatever they register.
2. **Private** (bottom): every `_`-prefixed helper, after all public items.

The main class goes at the top even when it calls private helpers below it; add
`from __future__ import annotations` when that creates a forward reference.

Every Rust item carries a one-line doc comment saying what it is or does. Each crate's
`Cargo.toml` enforces it with `[lints.clippy] missing_docs_in_private_items = "warn"`, and
a library crate adds `[lints.rust] missing_docs = "warn"`. Fields and variants of plain
data types whose names explain them (API replies, `config.toml` tables) take
`#[allow(clippy::missing_docs_in_private_items)]` instead, `#[allow(missing_docs,
clippy::missing_docs_in_private_items)]` in a library; the type keeps its doc comment.

## Tests

- `pytest-asyncio` runs in strict mode: decorate every async test with
  `@pytest.mark.asyncio`.

## Language

- Code, comments and docstrings: English.
- User-facing text, in Telegram messages and the web UI alike: a `lang/<locale>.json` table
  per consumer, `en` and `es` both written, the club's `core.locale` choosing which one
  people read. Never hardcode it in code.
- `docs/`, `README.md` and `CONTRIBUTING.md` come as parallel files, `foo.md` in English
  and `foo.es.md` in Spanish: update both together.
- A change to behaviour that `docs/` describes updates those docs in the same change.

## Skills

Skills live in `.agents/skills/`. Read the skill before the change it covers:

- **Config keys** — adding, renaming or removing a `config.toml` key changes the core's
  loader, the `templates/config.toml` template and the `docs/setup.md` tables together:
  [add-config-key](.agents/skills/add-config-key/SKILL.md).
- **Plugins** — a new bundled plugin, or a new integration (WhatsApp, Slack, ...), follows
  [Bundled plugins](docs/development.md#bundled-plugins).
