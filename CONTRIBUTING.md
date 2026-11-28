# Contributing to PyBall

🇬🇧 English | 🇪🇸 [Español](CONTRIBUTING.es.md)

How to build PyBall from source, run its checks, and get a change merged. For how the
code is organised, see [docs/development.md](docs/development.md).

## Setup

You need:

- Python >= 3.11
- [uv](https://docs.astral.sh/uv/) for dependency management
- [rustup](https://rustup.rs/), only to work on the Rust plugins in `plugins/`

```bash
uv sync                         # install PyBall and its dev tools
```

## Run from source

```bash
uv run pyball --bootstrap       # first run only, generates config.toml
uv run pyball                   # /manage + /match and the declared plugins

make up                         # build the image from source and run it via Docker Compose
```

## Checks

CI runs the lint and test sessions, the Rust core and plugin checks and the contract suite
on every pull request; `make check` runs them all, so run it before you push:

```bash
make test        # alias: make t — full test suite with coverage
make lint        # alias: make l — black, isort, pydocstyle, pycodestyle, mypy, pylint
make format      # alias: make f — format code (black + isort)
make plugins-check  # format, lint and tests of every plugin in plugins/
make plugins-build  # release build of every plugin, for local development
make core       # format check, lint and tests of the Rust core, core/
make contract    # the contract suite, against the Rust core for the areas it implements
make contract-py # the whole contract suite, against the Python core
make check       # all of the above, as CI runs them

# A single test file, or any pytest flags
uvx nox -e test -- tests/unit/domain/test_meetup.py -k test_name -v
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
