# Contributing to PyBall

🇬🇧 English | 🇪🇸 [Español](CONTRIBUTING.es.md)

How to build PyBall from source, run its checks, and get a change merged. For how the
code is organised, see [docs/development.md](docs/development.md).

## Setup

You need:

- [rustup](https://rustup.rs/) for the core, `funnelbot` and the Rust plugins, with
  `rustup component add llvm-tools` and `cargo install --locked cargo-llvm-cov cargo-crap`
  for `make core`
- [Docker](https://docs.docker.com/get-docker/) for `make check` and the smoke tests
- Node >= 22.12 for the tests of `web/`; without it, run `make web` in the CI image:

  ```bash
  docker build -f docker/Dockerfile.ci -t pyball-ci-local .
  docker run --rm -u "$(id -u)" -e HOME=/tmp -v "$PWD:/repo" -w /repo pyball-ci-local make web
  ```

## Run from source

```bash
# first run only, then edit it
cp templates/config.toml config.toml
# /manage + /match and the declared plugins
cargo run --manifest-path core/Cargo.toml

make run                        # build the image from source and run it via Docker Compose
```

## Checks

CI runs the checks below and the smoke tests on every pull request. Before opening one, run
`make check`, `make smoke-docker` and `make smoke-archive`; all three need Docker. The
`native` job, the lint and tests on Windows and macOS, runs only in CI.

```bash
make license     # every source file has the license header
make funnelbot   # format check, lint and tests of funnelbot, deploy/funnelbot/
make plugins-check  # format, lint and tests of every plugin in plugins/
make plugins-build  # release build of every plugin, for local development
make core        # format check, lint, tests and CRAP gate of the core, core/, contract suite included
make web         # the web/ tests (Vitest over jsdom)
make actionlint shellcheck caddyfile  # the CI workflow, the shell scripts and the Caddyfile
make fail2ban    # Caddy's log holds no token, and the fail2ban filter reads it
make check       # all of the above, as CI runs them
make smoke-docker   # build the image, run it and ask it for /manage
make smoke-archive  # the same with this machine's release archive
make smoke-apk   # build the Android APK, and check it on the device or emulator adb reaches

# A single test, inside a crate's folder
cargo test test_name
```

## Branches

Work for a GitHub issue goes on `<type>/gh-<n>[-<slug>]`, where `<type>` is `feature`,
`fix` or `docs` and `<n>` is the issue number (e.g. `feature/gh-4-github-conventions`).

## Commit messages

Commits follow [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/).
The optional scope names the area touched (e.g. `match`, `telegram`, `bootstrap`). The
last line of the body references the GitHub issue(s) the commit belongs to,
comma-separated when there are several:

```
type(scope): <description>

[optional body]

[optional footer(s)]
Refs: #<n>[, #<m>...]
```

The `release` job of the `ci` GitHub Actions workflow tags `main` from these types:

- `feat` → minor release
- `fix`, `perf` → patch release
- `BREAKING CHANGE:` footer or `!` after type/scope (e.g. `feat(match)!:`) → major release
- `build`, `chore`, `ci`, `docs`, `refactor`, `style`, `test` → no release

## Pull requests

Pull requests are squash-merged: the PR title becomes the commit subject on `main`, so it
must follow the commit format above, and the branch's commit messages become its body,
carrying their `Refs:` lines. The PR description includes `Closes #<n>` for each issue it
resolves, so GitHub closes them on merge.
