# Development Guide

🇬🇧 English | 🇪🇸 [Español](development.es.md)

How PyBall's code is organised: its layers, how the process starts up, and the plugins it
hosts. For setting up a development environment, running the checks, and the commit
and pull request conventions, see [CONTRIBUTING.md](../CONTRIBUTING.md).

## Layers

The image runs the Rust core, `core/` (see [Rust core](#rust-core)). `pyball/` is the
Python core: no club runs it, and it stays as a second implementation the contract suite
runs against until it is removed. This section, [Startup](#startup) and the classes
[Plugins](#plugins) names describe it.

It follows a clean architecture with strict layer boundaries:

```
pyball/
├── domain/            # Core models and repository interfaces — depends on no other layer
│   ├── player/
│   └── meetup/        #   Meetup, Match, Team, ... and the triangular next-round rules
├── application/       # Use cases — one file per action, injected with repository interfaces
│   ├── player/
│   └── meetup/        #   create_meetup, create_teams, finish_match, close_meetup, ...
├── infrastructure/    # Concrete implementations of the domain interfaces
│   ├── persistence/   #   JSON repositories
│   ├── images/        #   Stats image rendering (WeasyPrint + Jinja2)
│   ├── plugins/       #   Plugin API (/api/v1), event log, credentials, supervisor
│   ├── alerts.py      #   Core warnings and errors sent to the alert chat
│   └── http/          #   FastAPI app, routes, token auth
├── cmd/               # The entrypoint, run_pyball.py — the Composition Root
├── templates/         # The workspace files --bootstrap writes, shared with the Rust core
└── settings.py        # AppSettings and the config.toml loader
```

- `domain/` imports nothing from the other layers.
- `application/` holds one use case per file. Shared application pieces live at its top
  level: `bootstrap.py`, the dependency container, the `MatchNotifier` interface, and
  `init_workspace.py` (the `--bootstrap` workspace generator).
- `templates/` holds the files `--bootstrap` writes (`config.toml`, `compose.yaml`,
  `README.md`), read by both cores.

Outside `pyball/`:

- `docs/` — user-facing documentation, in English and Spanish.
- `plugins/` — the bundled plugins, one folder each (see [Bundled plugins](#bundled-plugins)).
- `clients/` — the plugin API clients the bundled plugins share, one per language; none of
  them is a plugin.
- `web/` — the `/manage` and `/match` pages, their service worker and icons: plain HTML
  and JavaScript, with no build step, served by both cores.
- `core/` — the Rust core, the one the image runs (see [Rust core](#rust-core)).
- `contract/` — the contract suite both cores pass (see [Contract suite](#contract-suite)).

## Startup

`bootstrap_core()` (in `application/bootstrap.py`) loads `AppSettings`, configures logging,
sets the locale and builds the dependency container. `cmd/run_pyball.py` is the
Composition Root: it calls `bootstrap_core()`, wires the infrastructure components
together, and handles graceful shutdown: plugins start once the HTTP server accepts
connections, and stop first, before the event streams close and the server exits.

`pyball --bootstrap` only generates a deployment workspace (`config.toml`,
`compose.yaml`, `.env`, ...) and exits. It never touches a running app.

## One server

`pyball` always serves `/manage` and `/match`. Every integration, Telegram included, is
a plugin. Every feature is reachable from `/manage` and `/match` alone. Telegram is a
convenience layer over the same use cases, never a requirement: an admin can always add,
remove or move a player between teams from `/manage`, with no plugin running.

## Plugins

A plugin is a separate program, in any language, declared under `[pyball.plugins.<name>]`.
PyBall hosts them like this:

- `PluginSupervisor` runs each one as a child process, restarts it with backoff when it
  exits, and stops it on shutdown.
- `PluginCredentials` gives each plugin a random bearer token at every start, limited to
  its declared scopes.
- `create_plugin_api()` serves the contract at `/api/v1`, a FastAPI sub-application with
  its own OpenAPI schema. Its routes return the models in `plugins/schemas.py`, separate
  from the presenters `/manage` uses, so each can change on its own.
- `EventLogNotifier` writes every `MatchNotifier` event to `data/events.jsonl`, and
  `GET /api/v1/events` serves that log as server-sent events.

`plugins/schemas.py` and the `/api/v1` routes are the plugin contract, committed as
`plugins/openapi.json`. A change to either runs `make openapi` to regenerate that file
and updates the plugins that call it and `docs/plugins/README.md`, all in the same change;
a unit test fails while the committed file differs from what `create_plugin_api()` serves.

### Bundled plugins

A bundled plugin lives in `plugins/<name>/` at the repository root, in any language, and
uses only the plugin API, like any other plugin. Each one:

- has a `Makefile` with a `check` target (its format check, lint and tests, failing on
  any error) and a `build` target (a release build, for local development). The root
  `make plugins-check` and `make plugins-build` run them for every plugin, and the
  `plugins` CI job runs `make plugins-check` in the CI image, which carries each
  plugin's toolchain;
- has its own build stage in `docker/Dockerfile`, which installs it in both images
  outside `/pyball/plugins`, the folder the workspace mounts over: a binary goes to
  `/usr/local/bin/<name>`, so `command = ["<name>", ...]` finds it;
- checks, in its `check` target, every call it makes against `plugins/openapi.json`:
  each route it calls, the fields it reads with their types, and the bodies it sends;
- is documented in `docs/plugins/<name>/README.md` (EN/ES) and listed in
  `docs/plugins/README.md`.

`siesta` and `activity` are written in Rust: each `rust-toolchain.toml` pins the same Rust
version, and `docker/Dockerfile.ci` and their stages in `docker/Dockerfile` use it too.
`telegram` is written in Python: its stage installs it with its locked dependencies into
its own venv, `/opt/telegram`, linked as `/usr/local/bin/telegram`: the only Python in the
image.

A Rust plugin talks to PyBall through `clients/pyball-client-rs`, a path dependency: the
plugin API client and its event stream, the `endpoints!` table every call goes through,
the contract check of those calls against `plugins/openapi.json`, and the environment,
`config.toml` table and `data/plugins/<name>/` folder of a plugin. Each plugin keeps its
own types, with only the fields it reads. `clients/pyball-client-rs` has the same `check` and
`build` targets and the same toolchain, and the Dockerfile stage of each plugin that uses
it copies it too.

A Python plugin talks to PyBall through `clients/pyball-client-py`, a uv path dependency
with the same pieces: an async `Api` on httpx and its event stream, the `Endpoint` values
every call goes through, `contract.check_endpoints` against `plugins/openapi.json`, and
the helpers in `pyball_client.plugin`. Each plugin keeps its own pydantic models, with
only the fields it reads. Its `check` target runs black, isort, mypy, pylint and pytest.

## Contract suite

`contract/` is the permanent check of the core's public contract: a Rust crate of
black-box tests that see a core only through `/api/v1`, the page API `/api/*` that
`/manage` and `/match` call, and its `data/` files, so the same tests hold for any core
whatever its language (see [ADR 0001](adr/0001-rust-core-behind-contract-suite.md)).

- Each test starts its own core on a temporary workspace: `data/` copied from
  `contract/fixtures/club`, and a `config.toml` with a free `api_port` and a fresh manage
  token. `PYBALL_CORE_CMD` is the shell command that starts it, run in the workspace; it
  defaults to the Python core, `uv run --project <repo> pyball`, and a binary is given by
  its absolute path. `Core::start_with_events` writes `data/events.jsonl` first, and
  `Core::start_with_env` sets environment variables for the core, such as a
  `PYBALL_CORE_*` override; the suite's `config.toml` sets `locale = "en_US.UTF-8"`.
  `Core::write_data` writes a `data/` file, for a state an area's routes cannot make.
- Every `/api/v1` reply, success or error, is checked against the schema
  `plugins/openapi.json` documents for its status, and a status it doesn't document fails
  the test. The page API has no schema: `Core::page` calls it with the manage cookie, and
  its tests compare whole reply bodies.
- After each write, the tests read the files the core keeps: `data/players.json`,
  `data/meetups/*.json` and `data/events.jsonl`.
- Each area is a Cargo feature, all on by default: `core` (settings, bearer tokens,
  `openapi.json` and the event stream over a given log), `players`, `meetups`, `teams`,
  `matches`, `stats`, `events`, `plugins` (starting, restarting and stopping the declared
  plugins, and their tokens), `alerts` (posts to a stand-in Bot API, `FakeTelegram`) and
  `pages` (the health check `/`, `/match`, `/manage`, the service worker, the manifests
  and the files of `web/`, the icons overridden by `icons_dir`). A
  core that implements only some areas runs those:
  `cargo test --no-default-features --features core`.

`make contract` builds the Rust core and runs the suite's format check, lint and every
area against it; `make contract-py` runs the whole suite against the Python core. The
`contract` and `contract-py` CI jobs run them. A change to `/api/v1`, the page API or the
`data/` formats updates these tests in the same change.

## Rust core

`core/` is the `pyball` crate, the core the image runs (see
[ADR 0001](adr/0001-rust-core-behind-contract-suite.md)). It reads the same `config.toml`,
owns the same `data/` files and answers the same `/api/v1`:

- `config.rs` loads `config.toml`, with its defaults and env overrides; `bootstrap.rs` is
  `--bootstrap`, writing `pyball/templates/`.
- `data.rs` reads and writes `players.json`, `meetups/*.json` and `legacy_stats.json`,
  each update of `players.json` under one lock and each change of `meetups/` under
  another, held until its event is recorded; `events.rs` is `events.jsonl` and its live
  subscribers.
- `api.rs` is `/api/v1`, its bearer scopes and each plugin's random token; `pages.rs` the
  page tokens of `/manage` and `/match`; `web.rs` serves `web/`, built into the binary, and
  the manifests; `server.rs` wires them and serves until SIGINT or SIGTERM.
- `VERSION`, in `lib.rs`, is `PYBALL_VERSION` at build time, which the image build sets
  to the release; `/sw.js` names its cache after it. Unset, it is `0.0.0`.
- `plugins.rs` runs the declared plugins: it starts, restarts and stops them like
  `PluginSupervisor`; `alerts.rs` is a `tracing` layer that sends the core's warnings and
  errors to the alert chat from a thread of its own.

Each area of the contract suite has its folder: `mod.rs` holds its rules and routes, and
`page.rs`, in an area with `/api/v1` routes too, its page API routes:

- `players/` is the page API's `/api/players`; `players/fuzzy.rs` matches a typed name to
  a player, a port of difflib's `get_close_matches`.
- `meetups/` holds a meetup's rules, the events its changes record, `/api/v1/meetups` and
  the page API's `/api/meetup/*`; `meetups/callup.rs` reads a pasted callup's players and
  date.
- `teams/` sets a meetup's teams, makes them with the random algorithm, picks a
  triangular's next round, and serves `/api/v1/meetups/{id}/lineup` and the page API's
  `/api/meetup/*-teams`; `teams/balanced.rs` is the balanced algorithm.
- `matches/` reads a result's goals, writes a finished meetup's summary, and serves
  `/api/v1/meetups/{id}/summary` and the page API's `/api/match/*`.
- `stats/` counts the stats of the season and of all time as of a meetup, and serves
  `/api/v1/stats`, `/api/v1/stats.png` and the page API's `/api/match/{date}/stats.png`;
  `stats/image.rs` draws the image as SVG and rasterizes it with resvg, in the bundled
  Noto Sans of `core/assets/fonts/`, with the system's fonts for its emoji.

Saving a file writes the bytes the Python core writes. `core/tests/fixtures/data/` holds
one file of each shape, and `expected/` beside it the Python core's re-save of them, made
with `uv run python core/tests/fixtures/regenerate.py`; a pytest checks that it is still
what Python writes, and the Rust round-trip test compares against it. To check a club's
real files, copy a backup's `data/` into an empty folder, run `regenerate.py <folder>`,
then `PYBALL_ROUNDTRIP_DIR=<folder> cargo test --test roundtrip -- --ignored` in `core/`.

`make core` runs its format check, lint and tests, and so does the `core` CI job.

## Match formats

A meetup holds 2 or 3 teams. With 2 teams it is a single classic match, which closes the
meetup on its own result. With 3 teams it is a triangular: the domain computes each next
pairing from a fixed ruleset, and the meetup stays open across rounds until it is closed
explicitly. See [workflow.md](workflow.md) for the full rules and lifecycle.
