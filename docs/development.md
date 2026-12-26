# Development Guide

🇬🇧 English | 🇪🇸 [Español](development.es.md)

How PyBall's code is organised: its layers, how the process starts up, and the plugins it
hosts. For setting up a development environment, running the checks, and the commit
and pull request conventions, see [CONTRIBUTING.md](../CONTRIBUTING.md).

## Layout

- `core/` — the core, a Rust crate (see [Core](#core)).
- `web/` — the `/manage`, `/match` and `/signup` pages, their service worker and icons: plain HTML
  and JavaScript, with no build step, built into the core. `web/tests/` holds their
  Vitest tests (see [Web tests](#web-tests)), run over jsdom by `make web` and the `web`
  CI job; they, `package.json`, `node_modules` and `openapi.json`, the page API's schema,
  stay out of the core's binary.
- `apps/android/` — the Android app (see [Android app](#android-app)).
- `plugins/` — the bundled plugins, one folder each (see
  [Bundled plugins](#bundled-plugins)), and `openapi.json`, the plugin contract.
- `clients/` — the plugin API clients the bundled plugins share, one per language; none of
  them is a plugin.
- `scripts/` — the build, check and smoke scripts the `Makefile` and CI run.
- `templates/` — what users receive: the sample `config.toml`, the Docker workspace's
  `compose.yaml` and README, and the release archive's README. The image's `--bootstrap`,
  `docker/bootstrap-pyball.sh`, writes the Docker workspace from them.
- `deploy/` and `docker/` — the deployment, the images, the shared Caddy and `funnelbot`, a Rust
  crate in `deploy/funnelbot/`
  (see [deployment.md](deployment.md)).
- `docs/` — user-facing documentation, in English and Spanish.

## Startup

`main.rs` reads the arguments, loads `config.toml`, starts the alert chat's sender and
logging, and runs `server::run`. Plugins start once the HTTP server accepts connections,
and stop first on Ctrl+C, SIGTERM or, on Windows, the console closing, before the event
streams close and the server exits.

A reload (`server::Reload::trigger`, which saving the settings from `/manage` calls) rereads `config.toml`, then stops the
server and the plugins and starts them again with it, keeping the listening socket when the
address stays. A file that fails to load, or a port that cannot be bound, keeps the previous
configuration running and returns the error.

## One server

`pyball` always serves `/manage` and `/match`. Every integration, Telegram included, is
a plugin. Every feature is reachable from `/manage` and `/match` alone. Telegram is a
convenience layer over the same use cases, never a requirement: an admin can always add,
remove or move a player between teams from `/manage`, with no plugin running.

## Plugins

A plugin is a separate program, in any language, declared under `[pyball.plugins.<name>]`.
PyBall hosts them like this:

- `plugins.rs` runs each one as a child process, restarts it with backoff when it exits,
  and stops it on shutdown.
- `api.rs` gives each plugin a random bearer token at every start, limited to its declared
  scopes, and serves the contract at `/api/v1`. Its replies are their own types, separate
  from the page API `/manage` uses, so each can change on its own.
- `events.rs` appends every change to `data/events.jsonl`, and `GET /api/v1/events`
  serves that log as server-sent events.

`plugins/openapi.json` is the plugin contract, written by hand. A change to `/api/v1`
updates it, the plugins that call it and `docs/plugins/README.md`, all in the same change;
the contract suite fails on a reply the file does not describe.

`web/openapi.json` documents the page API `/api/*`, written by hand too. It is unversioned
and not part of the plugin contract, and the core does not serve it. A change to a page
API route or reply updates it in the same change. Every object in it closes with
`unevaluatedProperties: false`, so the contract suite also fails on a reply field it does
not list.

The core never words an error. A refusal is a `code` and `params` (`ErrorOut`), and the
`code` enum lists them in both schemas, which must stay identical. A new code is added to
that enum in both files, to the `ApiError` that sends it and to `TEXTS` in
`web/js/errors.js`, the English text of each code; a Vitest test fails on a code without
one. Telegram and the other plugins word the codes they show in their own language.

### Bundled plugins

A bundled plugin lives in `plugins/<name>/` at the repository root, in any language, and
uses only the plugin API, like any other plugin. Each one:

- has a `Makefile` with a `check` target (its format check, lint and tests, failing on
  any error) and a `build` target (a release build, for local development). The root
  `make plugins-check` and `make plugins-build` run them for every plugin, and the
  `plugins` CI job runs `make plugins-check` in the CI image, which carries each
  plugin's toolchain;
- is listed in `scripts/dist.sh`, which builds it for the image and the release archives,
  and in `scripts/smoke_archive.sh` (see [Release archives](#release-archives)). The image
  installs it outside `/pyball/plugins`, the folder the workspace mounts over: a binary goes
  to `/usr/local/bin/<name>`, so `command = ["<name>", ...]` finds it;
- checks, in its `check` target, every call it makes against `plugins/openapi.json`:
  each route it calls, the fields it reads with their types, and the bodies it sends;
- describes its settings in `settings.json`, its
  [settings schema](plugins/README.md#settings-schema), listed in `core/src/schema.rs`,
  which builds it into the core; its fields' names are `manage.plugin.<name>.<key>` in
  `web/lang/`;
- writes its messages from its own `lang/<locale>.json` tables (`en` and `es`), looked up by
  the club's `locale` from `GET /api/v1/settings`: the locale's file, then its language's,
  then English's, key by key, with the club's files of `data/plugins/<name>/lang/` laid over
  each, warning once at startup when the exact locale has none; a Rust plugin embeds its
  tables and loads them with `pyball_client::Messages`;
- is documented in `docs/plugins/<name>/README.md` (EN/ES) and listed in
  `docs/plugins/README.md`.

`siesta`, `activity` and `telegram` are written in Rust. Every Rust folder builds with the
version the root `rust-toolchain.toml` pins, and its `Makefile` includes `rust.mk`, which
has the `check` target. The image holds no Python: its binaries are static, and it adds only
fontconfig and the emoji font the stats image's section titles use, and `setpriv` for the
entrypoint.

A Rust plugin talks to PyBall through `clients/pyball-client-rs`, a path dependency: the
plugin API client and its event stream, the `endpoints!` table every call goes through,
the contract check of those calls against `plugins/openapi.json`, and the environment,
`config.toml` table and `data/plugins/<name>/` folder of a plugin. Each plugin keeps its
own types, with only the fields it reads. `clients/pyball-client-rs` has the same `check` and
`build` targets.

## Contract suite

`core/tests/contract/` is the permanent check of the core's public contract: an
integration test of the `pyball` crate, black-box tests that see the core's binary only
through `/api/v1`, the page API `/api/*` that `/manage` and `/match` call, and its
`data/` files. They never call the crate's code (see
[ADR 0003](adr/0003-contract-suite-in-core.md)). The suite runs on Linux only.

- Each test starts its own core on a temporary workspace: `data/` copied from
  `core/tests/contract/fixtures/club`, and a `config.toml` with a free `api_port` and a
  fresh manage token. It runs the crate's binary, `CARGO_BIN_EXE_pyball`, in the
  workspace. `Core::start_with_events` writes `data/events.jsonl` first, and
  `Core::start_with_env` sets environment variables for the core, such as a
  `PYBALL_CORE_*` override; the suite's `config.toml` sets `locale = "en_US.UTF-8"`.
  `Core::write_data` writes a `data/` file, for a state an area's routes cannot make.
- Every `/api/v1` reply, success or error, is checked against the schema
  `plugins/openapi.json` documents for its status, and a status it doesn't document fails
  the test. `Core::page` calls the page API with the manage cookie and checks each reply
  the same way against `web/openapi.json`, through the path template its path matches.
- After each write, the tests read the files the core keeps: `data/players.json`,
  `data/meetups/*.json` and `data/events.jsonl`.
- Each area is a module of `core/tests/contract/`, beside `harness.rs`, the `Core` the
  tests drive: `basics` (settings, to plugins and to the pages, bearer tokens,
  `openapi.json` and the event stream over a given log),
  `players`, `meetups`, `teams`, `matches`, `stats`, `events`, `plugins` (starting,
  restarting and stopping the declared plugins, and their tokens), `alerts` (posts to a
  stand-in Bot API, `FakeTelegram`), `signup` (the signup page, its link and its claims) and
  `pages` (the health check `/`, `/match`, `/manage`, the service worker, the manifests
  and the files of `web/`, the icons overridden by `icons_dir`).

`cargo test` in `core/` runs the suite with the core's other tests, so `make core`, the
`core` CI job and `cargo llvm-cov` include it. A change to `/api/v1`, the page API or the
`data/` formats updates these tests in the same change. Each test stops its core with
SIGTERM and fails when it is still running 10 s later: a killed core loses what it writes
on the way out, its coverage among it.

`make core` runs the tests under `cargo llvm-cov`, then `cargo crap --fail-above` on the
coverage they write: it fails on any function whose CRAP score, cyclomatic complexity
weighed by how much of it the tests leave unrun, is above 30. A function fully covered
scores its complexity, so one with more than 30 branches is split, and a complex one is
tested. The CI image carries both tools; locally, install them with
`rustup component add llvm-tools` and `cargo install --locked cargo-llvm-cov cargo-crap`.

## Core

`core/` is the `pyball` crate, the core the image runs (see
[ADR 0001](adr/0001-rust-core-behind-contract-suite.md)):

- `config.rs` loads `config.toml`, with its defaults and env overrides.
- `data.rs` reads and writes `players.json`, `meetups/*.json`, `legacy_stats.json` and
  `signup_claims.json`, each update of `players.json` under one lock and each change of `meetups/` under
  another, held until its event is recorded; `events.rs` is `events.jsonl` and its live
  subscribers.
- `api.rs` is `/api/v1`, its bearer scopes and each plugin's random token; `pages.rs` the
  page tokens of `/manage` and `/match`; `signup.rs` the signup page, its API and who gets
  in, by the shared link or by a claim; `web.rs` serves `web/`, built into the binary, the
  manifests and `/api/settings`, the club's settings the pages write dates and fill a new
  meetup with and the languages `web/lang/` and `data/lang/web/` have messages for;
  `server.rs` wires them and serves until it is asked to stop.
- `VERSION`, in `lib.rs`, is `PYBALL_VERSION` at build time, which the image and archive
  builds set to the release; `/sw.js` names its cache after it. Unset, it is `0.0.0`.
- `plugins.rs` runs the declared plugins; `alerts.rs` is a `tracing` layer that sends the
  core's warnings and errors to the alert chat from a thread of its own.

Each area of the contract suite has its folder: `mod.rs` holds its rules and routes, and
`page.rs`, in an area with `/api/v1` routes too, its page API routes:

- `players/` is the page API's `/api/players`; `players/fuzzy.rs` matches a typed name to
  a player, a port of difflib's `get_close_matches`.
- `meetups/` holds a meetup's rules, the events its changes record, `/api/v1/meetups` and
  the page API's `/api/meetups/*` and `/api/callups/parse`; `meetups/callup.rs` reads a
  pasted callup's players and date.
- `teams/` sets a meetup's teams, makes them with the random algorithm, picks a
  triangular's next round, and serves `/api/v1/meetups/{id}/lineup` and the page API's
  `/api/meetups/{date}/teams`; `teams/balanced.rs` is the balanced algorithm.
- `matches/` reads a result's goals, writes a finished meetup's summary, and serves
  `/api/v1/meetups/{id}/summary` and the page API's `/api/matches/*`.
- `stats/` counts the stats of the season and of all time as of a meetup, and serves
  `/api/v1/stats`, `/api/v1/stats.png` and the page API's `/api/matches/{date}/stats.png`;
  `stats/image.rs` draws the image as SVG and rasterizes it with resvg, in the bundled
  Noto Sans of `core/assets/fonts/`, with the system's fonts for its emoji.

Saving a file keeps its bytes: `core/tests/fixtures/data/` holds one file of each shape,
and `expected/` beside it the bytes each saves as, which the round-trip test compares
against. To check a club's real files, run
`PYBALL_ROUNDTRIP_DIR=<backup>/data cargo test --test roundtrip -- --ignored` in `core/`:
each file must save as the bytes it already holds, so a file in an older shape, such as a
meetup without `capacity`, fails it.

`make core` runs its format check, lint and tests, and so does the `core` CI job. The
`native` CI job runs the lint and tests of the core, the client and the plugins on Windows.

## Web tests

`make web` runs the `web/` tests with Vitest over jsdom and prints the coverage of
`web/js`, with no threshold; the `web` CI job runs the same. It needs Node >= 22.12, or
the CI image (see [CONTRIBUTING.md](../CONTRIBUTING.md)). One file, inside `web/`:
`npx vitest run tests/match/main.test.js`.

A test goes in `web/tests/` at the path of the module it covers: `js/match/timer.js` is
tested by `tests/match/timer.test.js`, while a module only a page's flows reach, as
`js/match/actions.js`, is tested by that page's `main.test.js`. A pure module or view
builder is imported and called. A page's flows go in its `main.test.js`, through
`tests/page.js`: `loadPage` puts the page's real markup in the document, `serveApi` stubs
`fetch` with a route table, `startPage` imports the page's modules afresh, which start
the page, and `stopPage`, in `afterEach`, removes the listeners they added. The test then
clicks the page as a user would; a test of `/match` uses Vitest's fake timers for its
clocks.

## Image

The image holds the binaries of this machine's release archive: `scripts/docker_build.sh`,
the script `publish-deploy` pushes with, runs `scripts/dist.sh` and copies them in. The
`image` CI job always runs: it builds the image through that script, then
`scripts/smoke_docker.sh` starts the container with the template's `[pyball.core]` table, plus both
page tokens, as its only config and fails unless `/manage` answers 200. `make smoke-docker` runs both
locally, as the job does. A file the Dockerfile leaves out fails `check` before the merge,
not after the release tag. The job caches the crates' `target/` folders.

## Release archives

`scripts/dist.sh <target>` cross-compiles the core and the bundled plugins with
`cargo-zigbuild` in Docker, for Linux (static binaries), Windows or macOS, and packs
`dist/pyball-<version>-<os>-<arch>`, a `.zip` for Windows and a `.tar.gz` otherwise; packing
the `.zip` needs `zip` on the host. `scripts/smoke_archive.sh` extracts one and fails
unless `pyball` serves `/manage` and runs the `siesta` plugin, so it needs a machine of the
archive's OS and architecture. `make smoke-archive` runs both for this Linux machine's.

The `dist` CI job builds every target of its matrix and `smoke` tests each on a native
runner, on pull requests too; both are part of `check`, so a broken archive stops the
release before its tag. On `main`, `dist` asks `semantic-release` for the version the
`release` job will tag, and `publish-archives` attaches the tested files to that release.
`dist` caches what each target compiles; `x86_64` Linux shares the `image` job's cache.

The macOS arm64 archive is built and tested apart, by `.github/workflows/macos-arm.yml`:
GitHub's arm64 runners are often short of capacity, and a job that finds none must not stop
a release. It is not part of `check`. It runs on pull requests and weekly with the lint and
tests of the core, the clients and the plugins (`native`), builds the archive (`dist`) and
smoke tests it on a macOS arm64 runner (`smoke`). Dispatched with a tag, which `ci.yml`
does after each release and anyone can do for an older one, it also attaches the archive to
that release (`upload`) once `native` and `smoke` pass, so it is never attached untested.
A job that gets no runner ends cancelled, and `result` reports it as a warning; a failed or
timed out job fails the run.

## Android app

`apps/android/` is a Kotlin app around the core: it runs the core as a program, shows
`/manage` in a WebView and gives the pages what a WebView lacks (the file picker,
downloads, pull to reload and, through `window.PyBallApp`, sharing). On first launch it writes
`config.toml` from the template with `listen_address = "127.0.0.1"`, port 8765 and a random
`manage_token`. Every start passes `PYBALL_CORE_MATCH_TOKEN`, a UUID kept in the app's
`match_token` file.

[Sharing the match](deployment.md#share-the-match) leaves `config.toml` as it is: the
switch of `/manage`, through `PyBallApp.sharing()` and `PyBallApp.setSharing()`, restarts
the core with `PYBALL_CORE_LISTEN_ADDRESS=0.0.0.0` and `PYBALL_CORE_BASE_URL` on the phone's
hotspot or Wi-Fi address, so the core's `matchUrl` and QR point other devices at it. Turning it
off, or any new core process, starts the core without them. The WebView loads links to
that address on `127.0.0.1`, so the phone's pages keep one origin. On Android 17 and later
the app asks for `ACCESS_LOCAL_NETWORK` first: without it the core accepts connections from
the network but never receives their requests. The address is the first private IPv4 of an
interface that carries none of the networks Android reports, which is the hotspot (`ap0`,
`wlan1`, `ap_br_wlan2`... by phone), or else of the joined Wi-Fi; mobile data and VPNs
never count.

`make dist TARGETS=android` (`scripts/dist.sh android`) runs `scripts/apk.sh`, which builds
the core for `arm64-v8a` and `x86_64` as `libpyball.so` (Android only runs programs from the
app's native library folder) and writes `dist/pyball-<version>-android.apk`. It compiles
(`scripts/apk_build.sh`) in the image of `docker/Dockerfile.android` (Android SDK, NDK, Gradle
and Rust). CI sets `APK_DOCKER=0` and compiles on the runner, which has those tools, with the
NDK and Gradle versions that Dockerfile names.

`scripts/smoke_apk.sh` installs one on the device or emulator `adb` reaches and fails unless
the app shows `/manage` and the core listens on `127.0.0.1` only. The APK is the `android`
entry of the `dist` and `smoke` matrices (see [Release archives](#release-archives)), whose
`smoke` runs the script on an x86_64 emulator, whose SDK parts and AVD are cached and whose steps run a second time when the first fails.

### Release key

Android only installs an upgrade signed with the same key as the installed app, so losing
it means every user has to uninstall, losing their data. Releases are signed with the key
in the `ANDROID_KEYSTORE_BASE64` and `ANDROID_KEYSTORE_PASSWORD` secrets, and `dist (android)`
fails on `main` without them; pull requests are signed with a debug key. To create it:

```bash
docker run --rm -it -u "$(id -u):$(id -g)" -v "$PWD:/key" eclipse-temurin:21-jdk-noble \
  keytool -genkeypair -keystore /key/pyball.keystore -alias pyball -keyalg RSA \
  -keysize 4096 -validity 10000 -dname CN=PyBall
base64 -w0 pyball.keystore | gh secret set ANDROID_KEYSTORE_BASE64
gh secret set ANDROID_KEYSTORE_PASSWORD   # asks for it
```

Keep `pyball.keystore` and its password somewhere safe, outside the repository.

## Match formats

A meetup holds 2 or 3 teams. With 2 teams it is a single classic match, which closes the
meetup on its own result. With 3 teams it is a triangular: the domain computes each next
pairing from a fixed ruleset, and the meetup stays open across rounds until it is closed
explicitly. See [workflow.md](workflow.md) for the full rules and lifecycle.
