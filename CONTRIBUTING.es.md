# Contribuir a PyBall

🇬🇧 [English](CONTRIBUTING.md) | 🇪🇸 Español

Cómo construir PyBall desde el código fuente, ejecutar sus comprobaciones y conseguir que
se integre un cambio. Para ver cómo está organizado el código, consulta
[docs/development.es.md](docs/development.es.md).

## Preparación

Necesitas:

- [rustup](https://rustup.rs/) para el núcleo, la suite de contrato y los plugins de Rust
- Python >= 3.11 y [uv](https://docs.astral.sh/uv/) para `funnelbot`
- Node >= 22.12 para los tests de `web/`; sin él, ejecuta `make web` en la imagen de la CI:

  ```bash
  docker build -f docker/Dockerfile.ci -t pyball-ci-local .
  docker run --rm -u "$(id -u)" -e HOME=/tmp -v "$PWD:/repo" -w /repo pyball-ci-local make web
  ```

```bash
uv sync                         # instala las herramientas de desarrollo de Python
```

## Ejecutar desde el código fuente

```bash
# solo la primera vez, genera config.toml
cargo run --manifest-path core/Cargo.toml -- --bootstrap
# /manage + /match y los plugins declarados
cargo run --manifest-path core/Cargo.toml

make run                        # construye la imagen y la ejecuta con Docker Compose
```

## Comprobaciones

La CI ejecuta las sesiones de lint y tests, las comprobaciones del núcleo y de los
plugins, la suite de contrato y los tests de `web/` en cada pull request; `make check` las ejecuta todas, así que
ejecútalo antes de hacer push:

```bash
make license     # cada archivo fuente lleva la cabecera de licencia
make test        # suite completa de tests con cobertura
make lint        # black, isort, pydocstyle, pycodestyle, mypy, pylint
make fmt         # formatea el código (black + isort)
make plugins-check  # formato, lint y tests de cada plugin de plugins/
make plugins-build  # compilación release de cada plugin, para desarrollo local
make core        # formato, lint y tests del núcleo, core/
make contract    # la suite de contrato, contra el núcleo
make web         # los tests de web/ (Vitest sobre jsdom)
make check       # todo lo anterior, como lo ejecuta la CI

# Un solo archivo de tests, o cualquier opción de pytest
uvx nox -e test -- tests/unit/deploy/test_funnelbot.py -k test_name -v
```

El lint exige líneas de 99 caracteres como máximo y una puntuación de pylint de 10.00/10.

## Ramas

El trabajo de una issue de GitHub va en `<tipo>/gh-<n>[-<slug>]`, donde `<tipo>` es
`feature`, `fix` o `docs` y `<n>` es el número de la issue (p. ej.
`feature/gh-4-github-conventions`).

## Mensajes de commit

Los commits siguen [Conventional Commits](https://www.conventionalcommits.org/es/v1.0.0/).
El scope opcional nombra el área afectada (p. ej. `match`, `telegram`, `bootstrap`). La
última línea del cuerpo referencia la issue o issues de GitHub a las que pertenece el
commit, separadas por comas si hay varias:

```
type(scope): <descripción>

[cuerpo opcional]

[footer(s) opcional(es)]
Refs: #<n>[, #<m>...]
```

El job `release` del workflow `ci` de GitHub Actions etiqueta `main` a partir de estos
tipos:

- `feat` → versión minor
- `fix`, `perf` → versión patch
- footer `BREAKING CHANGE:` o `!` tras el tipo/scope (p. ej. `feat(match)!:`) → versión major
- `build`, `chore`, `ci`, `docs`, `refactor`, `style`, `test` → sin versión

## Pull requests

Las pull requests se integran con squash: el título de la PR se convierte en el asunto del
commit en `main`, así que debe seguir el formato de commit de arriba, y los mensajes de
commit de la rama forman su cuerpo, con sus líneas `Refs:`. La descripción de la PR
incluye `Closes #<n>` por cada issue que resuelve, para que GitHub las cierre al
integrarla.
