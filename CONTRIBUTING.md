# Contributing to PyBall

🇬🇧 English | 🇪🇸 [Español](CONTRIBUTING.es.md)

How to build PyBall from source, run its checks, and get a change merged. For how the
code is organised, see [docs/development.md](docs/development.md).

## Setup

You need:

- [rustup](https://rustup.rs/) for the core, the contract suite and the Rust plugins
- Python >= 3.11 and [uv](https://docs.astral.sh/uv/) for `funnelbot`
- Node >= 22.12 for the tests of `web/`; without it, run `make web` in the CI image:

  ```bash
  docker build -f docker/Dockerfile.ci -t pyball-ci-local .
  docker run --rm -u "$(id -u)" -e HOME=/tmp -v "$PWD:/repo" -w /repo pyball-ci-local make web
  ```

```bash
uv sync                         # install the Python dev tools
```

## Run from source

```bash
# first run only, generates config.toml
cargo run --manifest-path core/Cargo.toml -- --bootstrap
# /manage + /match and the declared plugins
cargo run --manifest-path core/Cargo.toml

make run                        # build the image from source and run it via Docker Compose
```

## Checks

CI runs the lint and test sessions, the core and plugin checks, the contract suite and
the `web/` tests on every pull request; `make check` runs them all, so run it before you push:

```bash
make license     # every source file has the license header
make test        # full test suite with coverage
make lint        # black, isort, pydocstyle, pycodestyle, mypy, pylint
make fmt         # format code (black + isort)
make plugins-check  # format, lint and tests of every plugin in plugins/
make plugins-build  # release build of every plugin, for local development
make core        # format check, lint and tests of the core, core/
make contract    # the contract suite, against the core
make web         # the web/ tests (Vitest over jsdom)
make check       # all of the above, as CI runs them

# A single test file, or any pytest flags
uvx nox -e test -- tests/unit/deploy/test_funnelbot.py -k test_name -v
```

Lint requires a line length of at most 99 characters and a pylint score of 10.00/10.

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
