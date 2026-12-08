# AGENTS.md

Guidance for AI coding agents working in this repository. `CLAUDE.md` and `GEMINI.md` are
symlinks to this file.

PyBall is a self-hosted football (soccer) meetup manager: recurring meetups, balanced team
generation, live match tracking and season stats, through a web UI (`/manage`, `/match`)
and an optional Telegram bot. [docs/development.md](docs/development.md) describes the
architecture; the rest of `docs/` and `README.md` are the user documentation.

## Commands

```bash
make license                                     # license headers
make funnelbot                                   # format check, lint and tests of funnelbot
make plugins-check                               # format, lint and tests of plugins/*, clients/*
make core                                        # format check, lint and tests of the Rust core
make contract                                    # contract suite against the Rust core
make web                                         # tests of web/, Vitest over jsdom (Node >= 22.12)
make actionlint shellcheck caddyfile             # CI workflow, scripts and Caddyfile (Docker)
make check                                       # everything CI runs but the smoke tests
make smoke-docker smoke-archive                  # build the image and a release archive, and run them
make apk                                         # build the Android APK (Docker)
make smoke-apk                                   # build it and run it on the adb device
cargo test <name>                                # one test, inside a crate's folder
```

## Git

Before creating a branch, committing or opening a pull request, read
[CONTRIBUTING.md](CONTRIBUTING.md) and follow its branch, commit and pull request
conventions: the release automation tags `main` from the commit types.

Run `make check`, `make smoke-docker` and `make smoke-archive` and fix every failure before
pushing a branch for a pull request: together they run what CI runs on Linux but the APK
jobs, which `make smoke-apk` runs when adb reaches a device or an emulator. The Windows
and macOS job, `native`, runs only in CI.

## Architecture rules

- The core is `core/`, a Rust crate. Integrations are plugins on `/api/v1`.
- Every feature is reachable from `/manage` and `/match` alone. Telegram is a convenience
  layer over the same use cases, so a feature works with no Telegram bot configured.

## Code organization

Every Rust item carries a one-line doc comment saying what it is or does. Each crate's
`Cargo.toml` enforces it with `[lints.clippy] missing_docs_in_private_items = "warn"`, and
a library crate adds `[lints.rust] missing_docs = "warn"`. Fields and variants of plain
data types whose names explain them (API replies, `config.toml` tables) take
`#[allow(clippy::missing_docs_in_private_items)]` instead, `#[allow(missing_docs,
clippy::missing_docs_in_private_items)]` in a library; the type keeps its doc comment.

## Language

- Code, comments and doc comments: English.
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
